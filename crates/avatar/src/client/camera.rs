//! A third-person camera that orbits the local player. Holding the orbit button turns
//! it, and "forward" for the player always means the way the camera faces.

use super::AvatarSystems;
use super::appearance::Avatar;
use super::motion::trail;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::math::ops;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use lightyear::prelude::*;
use movement::{MoveHeading, Surface};
use std::sync::Arc;

/// What the camera can't pass through. The game supplies it, as this module knows nothing about
/// what stands in the world.
pub trait CameraSpace: Send + Sync + 'static {
    /// The nearest point to `at` where a sphere of `radius` is clear of everything.
    fn free(&self, at: Vec3, radius: f32) -> Vec3;

    /// How far that sphere can travel from `from` toward `to` before it touches something, up to
    /// the whole way.
    fn clear_distance(&self, from: Vec3, to: Vec3, radius: f32) -> f32;
}

/// Without this resource, only the ground stops the camera.
#[derive(Resource, Clone)]
pub struct CameraObstacles(pub Arc<dyn CameraSpace>);

/// How the camera handles. The game supplies these, so they can later come from a
/// player's settings.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct CameraConfig {
    /// Held down to turn the camera with the mouse.
    pub orbit_button: MouseButton,
    pub radians_per_pixel: f32,
    /// How far one notch of the scroll wheel zooms.
    pub zoom_per_notch: f32,
    /// Which way the camera faces first. Zero faces north, and turning right makes this negative.
    pub start_yaw: f32,
    pub start_distance: f32,
    pub min_distance: f32,
    pub max_distance: f32,
    /// Radians above level. Starting positive looks down on the player.
    pub start_pitch: f32,
    pub min_pitch: f32,
    pub max_pitch: f32,
    /// The height above a player's feet that the camera looks at.
    pub focus_height: f32,
    /// Higher values follow more tightly.
    pub follow_smoothing: f32,
    pub zoom_smoothing: f32,
    /// How stiff the spring is that takes the camera back out once an obstacle is out of the way.
    /// Higher values get there sooner.
    pub return_rate: f32,
    /// The fastest it goes back out, in meters a second.
    pub return_speed: f32,
    /// The camera stays this far above the ground.
    pub ground_clearance: f32,
    /// How far the camera keeps from obstacles. It has to cover the near plane.
    pub radius: f32,
    /// How far clear of obstacles the sweep starts, which is at least `radius`. The extra lets the
    /// camera out from under an eave that the focus is up against.
    pub focus_room: f32,
    /// The local player is hidden while the camera is closer to the focus than this.
    pub hide_distance: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
struct ThirdPersonCamera {
    yaw: f32,
    pitch: f32,
    /// How far away the player has asked the camera to be.
    distance: f32,
    /// How far away it is now, on its way to `distance`.
    current_distance: f32,
    /// The point the camera is looking at. It's `None` until there's a player to find.
    focus: Option<Vec3>,
    /// The point on the player that the focus was following last frame.
    target: Option<Vec3>,
    /// How much closer obstacles are holding it than it would otherwise be.
    pulled_in: f32,
    /// How fast `pulled_in` is changing on the way back out.
    pulled_speed: f32,
    /// How far out from the sweep's start obstacles let it be last frame.
    reach: f32,
}

pub(super) struct CameraPlugin {
    pub config: CameraConfig,
}

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config);
        app.init_resource::<MoveHeading>();
        app.add_systems(PostStartup, adopt_camera);
        // Movement ticks read which way the camera faces, so it turns before they run. It
        // follows the player afterwards, once they've moved.
        app.add_systems(
            RunFixedMainLoop,
            (grab_cursor, turn_camera)
                .chain()
                .in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        );
        app.add_systems(Update, follow_local_player.in_set(AvatarSystems::Present));
    }
}

/// The longest step the return's spring takes, so that it moves the same at any frame rate.
const SPRING_STEP: f32 = 1.0 / 240.0;

/// Held in by less than this, the camera counts as all the way out.
const SETTLED: f32 = 0.01;

