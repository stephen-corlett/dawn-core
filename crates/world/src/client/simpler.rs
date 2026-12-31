//! Makes the version of a model that's drawn from farther off. It's cut down from the real one, so
//! it keeps its outline, clumps, gaps, and colors, and one can fade into the other without the change
//! showing.

use bevy::asset::RenderAssetUsages;
use bevy::math::{DMat4, DVec3};
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use std::cmp::Reverse;
use std::collections::{BTreeSet, BinaryHeap, HashMap, HashSet};

/// A model in at least this many loose pieces, each this small, is leaves or blades of grass.
const LEAST_PIECES: usize = 12;
const LARGEST_PIECE: usize = 40;
/// Pieces that are more than this share of the model's size, such as a pine's branches, are its
/// outline. Leaving any out would show.
const OUTLINE_SHARE: f32 = 0.12;
/// A small plant keeps one in this many pieces, each grown until it covers what the others did.
const PIECES_PER_KEPT: usize = 4;
/// Leaves that stand this tall are a tree's or a tall bush's. Their clumps and gaps can be read, so
/// leaving sprays out would change the crown's shape. Every spray stays, as one triangle.
const TREE_HEIGHT: f32 = 3.0;
/// The corners of that triangle, across and down the patch of texture that the spray is painted on.
/// The patch runs from 0 to 1 each way. The triangle reaches past it to cover what the whole spray
/// did, and what's past it is more leaves on the same sheet.
const SPRAY: [Vec2; 3] = [
    Vec2::new(0.5, -0.2),
    Vec2::new(1.3, 0.88),
    Vec2::new(-0.3, 0.88),
];
/// Anything solid that stands as tall as a tree is its wood. Rounding that to a grid would move its
/// limbs out of the leaves, so it loses points one at a time instead, until this share of its
/// triangles is left, or this many.
const WOOD_SHARE: f32 = 0.3;
const WOOD_TRIANGLES: usize = 1_000;
/// No triangle of it may turn farther than this, as the cosine of the angle.
const LEAST_TURN: f64 = 0.2;
/// Any other solid is rounded to a coarser and coarser grid until this share of its triangles is left,
/// or this few. The grid starts with this many steps along its longest side, and never has fewer than
/// the least.
const SOLID_SHARE: f32 = 0.12;
const SOLID_TRIANGLES: usize = 100;
const FINEST_STEPS: f32 = 56.0;
const LEAST_STEPS: f32 = 14.0;

/// The parts of a mesh that a model needs. Anything else it has is left out.
struct Parts {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Option<Vec<[f32; 2]>>,
    tangents: Option<Vec<[f32; 4]>>,
    colors: Option<Vec<[f32; 4]>>,
    /// How the wind moves each point, as `sprays.rs` marks it.
    codes: Option<Vec<[f32; 2]>>,
    triangles: Vec<[usize; 3]>,
}

impl Parts {
    fn of(mesh: &Mesh) -> Option<Self> {
        let vectors = |attribute| match mesh.attribute(attribute)? {
            VertexAttributeValues::Float32x3(all) => {
                Some(all.iter().copied().map(Vec3::from).collect::<Vec<_>>())
            }
            _ => None,
        };
        let fours = |attribute| match mesh.attribute(attribute)? {
            VertexAttributeValues::Float32x4(all) => Some(all.clone()),
            _ => None,
        };
        let indices: Vec<usize> = mesh.indices()?.iter().collect();
        Some(Self {
            positions: vectors(Mesh::ATTRIBUTE_POSITION)?,
            normals: vectors(Mesh::ATTRIBUTE_NORMAL)?,
            uvs: match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs.clone()),
                _ => None,
            },
            tangents: fours(Mesh::ATTRIBUTE_TANGENT),
            colors: fours(Mesh::ATTRIBUTE_COLOR),
            codes: match mesh.attribute(Mesh::ATTRIBUTE_UV_1) {
                Some(VertexAttributeValues::Float32x2(codes)) => Some(codes.clone()),
                _ => None,
            },
            triangles: indices.as_chunks::<3>().0.to_vec(),
        })
    }
}

