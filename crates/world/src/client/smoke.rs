//! Raises smoke from chimneys and fires. A column is a stack of soft puffs that climb, spread, and
//! lean with the wind, and none of it is solid.

use crate::{Smoke, Zone};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use movement::WalkSurface;
use std::sync::Arc;

/// How many puffs make up a column.
const PUFFS: u32 = 26;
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
                for column in &columns {
                    let at = Vec2::new(column.at.0, column.at.1);
                    commands.spawn((
                        Mesh3d(puffs.clone()),
                        MeshMaterial3d(materials.add(SmokeMaterial::new(column))),
                        Transform::from_xyz(at.x, zone.ground_height(at) + column.from, at.y),
                        // The puffs are placed by the shader, so their own bounds mean nothing.
                        NoFrustumCulling,
                        NotShadowCaster,
                        NotShadowReceiver,
                    ));
                }
            },
        );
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
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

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
                at: (0.0, 0.0),
                from: 6.0,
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
}
