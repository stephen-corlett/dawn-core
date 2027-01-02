//! Leans a body into its turns. It tips the whole rig about the ground, so the clips stay as
//! they are, and the neck takes part of it back so the head stays level.

use super::AvatarSystems;
use super::animation::{AnimationConfig, Rig};
use super::motion::{Stride, move_bodies};
use super::twist::{turned_above, twist_rigs};
use bevy::math::ops;
use bevy::prelude::*;

/// What a standard gravity is, in world units per second squared. A jump's gravity is tuned for
/// feel, and would make leans too shallow.
const GRAVITY: f32 = 9.81;

/// How far a body leans as it turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeanConfig {
    /// The share it shows of the lean that would balance the turn.
    pub strength: f32,
    /// The furthest it ever leans, in radians.
    pub most: f32,
    /// The same while it's in combat, where it keeps its guard up.
    pub most_engaged: f32,
    /// How quickly its weight catches up with a new direction, which ends the lean.
    pub catch_up: f32,
    /// How tightly it goes into a lean and comes out.
    pub smoothing: f32,
}

impl LeanConfig {
    /// The lean for a sideways pull, as a share of gravity. It eases off towards the limit.
    fn lean(&self, pull: f32, most: f32) -> f32 {
        if most <= 0.0 {
            return 0.0;
        }
        most * ops::tanh(pull * self.strength / most)
    }
}

/// How far a body is leaning to its own right, in radians.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Lean {
    pub angle: f32,
    /// The velocity its weight is still moving at.
    carried: Vec2,
}

impl Lean {
    /// Leans toward where a body's velocity is turning. A `most` of zero stands it up.
    pub(super) fn follow(
        &mut self,
        velocity: Vec2,
        facing: Quat,
        most: f32,
        config: &LeanConfig,
        delta_secs: f32,
    ) {
        self.carried
            .smooth_nudge(&velocity, config.catch_up, delta_secs);
        let pull = (velocity - self.carried) * config.catch_up / GRAVITY;
        let right = (facing * Vec3::X).xz();
        let wanted = config.lean(pull.dot(right), most);
        self.angle
            .smooth_nudge(&wanted, config.smoothing, delta_secs);
    }
}

/// How a rig stands on its body when it isn't leaning.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct Upright(pub Quat);

pub(super) struct LeanPlugin;

impl Plugin for LeanPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            lean_rigs.in_set(AvatarSystems::Move).after(move_bodies),
        );
        app.add_systems(
            PostUpdate,
            level_heads
                .after(twist_rigs)
                .before(TransformSystems::Propagate),
        );
    }
}

fn lean_rigs(
    leans: Query<&Lean, With<Stride>>,
    mut rigs: Query<(&ChildOf, &Upright, &mut Transform), With<Rig>>,
) {
    for (parent, upright, mut transform) in &mut rigs {
        if let Ok(lean) = leans.get(parent.parent()) {
            // A body faces negative Z, so leaning right turns it backward about Z.
            let rotation = Quat::from_rotation_z(-lean.angle) * upright.0;
            transform.set_if_neq(transform.with_rotation(rotation));
        }
    }
}

