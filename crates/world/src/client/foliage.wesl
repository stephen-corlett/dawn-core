// Moves leaves in the wind, and hides the ones seen edge-on, but not single fronds. `foliage_prepass.wesl` has to do both the same way.

import bevy_pbr::render::{
    forward_io::{FragmentOutput, Vertex, VertexOutput, decompress_vertex},
    mesh_functions,
    mesh_view_bindings::{globals, lights},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
@if(DISTANCE_FOG)
import bevy_pbr::render::{mesh_view_bindings::fog, mesh_view_bindings::view, pbr_functions::apply_fog, pbr_types};
import world::client::{edge_on, sun_gaps};
import world::client::plant::place_plant;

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
@if(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, packed.instance_index);
@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;
@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(world_from_local, vertex.tangent, packed.instance_index);
@if(VERTEX_COLORS)
    out.color = vertex.color;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(packed.instance_index, world_from_local[3]);
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
@if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    if plant.z == 0.0 && edge_on::is_edge_on(in.world_position.xyz, in.position.xy) {
        discard;
    }
    var leaf = pbr_input_from_standard_material(in, is_front);
    leaf.material.base_color = alpha_discard(leaf.material.flags, leaf.material.alpha_cutoff, leaf.material.base_color);
    let to_sun = lights.directional_lights[0].direction_to_light;
    let root = mesh_functions::get_world_from_local(in.instance_index)[3].xyz;
    let sun = sun_gaps::sun_on_leaf(in.world_position.xyz, root, to_sun, plant.y);
    leaf.directional_shadow_factor *= sun;
    leaf.material.diffuse_transmission *= sun;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(leaf);
@if(DISTANCE_FOG) {
    // The haze in front of a leaf glows only if the sun's view shows that leaf as lit, so gaps would make it glow too.
    var haze = fog;
    haze.directional_light_color.a *= sun;
    out.color = apply_fog(haze, out.color, in.world_position.xyz, view.world_position.xyz, in.position.xy);
    leaf.material.flags &= ~pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
}
    out.color = main_pass_post_lighting_processing(leaf, out.color);
    return out;
}
