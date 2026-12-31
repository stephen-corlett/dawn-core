// Sways each blade of turf, thins blades out with distance, and tints the shade on them.

import bevy_pbr::decal::clustered::apply_decals;
import bevy_pbr::render::{
    forward_io::{FragmentOutput, Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import world::client::lawn;
import world::client::turf_blade::{Turf, place_blade};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> turf: Turf;

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let vertex = decompress_vertex(packed, packed.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(packed.instance_index);
    let still = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex.position, 1.0)).xyz;
    let placed = place_blade(still, vertex.normal, vertex.uv, vertex.uv_b, turf, view.world_position.xz, globals.time, 0u);
    let far = placed.far;
    let place = placed.place;
    out.world_position = vec4(placed.at, 1.0);
    out.position = position_world_to_clip(placed.at);
    out.world_normal = mesh_functions::mesh_normal_local_to_world(placed.normal, packed.instance_index);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_COLORS)
    out.color = vec4(vertex.color.rgb * lawn::tint(place, far), vertex.color.a);
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    return out;
}

// Bevy's own fragment shader for a lit surface, but for the tint on the light of the sky and the bounce.
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var blade = pbr_input_from_standard_material(in, is_front);
    blade.material.base_color = alpha_discard(blade.material.flags, blade.material.alpha_cutoff, blade.material.base_color);
    apply_decals(&blade);
    blade.diffuse_occlusion = mix(vec3(1.0), blade.diffuse_occlusion, lawn::OCCLUDED) * lawn::SHADE;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(blade);
    out.color = main_pass_post_lighting_processing(blade, out.color);
    return out;
}