/// A mesh with far fewer triangles, or nothing if this one can't be cut down without it showing.
pub(super) fn simpler(mesh: &Mesh) -> Option<Mesh> {
    let parts = Parts::of(mesh)?;
    let pieces = loose_pieces(&parts.positions, &parts.triangles);
    let leafy =
        pieces.len() >= LEAST_PIECES && parts.triangles.len() <= pieces.len() * LARGEST_PIECE;
    let heights = parts.positions.iter().map(|at| at.y);
    let (low, high) = heights.fold((f32::MAX, f32::MIN), |(low, high), y| {
        (low.min(y), high.max(y))
    });
    let tall = high - low >= TREE_HEIGHT;
    if !leafy {
        let wood = tall.then(|| whittled(&parts)).flatten();
        return Some(wood.unwrap_or_else(|| rounded(&parts)));
    }
    let across = |piece: &Vec<[usize; 3]>| {
        size_of(
            piece
                .iter()
                .flatten()
                .map(|&corner| parts.positions[corner]),
        )
    };
    let typical = pieces.iter().map(across).sum::<f32>() / pieces.len() as f32;
    let outlines = typical > OUTLINE_SHARE * size_of(parts.positions.iter().copied());
    (!outlines).then(|| match &parts.uvs {
        Some(uvs) if tall => sprayed(&parts, uvs, &pieces),
        _ => thinned(&parts, &pieces),
    })
}

/// The longest side of the box that some points fit in.
fn size_of(points: impl Iterator<Item = Vec3>) -> f32 {
    let around = points.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| {
        (low.min(at), high.max(at))
    });
    (around.1 - around.0).max_element()
}

/// Which spot each point is at, and how many spots there are. Models split a point where its
/// normal or texture changes.
fn welded(positions: &[Vec3]) -> (Vec<usize>, usize) {
    let mut spots: HashMap<IVec3, usize> = HashMap::new();
    let spot_of = positions
        .iter()
        .map(|at| {
            let next = spots.len();
            *spots
                .entry((at * 1_000.0).round().as_ivec3())
                .or_insert(next)
        })
        .collect();
    (spot_of, spots.len())
}

/// The triangles of each piece that touches no other. Points are joined by where they are.
pub(super) fn loose_pieces(positions: &[Vec3], triangles: &[[usize; 3]]) -> Vec<Vec<[usize; 3]>> {
    let (spot_of, spots) = welded(positions);
    let mut joined: Vec<usize> = (0..spots).collect();
    fn root(joined: &mut [usize], mut spot: usize) -> usize {
        while joined[spot] != spot {
            joined[spot] = joined[joined[spot]];
            spot = joined[spot];
        }
        spot
    }
    for [a, b, c] in triangles {
        let first = root(&mut joined, spot_of[*a]);
        for other in [b, c] {
            let other = root(&mut joined, spot_of[*other]);
            joined[other] = first;
        }
    }
    let mut order: HashMap<usize, usize> = HashMap::new();
    let mut pieces: Vec<Vec<[usize; 3]>> = Vec::new();
    for triangle in triangles {
        let piece = root(&mut joined, spot_of[triangle[0]]);
        let place = *order.entry(piece).or_insert(pieces.len());
        if place == pieces.len() {
            pieces.push(Vec::new());
        }
        pieces[place].push(*triangle);
    }
    pieces
}

