//! Draws a zone's ground out to the horizon. The ground is split into square tiles that halve
//! near the camera, and each tile is built away from the main thread, so a walk never stalls.

use super::ground::{GroundTexture, ground_material};
use super::ground_blend::{BlendedGround, GroundBlend, GroundBlendPlugin};
use crate::Zone;
use crate::shape::nearest_on;
use bevy::asset::RenderAssetUsages;
use bevy::camera::PerspectiveProjection;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// The smallest spacing used to work out which way the ground faces.
const FINEST_NORMAL_STEP: f32 = 2.0;
const GROUND_ROUGHNESS: f32 = 1.0;
const GROUND_REFLECTANCE: f32 = 0.2;

/// A sculpted ground surface that repeats.
#[derive(Clone, Debug, PartialEq)]
pub struct GroundSurface {
    pub color: String,
    pub normal: String,
    /// Shade in red, roughness in green, and height in blue. Ground is never metal, and height decides
    /// which of two surfaces shows where they meet.
    pub packed: String,
    /// How many meters one copy covers.
    pub tile_size: f32,
}

/// Two ruts sculpted as maps, which repeat along a path.
#[derive(Clone, Debug, PartialEq)]
pub struct CartRuts {
    /// The slopes across the path and along it, as a normal map.
    pub normal: String,
    /// Shade in red, how dry the earth is in green, and height in blue.
    pub packed: String,
    /// How far the maps reach across a path, and how far along it they go before they repeat.
    pub size: Vec2,
}

/// How a zone's ground is drawn. These are tuning, so the game supplies them.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneGroundConfig {
    /// The middle of the square of ground that's drawn.
    pub center: Vec2,
    /// How wide that square is.
    pub size: f32,
    /// How many cells run along each side of every tile, however big it is.
    pub tile_cells: u32,
    /// How many times the square can halve. Each one doubles the detail near the camera.
    pub deepest_level: u8,
    /// A tile splits when the camera is closer than this many of its own widths.
    pub detail: f32,
    /// How far the skirts hanging from each tile reach, to hide gaps between sizes of tile.
    pub skirt_depth: f32,
    /// How far the camera can see, which has to pass the far side of the ground.
    pub view_limit: f32,
    /// How far the camera moves before the tiles are chosen again.
    pub refresh_distance: f32,
    /// How many tiles can start building in one frame.
    pub tiles_started_per_frame: usize,
    /// The color of land players can walk on.
    pub open_color: Color,
    /// The color of land players can't enter.
    pub blocked_color: Color,
    /// The color of a blockout's routes, drawn on the ground as straight legs.
    pub route_color: Color,
    /// How wide a route is. Far tiles are coarser, and draw it at least a cell wide.
    pub route_width: f32,
    /// What the ground is made of, tinted by the colors above. A blockout has none, so that it
    /// reads as grey.
    pub texture: Option<GroundTexture>,
    /// The color texture of a dressed region's floor, tinted by the region. It shares the size of
    /// `texture`. With none, the floor is the region's flat color.
    pub floor_texture: Option<String>,
    /// The same for a floor that's dry. A region mixes the two.
    pub dry_floor_texture: Option<String>,
    /// The color texture of bare dirt, in the same way.
    pub dirt_texture: Option<GroundSurface>,
    /// Fallen leaves, laid over the floor of a region that has them.
    pub litter_texture: Option<GroundSurface>,
    /// Cropped grass, which is the floor of a region with turf. It takes its color from the turf.
    pub turf_texture: Option<GroundSurface>,
    /// The ruts of a path that has them. With none, a path is flat.
    pub ruts: Option<CartRuts>,
    /// How far a region's edge strays from its outline, so that it looks natural.
    pub region_wander: f32,
    /// How far the edge of bare dirt strays.
    pub dirt_wander: f32,
    /// How far off turf thins out, and how far off the last of it is. The ground takes on its
    /// color from there.
    pub turf_from: f32,
    pub turf_to: f32,
}

