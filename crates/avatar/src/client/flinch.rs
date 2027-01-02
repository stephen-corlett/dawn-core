//! Lets the upper body take a landing while the legs carry on with their gait. It bends the
//! pose the animation just wrote, so the clips stay as they are and nothing builds up.

use super::animation::{AnimationConfig, Rig};
use super::lean::level_heads;
use super::motion::Stride;
use super::twist::turned_above;
use bevy::prelude::*;

/// How hard a landing shows, and which bones show it.
#[derive(Clone, Debug, PartialEq)]
pub struct FlinchConfig {
    /// A landing no faster than this, in world units per second, doesn't show.
    pub soft_speed: f32,
    /// A landing this fast or faster shows in full.
    pub hard_speed: f32,
    /// How long the hit takes to reach its deepest.
    pub in_secs: f32,
    /// How long the body then takes to recover.
    pub out_secs: f32,
    /// Bones that tip forward.
    pub bends: Vec<Bend>,
    /// Arm bones that fall towards hanging straight down.
    pub drops: Vec<ArmDrop>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bend {
    pub bone: String,
    /// How far a full hit tips the bone forward, in radians.
    pub angle: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ArmDrop {
    pub bone: String,
    /// The joint at the bone's far end, which gives its direction.
    pub end: String,
    /// The share of the way to hanging that a full hit takes it.
    pub share: f32,
}

impl FlinchConfig {
    /// How much of the hit a fall at this speed gives, from none to all of it.
    pub(super) fn strength(&self, impact: f32) -> f32 {
        ((impact - self.soft_speed) / (self.hard_speed - self.soft_speed)).clamp(0.0, 1.0)
    }

    /// How deep the hit is, this long after touching down.
    fn depth(&self, since_landing: f32) -> f32 {
        if since_landing < self.in_secs {
            return since_landing / self.in_secs;
        }
        let left = 1.0 - ((since_landing - self.in_secs) / self.out_secs).min(1.0);
        left * left * (3.0 - 2.0 * left)
    }
}

/// How much of the hit a rig is letting through. It eases, so that a change of pose never snaps.
#[derive(Component, Default)]
struct Flinch {
    open: f32,
}

pub(super) struct FlinchPlugin;

impl Plugin for FlinchPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            flinch_rigs
                .after(level_heads)
                .before(TransformSystems::Propagate),
        );
    }
}