/// Keeps a share of the pieces, each grown to cover the same area. A grown piece is moved in by as
/// much as it sticks out, because the fade shows wherever the two versions' outlines differ.
fn thinned(parts: &Parts, pieces: &[Vec<[usize; 3]>]) -> Mesh {
    let grown = (PIECES_PER_KEPT as f32).sqrt();
    let count = parts.positions.len() as f32;
    let heart = parts.positions.iter().copied().sum::<Vec3>() / count;
    let mut build = Build::default();
    for piece in pieces.iter().step_by(PIECES_PER_KEPT) {
        let corners = || {
            piece
                .iter()
                .flatten()
                .map(|&corner| parts.positions[corner])
        };
        let middle = corners().sum::<Vec3>() / (piece.len() * 3) as f32;
        let radius = corners().map(|at| at.distance(middle)).fold(0.0, f32::max);
        let moved = middle.move_towards(heart, radius * (grown - 1.0));
        let mut placed: HashMap<usize, u32> = HashMap::new();
        for &corner in piece.iter().flatten() {
            let index = *placed.entry(corner).or_insert_with(|| {
                let at = moved + (parts.positions[corner] - middle) * grown;
                build.point(at, parts.normals[corner], corner, parts)
            });
            build.indices.push(index);
        }
    }
    build.mesh()
}

/// Keeps every spray of leaves, each as one flat triangle where it was, with the same picture on it.
fn sprayed(parts: &Parts, uvs: &[[f32; 2]], pieces: &[Vec<[usize; 3]>]) -> Mesh {
    let mut build = Build::default();
    for piece in pieces {
        let corners: Vec<usize> = piece.iter().flatten().copied().collect();
        match patch(uvs, &corners) {
            Some(patch) => spray(&mut build, parts, uvs, &corners, patch),
            None => {
                for &corner in &corners {
                    let (at, normal) = (parts.positions[corner], parts.normals[corner]);
                    let index = build.point(at, normal, corner, parts);
                    build.indices.push(index);
                }
            }
        }
    }
    build.mesh()
}

/// The points at the corners of a piece's patch of texture: top left, top right, bottom right, and
/// bottom left. A piece without four of them isn't a sheet.
fn patch(uvs: &[[f32; 2]], corners: &[usize]) -> Option<[usize; 4]> {
    let at = |corner: usize| Vec2::from(uvs[corner]);
    let low = corners.iter().map(|&c| at(c)).reduce(Vec2::min)?;
    let high = corners.iter().map(|&c| at(c)).reduce(Vec2::max)?;
    let middle = (low + high) * 0.5;
    let farthest = |way: Vec2| {
        let out = |corner: usize| (at(corner) - middle).dot(way / (high - low));
        let all = corners.iter().copied();
        all.max_by(|&a, &b| out(a).total_cmp(&out(b)))
    };
    let patch = [
        farthest(Vec2::new(-1.0, -1.0))?,
        farthest(Vec2::new(1.0, -1.0))?,
        farthest(Vec2::new(1.0, 1.0))?,
        farthest(Vec2::new(-1.0, 1.0))?,
    ];
    let distinct: HashSet<usize> = patch.into_iter().collect();
    (high.cmpgt(low).all() && distinct.len() == 4).then_some(patch)
}

