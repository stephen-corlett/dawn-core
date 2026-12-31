//! Lets the wind move leaves, wood and tall grass, the sun show through leaves, and flat sheets of them vanish edge-on,
//! except single fronds and leaves. Models load with plain materials, so each one that's a plant is swapped as it appears,
//! and its meshes are marked with how the wind moves them as the model loads.

use super::depth;
use super::dressing::model_parts;
use super::sprays::{self, Part};
use super::stir::STIR;
use bevy::asset::{AssetId, AssetPath, AssetTrackingSystems, embedded_asset};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderRef, load_shader_library};
use std::collections::{HashMap, HashSet};
use std::path::Path;

type FoliageMaterial = ExtendedMaterial<StandardMaterial, Swaying>;
/// Moves with the wind, and is otherwise drawn as it was: wood, and grass with no picture.
type LeaningMaterial = ExtendedMaterial<StandardMaterial, Leaning>;

/// How plants move and take light. These are tuning, so the game supplies them.
#[derive(Clone, Debug, PartialEq)]
pub struct FoliageConfig {
    /// What a plant's color texture has a name starting with.
    pub textures: Vec<String>,
    /// How far the wind moves plants, where 1 is a light breeze.
    pub sway: f32,
    /// How much sunlight passes through a leaf to its other side, from 0 to 1.
    pub glow: f32,
    /// How much of a tree's crown lets spots of sun through to the ground, from 0 to about 0.4.
    pub gaps: f32,
    /// The plants whose sheets are single bent leaves or fronds, rather than flat sprays.
    pub fronds: FrondConfig,
    /// What bark's color texture has a name starting with. It leans with the leaves of its plant.
    pub wood: Vec<String>,
    /// The files of models of grass that have no texture.
    pub tufts: Vec<String>,
}

/// How single leaves and fronds take light. They're never hidden edge-on, which would eat holes in their curves.
#[derive(Clone, Debug, PartialEq)]
pub struct FrondConfig {
    /// What a frond's color texture has a name starting with. A texture that matches is a plant.
    pub textures: Vec<String>,
    /// How much sunlight passes through one, from 0 to 1.
    pub glow: f32,
}

pub(super) struct FoliagePlugin {
    pub config: FoliageConfig,
}

