// Where each point of a plant's model is. `foliage.wesl` draws it and `foliage_prepass.wesl` draws its depth, motion
// and shadow, and both place it here, because any difference between the two shows as holes or flicker.

import world::client::wind;

// How far off a plant stops leaning, its sprays stop trembling, and nothing parts it, in meters.
const LEANS_TO: f32 = 200.0;
const TREMBLES_TO: f32 = 80.0;
const PARTS_TO: f32 = 60.0;

// `code` is the model's second set of texture coordinates, which `sprays.rs` fills. A plant that never went through
// there has 0 as the second number, and the first is the share of all movement that a point takes, which a cabbage
// uses to keep its head still. `frame` is 0 for now, and 1 for where the point was a frame ago.
fn place_plant(still: vec3<f32>, code: vec2<f32>, world_from_local: mat4x4<f32>, sway: f32, unmarked_still: bool, time: f32, frame: u32) -> vec3<f32> {
    let marked = code.y != 0.0;
    if !marked && unmarked_still {
        return still;
    }
    let root = world_from_local[3].xyz;
    let far = distance(root.xz, wind::eye(frame));
    if far >= LEANS_TO {
        return still;
    }
    let height = max(still.y - root.y, 0.0);
    var tall = max(height, 0.1);
    var gate = code.x;
    if marked {
        tall = floor(abs(code.y)) * 0.1 * length(world_from_local[1].xyz);
        gate = 1.0;
    }
    let pace = wind::pace(tall);
    let blowing = wind::wind_at(root.xz, pace, time);

    // The whole plant leans as one, more toward its top, so that leaves and wood stay together.
    let reach = wind::lean(tall) * sway * gate * (1.0 - smoothstep(LEANS_TO * 0.75, LEANS_TO, far));
    let bent = reach * pow(clamp(height / tall, 0.0, 1.2), 1.8) * blowing.bend;
    var at = still + vec3(wind::ALONG.x, 0.0, wind::ALONG.y) * bent;

    // Each spray trembles on its own, its joined end still.
    if marked && code.x != 0.0 && far < TREMBLES_TO {
        let spray = u32(round(fract(abs(code.y)) * 1000.0));
        let fades = 1.0 - smoothstep(TREMBLES_TO * 0.75, TREMBLES_TO, far);
        let reach = wind::flutter() * sway * min(sqrt(tall / 8.0), 1.0) * blowing.gust * fades;
        at += wind::tremble(spray, root, time) * reach * code.x;
    }

    // Low plants give way to whatever walks through them. Those with wood only give at the free ends of their sprays.
    let woody = code.y < 0.0;
    let loose = select(1.0, code.x, woody) * gate * (1.0 - smoothstep(1.0, 1.6, height)) * (1.0 - smoothstep(4.0, 5.0, tall));
    if loose > 0.0 && far < PARTS_TO {
        let push = wind::parted(at, frame) * wind::part_push() * loose * smoothstep(0.02, 0.6, height);
        let by = length(push);
        if by > 0.0001 {
            // It turns about its root, so that nothing on it grows longer.
            let out = at - root;
            let bowed = out + vec3(push.x, -0.5 * by, push.y);
            at = root + bowed * (length(out) / max(length(bowed), 0.0001));
        }
    }
    return at;
}
