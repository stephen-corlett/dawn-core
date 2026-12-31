// Lets spots of sun through a tree's crown. A crown is modeled with enough leaves to look full, and that many cast one solid
// shadow, so the sun's view leaves some out. The trunk and branches still cast all of theirs.

/// Leaves lower than this above a plant's root keep their whole shadow, so ferns and bushes do.
const LOWEST: f32 = 2.5;

/// How wide each layer of the gaps is, in meters.
const CLUSTER: f32 = 2.0;
const GAP: f32 = 0.4;
const LEAF: f32 = 0.16;
/// Scraps of leaf along a gap's edge. They're too small for the shadow map to keep, so the edge turns soft.
const SCRAP: f32 = 0.05;
/// How far from the trunk, towards the sun, a crown's outside starts, in meters.
const SUNNY: f32 = 2.0;

fn chance(at: vec2<f32>, salt: f32) -> f32 {
    let p = fract(vec3(at.xyx) * 0.1031 + salt * 0.137);
    let q = p + dot(p, p.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

/// Smooth noise from 0 to 1, with bumps about as wide as one unit.
fn bumps(at: vec2<f32>, salt: f32) -> f32 {
    let square = floor(at);
    let part = at - square;
    let ease = part * part * (3.0 - 2.0 * part);
    let near = mix(chance(square, salt), chance(square + vec2(1.0, 0.0), salt), ease.x);
    let far = mix(chance(square + vec2(0.0, 1.0), salt), chance(square + vec2(1.0, 1.0), salt), ease.x);
    return mix(near, far, ease.y);
}

/// Whether the sun's view leaves this leaf out. A gap goes all the way through the crown, because it's placed as the sun
/// sees it. `root` is where the tree stands, and `share` is how much of the crown is open.
fn is_gap(at: vec3<f32>, root: vec3<f32>, to_sun: vec3<f32>, share: f32) -> bool {
    if share <= 0.0 || at.y - root.y < LOWEST {
        return false;
    }
    let tree = floor(chance(floor(root.xz * 4.0), 1.0) * 61.0);
    let across = normalize(cross(vec3(0.0, 1.0, 0.0), to_sun));
    let seen = vec2(dot(at, across), dot(at, cross(to_sun, across)));
    // Clusters of gaps, then the gaps, then the leaves round their edges. Each layer is turned, so none line up.
    let clusters = bumps(vec2(0.86 * seen.x - 0.5 * seen.y, 0.5 * seen.x + 0.86 * seen.y) / CLUSTER, tree);
    let gaps = bumps(vec2(0.54 * seen.x + 0.84 * seen.y, -0.84 * seen.x + 0.54 * seen.y) / GAP, tree + 7.0);
    let leaves = bumps(seen / LEAF, tree + 13.0);
    let scraps = chance(floor(seen / SCRAP), tree + 19.0) - 0.5;
    // Measured from the noise, so that `share` is close to the part of the crown that's open, up to about 0.4.
    return clusters * 0.22 + gaps * 0.45 + leaves * 0.33 + scraps * 0.16 > 0.71 - 0.45 * share;
}

/// How much sun a leaf gets, from 0 to 1. Gaps are for the ground. Past the trunk, a leaf in its own tree's gap would be
/// shaded by the leaves in front of it, so it still is.
fn sun_on_leaf(at: vec3<f32>, root: vec3<f32>, to_sun: vec3<f32>, share: f32) -> f32 {
    let sunward = dot(at.xz - root.xz, normalize(to_sun.xz));
    if sunward > SUNNY || !is_gap(at, root, to_sun, share) {
        return 1.0;
    }
    return smoothstep(-SUNNY, SUNNY, sunward);
}
