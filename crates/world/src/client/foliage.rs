//! Lets the wind move leaves and tall grass, and the sun show through them. Models load with plain
//! materials, so each one that's a plant is swapped as it appears.

use bevy::asset::{AssetId, embedded_asset};
use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;
use bevy::shader::ShaderRef;
use std::collections::HashMap;
use std::path::Path;

type FoliageMaterial = ExtendedMaterial<StandardMaterial, Swaying>;

/// How plants move and take light. These are tuning, so the game supplies them.
#[derive(Clone, Debug, PartialEq)]
pub struct FoliageConfig {
    /// What a plant's color texture has a name starting with.
    pub textures: Vec<String>,
    /// How far the wind moves plants, where 1 is a light breeze.
    pub sway: f32,
    /// How much sunlight passes through a leaf to its other side, from 0 to 1.
    pub glow: f32,
}

pub(super) struct FoliagePlugin {
    pub config: FoliageConfig,
}

impl Plugin for FoliagePlugin {
    fn build(&self, app: &mut App) {
        super::embed_wind(app);
        embedded_asset!(app, "foliage.wesl");
        embedded_asset!(app, "foliage_prepass.wesl");
        app.add_plugins(MaterialPlugin::<FoliageMaterial>::default());
        app.insert_resource(Foliage {
            config: self.config.clone(),
            swapped: HashMap::new(),
        });
        app.add_systems(PostUpdate, sway_new_plants);
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct Swaying {
    /// Only the first number is used. A uniform this small still takes four.
    #[uniform(100)]
    reach: Vec4,
}

impl MaterialExtension for Swaying {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://world/client/foliage_prepass.wesl".into()
    }
}

#[derive(Resource)]
struct Foliage {
    config: FoliageConfig,
    /// The swaying version of each plain material, or nothing for one that isn't a plant.
    swapped: HashMap<AssetId<StandardMaterial>, Option<Handle<FoliageMaterial>>>,
}

fn sway_new_plants(
    mut foliage: ResMut<Foliage>,
    new: Query<
        (Entity, &MeshMaterial3d<StandardMaterial>),
        Added<MeshMaterial3d<StandardMaterial>>,
    >,
    plain: Res<Assets<StandardMaterial>>,
    mut swaying: ResMut<Assets<FoliageMaterial>>,
    mut commands: Commands,
) {
    let foliage = &mut *foliage;
    for (entity, material) in &new {
        let config = &foliage.config;
        let swapped = foliage.swapped.entry(material.id()).or_insert_with(|| {
            let base = plain.get(material).filter(|base| is_plant(base, config))?;
            Some(swaying.add(FoliageMaterial {
                base: StandardMaterial {
                    diffuse_transmission: config.glow,
                    ..base.clone()
                },
                extension: Swaying {
                    reach: Vec4::splat(config.sway),
                },
            }))
        });
        if let Some(swaying) = swapped {
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert(MeshMaterial3d(swaying.clone()));
        }
    }
}

fn is_plant(material: &StandardMaterial, config: &FoliageConfig) -> bool {
    let texture = material.base_color_texture.as_ref();
    let name = texture
        .and_then(|texture| texture.path())
        .and_then(|path| Path::new(path.path()).file_stem())
        .and_then(|stem| stem.to_str());
    name.is_some_and(|name| config.textures.iter().any(|start| name.starts_with(start)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    #[spec]
    fn swaying() {
        given("a tree's bark and leaves", || {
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
                },
            });
            let [bark, leaves] = ["tree/Bark.png", "tree/Leaves_Oak.png"].map(|path| {
                let texture = app.world().resource::<AssetServer>().load(path);
                let material = StandardMaterial {
                    base_color_texture: Some(texture),
                    ..default()
                };
                let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
                let material = MeshMaterial3d(materials.add(material));
                app.world_mut().spawn(material).id()
            });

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

                test("the bark doesn't", || {
                    assert!(plain(bark) && !sways(bark));
                });

                test("light shows through the leaves", || {
                    let material = world
                        .get::<MeshMaterial3d<FoliageMaterial>>(leaves)
                        .unwrap();
                    let materials = world.resource::<Assets<FoliageMaterial>>();
                    let material = materials.get(material).unwrap();
                    assert_eq!(material.base.diffuse_transmission, 0.4);
                });
            });
        });
    }
}
