//! Works out how a body moves from where the simulation puts it. Ticks run at 20 Hz but
//! frames run much faster, so a body glides from each tick to the next instead of stepping.

use super::AvatarSystems;
use super::appearance::Avatar;
use super::lean::{Lean, LeanConfig};
use super::pivot::{Pivot, PivotConfig};
use super::swing::Swing;
use super::twist::Twist;
use bevy::math::ops;
use bevy::prelude::*;
use lightyear::prelude::Predicted;
use movement::{Dodge, MovementConfig, PlayerPosition, Sneaking, Surface, VerticalSpeed};

/// How a body follows its simulated position. Higher smoothing values follow more tightly.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct MotionConfig {
    pub position_smoothing: f32,
    pub speed_smoothing: f32,
    pub turn_smoothing: f32,
    /// A body must move at least this fast to turn toward where it's going.
    pub turn_speed: f32,
    /// How tightly a swinging body turns to the way its swing carries it, and its waist to
    /// the aim.
    pub swing_turn_smoothing: f32,
    /// Feet this far above the ground count as being in the air.
    pub airborne_height: f32,
    pub lean: LeanConfig,
    pub pivot: PivotConfig,
}

/// Where a body has been, which is what it glides from.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct Glide {
    /// Where the latest tick found it. Only a body that moves in ticks has one, because other
    /// players' positions already change every frame.
    tick_start: Option<Vec3>,
    /// Where it was headed last frame.
    goal: Option<Vec3>,
}

/// What a body is doing right now, as seen from the outside.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
#[require(Lean, Pivot, Twist)]
pub(super) struct Stride {
    /// Speed across the ground, in world units per second.
    pub speed: f32,
    pub airborne: bool,
    /// Off the ground, or about to be, because of a jump rather than a step off something.
    pub jumped: bool,
    pub rolling: bool,
    pub rolling_out: bool,
    pub recovering: bool,
    pub sneaking: bool,
    /// The highest it has been since it last stood.
    pub highest: f32,
    /// How fast it was falling when it last touched down, in world units per second.
    pub impact: f32,
    /// Seconds since it last touched down.
    pub since_landing: f32,
}

pub(super) struct MotionPlugin {
    pub config: MotionConfig,
}

impl Plugin for MotionPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config);
        app.add_systems(FixedFirst, note_tick_start);
        app.add_systems(Update, move_bodies.in_set(AvatarSystems::Move));
    }
}

/// A rollback replays ticks through here too, so a glide always starts from the corrected path.
fn note_tick_start(mut bodies: Query<(&PlayerPosition, &mut Glide), With<Predicted>>) {
    for (position, mut glide) in &mut bodies {
        glide.tick_start = Some(position.0);
    }
}

/// Eases a point after a goal that moved steadily from `from` to `to` during the frame. Allowing for
/// the goal's movement keeps the point the same distance behind however uneven the frames are.
pub(super) fn trail(point: Vec3, from: Vec3, to: Vec3, smoothing: f32, delta_secs: f32) -> Vec3 {
    if delta_secs <= 0.0 {
        return point;
    }
    let behind = (to - from) / (smoothing * delta_secs);
    to - behind + (point - from + behind) * ops::exp(-smoothing * delta_secs)
}

