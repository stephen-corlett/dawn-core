//! Draws what's planted in a zone, in more detail the nearer it is: the real model, then a simpler
//! one, then a stand-in or nothing at all. Each plant fades from one to the next by its own distance.
//! Models only exist near the camera, in cells that come and go as it moves, always farther off than
//! they're drawn, so that loading never shows. The air and light also follow the camera here, thick and
//! dim in a wood, and thin and bright above it.

use super::mood::bounced;
use super::simpler::simpler;
use super::stand_ins::{
    FarTree, StandInMaterial, add_stand_ins, stand_in_block, stand_in_material,
};
use crate::{PlacedProp, Stand, Zone};
use bevy::camera::Exposure;
use bevy::camera::visibility::VisibilityRange;
use bevy::light::{AtmosphereEnvironmentMapLight, EnvironmentMapLight, NotShadowCaster};
use bevy::prelude::*;
use bevy::render::view::ColorGrading;
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use std::collections::HashMap;
use std::sync::Arc;

/// How many models have their simpler versions made at once. The pool they're made on grows the
/// turf too, so they don't take all of it.
const MODELS_AT_ONCE: usize = 3;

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
    /// How much farther off than it's drawn something is loaded. It has to be more than the camera
    /// goes while a cell loads.
    pub load_ahead: f32,
    /// The share of its reach over which a model fades into the next.
    pub fade: f32,
    /// How far off the simpler model of something with no stand-in is drawn, as a multiple of the
    /// real model's reach.
    pub simpler_reach: f32,
    /// How far off stand-ins take over from trees.
    pub stand_ins_from: f32,
    /// The texture far trees wear: a round, grey cluster of leaves, cut out, with a solid first
    /// corner.
    pub far_leaves: String,
}

impl DressingConfig {
    /// How far off something with this reach starts to fade.
    pub(super) fn fade_start(&self, reach: f32) -> f32 {
        reach * (1.0 - self.fade)
    }

    /// Where one level of detail of a stand is drawn. Where one fades out, the next fades in over
    /// the same distance, which is what keeps every pixel covered.
    fn range(&self, stand: &Stand, detail: Detail) -> VisibilityRange {
        let far = match stand.stand_in {
            Some(_) => self.stand_ins_from,
            None => stand.reach * self.simpler_reach,
        };
        let near = stand.reach.min(self.fade_start(far));
        let fade_out = |reach: f32| self.fade_start(reach)..reach;
        let (start_margin, end_margin) = match detail {
            Detail::Real => (0.0..0.0, fade_out(near)),
            Detail::Simpler => (fade_out(near), fade_out(far)),
        };
        VisibilityRange {
            start_margin,
            end_margin,
            use_aabb: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Detail {
    Real,
    Simpler,
}

pub(super) struct DressingPlugin {
    pub zone: Arc<Zone>,
    pub config: DressingConfig,
}

impl Plugin for DressingPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let config = self.config.clone();
        add_stand_ins(app);
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  assets: Res<AssetServer>,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<StandInMaterial>>| {
                let Some(dressing) = zone.dressing() else {
                    return;
                };
                let stands: Vec<Stand> = dressing.stands().cloned().collect();
                let mut models: Vec<Model> = Vec::new();
                let mut model_of: HashMap<&str, usize> = HashMap::new();
                let models_used = stands.iter().map(|stand| {
                    *model_of.entry(&stand.model).or_insert_with(|| {
                        let scene = GltfAssetLabel::Scene(0).from_asset(stand.model.clone());
                        models.push(Model {
                            scene: assets.load(scene),
                            preparing: None,
                            parts: None,
                        });
                        models.len() - 1
                    })
                });
                let models_used = models_used.collect();

                let material = materials.add(stand_in_material(&config, &assets));
                let blocks = far_trees(dressing.props(), &stands, config.cell_size);
                let stand_ins = blocks.into_iter().map(|(cell, trees)| {
                    let block = stand_in_block(&trees, &config, &mut meshes, material.clone());
                    let entity = commands.spawn(block).id();
                    (cell_middle(cell, config.cell_size), entity)
                });
                let stand_ins = stand_ins.collect();
                commands.insert_resource(Streamed {
                    zone: zone.clone(),
                    config: config.clone(),
                    cells: prop_cells(dressing.props(), config.cell_size),
                    stands,
                    models,
                    models_used,
                    stand_ins,
                    chosen_from: None,
                    wanted: Vec::new(),
                    spawned: HashMap::new(),
                });
            },
        );
        let systems = (prepare_models, stream_cells, hide_swallowed, follow_air);
        app.add_systems(Update, systems.chain());
    }
}

