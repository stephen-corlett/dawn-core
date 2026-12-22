// Raises puffs up a column, turning each to face the camera.

import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{fog, globals, view},
    view_transformations::position_world_to_clip,
};
import world::client::wind;

struct Smoke {
    color: vec4<f32>,
    height: f32,
    width: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> smoke: Smoke;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let foot = mesh_functions::get_world_from_local(packed.instance_index)[3].xyz;
    // A puff's own place in the column, and which way it strays, come from its corner's depth.
    let own = vertex.position.z;
    let risen = fract(own + globals.time * 1.6 / smoke.height);
    let size = smoke.width * (0.16 + 0.42 * pow(risen, 0.75));
    let lean = wind::push(foot, globals.time * 0.3) * smoke.height * 0.32 * risen * risen;
    let stray = vec2(sin(own * 91.0 + risen * 5.0), cos(own * 57.0 + risen * 4.0)) * smoke.width * 0.16 * risen;
    let middle = foot + vec3(lean.x + stray.x, risen * smoke.height, lean.y + stray.y);

    let look = normalize(view.world_position - middle);
    let side = normalize(cross(vec3(0.0, 1.0, 0.0), look));
    let up = cross(look, side);
    let spin = own * 40.0 + risen * 1.5;
    let turned = mat2x2(cos(spin), sin(spin), -sin(spin), cos(spin)) * vertex.position.xy;
    let at = middle + (side * turned.x + up * turned.y) * size;
    out.world_position = vec4(at, 1.0);
    out.position = position_world_to_clip(at);
    out.world_normal = vec3(own, risen, 0.0);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let own = in.world_normal.x;
    let risen = in.world_normal.y;
    let from_middle = in.uv * 2.0 - 1.0;
    let far = length(from_middle);
    let turn = atan2(from_middle.y, from_middle.x);
    let edge = 0.72 + 0.13 * sin(turn * 3.0 + own * 30.0) + 0.08 * sin(turn * 7.0 - own * 19.0);
    let body = 1.0 - smoothstep(edge * 0.25, edge, far);
    let fade = smoothstep(0.0, 0.08, risen) * (1.0 - smoothstep(0.45, 1.0, risen));
    let lit = smoke.color.rgb * (0.85 + 0.35 * from_middle.y * 0.5 + 0.2 * risen);
    // Smoke fades into the air with distance, as everything else does.
    let gone = clamp((distance(in.world_position.xyz, view.world_position) - fog.be.x) / (fog.be.y - fog.be.x), 0.0, 1.0);
    return vec4(mix(lit, fog.base_color.rgb, gone), body * fade * smoke.color.a);
}
