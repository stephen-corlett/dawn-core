//! How this game looks and handles: its mood, its one kind of character, and its
//! camera. The game modules know how to draw these, and this is what they're told to draw.

use avatar::client::{
    AnimationConfig, AppearanceConfig, ArmDrop, AvatarClientPlugin, Bend, CameraConfig,
    CameraObstacles, CameraSpace, ClipIndices, CutClips, FlinchConfig, GaitClip, HeldItem,
    LeanConfig, MotionConfig, PivotClips, PivotConfig, Turn, Waist, WornPart,
};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use combat::client::{ChipLook, CombatViewPlugin, TargetLook};
use core::f32::consts::PI;
use movement::PlayerPosition;
use std::sync::Arc;
use world::client::{
    CameraBlockers, CartRuts, DressingConfig, FoliageConfig, FrondConfig, GroundPalette,
    GroundSurface, GroundTexture, Mood, PlaceLabelConfig, PlantStirrer, TurfConfig, WindConfig,
    WorldClientPlugin, ZoneClientPlugin, ZoneGroundConfig,
};
use world::{Bounce, Forest, Zone};

/// What every character wears, and the body regions each part covers.
const CHARACTER_PARTS: [(&str, &[&str]); 6] = [
    ("characters/human_male/man.glb", &[]),
    (
        "characters/human_male/shorts.glb",
        &["body_hips", "body_thighs"],
    ),
    (
        "characters/human_male/shirt.glb",
        &[
            "body_chest_and_upper_back",
            "body_belly_and_lower_back",
            "body_upper_arms",
        ],
    ),
    // The skin in the shirt's open collar, always worn with it.
    ("characters/human_male/throat.glb", &[]),
    (
        "characters/human_male/trousers.glb",
        &[
            "shorts",
            "body_hips",
            "body_thighs",
            "body_knees",
            "body_calves",
        ],
    ),
    (
        "characters/human_male/boots.glb",
        &["body_feet", "trousers_shins"],
    ),
];
const ANIMATION_LIBRARY: &str = "animations/human_male.glb";

