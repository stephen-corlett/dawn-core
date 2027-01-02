//! Turns the chest to a swing's aim while the legs run another way. Like the flinch, it turns
//! the pose the animation just wrote, so the clips stay as they are and nothing builds up.

use super::animation::{AnimationConfig, Rig};
use super::motion::{MotionConfig, Stride};
use super::swing::Swing;
use bevy::app::AnimationSystems;
use bevy::math::ops;
use bevy::prelude::*;
use core::f32::consts::{PI, TAU};

/// The bones between a body's hips and its chest, and how far they can turn.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Waist {
    pub bones: Vec<Turn>,
    /// How far the chest can turn from the hips, in radians, counting the turn that the
    /// clip already has.
    pub limit: f32,
}

impl Waist {
    /// How much of a turn there's room for on top of the clip's own.
    fn room(&self, coil: f32, turn: f32) -> f32 {
        let turned = (coil + turn).clamp(-self.limit, self.limit) - coil;
        // A clip that's past the limit by itself is left as it is.
        turned.clamp(turn.min(0.0), turn.max(0.0))
    }
}

/// A bone that takes part of a turn.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub bone: String,
    /// How much of the turn it adds to the bones below it. The shares should add up to one.
    pub share: f32,
}

/// How far a body's chest is turned from its feet, in radians around the up axis.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Twist(pub f32);

impl Twist {
    /// Eases toward what a swing that has the body asks for, or back to straight.
    pub(super) fn follow(&mut self, swing: Option<&Swing>, config: &MotionConfig, delta_secs: f32) {
        let (wanted, smoothing) = match swing {
            // Angles on the XZ plane run the other way from a turn about Y.
            Some(swing) => (
                -swing.going.angle_to(swing.direction),
                config.swing_turn_smoothing,
            ),
            None => (0.0, config.turn_smoothing),
        };
        self.0.smooth_nudge(&wanted, smoothing, delta_secs);
    }
}

pub(super) struct TwistPlugin;

impl Plugin for TwistPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            twist_rigs
                .after(AnimationSystems)
                .before(TransformSystems::Propagate),
        );
    }
}

/// How a bone's parent is turned from the body it belongs to.
pub(super) fn turned_above(
    bone: Entity,
    body: Entity,
    parents: &Query<&ChildOf>,
    transforms: &Query<&mut Transform>,
) -> Quat {
    parents
        .iter_ancestors(bone)
        .take_while(|&ancestor| ancestor != body)
        .filter_map(|ancestor| transforms.get(ancestor).ok())
        .fold(Quat::IDENTITY, |turned, transform| {
            transform.rotation * turned
        })
}

pub(super) fn twist_rigs(
    config: Res<AnimationConfig>,
    twists: Query<&Twist, With<Stride>>,
    rigs: Query<(Entity, &ChildOf), With<Rig>>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    for (rig, parent) in &rigs {
        let body = parent.parent();
        let Ok(twist) = twists.get(body) else {
            continue;
        };
        if twist.0.abs() < 1e-3 {
            continue;
        }
        // Each part a body wears has a skeleton of its own, in the same pose as the others.
        for &part in children.get(rig).into_iter().flatten() {
            let waist: Vec<_> = core::iter::once(part)
                .chain(children.iter_descendants(part))
                .filter_map(|bone| {
                    let name = names.get(bone).ok()?;
                    let mut bones = config.waist.bones.iter();
                    let turn = bones.find(|turn| turn.bone == name.as_str())?;
                    Some((bone, turn.share))
                })
                .collect();
            // A bone's own Y axis runs along it, so its turn about that is its part of the coil.
            let coil = waist
                .iter()
                .filter_map(|&(bone, _)| transforms.get(bone).ok())
                .map(|bone| 2.0 * ops::atan2(bone.rotation.y, bone.rotation.w))
                .map(|turn| (turn + PI).rem_euclid(TAU) - PI)
                .sum();
            let turn = config.waist.room(coil, twist.0);
            // Parents come before their children, so each bone is turned after those above it.
            for (bone, share) in waist {
                let above = turned_above(bone, body, &parents, &transforms);
                if let Ok(mut transform) = transforms.get_mut(bone) {
                    let turned = Quat::from_rotation_y(turn * share);
                    transform.rotation = above.inverse() * turned * above * transform.rotation;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::flinch::tests::skeleton;
    use super::*;
    use bdd::spec;
    use core::f32::consts::FRAC_PI_4;

    #[spec]
    fn room_to_turn() {
        given("a waist that can turn one radian", || {
            let waist = Waist {
                bones: Vec::new(),
                limit: 1.0,
            };

            when("the clip and the turn together stay inside that", || {
                test("the whole turn fits", || {
                    assert_eq!(waist.room(0.25, 0.5), 0.5);
                    assert_eq!(waist.room(-0.75, 1.5), 1.5);
                });
            });

            when("together they go past it", || {
                test("only what's left of it fits", || {
                    assert_eq!(waist.room(0.75, 0.5), 0.25);
                    assert_eq!(waist.room(-0.75, -0.5), -0.25);
                });
            });

            when("the clip is past it by itself", || {
                test("the clip is left as it is", || {
                    assert_eq!(waist.room(1.5, 0.5), 0.0);
                    assert_eq!(waist.room(1.5, -0.25), -0.25);
                });
            });
        });
    }

    #[spec]
    fn turning_the_chest() {
        given("a rig whose spine takes half of a turn", || {
            let mut skeleton = skeleton();
            let (body, spine, arm) = (skeleton.body, skeleton.spine, skeleton.arm);

            when("its body is straight", || {
                skeleton.pose(0.0, 1.0);

                test("its pose is left alone", || {
                    assert_eq!(skeleton.rotation(spine), Quat::IDENTITY);
                });
            });

            when("its chest is turned from its feet for a few frames", || {
                let world = skeleton.app.world_mut();
                world.get_mut::<Twist>(body).unwrap().0 = FRAC_PI_4;
                for _ in 0..3 {
                    skeleton.pose(0.0, 1.0);
                }

                test(
                    "the spine turns by its share, and nothing builds up",
                    || {
                        let half = Quat::from_rotation_y(FRAC_PI_4 * 0.5);
                        assert!(skeleton.rotation(spine).angle_between(half) < 1e-3);
                    },
                );

                test("other bones only go with it", || {
                    assert_eq!(skeleton.rotation(arm), Quat::IDENTITY);
                });
            });

            when(
                "the clip has coiled it already, and it wears a second part",
                || {
                    // The skeleton's waist stops at one radian.
                    let coil = Quat::from_rotation_y(0.75);
                    let world = skeleton.app.world_mut();
                    let rig = world.get::<ChildOf>(spine).unwrap().parent();
                    let worn = world
                        .spawn((Name::new("spine"), ChildOf(rig), Transform::default()))
                        .id();
                    world.get_mut::<Twist>(body).unwrap().0 = 0.5;
                    for bone in [spine, worn] {
                        world.get_mut::<Transform>(bone).unwrap().rotation = coil;
                    }
                    world.run_schedule(PostUpdate);

                    test("both parts turn alike, by what room there is", || {
                        let turned = Quat::from_rotation_y(0.75 + 0.25 * 0.5);
                        for bone in [spine, worn] {
                            let off = skeleton.rotation(bone).angle_between(turned);
                            assert!(off < 1e-3, "{off}");
                        }
                    });
                },
            );
        });
    }
}
