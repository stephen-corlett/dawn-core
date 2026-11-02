//! Captures a zone's shape from above and from a player's eye, and reports the frame rate of each
//! view. This is `zone-view` in docs/zone-pipeline.md. Run it with
//! `just zone-view <shape file> <folder>`, and keep the folder outside the repository.

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::{PresentMode, WindowResolution};
use bevy::winit::WinitSettings;
use movement::WalkSurface;
use std::path::PathBuf;
use std::sync::Arc;
use world::client::{Mood, ZoneClientPlugin, ZoneGroundConfig};
use world::{Zone, ZoneShape};

const WINDOW_SIZE: (u32, u32) = (1280, 720);
const EYE_HEIGHT: f32 = 1.6;
/// How much ground is drawn past everything authored, as a share of the zone's width.
const GROUND_MARGIN: f32 = 0.4;
const ABOVE_HEIGHT_PER_WIDTH: f32 = 0.9;
const SETTLE_SECS: f32 = 2.5;
const MEASURE_SECS: f32 = 1.0;
const FRAMES_TO_SAVE: u32 = 30;

struct View {
    name: String,
    eye: Vec3,
    target: Vec3,
}

fn views(zone: &Zone) -> Vec<View> {
    let shape = zone.shape();
    let (middle, width) = shape.extent();
    let above = View {
        name: "above".into(),
        eye: middle.extend(width * ABOVE_HEIGHT_PER_WIDTH).xzy() + Vec3::Z,
        target: middle.extend(0.0).xzy(),
    };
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
        let sights = shape.landmarks.iter().map(move |sight| {
            let at = Vec2::new(sight.at.0, sight.at.1);
            let middle = if sight.natural {
                0.0
            } else {
                sight.height * 0.5
            };
            View {
                name: format!("{file}_to_{}", sight.name.replace(' ', "_")),
                eye,
                target: at.extend(zone.ground_height(at) + middle).xzy(),
            }
        });
        around.into_iter().chain(sights)
    });
    std::iter::once(above).chain(places).collect()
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
        eprintln!("usage: zone_view <shape file> <folder>");
        return AppExit::error();
    };
    let text = std::fs::read_to_string(&shape).expect("the shape file can be read");
    let zone = Zone::new(
        ZoneShape::parse(&text).expect("the shape is valid"),
        Vec::new(),
    );
    let (center, width) = zone.shape().extent();
    std::fs::create_dir_all(&folder).expect("the folder can be made");

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Zone view".into(),
                resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1),
                present_mode: PresentMode::AutoNoVsync,
                ..default()
            }),
            ..default()
        }))
        // Bevy slows an unfocused window to 60 frames a second, which reads as a false frame rate.
        .insert_resource(WinitSettings::continuous())
        .insert_resource(Tour {
            views: views(&zone),
            folder: folder.into(),
            current: 0,
            started: 0.0,
            frames: 0,
            saving_for: None,
        })
        .add_plugins(ZoneClientPlugin {
            zone: Arc::new(zone),
            ground: ZoneGroundConfig {
                center,
                size: width * (1.0 + GROUND_MARGIN),
                tile_cells: 32,
                deepest_level: 7,
                detail: 1.5,
                skirt_depth: 30.0,
                view_limit: 12_000.0,
                refresh_distance: 8.0,
                tiles_started_per_frame: 16,
                open_color: Color::srgb(0.55, 0.55, 0.52),
                blocked_color: Color::srgb(0.22, 0.2, 0.2),
            },
            landmark_color: Color::srgb(0.75, 0.73, 0.7),
            mood: Mood {
                sun_color: Color::srgb(1.0, 0.8, 0.58),
                sun_illuminance: 130_000.0,
                sun_position: Vec3::new(45.0, 24.0, 18.0),
                exposure_ev100: 14.0,
                sky_light: 1.8,
                fog_color: Color::srgb(0.42, 0.5, 0.53),
                fog_start: 300.0,
                fog_end: 9_000.0,
                shadow_distance: 3_000.0,
                shadow_cascades: 3,
                shadow_resolution: 2048,
                saturation: 0.78,
                glow: 0.08,
            },
        })
        .add_systems(Startup, spawn_camera)
        .add_systems(Update, tour)
        .run()
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((Camera3d::default(), Transform::default()));
}

fn tour(
    mut tour: ResMut<Tour>,
    time: Res<Time<Real>>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    let now = time.elapsed_secs();
    let tour = &mut *tour;
    let Some(view) = tour.views.get(tour.current) else {
        exit.write(AppExit::Success);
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
