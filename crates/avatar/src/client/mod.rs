//! Shows each player as an animated character, and follows the local one.

mod animation;
mod appearance;
mod camera;
mod flinch;
mod lean;
mod motion;
mod pivot;
mod swing;
mod twist;

pub use animation::{AnimationConfig, ClipIndices, CutClips, GaitClip, PivotClips};
pub use appearance::{AppearanceConfig, HeldItem, WornPart};
pub use camera::{CameraConfig, CameraObstacles, CameraSpace};
pub use flinch::{ArmDrop, Bend, FlinchConfig};
pub use lean::LeanConfig;
pub use motion::MotionConfig;
pub use pivot::PivotConfig;
pub use twist::{Turn, Waist};

use bevy::prelude::*;

pub struct AvatarClientPlugin {
    pub appearance: AppearanceConfig,
    pub motion: MotionConfig,
    pub animation: AnimationConfig,
    pub camera: CameraConfig,
}

/// The order each frame's work happens in.
#[derive(SystemSet, Clone, Copy, Debug, Hash, PartialEq, Eq)]
enum AvatarSystems {
    Appear,
    Move,
    Present,
}

impl Plugin for AvatarClientPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                AvatarSystems::Appear,
                AvatarSystems::Move,
                AvatarSystems::Present,
            )
                .chain(),
        );
        app.add_plugins((
            animation::AnimationPlugin {
                config: self.animation.clone(),
                grip_clip: self
                    .appearance
                    .held
                    .as_ref()
                    .and_then(|held| held.grip_clip),
            },
            appearance::AppearancePlugin {
                config: self.appearance.clone(),
            },
            (twist::TwistPlugin, lean::LeanPlugin, flinch::FlinchPlugin),
            swing::SwingPlugin,
            motion::MotionPlugin {
                config: self.motion,
            },
            camera::CameraPlugin {
                config: self.camera,
            },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
    use lightyear::prelude::Predicted;
    use movement::{FlatSurface, MoveHeading, MovementConfig, PlayerPosition, Surface};
    use std::sync::Arc;

    const GAIT_CLIP: GaitClip = GaitClip {
        speed: 1.0,
        slowest_rate: 0.5,
        fastest_rate: 2.0,
        step_offset: 0.0,
    };

    fn plugin() -> AvatarClientPlugin {
        AvatarClientPlugin {
            appearance: AppearanceConfig {
                parts: vec![WornPart {
                    file: "body.gltf".into(),
                    covers: vec![],
                }],
                model_yaw: 0.0,
                held: None,
            },
            motion: MotionConfig {
                position_smoothing: 18.0,
                speed_smoothing: 12.0,
                turn_smoothing: 12.0,
                turn_speed: 0.5,
                swing_turn_smoothing: 25.0,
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
            },
            animation: AnimationConfig {
                library: "clips.glb".into(),
                clips: ClipIndices {
                    idle: 0,
                    sneak_idle: 7,
                    sneak: 1,
                    walk: 9,
                    run: 2,
                    roll: 8,
                    jump_start: 4,
                    falling: 5,
                    landing: 6,
                    guard: None,
                    guard_run: None,
                    pivots: None,
                    guard_pivots: None,
                    cuts: Vec::new(),
                },
                guard_fade_secs: 0.4,
                chain_fade_secs: 0.05,
                pivot_fade_secs: 0.06,
                sneak_clip: GAIT_CLIP,
                walk_clip: GAIT_CLIP,
                run_clip: GAIT_CLIP,
                guard_run_clip: GAIT_CLIP,
                walk_below: 0.5,
                jump_rate: 2.0,
                lunge_rate: 2.5,
                rollout_rate: 1.5,
                fade_secs: 0.1,
                stop_fade_secs: 0.4,
                jump_fade_secs: 0.06,
                fall_fade_secs: 0.25,
                moving_speed: 0.3,
                waist: Waist::default(),
                neck: Vec::new(),
                flinch: FlinchConfig {
                    soft_speed: 3.0,
                    hard_speed: 8.0,
                    in_secs: 0.05,
                    out_secs: 0.25,
                    bends: vec![],
                    drops: vec![],
                },
            },
            camera: CameraConfig {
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
            },
        }
    }

    #[spec]
    fn the_whole_plugin() {
        given(
            "a client with the avatar plugin and one local player",
            || {
                let mut app = App::new();
                app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
                app.init_asset::<AnimationClip>();
                app.init_asset::<AnimationGraph>();
                app.init_asset::<WorldAsset>();
                app.insert_resource(Time::<()>::default());
                app.insert_resource(Time::<Fixed>::default());
                app.insert_resource(Surface(Arc::new(FlatSurface)));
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
                app.init_resource::<ButtonInput<MouseButton>>();
                app.init_resource::<AccumulatedMouseMotion>();
                app.init_resource::<AccumulatedMouseScroll>();
                app.add_plugins(plugin());
                let player = app
                    .world_mut()
                    .spawn((PlayerPosition(Vec3::new(3.0, 0.0, 1.0)), Predicted))
                    .id();

                when("it runs a frame", || {
                    app.update();

                    test("the player has a body", || {
                        assert!(app.world().get::<Children>(player).is_some());
                    });

                    test("forward is ready for movement to read", || {
                        assert_eq!(app.world().resource::<MoveHeading>().0, 0.0);
                    });
                });
            },
        );
    }
}
