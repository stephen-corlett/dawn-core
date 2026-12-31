//! Captures a zone's shape from above and from a player's eye, and reports the frame rate of each
//! view. This is `zone-view` in docs/zone-pipeline.md. Run it with
//! `just zone-view <shape file> <folder>`, and keep the folder outside the repository. Name views
//! after the folder to capture only those.
//!
//! `walk,x,z,x,z` walks from the first point to the second at a player's speed, and saves what they
//! see along the way. A fifth number is how fast to go, in meters per second. Things that appear suddenly only show up between two frames of a walk.

use background_window::BackgroundWindowPlugin;
use bevy::asset::AssetMode;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::gilrs::GilrsPlugin;
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};
use bevy::winit::WinitSettings;
use movement::WalkSurface;
use std::path::PathBuf;
use std::sync::Arc;
use world::client::{
    CartRuts, DressingConfig, FoliageConfig, FrondConfig, GroundSurface, GroundTexture, Mood,
    PlaceLabelConfig, TurfConfig, WindConfig, WorldShown, ZoneClientPlugin, ZoneGroundConfig,
};
use world::{Bounce, Zone, load_zone, yaw_towards};

const WINDOW_SIZE: (u32, u32) = (1280, 720);
const EYE_HEIGHT: f32 = 1.6;
/// How much ground is drawn past everything authored, as a share of the zone's width.
const GROUND_MARGIN: f32 = 0.4;
const ABOVE_HEIGHT_PER_WIDTH: f32 = 0.9;
const SETTLE_SECS: f32 = 2.5;
const MEASURE_SECS: f32 = 1.0;
const FRAMES_TO_SAVE: u32 = 30;
/// How fast a walk goes unless it's told, in meters per second. This matches the game's run.
const WALK_SPEED: f32 = 6.0;
const WALK_FRAMES_PER_SEC: f32 = 12.0;
/// How long a walk stands still first, so that nothing is still loading when it sets off.
const WALK_SETTLE_SECS: f32 = 6.0;
/// The real game's camera, which sits behind a player and tilts down at them. These match
/// `crates/client/src/look.rs`.
const GAME_CAMERA_DISTANCE: f32 = 6.5;
const GAME_CAMERA_PITCH: f32 = 0.15;
const GAME_CAMERA_FOCUS: f32 = 1.6;
const GAME_CAMERA_CLEARANCE: f32 = 0.3;
/// How far from a site its close view stands, so a small scene can be read.
const SITE_CLOSE_VIEW: f32 = 12.0;
/// Where the game's cooked art is, from this crate. `just cook` fills it.
const ASSET_FOLDER: &str = "../../imported_assets/Default";
/// The mood of a zone with no dressing. This matches `crates/client/src/look.rs`.
const BLOCKOUT_MOOD: Mood = Mood {
    sun_color: Color::srgb(1.0, 0.8, 0.58),
    sun_illuminance: 130_000.0,
    sun_position: Vec3::new(45.0, 24.0, 18.0),
    exposure_ev100: 14.0,
    sky_light: 1.8,
    bounce: Bounce::NONE,
    fog_color: Color::srgb(0.42, 0.5, 0.53),
    fog_start: 300.0,
    fog_end: 9_000.0,
    shadow_distance: 3_000.0,
    shadow_cascades: 3,
    shadow_resolution: 2048,
    saturation: 0.78,
    contrast: 1.0,
    glow: 0.08,
    sharpening: 0.0,
    tones: Tonemapping::TonyMcMapface,
};

struct View {
    name: String,
    eye: Vec3,
    target: Vec3,
}