/// One square of ground. Level 0 is the whole square, and each level halves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Tile {
    level: u8,
    x: u32,
    z: u32,
}

impl Tile {
    const WHOLE: Self = Self {
        level: 0,
        x: 0,
        z: 0,
    };

    fn size(self, config: &ZoneGroundConfig) -> f32 {
        config.size / (1 << self.level) as f32
    }

    fn corner(self, config: &ZoneGroundConfig) -> Vec2 {
        config.center - Vec2::splat(config.size * 0.5)
            + Vec2::new(self.x as f32, self.z as f32) * self.size(config)
    }

    fn middle(self, config: &ZoneGroundConfig) -> Vec2 {
        self.corner(config) + Vec2::splat(self.size(config) * 0.5)
    }

    fn children(self) -> [Self; 4] {
        [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dz)| Self {
            level: self.level + 1,
            x: self.x * 2 + dx,
            z: self.z * 2 + dz,
        })
    }

    fn distance(self, config: &ZoneGroundConfig, from: Vec2) -> f32 {
        let low = self.corner(config);
        let high = low + Vec2::splat(self.size(config));
        from.distance(from.clamp(low, high))
    }

    /// Whether either tile holds the other.
    fn overlaps(self, other: Self) -> bool {
        let (big, small) = if self.level <= other.level {
            (self, other)
        } else {
            (other, self)
        };
        let shift = small.level - big.level;
        small.x >> shift == big.x && small.z >> shift == big.z
    }
}

/// The tiles a camera here should see, nearest first. Near tiles split, and far ones stay whole.
fn wanted_tiles(config: &ZoneGroundConfig, camera: Vec2) -> Vec<Tile> {
    fn visit(tile: Tile, config: &ZoneGroundConfig, camera: Vec2, wanted: &mut Vec<Tile>) {
        let close = tile.distance(config, camera) < tile.size(config) * config.detail;
        if tile.level < config.deepest_level && close {
            for child in tile.children() {
                visit(child, config, camera, wanted);
            }
        } else {
            wanted.push(tile);
        }
    }
    let mut wanted = Vec::new();
    visit(Tile::WHOLE, config, camera, &mut wanted);
    wanted.sort_by(|a, b| {
        a.distance(config, camera)
            .total_cmp(&b.distance(config, camera))
    });
    wanted
}

/// The tiles that can go, because everything replacing them is ready.
fn stale_tiles<'a>(built: impl Iterator<Item = &'a Tile> + Clone, wanted: &[Tile]) -> Vec<Tile> {
    let is_wanted: HashSet<&Tile> = wanted.iter().collect();
    let is_built = |tile: &Tile| built.clone().any(|other| other == tile);
    built
        .clone()
        .filter(|tile| !is_wanted.contains(tile))
        .filter(|tile| {
            wanted
                .iter()
                .filter(|other| other.overlaps(**tile))
                .all(is_built)
        })
        .copied()
        .collect()
}

