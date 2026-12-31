//! Raises smoke from chimneys and fires. A column is a stack of soft puffs that climb, spread, and
//! lean with the wind, and none of it is solid.

use super::sites::SiteModel;
use super::stir::STIR;
use crate::{Smoke, SmokeSource, Zone};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::ShaderRef;
use bevy::world_serialization::WorldInstanceReady;
use std::sync::Arc;

/// How many puffs make up a column.
const PUFFS: u32 = 26;
/// What a model calls the empty node at the mouth of its chimney.
const CHIMNEY: &str = "Chimney";
/// How solid the thickest part of a puff is.
const THICKNESS: f32 = 0.34;

pub(super) struct SmokePlugin {
    pub zone: Arc<Zone>,
}

impl Plugin for SmokePlugin {
    fn build(&self, app: &mut App) {
        let dressing = self.zone.dressing();
        let columns = dressing.map_or(Vec::new(), |dressing| dressing.authored().smoke.clone());
        if columns.is_empty() {
            return;
        }
        super::embed_wind(app);
        embedded_asset!(app, "smoke.wesl");
        app.add_plugins(MaterialPlugin::<SmokeMaterial>::default());
        let zone = self.zone.clone();
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<SmokeMaterial>>| {
                let puffs = meshes.add(puffs());
                let mut chimneys = Vec::new();
                for smoke in &columns {
                    let material = materials.add(SmokeMaterial::new(smoke));
                    match &smoke.rises {
                        SmokeSource::Ground { at, from } => {
                            let at = Vec2::new(at.0, at.1);
                            let foot = Vec3::new(at.x, zone.terrain_height(at) + from, at.y);
                            commands.spawn((
                                column(puffs.clone(), material),
                                Transform::from_translation(foot),
                            ));
                        }
                        SmokeSource::Chimney { site } => chimneys.push((site.clone(), material)),
                    }
                }
                commands.insert_resource(Chimneys { puffs, chimneys });
            },
        );
        app.add_observer(|ready: On<WorldInstanceReady>, mut commands: Commands| {
            commands.run_system_cached_with(light_chimneys, ready.entity);
        });
    }
}

/// The smoke that waits for its site's models to load.
#[derive(Resource)]
struct Chimneys {
    puffs: Handle<Mesh>,
    /// Each site, and what its smoke is made of.
    chimneys: Vec<(String, Handle<SmokeMaterial>)>,
}

fn column(puffs: Handle<Mesh>, material: Handle<SmokeMaterial>) -> impl Bundle {
    (
        Mesh3d(puffs),
        MeshMaterial3d(material),
        // The puffs are placed by the shader, so their own bounds mean nothing.
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        // Smoke shows from farther off than the house under it, which is hidden once it's small.
        Visibility::Visible,
    )
}

/// Hangs a site's smoke on the chimney that a model marks, so that it goes wherever the chimney goes.
fn light_chimneys(
    In(model): In<Entity>,
    mut commands: Commands,
    smoke: Res<Chimneys>,
    models: Query<&SiteModel>,
    children: Query<&Children>,
    names: Query<&Name>,
) {
    let Ok(SiteModel { site, .. }) = models.get(model) else {
        return;
    };
    let is_mouth = |node: &Entity| names.get(*node).is_ok_and(|name| name.as_str() == CHIMNEY);
    let Some(mouth) = children.iter_descendants(model).find(is_mouth) else {
        return;
    };
    for (_, material) in smoke.chimneys.iter().filter(|(other, _)| other == site) {
        let column = column(smoke.puffs.clone(), material.clone());
        commands.entity(mouth).with_child(column);
    }
}

/// A square for each puff. How deep a square lies is only a number that tells puffs apart.
fn puffs() -> Mesh {
    let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    let puffs = || (0..PUFFS).flat_map(|puff| corners.map(|(x, y)| (puff, x, y)));
    let own = |puff: u32| (puff as f32 + 0.5) / PUFFS as f32;
    let positions: Vec<[f32; 3]> = puffs().map(|(puff, x, y)| [x, y, own(puff)]).collect();
    let uvs: Vec<[f32; 2]> = puffs()
        .map(|(_, x, y)| [x * 0.5 + 0.5, y * 0.5 + 0.5])
        .collect();
    let indices = (0..PUFFS).flat_map(|puff| [0, 1, 2, 0, 2, 3].map(|corner| puff * 4 + corner));
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 0.0, 1.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U32(indices.collect()))
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct SmokeMaterial {
    #[uniform(0)]
    column: Column,
    /// The wind, which every column reads.
    #[storage(101, read_only)]
    stir: Handle<ShaderBuffer>,
}

/// This matches the struct in `smoke.wesl`.
#[derive(ShaderType, Clone, Copy, Debug)]
struct Column {
    color: Vec4,
    height: f32,
    width: f32,
}

impl SmokeMaterial {
    fn new(smoke: &Smoke) -> Self {
        let (red, green, blue) = smoke.color;
        let color = Color::srgb(red, green, blue).to_linear().to_vec3();
        Self {
            stir: STIR,
            column: Column {
                color: color.extend(THICKNESS),
                height: smoke.height,
                width: smoke.width,
            },
        }
    }
}