/// Takes over a camera if something else already made one, such as a sandbox.
fn adopt_camera(
    mut commands: Commands,
    config: Res<CameraConfig>,
    cameras: Query<Entity, With<Camera3d>>,
) {
    let camera = ThirdPersonCamera {
        yaw: config.start_yaw,
        pitch: config.start_pitch,
        distance: config.start_distance,
        current_distance: config.start_distance,
        focus: None,
        target: None,
        pulled_in: 0.0,
        pulled_speed: 0.0,
        reach: f32::INFINITY,
    };
    match cameras.iter().next() {
        Some(existing) => {
            commands.entity(existing).insert(camera);
        }
        None => {
            commands.spawn((Camera3d::default(), camera));
        }
    }
}

/// Hides the cursor and pins it in place while the player turns the camera.
fn grab_cursor(
    config: Res<CameraConfig>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let held = if buttons.just_pressed(config.orbit_button) {
        true
    } else if buttons.just_released(config.orbit_button) {
        false
    } else {
        return;
    };
    for mut cursor in &mut cursors {
        cursor.visible = !held;
        cursor.grab_mode = if held {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
    }
}

fn turn_camera(
    config: Res<CameraConfig>,
    buttons: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    scroll: Res<AccumulatedMouseScroll>,
    mut heading: ResMut<MoveHeading>,
    mut cameras: Query<&mut ThirdPersonCamera>,
) {
    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };
    if buttons.pressed(config.orbit_button) {
        let turned = motion.delta * config.radians_per_pixel;
        camera.yaw -= turned.x;
        camera.pitch = (camera.pitch + turned.y).clamp(config.min_pitch, config.max_pitch);
    }
    camera.distance = (camera.distance - scroll.delta.y * config.zoom_per_notch)
        .clamp(config.min_distance, config.max_distance);
    heading.0 = camera.yaw;
}

