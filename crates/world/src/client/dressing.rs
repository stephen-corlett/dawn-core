//! Draws what's planted in a zone. Real models only exist near the camera, in cells that come and
//! go as it moves, and everything past them is a cheap stand-in, or nothing if it's too small to
//! miss. The air also follows the camera here, thick in a wood and thin above it.

use crate::{Dressing, PlacedProp, Stand, StandIn, Zone, terrain};
use bevy::asset::RenderAssetUsages;
use bevy::light::NotShadowCaster;
use bevy::math::ops;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use std::collections::HashMap;
use std::sync::Arc;

/// How many cards of leaves make up a far tree's crown.
const STAND_IN_CARDS: u32 = 16;
const STAND_IN_TRUNK: Color = Color::srgb(0.22, 0.16, 0.12);
const STAND_IN_ROUGHNESS: f32 = 1.0;

/// How dressing is streamed. These are tuning, so the game supplies them.
#[derive(Clone, Debug, PartialEq)]
pub struct DressingConfig {
    /// How wide one cell of props is.
    pub cell_size: f32,
    /// How far the camera moves before the cells are chosen again.
    pub refresh_distance: f32,
    /// How many cells of one stand can appear in one frame.
    pub cells_spawned_per_frame: usize,
    /// How far past its reach a cell stays, so that walking along an edge doesn't churn it.
    pub linger: f32,
    /// The texture far trees wear: a round, grey cluster of leaves, cut out, with a solid first
    /// corner. `tools/art-bake/kit/far_leaves.py` bakes it.
    pub far_leaves: String,
}

pub(super) struct DressingPlugin {
    pub zone: Arc<Zone>,
    pub config: DressingConfig,
}

impl Plugin for DressingPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let config = self.config.clone();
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
                    base_color_texture: Some(assets.load(config.far_leaves.clone())),
                    perceptual_roughness: STAND_IN_ROUGHNESS,
                    reflectance: 0.1,
                    alpha_mode: AlphaMode::Mask(0.4),
                    double_sided: true,
                    cull_mode: None,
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
                                // They stand past where a tree's shadow could be told from the next.
                                NotShadowCaster,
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
                    config: config.clone(),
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

/// A trunk, and a crown of leafy cards around a dark heart. The cards wear the same painted leaves as
/// the real trees, so a far wood looks like a near one. Each tree's shape comes from where it stands.
fn stand_in_mesh(trees: &[(Vec3, f32, StandIn)]) -> Mesh {
    let mut shape = StandInShape::default();
    for &(at, scale, stand_in) in trees {
        let (height, reach) = (stand_in.height * scale, stand_in.width * scale * 0.5);
        let spot = (at.xz() * 4.0).as_ivec2();
        let random = |draw: u32| terrain::random(draw, spot.x as u32, spot.y as u32);
        let color = Color::srgb(stand_in.color.0, stand_in.color.1, stand_in.color.2);
        let color = LinearRgba::from(color) * (0.8 + 0.4 * random(1));
        let trunk = LinearRgba::from(STAND_IN_TRUNK);
        shape.trunk(at, height * 0.5, (reach * 0.1).max(0.2), trunk);
        let middle = at + Vec3::Y * height * 0.64;
        let size = Vec3::new(reach, height * 0.36, reach);
        shape.heart(middle, size * 0.62, color * 0.4);
        for card in 0..STAND_IN_CARDS {
            // Spread evenly around the crown, then nudged.
            let up = 1.0 - 1.7 * (card as f32 + 0.5) / STAND_IN_CARDS as f32;
            let turn = card as f32 * 2.4 + random(10 + card) * 1.2;
            let around = (1.0 - up * up).max(0.0).sqrt();
            let out = Vec3::new(ops::cos(turn) * around, up, ops::sin(turn) * around);
            let far = 0.55 + 0.3 * random(40 + card);
            let light = 0.72 + 0.4 * (up * 0.5 + 0.5) + 0.25 * random(70 + card);
            let wide = reach * (0.52 + 0.22 * random(100 + card));
            shape.card(
                middle + out * size * far,
                out,
                wide,
                random(130 + card),
                color * light,
            );
        }
    }
    shape.mesh()
}

/// Somewhere on the leaf texture that's solid leaf, for the parts of a tree that aren't cut out.
const SOLID_LEAF: [f32; 2] = [0.045, 0.045];
/// How bright the leaf texture is on average, which far trees' colors make up for.
const LEAF_LIGHT: f32 = 0.5;