impl Material for SmokeMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/smoke.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://world/client/smoke.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::sites::SitesPlugin;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;
    use bevy::world_serialization::WorldSerializationPlugin;

    #[spec]
    fn raising_smoke() {
        given("a column's puffs", || {
            let mesh = puffs();

            when("they're inspected", || {
                let Some(VertexAttributeValues::Float32x3(positions)) =
                    mesh.attribute(Mesh::ATTRIBUTE_POSITION)
                else {
                    panic!("the mesh has positions");
                };

                test("each has its own place in the column", || {
                    let mut own: Vec<f32> = positions.iter().map(|at| at[2]).collect();
                    own.dedup();
                    assert_eq!(own.len(), PUFFS as usize);
                    assert!(own.iter().all(|own| (0.0..1.0).contains(own)));
                });
            });
        });

        given("a column in a zone's dressing", || {
            let smoke = Smoke {
                name: "the hearth".into(),
                why: "Supper".into(),
                rises: SmokeSource::Ground {
                    at: (0.0, 0.0),
                    from: 6.0,
                },
                height: 12.0,
                width: 3.0,
                color: (1.0, 1.0, 1.0),
            };

            when("its material is made", || {
                let column = SmokeMaterial::new(&smoke).column;

                test("it's the size the zone says, and see-through", || {
                    assert_eq!((column.height, column.width), (12.0, 3.0));
                    assert!(column.color.w < 1.0);
                });
            });
        });
    }

    /// Two houses, one of them turned a quarter of the way round, and a fire on open ground.
    fn zone() -> Arc<Zone> {
        let shape = r#"ZoneShape(
            name: "test vale", seed: 7, base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [],
            sites: [
                Site(name: "the holding", why: "Home", kind: Site,
                    at: (30.0, 60.0), seen_from: (0.0, 60.0), parts: [
                        SitePart(what: "the house", at: (30.0, 60.0), width: 9.0, depth: 6.0,
                            height: 7.0, turn: 1.5707964, model: Some("house.gltf")),
                    ]),
                Site(name: "the smithy", why: "Work", kind: Site,
                    at: (-30.0, 60.0), seen_from: (0.0, 60.0), parts: [
                        SitePart(what: "the forge", at: (-30.0, 60.0), width: 9.0, depth: 6.0,
                            height: 7.0, model: Some("forge.gltf")),
                    ]),
            ],
        )"#;
        let dressing = r#"ZoneDressing(
            seed: 3,
            mood: ZoneMood(
                sun_color: (1.0, 0.8, 0.6), sun_illuminance: 100.0,
                sun_position: (10.0, 10.0, 10.0), exposure_ev100: 14.0, sky_light: 1.0,
                air: Air(color: (0.5, 0.5, 0.5), start: 100.0, end: 9000.0),
                shadow_distance: 3000.0, shadow_cascades: 3, shadow_resolution: 1024,
                saturation: 0.8, glow: 0.1,
            ),
            route_clearance: 6.0, site_clearance: 4.0, place_clearance: 20.0,
            regions: [],
            smoke: [
                Smoke(name: "the hearth", why: "Supper", rises: Chimney(site: "the holding"),
                    height: 9.0, width: 2.0, color: (1.0, 1.0, 1.0)),
                Smoke(name: "the fire", why: "Charcoal", rises: Ground(at: (5.0, 9.0), from: 1.0),
                    height: 9.0, width: 2.0, color: (1.0, 1.0, 1.0)),
            ],
        )"#;
        Arc::new(Zone::dressed(
            ZoneShape::parse(shape).unwrap(),
            ZoneDressing::parse(dressing).unwrap(),
        ))
    }

    fn smoking_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            TaskPoolPlugin::default(),
            AssetPlugin::default(),
            TransformPlugin,
            WorldSerializationPlugin,
        ));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<bevy::shader::Shader>();
        app.register_type::<Name>();
        app.add_plugins((
            SitesPlugin {
                zone: zone(),
                color: Color::WHITE,
            },
            SmokePlugin { zone: zone() },
        ));
        app.update();
        app
    }

    /// Stands in for loading: every model has a chimney 4 meters along it and 8 meters up.
    fn load_models(app: &mut App) {
        let mut roots = app.world_mut().query::<&WorldAssetRoot>();
        let scenes: Vec<_> = roots.iter(app.world()).map(|root| root.0.clone()).collect();
        for scene in &scenes {
            let mut world = World::new();
            world.spawn((Name::new(CHIMNEY), Transform::from_xyz(4.0, 8.0, 0.0)));
            let mut assets = app.world_mut().resource_mut::<Assets<WorldAsset>>();
            assets.insert(scene, WorldAsset { world }).unwrap();
        }
        for _ in 0..4 {
            app.update();
        }
    }

    fn smoke_at(app: &mut App) -> Vec<Vec3> {
        let mut columns = app
            .world_mut()
            .query_filtered::<&GlobalTransform, With<MeshMaterial3d<SmokeMaterial>>>();
        let columns = columns.iter(app.world());
        columns.map(GlobalTransform::translation).collect()
    }

    #[spec]
    fn smoke_in_a_zone() {
        given(
            "a zone with a fire, and a house whose hearth is lit",
            || {
                let mut app = smoking_app();

                when("the house hasn't loaded", || {
                    let smoke = smoke_at(&mut app);

                    test("only the fire smokes, from above its own ground", || {
                        assert_eq!(smoke, [Vec3::new(5.0, 11.0, 9.0)]);
                    });
                });

                when("every model has loaded", || {
                    load_models(&mut app);
                    let smoke = smoke_at(&mut app);

                    test(
                        "smoke leaves that house's chimney, wherever it's turned",
                        || {
                            let chimney = Vec3::new(30.0, 18.0, 56.0);
                            assert!(
                                smoke.iter().any(|at| at.distance(chimney) < 0.01),
                                "{smoke:?}"
                            );
                        },
                    );

                    test("the other house's chimney stays cold", || {
                        assert_eq!(smoke.len(), 2);
                    });
                });
            },
        );
    }
}