pub(super) fn move_bodies(
    time: Res<Time>,
    ticks: Res<Time<Fixed>>,
    config: Res<MotionConfig>,
    movement: Res<MovementConfig>,
    surface: Res<Surface>,
    mut bodies: Query<
        (
            &PlayerPosition,
            &Dodge,
            &Sneaking,
            Option<&VerticalSpeed>,
            &mut Transform,
            &mut Glide,
            &mut Stride,
            Option<&Swing>,
            &mut Twist,
            &mut Lean,
            &mut Pivot,
        ),
        With<Avatar>,
    >,
) {
    let delta_secs = time.delta_secs();
    if delta_secs <= 0.0 {
        return;
    }
    for (
        position,
        dodge,
        sneaking,
        vertical,
        mut transform,
        mut glide,
        mut stride,
        swing,
        mut twist,
        mut lean,
        mut pivot,
    ) in &mut bodies
    {
        let before = transform.translation;
        let goal = glide.tick_start.map_or(position.0, |start| {
            start.lerp(position.0, ticks.overstep_fraction())
        });
        let from = glide.goal.replace(goal).unwrap_or(goal);
        transform.translation = trail(before, from, goal, config.position_smoothing, delta_secs);
        let velocity = (transform.translation - before).xz() / delta_secs;

        stride
            .speed
            .smooth_nudge(&velocity.length(), config.speed_smoothing, delta_secs);
        let footing = surface.0.footing(
            position.0.xz(),
            movement.body_radius,
            position.0.y,
            movement.step_height,
        );
        // Feet still easing down off something low aren't falling.
        let above = position.0.y - footing;
        let resting = vertical.is_some_and(|speed| speed.0 == 0.0);
        let was_airborne = stride.airborne;
        stride.airborne =
            above > config.airborne_height && !(resting && above <= movement.step_height);
        // Only a jump ever sends a body up. It's remembered until the body rests again, because
        // another player jumping up onto something can first look airborne on the way down.
        match vertical.map(|speed| speed.0) {
            Some(speed) if speed > 0.0 => stride.jumped = true,
            Some(0.0) if !stride.airborne => stride.jumped = false,
            _ => {}
        }
        stride.since_landing += delta_secs;
        note_landing(&mut stride, was_airborne, position.0.y, footing, &movement);
        stride.rolling = dodge.is_rolling();
        stride.rolling_out = dodge.is_rolling_out(&movement);
        stride.recovering = dodge.is_recovering();
        stride.sneaking = sneaking.0;

        // A swinging body's feet point where the swing carries it, or they would slide. Its
        // waist turns the rest of the way to the aim.
        let swinging = swing.filter(|swing| swing.committed);
        twist.follow(swinging, &config, delta_secs);
        let carried = swinging.and_then(|swing| facing(swing.going, config.turn_speed));
        let wanted = match carried {
            Some(facing) => Some((facing, config.swing_turn_smoothing)),
            None => facing(velocity, config.turn_speed).map(|it| (it, config.turn_smoothing)),
        };
        // A whole tick goes one way, while a frame can straddle two.
        let going = match glide.tick_start {
            Some(start) => (position.0 - start) / ticks.timestep().as_secs_f32(),
            None => (goal - from) / delta_secs,
        };
        let off_balance = stride.airborne || stride.rolling || stride.recovering;
        pivot.follow(
            transform.rotation,
            going.xz(),
            stride.speed,
            !(off_balance || stride.sneaking || swinging.is_some()),
            movement.run_speed,
            &config.pivot,
            delta_secs,
        );
        if pivot.active {
            transform.rotation =
                pivot.swivel(transform.rotation, config.turn_smoothing, delta_secs);
        } else if let Some((facing, smoothing)) = wanted {
            transform
                .rotation
                .smooth_nudge(&facing, smoothing, delta_secs);
        }

        // A swing, a pivot, and a roll have leans of their own, and nothing leans on air.
        let most = if stride.airborne || stride.rolling || swinging.is_some() || pivot.active {
            0.0
        } else if swing.is_some_and(|swing| swing.engaged) {
            config.lean.most_engaged
        } else {
            config.lean.most
        };
        // A correction from the server can move a body faster than it could ever run.
        let velocity = velocity.clamp_length_max(movement.run_speed);
        lean.follow(velocity, transform.rotation, most, &config.lean, delta_secs);
    }
}

/// Records how hard a body came down, from how far it fell. Its speed can't say: the tick that
/// touches down zeroes it, and another player's arrives ahead of their position.
fn note_landing(
    stride: &mut Stride,
    was_airborne: bool,
    feet: f32,
    footing: f32,
    movement: &MovementConfig,
) {
    if stride.airborne {
        stride.highest = stride.highest.max(feet);
        return;
    }
    if was_airborne {
        let fallen = (stride.highest - footing).max(0.0);
        stride.impact = (2.0 * movement.gravity * fallen).sqrt();
        stride.since_landing = 0.0;
    }
    stride.highest = feet;
}

/// The rotation that faces along a velocity on the XZ plane, if it's fast enough to
/// have a clear direction. Facing negative Z is no rotation.
fn facing(velocity: Vec2, turn_speed: f32) -> Option<Quat> {
    (velocity.length() >= turn_speed)
        .then(|| Quat::from_rotation_y(ops::atan2(-velocity.x, -velocity.y)))
}

#[cfg(test)]
mod tests {
    use super::super::pivot::PivotTurn;
    use super::*;
    use bdd::spec;
    use core::f32::consts::FRAC_PI_2;
    use core::time::Duration;
    use movement::{FlatSurface, WalkSurface};
    use std::sync::Arc;

