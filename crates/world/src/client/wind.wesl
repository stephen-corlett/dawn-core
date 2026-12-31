// One wind for everything that grows. Gusts cross the land one after another, with lulls between. A gust bends a plant,
// which swings back past upright as the gust dies, and settles. Tall plants swing slowly and small ones quickly. It's
// all worked out from the time and the place alone, so last frame's can be worked out again for motion.

// What `stir.rs` writes each frame: where the camera is, the tuning, and where something is walking.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<storage, read> stir: array<vec4<f32>>;

const ALONG: vec2<f32> = vec2<f32>(0.829, 0.559);
const ACROSS: vec2<f32> = vec2<f32>(-0.559, 0.829);
const TAU: f32 = 6.2831853;
// The clock starts over after this many seconds, and the wind has to come round with it.
const CLOCK: f32 = 3600.0;
// How long a gust takes to build, and the shortest it takes to die.
const BUILDS: f32 = 0.6;
const DIES: f32 = 0.4;
// How fast a swing dies away, where 1 wouldn't swing at all.
const DAMPING: f32 = 0.18;
// How hard the air still stirs in a lull, against 1 for a strong gust.
const LULL: f32 = 0.04;
// These match `stir.rs`.
const HEADER: u32 = 3u;
const POINTS: u32 = 12u;
const WALKERS: u32 = 12u;

fn eye(frame: u32) -> vec2<f32> {
    return select(stir[0].xy, stir[0].zw, frame != 0u);
}

// How far the top of a plant this tall leans in a gust. Small ones barely stir.
fn lean(tall: f32) -> f32 {
    return stir[1].x * pow(tall, 0.7) * smoothstep(0.05, 0.6, tall);
}

fn flutter() -> f32 {
    return stir[1].y;
}

fn part_push() -> f32 {
    return stir[1].w;
}

// How many times a second a plant this tall swings.
fn pace(tall: f32) -> f32 {
    return clamp(1.1 * pow(max(tall, 0.05), -0.45), 0.3, 2.2);
}

// A number from 0 to 1 that's the same every time for the same one.
fn chance(n: u32) -> f32 {
    let state = n * 747796405u + 2891336453u;
    let word = ((state >> ((state >> 28u) + 4u)) ^ state) * 277803737u;
    return f32((word >> 22u) ^ word) / 4294967295.0;
}

struct Gust {
    // How long since it got here, how long it holds, and how hard it blows. `n` tells it from the others.
    age: f32,
    hold: f32,
    strength: f32,
    fade: f32,
    n: f32,
}

// The gust that started in this stretch of time, as it is at a place.
fn gust(stretch: i32, at: vec2<f32>, time: f32) -> Gust {
    let count = max(i32(round(CLOCK / stir[2].x)), 1);
    let every = CLOCK / f32(count);
    // Its front is uneven, and takes a while to cross the land.
    let due = time - dot(at, ALONG) / stir[2].y - 0.7 * sin(dot(at, ACROSS) * 0.045 + 1.3);
    let own = i32(floor(due / every)) + stretch;
    let n = u32(((own % count) + count) % count);
    let age = due - f32(own) * every - 2.5 * chance(n * 4u);
    let hold = 1.2 + 2.3 * chance(n * 4u + 1u);
    var strength = 0.55 + 0.45 * chance(n * 4u + 3u);
    // Now and then one hardly blows at all, which makes a long lull.
    if chance(n * 4u + 2u) < 0.2 {
        strength = 0.2;
    }
    strength *= 0.8 + 0.2 * sin(dot(at, ACROSS) * 0.05 + f32(n) * 2.4);
    // It's forgotten before the gust after next comes, so it has to have faded out by then.
    let fade = 1.0 - smoothstep(every * 1.25, every * 1.5, age);
    return Gust(age, hold, strength, fade, f32(n));
}

// How far a swinging thing has followed a push that has grown steadily since `t` was 0.
fn swung(t: f32, pace: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    let w = TAU * pace;
    let wd = w * sqrt(1.0 - DAMPING * DAMPING);
    let lag = 2.0 * DAMPING / w;
    return t - lag + exp(-DAMPING * w * t) * (lag * cos(wd * t) + (2.0 * DAMPING * DAMPING - 1.0) / wd * sin(wd * t));
}

// The same for a push that grows from nothing to 1 over `over` seconds, then stays.
fn followed(t: f32, over: f32, pace: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    // Long after, it has stopped swinging.
    if (t - over) * DAMPING * TAU * pace > 5.0 {
        return 1.0;
    }
    return (swung(t, pace) - swung(t - over, pace)) / over;
}

