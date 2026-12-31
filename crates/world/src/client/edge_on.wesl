// Hides leaves that are seen from the side. Leaves are painted on flat sheets, and a sheet seen edge-on is a long
// spike instead of a leaf.

import bevy_pbr::render::mesh_view_bindings::view;

/// How squarely a sheet has to face the camera before it starts to show, and before all of it does.
const SHOWS_FROM: f32 = 0.24;
const SHOWS_FULLY: f32 = 0.34;

fn is_edge_on(world_position: vec3<f32>, pixel: vec2<f32>) -> bool {
    let face = normalize(cross(dpdx(world_position), dpdy(world_position)));
    // The sun's view is flat, and a sheet still casts its shadow there.
    if view.clip_from_view[3].w == 1.0 {
        return false;
    }
    let facing = abs(dot(face, normalize(view.world_position.xyz - world_position)));
    let speckle = fract(52.9829189 * fract(dot(floor(pixel), vec2(0.06711056, 0.00583715))));
    return facing < mix(SHOWS_FROM, SHOWS_FULLY, speckle);
}
