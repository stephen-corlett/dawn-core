//! Runs one character with the real movement rules, with no server or network. Move
//! with WASD, roll with Control, hold C to sneak, jump with Space, and hold the right
//! mouse button to look around. Run it with `just sandbox avatar`.

use avatar::client::{
    AnimationConfig, AppearanceConfig, ArmDrop, AvatarClientPlugin, Bend, CameraConfig,
    ClipIndices, FlinchConfig, GaitClip, LeanConfig, MotionConfig, PivotConfig, Turn, Waist,
    WornPart,
};
use bevy::prelude::*;
use core::f32::consts::PI;
use lightyear::prelude::Predicted;
use movement::{
    Body, Dodge, FlatSurface, Gait, MoveHeading, MoveInput, MovementConfig, PlayerPosition,
    Sneaking, Surface, VerticalSpeed, next_body,
};
use sandbox_kit::SandboxPlugin;
use std::sync::Arc;

const MOVEMENT: MovementConfig = MovementConfig {
    sneak_speed: 1.5,
    run_speed: 6.4,
    dodge_lunge_speed: 9.0,
    dodge_lunge_secs: 0.5,
    dodge_rollout_speed: 1.7,
    dodge_rollout_secs: 0.55,
    dodge_recovery_secs: 0.3,
    dodge_recovery_speed: 1.5,
    jump_speed: 7.0,
    gravity: 18.0,
    ground_snap: 0.4,
    step_height: 0.4,
    step_speed: 2.4,
    body_radius: 0.4,
    world_half_extent: 30.0,
};