impl View {
    /// What a player standing here sees on screen, framed as the real game frames it. Eye-level
    /// views can show a sight that a tilted camera pushes out of frame.
    fn in_game(name: String, zone: &Zone, at: Vec2, yaw: f32) -> Self {
        let focus = at.extend(zone.ground_height(at) + GAME_CAMERA_FOCUS).xzy();
        let turn = Quat::from_euler(EulerRot::YXZ, yaw, -GAME_CAMERA_PITCH, 0.0);
        let mut eye = focus + turn * Vec3::Z * GAME_CAMERA_DISTANCE;
        // The game's camera never sinks into a hillside.
        eye.y = eye
            .y
            .max(zone.ground_height(eye.xz()) + GAME_CAMERA_CLEARANCE);
        Self {
            name,
            eye,
            target: focus,
        }
    }
}

/// Every view, or only the ones asked for: by part of a name, or as `x,z,x,z` for what a player
/// standing at the first point sees facing the second. A fifth number looks from their own eyes, at
/// something that high above the second point.
fn chosen_views(zone: &Zone, wanted: &[String]) -> Vec<View> {
    let all = views(zone);
    if wanted.is_empty() {
        return all;
    }
    let spot = |name: &String| {
        let numbers: Vec<f32> = name.split(',').filter_map(|n| n.parse().ok()).collect();
        let &[x, z, to_x, to_z, ref height @ ..] = numbers.as_slice() else {
            return None;
        };
        let (at, to) = (Vec2::new(x, z), Vec2::new(to_x, to_z));
        let name = name.replace(',', "_");
        let Some(height) = height.first() else {
            return Some(View::in_game(name, zone, at, yaw_towards(at, to)));
        };
        Some(View {
            name,
            eye: at.extend(zone.ground_height(at) + EYE_HEIGHT).xzy(),
            target: to.extend(zone.ground_height(to) + height).xzy(),
        })
    };
    let named = |view: &View| wanted.iter().any(|name| view.name.contains(name.as_str()));
    let spots: Vec<View> = wanted.iter().filter_map(spot).collect();
    all.into_iter().filter(named).chain(spots).collect()
}

fn views(zone: &Zone) -> Vec<View> {
    let shape = zone.shape();
    let (middle, width) = shape.extent();
    let above = View {
        name: "above".into(),
        eye: middle.extend(width * ABOVE_HEIGHT_PER_WIDTH).xzy() + Vec3::Z,
        target: middle.extend(0.0).xzy(),
    };
    let spawned = shape.places.first().map(|place| {
        let at = Vec2::new(place.at.0, place.at.1);
        View::in_game("as_spawned".into(), zone, at, shape.start_yaw())
    });
    let places = shape.places.iter().flat_map(|place| {
        let at = Vec2::new(place.at.0, place.at.1);
        let eye = at.extend(zone.ground_height(at) + EYE_HEIGHT).xzy();
        let file = place.name.replace(' ', "_");
        let around = [
            ("north", -Vec3::Z),
            ("east", Vec3::X),
            ("south", Vec3::Z),
            ("west", -Vec3::X),
        ]
        .map(|(side, facing)| View {
            name: format!("{file}_{side}"),
            eye,
            target: eye + facing,
        });
        // Four directions leave gaps, so each landmark also gets a view of its own.
        let sights = shape.landmarks.iter().flat_map(move |sight| {
            let name = format!("{file}_to_{}", sight.name.replace(' ', "_"));
            let from = at;
            let at = Vec2::new(sight.at.0, sight.at.1);
            let middle = if sight.natural {
                0.0
            } else {
                sight.height * 0.5
            };
            let in_game = format!("{name}_in_game");
            [
                View {
                    name,
                    eye,
                    target: at.extend(zone.ground_height(at) + middle).xzy(),
                },
                View::in_game(in_game, zone, from, yaw_towards(from, at)),
            ]
        });
        around.into_iter().chain(sights)
    });
    // Each site is judged from where a player first sees it, and again from close by.
    let sites = shape.sites.iter().flat_map(|site| {
        let file = site.name.replace(' ', "_");
        let at = Vec2::new(site.at.0, site.at.1);
        let from = Vec2::new(site.seen_from.0, site.seen_from.1);
        let close = at + (from - at).normalize_or_zero() * SITE_CLOSE_VIEW;
        let eye = from.extend(zone.ground_height(from) + EYE_HEIGHT).xzy();
        let target = at.extend(zone.ground_height(at) + site.height() * 0.5);
        [
            View {
                name: format!("{file}_lure"),
                eye,
                target: target.xzy(),
            },
            View::in_game(
                format!("{file}_lure_in_game"),
                zone,
                from,
                yaw_towards(from, at),
            ),
            View::in_game(
                format!("{file}_close_in_game"),
                zone,
                close,
                yaw_towards(close, at),
            ),
        ]
    });
    std::iter::once(above)
        .chain(spawned)
        .chain(places)
        .chain(sites)
        .collect()
}

