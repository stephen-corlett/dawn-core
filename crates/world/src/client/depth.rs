//! Leaves the writing of depth to the depth prepass, where a view has one.

use bevy::pbr::MeshPipelineKey;
use bevy::render::render_resource::RenderPipelineDescriptor;

/// What Bevy tells the shaders of the depth, motion and shadow passes.
const PREPASS: &str = "PREPASS_PIPELINE";

/// Stops the color pass writing depth that the prepass has already written. A pipeline that writes depth can't test it
/// before a shader that may discard has run, so without this, every hidden leaf and blade is still shaded in full. The
/// test itself stays as it is. The prepass and shadow pipelines are what lay the depth down, so they keep writing it,
/// and so does the color pass of a view with no prepass.
pub(super) fn leave_to_prepass(descriptor: &mut RenderPipelineDescriptor, key: MeshPipelineKey) {
    // Shadow views set the depth prepass key too, so the key alone doesn't tell the passes apart.
    let prepass = descriptor.vertex.shader_defs.contains(&PREPASS.into());
    if prepass || !key.contains(MeshPipelineKey::DEPTH_PREPASS) {
        return;
    }
    if let Some(depth) = &mut descriptor.depth_stencil {
        depth.depth_write_enabled = Some(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::prelude::default;
    use bevy::render::render_resource::{
        CompareFunction, DepthBiasState, DepthStencilState, StencilState, TextureFormat,
    };

    /// What a pipeline's depth is set to after this, having started out as Bevy makes an opaque one.
    fn depth_after(defs: &[&'static str], key: MeshPipelineKey) -> DepthStencilState {
        let mut descriptor = RenderPipelineDescriptor {
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::GreaterEqual),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            ..default()
        };
        descriptor.vertex.shader_defs = defs.iter().map(|&def| def.into()).collect();
        leave_to_prepass(&mut descriptor, key);
        descriptor.depth_stencil.unwrap()
    }

    #[spec]
    fn writing_depth() {
        given("a view with a depth prepass", || {
            let key = MeshPipelineKey::DEPTH_PREPASS;

            when("its color pipeline is made", || {
                let depth = depth_after(&[], key);

                test("it doesn't write depth again", || {
                    assert_eq!(depth.depth_write_enabled, Some(false));
                });

                test("it still tests depth as before", || {
                    assert_eq!(depth.depth_compare, Some(CompareFunction::GreaterEqual));
                });
            });

            when("its prepass or a shadow pipeline is made", || {
                let depth = depth_after(&[PREPASS], key);

                test("it writes depth", || {
                    assert_eq!(depth.depth_write_enabled, Some(true));
                });
            });
        });

        given("a view with no depth prepass", || {
            when("its color pipeline is made", || {
                let depth = depth_after(&[], MeshPipelineKey::NONE);

                test("it writes depth", || {
                    assert_eq!(depth.depth_write_enabled, Some(true));
                });
            });
        });
    }
}