fn tile_mesh(zone: &Zone, config: &ZoneGroundConfig, tile: Tile) -> Mesh {
    let size = tile.size(config);
    let cell = size / config.tile_cells as f32;
    let corner = tile.corner(config);
    let middle = tile.middle(config);
    let side = config.tile_cells + 1;
    let point = |x: u32, z: u32| corner + Vec2::new(x as f32, z as f32) * cell;

    let open: LinearRgba = config.open_color.into();
    let blocked: LinearRgba = config.blocked_color.into();
    let route: LinearRgba = config.route_color.into();
    // Dressing lays real paths, so only a blockout has its routes drawn.
    let legs = match zone.dressing() {
        Some(_) => Vec::new(),
        None => zone.shape().route_legs(),
    };
    let route_reach = (config.route_width * 0.5).max(cell);
    let marked = |at: Vec2| {
        legs.iter()
            .any(|&(from, to)| at.distance(nearest_on(from, to, at)) <= route_reach)
    };
    // The material lays regions and dirt over this.
    let color = |at: Vec2| {
        if zone.shape().is_blocked(at) {
            blocked
        } else if marked(at) {
            route
        } else {
            open
        }
    };

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut colors = Vec::new();
    let mut texture_coordinates = Vec::new();
    let mut indices = Vec::new();
    let tile_size = config.texture.as_ref().map(|texture| texture.tile_size);
    let mut push = |at: Vec2, drop: f32| -> u32 {
        positions.push([
            at.x - middle.x,
            zone.terrain_height(at) - drop,
            at.y - middle.y,
        ]);
        normals.push(surface_normal(zone, at, cell.max(FINEST_NORMAL_STEP)).to_array());
        colors.push(color(at).to_f32_array());
        texture_coordinates.push((at / tile_size.unwrap_or(1.0)).to_array());
        positions.len() as u32 - 1
    };

    for z in 0..side {
        for x in 0..side {
            push(point(x, z), 0.0);
        }
    }
    for z in 0..side - 1 {
        for x in 0..side - 1 {
            let here = z * side + x;
            let (right, below) = (here + 1, here + side);
            indices.extend([here, below, right, right, below, below + 1]);
        }
    }

    // Skirts hang from each edge, to hide gaps where tiles of different sizes meet.
    let drop = config.skirt_depth.max(cell * 2.0);
    let last = side - 1;
    let edges: [Vec<(u32, u32)>; 4] = [
        (0..side).map(|i| (i, 0)).collect(),
        (0..side).map(|i| (last, i)).collect(),
        (0..side).rev().map(|i| (i, last)).collect(),
        (0..side).rev().map(|i| (0, i)).collect(),
    ];
    for edge in edges {
        let mut previous: Option<(u32, u32)> = None;
        for (x, z) in edge {
            let top = z * side + x;
            let bottom = push(point(x, z), drop);
            if let Some((last_top, last_bottom)) = previous {
                indices.extend([last_top, top, last_bottom, top, bottom, last_bottom]);
            }
            previous = Some((top, bottom));
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, texture_coordinates)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

fn surface_normal(zone: &Zone, at: Vec2, step: f32) -> Vec3 {
    let across =
        zone.terrain_height(at + Vec2::X * step) - zone.terrain_height(at - Vec2::X * step);
    let along = zone.terrain_height(at + Vec2::Y * step) - zone.terrain_height(at - Vec2::Y * step);
    Vec3::new(-across, 2.0 * step, -along).normalize()
}

pub(super) struct ZoneGroundPlugin {
    pub zone: Arc<Zone>,
    pub config: ZoneGroundConfig,
}

impl Plugin for ZoneGroundPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let config = self.config.clone();
        app.add_plugins(GroundBlendPlugin);
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  assets: Res<AssetServer>,
                  mut materials: ResMut<Assets<BlendedGround>>| {
                let textured = config.texture.as_ref().map(|texture| StandardMaterial {
                    // The tiles have no tangents, and the ground has no fine relief to show.
                    normal_map_texture: None,
                    ..ground_material(&assets, texture)
                });
                let base = textured.unwrap_or(StandardMaterial {
                    perceptual_roughness: GROUND_ROUGHNESS,
                    reflectance: GROUND_REFLECTANCE,
                    ..default()
                });
                let extension = GroundBlend::new(&assets, &zone, &config);
                let material = materials.add(BlendedGround { base, extension });
                commands.insert_resource(GroundTiles {
                    zone: zone.clone(),
                    config: config.clone(),
                    material,
                    chosen_from: None,
                    wanted: Vec::new(),
                    built: HashMap::new(),
                    building: HashMap::new(),
                });
            },
        );
        app.add_systems(Update, (start_tiles, finish_tiles).chain());
        let far = self.config.view_limit;
        app.add_observer(move |trigger: On<Add<Camera3d>>, mut commands: Commands| {
            commands
                .entity(trigger.entity)
                .insert(Projection::Perspective(PerspectiveProjection {
                    far,
                    ..default()
                }));
        });
    }
}

