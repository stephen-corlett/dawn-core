//! Grows short grass around the camera, on regions that have turf. Blades are built cell by cell
//! away from the main thread, and never planted as props, because nobody can touch them and the
//! server doesn't need to know.
//!
//! Every blade has its own distance to go at, so turf thins out a blade at a time and never ends in
//! an edge. The blades that are left grow wider to cover for the rest. Far cells leave out only
//! blades that are already gone, so swapping one for a fuller one changes nothing on screen.

use crate::{Turf, Zone, terrain};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::math::ops;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use movement::WalkSurface;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type TurfMaterial = ExtendedMaterial<StandardMaterial, SwayingTurf>;

/// How far turf keeps from bare dirt, so that a path's edge stays clear.
const DIRT_MARGIN: f32 = 0.15;
/// How big the patches are where turf grows thick and thin.
const PATCH_SIZE: f32 = 5.0;
/// How far a region's edge strays, and how big its bends are.
const EDGE_STRAY: f32 = 5.0;
const EDGE_SIZE: f32 = 7.0;
/// Turf stands mostly upright to the light, as a field does, whichever way a blade faces.
const UPRIGHT: f32 = 0.75;
/// Each level of detail starts at twice the distance of the one before.
const LEVELS: u32 = 5;
/// How much nearer than it has to a cell takes on more blades, so that they're grown by the time
/// they show.
const GROW_AHEAD: f32 = 6.0;
/// The last blades go over this share of the turf's reach.
const LAST_BLADES: f32 = 0.45;

/// How turf is drawn. These are tuning, so the game supplies them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurfConfig {
    /// How wide one cell of turf is.
    pub cell_size: f32,
    /// How far from the camera every blade is drawn.
    pub full_to: f32,
    /// How far from the camera the last blades are.
    pub reach: f32,
    /// How fast blades thin out past that. At 1, half are left at twice the distance, and at 2, a
    /// quarter are.
    pub thinning: f32,
    /// The most a blade is widened to cover for the ones that have gone.
    pub widest: f32,
    /// How far the wind moves the tip of a blade.
    pub sway: f32,
    /// How many cells can start growing in one frame.
    pub cells_started_per_frame: usize,
}

pub(super) struct TurfPlugin {
    pub zone: Arc<Zone>,
    pub config: TurfConfig,
}

