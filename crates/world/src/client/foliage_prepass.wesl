// The depth and shadow version of `foliage.wesl`.

import bevy_pbr::{
    prepass::io::{Vertex, VertexOutput, decompress_vertex},
    render::{
        mesh_functions,
        pbr_prepass_functions,
        view_transformations::position_world_to_clip,
    },
};
import bevy_render::globals::Globals;
@if(PREPASS_FRAGMENT)
import bevy_pbr::prepass::io::FragmentOutput;
@if(NORMAL_PREPASS)
import bevy_pbr::render::pbr_functions;
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::mesh_view_bindings::view;
import world::client::{edge_on, sun_gaps};
import world::client::plant::place_plant;

@group(0) @binding(1) var<uniform> globals: Globals;
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> plant: vec4<f32>;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));
    var code = vec2(1.0, 0.0);
@if(VERTEX_UVS_B)
    code = vertex.uv_b;
    let at = place_plant(still.xyz, code, world_from_local, plant.x, plant.w != 0.0, globals.time, 0u);
    out.world_position = vec4(at, 1.0);
    out.position = position_world_to_clip(at);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vertex.tangent, packed.instance_index);
}
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(MOTION_VECTOR_PREPASS) {
    // Where the same point was a frame ago, moved as it was by that frame's wind, so that smoothing over several frames follows
    // a leaf instead of smearing it.
    let before_from_local = mesh_functions::get_previous_world_from_local(packed.instance_index);
    let before = mesh_functions::mesh_position_local_to_world(before_from_local, vec4(vertex.position, 1.0));
    let then = globals.time - globals.delta_time;
    out.previous_world_position = vec4(place_plant(before.xyz, code, before_from_local, plant.x, plant.w != 0.0, then, 1u), 1.0);
}
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(packed.instance_index, world_from_local[3]);
    return out;
}

fn keep_only_leaves(in: VertexOutput) {
    // This compares neighboring pixels, so it has to run before any of them is discarded.
    let from_side = plant.z == 0.0 && edge_on::is_edge_on(in.world_position.xyz, in.position.xy);
    // Most of a sheet is see-through, and reading that costs less than looking for gaps, so it goes first.
    pbr_prepass_functions::prepass_sample_color_and_alpha_discard(in);
    if from_side {
        discard;
    }
    // Only the sun's view is flat, and it looks away from the sun.
    let root = mesh_functions::get_world_from_local(in.instance_index)[3].xyz;
    if view.clip_from_view[3].w == 1.0 && sun_gaps::is_gap(in.world_position.xyz, root, view.world_from_view[2].xyz, plant.y) {
        discard;
    }
}

@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    keep_only_leaves(in);
    var out: FragmentOutput;
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION)
    out.frag_depth = in.unclipped_depth;
@if(NORMAL_PREPASS)
    out.normal = vec4(pbr_functions::prepare_world_normal(in.world_normal, true, is_front) * 0.5 + vec3(0.5), 1.0);
@if(MOTION_VECTOR_PREPASS)
    out.motion_vector = pbr_prepass_functions::calculate_motion_vector(in.world_position, in.previous_world_position);
    return out;
}
@else
@fragment
fn fragment(in: VertexOutput) {
    keep_only_leaves(in);
}