/// Turns the head back towards level, in the pose the animation just wrote.
pub(super) fn level_heads(
    config: Res<AnimationConfig>,
    leans: Query<&Lean, With<Stride>>,
    rigs: Query<(Entity, &ChildOf), With<Rig>>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    for (rig, parent) in &rigs {
        let body = parent.parent();
        let Ok(lean) = leans.get(body) else {
            continue;
        };
        if lean.angle.abs() < 1e-3 {
            continue;
        }
        // Parents come before their children, so each bone is turned after those above it.
        for bone in children.iter_descendants(rig) {
            let Ok(name) = names.get(bone) else {
                continue;
            };
            let mut bones = config.neck.iter();
            let Some(turn) = bones.find(|turn| turn.bone == name.as_str()) else {
                continue;
            };
            let above = turned_above(bone, body, &parents, &transforms);
            if let Ok(mut transform) = transforms.get_mut(bone) {
                let back = Quat::from_rotation_z(lean.angle * turn.share);
                transform.rotation = above.inverse() * back * above * transform.rotation;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::flinch::tests::{Skeleton, skeleton};
    use super::*;
    use bdd::spec;

    const CONFIG: LeanConfig = LeanConfig {
        strength: 0.5,
        most: 0.3,
        most_engaged: 0.2,
        catch_up: 8.0,
        smoothing: 14.0,
    };
    const FRAME_SECS: f32 = 1.0 / 60.0;
    const SPEED: f32 = 6.0;

    /// Runs at a steady speed for a second, turning left by this many radians a second, and
    /// returns the lean at the end.
    fn run(turn_rate: f32, most: f32) -> f32 {
        let mut lean = Lean::default();
        for frame in 0..60 {
            let facing = Quat::from_rotation_y(turn_rate * frame as f32 * FRAME_SECS);
            let velocity = (facing * Vec3::NEG_Z).xz() * SPEED;
            lean.follow(velocity, facing, most, &CONFIG, FRAME_SECS);
        }
        lean.angle
    }

    #[spec]
    fn leaning_into_turns() {
        given("a body at a steady run", || {
            when("it goes straight on", || {
                test("it stays upright", || {
                    assert!(run(0.0, CONFIG.most).abs() < 1e-3);
                });
            });

            when("it turns left", || {
                let gentle = run(0.5, CONFIG.most);
                let hard = run(2.0, CONFIG.most);

                test("it leans left, and further in a harder turn", || {
                    assert!(hard < gentle && gentle < -0.05, "{gentle} {hard}");
                });
            });

            when("it turns right", || {
                test("it leans right by as much", || {
                    let (left, right) = (run(1.0, CONFIG.most), run(-1.0, CONFIG.most));
                    assert!((left + right).abs() < 1e-3, "{left} {right}");
                });
            });

            when("it turns as hard as it can", || {
                let free = run(8.0, CONFIG.most);
                let engaged = run(8.0, CONFIG.most_engaged);

                test("it leans no further than its limit allows", || {
                    assert!(free.abs() <= CONFIG.most, "{free}");
                    assert!(engaged.abs() <= CONFIG.most_engaged, "{engaged}");
                });
            });

            when("it mustn't lean", || {
                test("it stays upright through a turn", || {
                    assert_eq!(run(2.0, 0.0), 0.0);
                });
            });
        });

        given("a body that turned sharply", || {
            let mut lean = Lean {
                carried: Vec2::NEG_Y * SPEED,
                ..default()
            };
            // It's going right now, and has come halfway round.
            let facing = Quat::from_rotation_y(-core::f32::consts::FRAC_PI_4);
            for _ in 0..6 {
                lean.follow(Vec2::X * SPEED, facing, 0.3, &CONFIG, FRAME_SECS);
            }
            let sharpest = lean.angle;

            when("it carries on the new way", || {
                for _ in 0..90 {
                    lean.follow(Vec2::X * SPEED, facing, 0.3, &CONFIG, FRAME_SECS);
                }

                test("it had leaned into the turn, and stands up again", || {
                    assert!(sharpest > 0.1, "{sharpest}");
                    assert!(lean.angle.abs() < 0.01, "{}", lean.angle);
                });
            });
        });
    }

    #[spec]
    fn tipping_the_rig() {
        given("a rig whose arm takes back half of a lean", || {
            let mut skeleton = skeleton();
            let (body, rig, arm) = (skeleton.body, skeleton.rig, skeleton.arm);
            let up = |skeleton: &Skeleton, bone: bool| {
                let spine = skeleton.rotation(rig) * skeleton.rotation(skeleton.spine);
                let turned = if bone {
                    spine * skeleton.rotation(arm)
                } else {
                    spine
                };
                turned * Vec3::Y
            };

            when("its body leans right for a few frames", || {
                let world = skeleton.app.world_mut();
                world.get_mut::<Lean>(body).unwrap().angle = 0.4;
                for _ in 0..3 {
                    skeleton.app.world_mut().run_schedule(Update);
                    skeleton.pose(0.0, 1.0);
                }

                test("all of it tips to the right, and nothing builds up", || {
                    let tipped = ops::asin(up(&skeleton, false).x);
                    assert!((tipped - 0.4).abs() < 1e-3, "{tipped}");
                });

                test("that arm only tips half as far", || {
                    let tipped = ops::asin(up(&skeleton, true).x);
                    assert!((tipped - 0.2).abs() < 1e-3, "{tipped}");
                });
            });
        });
    }
}