fn flinch_rigs(
    mut commands: Commands,
    time: Res<Time>,
    config: Res<AnimationConfig>,
    strides: Query<&Stride>,
    mut rigs: Query<(Entity, &ChildOf, &Rig, Option<&mut Flinch>)>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    mut transforms: Query<&mut Transform>,
) {
    let flinch = &config.flinch;
    for (rig, parent, pose, state) in &mut rigs {
        let body = parent.parent();
        let Ok(stride) = strides.get(body) else {
            continue;
        };
        let Some(mut state) = state else {
            commands.entity(rig).insert(Flinch::default());
            continue;
        };
        let target = if pose.can_flinch() { 1.0 } else { 0.0 };
        // On touching down there's nothing to ease from.
        let step = if stride.since_landing == 0.0 {
            1.0
        } else {
            time.delta_secs() / config.fade_secs
        };
        state.open += (target - state.open).clamp(-step, step);
        let weight =
            state.open * flinch.strength(stride.impact) * flinch.depth(stride.since_landing);
        if weight <= 0.0 {
            continue;
        }
        // Parents come before their children, so each bone is turned after those above it.
        for bone in children.iter_descendants(rig) {
            let Ok(name) = names.get(bone) else {
                continue;
            };
            let bend = flinch.bends.iter().find(|bend| bend.bone == name.as_str());
            let drop = flinch.drops.iter().find(|arm| arm.bone == name.as_str());
            if bend.is_none() && drop.is_none() {
                continue;
            }
            let above = turned_above(bone, body, &parents, &transforms);
            let Ok(local) = transforms.get(bone).map(|transform| transform.rotation) else {
                continue;
            };
            let turn = match (bend, drop) {
                // The body faces negative Z, so forward is a negative turn about X.
                (Some(bend), _) => Quat::from_rotation_x(-bend.angle * weight),
                (None, Some(arm)) => {
                    let end = children.get(bone).into_iter().flatten().find(|&&child| {
                        names.get(child).is_ok_and(|name| name.as_str() == arm.end)
                    });
                    let Some(along) = end
                        .and_then(|&end| transforms.get(end).ok())
                        .and_then(|end| (above * local * end.translation).try_normalize())
                    else {
                        continue;
                    };
                    let hanging = Quat::from_rotation_arc(along, Vec3::NEG_Y);
                    Quat::IDENTITY.slerp(hanging, arm.share * weight)
                }
                (None, None) => continue,
            };
            if let Ok(mut transform) = transforms.get_mut(bone) {
                transform.rotation = above.inverse() * turn * above * local;
            }
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use bdd::spec;
    use core::f32::consts::PI;
    use core::time::Duration;

    fn config() -> FlinchConfig {
        FlinchConfig {
            soft_speed: 3.0,
            hard_speed: 7.0,
            in_secs: 0.05,
            out_secs: 0.25,
            bends: vec![Bend {
                bone: "spine".into(),
                angle: 0.4,
            }],
            drops: vec![ArmDrop {
                bone: "arm".into(),
                end: "hand".into(),
                share: 0.5,
            }],
        }
    }

    #[spec]
    fn strength_and_depth() {
        given("a flinch", || {
            let config = config();

            when("a body only steps down", || {
                test("nothing shows", || {
                    assert_eq!(config.strength(2.0), 0.0);
                });
            });

            when("a body hops", || {
                test("a little shows", || {
                    assert_eq!(config.strength(4.0), 0.25);
                });
            });

            when("a body falls a long way", || {
                test("it shows in full and no more", || {
                    assert_eq!(config.strength(20.0), 1.0);
                });
            });

            when("it touches down", || {
                test("the hit builds up", || {
                    assert_eq!(config.depth(0.0), 0.0);
                    assert_eq!(config.depth(0.025), 0.5);
                    assert_eq!(config.depth(0.05), 1.0);
                });
            });

            when("the hit has passed", || {
                test("the body has recovered", || {
                    assert!(config.depth(0.2) < 1.0);
                    assert_eq!(config.depth(1.0), 0.0);
                });
            });
        });
    }

    pub struct Skeleton {
        pub app: App,
        pub body: Entity,
        pub rig: Entity,
        pub spine: Entity,
        pub arm: Entity,
        hand: Entity,
    }

    /// A rig turned to face the other way, as the models are, with a spine holding an arm that
    /// points sideways.
    pub fn skeleton() -> Skeleton {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<AnimationClip>();
        app.init_asset::<AnimationGraph>();
        app.insert_resource(Time::<()>::default());
        app.insert_resource(AnimationConfig {
            library: "clips.glb".into(),
            clips: super::super::ClipIndices {
                idle: 0,
                sneak_idle: 1,
                sneak: 2,
                walk: 3,
                run: 4,
                roll: 5,
                jump_start: 6,
                falling: 7,
                guard: None,
                guard_run: None,
                pivots: None,
                guard_pivots: None,
                cuts: Vec::new(),
                landing: 8,
            },
            sneak_clip: GAIT,
            walk_clip: GAIT,
            run_clip: GAIT,
            guard_run_clip: GAIT,
            walk_below: 0.5,
            jump_rate: 1.0,
            lunge_rate: 1.0,
            rollout_rate: 1.0,
            fade_secs: 0.1,
            stop_fade_secs: 0.4,
            jump_fade_secs: 0.05,
            fall_fade_secs: 0.2,
            moving_speed: 0.3,
            guard_fade_secs: 0.4,
            chain_fade_secs: 0.05,
            pivot_fade_secs: 0.06,
            waist: super::super::Waist {
                bones: vec![super::super::Turn {
                    bone: "spine".into(),
                    share: 0.5,
                }],
                limit: 1.0,
            },
            neck: vec![super::super::Turn {
                bone: "arm".into(),
                share: 0.5,
            }],
            flinch: config(),
        });
        app.add_plugins((
            super::super::twist::TwistPlugin,
            super::super::lean::LeanPlugin,
            FlinchPlugin,
        ));
        let world = app.world_mut();
        let body = world
            .spawn((Stride::default(), Transform::from_xyz(1.0, 0.0, 0.0)))
            .id();
        let turned = Transform::from_rotation(Quat::from_rotation_y(PI));
        let rig = world
            .spawn((
                ChildOf(body),
                Rig::default(),
                super::super::lean::Upright(turned.rotation),
                turned,
            ))
            .id();
        let joint = |world: &mut World, name: &str, parent: Entity, at: Vec3| {
            let at = Transform::from_translation(at);
            world
                .spawn((Name::new(name.to_owned()), ChildOf(parent), at))
                .id()
        };
        let spine = joint(world, "spine", rig, Vec3::Y);
        let arm = joint(world, "arm", spine, Vec3::Y);
        let hand = joint(world, "hand", arm, Vec3::X);
        // Models also carry joints with no name.
        world.spawn((ChildOf(spine), Transform::default()));
        Skeleton {
            app,
            body,
            rig,
            spine,
            arm,
            hand,
        }
    }

    const GAIT: super::super::GaitClip = super::super::GaitClip {
        speed: 1.0,
        slowest_rate: 0.5,
        fastest_rate: 2.0,
        step_offset: 0.0,
    };

    impl Skeleton {
        /// Runs a frame this long after a landing at this speed, from a fresh animated pose.
        pub fn pose(&mut self, impact: f32, since_landing: f32) {
            let world = self.app.world_mut();
            let mut stride = world.get_mut::<Stride>(self.body).unwrap();
            stride.impact = impact;
            stride.since_landing = since_landing;
            for bone in [self.spine, self.arm] {
                world.get_mut::<Transform>(bone).unwrap().rotation = Quat::IDENTITY;
            }
            world
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(100));
            world.run_schedule(PostUpdate);
        }

        pub fn rotation(&self, bone: Entity) -> Quat {
            self.app.world().get::<Transform>(bone).unwrap().rotation
        }

        /// How far the body's up direction tips forward, as the spine carries it.
        fn lean(&self) -> f32 {
            let up = Quat::from_rotation_y(PI) * self.rotation(self.spine) * Vec3::Y;
            (-up.z).asin()
        }

        /// How high the hand is above the elbow.
        fn hand_height(&self) -> f32 {
            (self.rotation(self.spine) * self.rotation(self.arm) * Vec3::X).y
        }
    }

    #[spec]
    fn taking_a_landing() {
        given("a running body", || {
            let mut skeleton = skeleton();
            skeleton.pose(0.0, 1.0);

            when("it lands hard", || {
                skeleton.pose(9.0, 0.0);
                skeleton.pose(9.0, 0.05);

                test("its spine tips forward", || {
                    assert!((skeleton.lean() - 0.4).abs() < 0.001, "{}", skeleton.lean());
                });

                test("its arm drops", || {
                    assert!(skeleton.hand_height() < -0.5, "{}", skeleton.hand_height());
                });
            });

            when("the hit has passed", || {
                skeleton.pose(9.0, 1.0);

                test("the animated pose is left alone", || {
                    assert_eq!(skeleton.rotation(skeleton.spine), Quat::IDENTITY);
                    assert_eq!(skeleton.rotation(skeleton.arm), Quat::IDENTITY);
                });
            });

            when("it only steps down", || {
                skeleton.pose(2.0, 0.05);

                test("nothing moves", || {
                    assert_eq!(skeleton.rotation(skeleton.spine), Quat::IDENTITY);
                });
            });

            when("it jumps again before the hit has passed", || {
                skeleton.pose(9.0, 0.0);
                let world = skeleton.app.world_mut();
                world.entity_mut(skeleton.rig).insert(Rig::jumping());
                skeleton.pose(9.0, 0.05);

                test("the jump keeps its own shape", || {
                    assert_eq!(skeleton.rotation(skeleton.spine), Quat::IDENTITY);
                    assert_eq!(skeleton.rotation(skeleton.arm), Quat::IDENTITY);
                });
            });

            when("its model has no joint where an arm should end", || {
                skeleton.app.world_mut().despawn(skeleton.hand);
                skeleton.pose(9.0, 0.0);
                skeleton.pose(9.0, 0.05);

                test("the arm is left alone and the spine still tips", || {
                    assert_eq!(skeleton.rotation(skeleton.arm), Quat::IDENTITY);
                    assert!(skeleton.lean() > 0.3, "{}", skeleton.lean());
                });
            });
        });
    }
}