fn spray(build: &mut Build, parts: &Parts, uvs: &[[f32; 2]], corners: &[usize], patch: [usize; 4]) {
    // Between the patch's corners, or past them.
    fn across<T>(patch: [T; 4], to: Vec2) -> T
    where
        T: Copy + std::ops::Add<Output = T> + std::ops::Mul<f32, Output = T>,
    {
        let [top_left, top_right, bottom_right, bottom_left] = patch;
        let top = top_left * (1.0 - to.x) + top_right * to.x;
        let bottom = bottom_left * (1.0 - to.x) + bottom_right * to.x;
        top * (1.0 - to.y) + bottom * to.y
    }
    let places = patch.map(|corner| parts.positions[corner]);
    let [top_left, top_right, bottom_right, bottom_left] = places;
    let face = (bottom_right - top_left)
        .cross(bottom_left - top_right)
        .normalize_or_zero();
    // A spray is folded and bent. Its flat version sits in the middle of that.
    let all: Vec3 = corners.iter().map(|&c| parts.positions[c]).sum();
    let off = (all / corners.len() as f32 - places.iter().sum::<Vec3>() * 0.25).project_onto(face);

    let first = build.positions.len() as u32;
    for to in SPRAY {
        // Light and color don't reach past the spray's own.
        let within = to.clamp(Vec2::ZERO, Vec2::ONE);
        build.positions.push(across(places, to) + off);
        let normal = across(patch.map(|c| parts.normals[c]), within);
        build.normals.push(normal.normalize_or(Vec3::Y));
        let uv = across(patch.map(|c| Vec2::from(uvs[c])), to);
        build.uvs.push(uv.to_array());
        // The share along the spray goes on past the patch as the picture does, so that both versions move alike.
        if let Some(codes) = &parts.codes {
            let share = across(patch.map(|c| codes[c][0]), to);
            build.codes.push([share, codes[patch[0]][1]]);
        }
        let blend = |all: &[[f32; 4]]| across(patch.map(|c| Vec4::from(all[c])), within);
        if let Some(tangents) = &parts.tangents {
            let way = blend(tangents).truncate().normalize_or(Vec3::X);
            build
                .tangents
                .push(way.extend(tangents[patch[0]][3]).to_array());
        }
        if let Some(colors) = &parts.colors {
            build.colors.push(blend(colors).to_array());
        }
    }
    // Leaves are lit from whichever side is in front, so this has to agree with the real one.
    let [a, b, c] = [0, 1, 2].map(|i| build.positions[first as usize + i]);
    let front = (b - a).cross(c - a);
    let lit: Vec3 = corners.iter().map(|&c| parts.normals[c]).sum();
    let order = if front.dot(lit) < 0.0 {
        [0, 2, 1]
    } else {
        [0, 1, 2]
    };
    build.indices.extend(order.map(|i| first + i));
}

/// A solid shape being thinned out, one point at a time.
struct Whittle {
    spot_of: Vec<usize>,
    places: Vec<DVec3>,
    triangles: Vec<[usize; 3]>,
    /// The triangles at each spot.
    around: Vec<BTreeSet<usize>>,
    /// How far anywhere is from the surface that was around each spot: the squares of its
    /// distances from those planes, added up.
    strayed: Vec<DMat4>,
}

impl Whittle {
    fn of(parts: &Parts) -> Self {
        let (spot_of, spots) = welded(&parts.positions);
        let mut places = vec![DVec3::ZERO; spots];
        for (&spot, at) in spot_of.iter().zip(&parts.positions) {
            places[spot] = at.as_dvec3();
        }
        let mut this = Self {
            spot_of,
            places,
            triangles: Vec::new(),
            around: vec![BTreeSet::new(); spots],
            strayed: vec![DMat4::ZERO; spots],
        };
        // How many triangles are on each edge, and one of them.
        let mut edges: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
        for &triangle in &parts.triangles {
            let [a, b, c] = triangle.map(|corner| this.spot_of[corner]);
            if a == b || b == c || c == a {
                continue;
            }
            let place = this.triangles.len();
            this.triangles.push(triangle);
            let face = this.face(triangle);
            for spot in [a, b, c] {
                this.around[spot].insert(place);
                this.hold(spot, face.normalize_or_zero(), face.length() * 0.5);
            }
            for (from, to) in [(a, b), (b, c), (c, a)] {
                edges
                    .entry((from.min(to), from.max(to)))
                    .or_insert((0, place))
                    .0 += 1;
            }
        }
        // An open rim, such as a twig's end, has no surface beyond it to hold it in place.
        for ((from, to), (count, place)) in edges {
            if count == 1 {
                let edge = this.places[to] - this.places[from];
                let out = edge
                    .cross(this.face(this.triangles[place]))
                    .normalize_or_zero();
                this.hold(from, out, edge.length_squared());
                this.hold(to, out, edge.length_squared());
            }
        }
        this
    }

    /// Holds a spot to the plane through it that faces `normal`.
    fn hold(&mut self, spot: usize, normal: DVec3, weight: f64) {
        let plane = normal.extend(-normal.dot(self.places[spot]));
        let squared = DMat4::from_cols(
            plane * plane.x,
            plane * plane.y,
            plane * plane.z,
            plane * plane.w,
        );
        self.strayed[spot] += squared * weight;
    }

