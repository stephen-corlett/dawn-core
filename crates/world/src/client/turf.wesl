// Sways each blade of turf, and thins blades out with distance.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};
import world::client::wind;

struct Turf {
    // How far off every blade is there, and how far off none are left.
    full_to: f32,
    reach: f32,
    // How fast they thin out between, and the most a blade widens to cover for the rest.
    thinning: f32,
    widest: f32,
    sway: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> turf: Turf;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    var at = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0));

    // The first pair says how far up its blade this is, and how far off the blade goes. The second is
    // how high it stands above its root, and how far to the side.
    let up = vertex.uv.x;
    let goes_at = vertex.uv.y;
    let rise = vertex.uv_b.x;
    let aside = vertex.uv_b.y;
    let far = distance(at.xz, view.world_position.xz);
    // Each blade sinks away at its own distance, and the ones left widen to cover for it.
    let left = 1.0 - smoothstep(goes_at * 0.8, goes_at, far);
    let cover = pow(max(far / turf.full_to, 1.0), turf.thinning * 0.75);
    at.y -= rise * (1.0 - left);
    // A blade's side is square to the way it faces.
    let facing = normalize(vertex.normal.xz);
    let side = vec2(facing.y, -facing.x) * aside * (min(cover, turf.widest) * left - 1.0);
    at.x += side.x;
    at.z += side.y;
    let bend = wind::push(at.xyz, globals.time) * turf.sway * up * up * left;
    at.x += bend.x;
    at.z += bend.y;
    at.y -= dot(bend, bend) * 0.5;

    out.world_position = at;
    out.position = position_world_to_clip(at.xyz);
    // Far blades take light as the ground does, so the last of them don't stand out from it.
    let upright = smoothstep(turf.full_to, turf.reach * 0.6, far);
    let normal = normalize(mix(vertex.normal, vec3(0.0, 1.0, 0.0), upright));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(normal, packed.instance_index);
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