/// One level of detail of one stand within one cell.
type CellKey = (IVec2, usize, Detail);

/// A model, and the pieces it's drawn from once it has loaded.
struct Model {
    scene: Handle<WorldAsset>,
    preparing: Option<Preparing>,
    parts: Option<Vec<ModelPart>>,
}

/// A loaded model whose simpler version is being made. Its parts stand in their own meshes until
/// then.
struct Preparing {
    parts: Vec<ModelPart>,
    /// The simpler mesh of each part, where it has one.
    simpler: Task<Vec<Option<Mesh>>>,
}

pub(super) struct ModelPart {
    pub(super) mesh: Handle<Mesh>,
    simpler: Handle<Mesh>,
    pub(super) material: Handle<StandardMaterial>,
    pub(super) placed: Transform,
}

#[derive(Resource)]
struct Streamed {
    zone: Arc<Zone>,
    config: DressingConfig,
    cells: HashMap<(IVec2, usize), Vec<u32>>,
    stands: Vec<Stand>,
    models: Vec<Model>,
    /// The model each stand is made of.
    models_used: Vec<usize>,
    /// The middle of each block of far trees.
    stand_ins: Vec<(Vec2, Entity)>,
    /// Where the camera was when the cells were last chosen.
    chosen_from: Option<Vec2>,
    /// Cells that should exist and don't yet, nearest last.
    wanted: Vec<CellKey>,
    spawned: HashMap<CellKey, Entity>,
}

impl Streamed {
    fn range(&self, (_, stand, detail): CellKey) -> VisibilityRange {
        self.config.range(&self.stands[stand], detail)
    }

    /// How far the nearest and farthest points of a cell are from the camera.
    fn distances(&self, (cell, ..): CellKey, camera: Vec2) -> (f32, f32) {
        let size = self.config.cell_size;
        let (low, high) = (cell.as_vec2() * size, (cell + 1).as_vec2() * size);
        let farthest = (camera - low).abs().max((camera - high).abs()).length();
        (camera.distance(camera.clamp(low, high)), farthest)
    }

    /// Whether anything in a cell could be drawn once the camera goes `slack` farther.
    fn in_range(&self, key: CellKey, camera: Vec2, slack: f32) -> bool {
        let range = self.range(key);
        let (nearest, farthest) = self.distances(key, camera);
        nearest < range.end_margin.end + slack && farthest > range.start_margin.start - slack
    }
}

fn cell_of(at: Vec2, size: f32) -> IVec2 {
    (at / size).floor().as_ivec2()
}

fn cell_middle(cell: IVec2, size: f32) -> Vec2 {
    (cell.as_vec2() + Vec2::splat(0.5)) * size
}

fn prop_cells(props: &[PlacedProp], size: f32) -> HashMap<(IVec2, usize), Vec<u32>> {
    let mut cells: HashMap<(IVec2, usize), Vec<u32>> = HashMap::new();
    for (index, prop) in props.iter().enumerate() {
        let key = (cell_of(prop.position.xz(), size), prop.planting);
        cells.entry(key).or_default().push(index as u32);
    }
    cells
}

/// Every tree that has a stand-in, by the cell it's in.
fn far_trees(props: &[PlacedProp], stands: &[Stand], size: f32) -> HashMap<IVec2, Vec<FarTree>> {
    let mut cells: HashMap<IVec2, Vec<FarTree>> = HashMap::new();
    for prop in props {
        if let Some(shape) = stands[prop.planting].stand_in {
            let cell = cells.entry(cell_of(prop.position.xz(), size)).or_default();
            cell.push(FarTree {
                at: prop.position,
                scale: prop.scale,
                shape,
            });
        }
    }
    cells
}