    /// Faces the way a triangle does, and is twice as long as its area.
    fn face(&self, triangle: [usize; 3]) -> DVec3 {
        let [a, b, c] = triangle.map(|corner| self.places[self.spot_of[corner]]);
        (b - a).cross(c - a)
    }

    fn cost(&self, from: usize, to: usize) -> u64 {
        let at = self.places[to].extend(1.0);
        let cost = at.dot((self.strayed[from] + self.strayed[to]) * at);
        // Bits put numbers that aren't negative in their own order.
        cost.max(0.0).to_bits()
    }

    fn neighbors(&self, spot: usize) -> BTreeSet<usize> {
        let corners = self.around[spot].iter().flat_map(|&t| self.triangles[t]);
        let mut near: BTreeSet<usize> = corners.map(|corner| self.spot_of[corner]).collect();
        near.remove(&spot);
        near
    }

    fn corner_at(&self, triangle: usize, spot: usize) -> Option<usize> {
        let mut corners = self.triangles[triangle].into_iter();
        corners.find(|&corner| self.spot_of[corner] == spot)
    }

    /// Moves everything at one spot onto a neighbor, and says how many triangles that closed up.
    /// It's refused if it would tear the surface, its texture, or its shading, or fold it over.
    fn collapse(&mut self, from: usize, to: usize) -> Option<usize> {
        let (shared, others): (Vec<usize>, Vec<usize>) = self.around[from]
            .iter()
            .partition(|&&t| self.corner_at(t, to).is_some());
        // Each point at `from` turns into the point at `to` on the same side of any seam.
        let mut turns_into: HashMap<usize, usize> = HashMap::new();
        let mut thirds = BTreeSet::new();
        for &t in &shared {
            turns_into.insert(self.corner_at(t, from)?, self.corner_at(t, to)?);
            let corners = self.triangles[t].map(|corner| self.spot_of[corner]);
            thirds.extend(corners.into_iter().filter(|&s| s != from && s != to));
        }
        // Only the triangles on this edge may join both ends, or two sheets would be pinched.
        let both = &self.neighbors(from) & &self.neighbors(to);
        if shared.is_empty() || both != thirds {
            return None;
        }
        let mut moved = Vec::new();
        for &t in &others {
            let corner = self.corner_at(t, from)?;
            let onto = *turns_into.get(&corner)?;
            let now = self.triangles[t].map(|c| if c == corner { onto } else { c });
            let (before, after) = (self.face(self.triangles[t]), self.face(now));
            let turn = before.normalize_or_zero().dot(after.normalize_or_zero());
            if turn < LEAST_TURN {
                return None;
            }
            moved.push((t, now));
        }
        for &t in &shared {
            for corner in self.triangles[t] {
                self.around[self.spot_of[corner]].remove(&t);
            }
        }
        for (t, now) in moved {
            self.triangles[t] = now;
            self.around[to].insert(t);
        }
        self.around[from].clear();
        let gone = self.strayed[from];
        self.strayed[to] += gone;
        Some(shared.len())
    }
}

