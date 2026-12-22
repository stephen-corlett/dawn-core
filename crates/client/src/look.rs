//! How this game looks and handles: its mood, its one kind of character, and its
//! camera. The game modules know how to draw these, and this is what they're told to draw.

use avatar::client::{
    AnimationConfig, AppearanceConfig, AvatarClientPlugin, CameraConfig, ClipIndices, GaitClip,
    MotionConfig,
};
use bevy::prelude::*;
use core::f32::consts::PI;
use std::sync::Arc;
use world::client::{
    DressingConfig, FoliageConfig, GroundPalette, GroundTexture, Mood, PlaceLabelConfig,
    TurfConfig, WorldClientPlugin, ZoneClientPlugin, ZoneGroundConfig,
};
use world::{Forest, Zone};

const CHARACTER_PARTS: [&str; 3] = [
    "characters/Male_Ranger.gltf",
    "characters/Male_Head.gltf",
    "characters/Hair_Beard.gltf",
];
const ANIMATION_LIBRARY: &str = "animations/UAL1_Standard.glb";

/// The world's mood: late, low sun through a cold, hazy forest.
const FOREST_MOOD: Mood = Mood {
    sun_color: Color::srgb(1.0, 0.8, 0.58),
    sun_illuminance: 130_000.0,
    sun_position: Vec3::new(45.0, 24.0, 18.0),
    exposure_ev100: 14.0,
    sky_light: 1.8,
    fog_color: Color::srgb(0.42, 0.5, 0.53),
    fog_start: 10.0,
    fog_end: 85.0,
    shadow_distance: 85.0,
    shadow_cascades: 2,
    shadow_resolution: 2048,
    saturation: 0.78,
    contrast: 1.0,
    glow: 0.08,
};

/// A zone in blockout: grey land and shapes under the forest's light, with the air thin enough to
/// judge sight lines. Three shadow layers reach as far as a tentpole is seen. Fog passes that, so
/// it's for blockouts only. A dressed zone brings its own mood.
const BLOCKOUT_MOOD: Mood = Mood {
    fog_start: 300.0,
    fog_end: 9_000.0,
    shadow_distance: 3_000.0,
    shadow_cascades: 3,
    ..FOREST_MOOD
};

/// How a zone draws: grey land under its own mood, and whatever it's dressed with so far.
pub fn zone_plugin(zone: Arc<Zone>) -> ZoneClientPlugin {
    let (center, width) = zone.shape().extent();
    let mood = zone.dressing().map_or(BLOCKOUT_MOOD, |dressing| {
        Mood::from(&dressing.authored().mood)
    });
    let texture = zone.dressing().map(|_| ground_texture());
    ZoneClientPlugin {
        zone,
        ground: ZoneGroundConfig {
            center,
            size: width * 1.4,
            tile_cells: 32,
            deepest_level: 8,
            detail: 1.5,
            skirt_depth: 30.0,
            refresh_distance: 8.0,
            tiles_started_per_frame: 16,
            view_limit: 12_000.0,
            open_color: Color::srgb(0.55, 0.55, 0.52),
            blocked_color: Color::srgb(0.22, 0.2, 0.2),
            route_color: Color::srgb(0.8, 0.78, 0.7),
            route_width: 8.0,
            texture,
            floor_texture: Some("ground/Painted_Forest_Floor_Color.jpg".into()),
            dry_floor_texture: Some("ground/Painted_Dry_Turf_Color.jpg".into()),
            dirt_texture: Some("ground/Painted_Dirt_Path_Color.jpg".into()),
            region_wander: 1.5,
            dirt_wander: 0.4,
            turf_from: 10.0,
            turf_to: 70.0,
        },
        dressing: DressingConfig {
            cell_size: 40.0,
            refresh_distance: 8.0,
            cells_spawned_per_frame: 24,
            linger: 12.0,
            load_ahead: 16.0,
            fade: 0.15,
            simpler_reach: 2.2,
            stand_ins_from: 260.0,
            far_leaves: "kits/common/Far_Leaves.png".into(),
        },
        turf: TurfConfig {
            cell_size: 8.0,
            full_to: 14.0,
            reach: 130.0,
            thinning: 1.5,
            widest: 7.0,
            sway: 0.14,
            cells_started_per_frame: 24,
        },
        foliage: FoliageConfig {
            textures: ["Leaf", "Leaves", "Grass"].map(String::from).to_vec(),
            sway: 1.0,
            glow: 0.35,
        },
        landmark_color: Color::srgb(0.75, 0.73, 0.7),
        site_color: Color::srgb(0.68, 0.66, 0.62),
        place_labels: PlaceLabelConfig {
            height: 3.0,
            reach: 800.0,
            site_reach: 100.0,
            font_size: 16.0,
        },
        mood,
    }
}

