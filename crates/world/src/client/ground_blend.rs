//! The material of a zone's ground. It lays each dressed region's floor and any bare dirt over the
//! zone's own ground, with ragged edges that don't follow the ground's triangles.

use super::ground::tiling_texture;
use super::zone_ground::ZoneGroundConfig;
use crate::dressing::{MAX_DIRT_LEGS, MAX_REGION_EDGES, MAX_REGIONS, Rgb};
use crate::shape::outline_edges;
use crate::{Dressing, Zone};
use bevy::asset::embedded_asset;
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

pub(super) type BlendedGround = ExtendedMaterial<StandardMaterial, GroundBlend>;

/// How much of what shows of far turf is the tips of its blades.
const TURF_TIP_SHARE: f32 = 0.5;

pub(super) struct GroundBlendPlugin;

impl Plugin for GroundBlendPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "ground_blend.wesl");
        app.add_plugins(MaterialPlugin::<BlendedGround>::default());
    }
}

/// What's laid over the ground, and what it's made of. A surface with no texture shows its flat
/// color.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct GroundBlend {
    #[uniform(100)]
    layers: Layers,
    #[texture(101)]
    #[sampler(102)]
    pub floor: Option<Handle<Image>>,
    #[texture(103)]
    #[sampler(104)]
    pub dirt: Option<Handle<Image>>,
    #[texture(105)]
    #[sampler(106)]
    pub dry_floor: Option<Handle<Image>>,
}

impl MaterialExtension for GroundBlend {
    fn fragment_shader() -> ShaderRef {
        "embedded://world/client/ground_blend.wesl".into()
    }
}

impl GroundBlend {
    pub fn new(assets: &AssetServer, zone: &Zone, config: &ZoneGroundConfig) -> Self {
        let load =
            |path: &Option<String>| path.as_ref().map(|path| tiling_texture(assets, path, true));
        Self {
            layers: Layers::new(zone.dressing(), config),
            floor: load(&config.floor_texture),
            dirt: load(&config.dirt_texture),
            dry_floor: load(&config.dry_floor_texture),
        }
    }
}

/// These match the structs in `ground_blend.wesl`.
#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct RegionLayer {
    /// The color, then how dry it is.
    tint: Vec4,
    /// The corners of a box around it, so that most pixels can skip it.
    bounds: Vec4,
    /// The color of its turf from far off, then 1 if it has any.
    turf: Vec4,
    first_edge: u32,
    edge_count: u32,
}

#[derive(ShaderType, Clone, Copy, Debug, Default)]
struct DirtLayer {
    leg: Vec4,
    tint_and_reach: Vec4,
}

#[derive(ShaderType, Clone, Debug)]
struct Layers {
    regions: [RegionLayer; MAX_REGIONS],
    edges: [Vec4; MAX_REGION_EDGES],
    dirt: [DirtLayer; MAX_DIRT_LEGS],
    region_count: u32,
    dirt_count: u32,
    tile_size: f32,
    region_wander: f32,
    dirt_wander: f32,
    /// How far off blades of turf thin out, and how far off the last ones are.
    turf_from: f32,
    turf_to: f32,
}

impl Layers {
    /// Nothing is laid over a blockout. Parsing dressing rejects more than fits here.
    fn new(dressing: Option<&Dressing>, config: &ZoneGroundConfig) -> Self {
        let mut layers = Self {
            regions: [RegionLayer::default(); MAX_REGIONS],
            edges: [Vec4::ZERO; MAX_REGION_EDGES],
            dirt: [DirtLayer::default(); MAX_DIRT_LEGS],
            region_count: 0,
            dirt_count: 0,
            tile_size: config.texture.as_ref().map_or(1.0, |t| t.tile_size),
            region_wander: config.region_wander,
            dirt_wander: config.dirt_wander,
            turf_from: config.turf_from,
            turf_to: config.turf_to,
        };
        let Some(dressing) = dressing else {
            return layers;
        };
        let mut next_edge = 0;
        // The shader lays each region over the last, and the first one listed has to end up on top.
        let regions = dressing.authored().regions.iter().rev();
        for (layer, region) in layers.regions.iter_mut().zip(regions) {
            let first_edge = next_edge;
            let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
            for (from, to) in outline_edges(&region.outline) {
                layers.edges[next_edge] = ends(from, to);
                (low, high) = (low.min(from), high.max(from));
                next_edge += 1;
            }
            *layer = RegionLayer {
                tint: linear(region.ground).extend(region.dry),
                bounds: ends(low, high),
                turf: region.turf.map_or(Vec4::ZERO, |turf| {
                    let (root, tip) = (linear(turf.root), linear(turf.tip));
                    root.lerp(tip, TURF_TIP_SHARE).extend(1.0)
                }),
                first_edge: first_edge as u32,
                edge_count: (next_edge - first_edge) as u32,
            };
            layers.region_count += 1;
        }
        let legs = dressing.authored().dirt.iter().flat_map(|dirt| {
            let tint_and_reach = linear(dirt.color).extend(dirt.width * 0.5);
            dirt.legs().map(move |(from, to)| DirtLayer {
                leg: ends(from, to),
                tint_and_reach,
            })
        });
        for (layer, leg) in layers.dirt.iter_mut().zip(legs) {
            *layer = leg;
            layers.dirt_count += 1;
        }
        layers
    }
}

