// Sways each blade of turf, and thins blades out with distance.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};
import world::client::wind;

struct Turf {
    // How far off blades start to go, and how far off none are left.
    fade_from: f32,
    fade_to: f32,
    sway: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> turf: Turf;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    var at = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));

    // The first pair says how far up its blade this is, and which blade. The second is how high it
    // stands above its root, and how far to the side.
    let up = vertex.uv.x;
    let blade = vertex.uv.y;
    let rise = vertex.uv_b.x;
    let far = distance(at.xz, view.world_position.xz);
    // Each blade goes at its own distance, so the edge of the turf never shows as a line.
    let goes_at = mix(turf.fade_from, turf.fade_to, blade);
    let left = 1.0 - smoothstep(goes_at * 0.8, goes_at, far);
    at.y -= rise * (1.0 - left);
    let bend = wind::push(at.xyz, globals.time) * turf.sway * up * up * left;
    at.x += bend.x;
    at.z += bend.y;
    at.y -= dot(bend, bend) * 0.5;

    out.world_position = at;
    out.position = position_world_to_clip(at.xyz);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}
