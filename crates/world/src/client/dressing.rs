//! Draws what's planted in a zone. Real models only exist near the camera, in cells that come and
//! go as it moves, and everything past them is a cheap stand-in, or nothing if it's too small to
//! miss. The air also follows the camera here, thick in a wood and thin above it.

use crate::{Dressing, PlacedProp, Stand, StandIn, Zone};
use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

/// How many sides a stand-in has. Five reads as round from any distance it's drawn at.
const STAND_IN_SIDES: u32 = 5;
/// The rings a stand-in is built from, as a share of its height and of its width. The crown starts
/// a quarter of the way up, widest low down, like an oak's.
const STAND_IN_RINGS: [(f32, f32); 4] = [(0.0, 0.08), (0.25, 0.08), (0.45, 1.0), (0.8, 0.7)];
const STAND_IN_ROUGHNESS: f32 = 1.0;

/// How dressing is streamed. These are tuning, so the game supplies them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DressingConfig {
    /// How wide one cell of props is.
    pub cell_size: f32,
    /// How far the camera moves before the cells are chosen again.
    pub refresh_distance: f32,
    /// How many cells of one stand can appear in one frame.
    pub cells_spawned_per_frame: usize,
    /// How far past its reach a cell stays, so that walking along an edge doesn't churn it.
    pub linger: f32,
}

pub(super) struct DressingPlugin {
    pub zone: Arc<Zone>,
    pub config: DressingConfig,
}

impl Plugin for DressingPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let config = self.config;
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  assets: Res<AssetServer>,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<StandardMaterial>>| {
                let Some(dressing) = zone.dressing() else {
                    return;
                };
                let stands: Vec<Stand> = dressing.stands().cloned().collect();
                let scenes = stands
                    .iter()
                    .map(|stand| {
                        assets.load(GltfAssetLabel::Scene(0).from_asset(stand.model.clone()))
                    })
                    .collect();
                let material = materials.add(StandardMaterial {
                    perceptual_roughness: STAND_IN_ROUGHNESS,
                    ..default()
                });
                let stand_ins = stand_in_cells(dressing, &stands, config.cell_size)
                    .into_iter()
                    .map(|(cell, (mesh, reach))| {
                        let entity = commands
                            .spawn((
                                Mesh3d(meshes.add(mesh)),
                                MeshMaterial3d(material.clone()),
                                Visibility::default(),
                            ))
                            .id();
                        StandInCell {
                            middle: cell_middle(cell, config.cell_size),
                            reach,
                            entity,
                        }
                    })
                    .collect();
                commands.insert_resource(Streamed {
                    zone: zone.clone(),
                    config,
                    cells: prop_cells(dressing.props(), config.cell_size),
                    stands,
                    scenes,
                    stand_ins,
                    chosen_from: None,
                    wanted: Vec::new(),
                    spawned: HashMap::new(),
                });
            },
        );
        app.add_systems(Update, (stream_cells, follow_air));
    }
}

/// One stand within one cell.
type CellKey = (IVec2, usize);

struct StandInCell {
    middle: Vec2,
    /// How close the camera has to be for real trees to take over.
    reach: f32,
    entity: Entity,
}

#[derive(Resource)]
struct Streamed {
    zone: Arc<Zone>,
    config: DressingConfig,
    cells: HashMap<CellKey, Vec<u32>>,
    stands: Vec<Stand>,
    scenes: Vec<Handle<WorldAsset>>,
    stand_ins: Vec<StandInCell>,
    /// Where the camera was when the cells were last chosen.
    chosen_from: Option<Vec2>,
    /// Cells that should exist and don't yet, nearest last.
    wanted: Vec<CellKey>,
    spawned: HashMap<CellKey, Entity>,
}

fn cell_of(at: Vec2, size: f32) -> IVec2 {
    (at / size).floor().as_ivec2()
}

fn cell_middle(cell: IVec2, size: f32) -> Vec2 {
    (cell.as_vec2() + Vec2::splat(0.5)) * size
}

fn prop_cells(props: &[PlacedProp], size: f32) -> HashMap<CellKey, Vec<u32>> {
    let mut cells: HashMap<CellKey, Vec<u32>> = HashMap::new();
    for (index, prop) in props.iter().enumerate() {
        let key = (cell_of(prop.position.xz(), size), prop.planting);
        cells.entry(key).or_default().push(index as u32);
    }
    cells
}

