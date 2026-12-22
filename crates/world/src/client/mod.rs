//! Draws the world: the ground, everything growing on it, and its mood.

mod dressing;
mod foliage;
mod ground;
mod ground_blend;
mod landmarks;
mod mood;
mod place_labels;
mod props;
mod simpler;
mod sites;
mod sky;
mod smoke;
mod stand_ins;
mod turf;
mod zone_ground;

pub use dressing::DressingConfig;
pub use foliage::FoliageConfig;
pub use ground::{GroundPalette, GroundTexture};
pub use mood::Mood;
pub use place_labels::PlaceLabelConfig;
pub use turf::TurfConfig;
pub use zone_ground::ZoneGroundConfig;

use crate::{Forest, Zone};
use bevy::prelude::*;
use bevy::shader::load_shader_library;
use std::sync::Arc;

/// Draws a zone: its ground out to the horizon, its mood, and whatever it's dressed with so far.
/// Grey shapes stand in for anything without art.
pub struct ZoneClientPlugin {
    pub zone: Arc<Zone>,
    pub ground: ZoneGroundConfig,
    pub dressing: DressingConfig,
    pub turf: TurfConfig,
    pub foliage: FoliageConfig,
    pub landmark_color: Color,
    pub site_color: Color,
    pub place_labels: PlaceLabelConfig,
    pub mood: Mood,
}

impl Plugin for ZoneClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            zone_ground::ZoneGroundPlugin {
                zone: self.zone.clone(),
                config: self.ground.clone(),
            },
            dressing::DressingPlugin {
                zone: self.zone.clone(),
                config: self.dressing.clone(),
            },
            landmarks::LandmarksPlugin {
                zone: self.zone.clone(),
                color: self.landmark_color,
            },
            sites::SitesPlugin {
                zone: self.zone.clone(),
                color: self.site_color,
            },
            place_labels::PlaceLabelsPlugin {
                zone: self.zone.clone(),
                config: self.place_labels,
            },
            mood::MoodPlugin { mood: self.mood },
        ));
        app.add_plugins((
            sky::SkyPlugin {
                zone: self.zone.clone(),
                view_limit: self.ground.view_limit,
            },
            turf::TurfPlugin {
                zone: self.zone.clone(),
                config: self.turf,
            },
            smoke::SmokePlugin {
                zone: self.zone.clone(),
            },
            foliage::FoliagePlugin {
                config: self.foliage.clone(),
            },
        ));
    }
}

/// Loads the breeze that everything growing shares. Doing it twice is harmless.
fn embed_wind(app: &mut App) {
    load_shader_library!(app, "wind.wesl");
}

pub struct WorldClientPlugin {
    pub forest: Arc<Forest>,
    pub mood: Mood,
    pub ground: GroundPalette,
    pub ground_texture: GroundTexture,
}