/// Takes models that have loaded apart, and makes their simpler versions. A big tree's takes tens
/// of milliseconds, so it's done away from the main thread. A model has no parts, and so isn't
/// shown, until it's done.
fn prepare_models(
    streamed: Option<ResMut<Streamed>>,
    scenes: Res<Assets<WorldAsset>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(mut streamed) = streamed else {
        return;
    };
    // Looking for work mustn't mark the resource as changed every frame.
    if streamed.models.iter().all(|model| model.parts.is_some()) {
        return;
    }
    for model in &mut streamed.models {
        let Some(preparing) = &mut model.preparing else {
            continue;
        };
        let Some(made) = check_ready(&mut preparing.simpler) else {
            continue;
        };
        let parts = model.preparing.take().map_or_else(Vec::new, |p| p.parts);
        let parts = parts.into_iter().zip(made).map(|(mut part, simple)| {
            if let Some(simple) = simple {
                part.simpler = meshes.add(simple);
            }
            part
        });
        model.parts = Some(parts.collect());
    }

    let running = streamed.models.iter().filter(|m| m.preparing.is_some());
    let free = MODELS_AT_ONCE.saturating_sub(running.count());
    let waiting = streamed
        .models
        .iter_mut()
        .filter(|m| m.parts.is_none() && m.preparing.is_none())
        .filter_map(|m| scenes.get(&m.scene).map(|scene| (m, scene)));
    for (model, scene) in waiting.take(free) {
        let parts = model_parts(&scene.world);
        let real: Vec<Option<Mesh>> = parts.iter().map(|p| meshes.get(&p.mesh).cloned()).collect();
        let task = async move { real.iter().map(|m| m.as_ref().and_then(simpler)).collect() };
        model.preparing = Some(Preparing {
            parts,
            simpler: AsyncComputeTaskPool::get().spawn(task),
        });
    }
}

pub(super) fn model_parts(scene: &World) -> Vec<ModelPart> {
    type Drawn = (
        Entity,
        &'static Mesh3d,
        &'static MeshMaterial3d<StandardMaterial>,
    );
    let Some(mut drawn) = scene.try_query::<Drawn>() else {
        return Vec::new();
    };
    let parts = drawn.iter(scene).map(|(entity, mesh, material)| {
        let own = |entity| scene.get::<Transform>(entity).copied().unwrap_or_default();
        let mut placed = own(entity);
        let mut above = scene.get::<ChildOf>(entity);
        while let Some(parent) = above.map(ChildOf::parent) {
            placed = own(parent) * placed;
            above = scene.get::<ChildOf>(parent);
        }
        ModelPart {
            mesh: mesh.0.clone(),
            simpler: mesh.0.clone(),
            material: material.0.clone(),
            placed,
        }
    });
    parts.collect()
}

fn stream_cells(
    streamed: Option<ResMut<Streamed>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut commands: Commands,
) {
    let (Some(mut streamed), Ok(camera)) = (streamed, cameras.single()) else {
        return;
    };
    let streamed = &mut *streamed;
    let at = camera.translation().xz();
    let moved = streamed
        .chosen_from
        .is_none_or(|from| from.distance(at) > streamed.config.refresh_distance);
    if moved {
        streamed.chosen_from = Some(at);
        let (size, load_ahead) = (streamed.config.cell_size, streamed.config.load_ahead);
        let distance = |key: &CellKey| cell_middle(key.0, size).distance(at);
        let keys = streamed.cells.keys().flat_map(|&(cell, stand)| {
            [Detail::Real, Detail::Simpler].map(|detail| (cell, stand, detail))
        });
        let mut wanted: Vec<CellKey> = keys
            .filter(|key| streamed.in_range(*key, at, load_ahead))
            .filter(|key| !streamed.spawned.contains_key(key))
            .collect();
        wanted.sort_by(|a, b| distance(b).total_cmp(&distance(a)));
        streamed.wanted = wanted;

        let slack = load_ahead + streamed.config.linger;
        let gone: Vec<CellKey> = streamed
            .spawned
            .keys()
            .filter(|key| !streamed.in_range(**key, at, slack))
            .copied()
            .collect();
        for key in gone {
            if let Some(cell) = streamed.spawned.remove(&key) {
                commands.entity(cell).despawn();
            }
        }
    }

    // A cell whose model is still loading waits, and doesn't hold up the rest.
    let mut ready = Vec::new();
    for index in (0..streamed.wanted.len()).rev() {
        if ready.len() == streamed.config.cells_spawned_per_frame {
            break;
        }
        let (_, stand, _) = streamed.wanted[index];
        if streamed.models[streamed.models_used[stand]].parts.is_some() {
            ready.push(streamed.wanted.remove(index));
        }
    }
    for key in ready {
        let cell = spawn_cell(streamed, key, &mut commands);
        streamed.spawned.insert(key, cell);
    }
}