/// One merged mesh per cell, holding every tree there that has a stand-in, and how close the camera
/// has to be before the real trees replace it.
fn stand_in_cells(dressing: &Dressing, stands: &[Stand], size: f32) -> HashMap<IVec2, (Mesh, f32)> {
    let mut cells: HashMap<IVec2, (Vec<(Vec3, f32, StandIn)>, f32)> = HashMap::new();
    for prop in dressing.props() {
        let stand = &stands[prop.planting];
        if let Some(stand_in) = stand.stand_in {
            let cell = cells
                .entry(cell_of(prop.position.xz(), size))
                .or_insert((Vec::new(), f32::MAX));
            cell.0.push((prop.position, prop.scale, stand_in));
            cell.1 = cell.1.min(stand.reach);
        }
    }
    let meshes = cells.into_iter();
    meshes
        .map(|(cell, (trees, reach))| (cell, (stand_in_mesh(&trees), reach)))
        .collect()
}

fn stand_in_mesh(trees: &[(Vec3, f32, StandIn)]) -> Mesh {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let sides = STAND_IN_SIDES;
    for &(at, scale, stand_in) in trees {
        let (height, radius) = (stand_in.height * scale, stand_in.width * scale * 0.5);
        let color = Color::srgb(stand_in.color.0, stand_in.color.1, stand_in.color.2);
        let color = LinearRgba::from(color).to_f32_array();
        let first = positions.len() as u32;
        for (rise, width) in STAND_IN_RINGS {
            for side in 0..sides {
                let angle = side as f32 / sides as f32 * core::f32::consts::TAU;
                let out = Vec2::from_angle(angle);
                let ring = out * radius * width;
                positions.push((at + Vec3::new(ring.x, height * rise, ring.y)).to_array());
                normals.push(Vec3::new(out.x, 0.5, out.y).normalize().to_array());
                colors.push(color);
            }
        }
        let top = positions.len() as u32;
        positions.push((at + Vec3::Y * height).to_array());
        normals.push(Vec3::Y.to_array());
        colors.push(color);

        let rings = STAND_IN_RINGS.len() as u32;
        for ring in 0..rings - 1 {
            for side in 0..sides {
                let next = (side + 1) % sides;
                let (low, low_next) = (first + ring * sides + side, first + ring * sides + next);
                let (high, high_next) = (low + sides, low_next + sides);
                indices.extend([low, high, low_next, low_next, high, high_next]);
            }
        }
        for side in 0..sides {
            let last = first + (rings - 1) * sides;
            indices.extend([last + side, top, last + (side + 1) % sides]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

fn stream_cells(
    streamed: Option<ResMut<Streamed>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut visibility: Query<&mut Visibility>,
    mut commands: Commands,
) {
    let (Some(mut streamed), Ok(camera)) = (streamed, cameras.single()) else {
        return;
    };
    let streamed = &mut *streamed;
    let at = camera.translation().xz();
    let size = streamed.config.cell_size;
    let moved = streamed
        .chosen_from
        .is_none_or(|from| from.distance(at) > streamed.config.refresh_distance);
    if moved {
        streamed.chosen_from = Some(at);
        let distance = |key: &CellKey| cell_middle(key.0, size).distance(at);
        let stands = &streamed.stands;
        let mut wanted: Vec<CellKey> = streamed
            .cells
            .keys()
            .filter(|key| distance(key) < stands[key.1].reach)
            .filter(|key| !streamed.spawned.contains_key(key))
            .copied()
            .collect();
        wanted.sort_by(|a, b| distance(b).total_cmp(&distance(a)));
        streamed.wanted = wanted;

        let linger = streamed.config.linger;
        streamed.spawned.retain(|key, entity| {
            let keep = distance(key) < stands[key.1].reach + linger;
            if !keep {
                commands.entity(*entity).despawn();
            }
            keep
        });
        for cell in &streamed.stand_ins {
            let near = cell.middle.distance(at) < cell.reach;
            if let Ok(mut shown) = visibility.get_mut(cell.entity) {
                shown.set_if_neq(if near {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
    }

    let dressing = streamed.zone.dressing().expect("only dressing is streamed");
    for _ in 0..streamed.config.cells_spawned_per_frame {
        let Some(key) = streamed.wanted.pop() else {
            break;
        };
        let scene = streamed.scenes[key.1].clone();
        let props = &streamed.cells[&key];
        let cell = commands
            .spawn((Transform::default(), Visibility::default()))
            .with_children(|cell| {
                for &index in props {
                    let prop = &dressing.props()[index as usize];
                    cell.spawn((WorldAssetRoot(scene.clone()), prop_transform(prop)));
                }
            })
            .id();
        streamed.spawned.insert(key, cell);
    }
}

fn prop_transform(prop: &PlacedProp) -> Transform {
    Transform::from_translation(prop.position)
        .with_rotation(Quat::from_rotation_y(prop.yaw))
        .with_scale(Vec3::splat(prop.scale))
}

/// Sets the camera's fog from the air where it stands.
fn follow_air(
    streamed: Option<Res<Streamed>>,
    mut cameras: Query<(&GlobalTransform, &mut DistanceFog), With<Camera3d>>,
) {
    let Some(dressing) = streamed.as_ref().and_then(|s| s.zone.dressing()) else {
        return;
    };
    for (camera, mut fog) in &mut cameras {
        let air = dressing.air_at(camera.translation().xz());
        fog.color = Color::srgb(air.color.0, air.color.1, air.color.2);
        fog.falloff = FogFalloff::Linear {
            start: air.start,
            end: air.end,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [],
        )
    "#;

    fn dressing_text() -> String {
        r#"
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
                DressedRegion(
                    name: "the wood", why: "It was never felled",
                    outline: [(0.0, 0.0), (400.0, 0.0), (400.0, 400.0), (0.0, 400.0)],
                    ground: (0.2, 0.15, 0.1), path: (0.4, 0.3, 0.2),
                    air: Some(Air(color: (0.3, 0.3, 0.3), start: 10.0, end: 90.0)),
                    air_depth: 40.0, canopy: 15.0,
                    stands: [
                        Stand(model: "oak.gltf", per_hectare: 100.0, scale: (1.0, 1.0),
                            reach: 100.0,
                            stand_in: Some(StandIn(height: 15.0, width: 8.0,
                                color: (0.2, 0.3, 0.2)))),
                        Stand(model: "fern.gltf", per_hectare: 100.0, scale: (1.0, 1.0),
                            reach: 40.0),
                    ],
                ),
            ],
        )
        "#
        .to_string()
    }

    fn zone() -> Arc<Zone> {
        Arc::new(Zone::dressed(
            ZoneShape::parse(SHAPE).unwrap(),
            ZoneDressing::parse(&dressing_text()).unwrap(),
        ))
    }

    const CONFIG: DressingConfig = DressingConfig {
        cell_size: 40.0,
        refresh_distance: 8.0,
        cells_spawned_per_frame: 1_000,
        linger: 20.0,
    };

    fn dressed_app(zone: Arc<Zone>) -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<WorldAsset>();
        app.add_plugins(DressingPlugin {
            zone,
            config: CONFIG,
        });
        app
    }

    fn with_camera(app: &mut App, at: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                Camera3d::default(),
                GlobalTransform::from_translation(at),
                DistanceFog::default(),
            ))
            .id()
    }

    fn real_models(app: &mut App) -> usize {
        let mut models = app.world_mut().query::<&WorldAssetRoot>();
        models.iter(app.world()).count()
    }

    fn hidden_stand_ins(app: &mut App) -> (usize, usize) {
        let mut cells = app
            .world_mut()
            .query_filtered::<&Visibility, With<Mesh3d>>();
        let all: Vec<_> = cells.iter(app.world()).collect();
        let hidden = all.iter().filter(|v| ***v == Visibility::Hidden).count();
        (hidden, all.len())
    }

    #[spec]
    fn streaming_what_grows() {
        given("a dressed zone with a camera in the wood", || {
            let mut app = dressed_app(zone());
            app.update();
            let camera = with_camera(&mut app, Vec3::new(200.0, 12.0, 200.0));

            when("a frame runs", || {
                app.update();
                let near = real_models(&mut app);
                let all = zone().dressing().unwrap().props().len();

                test(
                    "real models appear around it, and not across the zone",
                    || {
                        assert!(near > 0 && near < all / 2, "{near} of {all}");
                    },
                );

                test("stand-ins near it hide, and far ones stay", || {
                    let (hidden, total) = hidden_stand_ins(&mut app);
                    assert!(hidden > 0 && hidden < total, "{hidden} of {total}");
                });

                test("the fog is the wood's", || {
                    let fog = app.world().get::<DistanceFog>(camera).unwrap();
                    assert_eq!(fog.color, Color::srgb(0.3, 0.3, 0.3));
                    assert!(matches!(
                        fog.falloff,
                        FogFalloff::Linear {
                            start: 10.0,
                            end: 90.0
                        }
                    ));
                });
            });

            when("the camera walks far away", || {
                app.update();
                app.world_mut()
                    .entity_mut(camera)
                    .insert(GlobalTransform::from_translation(Vec3::new(
                        900.0, 12.0, 900.0,
                    )));
                app.update();
                app.update();

                test("the real models go", || {
                    assert_eq!(real_models(&mut app), 0);
                });

                test("every stand-in shows", || {
                    assert_eq!(hidden_stand_ins(&mut app).0, 0);
                });

                test("the fog is the open air's", || {
                    let fog = app.world().get::<DistanceFog>(camera).unwrap();
                    assert_eq!(fog.color, Color::srgb(0.5, 0.5, 0.5));
                });
            });

            when("the camera moves a little", || {
                app.update();
                let before = real_models(&mut app);
                app.world_mut()
                    .entity_mut(camera)
                    .insert(GlobalTransform::from_translation(Vec3::new(
                        204.0, 12.0, 200.0,
                    )));
                app.update();

                test("nothing is chosen again", || {
                    assert_eq!(real_models(&mut app), before);
                });
            });
        });

        given("a zone with nothing planted", || {
            let shape = ZoneShape::parse(SHAPE).unwrap();
            let mut app = dressed_app(Arc::new(Zone::new(shape, Vec::new())));
            app.update();
            let camera = with_camera(&mut app, Vec3::ZERO);

            when("a frame runs", || {
                app.update();

                test("nothing is streamed, and the fog is left alone", || {
                    assert!(app.world().get_resource::<Streamed>().is_none());
                    let fog = app.world().get::<DistanceFog>(camera).unwrap();
                    assert_eq!(fog.color, DistanceFog::default().color);
                });
            });
        });

        given("a limit on how many cells appear in a frame", || {
            let mut app = dressed_app(zone());
            app.update();
            app.world_mut()
                .resource_mut::<Streamed>()
                .config
                .cells_spawned_per_frame = 1;
            with_camera(&mut app, Vec3::new(200.0, 12.0, 200.0));

            when("a frame runs", || {
                app.update();
                let streamed = app.world().resource::<Streamed>();

                test("only that many appear, and the rest wait", || {
                    assert_eq!(streamed.spawned.len(), 1);
                    assert!(!streamed.wanted.is_empty());
                });

                test("the nearest appears first", || {
                    let (key, _) = streamed.spawned.iter().next().unwrap();
                    let at = cell_middle(key.0, CONFIG.cell_size);
                    assert!(at.distance(Vec2::splat(200.0)) < CONFIG.cell_size);
                });
            });
        });
    }

    #[spec]
    fn stand_ins() {
        given("two trees of one size", || {
            let tree = StandIn {
                height: 10.0,
                width: 6.0,
                color: (0.2, 0.3, 0.2),
            };
            let trees = [
                (Vec3::ZERO, 1.0, tree),
                (Vec3::new(20.0, 5.0, 0.0), 2.0, tree),
            ];

            when("their stand-ins are merged", || {
                let mesh = stand_in_mesh(&trees);
                let Some(VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("the mesh has positions");
                };
                let indices = mesh.indices().unwrap();

                test("each has its rings and a tip", || {
                    let each = STAND_IN_RINGS.len() as u32 * STAND_IN_SIDES + 1;
                    assert_eq!(positions.len() as u32, each * 2);
                });

                test("they're closed shapes, using every point", || {
                    let used = |vertex: usize| indices.iter().any(|index| index == vertex);
                    assert!((0..positions.len()).all(used));
                    assert!(indices.iter().all(|index| index < positions.len()));
                });

                test("each stands at its tree, scaled with it", || {
                    let top = |vertices: &[[f32; 3]]| {
                        vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max)
                    };
                    let half = positions.len() / 2;
                    assert_eq!(top(&positions[..half]), 10.0);
                    assert_eq!(top(&positions[half..]), 25.0);
                });
            });
        });
    }
}