impl Plugin for WorldClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            ground::GroundPlugin {
                forest: self.forest.clone(),
                palette: self.ground,
                texture: self.ground_texture.clone(),
            },
            props::PropsPlugin {
                forest: self.forest.clone(),
            },
            mood::MoodPlugin { mood: self.mood },
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Planting, WorldConfig, ZoneShape};
    use bdd::spec;
    use bevy::light::atmosphere::ScatteringMedium;

    fn plugin() -> WorldClientPlugin {
        WorldClientPlugin {
            forest: Arc::new(Forest::new(WorldConfig {
                seed: 7,
                half_extent: 10.0,
                margin: 2.0,
                clearing_radius: 3.0,
                hill_height: 1.0,
                hill_spacing: 8.0,
                rim_height: 3.0,
                trail_radius: 6.0,
                trail_width: 1.0,
                plantings: vec![Planting {
                    model: "tree.gltf",
                    count: 3,
                    scale: Vec2::ONE,
                    reach: 10.0,
                    spacing: 2.0,
                    solid_radius: 0.5,
                    in_clearing: false,
                }],
            })),
            mood: Mood {
                sun_color: Color::WHITE,
                sun_illuminance: 130_000.0,
                sun_position: Vec3::new(30.0, 20.0, 10.0),
                exposure_ev100: 14.0,
                sky_light: 1.0,
                fog_color: Color::BLACK,
                fog_start: 10.0,
                fog_end: 80.0,
                shadow_distance: 60.0,
                shadow_cascades: 2,
                shadow_resolution: 1024,
                saturation: 0.8,
                contrast: 1.0,
                glow: 0.1,
            },
            ground: GroundPalette {
                moss: Color::BLACK,
                grass: Color::WHITE,
                dirt: Color::BLACK,
            },
            ground_texture: GroundTexture {
                color: "color.jpg".into(),
                normal: "normal.jpg".into(),
                roughness: "roughness.jpg".into(),
                tile_size: 4.0,
            },
        }
    }

    #[spec]
    fn the_whole_plugin() {
        given("a client with the world plugin", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.init_asset::<WorldAsset>();
            app.init_asset::<ScatteringMedium>();
            app.init_asset::<Image>();
            app.add_plugins(plugin());

            when("it starts", || {
                app.update();
                let mut ground = app.world_mut().query::<&Mesh3d>();
                let mut props = app.world_mut().query::<&WorldAssetRoot>();
                let mut suns = app.world_mut().query::<&DirectionalLight>();

                test("the ground, props, and sun all appear", || {
                    assert_eq!(ground.iter(app.world()).count(), 1);
                    assert!(props.iter(app.world()).count() > 0);
                    assert_eq!(suns.iter(app.world()).count(), 1);
                });
            });
        });

        given("a client with the zone plugin", || {
            let shape = include_str!("../../assets/zones/sample.ron");
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.init_asset::<ScatteringMedium>();
            app.init_asset::<WorldAsset>();
            app.init_asset::<bevy::shader::Shader>();
            app.add_plugins(ZoneClientPlugin {
                zone: Arc::new(Zone::new(ZoneShape::parse(shape).unwrap(), Vec::new())),
                ground: ZoneGroundConfig {
                    center: Vec2::ZERO,
                    size: 1000.0,
                    tile_cells: 2,
                    deepest_level: 1,
                    detail: 1.0,
                    skirt_depth: 5.0,
                    view_limit: 2_000.0,
                    refresh_distance: 10.0,
                    tiles_started_per_frame: 4,
                    open_color: Color::WHITE,
                    blocked_color: Color::BLACK,
                    route_color: Color::WHITE,
                    route_width: 4.0,
                    texture: None,
                    floor_texture: None,
                    dry_floor_texture: None,
                    dirt_texture: None,
                    region_wander: 1.0,
                    dirt_wander: 0.5,
                    turf_from: 10.0,
                    turf_to: 40.0,
                },
                dressing: DressingConfig {
                    cell_size: 40.0,
                    refresh_distance: 8.0,
                    cells_spawned_per_frame: 8,
                    linger: 20.0,
                    load_ahead: 20.0,
                    fade: 0.2,
                    simpler_reach: 2.0,
                    stand_ins_from: 200.0,
                    far_leaves: "leaves.png".into(),
                },
                turf: TurfConfig {
                    cell_size: 8.0,
                    full_to: 10.0,
                    reach: 20.0,
                    thinning: 1.5,
                    widest: 6.0,
                    sway: 0.1,
                    cells_started_per_frame: 4,
                },
                foliage: FoliageConfig {
                    textures: vec!["Leaves".into()],
                    sway: 1.0,
                    glow: 0.4,
                },
                landmark_color: Color::WHITE,
                site_color: Color::WHITE,
                place_labels: PlaceLabelConfig {
                    height: 3.0,
                    reach: 100.0,
                    site_reach: 40.0,
                    font_size: 16.0,
                },
                mood: plugin().mood,
            });

            when("it starts", || {
                app.update();
                let mut suns = app.world_mut().query::<&DirectionalLight>();

                test("the zone has a sun", || {
                    assert_eq!(suns.iter(app.world()).count(), 1);
                });
            });
        });
    }
}