fn ground_texture() -> GroundTexture {
    GroundTexture {
        color: "ground/Painted_Ground_Color.jpg".into(),
        normal: "ground/Flat_Normal.jpg".into(),
        roughness: "ground/Painted_Ground_Roughness.jpg".into(),
        tile_size: 8.0,
    }
}

pub fn world_plugin(forest: Arc<Forest>) -> WorldClientPlugin {
    WorldClientPlugin {
        forest,
        mood: FOREST_MOOD,
        ground: GroundPalette {
            moss: Color::srgb(0.85, 0.9, 0.8),
            grass: Color::srgb(1.0, 0.98, 0.85),
            dirt: Color::srgb(0.9, 0.72, 0.58),
        },
        ground_texture: ground_texture(),
    }
}

/// How players look and move, and how the camera frames them. The camera starts at `start_yaw`,
/// which the world chooses.
pub fn avatar_plugin(start_yaw: f32) -> AvatarClientPlugin {
    AvatarClientPlugin {
        appearance: AppearanceConfig {
            parts: CHARACTER_PARTS.map(String::from).to_vec(),
            model_yaw: PI,
        },
        motion: MotionConfig {
            position_smoothing: 18.0,
            speed_smoothing: 12.0,
            turn_smoothing: 12.0,
            turn_speed: 0.5,
            airborne_height: 0.15,
        },
        animation: AnimationConfig {
            library: ANIMATION_LIBRARY.into(),
            clips: ClipIndices {
                idle: 9,
                sneak_idle: 2,
                sneak: 1,
                walk: 42,
                run: 13,
                roll: 27,
                jump_start: 16,
                falling: 15,
                landing: 14,
            },
            sneak_clip: GaitClip {
                speed: 0.75,
                slowest_rate: 0.5,
                fastest_rate: 2.0,
            },
            walk_clip: GaitClip {
                speed: 0.97,
                slowest_rate: 0.5,
                fastest_rate: 2.0,
            },
            run_clip: GaitClip {
                speed: 5.36,
                slowest_rate: 0.5,
                fastest_rate: 1.2,
            },
            walk_below: 0.5,
            jump_rate: 2.0,
            lunge_rate: 1.3,
            rollout_rate: 0.64,
            fade_secs: 0.15,
            moving_speed: 0.3,
        },
        camera: CameraConfig {
            orbit_button: MouseButton::Right,
            radians_per_pixel: 0.004,
            zoom_per_notch: 0.8,
            start_yaw,
            start_distance: 6.5,
            min_distance: 2.5,
            max_distance: 14.0,
            // Low enough to keep the horizon well inside the frame, because players steer by what
            // stands on it. A higher camera pushes a far landmark to the top edge.
            start_pitch: 0.15,
            min_pitch: -0.3,
            max_pitch: 1.3,
            focus_height: 1.6,
            follow_smoothing: 14.0,
            zoom_smoothing: 10.0,
            ground_clearance: 0.3,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use movement::WalkSurface;
    use protocol::{forest, movement_config};
    use std::path::Path;

    /// How far into the roll clip its feet stop travelling. The rest is the body standing
    /// up on the spot, so a moving roll has to hand over to a gait by here.
    const ROLL_CLIP_TRAVEL_SECS: f32 = 1.0;

    #[spec]
    fn the_games_look() {
        given("this game's plugins", || {
            let avatar = avatar_plugin(0.0);
            let world = world_plugin(forest(&movement_config()));
            let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");

            when("their files are compared with the asset folder", || {
                let exists = |file: &str| assets.join(file).exists();

                test("every ground texture exists", || {
                    let texture = &world.ground_texture;
                    assert!(exists(&texture.color));
                    assert!(exists(&texture.normal));
                    assert!(exists(&texture.roughness));
                });

                test("every part of the character exists", || {
                    assert!(avatar.appearance.parts.iter().all(|part| exists(part)));
                });

                test("the animation library exists", || {
                    assert!(exists(&avatar.animation.library));
                });
            });

            when("their moods are inspected", || {
                let (start, end) = (world.mood.fog_start, world.mood.fog_end);
                let reach = movement_config().world_half_extent;

                test("fog hides the far side of the world", || {
                    assert!(start < end && end < reach * 2.0);
                });

                test("shadows reach the fog, so nobody sees them appear", || {
                    assert!(world.mood.shadow_distance >= end);
                });
            });

            when("the roll's timing is compared with its clip", || {
                let movement = movement_config();
                let animation = &avatar.animation;
                let clip_secs = movement.dodge_lunge_secs * animation.lunge_rate
                    + movement.dodge_rollout_secs * animation.rollout_rate;

                test(
                    "the roll ends where the clip's feet stop travelling",
                    || {
                        assert!(
                            (clip_secs - ROLL_CLIP_TRAVEL_SECS).abs() < 0.05,
                            "the roll reaches {clip_secs} seconds into the clip"
                        );
                    },
                );
            });

            when("the run clip is compared with run speed", || {
                let clip = avatar.animation.run_clip;
                let rate = movement_config().run_speed / clip.speed;

                test("it can play fast enough to keep the feet planted", || {
                    assert!(rate <= clip.fastest_rate, "the clip needs a rate of {rate}");
                });
            });

            when("a zone's mood is inspected", || {
                let shape = include_str!("../../world/assets/zones/sample.ron");
                let shape = world::ZoneShape::parse(shape).unwrap();
                let plugin = zone_plugin(Arc::new(Zone::new(shape, Vec::new())));

                test("the far land can be seen past the old fog", || {
                    assert!(plugin.ground.view_limit > 3_000.0);
                    assert!(plugin.mood.fog_end > 3_000.0);
                });

                test("shadows reach as far as a tentpole is seen", || {
                    assert_eq!(plugin.mood.shadow_distance, 3_000.0);
                });

                test("the ground runs past everything authored", || {
                    assert!(plugin.ground.size > plugin.zone.shape().extent().1);
                });
            });

            when(
                "Oakhallow's dressing is compared with the asset folder",
                || {
                    let shape = assets.join("zones/oakhallow/shape.ron");
                    let zone = world::load_zone(shape.to_str().unwrap()).unwrap();
                    let dressing = zone.dressing().unwrap();
                    let plugin = zone_plugin(Arc::new(zone.clone()));

                    test("every model exists", || {
                        for stand in dressing.stands() {
                            assert!(assets.join(&stand.model).exists(), "{}", stand.model);
                        }
                    });

                    test("the zone uses its own mood", || {
                        assert_eq!(plugin.mood, Mood::from(&dressing.authored().mood));
                    });

                    test("something is planted, and the path stays walkable", || {
                        assert!(!dressing.props().is_empty());
                        assert!(zone.shape().places.iter().all(|place| {
                            let at = Vec2::new(place.at.0, place.at.1);
                            zone.push_out(at, 0.5) == at
                        }));
                    });
                },
            );

            when("the camera's limits are inspected", || {
                let camera = avatar.camera;
                let distance = camera.min_distance..=camera.max_distance;

                test("it keeps the horizon well inside the frame", || {
                    let half_view = PerspectiveProjection::default().fov * 0.5;
                    assert!(camera.start_pitch < half_view * 0.5);
                });

                test("it starts within them", || {
                    assert!(distance.contains(&camera.start_distance));
                    assert!((camera.min_pitch..=camera.max_pitch).contains(&camera.start_pitch));
                });
            });
        });
    }
}