fn follow_local_player(
    time: Res<Time>,
    config: Res<CameraConfig>,
    surface: Res<Surface>,
    obstacles: Option<Res<CameraObstacles>>,
    mut player: Query<
        (&Transform, Option<&mut Visibility>),
        (With<Predicted>, With<Avatar>, Without<ThirdPersonCamera>),
    >,
    mut cameras: Query<(&mut ThirdPersonCamera, &mut Transform)>,
) {
    let (Ok((player, visibility)), Ok((mut camera, mut transform))) =
        (player.single_mut(), cameras.single_mut())
    else {
        return;
    };
    let delta_secs = time.delta_secs();
    let target = player.translation + Vec3::Y * config.focus_height;
    let from = camera.target.replace(target).unwrap_or(target);
    let focus = trail(
        camera.focus.unwrap_or(target),
        from,
        target,
        config.follow_smoothing,
        delta_secs,
    );
    camera.focus = Some(focus);

    let distance = camera.distance;
    camera
        .current_distance
        .smooth_nudge(&distance, config.zoom_smoothing, delta_secs);

    let above_ground = |mut position: Vec3| {
        let ground = surface.0.ground_height(position.xz());
        position.y = position.y.max(ground + config.ground_clearance);
        position
    };
    let mut position = above_ground(orbit_position(
        focus,
        camera.yaw,
        camera.pitch,
        camera.current_distance,
    ));
    if let Some(obstacles) = obstacles {
        // The focus can be under an eave or against a wall, so the sweep starts in the open.
        let start = obstacles.0.free(focus, config.focus_room);
        let clear = |to| obstacles.0.clear_distance(start, to, config.radius);
        let length = start.distance(position);
        let short = length - clear(position);
        // In at once, so that no frame is inside a wall, and back out from rest.
        if short >= camera.pulled_in {
            camera.pulled_in = short;
            camera.pulled_speed = 0.0;
        } else {
            let ThirdPersonCamera {
                pulled_in,
                pulled_speed,
                ..
            } = &mut *camera;
            spring_down(pulled_in, pulled_speed, short, &config, delta_secs);
        }
        let way = (position - start).normalize_or_zero();
        let mut out = (length - camera.pulled_in).max(0.0);
        // While it's held in, nothing takes it out faster than the return's top speed. A turn or a
        // zoom moves the far end of the sweep, which the spring alone would pass straight through.
        let mut furthest = f32::INFINITY;
        if camera.pulled_in > SETTLED {
            furthest = camera.reach + config.return_speed * delta_secs;
            out = out.min(furthest);
            camera.pulled_in = length - out;
        }
        camera.reach = out;
        position = start + way * out;
        // Coming in can take it below the ground's clearance. Lifting it mustn't put it in a roof.
        let lifted = above_ground(position);
        if lifted != position {
            let way = (lifted - start).normalize_or_zero();
            position = start + way * clear(lifted).min(furthest);
        }
    }

    let close = position.distance(focus) < config.hide_distance;
    *transform = Transform::from_translation(position);
    if close {
        // So near, looking at the focus would swing wildly, so it keeps the way it faces.
        transform.rotation = orbit_rotation(camera.yaw, camera.pitch);
    } else {
        transform.look_at(focus, Vec3::Y);
    }
    if let Some(mut visibility) = visibility {
        visibility.set_if_neq(if close {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Lowers `value` to `goal` on a critically damped spring, which starts from rest and settles
/// without passing it, no faster than the configured speed.
fn spring_down(value: &mut f32, speed: &mut f32, goal: f32, config: &CameraConfig, secs: f32) {
    let steps = (secs / SPRING_STEP).ceil();
    let step = secs / steps;
    let rate = config.return_rate;
    let decay = ops::exp(-rate * step);
    let furthest = config.return_speed * step;
    for _ in 0..steps as u32 {
        let offset = *value - goal;
        let push = (*speed + rate * offset) * step;
        let mut next = goal + (offset + push) * decay;
        *speed = (*speed - rate * push) * decay;
        if *value - next > furthest {
            next = *value - furthest;
            *speed = -config.return_speed;
        }
        // Speed left from a goal that was lower mustn't carry it past this one.
        if next <= goal {
            next = goal;
            *speed = 0.0;
        }
        *value = next;
    }
}

fn orbit_rotation(yaw: f32, pitch: f32) -> Quat {
    Quat::from_euler(EulerRot::YXZ, yaw, -pitch, 0.0)
}

/// Where a camera sits to look at `focus` from a yaw and pitch. A yaw of zero puts it
/// on the positive Z side, looking toward negative Z.
fn orbit_position(focus: Vec3, yaw: f32, pitch: f32, distance: f32) -> Vec3 {
    focus + orbit_rotation(yaw, pitch) * Vec3::Z * distance
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use core::f32::consts::FRAC_PI_2;
    use core::time::Duration;
    use movement::{FlatSurface, WalkSurface};
    use std::sync::Arc;

    const CONFIG: CameraConfig = CameraConfig {
        orbit_button: MouseButton::Right,
        radians_per_pixel: 0.01,
        zoom_per_notch: 1.0,
        start_yaw: 0.0,
        start_distance: 6.0,
        min_distance: 2.0,
        max_distance: 10.0,
        start_pitch: 0.3,
        min_pitch: -0.3,
        max_pitch: 1.0,
        focus_height: 1.5,
        follow_smoothing: 14.0,
        zoom_smoothing: 10.0,
        return_rate: 6.0,
        return_speed: 12.0,
        ground_clearance: 0.5,
        radius: 0.2,
        focus_room: 0.2,
        hide_distance: 1.0,
    };
    const FRAME: Duration = Duration::from_millis(16);

    /// Which way was forward when a tick ran.
    #[derive(Resource, Default)]
    struct HeadingAtTick(f32);

    /// Ground far above everything else.
    struct HighGround;

    impl WalkSurface for HighGround {
        fn ground_height(&self, _at: Vec2) -> f32 {
            20.0
        }

        fn push_out(&self, at: Vec2, _radius: f32) -> Vec2 {
            at
        }
    }

    fn camera_app(surface: impl WalkSurface) -> App {
        let mut app = App::new();
        app.add_plugins(CameraPlugin { config: CONFIG });
        app.insert_resource(Surface(Arc::new(surface)));
        app.insert_resource(Time::<()>::default());
        app.init_resource::<ButtonInput<MouseButton>>();
        app.init_resource::<AccumulatedMouseMotion>();
        app.init_resource::<AccumulatedMouseScroll>();
        app.world_mut().run_schedule(PostStartup);
        app.world_mut().flush();
        app
    }

    fn run_frames(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.world_mut().resource_mut::<Time>().advance_by(FRAME);
            app.world_mut().run_schedule(RunFixedMainLoop);
            app.world_mut().run_schedule(Update);
        }
    }

    fn state(app: &mut App) -> ThirdPersonCamera {
        *app.world_mut()
            .query::<&ThirdPersonCamera>()
            .single(app.world())
            .expect("there is one camera")
    }

    fn transform(app: &mut App) -> Transform {
        *app.world_mut()
            .query_filtered::<&Transform, With<ThirdPersonCamera>>()
            .single(app.world())
            .expect("there is one camera")
    }

    fn spawn_player(app: &mut App, position: Vec3) -> Entity {
        app.world_mut()
            .spawn((Avatar, Predicted, Transform::from_translation(position)))
            .id()
    }

    fn set_mouse(app: &mut App, delta: Vec2) {
        app.world_mut()
            .resource_mut::<AccumulatedMouseMotion>()
            .delta = delta;
    }

    fn drag_mouse(app: &mut App, delta: Vec2) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(CONFIG.orbit_button);
        set_mouse(app, delta);
        run_frames(app, 1);
    }

    fn scroll(app: &mut App, notches: f32) {
        app.world_mut()
            .resource_mut::<AccumulatedMouseScroll>()
            .delta
            .y = notches;
        run_frames(app, 1);
    }

    #[spec]
    fn orbiting() {
        given("a focus point", || {
            let focus = Vec3::new(0.0, 2.0, 0.0);

            when("the camera has no yaw or pitch", || {
                let position = orbit_position(focus, 0.0, 0.0, 5.0);

                test("it sits behind the player on positive Z", || {
                    assert!(position.distance(Vec3::new(0.0, 2.0, 5.0)) < 0.001);
                });
            });

            when("the camera has positive pitch", || {
                let position = orbit_position(focus, 0.0, 0.5, 5.0);

                test("it looks down from above", || {
                    assert!(position.y > focus.y);
                });
            });

            when("the camera has a quarter turn of yaw", || {
                let position = orbit_position(focus, FRAC_PI_2, 0.0, 5.0);

                test("it swings around to positive X", || {
                    assert!(position.distance(Vec3::new(5.0, 2.0, 0.0)) < 0.001);
                });
            });

            when("the camera pitches and turns", || {
                let position = orbit_position(focus, 1.0, 0.7, 5.0);

                test("it keeps its distance", || {
                    assert!((position.distance(focus) - 5.0).abs() < 0.001);
                });
            });
        });
    }

    #[spec]
    fn following_steadily() {
        given("a player running past at a steady speed", || {
            let mut app = camera_app(FlatSurface);
            let player = spawn_player(&mut app, Vec3::ZERO);

            when("some frames take longer than others", || {
                let mut trailing = Vec::new();
                for frame in 0..200 {
                    let secs = [0.009, 0.013, 0.012, 0.016][frame % 4];
                    let mut body = app.world_mut().get_mut::<Transform>(player).unwrap();
                    body.translation.x += 6.0 * secs;
                    let body = body.translation.x;
                    app.world_mut()
                        .resource_mut::<Time>()
                        .advance_by(Duration::from_secs_f32(secs));
                    app.world_mut().run_schedule(Update);
                    trailing.push(body - transform(&mut app).translation.x);
                }
                let settled = trailing.split_off(100);

                test("they stay in the same place on the screen", || {
                    for distance in &settled {
                        assert!((distance - settled[0]).abs() < 0.002, "{settled:?}");
                    }
                });
            });
        });
    }

    #[spec]
    fn adopting_a_camera() {
        given("a game with no camera", || {
            let mut app = camera_app(FlatSurface);

            when("it starts", || {
                let camera = state(&mut app);

                test("one appears at the configured distance and pitch", || {
                    assert_eq!(camera.distance, CONFIG.start_distance);
                    assert_eq!(camera.pitch, CONFIG.start_pitch);
                });
            });
        });

        given("a game that starts the camera facing east", || {
            let mut app = App::new();
            app.add_plugins(CameraPlugin {
                config: CameraConfig {
                    start_yaw: -FRAC_PI_2,
                    ..CONFIG
                },
            });

            when("it starts", || {
                app.world_mut().run_schedule(PostStartup);
                app.world_mut().flush();
                let camera = state(&mut app);

                test("the camera faces that way", || {
                    assert_eq!(camera.yaw, -FRAC_PI_2);
                });
            });
        });

        given("a sandbox that already made a camera", || {
            let mut app = App::new();
            app.add_plugins(CameraPlugin { config: CONFIG });
            let existing = app.world_mut().spawn(Camera3d::default()).id();

            when("it starts", || {
                app.world_mut().run_schedule(PostStartup);
                app.world_mut().flush();
                let mut cameras = app.world_mut().query::<&Camera3d>();

                test("that camera is taken over", || {
                    assert!(app.world().get::<ThirdPersonCamera>(existing).is_some());
                });

                test("no second camera appears", || {
                    assert_eq!(cameras.iter(app.world()).count(), 1);
                });
            });
        });
    }

    #[spec]
    fn turning_with_the_mouse() {
        given(
            "a player moving the mouse without holding the button",
            || {
                let mut app = camera_app(FlatSurface);
                set_mouse(&mut app, Vec2::new(50.0, 0.0));

                when("a frame runs", || {
                    run_frames(&mut app, 1);

                    test("the camera doesn't turn", || {
                        assert_eq!(state(&mut app).yaw, 0.0);
                    });
                });
            },
        );

        given("a player holding the orbit button", || {
            let mut app = camera_app(FlatSurface);

            when("they drag right", || {
                drag_mouse(&mut app, Vec2::new(100.0, 0.0));

                test("the camera turns right", || {
                    assert_eq!(state(&mut app).yaw, -1.0);
                });

                test("forward now means where the camera faces", || {
                    assert_eq!(app.world().resource::<MoveHeading>().0, -1.0);
                });
            });

            when("they drag right in a frame that also runs a tick", || {
                app.init_resource::<HeadingAtTick>();
                app.add_systems(
                    FixedUpdate,
                    |heading: Res<MoveHeading>, mut seen: ResMut<HeadingAtTick>| {
                        seen.0 = heading.0;
                    },
                );
                app.add_systems(
                    RunFixedMainLoop,
                    (|world: &mut World| world.run_schedule(FixedUpdate))
                        .in_set(RunFixedMainLoopSystems::FixedMainLoop),
                );
                drag_mouse(&mut app, Vec2::new(100.0, 0.0));

                test("the tick already uses the new heading", || {
                    assert_eq!(app.world().resource::<HeadingAtTick>().0, -1.0);
                });
            });

            when("they drag down", || {
                drag_mouse(&mut app, Vec2::new(0.0, 10.0));

                test("the camera rises to look further down", || {
                    assert!(state(&mut app).pitch > CONFIG.start_pitch);
                });
            });

            when("they drag too far", || {
                drag_mouse(&mut app, Vec2::new(0.0, 1000.0));

                test("the pitch stops at its limit", || {
                    assert_eq!(state(&mut app).pitch, CONFIG.max_pitch);
                });
            });
        });

        given("a primary window", || {
            let mut app = camera_app(FlatSurface);
            let window = app
                .world_mut()
                .spawn((PrimaryWindow, CursorOptions::default()))
                .id();

            when("the orbit button goes down", || {
                drag_mouse(&mut app, Vec2::ZERO);
                let cursor = app.world().get::<CursorOptions>(window).unwrap();

                test("the cursor hides and stays put", || {
                    assert!(!cursor.visible);
                    assert_eq!(cursor.grab_mode, CursorGrabMode::Locked);
                });
            });

            when("the orbit button comes back up", || {
                drag_mouse(&mut app, Vec2::ZERO);
                let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
                buttons.clear();
                buttons.release(CONFIG.orbit_button);
                run_frames(&mut app, 1);
                let cursor = app.world().get::<CursorOptions>(window).unwrap();

                test("the cursor comes back", || {
                    assert!(cursor.visible);
                    assert_eq!(cursor.grab_mode, CursorGrabMode::None);
                });
            });
        });
    }

    /// Runs the return from `from` to nothing for two seconds, and records every frame.
    fn returning(from: f32, frame: f32) -> Vec<f32> {
        let (mut value, mut speed) = (from, 0.0);
        (0..(2.0 / frame).round() as u32)
            .map(|_| {
                spring_down(&mut value, &mut speed, 0.0, &CONFIG, frame);
                value
            })
            .collect()
    }

    #[spec]
    fn going_back_out() {
        given("a camera held six meters in", || {
            let frame = 1.0 / 144.0;
            let path = returning(6.0, frame);

            when("the obstacle is gone", || {
                test("it starts slowly", || {
                    assert!((6.0 - path[0]) / frame < 2.0, "{}", path[0]);
                });

                test("it never passes where it's going", || {
                    assert!(path.windows(2).all(|pair| pair[1] <= pair[0]));
                    assert!(path.iter().all(|&value| value >= 0.0));
                });

                test("it's nearly there within a second", || {
                    assert!(path[143] < 0.3, "{}", path[143]);
                });
            });
        });

        given("a camera held a long way in", || {
            let frame = 0.05;
            let path = returning(13.0, frame);

            when("the obstacle is gone", || {
                test("it keeps to its top speed, and reaches it", || {
                    let speeds = path.windows(2).map(|pair| (pair[0] - pair[1]) / frame);
                    let fastest = speeds.fold(0.0, f32::max);
                    assert!((fastest - CONFIG.return_speed).abs() < 0.01, "{fastest}");
                });
            });
        });

        given("the same return at two frame rates", || {
            let slow = returning(13.0, 1.0 / 30.0);
            let fast = returning(13.0, 1.0 / 144.0);

            when("each has run for the same time", || {
                test("they're in the same place", || {
                    for sixth in 1..12_usize {
                        let (slow, fast) = (slow[sixth * 5 - 1], fast[sixth * 24 - 1]);
                        assert!((slow - fast).abs() < 0.05, "{sixth}: {slow} {fast}");
                    }
                });
            });
        });

        given(
            "a return already moving when its goal comes up to meet it",
            || {
                let (mut value, mut speed) = (3.0, -12.0);

                when("a long frame runs", || {
                    spring_down(&mut value, &mut speed, 2.9, &CONFIG, 0.05);

                    test("it stops at the goal", || {
                        assert_eq!((value, speed), (2.9, 0.0));
                    });
                });
            },
        );
    }

    #[spec]
    fn zooming() {
        given("a camera at its starting distance", || {
            let mut app = camera_app(FlatSurface);

            when("the wheel scrolls up", || {
                scroll(&mut app, 2.0);

                test("it asks to come closer", || {
                    assert_eq!(state(&mut app).distance, CONFIG.start_distance - 2.0);
                });
            });

            when("the wheel scrolls too far out", || {
                scroll(&mut app, -100.0);

                test("it stops at its limit", || {
                    assert_eq!(state(&mut app).distance, CONFIG.max_distance);
                });
            });

            when("the wheel scrolls too far in", || {
                scroll(&mut app, 100.0);

                test("it stops at its limit", || {
                    assert_eq!(state(&mut app).distance, CONFIG.min_distance);
                });
            });
        });
    }

    #[spec]
    fn following() {
        given("a local player", || {
            let mut app = camera_app(FlatSurface);
            let start = Vec3::new(10.0, 0.0, -4.0);
            spawn_player(&mut app, start);

            when("a frame runs", || {
                run_frames(&mut app, 1);
                let camera = transform(&mut app);
                let focus = start + Vec3::Y * CONFIG.focus_height;

                test("the camera looks at the player", || {
                    let toward = (focus - camera.translation).normalize();
                    assert!(camera.forward().as_vec3().distance(toward) < 0.001);
                });

                test("the camera sits at its distance", || {
                    assert!((camera.translation.distance(focus) - 6.0).abs() < 0.001);
                });
            });
        });

        given("a local player who moves suddenly", || {
            let mut app = camera_app(FlatSurface);
            let player = spawn_player(&mut app, Vec3::ZERO);
            run_frames(&mut app, 1);
            let before = transform(&mut app).translation;
            app.world_mut()
                .get_mut::<Transform>(player)
                .unwrap()
                .translation
                .x = 10.0;

            when("one frame runs", || {
                run_frames(&mut app, 1);
                let moved = transform(&mut app).translation.x - before.x;

                test("the camera eases after them", || {
                    assert!(moved > 0.0 && moved < 10.0, "moved {moved}");
                });
            });
        });

        given("ground higher than the camera wants to be", || {
            let mut app = camera_app(HighGround);
            spawn_player(&mut app, Vec3::ZERO);

            when("a frame runs", || {
                run_frames(&mut app, 1);

                test("the camera stays above the ground", || {
                    let height = transform(&mut app).translation.y;
                    assert_eq!(height, 20.0 + CONFIG.ground_clearance);
                });
            });
        });

        given("no local player yet", || {
            let mut app = camera_app(FlatSurface);

            when("a frame runs", || {
                run_frames(&mut app, 1);

                test("the camera has nothing to look at", || {
                    assert_eq!(state(&mut app).focus, None);
                });
            });
        });
    }

    /// A wall across the world, square to Z. The camera stays on the near side of `z`.
    struct FlatWall(std::sync::Mutex<f32>);

    impl CameraSpace for Arc<FlatWall> {
        fn free(&self, at: Vec3, radius: f32) -> Vec3 {
            at.with_z(at.z.min(*self.0.lock().unwrap() - radius))
        }

        fn clear_distance(&self, from: Vec3, to: Vec3, radius: f32) -> f32 {
            let face = *self.0.lock().unwrap() - radius;
            let share = if to.z > face {
                ((face - from.z) / (to.z - from.z)).max(0.0)
            } else {
                1.0
            };
            from.distance(to) * share
        }
    }

    /// A level camera behind a player at the origin, with a wall `behind` them.
    fn walled_app(behind: f32) -> (App, Arc<FlatWall>, Entity) {
        let mut app = camera_app(FlatSurface);
        let wall = Arc::new(FlatWall(behind.into()));
        app.insert_resource(CameraObstacles(Arc::new(wall.clone())));
        let player = spawn_player(&mut app, Vec3::ZERO);
        app.world_mut()
            .entity_mut(player)
            .insert(Visibility::default());
        (app, wall, player)
    }

    #[spec]
    fn staying_out_of_obstacles() {
        given(
            "a wall between the player and where the camera wants to be",
            || {
                let (mut app, wall, player) = walled_app(3.0);

                when("one frame runs", || {
                    run_frames(&mut app, 1);
                    let camera = transform(&mut app).translation;

                    test("the camera is already in front of the wall", || {
                        assert!((camera.z - 2.8).abs() < 0.001, "{camera}");
                    });

                    test("the chosen zoom is kept", || {
                        assert_eq!(state(&mut app).distance, CONFIG.start_distance);
                    });

                    test("the player stays in view", || {
                        let shown = app.world().get::<Visibility>(player);
                        assert_eq!(shown, Some(&Visibility::Inherited));
                    });
                });

                when("the wall goes away", || {
                    run_frames(&mut app, 1);
                    let held = transform(&mut app).translation.z;
                    *wall.0.lock().unwrap() = 100.0;
                    run_frames(&mut app, 1);
                    let first = transform(&mut app).translation.z;
                    run_frames(&mut app, 200);
                    let settled = transform(&mut app);

                    test("the camera eases back rather than jumping", || {
                        assert!(first > held && first < held + 1.5, "{held} {first}");
                    });

                    test("it returns to the chosen distance", || {
                        let focus = Vec3::Y * CONFIG.focus_height;
                        let distance = settled.translation.distance(focus);
                        assert!((distance - 6.0).abs() < 0.01, "{distance}");
                    });
                });
            },
        );

        given(
            "a camera held in while the player zooms all the way out",
            || {
                let (mut app, wall, _player) = walled_app(1.0);
                run_frames(&mut app, 1);
                *wall.0.lock().unwrap() = 100.0;

                when("the obstacle goes at the same moment", || {
                    let mut before = transform(&mut app).translation.z;
                    scroll(&mut app, -100.0);
                    let mut fastest = 0.0_f32;
                    for _ in 0..200 {
                        let now = transform(&mut app).translation.z;
                        fastest = fastest.max((now - before) / FRAME.as_secs_f32());
                        before = now;
                        run_frames(&mut app, 1);
                    }

                    test("it never goes out faster than its top speed", || {
                        assert!(fastest <= CONFIG.return_speed + 0.01, "{fastest}");
                    });
                });
            },
        );

        given("a camera on its way back out", || {
            let (mut app, wall, _player) = walled_app(3.0);
            run_frames(&mut app, 1);
            *wall.0.lock().unwrap() = 100.0;
            run_frames(&mut app, 10);

            when("something gets in the way again", || {
                *wall.0.lock().unwrap() = 2.0;
                run_frames(&mut app, 1);

                test("it's in at once, and at rest", || {
                    let camera = transform(&mut app).translation;
                    assert!((camera.z - 1.8).abs() < 0.001, "{camera}");
                    assert_eq!(state(&mut app).pulled_speed, 0.0);
                });
            });
        });

        given("a wall right at the player's back", || {
            let (mut app, wall, player) = walled_app(0.5);

            when("a frame runs", || {
                run_frames(&mut app, 1);
                let camera = transform(&mut app);
                let shown = *app.world().get::<Visibility>(player).unwrap();

                test("the player is hidden", || {
                    assert_eq!(shown, Visibility::Hidden);
                });

                test("the camera still faces the way it did", || {
                    let wanted = orbit_rotation(0.0, CONFIG.start_pitch);
                    assert!(camera.rotation.angle_between(wanted) < 0.001);
                });
            });

            when("there's room again", || {
                run_frames(&mut app, 1);
                *wall.0.lock().unwrap() = 100.0;
                run_frames(&mut app, 100);

                test("the player is shown", || {
                    let shown = app.world().get::<Visibility>(player);
                    assert_eq!(shown, Some(&Visibility::Inherited));
                });
            });
        });

        given("a focus point that starts inside a wall", || {
            let (mut app, _wall, _player) = walled_app(-0.1);

            when("a frame runs", || {
                run_frames(&mut app, 1);
                let camera = transform(&mut app).translation;

                test("the camera stays on the near side", || {
                    assert!(camera.z <= -0.29, "{camera}");
                });
            });
        });

        given("ground that lifts the camera over a wall's face", || {
            let (mut app, _wall, _player) = walled_app(3.0);
            app.insert_resource(Surface(Arc::new(HighGround)));

            when("a frame runs", || {
                run_frames(&mut app, 1);
                let camera = transform(&mut app).translation;

                test("it's still in front of the wall", || {
                    assert!(camera.z <= 2.801, "{camera}");
                });
            });
        });
    }
}