fn ends(from: Vec2, to: Vec2) -> Vec4 {
    Vec4::new(from.x, from.y, to.x, to.y)
}

fn linear((red, green, blue): Rgb) -> Vec3 {
    LinearRgba::from(Color::srgb(red, green, blue)).to_vec3()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;

    const SHAPE: &str = r#"
        ZoneShape(name: "test vale", seed: 7, base_height: 5.0,
            detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [])
    "#;

    const DRESSING: &str = r#"
        ZoneDressing(
            seed: 3,
            mood: ZoneMood(
                sun_color: (1.0, 0.8, 0.6), sun_illuminance: 100.0,
                sun_position: (10.0, 10.0, 10.0), exposure_ev100: 14.0, sky_light: 1.0,
                air: Air(color: (0.5, 0.5, 0.5), start: 100.0, end: 9000.0),
                shadow_distance: 3000.0, shadow_cascades: 3, shadow_resolution: 1024,
                saturation: 0.8, glow: 0.1,
            ),
            route_clearance: 6.0, site_clearance: 4.0, place_clearance: 20.0,
            regions: [
                DressedRegion(name: "the wood", why: "It was never felled",
                    outline: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)],
                    ground: (1.0, 0.0, 0.0), stands: []),
                DressedRegion(name: "the marsh", why: "The stream spreads here",
                    outline: [(200.0, 0.0), (300.0, 0.0), (300.0, 100.0)],
                    ground: (0.0, 1.0, 0.0), stands: []),
            ],
            dirt: [
                Dirt(name: "the path", why: "Feet wore it", width: 4.0, color: (0.0, 0.0, 1.0),
                    line: [(0.0, 0.0), (50.0, 0.0), (50.0, 50.0)]),
                Dirt(name: "the yard", why: "Pigs wore it", width: 15.0, color: (1.0, 1.0, 1.0),
                    line: [(20.0, 30.0)]),
            ],
        )
    "#;

    fn config() -> ZoneGroundConfig {
        ZoneGroundConfig {
            center: Vec2::ZERO,
            size: 800.0,
            tile_cells: 4,
            deepest_level: 3,
            detail: 1.0,
            skirt_depth: 5.0,
            view_limit: 9_000.0,
            refresh_distance: 10.0,
            tiles_started_per_frame: 64,
            open_color: Color::WHITE,
            blocked_color: Color::BLACK,
            route_color: Color::WHITE,
            route_width: 4.0,
            texture: None,
            floor_texture: None,
            dry_floor_texture: None,
            dirt_texture: None,
            region_wander: 1.5,
            dirt_wander: 0.4,
            turf_from: 10.0,
            turf_to: 40.0,
        }
    }

    #[spec]
    fn laying_the_ground() {
        given("dressing with two regions, a path, and a yard", || {
            let zone = Zone::dressed(
                ZoneShape::parse(SHAPE).unwrap(),
                ZoneDressing::parse(DRESSING).unwrap(),
            );
            let layers = Layers::new(zone.dressing(), &config());

            when("its layers are made", || {
                test("each region has its own color and outline", || {
                    assert_eq!(layers.region_count, 2);
                    let [marsh, wood] = [layers.regions[0], layers.regions[1]];
                    assert_eq!((marsh.first_edge, marsh.edge_count), (0, 3));
                    assert_eq!((wood.first_edge, wood.edge_count), (3, 4));
                    assert_eq!(wood.bounds, Vec4::new(0.0, 0.0, 100.0, 100.0));
                    assert_eq!(wood.tint, Vec4::new(1.0, 0.0, 0.0, 0.0));
                    assert_eq!(marsh.tint, Vec4::new(0.0, 1.0, 0.0, 0.0));
                });

                test("an outline closes back to its first point", || {
                    assert_eq!(layers.edges[2], Vec4::new(300.0, 100.0, 200.0, 0.0));
                    assert_eq!(layers.edges[6], Vec4::new(0.0, 100.0, 0.0, 0.0));
                });

                test(
                    "a path has a leg for each stretch, reaching half its width",
                    || {
                        let [first, second] = [layers.dirt[0], layers.dirt[1]];
                        assert_eq!(first.leg, Vec4::new(0.0, 0.0, 50.0, 0.0));
                        assert_eq!(second.leg, Vec4::new(50.0, 0.0, 50.0, 50.0));
                        assert_eq!(first.tint_and_reach, Vec4::new(0.0, 0.0, 1.0, 2.0));
                    },
                );

                test("a yard is one leg with no length", || {
                    assert_eq!(layers.dirt_count, 3);
                    assert_eq!(layers.dirt[2].leg, Vec4::new(20.0, 30.0, 20.0, 30.0));
                    assert_eq!(layers.dirt[2].tint_and_reach.w, 7.5);
                });
            });
        });

        given("a blockout", || {
            let layers = Layers::new(None, &config());

            when("its layers are made", || {
                test("nothing is laid over the ground", || {
                    assert_eq!((layers.region_count, layers.dirt_count), (0, 0));
                });
            });
        });
    }
}