fn spawn_cell(streamed: &Streamed, key: CellKey, commands: &mut Commands) -> Entity {
    let (cell, stand, detail) = key;
    let dressing = streamed.zone.dressing().expect("only dressing is streamed");
    let parts = streamed.models[streamed.models_used[stand]].parts.as_ref();
    let range = streamed.range(key);
    // By the time a small plant is simplified, its shadow is too small to see. A tree's isn't.
    let shadowless = detail == Detail::Simpler && streamed.stands[stand].stand_in.is_none();
    commands
        .spawn((Transform::default(), Visibility::default()))
        .with_children(|spawner| {
            for &index in &streamed.cells[&(cell, stand)] {
                let place = prop_transform(&dressing.props()[index as usize]);
                for part in parts.into_iter().flatten() {
                    let mesh = match detail {
                        Detail::Real => &part.mesh,
                        Detail::Simpler => &part.simpler,
                    };
                    let mut model = spawner.spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(part.material.clone()),
                        place * part.placed,
                        range.clone(),
                    ));
                    if shadowless {
                        model.insert(NotShadowCaster);
                    }
                }
            }
        })
        .id()
}

/// Leaves out cells and blocks of far trees that the air hides. The air changes with every step at the edge of
/// a wood, so this is worked out every frame. Any less often, and a whole tree line appears at once.
fn hide_swallowed(
    streamed: Option<Res<Streamed>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut visibility: Query<&mut Visibility>,
) {
    let (Some(streamed), Ok(camera)) = (streamed, cameras.single()) else {
        return;
    };
    let at = camera.translation().xz();
    let dressing = streamed.zone.dressing();
    let air_end = dressing.map_or(f32::MAX, |dressing| dressing.air_at(at).end);
    let size = streamed.config.cell_size;
    let cells = streamed.spawned.iter();
    let cells = cells.map(|((cell, ..), spawned)| (cell_middle(*cell, size), *spawned));
    for (middle, entity) in cells.chain(streamed.stand_ins.iter().copied()) {
        let swallowed = middle.distance(at) > air_end + size;
        if let Ok(mut shown) = visibility.get_mut(entity) {
            shown.set_if_neq(if swallowed {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

fn prop_transform(prop: &PlacedProp) -> Transform {
    Transform::from_translation(prop.position)
        .with_rotation(Quat::from_rotation_y(prop.yaw))
        .with_scale(Vec3::splat(prop.scale))
}

/// What decides how bright a camera's picture is.
type SeenBy = (
    &'static mut Exposure,
    &'static mut AtmosphereEnvironmentMapLight,
    // The sky's strength is only copied to this once, when the camera appears, and this is what's drawn.
    Option<&'static mut EnvironmentMapLight>,
    &'static mut AmbientLight,
    &'static mut ColorGrading,
);

/// Sets the camera's fog and light from where it stands.
fn follow_air(
    streamed: Option<Res<Streamed>>,
    mut cameras: Query<(&GlobalTransform, &mut DistanceFog, SeenBy), With<Camera3d>>,
) {
    let Some(dressing) = streamed.as_ref().and_then(|s| s.zone.dressing()) else {
        return;
    };
    for (camera, mut fog, (mut exposure, mut sky, drawn_sky, mut bounce, mut grading)) in
        &mut cameras
    {
        let at = camera.translation().xz();
        let light = dressing.light_at(at);
        exposure.ev100 = light.exposure_ev100;
        sky.intensity = light.sky_light;
        if let Some(mut drawn_sky) = drawn_sky {
            drawn_sky.intensity = light.sky_light;
        }
        *bounce = bounced(light.bounce);
        grading.global.post_saturation = light.saturation;
        for section in grading.all_sections_mut() {
            section.contrast = light.contrast;
        }
        let air = dressing.air_at(at);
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
                    light: Some(Light(exposure_ev100: 12.0, sky_light: 3.0, bounce: Bounce(color: (0.8, 0.6, 0.4), strength: 200.0), saturation: 0.6, contrast: 1.2)),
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
        cells_spawned_per_frame: 10_000,
        linger: 20.0,
        load_ahead: 20.0,
        fade: 0.2,
        simpler_reach: 2.0,
        stand_ins_from: 200.0,
        far_leaves: String::new(),
    };

    fn dressed_app(zone: Arc<Zone>) -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<WorldAsset>();
        app.init_asset::<bevy::shader::Shader>();
        app.add_plugins(DressingPlugin {
            zone,
            config: CONFIG,
        });
        app
    }

    /// Stands in for loading: every model is one ball, a meter above its root.
    fn give_scenes(app: &mut App) {
        let ball = Mesh::from(Sphere::new(1.0));
        let ball = app.world_mut().resource_mut::<Assets<Mesh>>().add(ball);
        let models = &app.world().resource::<Streamed>().models;
        let scenes: Vec<_> = models.iter().map(|model| model.scene.clone()).collect();
        for scene in &scenes {
            let mut world = World::new();
            world.spawn(Transform::from_xyz(0.0, 1.0, 0.0)).with_child((
                Mesh3d(ball.clone()),
                MeshMaterial3d::<StandardMaterial>::default(),
                Transform::default(),
            ));
            let mut assets = app.world_mut().resource_mut::<Assets<WorldAsset>>();
            assets.insert(scene, WorldAsset { world }).unwrap();
        }
    }

    /// Loads every model, and waits until each has its simpler version.
    fn load_models(app: &mut App) {
        give_scenes(app);
        let waiting = |app: &App| {
            let models = &app.world().resource::<Streamed>().models;
            models.iter().any(|model| model.parts.is_none())
        };
        while waiting(app) {
            app.update();
            std::thread::yield_now();
        }
    }

    fn with_camera(app: &mut App, at: Vec3) -> Entity {
        app.world_mut()
            .spawn((
                Camera3d::default(),
                GlobalTransform::from_translation(at),
                DistanceFog::default(),
                AtmosphereEnvironmentMapLight::default(),
                EnvironmentMapLight::default(),
                AmbientLight::default(),
                ColorGrading::default(),
                Exposure::default(),
            ))
            .id()
    }

    /// The range of every model there is. Stand-ins have ranges too, and a material of their own.
    fn models(app: &mut App) -> Vec<(VisibilityRange, Vec3)> {
        let mut models = app
            .world_mut()
            .query_filtered::<(&VisibilityRange, &Transform), With<MeshMaterial3d<StandardMaterial>>>();
        let models = models.iter(app.world());
        models
            .map(|(range, at)| (range.clone(), at.translation))
            .collect()
    }

    fn hidden_stand_ins(app: &mut App) -> (usize, usize) {
        let mut cells = app
            .world_mut()
            .query_filtered::<&Visibility, With<MeshMaterial3d<StandInMaterial>>>();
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

            when("nothing has loaded", || {
                app.update();

                test("no models appear", || {
                    assert!(models(&mut app).is_empty());
                });
            });

            when("the models load", || {
                load_models(&mut app);
                let all = models(&mut app);

                test(
                    "both levels of detail appear around it, and not across the zone",
                    || {
                        let real = all
                            .iter()
                            .filter(|(range, _)| range.start_margin.end == 0.0);
                        let real = real.count();
                        let planted = zone().dressing().unwrap().props().len();
                        assert!(real > 0 && real < planted, "{real} of {planted}");
                        assert!(all.len() > real);
                    },
                );

                test("everything that could be drawn is there already", || {
                    let zone = zone();
                    let dressing = zone.dressing().unwrap();
                    let stands: Vec<_> = dressing.stands().collect();
                    let camera = Vec3::new(200.0, 12.0, 200.0);
                    for prop in dressing.props() {
                        for detail in [Detail::Real, Detail::Simpler] {
                            let range = CONFIG.range(stands[prop.planting], detail);
                            if range.is_visible_at_all(prop.position.distance(camera)) {
                                let at = prop.position + Vec3::Y * prop.scale;
                                let drawn = all
                                    .iter()
                                    .any(|(is, place)| *is == range && place.distance(at) < 0.001);
                                assert!(drawn, "{:?} at {at} is missing", detail);
                            }
                        }
                    }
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

            when("the camera's light is looked at", || {
                app.update();

                test("it's the wood's", || {
                    let exposure = app.world().get::<Exposure>(camera).unwrap();
                    assert_eq!(exposure.ev100, 12.0);
                    let sky = app.world().get::<AtmosphereEnvironmentMapLight>(camera);
                    assert_eq!(sky.unwrap().intensity, 3.0);
                    let drawn_sky = app.world().get::<EnvironmentMapLight>(camera).unwrap();
                    assert_eq!(drawn_sky.intensity, 3.0);
                    let bounce = app.world().get::<AmbientLight>(camera).unwrap();
                    assert_eq!(bounce.color, Color::srgb(0.8, 0.6, 0.4));
                    assert_eq!(bounce.brightness, 200.0);
                    let grading = app.world().get::<ColorGrading>(camera).unwrap();
                    assert_eq!(grading.global.post_saturation, 0.6);
                    assert!(
                        grading
                            .all_sections()
                            .all(|section| section.contrast == 1.2)
                    );
                });
            });

            when("the camera walks far away", || {
                load_models(&mut app);
                app.world_mut()
                    .entity_mut(camera)
                    .insert(GlobalTransform::from_translation(Vec3::new(
                        900.0, 12.0, 900.0,
                    )));
                app.update();
                app.update();

                test("the models go", || {
                    assert!(models(&mut app).is_empty());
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
                load_models(&mut app);
                let before = models(&mut app).len();
                app.world_mut()
                    .entity_mut(camera)
                    .insert(GlobalTransform::from_translation(Vec3::new(
                        204.0, 12.0, 200.0,
                    )));
                app.update();

                test("nothing is chosen again", || {
                    assert_eq!(models(&mut app).len(), before);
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

        given("more models than are prepared at once", || {
            let mut app = dressed_app(zone());
            app.update();
            let mut streamed = app.world_mut().resource_mut::<Streamed>();
            let scene = streamed.models[0].scene.clone();
            streamed.models.extend((0..6).map(|_| Model {
                scene: scene.clone(),
                preparing: None,
                parts: None,
            }));
            give_scenes(&mut app);

            when("they've just loaded", || {
                app.update();
                let models = &app.world().resource::<Streamed>().models;

                test("only a few are started, and none can be shown yet", || {
                    let started = models.iter().filter(|m| m.preparing.is_some()).count();
                    assert_eq!(started, MODELS_AT_ONCE);
                    assert!(models.iter().all(|model| model.parts.is_none()));
                });
            });

            when("there's been time for all of them", || {
                load_models(&mut app);
                let models = &app.world().resource::<Streamed>().models;

                test("each has a simpler version of its own", || {
                    let mut parts = models.iter().flat_map(|m| m.parts.iter().flatten());
                    assert!(parts.all(|part| part.simpler != part.mesh));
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
            load_models(&mut app);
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
    fn levels_of_detail() {
        given("a tree with a stand-in, and a fern without one", || {
            let dressing = ZoneDressing::parse(&dressing_text()).unwrap();
            let [tree, fern] = dressing.regions[0].stands.as_slice() else {
                panic!("the wood has two stands");
            };

            when("their ranges are worked out", || {
                test(
                    "the simpler model fades in just as the real one fades out",
                    || {
                        for stand in [tree, fern] {
                            let real = CONFIG.range(stand, Detail::Real);
                            let simpler = CONFIG.range(stand, Detail::Simpler);
                            assert_eq!(real.end_margin, simpler.start_margin);
                            assert!(!simpler.is_abrupt());
                        }
                    },
                );

                test("a tree is drawn until its stand-in takes over", || {
                    let simpler = CONFIG.range(tree, Detail::Simpler);
                    assert_eq!(simpler.end_margin.end, CONFIG.stand_ins_from);
                });

                test("a fern fades to nothing well past its reach", || {
                    let simpler = CONFIG.range(fern, Detail::Simpler);
                    assert_eq!(simpler.end_margin.end, 80.0);
                });
            });
        });
    }
}