impl Plugin for FoliagePlugin {
    fn build(&self, app: &mut App) {
        super::embed_wind(app);
        load_shader_library!(app, "plant.wesl");
        load_shader_library!(app, "edge_on.wesl");
        load_shader_library!(app, "sun_gaps.wesl");
        embedded_asset!(app, "foliage.wesl");
        embedded_asset!(app, "foliage_prepass.wesl");
        app.add_plugins((
            MaterialPlugin::<FoliageMaterial>::default(),
            MaterialPlugin::<LeaningMaterial>::default(),
        ));
        app.insert_resource(Foliage {
            config: self.config.clone(),
            swapped: HashMap::new(),
        });
        app.add_systems(PreUpdate, prepare_plants.after(AssetTrackingSystems));
        app.add_systems(PostUpdate, sway_new_plants);
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct Swaying {
    /// How far it moves, then how much sun gets through its shadow, then 1 for a frond, which isn't hidden edge-on,
    /// then 0. A uniform this small still takes four numbers.
    #[uniform(100)]
    plant: Vec4,
    /// The wind, and what's walking through.
    #[storage(101, read_only)]
    stir: Handle<ShaderBuffer>,
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct Leaning {
    /// As for `Swaying`, but the last number is 1: a mesh that hasn't been marked, such as a house's beam, stays put.
    #[uniform(100)]
    plant: Vec4,
    #[storage(101, read_only)]
    stir: Handle<ShaderBuffer>,
}

impl MaterialExtension for Leaning {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage_prepass.wesl".into()
    }
}

impl MaterialExtension for Swaying {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://world/client/foliage.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage_prepass.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://world/client/foliage_prepass.wesl".into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        depth::leave_to_prepass(descriptor, key.mesh_key);
        Ok(())
    }
}

#[derive(Resource)]
struct Foliage {
    config: FoliageConfig,
    /// The moving version of each plain material, or nothing for one that stays put.
    swapped: HashMap<AssetId<StandardMaterial>, Option<Moving>>,
}

#[derive(Clone)]
enum Moving {
    Leaves(Handle<FoliageMaterial>),
    Wood(Handle<LeaningMaterial>),
}

impl FoliageConfig {
    /// What a material's part of a model is.
    fn part(&self, path: Option<&AssetPath>, material: &StandardMaterial) -> Part {
        let texture = material.base_color_texture.as_ref();
        let texture = texture.and_then(|texture| texture.path());
        if is_named(texture, &self.textures)
            || is_named(texture, &self.fronds.textures)
            || is_named(path, &self.tufts)
        {
            Part::Sheets
        } else if is_named(texture, &self.wood) {
            Part::Wood
        } else {
            Part::Other
        }
    }
}

/// Marks the meshes of each model that has loaded, before anything draws it or cuts it down.
fn prepare_plants(
    foliage: Res<Foliage>,
    scenes: Option<Res<Assets<WorldAsset>>>,
    plain: Res<Assets<StandardMaterial>>,
    meshes: Option<ResMut<Assets<Mesh>>>,
    mut done: Local<HashSet<AssetId<WorldAsset>>>,
) {
    let (Some(scenes), Some(mut meshes)) = (scenes, meshes) else {
        return;
    };
    for (id, scene) in scenes.iter() {
        if !done.insert(id) {
            continue;
        }
        let parts: Vec<_> = model_parts(&scene.world)
            .into_iter()
            .map(|part| {
                let path = part.material.path();
                let material = plain.get(&part.material);
                let kind = material.map_or(Part::Other, |m| foliage.config.part(path, m));
                (part.mesh, kind, part.placed)
            })
            .collect();
        sprays::mark(&parts, &mut meshes);
    }
}

/// How much leaves mirror. Each one is flat, so any more turns a crown chalky with the sky's light.
const LEAF_REFLECTANCE: f32 = 0.12;

fn sway_new_plants(
    mut foliage: ResMut<Foliage>,
    new: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
    plain: Res<Assets<StandardMaterial>>,
    mut swaying: ResMut<Assets<FoliageMaterial>>,
    mut leaning: ResMut<Assets<LeaningMaterial>>,
    mut commands: Commands,
) {
    let foliage = &mut *foliage;
    for (entity, material) in &new {
        let config = &foliage.config;
        let swapped = foliage.swapped.entry(material.id()).or_insert_with(|| {
            let base = plain.get(material)?;
            let path = material.0.path();
            let texture = base.base_color_texture.as_ref();
            let texture = texture.and_then(|texture| texture.path());
            let frond = is_named(texture, &config.fronds.textures);
            // Grass with no picture and bark move, and look as they did.
            let part = config.part(path, base);
            if part == Part::Wood || (part == Part::Sheets && is_named(path, &config.tufts)) {
                return Some(Moving::Wood(leaning.add(LeaningMaterial {
                    base: base.clone(),
                    extension: Leaning {
                        plant: Vec4::new(config.sway, 0.0, 0.0, 1.0),
                        stir: STIR,
                    },
                })));
            }
            if part == Part::Other {
                return None;
            }
            let glow = if frond {
                config.fronds.glow
            } else {
                config.glow
            };
            Some(Moving::Leaves(swaying.add(FoliageMaterial {
                base: StandardMaterial {
                    diffuse_transmission: glow,
                    reflectance: LEAF_REFLECTANCE,
                    ..base.clone()
                },
                extension: Swaying {
                    plant: Vec4::new(config.sway, config.gaps, f32::from(u8::from(frond)), 0.0),
                    stir: STIR,
                },
            })))
        });
        let Some(moving) = swapped else {
            continue;
        };
        let mut entity = commands.entity(entity);
        entity.remove::<MeshMaterial3d<StandardMaterial>>();
        match moving {
            Moving::Leaves(material) => entity.insert(MeshMaterial3d(material.clone())),
            Moving::Wood(material) => entity.insert(MeshMaterial3d(material.clone())),
        };
    }
}

/// Whether a file has a name starting with any of these.
fn is_named(path: Option<&AssetPath>, starts: &[String]) -> bool {
    let name = path
        .and_then(|path| Path::new(path.path()).file_stem())
        .and_then(|stem| stem.to_str());
    name.is_some_and(|name| starts.iter().any(|start| name.starts_with(start)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    /// An app that has one part for each texture, ready for them to appear.
    fn planted<const N: usize>(paths: [&'static str; N]) -> (App, [Entity; N]) {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<Image>();
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<bevy::shader::Shader>();
        app.add_plugins(FoliagePlugin {
            config: FoliageConfig {
                textures: vec!["Leaves".into()],
                sway: 1.0,
                glow: 0.4,
                gaps: 0.2,
                wood: vec!["Bark".into()],
                tufts: vec!["tuft".into()],
                fronds: FrondConfig {
                    textures: vec!["Leaves_Bracken".into()],
                    glow: 0.6,
                },
            },
        });
        let parts = paths.map(|path| {
            let texture = app.world().resource::<AssetServer>().load(path);
            let material = StandardMaterial {
                base_color_texture: Some(texture),
                ..default()
            };
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            let material = MeshMaterial3d(materials.add(material));
            app.world_mut().spawn(material).id()
        });
        (app, parts)
    }

    #[spec]
    fn swaying() {
        given("a tree's bark and leaves", || {
            let (mut app, [bark, leaves]) = planted(["tree/Bark.png", "tree/Leaves_Oak.png"]);

            when("they appear", || {
                app.update();
                let world = app.world();
                let sways = |part| world.get::<MeshMaterial3d<FoliageMaterial>>(part).is_some();
                let plain = |part| {
                    world
                        .get::<MeshMaterial3d<StandardMaterial>>(part)
                        .is_some()
                };

                test("the leaves sway", || {
                    assert!(sways(leaves) && !plain(leaves));
                });

                test("the bark leans, and is otherwise drawn as it was", || {
                    let material = world.get::<MeshMaterial3d<LeaningMaterial>>(bark);
                    let materials = world.resource::<Assets<LeaningMaterial>>();
                    let material = materials.get(material.unwrap()).unwrap();
                    assert_eq!(material.extension.plant, Vec4::new(1.0, 0.0, 0.0, 1.0));
                    assert_eq!(material.base.diffuse_transmission, 0.0);
                    assert!(!plain(bark) && !sways(bark));
                });

                test("light shows through the leaves", || {
                    let material = world
                        .get::<MeshMaterial3d<FoliageMaterial>>(leaves)
                        .unwrap();
                    let materials = world.resource::<Assets<FoliageMaterial>>();
                    let material = materials.get(material).unwrap();
                    assert_eq!(material.base.diffuse_transmission, 0.4);
                    assert_eq!(material.base.reflectance, LEAF_REFLECTANCE);
                });

                test(
                    "their shadow lets as much sun through as the game asks",
                    || {
                        let material = world
                            .get::<MeshMaterial3d<FoliageMaterial>>(leaves)
                            .unwrap();
                        let materials = world.resource::<Assets<FoliageMaterial>>();
                        assert_eq!(materials.get(material).unwrap().extension.plant.y, 0.2);
                    },
                );
            });
        });
    }

    #[spec]
    fn wiring_the_shaders() {
        given("an app with plants", || {
            let (app, []) = planted([]);

            when("its material names its shaders", || {
                test("each is one the app embeds", || {
                    let shaders = [
                        Leaning::vertex_shader(),
                        Leaning::prepass_vertex_shader(),
                        Swaying::vertex_shader(),
                        Swaying::fragment_shader(),
                        Swaying::prepass_vertex_shader(),
                        Swaying::prepass_fragment_shader(),
                    ];
                    for shader in shaders {
                        assert!(crate::client::is_embedded(&app, shader));
                    }
                });
            });
        });
    }

    #[spec]
    fn marking_models() {
        given(
            "a model of bark and leaves, and one of grass with no texture",
            || {
                let (mut app, []) = planted([]);
                app.init_asset::<WorldAsset>();
                let ball = app
                    .world_mut()
                    .resource_mut::<Assets<Mesh>>()
                    .add(Mesh::from(Sphere::new(1.0)));
                let server = app.world().resource::<AssetServer>().clone();
                let tuft: Handle<StandardMaterial> = server.load("grass/tuft.gltf#Material0");
                let stone: Handle<StandardMaterial> = server.load("rocks/stone.gltf#Material0");
                let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
                materials
                    .insert(&tuft, StandardMaterial::default())
                    .unwrap();
                materials
                    .insert(&stone, StandardMaterial::default())
                    .unwrap();
                let mut scene = |material: &Handle<StandardMaterial>, mesh: &Handle<Mesh>| {
                    let mut world = World::new();
                    world.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(material.clone())));
                    let mut scenes = app.world_mut().resource_mut::<Assets<WorldAsset>>();
                    scenes.add(WorldAsset { world })
                };
                // Held on to, or the model would be unloaded before it's looked at.
                let other = ball.clone();
                let rock = scene(&stone, &other);
                let entity = app.world_mut().spawn(MeshMaterial3d(tuft.clone())).id();

                when("they load", || {
                    app.update();

                    test("a stone's mesh is left alone", || {
                        let scenes = app.world().resource::<Assets<WorldAsset>>();
                        assert!(scenes.get(&rock).is_some());
                        let meshes = app.world().resource::<Assets<Mesh>>();
                        assert!(
                            !meshes
                                .get(&ball)
                                .unwrap()
                                .contains_attribute(Mesh::ATTRIBUTE_UV_1)
                        );
                    });

                    test("the grass moves, and is otherwise drawn as it was", || {
                        assert!(
                            app.world()
                                .get::<MeshMaterial3d<LeaningMaterial>>(entity)
                                .is_some()
                        );
                    });
                });

                when("the grass's model loads too", || {
                    let mut world = World::new();
                    world.spawn((Mesh3d(ball.clone()), MeshMaterial3d(tuft.clone())));
                    let mut scenes = app.world_mut().resource_mut::<Assets<WorldAsset>>();
                    let grass = scenes.add(WorldAsset { world });
                    app.update();

                    test("its mesh says how the wind moves it", || {
                        let scenes = app.world().resource::<Assets<WorldAsset>>();
                        assert!(scenes.get(&grass).is_some());
                        let meshes = app.world().resource::<Assets<Mesh>>();
                        assert!(
                            meshes
                                .get(&ball)
                                .unwrap()
                                .contains_attribute(Mesh::ATTRIBUTE_UV_1)
                        );
                    });
                });
            },
        );
    }

    #[spec]
    fn lighting_fronds() {
        given("a tree's leaves and a bracken frond", || {
            let (mut app, parts) =
                planted(["tree/Leaves_Oak.png", "fern/Leaves_Bracken_Color.png"]);

            when("they appear", || {
                app.update();
                let world = app.world();
                let materials = world.resource::<Assets<FoliageMaterial>>();
                let [leaves, frond] = parts.map(|part| {
                    let material = world.get::<MeshMaterial3d<FoliageMaterial>>(part);
                    materials.get(material.unwrap()).unwrap()
                });

                test("the frond glows as fronds do and shows edge-on", || {
                    assert_eq!(frond.base.diffuse_transmission, 0.6);
                    assert_eq!(frond.extension.plant.z, 1.0);
                });

                test(
                    "the tree's leaves keep their own glow and hide edge-on",
                    || {
                        assert_eq!(leaves.base.diffuse_transmission, 0.4);
                        assert_eq!(leaves.extension.plant.z, 0.0);
                    },
                );
            });
        });
    }
}