impl Plugin for TurfPlugin {
    fn build(&self, app: &mut App) {
        let grows = self.zone.dressing().is_some_and(|dressing| {
            let mut regions = dressing.authored().regions.iter();
            regions.any(|region| region.turf.is_some())
        });
        if !grows {
            return;
        }
        super::embed_wind(app);
        embedded_asset!(app, "turf.wesl");
        app.add_plugins(MaterialPlugin::<TurfMaterial>::default());
        let zone = self.zone.clone();
        let config = self.config;
        app.add_systems(
            Startup,
            move |mut commands: Commands, mut materials: ResMut<Assets<TurfMaterial>>| {
                commands.insert_resource(TurfCells {
                    zone: zone.clone(),
                    config,
                    material: materials.add(TurfMaterial {
                        base: StandardMaterial {
                            perceptual_roughness: 1.0,
                            reflectance: 0.1,
                            double_sided: true,
                            cull_mode: None,
                            ..default()
                        },
                        extension: SwayingTurf {
                            settings: TurfSettings {
                                full_to: config.full_to,
                                reach: config.reach,
                                thinning: config.thinning,
                                widest: config.widest,
                                sway: config.sway,
                            },
                        },
                    }),
                    grown: HashMap::new(),
                    growing: HashMap::new(),
                });
            },
        );
        app.add_systems(Update, grow_turf);
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct SwayingTurf {
    #[uniform(100)]
    settings: TurfSettings,
}

/// This matches the struct in `turf.wesl`.
#[derive(ShaderType, Clone, Copy, Debug)]
struct TurfSettings {
    full_to: f32,
    reach: f32,
    thinning: f32,
    widest: f32,
    sway: f32,
}

impl TurfConfig {
    /// How far off a blade goes. Blades are ranked from 0, the last to go, to 1.
    fn goes_at(&self, rank: f32) -> f32 {
        let thins_at = self.full_to * ops::powf(rank.max(1.0e-4), -1.0 / self.thinning);
        // What would outlast the turf's reach goes a little before it, each blade at its own time.
        let spread = (rank * 977.0).fract() * LAST_BLADES;
        thins_at.min(self.reach * (1.0 - spread))
    }

    /// How far off a level of detail is enough. It leaves out every blade that has gone by then.
    fn level_starts(&self, level: u32) -> f32 {
        match level {
            0 => 0.0,
            level => self.full_to * (1 << (level - 1)) as f32,
        }
    }

    fn level_at(&self, gap: f32) -> u32 {
        let enough = |level: &u32| self.level_starts(*level) + GROW_AHEAD <= gap;
        (1..LEVELS).rev().find(enough).unwrap_or(0)
    }
}

impl MaterialExtension for SwayingTurf {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/turf.wesl".into()
    }

    /// Blades are too fine for contact shadows to matter, and drawing them twice isn't worth it.
    fn enable_prepass() -> bool {
        false
    }
}

#[derive(Resource)]
struct TurfCells {
    zone: Arc<Zone>,
    config: TurfConfig,
    material: Handle<TurfMaterial>,
    /// Cells that are done, and the level of each. A cell where nothing grows has no entity.
    grown: HashMap<IVec2, (u32, Option<Entity>)>,
    growing: HashMap<IVec2, (u32, Task<Option<Mesh>>)>,
}

/// The cells within reach of a point and how far off each is, nearest first.
fn cells_near(at: Vec2, size: f32, reach: f32) -> Vec<(IVec2, f32)> {
    let middle = (at / size).floor().as_ivec2();
    let across = (reach / size).ceil() as i32 + 1;
    let gap = |cell: &IVec2| {
        let low = cell.as_vec2() * size;
        at.distance(at.clamp(low, low + Vec2::splat(size)))
    };
    let mut cells: Vec<(IVec2, f32)> = (-across..=across)
        .flat_map(|x| (-across..=across).map(move |z| middle + IVec2::new(x, z)))
        .map(|cell| (cell, gap(&cell)))
        .filter(|(_, gap)| *gap < reach)
        .collect();
    cells.sort_by(|a, b| a.1.total_cmp(&b.1));
    cells
}

fn grow_turf(
    cells: Option<ResMut<TurfCells>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let (Some(mut cells), Ok(camera)) = (cells, cameras.single()) else {
        return;
    };
    let cells = &mut *cells;
    let size = cells.config.cell_size;
    let near = cells_near(camera.translation().xz(), size, cells.config.reach);
    let wanted: HashSet<IVec2> = near.iter().map(|(cell, _)| *cell).collect();

    let mut done = Vec::new();
    cells
        .growing
        .retain(|cell, (level, task)| match check_ready(task) {
            Some(mesh) => {
                done.push((*cell, *level, mesh));
                false
            }
            None => true,
        });
    for (cell, level, mesh) in done {
        let corner = (cell.as_vec2() * size).extend(0.0).xzy();
        let entity = mesh.map(|mesh| {
            let drawn = (
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(cells.material.clone()),
                Transform::from_translation(corner),
                NotShadowCaster,
            );
            commands.spawn(drawn).id()
        });
        // The cell's other version stays until this one is ready, so the ground is never bare.
        if let Some((_, Some(old))) = cells.grown.insert(cell, (level, entity)) {
            commands.entity(old).despawn();
        }
    }
    cells.grown.retain(|cell, (_, entity)| {
        let keep = wanted.contains(cell);
        if let (false, Some(entity)) = (keep, entity) {
            commands.entity(*entity).despawn();
        }
        keep
    });

    let pool = AsyncComputeTaskPool::get();
    let config = cells.config;
    let missing = near
        .into_iter()
        .map(|(cell, gap)| (cell, config.level_at(gap)))
        .filter(|(cell, level)| {
            let grown = cells.grown.get(cell).is_some_and(|(is, _)| is == level);
            !grown && !cells.growing.contains_key(cell)
        })
        .take(cells.config.cells_started_per_frame);
    for (cell, level) in missing.collect::<Vec<_>>() {
        let zone = cells.zone.clone();
        let task = pool.spawn(async move { turf_mesh(&zone, &config, cell, level) });
        cells.growing.insert(cell, (level, task));
    }
}

/// Every blade in a cell that a level of detail shows, as one mesh, or nothing where no turf grows.
fn turf_mesh(zone: &Zone, config: &TurfConfig, cell: IVec2, level: u32) -> Option<Mesh> {
    let size = config.cell_size;
    let starts = config.level_starts(level);
    let dressing = zone.dressing()?;
    let corner = cell.as_vec2() * size;
    let middle = corner + Vec2::splat(size * 0.5);
    let turf = turf_at(zone, middle).or_else(|| turf_at(zone, corner))?;
    let across = (size * turf.per_square_meter.sqrt()).ceil() as u32;
    let step = size / across as f32;
    let seed = dressing.authored().seed;
    let first = cell_stream(cell);

    let mut blades = Blades::default();
    for index in 0..across * across {
        let spot = first.wrapping_add(index);
        let random = |draw| terrain::random(seed, spot, draw);
        let goes_at = config.goes_at(random(18));
        if goes_at <= starts {
            continue;
        }
        let place = Vec2::new((index % across) as f32, (index / across) as f32);
        let local = (place + Vec2::new(random(10), random(11))) * step;
        let at = corner + local;
        let thick = terrain::noise(seed, at / PATCH_SIZE);
        if random(12) > 0.45 + thick * 0.9 {
            continue;
        }
        let Some(turf) = turf_at(zone, at) else {
            continue;
        };
        if dressing.is_dirt(at, DIRT_MARGIN + random(13) * 0.3) || zone.is_built_on(at) {
            continue;
        }
        let root = Vec3::new(local.x, zone.ground_height(at), local.y);
        blades.add(root, &turf, thick, [14, 15, 16, 17].map(random), goes_at);
    }
    blades.mesh()
}

/// Where a cell's own run of random numbers starts, so that no two cells look alike.
fn cell_stream(cell: IVec2) -> u32 {
    (cell.x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((cell.y as u32).wrapping_mul(0x85EB_CA77))
}

/// The turf at a point. A region's edge strays by a few meters, so that it never runs straight.
fn turf_at(zone: &Zone, at: Vec2) -> Option<Turf> {
    let dressing = zone.dressing()?;
    let seed = dressing.authored().seed;
    let stray = |stream| terrain::noise(seed + stream, at / EDGE_SIZE) * 2.0 - 1.0;
    let strayed = at + Vec2::new(stray(1), stray(2)) * EDGE_STRAY;
    dressing.region_at(strayed)?.turf
}

#[derive(Default)]
struct Blades {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    /// How far up its blade a vertex is, and how far off the blade goes.
    up: Vec<[f32; 2]>,
    /// How high a vertex stands above its root, and how far to the blade's side it is.
    rise: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Blades {
    fn add(&mut self, root: Vec3, turf: &Turf, thick: f32, random: [f32; 4], goes_at: f32) {
        let [turn, tall, lean, shade] = random;
        let height = turf.height * (0.45 + 0.75 * tall) * (0.6 + 0.6 * thick);
        let side = Vec2::from_angle(turn * core::f32::consts::TAU);
        let out = Vec3::new(-side.y, 0.0, side.x);
        let side = Vec3::new(side.x, 0.0, side.y) * turf.width * 0.5;
        let lean = out * height * (0.2 + 0.6 * lean);
        let normal = out.lerp(Vec3::Y, UPRIGHT).normalize().to_array();
        let first = self.positions.len() as u32;
        let linear = |(red, green, blue)| LinearRgba::from(Color::srgb(red, green, blue));
        let (low, high) = (linear(turf.root), linear(turf.tip));
        // Each blade curves over as it rises, and ends in a point.
        for (up, width) in [(0.0, 1.0), (0.55, 0.75), (1.0, 0.0)] {
            let middle = root + Vec3::Y * height * up + lean * up * up;
            let color = low.mix(&high, up) * (0.75 + 0.5 * shade);
            let ends: &[f32] = if width > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
            for end in ends {
                self.positions
                    .push((middle + side * width * end).to_array());
                self.normals.push(normal);
                self.colors.push([color.red, color.green, color.blue, 1.0]);
                self.up.push([up, goes_at]);
                self.rise
                    .push([height * up, turf.width * 0.5 * width * end]);
            }
        }
        let corners = [0, 1, 2, 2, 1, 3, 2, 3, 4];
        self.indices.extend(corners.map(|corner| first + corner));
    }

    fn mesh(self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.up)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.rise)
            .with_inserted_indices(Indices::U32(self.indices)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

    const SHAPE: &str = r#"
        ZoneShape(name: "test vale", seed: 7, base_height: 5.0,
            detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [],
            sites: [
                Site(name: "the hut", why: "Someone lives here", kind: Site,
                    at: (20.0, 4.0), seen_from: (0.0, 0.0),
                    parts: [SitePart(what: "the hut", at: (20.0, 4.0),
                        width: 7.9, depth: 7.9, height: 3.0)]),
            ])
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
                DressedRegion(name: "the meadow", why: "Sheep keep it short",
                    outline: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)],
                    ground: (0.2, 0.3, 0.1), stands: [],
                    turf: Some(Turf(per_square_meter: 9.0, height: 0.3, width: 0.04,
                        root: (0.2, 0.2, 0.1), tip: (0.5, 0.6, 0.2)))),
            ],
            dirt: [Dirt(name: "the path", why: "Feet wore it", width: 8.0,
                color: (0.4, 0.3, 0.2), line: [(0.0, 12.0), (8.0, 12.0)])],
        )
    "#;

    fn zone() -> Zone {
        Zone::dressed(
            ZoneShape::parse(SHAPE).unwrap(),
            ZoneDressing::parse(DRESSING).unwrap(),
        )
    }

    const CONFIG: TurfConfig = TurfConfig {
        cell_size: 8.0,
        full_to: 4.0,
        reach: 40.0,
        thinning: 1.5,
        widest: 6.0,
        sway: 0.1,
        cells_started_per_frame: 64,
    };

    fn roots(mesh: &Mesh) -> usize {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(positions)) => positions.len() / 5,
            _ => panic!("the mesh has no positions"),
        }
    }

    #[spec]
    fn growing_turf() {
        given("a meadow with a path and a hut", || {
            let zone = zone();
            let grow = |x, z, level| turf_mesh(&zone, &CONFIG, IVec2::new(x, z), level);

            when("a cell of open meadow grows", || {
                let full = roots(&grow(5, 5, 0).unwrap());

                test("it's most of the blades asked for", || {
                    assert!((300..=576).contains(&full), "{full} blades");
                });

                test("each level farther off has fewer", || {
                    let blades = |level| roots(&grow(5, 5, level).unwrap());
                    let all: Vec<_> = (0..LEVELS).map(blades).collect();
                    assert!(all[1..].is_sorted_by(|near, far| near > far), "{all:?}");
                    assert!(all[LEVELS as usize - 1] * 5 < full, "{all:?}");
                });

                test(
                    "a level leaves out only blades that have gone where it starts",
                    || {
                        for level in 1..LEVELS {
                            let starts = CONFIG.level_starts(level);
                            let lasting = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                                Some(VertexAttributeValues::Float32x2(up)) => {
                                    up.iter().filter(|up| up[1] > starts).count()
                                }
                                _ => panic!("the mesh has no distances"),
                            };
                            let (near, far) = (grow(5, 5, 0).unwrap(), grow(5, 5, level).unwrap());
                            assert_eq!(lasting(&near), lasting(&far));
                        }
                    },
                );

                test("it grows the same way every time", || {
                    assert_eq!(roots(&grow(5, 5, 0).unwrap()), full);
                });
            });

            when("a cell lies outside the meadow", || {
                test("nothing grows", || {
                    assert!(grow(-3, -3, 0).is_none());
                });
            });

            when("a cell is covered by the path", || {
                test("nothing grows", || {
                    assert!(grow(0, 1, 0).is_none());
                });
            });

            when("a cell is covered by the hut", || {
                test("only its edge grows", || {
                    let blades = grow(2, 0, 0).map_or(0, |mesh| roots(&mesh));
                    assert!(blades < 30, "{blades} blades");
                });
            });
        });
    }

    #[spec]
    fn streaming_turf() {
        given("an app with a camera in the meadow", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<bevy::shader::Shader>();
            app.add_plugins(TurfPlugin {
                zone: Arc::new(zone()),
                config: CONFIG,
            });
            let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 5.0, 50.0));
            let camera = app.world_mut().spawn((Camera3d::default(), at(50.0))).id();
            let settle = |app: &mut App| {
                for _ in 0..200 {
                    app.update();
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    let cells = app.world().resource::<TurfCells>();
                    if cells.growing.is_empty() && !cells.grown.is_empty() {
                        break;
                    }
                }
                app.update();
            };
            settle(&mut app);

            when("the turf has grown", || {
                test(
                    "far cells have fewer blades and near ones have them all",
                    || {
                        let cells = app.world().resource::<TurfCells>();
                        assert!(cells.grown.values().any(|(level, _)| *level > 1));
                        assert_eq!(cells.grown[&IVec2::new(6, 6)].0, 0);
                    },
                );
            });

            when("the camera leaves the meadow", || {
                app.world_mut().entity_mut(camera).insert(at(-500.0));
                settle(&mut app);
                let mut drawn = app.world_mut().query::<&Mesh3d>();

                test("its turf is gone", || {
                    assert_eq!(drawn.iter(app.world()).count(), 0);
                });
            });
        });
    }

    #[spec]
    fn thinning_out() {
        given("blades from the last to go to the first", || {
            let goes_at = |step: u32| CONFIG.goes_at(step as f32 / 1000.0);

            when("the camera moves off", || {
                test(
                    "they're all there up close, and all gone at the turf's reach",
                    || {
                        let all = || (0..=1000).map(goes_at);
                        assert!(all().all(|away| away >= CONFIG.full_to - 0.001));
                        assert!(all().all(|away| away <= CONFIG.reach));
                    },
                );

                test("no stretch loses many at once", || {
                    for meters in CONFIG.full_to as u32 + 2..CONFIG.reach as u32 {
                        let here = |away: &f32| *away as u32 == meters;
                        let going = (0..=1000).map(goes_at).filter(here).count();
                        assert!(going < 200, "{going} of 1000 go at {meters} m");
                    }
                });
            });

            when("a cell's level is chosen", || {
                test("it's one that still has every blade that shows", || {
                    for gap in 0..40 {
                        let level = CONFIG.level_at(gap as f32);
                        assert!(CONFIG.level_starts(level) <= gap as f32);
                    }
                });
            });
        });
    }
}