#[derive(Default)]
struct StandInShape {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl StandInShape {
    fn push(&mut self, at: Vec3, normal: Vec3, color: LinearRgba, uv: [f32; 2]) {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        let color = color * (1.0 / LEAF_LIGHT);
        self.colors.push([color.red, color.green, color.blue, 1.0]);
        self.uvs.push(uv);
    }

    fn trunk(&mut self, at: Vec3, height: f32, radius: f32, color: LinearRgba) {
        let first = self.positions.len() as u32;
        for (rise, share) in [(0.0, 1.2), (1.0, 0.7)] {
            for side in 0..3 {
                let out = Vec2::from_angle(side as f32 / 3.0 * core::f32::consts::TAU);
                let out = Vec3::new(out.x, 0.0, out.y);
                let at = at + out * radius * share + Vec3::Y * height * rise;
                self.push(at, out, color, SOLID_LEAF);
            }
        }
        for side in 0..3 {
            let next = (side + 1) % 3;
            let corners = [side, side + 3, next, next, side + 3, next + 3];
            self.indices.extend(corners.map(|corner| first + corner));
        }
    }

    /// The dark inside of a crown, so that no sky shows through the middle of it.
    fn heart(&mut self, at: Vec3, size: Vec3, color: LinearRgba) {
        let first = self.positions.len() as u32;
        let outs = [
            Vec3::Y,
            Vec3::X,
            Vec3::Z,
            Vec3::NEG_X,
            Vec3::NEG_Z,
            Vec3::NEG_Y,
        ];
        for out in outs {
            self.push(at + out * size, out, color, SOLID_LEAF);
        }
        for side in 0..4 {
            let (a, b) = (1 + side, 1 + (side + 1) % 4);
            self.indices
                .extend([0, a, b, 5, b, a].map(|corner| first + corner));
        }
    }

    /// One square of leaves facing out from the crown, tipped a little towards the sky.
    fn card(&mut self, at: Vec3, out: Vec3, half: f32, spin: f32, color: LinearRgba) {
        let first = self.positions.len() as u32;
        let facing = (out + Vec3::Y * 0.25).normalize();
        let (side, up) = facing.any_orthonormal_pair();
        let (sin, cos) = ops::sin_cos(spin * core::f32::consts::TAU);
        let (side, up) = (side * cos + up * sin, up * cos - side * sin);
        let normal = (out + Vec3::Y * 0.5).normalize();
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let uv = [0.5 + x * 0.38, 0.5 + y * 0.38];
            self.push(at + (side * x + up * y) * half, normal, color, uv);
        }
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_indices(Indices::U32(self.indices))
    }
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
        let dressing = streamed.zone.dressing();
        let air_end = dressing.map_or(f32::MAX, |dressing| dressing.air_at(at).end);
        for cell in &streamed.stand_ins {
            let away = cell.middle.distance(at);
            let swallowed = away > air_end + size;
            if let Ok(mut shown) = visibility.get_mut(cell.entity) {
                shown.set_if_neq(if away < cell.reach || swallowed {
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
                    ground: (0.2, 0.15, 0.1),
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
        far_leaves: String::new(),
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

                test("each has a trunk, a heart, and its cards", || {
                    let each = 6 + 6 + STAND_IN_CARDS * 4;
                    assert_eq!(positions.len() as u32, each * 2);
                });

                test("they're closed shapes, using every point", || {
                    let used = |vertex: usize| indices.iter().any(|index| index == vertex);
                    assert!((0..positions.len()).all(used));
                    assert!(indices.iter().all(|index| index < positions.len()));
                });

                test("no two trees have the same crown", || {
                    let half = positions.len() / 2;
                    let crown = |from: usize, at: Vec3, scale: f32| {
                        (Vec3::from(positions[from + 12]) - at) / scale
                    };
                    assert_ne!(crown(0, trees[0].0, 1.0), crown(half, trees[1].0, 2.0));
                });

                test("each stands at its tree, scaled with it", || {
                    let top = |vertices: &[[f32; 3]]| {
                        vertices.iter().map(|v| v[1]).fold(f32::MIN, f32::max)
                    };
                    let half = positions.len() / 2;
                    assert!((top(&positions[..half]) - 10.0).abs() < 2.5);
                    assert!((top(&positions[half..]) - 25.0).abs() < 5.0);
                });
            });
        });
    }
}
