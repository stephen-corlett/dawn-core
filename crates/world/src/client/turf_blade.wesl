// Where each blade of turf is, and which way it faces. `turf.wesl` draws blades and `turf_prepass.wesl` draws their depth
// and motion, and both place them here, because any difference between the two shows as holes or flicker.

import world::client::{lawn, wind};

// How far apart the edges of a blade face.
const FOLD: f32 = 0.22;

struct Turf {
    // How far off every blade is there, and how far off none are left.
    full_to: f32,
    reach: f32,
    // How fast they thin out between, and the most a blade widens to cover for the rest.
    thinning: f32,
    widest: f32,
    sway: f32,
}

// One vertex of a blade, as it's drawn.
struct Placed {
    at: vec3<f32>,
    normal: vec3<f32>,
    // How far off it is along the ground, and where it was before it moved.
    far: f32,
    place: vec2<f32>,
}

// `still` is where the mesh has the vertex. The first pair says how far up its blade it is, and how far off the blade
// goes. The second is how high it stands above its root, and how far to the side.
fn place_blade(still: vec3<f32>, normal: vec3<f32>, uv: vec2<f32>, uv_b: vec2<f32>, turf: Turf, eye: vec2<f32>, time: f32, frame: u32) -> Placed {
    var at = still;
    let up = uv.x;
    let goes_at = uv.y;
    let rise = uv_b.x;
    let aside = uv_b.y;
    let far = distance(at.xz, eye);
    let place = at.xz;
    // Each blade sinks away at its own distance, and the ones left widen to cover for it.
    let left = 1.0 - smoothstep(goes_at * 0.8, goes_at, far);
    let cover = pow(max(far / turf.full_to, 1.0), turf.thinning * 0.75);
    at.y -= rise * (1.0 - left);
    // A blade's side is square to the way it faces.
    let facing = normalize(normal.xz);
    let side = vec2(facing.y, -facing.x) * aside * (min(cover, turf.widest) * left - 1.0);
    at.x += side.x;
    at.z += side.y;
    // The wind bends a blade more toward its tip, a tall one farther than a short one, and it trembles on its own.
    let stands = rise * left;
    let windy = 1.0 - smoothstep(40.0, 60.0, far);
    if up > 0.0 && windy > 0.0 {
        let tall = rise / max(up, 0.1);
        let blowing = wind::wind_at(place, wind::pace(tall), time);
        let reach = turf.sway * clamp(tall * 0.55, 0.08, 0.5) * up * up * left * windy;
        let shaking = wind::tremble(bitcast<u32>(goes_at), vec3(0.0), time).xz * blowing.gust * 0.15;
        let bend = (wind::ALONG * blowing.bend + shaking) * reach;
        at.x += bend.x;
        at.z += bend.y;
        at.y -= dot(bend, bend) * 0.5;
    }
    // It leans away from whatever walks through, without growing any longer.
    if up > 0.0 && far < 60.0 {
        let push = wind::parted(at, frame) * min(wind::part_push(), stands * 0.9) * up;
        at.x += push.x;
        at.z += push.y;
        at.y -= stands - sqrt(max(stands * stands - dot(push, push), 0.0));
    }

    // Far blades take light as the ground does, so the last of them don't stand out from it.
    let upright = smoothstep(turf.full_to * 0.3, turf.full_to * 1.6, far);
    // Its two edges face a little apart, so that it looks folded down the middle.
    let apart = vec3(facing.y, 0.0, -facing.x) * sign(aside) * FOLD * (1.0 - upright);
    let lit = normalize(mix(normal, vec3(0.0, 1.0, 0.0), upright) + apart + lawn::tip(place, far));
    return Placed(at, lit, far, place);
}