#[derive(Resource)]
struct GroundTiles {
    zone: Arc<Zone>,
    config: ZoneGroundConfig,
    material: Handle<BlendedGround>,
    /// Where the camera was when the tiles were last chosen.
    chosen_from: Option<Vec2>,
    wanted: Vec<Tile>,
    built: HashMap<Tile, Entity>,
    building: HashMap<Tile, Task<Mesh>>,
}

fn start_tiles(mut tiles: ResMut<GroundTiles>, cameras: Query<&GlobalTransform, With<Camera3d>>) {
    let Ok(camera) = cameras.single() else {
        return;
    };
    let tiles = &mut *tiles;
    let at = camera.translation().xz();
    let moved = tiles
        .chosen_from
        .is_none_or(|from| from.distance(at) > tiles.config.refresh_distance);
    if moved {
        tiles.chosen_from = Some(at);
        tiles.wanted = wanted_tiles(&tiles.config, at);
    }

    let pool = AsyncComputeTaskPool::get();
    let missing: Vec<Tile> = tiles
        .wanted
        .iter()
        .filter(|tile| !tiles.built.contains_key(tile) && !tiles.building.contains_key(tile))
        .take(tiles.config.tiles_started_per_frame)
        .copied()
        .collect();
    for tile in missing {
        let zone = tiles.zone.clone();
        let config = tiles.config.clone();
        let task = pool.spawn(async move { tile_mesh(&zone, &config, tile) });
        tiles.building.insert(tile, task);
    }
}

