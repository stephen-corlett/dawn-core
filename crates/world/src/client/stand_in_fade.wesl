// How far a merged tree has faded in. The levels match Bevy's own for a model that has a
// `VisibilityRange`, so that each pixel shows either this tree or the nearer model of it.

import bevy_pbr::render::mesh_view_bindings::view;

// The root is where the tree stands from its block's own middle, and `fade` is how far off it
// starts to appear, then how far off it's all there. Levels run from -16, unseen, to 0.
fn dither(block: vec3<f32>, root: vec2<f32>, height: f32, fade: vec2<f32>) -> i32 {
    let at = block + vec3(root.x, height, root.y);
    let away = distance(view.lod_view_world_position.xyz, at);
    let level = i32(round((away - fade.x) / (fade.y - fade.x) * 16.0));
    return clamp(level, 0, 16) - 16;
}