/// A straight walk, from one point to another.
struct Walk {
    from: Vec2,
    to: Vec2,
    speed: f32,
}

impl Walk {
    fn parse(name: &str) -> Option<Self> {
        let numbers = name.strip_prefix("walk,")?.split(',');
        let numbers: Vec<f32> = numbers.filter_map(|n| n.parse().ok()).collect();
        let &[x, z, to_x, to_z, ref speed @ ..] = numbers.as_slice() else {
            return None;
        };
        Some(Self {
            from: Vec2::new(x, z),
            to: Vec2::new(to_x, to_z),
            speed: speed.first().copied().unwrap_or(WALK_SPEED),
        })
    }

    fn name(&self) -> String {
        format!("walk_{}_{}", self.from.x, self.from.y)
    }
}

/// The walks to take once the views are done, and how the current one is going.
#[derive(Resource)]
struct Walks {
    zone: Arc<Zone>,
    waiting: Vec<Walk>,
    folder: PathBuf,
    started: Option<f32>,
    saved: u32,
    frames: u32,
}

#[derive(Resource)]
struct Tour {
    views: Vec<View>,
    folder: PathBuf,
    current: usize,
    started: f32,
    frames: u32,
    saving_for: Option<u32>,
}

fn main() -> AppExit {
    let mut args = std::env::args().skip(1);
    let (Some(shape), Some(folder)) = (args.next(), args.next()) else {
        eprintln!("usage: zone_view <shape file> <folder> [view... | walk,x,z,x,z]");
        return AppExit::error();
    };
    let (walks, wanted): (Vec<String>, Vec<String>) =
        args.partition(|arg| arg.starts_with("walk,"));
    let walks: Vec<Walk> = walks.iter().filter_map(|name| Walk::parse(name)).collect();
    let zone = Arc::new(load_zone(&shape).expect("the zone is valid"));
    let (center, width) = zone.shape().extent();
    let dressed = zone.dressing().is_some();
    let mood = zone
        .dressing()
        .map_or(BLOCKOUT_MOOD, |dressing| (&dressing.authored().mood).into());
    std::fs::create_dir_all(&folder).expect("the folder can be made");

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Zone view".into(),
                        resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1),
                        present_mode: PresentMode::AutoNoVsync,
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    file_path: ASSET_FOLDER.into(),
                    processed_file_path: ASSET_FOLDER.into(),
                    mode: AssetMode::Processed,
                    use_asset_processor_override: Some(false),
                    ..default()
                })
                // Nothing here uses gamepads, and this stops keyboards that claim to be one.
                .disable::<GilrsPlugin>(),
        )
        .add_plugins(BackgroundWindowPlugin::from_process())
        // Bevy slows an unfocused window to 60 frames a second, which reads as a false frame rate.
        .insert_resource(WinitSettings::continuous())
        .insert_resource(Tour {
            views: if walks.is_empty() || !wanted.is_empty() {
                chosen_views(&zone, &wanted)
            } else {
                Vec::new()
            },
            folder: folder.clone().into(),
            current: 0,
            started: 0.0,
            frames: 0,
            saving_for: None,
        })
        .insert_resource(Walks {
            zone: zone.clone(),
            waiting: walks,
            folder: folder.into(),
            started: None,
            saved: 0,
            frames: 0,
        })
        .add_plugins(ZoneClientPlugin {
            zone,
            ground: ZoneGroundConfig {
                center,
                size: width * (1.0 + GROUND_MARGIN),
                tile_cells: 32,
                deepest_level: 8,
                detail: 1.5,
                skirt_depth: 30.0,
                view_limit: 12_000.0,
                refresh_distance: 8.0,
                tiles_started_per_frame: 16,
                open_color: Color::srgb(0.55, 0.55, 0.52),
                blocked_color: Color::srgb(0.22, 0.2, 0.2),
                route_color: Color::srgb(0.8, 0.78, 0.7),
                route_width: 8.0,
                texture: dressed.then(|| GroundTexture {
                    color: "ground/Painted_Ground_Color.jpg".into(),
                    normal: "ground/Flat_Normal.jpg".into(),
                    roughness: "ground/Painted_Ground_Roughness.jpg".into(),
                    tile_size: 8.0,
                }),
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
        })
        .add_systems(Startup, spawn_camera)
        .add_systems(Update, (tour, walk).chain())
        .run()
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera3d::default(), Transform::default()));
}