fn main() {
    App::new()
        .add_plugins(SandboxPlugin {
            title: "Avatar".into(),
            ground_size: MOVEMENT.world_half_extent * 2.0,
            asset_folder: "../../imported_assets/Default".into(),
            processed: true,
        })
        .insert_resource(MOVEMENT)
        .insert_resource(Surface(Arc::new(FlatSurface)))
        .add_plugins(AvatarClientPlugin {
            appearance: AppearanceConfig {
                parts: vec![
                    WornPart {
                        file: "characters/human_male/man.glb".into(),
                        covers: vec![],
                    },
                    WornPart {
                        file: "characters/human_male/shorts.glb".into(),
                        covers: vec!["body_hips".into(), "body_thighs".into()],
                    },
                ],
                model_yaw: PI,
                held: None,
            },
            motion: MotionConfig {
                position_smoothing: 30.0,
                speed_smoothing: 12.0,
                turn_smoothing: 12.0,
                turn_speed: 0.5,
                swing_turn_smoothing: 25.0,
                airborne_height: 0.15,
                lean: LeanConfig {
                    strength: 0.45,
                    most: 18.0_f32.to_radians(),
                    most_engaged: 10.0_f32.to_radians(),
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
                library: "animations/human_male.glb".into(),
                clips: ClipIndices {
                    idle: 0,
                    sneak_idle: 1,
                    sneak: 2,
                    walk: 3,
                    run: 4,
                    roll: 5,
                    jump_start: 6,
                    falling: 7,
                    landing: 8,
                    guard: None,
                    guard_run: None,
                    pivots: None,
                    guard_pivots: None,
                    cuts: Vec::new(),
                },
                guard_fade_secs: 0.4,
                chain_fade_secs: 0.05,
                pivot_fade_secs: 0.06,
                sneak_clip: GaitClip {
                    speed: 1.5,
                    slowest_rate: 0.5,
                    fastest_rate: 2.0,
                    step_offset: 0.0,
                },
                walk_clip: GaitClip {
                    speed: 1.5,
                    slowest_rate: 0.5,
                    fastest_rate: 2.0,
                    step_offset: 0.0,
                },
                run_clip: GaitClip {
                    speed: 6.4,
                    slowest_rate: 0.5,
                    fastest_rate: 1.2,
                    step_offset: 0.18,
                },
                guard_run_clip: GaitClip {
                    speed: 6.4,
                    slowest_rate: 0.5,
                    fastest_rate: 1.2,
                    step_offset: 0.18,
                },
                walk_below: 0.5,
                jump_rate: 1.0,
                lunge_rate: 1.0,
                rollout_rate: 1.0,
                fade_secs: 0.15,
                stop_fade_secs: 0.4,
                jump_fade_secs: 0.06,
                fall_fade_secs: 0.25,
                moving_speed: 0.3,
                // The chest turns more than the small of the back, as a real spine does.
                waist: Waist {
                    bones: [("spine_01", 0.25), ("spine_02", 0.3), ("spine_03", 0.45)]
                        .map(|(bone, share)| Turn {
                            bone: bone.into(),
                            share,
                        })
                        .into(),
                    limit: 70.0_f32.to_radians(),
                },
                neck: [("neck_01", 0.35), ("Head", 0.35)]
                    .map(|(bone, share)| Turn {
                        bone: bone.into(),
                        share,
                    })
                    .into(),
                flinch: FlinchConfig {
                    // A step of up to 0.4 m never leaves the ground. A small hop reaches 3 meters a second,
                    // and a jump on flat ground 7.
                    soft_speed: 2.0,
                    hard_speed: 8.5,
                    in_secs: 0.05,
                    out_secs: 0.25,
                    bends: [
                        ("spine_01", 0.2),
                        ("spine_02", 0.2),
                        ("spine_03", 0.15),
                        ("neck_01", 0.08),
                        ("Head", 0.12),
                    ]
                    .map(|(bone, angle)| Bend {
                        bone: bone.into(),
                        angle,
                    })
                    .into(),
                    drops: ["l", "r"]
                        .into_iter()
                        .flat_map(|side| {
                            [("upperarm", "lowerarm", 0.6), ("lowerarm", "hand", 0.8)].map(
                                |(bone, end, share)| ArmDrop {
                                    bone: format!("{bone}_{side}"),
                                    end: format!("{end}_{side}"),
                                    share,
                                },
                            )
                        })
                        .collect(),
                },
            },
            camera: CameraConfig {
                orbit_button: MouseButton::Right,
                radians_per_pixel: 0.004,
                zoom_per_notch: 0.8,
                start_yaw: 0.0,
                start_distance: 6.0,
                min_distance: 2.5,
                max_distance: 14.0,
                start_pitch: 0.3,
                min_pitch: -0.3,
                max_pitch: 1.3,
                focus_height: 1.65,
                follow_smoothing: 14.0,
                zoom_smoothing: 10.0,
                return_rate: 6.0,
                return_speed: 12.0,
                ground_clearance: 0.3,
                radius: 0.2,
                focus_room: 0.2,
                hide_distance: 1.0,
            },
        })
        .add_systems(Startup, spawn_player)
        .add_systems(FixedUpdate, move_player)
        .run();
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((PlayerPosition::default(), Predicted));
}

fn move_player(
    time: Res<Time<Fixed>>,
    keys: Res<ButtonInput<KeyCode>>,
    heading: Res<MoveHeading>,
    surface: Res<Surface>,
    mut players: Query<(
        &mut PlayerPosition,
        &mut VerticalSpeed,
        &mut Dodge,
        &mut Sneaking,
    )>,
) {
    let input = MoveInput {
        forward: keys.pressed(KeyCode::KeyW),
        back: keys.pressed(KeyCode::KeyS),
        left: keys.pressed(KeyCode::KeyA),
        right: keys.pressed(KeyCode::KeyD),
        jump: keys.pressed(KeyCode::Space),
        dodge: keys.pressed(KeyCode::ControlLeft),
        gait: if keys.pressed(KeyCode::KeyC) {
            Gait::Sneak
        } else {
            Gait::Run
        },
        yaw: heading.0,
    };
    for (mut position, mut vertical_speed, mut dodge, mut sneaking) in &mut players {
        let body = Body {
            drive: None,
            position: position.0,
            vertical_speed: vertical_speed.0,
            dodge: *dodge,
            sneaking: sneaking.0,
        };
        let next = next_body(
            body,
            &input,
            time.timestep().as_secs_f32(),
            &MOVEMENT,
            surface.0.as_ref(),
        );
        position.0 = next.position;
        vertical_speed.0 = next.vertical_speed;
        *dodge = next.dodge;
        sneaking.0 = next.sneaking;
    }
}