/// The world's mood: late, low sun through a cold, hazy forest.
const FOREST_MOOD: Mood = Mood {
    sun_color: Color::srgb(1.0, 0.8, 0.58),
    sun_illuminance: 130_000.0,
    sun_position: Vec3::new(45.0, 24.0, 18.0),
    exposure_ev100: 14.0,
    sky_light: 1.8,
    bounce: Bounce::NONE,
    fog_color: Color::srgb(0.42, 0.5, 0.53),
    fog_start: 10.0,
    fog_end: 85.0,
    shadow_distance: 85.0,
    shadow_cascades: 2,
    shadow_resolution: 2048,
    saturation: 0.78,
    contrast: 1.0,
    glow: 0.08,
    sharpening: 0.0,
    tones: Tonemapping::TonyMcMapface,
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
            dirt_texture: Some(GroundSurface {
                color: "ground/Packed_Mud_Color.jpg".into(),
                normal: "ground/Packed_Mud_Normal.jpg".into(),
                packed: "ground/Packed_Mud_ORM.jpg".into(),
                tile_size: 3.0,
            }),
            litter_texture: Some(GroundSurface {
                color: "ground/Oak_Litter_Color.jpg".into(),
                normal: "ground/Oak_Litter_Normal.jpg".into(),
                packed: "ground/Oak_Litter_ORM.jpg".into(),
                tile_size: 1.6,
            }),
            turf_texture: Some(GroundSurface {
                color: "ground/Cropped_Turf_Color.jpg".into(),
                normal: "ground/Cropped_Turf_Normal.jpg".into(),
                packed: "ground/Cropped_Turf_ORM.jpg".into(),
                tile_size: 1.6,
            }),
            ruts: Some(CartRuts {
                normal: "ground/Cart_Ruts_Normal.jpg".into(),
                packed: "ground/Cart_Ruts_ORM.jpg".into(),
                size: Vec2::new(4.8, 9.6),
            }),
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
            gaps: 0.2,
            wood: ["Bark", "Oak_Bark", "Wood_Oak_Bark"]
                .map(String::from)
                .to_vec(),
            tufts: vec!["grass_tuft".into()],
            fronds: FrondConfig {
                textures: ["Leaves_Bracken", "Leaves_Field"]
                    .map(String::from)
                    .to_vec(),
                glow: 0.6,
            },
        },
        wind: WindConfig {
            lean: 0.055,
            flutter: 0.04,
            gust_every: 9.0,
            gust_speed: 9.0,
            part_radius: 0.8,
            part_push: 0.45,
            spring_secs: 1.0,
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

/// The buildings of a zone, as the camera asks about them.
struct ZoneCameraSpace(CameraBlockers);

impl CameraSpace for ZoneCameraSpace {
    fn free(&self, at: Vec3, radius: f32) -> Vec3 {
        self.0.free(at, radius)
    }

    fn clear_distance(&self, from: Vec3, to: Vec3, radius: f32) -> f32 {
        self.0.clear_distance(from, to, radius)
    }
}

/// What stops the camera in a zone.
pub fn camera_obstacles(zone: &Zone) -> CameraObstacles {
    CameraObstacles(Arc::new(ZoneCameraSpace(CameraBlockers::new(zone))))
}

/// Has plants give way to every character, the local one and the others alike.
pub fn stir_plants(mut commands: Commands, new: Query<Entity, Added<PlayerPosition>>) {
    for character in &new {
        commands.entity(character).insert(PlantStirrer);
    }
}

/// How practice posts look, and rock when struck.
pub fn combat_view_plugin() -> CombatViewPlugin {
    CombatViewPlugin {
        look: TargetLook {
            model: Some("kits/rural_human/practice_post.gltf".into()),
            // The packed earth and stones round the foot, which stay still.
            foot: Some("kits/rural_human/practice_post_foot.gltf".into()),
            lean: 0.22,
            rocks_per_sec: 3.5,
            settle_secs: 0.5,
            chips: ChipLook {
                count: 10,
                size: Vec3::new(0.05, 0.015, 0.03),
                color: Color::srgb(0.78, 0.62, 0.40),
                height: 1.2,
                back_speed: 1.8,
                across_speed: 1.6,
                up_speed: 1.4,
                spread: 0.6,
                gravity: 9.8,
                life_secs: 0.8,
            },
        },
    }
}

/// How players look and move, and how the camera frames them. The camera starts at `start_yaw`,
/// which the world chooses.
pub fn avatar_plugin(start_yaw: f32) -> AvatarClientPlugin {
    AvatarClientPlugin {
        appearance: AppearanceConfig {
            parts: CHARACTER_PARTS
                .map(|(file, covers)| WornPart {
                    file: file.into(),
                    covers: covers.iter().map(|&name| name.into()).collect(),
                })
                .to_vec(),
            model_yaw: PI,
            held: Some(HeldItem {
                file: "weapons/felling_axe.gltf".into(),
                bone: "grip_r".into(),
                // The library's closed grip.
                grip_clip: Some(11),
            }),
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
            library: ANIMATION_LIBRARY.into(),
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
                guard: Some(12),
                guard_run: Some(13),
                // A pivot pushes off the run's toe-off, and ends this far round the shared cycle.
                pivots: Some(PivotClips {
                    left: 18,
                    right: 19,
                    back_left: 20,
                    back_right: 21,
                    left_end_step: 0.162,
                    right_end_step: 0.662,
                }),
                guard_pivots: Some(PivotClips {
                    left: 22,
                    right: 23,
                    back_left: 24,
                    back_right: 25,
                    left_end_step: 0.162,
                    right_end_step: 0.662,
                }),
                cuts: vec![
                    CutClips {
                        running: Some(9),
                        standing: Some(10),
                        // The running cut ends 0.130 through the run clip, which is this far
                        // round the shared cycle once the run's own offset is taken off.
                        running_end_step: 0.950,
                    },
                    // Down from over the left shoulder.
                    CutClips {
                        running: Some(14),
                        standing: Some(15),
                        running_end_step: 0.950,
                    },
                    // The chop.
                    CutClips {
                        running: Some(16),
                        standing: Some(17),
                        running_end_step: 0.581,
                    },
                ],
            },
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
            // The run on guard has the run's legs, so it's timed the same.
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
            guard_fade_secs: 0.4,
            chain_fade_secs: 0.05,
            pivot_fade_secs: 0.06,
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
            start_yaw,
            start_distance: 6.5,
            min_distance: 2.5,
            max_distance: 14.0,
            // Low enough to keep the horizon well inside the frame, because players steer by what
            // stands on it. A higher camera pushes a far landmark to the top edge.
            start_pitch: 0.15,
            min_pitch: -0.3,
            max_pitch: 1.3,
            focus_height: 1.65,
            follow_smoothing: 14.0,
            zoom_smoothing: 10.0,
            // A six meter return takes under a second, and a longer one keeps to this pace.
            return_rate: 6.0,
            return_speed: 12.0,
            ground_clearance: 0.3,
            // A little past the near plane's corners, which also covers a house's corner posts.
            radius: 0.25,
            focus_room: 0.5,
            // Nearer than this, the view is from inside the character's head and shoulders.
            hide_distance: 1.0,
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
    const ROLL_CLIP_TRAVEL_SECS: f32 = 1.05;

    #[spec]
    fn the_games_look() {
        given("this game's plugins", || {
            let avatar = avatar_plugin(0.0);
            let combat = combat_view_plugin();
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
                    assert!(
                        avatar
                            .appearance
                            .parts
                            .iter()
                            .all(|part| exists(&part.file))
                    );
                });

                test("the practice post and its foot exist", || {
                    for model in [&combat.look.model, &combat.look.foot] {
                        assert!(model.as_deref().is_some_and(exists));
                    }
                });

                test("what they hold exists", || {
                    let held = avatar.appearance.held.as_ref();
                    assert!(held.is_some_and(|held| exists(&held.file)));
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

    #[spec]
    fn parting_plants() {
        given("a character that has just appeared", || {
            let mut app = App::new();
            app.add_systems(Update, stir_plants);
            let character = app.world_mut().spawn(PlayerPosition(Vec3::ZERO)).id();

            when("a frame runs", || {
                app.update();

                test("plants give way to it", || {
                    assert!(app.world().get::<PlantStirrer>(character).is_some());
                });
            });
        });
    }

    #[spec]
    fn blocking_the_camera() {
        given("a zone with a wall that has a height", || {
            let shape = r#"ZoneShape(
                name: "test", seed: 1, base_height: 0.0,
                detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [],
                sites: [Site(name: "a yard", why: "To test", kind: Site, at: (0.0, 0.0), seen_from: (0.0, 50.0), parts: [
                    SitePart(what: "a wall", at: (0.0, 0.0), width: 8.0, depth: 1.0, height: 3.0,
                        boxes: [Wall(at: (0.0, 0.0), size: (8.0, 1.0), height: Some(3.0))]),
                ])],
            )"#;
            let zone = Zone::new(world::ZoneShape::parse(shape).unwrap(), Vec::new());
            let obstacles = camera_obstacles(&zone);

            when("the camera asks how far it can go through it", || {
                let from = Vec3::new(0.0, 1.0, -3.0);
                let clear = obstacles
                    .0
                    .clear_distance(from, Vec3::new(0.0, 1.0, 3.0), 0.5);

                test("it stops short of the near face", || {
                    assert!((clear - 2.0).abs() < 0.001, "{clear}");
                });
            });

            when("the camera asks for room inside it", || {
                let free = obstacles.0.free(Vec3::new(0.0, 1.0, -0.4), 0.5);

                test("it's moved out of the near side", || {
                    assert!(free.z < -0.99, "{free}");
                });
            });
        });
    }
}