    const CONFIG: MotionConfig = MotionConfig {
        position_smoothing: 18.0,
        speed_smoothing: 12.0,
        turn_smoothing: 12.0,
        turn_speed: 0.5,
        swing_turn_smoothing: 40.0,
        airborne_height: 0.2,
        lean: LeanConfig {
            strength: 0.5,
            most: 0.3,
            most_engaged: 0.2,
            catch_up: 8.0,
            smoothing: 14.0,
        },
        pivot: PivotConfig {
            sharp: 1.05,
            back: 2.1,
            speed: 0.5,
            notice_secs: 0.02,
            secs: 0.42,
        },
    };
    const FRAME: Duration = Duration::from_millis(16);
    const TICK: Duration = Duration::from_millis(50);

    /// Level ground at a height of three.
    struct Plateau;

    impl WalkSurface for Plateau {
        fn ground_height(&self, _at: Vec2) -> f32 {
            3.0
        }

        fn push_out(&self, at: Vec2, _radius: f32) -> Vec2 {
            at
        }
    }

    fn motion_app(surface: impl WalkSurface) -> App {
        let mut app = App::new();
        app.add_plugins(MotionPlugin { config: CONFIG });
        app.insert_resource(MovementConfig {
            sneak_speed: 2.0,
            run_speed: 6.0,
            dodge_lunge_speed: 7.0,
            dodge_lunge_secs: 0.4,
            dodge_rollout_speed: 2.0,
            dodge_rollout_secs: 0.3,
            dodge_recovery_secs: 0.6,
            dodge_recovery_speed: 1.5,
            jump_speed: 7.0,
            gravity: 18.0,
            ground_snap: 0.4,
            step_height: 0.4,
            step_speed: 2.4,
            body_radius: 0.4,
            world_half_extent: 30.0,
        });
        app.insert_resource(Surface(Arc::new(surface)));
        app.insert_resource(Time::<()>::default());
        app.insert_resource(Time::<Fixed>::from_duration(TICK));
        app
    }

