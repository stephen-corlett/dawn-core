// Lays each region's floor, then bare dirt, over a zone's own ground. Both edges are worked out for
// every pixel, so they stay ragged up close and keep their place on coarse, far tiles.

import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{lights, view},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};
import world::client::lawn;
import world::client::lawn::noise;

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
    // How much of it is hidden by fallen leaves.
    litter: f32,
    // How much its turf gathers into tussocks.
    clumps: f32,
}

struct Dirt {
    // Where the leg starts, then where it ends.
    leg: vec4<f32>,
    // The color, then how far the dirt reaches from the leg.
    tint_and_reach: vec4<f32>,
    // How deep its ruts are, how far it strays from its line, and how far along its path it starts. The rest is
    // padding.
    wear: vec4<f32>,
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
    dirt_tile: f32,
    litter_tile: f32,
    // Zero is no texture.
    turf_tile: f32,
    seed: u32,
    // How far the sculpted ruts reach across a path, and how far along it they go before they repeat. Zero is none.
    ruts_size: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> ground: Ground;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var floor_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var floor_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var dirt_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var dirt_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(105) var dry_floor_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var dry_floor_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(107) var dirt_normal: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var dirt_packed: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(109) var litter_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var litter_normal: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var litter_packed: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var ruts_normal: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(113) var ruts_packed: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var turf_texture: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var turf_normal: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(116) var turf_packed: texture_2d<f32>;

// How high the sculpted ruts' lowest point is, and how much height their map covers, in meters. These match
// `cart_track.py`.
const RUTS_LOWEST: f32 = -0.17;
const RUTS_RANGE: f32 = 0.25;
// How far a pair of ruts wanders from its line, and over what distance.
const RUT_WANDER: f32 = 0.3;
const RUT_BEND: f32 = 4.5;
// How light earth is, as a share of its own color: at the bottom of a rut, and what being dry adds.
const DAMP_EARTH: f32 = 0.5;
const DRY_EARTH: f32 = 0.62;
// How much of the mud's own bumps show, so that the ruts stand out from them.
const MUD_BUMPS: f32 = 0.6;
// How dry earth is where there are no ruts.
const PLAIN_DRY: f32 = 0.6;
// How much of the sky's light the steepest banks lose.
const BANK_SHADE: f32 = 0.6;
// How many points on the way to the sun a rut checks for shade, and how far apart they are, in meters.
const SHADE_STEPS: u32 = 4u;
const SHADE_STEP: f32 = 0.045;
// How high the turf stands over a path, and how wide its edge is, in meters.
const TURF_STEP: f32 = 0.035;
const TURF_EDGE: f32 = 0.08;
// How far the path bites into the turf, and how big those bites are.
const BITE: f32 = 0.2;
const BITE_SIZE: f32 = 0.42;
// The color of standing water.
const WATER: vec3<f32> = vec3(0.0168, 0.0116, 0.007);
// How far height pushes one surface through another where they meet, in meters.
const POKES_THROUGH: f32 = 0.55;
// How much of the sky a puddle mirrors. The sky is far brighter than the leaves that hide most of it, and
// those aren't in the reflection.
const POOL_MIRRORS: f32 = 0.085;
// How much of the turf's flat color the ground between its blades has, near and far, and how light cropped grass is, as
// a share of that color.
const UNDER_TURF: f32 = 0.1;
const PAST_TURF: f32 = 0.6;
const CROPPED: f32 = 0.78;
// How much larger the second copy of the cropped grass is, how far it's turned, and how big the patches of each are.
// Neither copy shows for long enough to be seen repeating.
const TURF_COPY: f32 = 1.37;
const TURF_COPY_TURN: vec2<f32> = vec2(0.8, 0.6);
const TURF_COPY_PATCH: f32 = 2.3;

// These match `turf.rs`, so that the ground is in shade where a tussock stands on it.
const TUSSOCK: f32 = 0.34;
const PATCH_SIZE: f32 = 5.0;
const MASS_SIZE: f32 = 3.4;
const MASS_FROM: f32 = 0.37;
const MASS_EDGE: f32 = 0.44;
const MASSED: f32 = 0.95;
const CROWDED_BY: f32 = 0.35;
const ALONE: f32 = 0.27;
const GROUP_SIZE: f32 = 0.9;
const GROUPED: f32 = 0.6;
// How far that shade reaches, how much farther it does away from the sun, how dark it is, and the darkest it gets
// where tussocks crowd together.
const FOOT_REACH: f32 = 0.26;
const FOOT_STRETCH: f32 = 1.5;
const FOOT_SHADE: f32 = 0.78;
const FOOT_ON_LAWN: f32 = 0.55;
const FOOT_DARKEST: f32 = 0.3;
// How far off it fades out, in meters.
const FOOT_FADES: vec2<f32> = vec2(25.0, 40.0);
// How big patches of fallen leaves are.
const LITTER_PATCH: f32 = 3.2;
// How thickly they can lie. At -0.35 there are none, and at 0.35 they hide everything.
const MOST_LITTER: f32 = -0.08;

// The same numbers as `terrain::random`.
fn planted(seed: u32, a: u32, b: u32) -> f32 {
    var hash = seed * 0x9E3779B9u + a * 0x85EBCA6Bu + b * 0xC2B2AE35u;
    hash ^= hash >> 15u;
    hash *= 0x2C1B3C6Du;
    hash ^= hash >> 12u;
    hash *= 0x297A2D39u;
    hash ^= hash >> 15u;
    return f32(hash >> 8u) / 16777216.0;
}

// The same pattern as `terrain::noise`, from 0 to 1.
fn planted_noise(seed: u32, at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let within = at - cell;
    let blend = within * within * (3.0 - 2.0 * within);
    let low = vec2<u32>(vec2<i32>(cell));
    let near = mix(planted(seed, low.x, low.y), planted(seed, low.x + 1u, low.y), blend.x);
    let far = mix(planted(seed, low.x, low.y + 1u), planted(seed, low.x + 1u, low.y + 1u), blend.x);
    return mix(near, far, blend.y);
}

// How much light the tussocks round a point leave its ground, from 0 to 1.
fn foot_light(at: vec2<f32>) -> f32 {
    let seed = ground.seed;
    // Patches and groups are far bigger than a tussock, so one look at each does for all that reach here.
    let thick = planted_noise(seed, at / PATCH_SIZE);
    let broad = planted_noise(seed + 5u, at / MASS_SIZE) * 0.68 + planted_noise(seed + 6u, at / (MASS_SIZE * 0.36)) * 0.32;
    let mass = smoothstep(0.0, 1.0, (broad + (thick - 0.5) * 0.4 - MASS_FROM) / MASS_EDGE);
    let share = ALONE + smoothstep(0.0, 1.0, (planted_noise(seed + 13u, at / GROUP_SIZE) - 0.58) / 0.16) * GROUPED;
    let stands = mix(share, MASSED, smoothstep(0.0, CROWDED_BY, mass));
    let deep = mix(FOOT_ON_LAWN, 1.0, mass);
    let sun = lights.directional_lights[0].direction_to_light;
    let behind = -sun.xz / max(length(sun.xz), 0.001);
    var light = 1.0;
    let first = floor(at / TUSSOCK - 0.5);
    for (var i = 0u; i < 4u; i++) {
        let cell = first + vec2(f32(i & 1u), f32(i >> 1u));
        let whole = vec2<u32>(vec2<i32>(cell));
        let stream = whole.x * 0x9E3779B1u + whole.y * 0x85EBCA77u;
        if planted(seed + 7u, stream, 5u) >= stands {
            continue;
        }
        let middle = (cell + 0.2 + 0.6 * vec2(planted(seed + 7u, stream, 0u), planted(seed + 7u, stream, 1u))) * TUSSOCK;
        var away = at - middle;
        let past = max(dot(away, behind), 0.0);
        away -= behind * past * (1.0 - 1.0 / FOOT_STRETCH);
        let reach = FOOT_REACH * (0.7 + 0.3 * planted(seed + 7u, stream, 2u));
        light *= 1.0 - FOOT_SHADE * deep * (1.0 - smoothstep(reach * 0.2, reach, length(away)));
    }
    return max(light, FOOT_DARKEST);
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

// The nearest point on a stretch of dirt that strays from its line. This matches `dressing.rs`, which keeps
// plants off it.
fn nearest_on_bends(dirt: Dirt, at: vec2<f32>) -> vec2<f32> {
    let nearest = nearest_on(dirt.leg, at);
    let size = distance(dirt.leg.xy, dirt.leg.zw);
    if size < 0.0001 || dirt.wear.y <= 0.0 {
        return nearest;
    }
    let way = (dirt.leg.zw - dirt.leg.xy) / size;
    let along = distance(nearest, dirt.leg.xy);
    let sway = sin(along / 11.0) * 0.65 + sin(along / 4.7 + 1.3) * 0.35;
    let ends = smoothstep(0.0, 12.0, along) * smoothstep(0.0, 12.0, size - along);
    return nearest + vec2(-way.y, way.x) * dirt.wear.y * sway * ends;
}

// What the sculpted ruts are like at one point on a path.
struct Ruts {
    // Which way the surface leans, in the world.
    lean: vec2<f32>,
    shade: f32,
    dry: f32,
    height: f32,
    // How much of the sun the sides of a rut hide.
    hidden: f32,
    // Which rut this is, and how far along the path, for things that change from one stretch to the next.
    place: vec2<f32>,
}

// Reads the ruts of a path from their sculpt. `away` is how far the point is from the path's line.
fn ruts_at(dirt: Dirt, at: vec2<f32>, away: vec2<f32>, step_x: vec2<f32>, step_y: vec2<f32>, near: f32) -> Ruts {
    var ruts = Ruts(vec2(0.0), 1.0, PLAIN_DRY, 0.0, 0.0, vec2(0.0));
    let line = dirt.leg.zw - dirt.leg.xy;
    let size = length(line);
    if size < 0.1 || dirt.wear.x <= 0.0 || ground.ruts_size.x <= 0.0 {
        return ruts;
    }
    let way = line / size;
    let side = vec2(way.y, -way.x);
    let along = dot(at - dirt.leg.xy, way);
    let aside = dot(away, side) + noise(at / RUT_BEND) * RUT_WANDER;
    let across = aside / ground.ruts_size.x + 0.5;
    // Ruts give out where a path does, and at the sides of their sculpt.
    let past = max(-along, along - size);
    let share = dirt.wear.x * (1.0 - smoothstep(0.0, 1.0, past)) * (1.0 - smoothstep(0.44, 0.49, abs(across - 0.5)));
    if share <= 0.0 {
        return ruts;
    }
    let uv = vec2(across, (along + dirt.wear.z) / ground.ruts_size.y);
    let grad_x = vec2(dot(step_x, side), dot(step_x, way)) / ground.ruts_size;
    let grad_y = vec2(dot(step_y, side), dot(step_y, way)) / ground.ruts_size;
    let bump = textureSampleGrad(ruts_normal, dirt_sampler, uv, grad_x, grad_y).xy * 2.0 - 1.0;
    let packed = textureSampleGrad(ruts_packed, dirt_sampler, uv, grad_x, grad_y).rgb;
    // The sculpt is made of slopes, which a normal map holds as shares of a unit length.
    let slope = bump / sqrt(max(1.0 - dot(bump, bump), 0.1)) * share;
    ruts.lean = side * slope.x + way * slope.y;
    ruts.dry = mix(PLAIN_DRY, packed.g, share);
    ruts.height = RUTS_LOWEST + packed.b * RUTS_RANGE;
    // A steep bank faces the other side of its rut, and not the bright sky at the horizon.
    let bank = smoothstep(0.3, 1.5, length(slope)) * smoothstep(0.015, -0.02, ruts.height);
    ruts.shade = mix(1.0, packed.r, share) * (1.0 - BANK_SHADE * bank);
    ruts.place = vec2(sign(aside) * 7.0, along / 3.1);

    // Only the inside of a rut can be shaded by its sides, so nothing else pays for this.
    if ruts.height < -0.025 && near > 0.0 {
        let sun = lights.directional_lights[0].direction_to_light;
        let flat = max(length(sun.xz), 0.001);
        let toward = vec2(dot(sun.xz, side), dot(sun.xz, way)) / flat;
        let climb = sun.y / flat;
        for (var i = 1u; i <= SHADE_STEPS; i++) {
            let gone = SHADE_STEP * f32(i);
            let there = textureSampleGrad(ruts_packed, dirt_sampler, uv + toward * gone / ground.ruts_size, grad_x, grad_y).b;
            let over = RUTS_LOWEST + there * RUTS_RANGE - ruts.height - climb * gone;
            ruts.hidden = max(ruts.hidden, smoothstep(-0.02, 0.05, over));
        }
        ruts.hidden *= near * share * 0.62;
    }
    return ruts;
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
    let dirt_uv = at / ground.dirt_tile;
    let dirt_color = textureSample(dirt_texture, dirt_sampler, dirt_uv).rgb;
    let dirt_bump = textureSample(dirt_normal, dirt_sampler, dirt_uv).xy * 2.0 - 1.0;
    let dirt_pack = textureSample(dirt_packed, dirt_sampler, dirt_uv).rgb;
    let litter_uv = at / ground.litter_tile;
    let litter_color = textureSample(litter_texture, dirt_sampler, litter_uv).rgb;
    let litter_bump = textureSample(litter_normal, dirt_sampler, litter_uv).xy * 2.0 - 1.0;
    let litter_pack = textureSample(litter_packed, dirt_sampler, litter_uv).rgb;
    // Which way the surface leans, then its shade and roughness.
    var lean = vec2(0.0);
    var shade = 1.0;
    var rough = pbr_input.material.perceptual_roughness;
    var wet = 0.0;
    var color = pbr_input.material.base_color.rgb;

    // Cropped grass, as a share of its usual color, so that each region can have its own.
    let turf_at = select(at / max(ground.turf_tile, 0.01), vec2(0.0), ground.turf_tile <= 0.0);
    let copy_turn = mat2x2(TURF_COPY_TURN.x, TURF_COPY_TURN.y, -TURF_COPY_TURN.y, TURF_COPY_TURN.x);
    let copy_at = copy_turn * turf_at / TURF_COPY;
    let copied = smoothstep(-0.12, 0.12, noise(at / TURF_COPY_PATCH + 23.0));
    let turf_usual = textureSampleLevel(turf_texture, dirt_sampler, vec2(0.5), 20.0).rgb;
    let turf_color = mix(textureSample(turf_texture, dirt_sampler, turf_at).rgb, textureSample(turf_texture, dirt_sampler, copy_at).rgb, copied) / max(turf_usual, vec3(0.001));
    let turf_pack = mix(textureSample(turf_packed, dirt_sampler, turf_at).rgb, textureSample(turf_packed, dirt_sampler, copy_at).rgb, copied);
    // A map's green points north, so it's turned over on the way into the world and back.
    let copy_bump = (textureSample(turf_normal, dirt_sampler, copy_at).xy * 2.0 - 1.0) * vec2(1.0, -1.0);
    let turned_bump = (transpose(copy_turn) * copy_bump) * vec2(1.0, -1.0);
    let away_from_view = distance(in.world_position.xyz, view.world_position);
    let turf_bump = mix(textureSample(turf_normal, dirt_sampler, turf_at).xy * 2.0 - 1.0, turned_bump, copied)
        * mix(1.0, 0.45, smoothstep(6.0, 24.0, away_from_view)) * step(0.001, ground.turf_tile);
    // Grass lies thicker in one handful than the next.
    let handful = lawn::turned(at);
    let worn = lawn::tint(at, away_from_view) * (1.0 + 0.14 * noise(handful / 0.85 + 71.0) + 0.09 * noise(handful.yx / 0.37 + 89.0));
    var feet = 1.0;
    // How much of this is grass, which lies on bumpy land.
    var grassy = 0.0;
    // Past the last blade, the ground takes on the turf's color, so a field doesn't end in bare earth.
    // Under the blades it has some of that color too, from moss, old stems, and their shade.
    let past_turf = mix(UNDER_TURF, PAST_TURF, smoothstep(ground.turf_from, ground.turf_to, away_from_view));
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
        let cropped = region.turf.rgb * turf_color * worn * CROPPED;
        var bare = mix(floor_here * region.tint.rgb, cropped, region.turf.w);
        // Leaves drift into patches, and the highest of them show first.
        let drift = noise(at / LITTER_PATCH) * 0.6 + noise(at / (LITTER_PATCH * 0.31) + 7.0) * 0.4;
        // Turf always pokes through, so they never close into a sheet.
        let heaped = min(region.litter * 1.7 - 0.6 + drift * 0.55, MOST_LITTER) + (litter_pack.b - 0.5) * 0.7;
        // Each leaf has one height, so a drift ends in whole leaves.
        let leaves = smoothstep(0.0, 0.02, heaped) * step(0.001, region.litter);
        bare = mix(bare, litter_color, leaves);
        lean = mix(lean, mix(turf_bump * region.turf.w, litter_bump, leaves), cover);
        shade = mix(shade, mix(mix(1.0, turf_pack.r, region.turf.w), litter_pack.r, leaves), cover);
        rough = mix(rough, mix(1.0, litter_pack.g, leaves), cover);
        // The floor's own light and dark carry on under the turf's color.
        let light = mix(clamp(dot(floor_here, vec3(0.33)) / 0.075, 0.5, 1.6), 1.0, region.turf.w);
        let grown = mix(bare, region.turf.rgb * light * worn, past_turf * region.turf.w);
        color = mix(color, grown, cover);
        feet = mix(feet, 1.0 - region.clumps, cover);
        grassy = mix(grassy, region.turf.w, cover);
    }
    // Grass shades the ground it stands on.
    let foot_near = 1.0 - smoothstep(FOOT_FADES.x, FOOT_FADES.y, away_from_view);
    if feet < 0.999 && foot_near > 0.0 {
        color *= mix(1.0, foot_light(at), (1.0 - feet) * foot_near);
    }

    let dirt_wander = wander(at, ground.dirt_wander, pixel);
    var hidden = 0.0;
    // How much a rutted path has already been laid here, away from its edges.
    var rutted = 0.0;
    for (var i = 0u; i < ground.dirt_count; i++) {
        let dirt = ground.dirt[i];
        // Most of the ground is nowhere near a path.
        let furthest = dirt.tint_and_reach.w + dirt.wear.y + ground.dirt_wander * 2.0 + 1.0 + pixel;
        if distance(at, nearest_on(dirt.leg, at)) > furthest {
            continue;
        }
        let away = at - nearest_on_bends(dirt, at);
        let far = length(away);
        // How much of the ground across the path this pixel spans. A pixel wider than the path
        // shows only the path's share, so a far path thins out and never swells.
        let across = away / max(far, 0.001);
        let span = abs(dot(step_x, across)) + abs(dot(step_y, across));
        let near = 1.0 - smoothstep(0.015, 0.06, pixel);
        // Turf ends in a firm edge in places, and crumbles into the earth between them.
        let firm = smoothstep(-0.3, 0.5, noise(at / 0.7 + 83.0)) * near;
        let crumbled = mix(0.3, 0.05, firm);
        let soft = max(mix(ground.dirt_wander * SOFTNESS, crumbled, near), span);
        let bitten = BITE * smoothstep(0.0, 0.55, noise(at / BITE_SIZE + 31.0));
        let ragged = 0.03 * noise(at / 0.07 + 11.0) + (dirt_pack.b - 0.5) * 0.05 + (litter_pack.b - 0.5) * crumbled * 0.6;
        let reach = dirt.tint_and_reach.w + dirt_wander + bitten + ragged * near;
        let inside = reach - far;
        var cover = max(clamp(inside / soft + 0.5, 0.0, 1.0)
            - clamp((-reach - far) / soft + 0.5, 0.0, 1.0), 0.0);
        if cover <= 0.0 {
            continue;
        }
        // Wheels cross a yard too, so a path still shows under one.
        if dirt.wear.x <= 0.0 {
            cover *= 1.0 - 0.6 * rutted;
        } else {
            rutted = max(rutted, smoothstep(0.1, 0.6, inside));
        }
        let ruts = ruts_at(dirt, at, away, step_x, step_y, near);
        // Broad patches of damp and dry earth stop a long path being one color.
        let damp = noise(at / 6.0 + 41.0) * 0.6 + noise(at / 0.8 + 5.0) * 0.4;
        var earth = dirt_color * dirt.tint_and_reach.rgb * (DAMP_EARTH + DRY_EARTH * ruts.dry) * (1.0 - damp * 0.13);
        var earth_rough = mix(0.8, dirt_pack.g, ruts.dry);

        // Dead leaves gather in the bites, against the turf.
        let drift = smoothstep(0.25, 0.5, noise(at / 1.1 + 57.0) + (litter_pack.b - 0.5) * 0.5)
            * (1.0 - smoothstep(0.08, 0.38, inside + (litter_pack.b - 0.5) * 0.25)) * near;
        earth = mix(earth, litter_color * 0.8, drift);

        // Turf stands over the path in a step, which has crumbled away in places. Its foot is in shade.
        let step_here = (1.0 - smoothstep(0.0, TURF_EDGE, abs(inside - TURF_EDGE * 0.5))) * firm;
        let foot = (1.0 - smoothstep(0.02, 0.11, inside)) * firm;
        earth *= 1.0 - 0.22 * foot;

        // Water lies level in the deepest stretches, and wets the mud just above it.
        let level = mix(-0.19, -0.066, smoothstep(0.1, 0.75, noise(ruts.place + 13.0)));
        let over = ruts.height - level + (dirt_pack.b - 0.5) * 0.012;
        let pool = (1.0 - smoothstep(-0.003, 0.004, over)) * near;
        let soaked = (1.0 - smoothstep(0.004, 0.03, over)) * near;
        earth *= 1.0 - 0.3 * soaked;
        earth_rough = mix(earth_rough, 0.45, soaked);

        color = mix(color, mix(earth, WATER, pool), cover);
        let bump = mix(dirt_bump * MUD_BUMPS, litter_bump, drift);
        let slope = ruts.lean - across * step_here * TURF_STEP / TURF_EDGE;
        lean = mix(lean, (bump + vec2(slope.x, -slope.y)) * (1.0 - pool), cover);
        shade = mix(shade, mix(mix(dirt_pack.r, litter_pack.r, drift) * ruts.shade * (1.0 - 0.3 * foot), 1.0, pool), cover);
        rough = mix(rough, mix(earth_rough, 0.08, pool), cover);
        wet = mix(wet, pool, cover);
        grassy *= 1.0 - cover;
        hidden = mix(hidden, ruts.hidden, cover);
    }

    pbr_input.material.base_color = vec4(color, 1.0);
    pbr_input.material.perceptual_roughness = rough;
    pbr_input.material.reflectance = mix(pbr_input.material.reflectance, vec3(0.5), wet);
    // This falls before the surface turns glossy, or a puddle's damp rim would mirror the open sky.
    let mirrors = mix(shade, POOL_MIRRORS, smoothstep(0.0, 0.12, wet));
    pbr_input.specular_occlusion = min(pbr_input.specular_occlusion, mirrors);
    // Bounced light has no direction, so water would shine with it all over, and it's held back the same way.
    // Only the turf's share of the ground takes the tint of shaded grass, as the blades over it do.
    // Grass takes less of the occlusion, as `lawn.wesl` says.
    let open = mix(pbr_input.diffuse_occlusion, vec3(1.0), grassy * (1.0 - lawn::OCCLUDED));
    pbr_input.diffuse_occlusion = min(open, vec3(mirrors)) * mix(vec3(1.0), lawn::SHADE, grassy);
    // The maps lie flat on the land, with their tops to the north.
    let flat = 1.0 - smoothstep(0.03, 0.3, pixel);
    pbr_input.N = normalize(pbr_input.N + vec3(lean.x, 0.0, -lean.y) * flat + lawn::tip(at, away_from_view) * grassy);
    // Turning a surface side-on to the sun takes the sun off it, and leaves it the light of the sky.
    let sun = lights.directional_lights[0].direction_to_light;
    pbr_input.N = normalize(pbr_input.N - sun * max(dot(pbr_input.N, sun), 0.0) * hidden * flat);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
