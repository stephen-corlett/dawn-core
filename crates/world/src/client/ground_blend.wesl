// Lays each region's floor, then bare dirt, over a zone's own ground. Both edges are worked out for
// every pixel, so they stay ragged up close and keep their place on coarse, far tiles.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

// These sizes match `dressing.rs`, which rejects a zone that needs more.
const MAX_REGIONS: u32 = 12u;
const MAX_REGION_EDGES: u32 = 160u;
const MAX_DIRT_LEGS: u32 = 48u;

// How big the wanders in an edge are, as multiples of how far it wanders.
const BROAD_WANDER: f32 = 12.0;
const FINE_WANDER: f32 = 3.0;
// How soft an edge is, as a share of how far it wanders.
const SOFTNESS: f32 = 0.5;

struct Region {
    // The color, then how dry it is.
    tint: vec4<f32>,
    bounds: vec4<f32>,
    // The color of its turf from far off, then 1 if it has any.
    turf: vec4<f32>,
    first_edge: u32,
    edge_count: u32,
}

struct Dirt {
    // Where the leg starts, then where it ends.
    leg: vec4<f32>,
    // The color, then how far the dirt reaches from the leg.
    tint_and_reach: vec4<f32>,
}

struct Ground {
    regions: array<Region, MAX_REGIONS>,
    edges: array<vec4<f32>, MAX_REGION_EDGES>,
    dirt: array<Dirt, MAX_DIRT_LEGS>,
    region_count: u32,
    dirt_count: u32,
    tile_size: f32,
    region_wander: f32,
    dirt_wander: f32,
    turf_from: f32,
    turf_to: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: Ground;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var floor_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var floor_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var dirt_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var dirt_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var dry_floor_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var dry_floor_sampler: sampler;

fn random(cell: vec2<f32>) -> f32 {
    let whole = vec2<u32>(vec2<i32>(cell));
    var state = whole.x * 1664525u + whole.y * 1013904223u;
    state = (state ^ (state >> 16u)) * 2246822519u;
    state = (state ^ (state >> 13u)) * 3266489917u;
    return f32(state ^ (state >> 16u)) / 4294967295.0;
}

// Smooth noise from -1 to 1, that changes over about one unit.
fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let within = at - cell;
    let blend = within * within * (3.0 - 2.0 * within);
    let near = mix(random(cell), random(cell + vec2(1.0, 0.0)), blend.x);
    let far = mix(random(cell + vec2(0.0, 1.0)), random(cell + vec2(1.0, 1.0)), blend.x);
    return mix(near, far, blend.y) * 2.0 - 1.0;
}

// How far an edge strays here. It fades out where a pixel is too big to show it.
fn wander(at: vec2<f32>, reach: f32, pixel: f32) -> f32 {
    let broad = noise(at / (reach * BROAD_WANDER));
    let fine = noise(at / (reach * FINE_WANDER) + 71.0);
    return reach * (0.75 * broad + 0.25 * fine) * (1.0 - smoothstep(reach, reach * 6.0, pixel));
}

fn nearest_on(leg: vec4<f32>, at: vec2<f32>) -> vec2<f32> {
    let along = leg.zw - leg.xy;
    let length_squared = max(dot(along, along), 0.0001);
    return leg.xy + along * clamp(dot(at - leg.xy, along) / length_squared, 0.0, 1.0);
}

// How far inside a region a point is, or below zero outside it.
fn depth_in(region: Region, at: vec2<f32>) -> f32 {
    var nearest = 1.0e9;
    var inside = false;
    for (var i = 0u; i < region.edge_count; i++) {
        let edge = ground.edges[region.first_edge + i];
        nearest = min(nearest, distance(at, nearest_on(edge, at)));
        if (edge.y > at.y) != (edge.w > at.y) {
            let crossing = edge.x + (at.y - edge.y) / (edge.w - edge.y) * (edge.z - edge.x);
            if at.x < crossing {
                inside = !inside;
            }
        }
    }
    return select(-nearest, nearest, inside);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);

    let at = in.world_position.xz;
    let step_x = dpdx(at);
    let step_y = dpdy(at);
    let pixel = max(length(step_x), length(step_y));
    let floor_color = textureSample(floor_texture, floor_sampler, at / ground.tile_size).rgb;
    let dry_floor_color = textureSample(dry_floor_texture, dry_floor_sampler, at / ground.tile_size).rgb;
    let dirt_color = textureSample(dirt_texture, dirt_sampler, at / ground.tile_size).rgb;
    var color = pbr_input.material.base_color.rgb;

    // Past the last blade, the ground takes on the turf's color, so a field doesn't end in bare earth.
    let past_turf = smoothstep(ground.turf_from, ground.turf_to, distance(in.world_position.xyz, view.world_position)) * 0.8;
    let region_wander = wander(at, ground.region_wander, pixel);
    let region_soft = max(ground.region_wander * SOFTNESS, pixel);
    for (var i = 0u; i < ground.region_count; i++) {
        let region = ground.regions[i];
        let margin = region_soft + ground.region_wander;
        if any(at < region.bounds.xy - margin) || any(at > region.bounds.zw + margin) {
            continue;
        }
        let depth = depth_in(region, at) + region_wander;
        let cover = clamp(depth / region_soft + 0.5, 0.0, 1.0);
        let floor_here = mix(floor_color, dry_floor_color, region.tint.w);
        let bare = floor_here * region.tint.rgb;
        // The floor's own light and dark carry on under the turf's color.
        let light = clamp(dot(floor_here, vec3(0.33)) / 0.075, 0.5, 1.6);
        let grown = mix(bare, region.turf.rgb * light, past_turf * region.turf.w);
        color = mix(color, grown, cover);
    }

    let dirt_wander = wander(at, ground.dirt_wander, pixel);
    for (var i = 0u; i < ground.dirt_count; i++) {
        let dirt = ground.dirt[i];
        let away = at - nearest_on(dirt.leg, at);
        let far = length(away);
        // How much of the ground across the path this pixel spans. A pixel wider than the path
        // shows only the path's share, so a far path thins out and never swells.
        let across = away / max(far, 0.001);
        let span = abs(dot(step_x, across)) + abs(dot(step_y, across));
        let soft = max(ground.dirt_wander * SOFTNESS, span);
        let reach = dirt.tint_and_reach.w + dirt_wander;
        let cover = clamp((reach - far) / soft + 0.5, 0.0, 1.0)
            - clamp((-reach - far) / soft + 0.5, 0.0, 1.0);
        color = mix(color, dirt_color * dirt.tint_and_reach.rgb, max(cover, 0.0));
    }

    pbr_input.material.base_color = vec4(color, 1.0);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
