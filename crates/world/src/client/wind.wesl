// One breeze for everything that grows, so grass and leaves lean together as a gust passes.

// How far something is pushed, along the ground, at a point in the world.
fn push(at: vec3<f32>, time: f32) -> vec2<f32> {
    let along = vec2<f32>(0.83, 0.56);
    let travel = dot(at.xz, along);
    // Gusts are broad and slow. The flutter on top is quick and small.
    let gust = 0.55 + 0.45 * sin(travel * 0.09 - time * 1.1 + sin(at.x * 0.031 + at.z * 0.047) * 2.0);
    let flutter = sin(travel * 1.7 - time * 3.7 + at.y * 1.3) * 0.35
        + sin(dot(at.zx, along) * 2.9 + time * 5.3) * 0.15;
    return along * gust * (0.65 + flutter);
}

// Where a point on a plant ends up. The higher it is above its root, the farther it goes, and a
// trunk's height is enough to hide that the trunk itself stands still.
fn sway(at: vec3<f32>, root: vec3<f32>, reach: f32, time: f32) -> vec3<f32> {
    let rise = max(at.y - root.y, 0.0);
    let bend = push(at, time) * min(rise * 0.09, 0.3) * reach;
    return at + vec3(bend.x, 0.0, bend.y);
}
