// What changes from place to place on a lawn: its color, and which way the land under it tips. The ground and the blades on it
// both read this, so they always agree.

// How big patches of lush and pale grass are, and the smaller ones inside them, in meters.
const PATCH: f32 = 4.6;
const SPOT: f32 = 1.3;
// What the lushest and palest grass is, as shares of its usual color. Lush grass is deeper and greener, and pale is dry.
const LUSH: vec3<f32> = vec3(0.58, 0.76, 0.56);
const PALE: vec3<f32> = vec3(1.20, 1.16, 0.98);
// What grass does to the light of the sky and the bounce, which is nearly all that shaded grass has. Left alone, it leans
// emerald and its feet go near black, so it takes more red and green of that light, which lifts it and turns it a little
// yellow. Blue stays as it was: raising it too greys the grass, and its richness is worth keeping. The sun isn't changed.
const SHADE: vec3<f32> = vec3(1.22, 1.10, 1.0);
// How much of the screen's ambient occlusion grass takes, from 0 to 1. Blades are in the depth it reads, to give them
// motion, and it takes each for a solid thing, so taking all of it darkens the whole lawn.
const OCCLUDED: f32 = 0.45;
// How wide the land's bumps are, in meters, and how steep. A low sun shows even gentle ones.
const HUMP: f32 = 3.1;
const HUMP_SLOPE: f32 = 0.3;
const BUMP: f32 = 0.85;
const BUMP_SLOPE: f32 = 0.16;
// How far off the small patches and bumps fade out, and then the land's bumps, in meters. Past there they're smaller than a
// pixel, and would crawl as the camera moves.
const SMALL_FADES: vec2<f32> = vec2(20.0, 45.0);
const HUMPS_FADE: vec2<f32> = vec2(50.0, 110.0);

fn random(cell: vec2<f32>) -> f32 {
    let whole = vec2<u32>(vec2<i32>(cell));
    var state = whole.x * 1664525u + whole.y * 1013904223u;
    state = (state ^ (state >> 16u)) * 2246822519u;
    state = (state ^ (state >> 13u)) * 3266489917u;
    return f32(state ^ (state >> 16u)) / 4294967295.0;
}

// Smooth noise from -1 to 1, that changes over about one unit.
fn noise(at: vec2<f32>) -> f32 {
    return bumps(at).z;
}

// The same noise, with how fast it climbs each way in front of it.
fn bumps(at: vec2<f32>) -> vec3<f32> {
    let cell = floor(at);
    let within = at - cell;
    let blend = within * within * (3.0 - 2.0 * within);
    let climb = 6.0 * within * (1.0 - within);
    let a = random(cell);
    let b = random(cell + vec2(1.0, 0.0));
    let c = random(cell + vec2(0.0, 1.0));
    let d = random(cell + vec2(1.0, 1.0));
    let twist = a - b - c + d;
    let height = a + (b - a) * blend.x + (c - a) * blend.y + twist * blend.x * blend.y;
    return vec3(climb * (vec2(b - a, c - a) + twist * blend.yx), height) * vec3(2.0, 2.0, 2.0) - vec3(0.0, 0.0, 1.0);
}

// Turns a pattern, so that its rows never line up with a view and show as bands.
fn turned(at: vec2<f32>) -> vec2<f32> {
    return vec2(at.x * 0.83 + at.y * 0.56, at.y * 0.83 - at.x * 0.56);
}

// The color of the grass at a point this far from the camera, as a share of its usual color.
fn tint(at: vec2<f32>, far: f32) -> vec3<f32> {
    let here = turned(at);
    let small = 0.4 * (1.0 - smoothstep(SMALL_FADES.x, SMALL_FADES.y, far));
    let dry = clamp((noise(here / PATCH + 3.0) * 0.6 + noise(here.yx / SPOT + 17.0) * small) * 1.7, -1.0, 1.0);
    return select(mix(vec3(1.0), LUSH, -dry), mix(vec3(1.0), PALE, dry), dry > 0.0);
}

// What to add to a direction that points up, to tip it the way the land does.
fn tip(at: vec2<f32>, far: f32) -> vec3<f32> {
    let here = turned(at);
    let humps = HUMP_SLOPE * (1.0 - smoothstep(HUMPS_FADE.x, HUMPS_FADE.y, far));
    let small = BUMP_SLOPE * (1.0 - smoothstep(SMALL_FADES.x, SMALL_FADES.y, far));
    let climb = bumps(here / HUMP + 41.0).xy * humps + bumps(here / BUMP + 87.0).xy * small;
    // This turns the slope back the way the pattern was turned.
    return -vec3(climb.x * 0.83 - climb.y * 0.56, 0.0, climb.x * 0.56 + climb.y * 0.83);
}
