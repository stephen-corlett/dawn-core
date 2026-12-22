// A painted sky. Its horizon is the color of the air, so whatever the air hides melts into it.

import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::{globals, view},
};

struct Sky {
    horizon: vec4<f32>,
    zenith: vec4<f32>,
    cloud_light: vec4<f32>,
    cloud_shade: vec4<f32>,
    glow: vec4<f32>,
    // Towards the sun, then how much of the sky is cloud.
    sun_and_cover: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> sky: Sky;

fn random(cell: vec2<f32>) -> f32 {
    let whole = vec2<u32>(vec2<i32>(cell));
    var state = whole.x * 1664525u + whole.y * 1013904223u;
    state = (state ^ (state >> 16u)) * 2246822519u;
    state = (state ^ (state >> 13u)) * 3266489917u;
    return f32(state ^ (state >> 16u)) / 4294967295.0;
}

fn noise(at: vec2<f32>) -> f32 {
    let cell = floor(at);
    let within = at - cell;
    let blend = within * within * within * (within * (within * 6.0 - 15.0) + 10.0);
    let near = mix(random(cell), random(cell + vec2(1.0, 0.0)), blend.x);
    let far = mix(random(cell + vec2(0.0, 1.0)), random(cell + vec2(1.0, 1.0)), blend.x);
    return mix(near, far, blend.y);
}

fn billows(start: vec2<f32>) -> f32 {
    var at = start;
    var total = 0.0;
    var weight = 0.5;
    for (var i = 0; i < 5; i++) {
        total += noise(at) * weight;
        at = mat2x2<f32>(1.6, 1.2, -1.2, 1.6) * at + 17.0;
        weight *= 0.5;
    }
    return total;
}

fn cloud(at: vec2<f32>) -> f32 {
    let warp = vec2(billows(at * 0.7), billows(at * 0.7 + 9.0)) - 0.5;
    return billows(at + warp * 1.3);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ray = normalize(in.world_position.xyz - view.world_position);
    let up = max(ray.y, 0.0);
    let towards_sun = max(dot(ray, sky.sun_and_cover.xyz), 0.0);

    var color = mix(sky.horizon.rgb, sky.zenith.rgb, 1.0 - exp(-up * 4.2));
    let glow = pow(towards_sun, 6.0) * 0.45 + pow(towards_sun, 48.0) * 0.7;
    color += sky.glow.rgb * glow * exp(-up * 1.5);

    // Clouds lie on a flat layer, so they bunch up and slide away towards the horizon.
    let layer = ray.xz / (up + 0.16) * 1.35 + vec2(globals.time * 0.004, globals.time * 0.0022);
    let bare = 1.0 - sky.sun_and_cover.w;
    let thick = cloud(layer);
    let cover = smoothstep(bare, bare + 0.22, thick);
    // A cloud is bright on the side facing the sun.
    let sunward = cloud(layer + normalize(sky.sun_and_cover.xz) * 0.22);
    let lit = clamp(0.55 + (thick - sunward) * 3.2 - (thick - bare) * 0.9, 0.0, 1.0);
    var cloud_color = mix(sky.cloud_shade.rgb, sky.cloud_light.rgb, lit);
    cloud_color += sky.glow.rgb * pow(towards_sun, 10.0) * 0.5 * (1.0 - cover * 0.6);
    color = mix(color, cloud_color, cover * 0.9 * smoothstep(0.02, 0.24, up));
    return vec4(color, 1.0);
}