fn tour(
    mut tour: ResMut<Tour>,
    time: Res<Time<Real>>,
    shown: Res<WorldShown>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut commands: Commands,
) {
    let now = time.elapsed_secs();
    let tour = &mut *tour;
    let Some(view) = tour.views.get(tour.current) else {
        return;
    };

    if let Some(frames) = tour.saving_for {
        if frames == FRAMES_TO_SAVE {
            tour.saving_for = None;
            tour.current += 1;
            tour.started = now;
            tour.frames = 0;
        } else {
            tour.saving_for = Some(frames + 1);
        }
        return;
    }

    **camera = Transform::from_translation(view.eye).looking_at(view.target, Vec3::Y);
    // The window is empty until then.
    if !shown.get() {
        tour.started = now;
    }
    let measured = now - tour.started - SETTLE_SECS;
    if measured >= MEASURE_SECS {
        println!("{}: {:.0} fps", view.name, tour.frames as f32 / measured);
        let file = tour.folder.join(format!("{}.png", view.name));
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(file));
        tour.saving_for = Some(0);
    } else if measured >= 0.0 {
        tour.frames += 1;
    }
}

fn walk(
    tour: Res<Tour>,
    mut walks: ResMut<Walks>,
    time: Res<Time<Real>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    if tour.current < tour.views.len() {
        return;
    }
    let walks = &mut *walks;
    let now = time.elapsed_secs();
    let Some(walk) = walks.waiting.first() else {
        exit.write(AppExit::Success);
        return;
    };
    let started = *walks.started.get_or_insert(now);
    let walked_secs = (now - started - WALK_SETTLE_SECS).max(0.0);
    let length = walk.from.distance(walk.to);
    let gone = (walked_secs * walk.speed).min(length);
    let at = walk.from.move_towards(walk.to, gone);
    let yaw = yaw_towards(walk.from, walk.to);
    let view = View::in_game(walk.name(), &walks.zone, at, yaw);
    **camera = Transform::from_translation(view.eye).looking_at(view.target, Vec3::Y);
    if walked_secs == 0.0 {
        return;
    }
    walks.frames += 1;
    if walked_secs * WALK_FRAMES_PER_SEC >= walks.saved as f32 {
        let file = format!("{}_{:04}.png", view.name, walks.saved);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(walks.folder.join(file)));
        walks.saved += 1;
    }
    if gone >= length {
        println!(
            "{}: {:.0} fps",
            view.name,
            walks.frames as f32 / walked_secs
        );
        walks.waiting.remove(0);
        walks.started = None;
        walks.saved = 0;
        walks.frames = 0;
    }
}