struct Wind {
    // How far a plant is bent, where 1 is by a strong steady gust, and less than 0 is past upright.
    bend: f32,
    // How hard the air is stirring there, which is what makes leaves tremble.
    gust: f32,
}

fn wind_at(at: vec2<f32>, pace: f32, time: f32) -> Wind {
    var bend = 0.0;
    var blowing = LULL;
    let dies = max(0.45 / pace, DIES);
    for (var stretch = -1; stretch <= 0; stretch++) {
        let g = gust(stretch, at, time);
        if g.age <= 0.0 || g.fade <= 0.0 {
            continue;
        }
        let holding = smoothstep(0.0, BUILDS, g.age) * (1.0 - smoothstep(g.hold, g.hold + dies, g.age));
        // It doesn't hold evenly.
        let unevenly = holding * (0.18 * sin(g.age * 2.1 + g.n) + 0.1 * sin(g.age * 5.3 + 2.0 * g.n));
        let swing = followed(g.age, BUILDS, pace) - followed(g.age - g.hold, dies, pace);
        bend += (swing + unevenly) * g.strength * g.fade;
        blowing += holding * g.strength;
    }
    return Wind(bend, blowing);
}

// A slow, smooth lean for smoke, which has no spring in it.
fn drift(at: vec2<f32>, time: f32) -> vec2<f32> {
    var strength = 0.45;
    for (var stretch = -1; stretch <= 0; stretch++) {
        let g = gust(stretch, at, time);
        strength += 0.55 * g.strength * g.fade * smoothstep(0.0, 4.0, g.age) * (1.0 - smoothstep(g.hold, g.hold + 5.0, g.age));
    }
    return ALONG * strength;
}

// How the free end of one spray or blade moves, for a reach of 1. Each has its own quickness and its own moment, mostly
// blown downwind, with a little across and up and down.
fn tremble(own: u32, root: vec3<f32>, time: f32) -> vec3<f32> {
    let n = own * 7919u + (bitcast<u32>(root.x) ^ (bitcast<u32>(root.z) * 31u));
    // Whole swings in the clock's round, so that nothing jumps when it starts over.
    let swings = floor((1.8 + 1.8 * chance(n)) * CLOCK);
    let turn = TAU * fract(swings / CLOCK * time) + TAU * chance(n + 1u);
    let downwind = 0.45 + 0.55 * sin(turn) + 0.2 * sin(2.0 * turn + 1.7);
    let across = 0.3 * sin(turn + 2.1);
    let flat = ALONG * downwind + ACROSS * across;
    return vec3(flat.x, 0.4 * sin(turn + 1.1), flat.y);
}

// Which way along the ground, and how hard, whatever is walking nearby pushes a point aside, up to 1 at its feet.
// Less than 0 is the swing back past upright, after it has gone.
fn parted(at: vec3<f32>, frame: u32) -> vec2<f32> {
    let count = min(u32(select(stir[2].z, stir[2].w, frame != 0u)), WALKERS);
    let first = HEADER + select(0u, WALKERS * (POINTS + 1u), frame != 0u);
    var toward = vec2(0.0);
    var total = 0.0;
    var most = 0.0;
    for (var walker = 0u; walker < count; walker++) {
        let header = first + walker * (POINTS + 1u);
        let head = stir[header];
        if distance(at.xz, head.xy) >= head.z {
            continue;
        }
        let points = u32(head.w);
        // Between each point and the next, so that a runner's way has no gaps.
        for (var i = 0u; i < max(points, 2u) - 1u; i++) {
            let a = stir[header + 1u + i];
            let b = stir[header + 1u + min(i + 1u, points - 1u)];
            let way = b.xz - a.xz;
            let along = clamp(dot(at.xz - a.xz, way) / max(dot(way, way), 0.0001), 0.0, 1.0);
            let near = mix(a, b, along);
            let away = at.xz - near.xz;
            let far = length(away);
            let above = at.y - near.y;
            let push = near.w * (1.0 - smoothstep(0.2, stir[1].z, far)) * (1.0 - smoothstep(1.2, 1.9, above)) * smoothstep(-1.0, -0.4, above);
            toward += away / max(far, 0.25) * push * abs(push);
            total += push * push;
            most = max(most, abs(push));
        }
    }
    if total <= 0.000001 {
        return vec2(0.0);
    }
    return toward / total * most;
}