/// Takes points off a solid shape, those that change it least first, until few enough triangles are
/// left. Every point that stays is where it was, with its own shade and texture, so limbs keep their
/// lines and thickness. Gives up on a shape that's too split along seams to come near.
fn whittled(parts: &Parts) -> Option<Mesh> {
    let enough = WOOD_TRIANGLES.max((parts.triangles.len() as f32 * WOOD_SHARE) as usize);
    let mut shape = Whittle::of(parts);
    // How often each spot has changed, so that costs worked out before then are passed over.
    let mut changes = vec![0_u32; shape.places.len()];
    let mut waiting = BinaryHeap::new();
    for from in 0..shape.places.len() {
        for to in shape.neighbors(from) {
            waiting.push(Reverse((shape.cost(from, to), from, to, 0, 0)));
        }
    }
    let mut left = shape.triangles.len();
    while left > enough {
        let Some(Reverse((_, from, to, from_was, to_was))) = waiting.pop() else {
            break;
        };
        if changes[from] != from_was || changes[to] != to_was {
            continue;
        }
        let Some(closed) = shape.collapse(from, to) else {
            continue;
        };
        left -= closed;
        changes[from] += 1;
        changes[to] += 1;
        for near in shape.neighbors(to) {
            for (a, b) in [(to, near), (near, to)] {
                waiting.push(Reverse((shape.cost(a, b), a, b, changes[a], changes[b])));
            }
        }
    }
    if left > enough * 2 {
        return None;
    }
    let mut build = Build::default();
    let mut placed: HashMap<usize, u32> = HashMap::new();
    let kept: BTreeSet<usize> = shape.around.iter().flatten().copied().collect();
    for corner in kept.into_iter().flat_map(|t| shape.triangles[t]) {
        let index = *placed.entry(corner).or_insert_with(|| {
            let (at, normal) = (parts.positions[corner], parts.normals[corner]);
            build.point(at, normal, corner, parts)
        });
        build.indices.push(index);
    }
    Some(build.mesh())
}

fn rounded(parts: &Parts) -> Mesh {
    let count = parts.triangles.len();
    let enough = SOLID_TRIANGLES.max((count as f32 * SOLID_SHARE) as usize);
    let mut steps = FINEST_STEPS;
    let mut build = rounded_to(parts, steps);
    while build.indices.len() / 3 > enough && steps > LEAST_STEPS {
        steps *= 0.8;
        build = rounded_to(parts, steps);
    }
    build.mesh()
}

/// Rounds a solid shape's points to a grid, and drops every triangle that closes up. Points that face
/// different ways stay apart, so a thin branch keeps two sides.
fn rounded_to(parts: &Parts, steps: f32) -> Build {
    let step = (size_of(parts.positions.iter().copied()) / steps).max(f32::EPSILON);
    let mut clusters: HashMap<(IVec3, BVec3), usize> = HashMap::new();
    let mut members: Vec<Vec<usize>> = Vec::new();
    let cluster_of: Vec<usize> = parts
        .positions
        .iter()
        .zip(&parts.normals)
        .enumerate()
        .map(|(point, (at, normal))| {
            let key = ((at / step).floor().as_ivec3(), normal.cmpge(Vec3::ZERO));
            let cluster = *clusters.entry(key).or_insert(members.len());
            if cluster == members.len() {
                members.push(Vec::new());
            }
            members[cluster].push(point);
            cluster
        })
        .collect();

    let mut build = Build::default();
    for cluster in &members {
        let average = |all: &[Vec3]| {
            cluster.iter().map(|&point| all[point]).sum::<Vec3>() / cluster.len() as f32
        };
        let normal = average(&parts.normals).normalize_or(Vec3::Y);
        build.point(average(&parts.positions), normal, cluster[0], parts);
    }
    let mut seen = HashSet::new();
    for corners in &parts.triangles {
        let corners = corners.map(|corner| cluster_of[corner] as u32);
        let [a, b, c] = corners;
        let mut sorted = corners;
        sorted.sort_unstable();
        if a != b && b != c && c != a && seen.insert(sorted) {
            build.indices.extend(corners);
        }
    }
    build
}

