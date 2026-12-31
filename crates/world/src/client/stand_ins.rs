//! The trees too far off to draw as models. Each block of a wood is one merged mesh, and its shader
//! fades every tree in by that tree's own distance, so a wood never changes a block at a time.

use super::depth;
use super::dressing::DressingConfig;
use crate::{StandIn, terrain};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::VisibilityRange;
use bevy::light::NotShadowCaster;
use bevy::math::ops;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
};
use bevy::shader::{ShaderRef, load_shader_library};

/// How many cards of leaves make up a far tree's crown.
const STAND_IN_CARDS: u32 = 16;
const STAND_IN_TRUNK: Color = Color::srgb(0.22, 0.16, 0.12);
const STAND_IN_ROUGHNESS: f32 = 1.0;
/// Farther than anything is drawn.
const FOREVER: f32 = 1.0e6;

pub(super) type StandInMaterial = ExtendedMaterial<StandardMaterial, FadingIn>;

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub(super) struct FadingIn {
    /// How far off a tree starts to appear, then how far off it's all there.
    #[uniform(100)]
    fade: Vec4,
}

impl MaterialExtension for FadingIn {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/stand_ins.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://world/client/stand_ins_prepass.wesl".into()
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

pub(super) fn add_stand_ins(app: &mut App) {
    load_shader_library!(app, "stand_in_fade.wesl");
    embedded_asset!(app, "stand_ins.wesl");
    embedded_asset!(app, "stand_ins_prepass.wesl");
    app.add_plugins(MaterialPlugin::<StandInMaterial>::default());
}

pub(super) fn stand_in_material(config: &DressingConfig, assets: &AssetServer) -> StandInMaterial {
    StandInMaterial {
        base: StandardMaterial {
            base_color_texture: Some(assets.load(config.far_leaves.clone())),
            perceptual_roughness: STAND_IN_ROUGHNESS,
            reflectance: 0.1,
            alpha_mode: AlphaMode::Mask(0.4),
            double_sided: true,
            cull_mode: None,
            ..default()
        },
        extension: FadingIn {
            fade: Vec4::new(
                config.fade_start(config.stand_ins_from),
                config.stand_ins_from,
                0.0,
                0.0,
            ),
        },
    }
}

/// One tree that has a stand-in.
#[derive(Clone, Copy, Debug)]
pub(super) struct FarTree {
    pub at: Vec3,
    pub scale: f32,
    pub shape: StandIn,
}

/// Everything a block of far trees is drawn with.
pub(super) fn stand_in_block(
    trees: &[FarTree],
    config: &DressingConfig,
    meshes: &mut Assets<Mesh>,
    material: Handle<StandInMaterial>,
) -> impl Bundle {
    let middle = trees.iter().map(|tree| tree.at).sum::<Vec3>() / trees.len() as f32;
    // Bevy leaves out the whole block nearer than this, where every tree in it is a model. The
    // shader only fades trees when there's a range, and works each one out for itself.
    let empty = (config.fade_start(config.stand_ins_from) - config.cell_size * 2.0).max(0.0);
    (
        Mesh3d(meshes.add(stand_in_mesh(trees, middle))),
        MeshMaterial3d(material),
        Transform::from_translation(middle),
        VisibilityRange {
            start_margin: empty..empty + 1.0,
            end_margin: FOREVER..FOREVER,
            use_aabb: false,
        },
        // They stand past where a tree's shadow could be told from the next.
        NotShadowCaster,
    )
}

/// A trunk, and a crown of leafy cards around a dark heart. The cards wear the same painted leaves as
/// the real trees, so a far wood looks like a near one. Each tree's shape comes from where it stands.
fn stand_in_mesh(trees: &[FarTree], middle: Vec3) -> Mesh {
    let mut shape = StandInShape::default();
    for &FarTree {
        at,
        scale,
        shape: stand_in,
    } in trees
    {
        let (height, reach) = (stand_in.height * scale, stand_in.width * scale * 0.5);
        let spot = (at.xz() * 4.0).as_ivec2();
        let random = |draw: u32| terrain::random(draw, spot.x as u32, spot.y as u32);
        let at = at - middle;
        shape.root = at;
        let color = Color::srgb(stand_in.color.0, stand_in.color.1, stand_in.color.2);
        let color = LinearRgba::from(color) * (0.8 + 0.4 * random(1));
        let trunk = LinearRgba::from(STAND_IN_TRUNK);
        shape.trunk(at, height * 0.5, (reach * 0.1).max(0.2), trunk);
        let crown = at + Vec3::Y * height * 0.64;
        let size = Vec3::new(reach, height * 0.36, reach);
        shape.heart(crown, size * 0.62, color * 0.4);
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
                crown + out * size * far,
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
    /// Where the tree being added stands.
    root: Vec3,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    uvs: Vec<[f32; 2]>,
    /// Where each point's tree stands, along the ground. Its height is in the color's last part.
    roots: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl StandInShape {
    fn push(&mut self, at: Vec3, normal: Vec3, color: LinearRgba, uv: [f32; 2]) {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        let color = color * (1.0 / LEAF_LIGHT);
        self.colors
            .push([color.red, color.green, color.blue, self.root.y]);
        self.uvs.push(uv);
        self.roots.push(self.root.xz().to_array());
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
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.roots)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

    #[spec]
    fn stand_ins() {
        given("two trees of one size", || {
            let tree = StandIn {
                height: 10.0,
                width: 6.0,
                color: (0.2, 0.3, 0.2),
            };
            let trees = [
                FarTree {
                    at: Vec3::ZERO,
                    scale: 1.0,
                    shape: tree,
                },
                FarTree {
                    at: Vec3::new(20.0, 5.0, 0.0),
                    scale: 2.0,
                    shape: tree,
                },
            ];

            when("their stand-ins are merged", || {
                let mesh = stand_in_mesh(&trees, Vec3::ZERO);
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
                    assert_ne!(crown(0, trees[0].at, 1.0), crown(half, trees[1].at, 2.0));
                });

                test("every point knows where its own tree stands", || {
                    let Some(VertexAttributeValues::Float32x2(roots)) =
                        mesh.attribute(Mesh::ATTRIBUTE_UV_1)
                    else {
                        panic!("the mesh has roots");
                    };
                    let half = roots.len() / 2;
                    assert!(roots[..half].iter().all(|root| *root == [0.0, 0.0]));
                    assert!(roots[half..].iter().all(|root| *root == [20.0, 0.0]));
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