    fn spawn_body(app: &mut App, position: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                Avatar,
                PlayerPosition(position),
                Transform::from_translation(position),
                Glide::default(),
                Stride::default(),
            ))
            .id()
    }

    fn run_frames(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.world_mut().resource_mut::<Time>().advance_by(FRAME);
            app.world_mut().run_schedule(Update);
        }
    }

    /// Walks a body along negative X at a steady speed.
    fn walk(app: &mut App, body: Entity, speed: f32, frames: u32) {
        for _ in 0..frames {
            app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 +=
                Vec3::NEG_X * speed * FRAME.as_secs_f32();
            run_frames(app, 1);
        }
    }

    /// Runs a predicted body along negative X in ticks, over uneven frames, and returns its speed
    /// in each frame once it's up to speed.
    fn run_in_ticks(app: &mut App, body: Entity, speed: f32) -> Vec<f32> {
        app.world_mut().entity_mut(body).insert(Predicted);
        let mut speeds = Vec::new();
        for frame in 0..200 {
            let frame_time = Duration::from_millis([9, 13, 12, 16][frame % 4]);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(frame_time);
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .accumulate_overstep(frame_time);
            while app.world().resource::<Time<Fixed>>().overstep() >= TICK {
                app.world_mut()
                    .resource_mut::<Time<Fixed>>()
                    .discard_overstep(TICK);
                app.world_mut().run_schedule(FixedFirst);
                app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 +=
                    Vec3::NEG_X * speed * TICK.as_secs_f32();
            }
            let before = app.world().get::<Transform>(body).unwrap().translation;
            app.world_mut().run_schedule(Update);
            let after = app.world().get::<Transform>(body).unwrap().translation;
            speeds.push(before.distance(after) / frame_time.as_secs_f32());
        }
        speeds.split_off(100)
    }

    #[spec]
    fn facing_rules() {
        given("a body moving along negative Z", || {
            let velocity = Vec2::new(0.0, -5.0);

            when("its facing is worked out", || {
                let rotation = facing(velocity, 0.5).unwrap();

                test("it needs no rotation", || {
                    assert!(rotation.angle_between(Quat::IDENTITY) < 0.001);
                });
            });
        });

        given("a body moving along negative X", || {
            let velocity = Vec2::new(-5.0, 0.0);

            when("its facing is worked out", || {
                let rotation = facing(velocity, 0.5).unwrap();

                test("it faces a quarter turn left", || {
                    let left = Quat::from_rotation_y(FRAC_PI_2);
                    assert!(rotation.angle_between(left) < 0.001);
                });
            });
        });

        given("a body barely moving", || {
            let velocity = Vec2::new(0.1, 0.1);

            when("its facing is worked out", || {
                let rotation = facing(velocity, 0.5);

                test("it keeps whatever facing it had", || {
                    assert_eq!(rotation, None);
                });
            });
        });
    }

    /// Runs a body round a tight left turn for a second, and returns how far it's leaning.
    fn lean_in_a_turn(swing: Swing) -> f32 {
        let mut app = motion_app(FlatSurface);
        let body = spawn_body(&mut app, Vec3::ZERO);
        app.world_mut().entity_mut(body).insert(swing);
        for frame in 0..60 {
            let heading = Quat::from_rotation_y(4.0 * frame as f32 * FRAME.as_secs_f32());
            app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 +=
                heading * Vec3::NEG_Z * 5.0 * FRAME.as_secs_f32();
            run_frames(&mut app, 1);
        }
        app.world().get::<Lean>(body).unwrap().angle
    }

    #[spec]
    fn turning_right_back() {
        given("a body running along negative X", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            walk(&mut app, body, 5.0, 120);

            when("it turns right back at the same speed", || {
                walk(&mut app, body, -5.0, 6);
                let pivot = *app.world().get::<Pivot>(body).unwrap();
                walk(&mut app, body, -5.0, 60);

                test("it pivots at once", || {
                    assert!(pivot.active);
                });

                test("it ends up facing the new way after that one pivot", || {
                    let ahead = app.world().get::<Transform>(body).unwrap().forward();
                    assert!(ahead.x > 0.99, "{ahead:?}");
                    assert_eq!(app.world().get::<Pivot>(body).unwrap().number, 1);
                });
            });
        });
    }

    /// Moves a predicted body at a steady velocity for some frames, in ticks that start partway
    /// through them.
    fn run_ticks(app: &mut App, body: Entity, velocity: Vec3, frame_time: Duration, frames: u32) {
        for _ in 0..frames {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(frame_time);
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .accumulate_overstep(frame_time);
            while app.world().resource::<Time<Fixed>>().overstep() >= TICK {
                app.world_mut()
                    .resource_mut::<Time<Fixed>>()
                    .discard_overstep(TICK);
                app.world_mut().run_schedule(FixedFirst);
                app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 +=
                    velocity * TICK.as_secs_f32();
            }
            app.world_mut().run_schedule(Update);
        }
    }

    /// The pivots a predicted body shows after running each way in turn, for every way the turns
    /// can fall between frames.
    fn pivots_after(ways: &[(Vec3, u32)]) -> Vec<Pivot> {
        let frame_time = Duration::from_millis(28);
        (0..25)
            .map(|offset| {
                let mut app = motion_app(FlatSurface);
                let body = spawn_body(&mut app, Vec3::ZERO);
                app.world_mut().entity_mut(body).insert(Predicted);
                app.world_mut()
                    .resource_mut::<Time<Fixed>>()
                    .accumulate_overstep(Duration::from_millis(offset * 2));
                for (velocity, frames) in ways {
                    run_ticks(&mut app, body, *velocity, frame_time, *frames);
                }
                *app.world().get::<Pivot>(body).unwrap()
            })
            .collect()
    }

    #[spec]
    fn turning_partway_through_a_frame() {
        given("a predicted body running along negative X", || {
            let ahead = (Vec3::NEG_X * 6.0, 40);

            when("it turns right back", || {
                let pivots = pivots_after(&[ahead, (Vec3::X * 6.0, 7)]);

                test(
                    "it's in one pivot right back, wherever the turn falls",
                    || {
                        for pivot in pivots {
                            assert!(pivot.active && pivot.number == 1, "{pivot:?}");
                            let back = [PivotTurn::BackLeft, PivotTurn::BackRight];
                            assert!(back.contains(&pivot.turn), "{pivot:?}");
                        }
                    },
                );
            });

            when(
                "it turns to the side, then again before that pivot ends",
                || {
                    let side = (Vec3::NEG_Z * 6.0, 9);
                    let pivots = pivots_after(&[ahead, side, (Vec3::NEG_X * 6.0, 7)]);

                    test("it pivots both times, wherever the turns fall", || {
                        for pivot in pivots {
                            assert!(pivot.active && pivot.number == 2, "{pivot:?}");
                            assert_eq!(pivot.turn, PivotTurn::Left);
                        }
                    });
                },
            );
        });
    }

    #[spec]
    fn leaning_while_moving() {
        given("bodies running round the same tight left turn", || {
            when(
                "one is relaxed, one is in combat, and one is swinging",
                || {
                    let relaxed = lean_in_a_turn(Swing::default());
                    let engaged = lean_in_a_turn(Swing {
                        engaged: true,
                        ..default()
                    });
                    let swinging = lean_in_a_turn(Swing {
                        engaged: true,
                        committed: true,
                        ..default()
                    });

                    test("the one in combat leans left, but less", || {
                        assert!(relaxed < engaged && engaged < -0.05, "{relaxed} {engaged}");
                    });

                    test("the swinging one leaves the lean to its swing", || {
                        assert_eq!(swinging, 0.0);
                    });
                },
            );
        });
    }

    #[spec]
    fn moving_bodies() {
        given("a body with a simulated position far away", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 = Vec3::new(5.0, 0.0, 0.0);

            when("one frame runs", || {
                run_frames(&mut app, 1);
                let moved = app.world().get::<Transform>(body).unwrap().translation.x;

                test("it glides rather than jumps", || {
                    assert!(moved > 0.0 && moved < 5.0, "moved {moved}");
                });
            });
        });

        given("a body walking along", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);

            when("it walks for a while", || {
                walk(&mut app, body, 5.0, 120);

                test("its measured speed settles on its real speed", || {
                    let speed = app.world().get::<Stride>(body).unwrap().speed;
                    assert!((speed - 5.0).abs() < 0.2, "speed {speed}");
                });

                test("it turns to face where it's going", || {
                    let rotation = app.world().get::<Transform>(body).unwrap().rotation;
                    let left = Quat::from_rotation_y(FRAC_PI_2);
                    assert!(rotation.angle_between(left) < 0.05);
                });
            });

            when("it stops", || {
                walk(&mut app, body, 5.0, 120);
                run_frames(&mut app, 60);
                let rotation = app.world().get::<Transform>(body).unwrap().rotation;
                run_frames(&mut app, 120);

                test("its measured speed falls to nothing", || {
                    let speed = app.world().get::<Stride>(body).unwrap().speed;
                    assert!(speed < 0.1, "speed {speed}");
                });

                test("it keeps facing the same way", || {
                    let now = app.world().get::<Transform>(body).unwrap().rotation;
                    assert!(now.angle_between(rotation) < 0.05);
                });
            });
        });

        given("a body that the simulation moves in ticks", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);

            when("it runs over frames of uneven length", || {
                let speeds = run_in_ticks(&mut app, body, 6.0);

                test("it moves at one steady speed", || {
                    for speed in &speeds {
                        assert!((speed - 6.0).abs() < 0.05, "speeds {speeds:?}");
                    }
                });
            });
        });

        given("a body carried west by a swing aimed north", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut().entity_mut(body).insert(Swing {
                number: 1,
                direction: Vec2::NEG_Y,
                going: Vec2::NEG_X,
                committed: true,
                ..default()
            });

            when("it walks for a while", || {
                walk(&mut app, body, 5.0, 60);

                let rotation = app.world().get::<Transform>(body).unwrap().rotation;
                let twist = app.world().get::<Twist>(body).unwrap().0;

                test("its feet point west", || {
                    assert!((rotation * Vec3::NEG_Z).distance(Vec3::NEG_X) < 0.05);
                });

                test("its waist turns back to the north", || {
                    let chest = Quat::from_rotation_y(twist) * rotation * Vec3::NEG_Z;
                    assert!(chest.distance(Vec3::NEG_Z) < 0.05, "{chest}");
                });
            });

            when("the swing lets go of it", || {
                app.world_mut().get_mut::<Swing>(body).unwrap().committed = false;
                walk(&mut app, body, 5.0, 60);

                test("its waist straightens", || {
                    assert!(app.world().get::<Twist>(body).unwrap().0.abs() < 0.01);
                });
            });
        });

        given("a body standing on raised ground", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 3.0, 0.0));

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as grounded", || {
                    assert!(!app.world().get::<Stride>(body).unwrap().airborne);
                });
            });
        });

        given("a body easing down off something low", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 3.3, 0.0));

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it isn't shown falling", || {
                    assert!(!app.world().get::<Stride>(body).unwrap().airborne);
                });
            });
        });

        given("a body above the ground", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 4.0, 0.0));

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as airborne", || {
                    assert!(app.world().get::<Stride>(body).unwrap().airborne);
                });
            });
        });

        given("a body that has jumped", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 4.0, 0.0));
            app.world_mut().entity_mut(body).insert(VerticalSpeed(5.0));
            run_frames(&mut app, 1);
            let jumped = |app: &App| app.world().get::<Stride>(body).unwrap().jumped;

            when("it's on the way up", || {
                test("it counts as jumping", || {
                    assert!(jumped(&app));
                });
            });

            when("it's on the way down", || {
                app.world_mut().entity_mut(body).insert(VerticalSpeed(-1.0));
                run_frames(&mut app, 1);

                test("it still counts as jumping", || {
                    assert!(jumped(&app));
                });
            });

            when("it comes to rest on the ground", || {
                app.world_mut()
                    .entity_mut(body)
                    .insert((PlayerPosition(Vec3::new(0.0, 3.0, 0.0)), VerticalSpeed(0.0)));
                run_frames(&mut app, 120);

                test("the jump is over", || {
                    assert!(!jumped(&app));
                });
            });
        });

        given("a body that has stepped off something", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 4.0, 0.0));
            app.world_mut().entity_mut(body).insert(VerticalSpeed(-1.0));

            when("a frame runs", || {
                run_frames(&mut app, 1);

                test("it isn't taken for a jump", || {
                    let stride = app.world().get::<Stride>(body).unwrap();
                    assert!(stride.airborne && !stride.jumped);
                });
            });
        });

        given("a body a meter above the ground", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 4.0, 0.0));
            run_frames(&mut app, 1);
            let stride = |app: &App| *app.world().get::<Stride>(body).unwrap();

            when("it's still in the air", || {
                test("nothing has landed", || {
                    assert_eq!(stride(&app).impact, 0.0);
                });
            });

            when("it reaches the ground", || {
                app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0.y = 3.0;
                run_frames(&mut app, 60);
                let landed = stride(&app);

                test("it knows how fast it was falling", || {
                    assert!((landed.impact - 6.0).abs() < 0.001, "{}", landed.impact);
                });

                test("it counts the time since", || {
                    assert!(landed.since_landing > 0.3 && landed.since_landing < 1.0);
                });
            });
        });

        given("a body standing still on the ground", || {
            let mut app = motion_app(Plateau);
            let body = spawn_body(&mut app, Vec3::new(0.0, 3.0, 0.0));
            app.world_mut().entity_mut(body).insert(VerticalSpeed(0.0));

            when("frames run", || {
                run_frames(&mut app, 10);

                test("it has no landing to show", || {
                    assert_eq!(app.world().get::<Stride>(body).unwrap().impact, 0.0);
                });
            });
        });

        given("a body in the middle of a roll", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            *app.world_mut().get_mut::<Dodge>(body).unwrap() = Dodge {
                direction: Vec2::X,
                remaining_secs: 0.5,
                recovery_secs: 0.0,
            };

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as rolling", || {
                    assert!(app.world().get::<Stride>(body).unwrap().rolling);
                });

                test("it's still lunging", || {
                    assert!(!app.world().get::<Stride>(body).unwrap().rolling_out);
                });
            });
        });

        given("a body near the end of a roll", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut()
                .get_mut::<Dodge>(body)
                .unwrap()
                .remaining_secs = 0.1;

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as rolling out", || {
                    assert!(app.world().get::<Stride>(body).unwrap().rolling_out);
                });
            });
        });

        given("a sneaking body", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut().get_mut::<Sneaking>(body).unwrap().0 = true;

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as sneaking", || {
                    assert!(app.world().get::<Stride>(body).unwrap().sneaking);
                });
            });
        });

        given("a body recovering from a roll", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut()
                .get_mut::<Dodge>(body)
                .unwrap()
                .recovery_secs = 0.5;

            when("one frame runs", || {
                run_frames(&mut app, 1);

                test("it counts as recovering", || {
                    assert!(app.world().get::<Stride>(body).unwrap().recovering);
                });

                test("it doesn't count as sneaking", || {
                    assert!(!app.world().get::<Stride>(body).unwrap().sneaking);
                });

                test("it no longer counts as rolling", || {
                    assert!(!app.world().get::<Stride>(body).unwrap().rolling);
                });
            });
        });

        given("a paused game", || {
            let mut app = motion_app(FlatSurface);
            let body = spawn_body(&mut app, Vec3::ZERO);
            app.world_mut().get_mut::<PlayerPosition>(body).unwrap().0 = Vec3::X;

            when("a frame runs with no time passing", || {
                app.world_mut().run_schedule(Update);

                test("nothing moves", || {
                    let moved = app.world().get::<Transform>(body).unwrap().translation;
                    assert_eq!(moved, Vec3::ZERO);
                });
            });
        });
    }
}