/// A mesh being put together. What the real one doesn't have stays empty.
#[derive(Default)]
struct Build {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<[f32; 2]>,
    tangents: Vec<[f32; 4]>,
    colors: Vec<[f32; 4]>,
    codes: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl Build {
    /// Adds a point that takes its texture and color from the real model's `source`.
    fn point(&mut self, at: Vec3, normal: Vec3, source: usize, parts: &Parts) -> u32 {
        self.positions.push(at);
        self.normals.push(normal);
        self.uvs.extend(parts.uvs.iter().map(|all| all[source]));
        self.tangents
            .extend(parts.tangents.iter().map(|all| all[source]));
        self.colors
            .extend(parts.colors.iter().map(|all| all[source]));
        self.codes.extend(parts.codes.iter().map(|all| all[source]));
        self.positions.len() as u32 - 1
    }

    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_indices(Indices::U32(self.indices));
        if !self.uvs.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        }
        if !self.tangents.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_TANGENT, self.tangents);
        }
        if !self.colors.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, self.colors);
        }
        if !self.codes.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, self.codes);
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    fn triangles(mesh: &Mesh) -> usize {
        mesh.indices().unwrap().len() / 3
    }

    fn extent(mesh: &Mesh) -> Vec3 {
        let points = Parts::of(mesh).unwrap().positions;
        let high = points.iter().copied().reduce(Vec3::max).unwrap();
        high - points.iter().copied().reduce(Vec3::min).unwrap()
    }

    /// Square leaves in a row, a meter apart.
    fn leaves(count: usize) -> Mesh {
        let mut all = Mesh::from(Rectangle::new(0.2, 0.2));
        for leaf in 1..count {
            let at = Transform::from_xyz(leaf as f32, 0.0, 0.0);
            let leaf = Mesh::from(Rectangle::new(0.2, 0.2)).transformed_by(at);
            all.merge(&leaf).unwrap();
        }
        all.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 0.5, 0.2, 1.0]; count * 4])
    }

    /// Square leaves one above another, half a meter apart, colored and facing south.
    fn sprays(count: usize) -> Mesh {
        let spray = |place: usize| {
            let at = Transform::from_xyz(0.0, place as f32 * 0.5, 0.0);
            let mut spray = Mesh::from(Rectangle::new(1.0, 0.2)).transformed_by(at);
            spray.generate_tangents().unwrap();
            spray
        };
        let mut all = spray(0);
        for place in 1..count {
            all.merge(&spray(place)).unwrap();
        }
        all.with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0, 0.5, 0.2, 1.0]; count * 4])
    }

    #[spec]
    fn cutting_down_models() {
        given("a row of loose leaves", || {
            when("it's cut down", || {
                let simple = simpler(&leaves(40)).unwrap();

                test("a quarter of them are left", || {
                    assert_eq!(triangles(&simple), 20);
                });

                test("each is grown to cover what the others did", || {
                    assert!((extent(&simple).y - 0.4).abs() < 1.0e-4);
                });

                test("they don't stick out past where the real ones did", || {
                    assert!(extent(&simple).x <= extent(&leaves(40)).x);
                });

                test("they keep their texture and color", || {
                    assert!(simple.contains_attribute(Mesh::ATTRIBUTE_UV_0));
                    assert!(simple.contains_attribute(Mesh::ATTRIBUTE_COLOR));
                });
            });
        });

        given("a tree's sprays of leaves, one above another", || {
            let tree = sprays(20);

            when("it's cut down", || {
                let simple = simpler(&tree).unwrap();
                let parts = Parts::of(&simple).unwrap();

                test("every spray stays, as one triangle where it was", || {
                    assert_eq!(triangles(&simple), 20);
                    for (spray, corners) in parts.triangles.iter().enumerate() {
                        let middle = corners.iter().map(|&c| parts.positions[c].y).sum::<f32>();
                        assert!((middle / 3.0 - spray as f32 * 0.5).abs() < 0.1);
                    }
                });

                test(
                    "the triangle shows the same picture, reaching past the patch",
                    || {
                        let uvs = parts.uvs.as_ref().unwrap();
                        let (left, right) = uvs.iter().fold((1.0_f32, 0.0_f32), |(l, r), uv| {
                            (l.min(uv[0]), r.max(uv[0]))
                        });
                        assert!(left < 0.0 && right > 1.0);
                        // Texture and place still go together, a meter of one for each of the other.
                        for (at, uv) in parts.positions.iter().zip(uvs) {
                            assert!((at.x - (uv[0] - 0.5)).abs() < 1.0e-4);
                        }
                    },
                );

                test(
                    "it keeps the way it faces, its bumps, and its color",
                    || {
                        for corners in &parts.triangles {
                            let [a, b, c] = corners.map(|c| parts.positions[c]);
                            assert!((b - a).cross(c - a).z > 0.0);
                        }
                        assert!(simple.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
                        let colors = parts.colors.as_ref().unwrap();
                        assert!(colors.iter().all(|color| *color == [1.0, 0.5, 0.2, 1.0]));
                    },
                );
            });
        });

        given("a tall plant whose pieces aren't sheets", || {
            let mut blades = sprays(20);
            blades.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.5, 0.5]; 80]);

            when("it's cut down", || {
                test("they're all left as they are", || {
                    assert_eq!(triangles(&simpler(&blades).unwrap()), 40);
                });
            });
        });

        given("a few big branches", || {
            let branches = leaves(12).scaled_by(Vec3::new(0.05, 5.0, 1.0));

            when("they're cut down", || {
                test("they're left as they are", || {
                    assert!(simpler(&branches).is_none());
                });
            });
        });

        given("a finely modeled solid shape", || {
            let ball = Sphere::new(1.4).mesh().uv(256, 128);

            when("it's cut down", || {
                let simple = simpler(&ball).unwrap();

                test("it has far fewer triangles", || {
                    assert!(triangles(&simple) * 5 < triangles(&ball));
                });

                test("it's still the same size", || {
                    assert!((extent(&simple) - extent(&ball)).abs().max_element() < 0.3);
                });
            });
        });

        given("a tree's trunk and limb", || {
            // A thick upright trunk and a thin limb, both finely made.
            let tube = |radius: f32| {
                Cylinder::new(radius, 8.0)
                    .mesh()
                    .resolution(32)
                    .segments(40)
                    .without_caps()
                    .build()
            };
            let limb = Transform::from_xyz(3.0, 2.0, 0.0);
            let mut wood = tube(0.5);
            wood.merge(&tube(0.05).transformed_by(limb)).unwrap();
            wood.generate_tangents().unwrap();

            when("it's cut down", || {
                let simple = simpler(&wood).unwrap();
                let (real, parts) = (Parts::of(&wood).unwrap(), Parts::of(&simple).unwrap());

                test("it has far fewer triangles", || {
                    assert!(triangles(&simple) * 3 <= triangles(&wood));
                });

                test(
                    "every point left is one of the real ones, with its texture",
                    || {
                        let uvs = real.uvs.as_ref().unwrap();
                        for (at, uv) in parts.positions.iter().zip(parts.uvs.as_ref().unwrap()) {
                            let mut all = real.positions.iter().zip(uvs);
                            assert!(all.any(|(was, its)| was == at && its == uv));
                        }
                        assert!(simple.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
                    },
                );

                test("the thin limb is as long and as thick as it was", || {
                    let limb = parts.positions.iter().filter(|at| at.x > 2.0);
                    let (low, high) = limb.fold((Vec3::MAX, Vec3::MIN), |(low, high), &at| {
                        (low.min(at), high.max(at))
                    });
                    assert!((high.y - low.y - 8.0).abs() < 0.01);
                    assert!((0.07..=0.101).contains(&(high.x - low.x)));
                });
            });
        });

        given("a tall shape split at every edge", || {
            let mut shards = Sphere::new(3.0).mesh().uv(128, 64);
            shards.duplicate_vertices();
            shards.compute_flat_normals();
            let count = shards.count_vertices();
            let uvs = (0..count)
                .map(|point| [point as f32, 0.0])
                .collect::<Vec<_>>();
            shards.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
            let shards = shards.with_inserted_indices(Indices::U32((0..count as u32).collect()));

            when("it's cut down", || {
                test("it's rounded instead", || {
                    assert!(triangles(&simpler(&shards).unwrap()) * 5 < triangles(&shards));
                });
            });
        });

        given("a mesh with no triangles listed", || {
            let points = Mesh::new(PrimitiveTopology::PointList, RenderAssetUsages::default());

            when("it's cut down", || {
                test("there's nothing to draw", || {
                    assert!(simpler(&points).is_none());
                });
            });
        });
    }
}