fn finish_tiles(
    mut tiles: ResMut<GroundTiles>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let tiles = &mut *tiles;
    let mut finished = Vec::new();
    tiles.building.retain(|tile, task| match check_ready(task) {
        Some(mesh) => {
            finished.push((*tile, mesh));
            false
        }
        None => true,
    });
    if finished.is_empty() {
        return;
    }

    for (tile, mesh) in finished {
        let middle = tile.middle(&tiles.config);
        let entity = commands
            .spawn((
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(tiles.material.clone()),
                Transform::from_translation(middle.extend(0.0).xzy()),
            ))
            .id();
        tiles.built.insert(tile, entity);
    }

    // A tile that's no longer wanted stays until everything replacing it is ready.
    for tile in stale_tiles(tiles.built.keys(), &tiles.wanted) {
        if let Some(entity) = tiles.built.remove(&tile) {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 5.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [
                Stroke(
                    name: "the hill",
                    why: "It hides the far valley",
                    action: Raise(40.0),
                    line: [(0.0, 0.0)],
                    flat: 10.0,
                    falloff: 100.0,
                ),
            ],
            blocked: [
                BlockedLand(
                    name: "the crag",
                    why: "A sheer rock wall",
                    outline: [(100.0, 100.0), (300.0, 100.0), (300.0, 300.0), (100.0, 300.0)],
                ),
            ],
        )
    "#;

    fn zone() -> Zone {
        Zone::new(ZoneShape::parse(SHAPE).unwrap(), Vec::new())
    }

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
            route_color: Color::srgb(1.0, 0.0, 0.0),
            route_width: 4.0,
            texture: None,
            floor_texture: None,
            dry_floor_texture: None,
            dirt_texture: None,
            litter_texture: None,
            turf_texture: None,
            ruts: None,
            region_wander: 1.0,
            dirt_wander: 0.5,
            turf_from: 10.0,
            turf_to: 40.0,
        }
    }

    fn area(config: &ZoneGroundConfig, tiles: &[Tile]) -> f32 {
        tiles
            .iter()
            .map(|tile| tile.size(config).powi(2))
            .sum::<f32>()
    }

    fn positions(mesh: &Mesh) -> &[[f32; 3]] {
        match mesh.attribute(Mesh::ATTRIBUTE_POSITION) {
            Some(VertexAttributeValues::Float32x3(positions)) => positions,
            _ => panic!("the mesh has no positions"),
        }
    }

    /// Runs the app until every wanted tile has been built.
    fn settle(app: &mut App) {
        for _ in 0..1000 {
            app.update();
            let tiles = app.world().resource::<GroundTiles>();
            let done = !tiles.wanted.is_empty()
                && tiles
                    .wanted
                    .iter()
                    .all(|tile| tiles.built.contains_key(tile));
            if done {
                app.update();
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        panic!("the tiles never finished building");
    }

    fn colors(mesh: &Mesh) -> &[[f32; 4]] {
        match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
            Some(VertexAttributeValues::Float32x4(colors)) => colors,
            _ => panic!("the mesh has no colors"),
        }
    }

    #[spec]
    fn choosing_tiles() {
        given("a camera at the middle of the ground", || {
            let config = config();
            let wanted = wanted_tiles(&config, Vec2::ZERO);

            when("the tiles are compared", || {
                let levels: Vec<u8> = wanted.iter().map(|tile| tile.level).collect();
                let first = wanted[0];

                test("they cover the whole square exactly", || {
                    assert_eq!(area(&config, &wanted), config.size.powi(2));
                });

                test("the nearest are the finest", || {
                    assert_eq!(first.level, config.deepest_level);
                });

                test("they never go past the deepest level", || {
                    assert!(levels.iter().all(|&level| level <= config.deepest_level));
                });

                test("no two overlap", || {
                    for (index, tile) in wanted.iter().enumerate() {
                        assert!(
                            !wanted[index + 1..]
                                .iter()
                                .any(|other| tile.overlaps(*other))
                        );
                    }
                });

                test(
                    "the nearest come first, so the ground fills from the feet",
                    || {
                        let distances: Vec<f32> = wanted
                            .iter()
                            .map(|tile| tile.distance(&config, Vec2::ZERO))
                            .collect();
                        assert!(distances.is_sorted());
                    },
                );
            });
        });

        given("a camera far outside the ground", || {
            let config = config();
            let wanted = wanted_tiles(&config, Vec2::splat(9_000.0));

            when("the tiles are chosen", || {
                test("one whole tile is enough", || {
                    assert_eq!(wanted, vec![Tile::WHOLE]);
                });
            });
        });

        given("ground that doesn't sit at the world origin", || {
            let config = ZoneGroundConfig {
                center: Vec2::new(1_000.0, -500.0),
                ..config()
            };

            when("the whole square's corner is found", || {
                let corner = Tile::WHOLE.corner(&config);

                test("it's half a width from the middle", || {
                    assert_eq!(corner, Vec2::new(600.0, -900.0));
                });
            });
        });
    }

    #[spec]
    fn replacing_tiles() {
        given("a coarse tile and the four finer ones replacing it", || {
            let whole = Tile::WHOLE;
            let children = whole.children();

            when("only some of the finer tiles are ready", || {
                let built = [whole, children[0], children[1]];

                test("the coarse tile stays, so no hole opens", || {
                    assert!(stale_tiles(built.iter(), &children).is_empty());
                });
            });

            when("all of the finer tiles are ready", || {
                let built = [whole, children[0], children[1], children[2], children[3]];

                test("the coarse tile goes", || {
                    assert_eq!(stale_tiles(built.iter(), &children), vec![whole]);
                });
            });

            when("a coarse tile replaces the finer ones", || {
                let built = [whole, children[0], children[1]];

                test("the finer ones go", || {
                    let stale = stale_tiles(built.iter(), &[whole]);
                    assert!(stale.contains(&children[0]) && stale.contains(&children[1]));
                    assert!(!stale.contains(&whole));
                });
            });
        });
    }

    #[spec]
    fn building_a_tile() {
        given("a zone and one tile of it", || {
            let (zone, config) = (zone(), config());
            let tile = Tile::WHOLE;
            let mesh = tile_mesh(&zone, &config, tile);
            let side = config.tile_cells as usize + 1;

            when("its mesh is inspected", || {
                let positions = positions(&mesh);
                let middle = side * side / 2;

                test("the ground follows the zone's height", || {
                    assert_eq!(positions[middle][1], zone.terrain_height(Vec2::ZERO));
                });

                test("every edge has a skirt hanging from it", || {
                    assert_eq!(positions.len(), side * side + side * 4);
                });

                test("skirts drop below the ground beside them", || {
                    let lowest = positions.iter().map(|at| at[1]).fold(f32::MAX, f32::min);
                    assert!(lowest < 5.0 - config.skirt_depth + 0.01, "{lowest}");
                });
            });

            when("its colors are inspected", || {
                let colors = colors(&mesh);
                let blocked: [f32; 4] = LinearRgba::from(config.blocked_color).to_f32_array();
                let open: [f32; 4] = LinearRgba::from(config.open_color).to_f32_array();

                test("blocked land can be told from open land", || {
                    assert!(colors.contains(&blocked));
                    assert!(colors.contains(&open));
                });
            });
        });

        given("a zone with a route", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            let (mill, ford) = (Vec2::new(-200.0, -200.0), Vec2::new(0.0, -200.0));
            shape.places = [("the mill", mill), ("the ford", ford)]
                .map(|(name, at)| crate::Place {
                    name: name.into(),
                    why: "Somewhere to walk".into(),
                    at: at.into(),
                })
                .to_vec();
            shape.routes = vec![crate::Route {
                name: "the track".into(),
                why: "It joins them".into(),
                stops: vec!["the mill".into(), "the ford".into()],
            }];
            let zone = Zone::new(shape, Vec::new());
            let config = config();
            let mesh = tile_mesh(&zone, &config, Tile::WHOLE);

            when("its colors are inspected", || {
                let colors = colors(&mesh);
                let positions = positions(&mesh);
                let route: [f32; 4] = LinearRgba::from(config.route_color).to_f32_array();
                let on_route = positions.iter().zip(colors).find(|(at, _)| {
                    let at = Vec2::new(at[0], at[2]);
                    at.distance(nearest_on(mill, ford, at)) < 1.0
                });

                test("the route shows on the ground", || {
                    assert_eq!(on_route.map(|(_, color)| *color), Some(route));
                });

                test("the rest of the land doesn't", || {
                    assert!(colors.iter().any(|color| *color != route));
                });
            });
        });

        given("a zone with a place off any route", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            shape.places = vec![crate::Place {
                name: "the mill".into(),
                why: "Somewhere to walk".into(),
                at: (-200.0, -200.0),
            }];
            let zone = Zone::new(shape, Vec::new());
            let config = ZoneGroundConfig {
                center: Vec2::new(-200.0, -200.0),
                size: 200.0,
                ..config()
            };
            let mesh = tile_mesh(&zone, &config, Tile::WHOLE);

            when("its colors are inspected", || {
                let side = config.tile_cells as usize + 1;
                let middle = colors(&mesh)[side * side / 2];
                let corner = colors(&mesh)[0];
                let route: [f32; 4] = LinearRgba::from(config.route_color).to_f32_array();

                test("nothing marks the spot", || {
                    assert_ne!(middle, route);
                    assert_eq!(middle, corner);
                });
            });
        });

        given("level ground", || {
            let zone = zone();

            when("which way it faces is worked out", || {
                let normal = surface_normal(&zone, Vec2::new(-700.0, -700.0), 2.0);

                test("it faces straight up", || {
                    assert_eq!(normal, Vec3::Y);
                });
            });
        });
    }

    /// A wood over the west of the zone, with a road through it that's dirt as far as the ford.
    fn wooded_zone() -> Zone {
        let shape = SHAPE.replace(
            "blocked: [",
            r#"places: [
                Place(name: "the mill", why: "A stop", at: (-300.0, 0.0)),
                Place(name: "the ford", why: "A stop", at: (-100.0, 0.0)),
                Place(name: "the gate", why: "A stop", at: (-100.0, 300.0)),
            ],
            routes: [Route(name: "the road", why: "It joins them",
                stops: ["the mill", "the ford", "the gate"])],
            blocked: ["#,
        );
        let dressing = r#"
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
                        outline: [(-500.0, -500.0), (0.0, -500.0), (0.0, 500.0), (-500.0, 500.0)],
                        ground: (0.2, 0.15, 0.1),
                        air_depth: 40.0, canopy: 15.0,
                        stands: [
                            Stand(model: "oak.gltf", per_hectare: 1.0, scale: (1.0, 1.0),
                                reach: 100.0),
                        ],
                    ),
                ],
                dirt: [Dirt(name: "the path", why: "Feet wore it",
                    line: [(-300.0, 0.0), (-100.0, 0.0)], width: 4.0, color: (0.4, 0.3, 0.2))],
            )
        "#;
        Zone::dressed(
            ZoneShape::parse(&shape).unwrap(),
            crate::ZoneDressing::parse(dressing).unwrap(),
        )
    }

    fn textured() -> ZoneGroundConfig {
        ZoneGroundConfig {
            texture: Some(GroundTexture {
                color: "color.jpg".into(),
                normal: "normal.jpg".into(),
                roughness: "roughness.jpg".into(),
                tile_size: 8.0,
            }),
            ..config()
        }
    }

    /// The one material an app's ground is drawn with.
    fn ground_material_of(config: ZoneGroundConfig) -> BlendedGround {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<Image>();
        app.init_asset::<bevy::shader::Shader>();
        app.add_plugins(ZoneGroundPlugin {
            zone: Arc::new(zone()),
            config,
        });
        app.update();
        let materials = app.world().resource::<Assets<BlendedGround>>();
        let (_, material) = materials.iter().next().expect("the ground has a material");
        material.clone()
    }

    #[spec]
    fn dressed_ground() {
        given("a mesh of a zone with a wood on it", || {
            let zone = wooded_zone();
            let fine = ZoneGroundConfig {
                tile_cells: 32,
                ..config()
            };
            let mesh = tile_mesh(&zone, &fine, Tile::WHOLE);

            when("its colors are inspected", || {
                let colors = colors(&mesh);
                let positions = positions(&mesh);
                let color_at = |x: f32, z: f32| {
                    let distance = |at: &[f32; 3]| Vec2::new(at[0] - x, at[2] - z).length();
                    let nearest = positions
                        .iter()
                        .zip(colors)
                        .min_by(|(a, _), (b, _)| distance(a).total_cmp(&distance(b)));
                    *nearest.expect("the mesh has vertices").1
                };
                let route = LinearRgba::from(config().route_color).to_f32_array();

                test("the wood is left for the material to lay over", || {
                    assert_eq!(color_at(-400.0, -400.0), color_at(400.0, -400.0));
                });

                test(
                    "no route is painted, because dressing lays its own paths",
                    || {
                        assert!(colors.iter().all(|color| *color != route));
                    },
                );
            });
        });

        given("a mesh of ground with a texture", || {
            let mesh = tile_mesh(&zone(), &textured(), Tile::WHOLE);

            when("its texture coordinates are inspected", || {
                let Some(VertexAttributeValues::Float32x2(coordinates)) =
                    mesh.attribute(Mesh::ATTRIBUTE_UV_0)
                else {
                    panic!("the mesh has no texture coordinates");
                };

                test("the texture repeats across the land by its size", || {
                    for (at, coordinate) in positions(&mesh).iter().zip(coordinates) {
                        assert_eq!(*coordinate, [at[0] / 8.0, at[2] / 8.0]);
                    }
                });
            });
        });

        given("ground with a texture", || {
            when("it's drawn", || {
                let material = ground_material_of(textured());

                test("it uses the texture's color", || {
                    assert!(material.base.base_color_texture.is_some());
                });

                test(
                    "it leaves out the normals, which it has no tangents for",
                    || {
                        assert!(material.base.normal_map_texture.is_none());
                    },
                );
            });
        });

        given("ground with a floor's texture and none for dirt", || {
            when("it's drawn", || {
                let material = ground_material_of(ZoneGroundConfig {
                    floor_texture: Some("floor.jpg".into()),
                    ..textured()
                });

                test("only the floor has a texture", || {
                    assert!(material.extension.floor.is_some());
                    assert!(material.extension.dirt.is_none());
                });
            });
        });

        given("a blockout's ground", || {
            when("it's drawn", || {
                let material = ground_material_of(config());

                test("it has no texture, so it reads as grey", || {
                    assert!(material.base.base_color_texture.is_none());
                });
            });
        });
    }

    #[spec]
    fn streaming() {
        given("an app with a camera over the zone", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.init_asset::<bevy::shader::Shader>();
            app.add_plugins(ZoneGroundPlugin {
                zone: Arc::new(zone()),
                config: config(),
            });
            let camera = app
                .world_mut()
                .spawn((Camera3d::default(), GlobalTransform::default()))
                .id();

            when("it runs until the tiles are built", || {
                settle(&mut app);
                let wanted = app.world().resource::<GroundTiles>().wanted.len();
                let mut meshes = app.world_mut().query::<&Mesh3d>();

                test("every wanted tile is on screen", || {
                    assert_eq!(meshes.iter(app.world()).count(), wanted);
                });
            });

            when("the camera walks away once the tiles are built", || {
                settle(&mut app);
                let old_tiles: Vec<Entity> = app
                    .world()
                    .resource::<GroundTiles>()
                    .built
                    .values()
                    .copied()
                    .collect();
                let away = GlobalTransform::from_translation(Vec3::new(-350.0, 0.0, -350.0));
                app.world_mut().entity_mut(camera).insert(away);
                settle(&mut app);
                let wanted = app.world().resource::<GroundTiles>().wanted.len();
                let mut meshes = app.world_mut().query::<&Mesh3d>();

                test("the tiles it left behind are gone", || {
                    let gone = old_tiles
                        .iter()
                        .filter(|tile| app.world().get_entity(**tile).is_err());
                    assert!(gone.count() > 0);
                });

                test("exactly the wanted tiles remain", || {
                    assert_eq!(meshes.iter(app.world()).count(), wanted);
                });
            });

            when("the camera walks away from the middle", || {
                app.update();
                let before = app.world().resource::<GroundTiles>().wanted.clone();
                let away = GlobalTransform::from_translation(Vec3::new(350.0, 0.0, 350.0));
                app.world_mut().entity_mut(camera).insert(away);
                app.update();

                test("different tiles are chosen", || {
                    let after = &app.world().resource::<GroundTiles>().wanted;
                    assert_ne!(&before, after);
                });
            });

            when("the camera appears", || {
                app.update();
                let far = match app.world().get::<Projection>(camera) {
                    Some(Projection::Perspective(view)) => view.far,
                    _ => 0.0,
                };

                test("it can see past the far side of the ground", || {
                    assert_eq!(far, config().view_limit);
                });
            });

            when("the camera barely moves", || {
                app.update();
                let before = app.world().resource::<GroundTiles>().chosen_from;
                let nudge = GlobalTransform::from_translation(Vec3::X);
                app.world_mut().entity_mut(camera).insert(nudge);
                app.update();

                test("the tiles aren't chosen again", || {
                    assert_eq!(app.world().resource::<GroundTiles>().chosen_from, before);
                });
            });
        });

        given("an app with no camera yet", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.init_asset::<bevy::shader::Shader>();
            app.add_plugins(ZoneGroundPlugin {
                zone: Arc::new(zone()),
                config: config(),
            });

            when("it runs", || {
                app.update();

                test("nothing is chosen", || {
                    assert!(app.world().resource::<GroundTiles>().wanted.is_empty());
                });
            });
        });
    }
}
