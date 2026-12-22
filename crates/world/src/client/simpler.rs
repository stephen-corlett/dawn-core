//! Makes the version of a model that's drawn from farther off. It's cut down from the real one, so
//! it keeps its outline and colors, and one can fade into the other without the change showing.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use std::collections::{HashMap, HashSet};

/// A model in at least this many loose pieces, each this small, is leaves or blades of grass.
const LEAST_PIECES: usize = 12;
const LARGEST_PIECE: usize = 40;
/// Pieces that are more than this share of the model's size, such as a pine's branches, are its
/// outline. Leaving any out would show.
const OUTLINE_SHARE: f32 = 0.12;
/// One in this many pieces is kept, and grown until it covers what the others did.
const PIECES_PER_KEPT: usize = 4;
/// Anything solid is rounded to a coarser and coarser grid until this share of its triangles is left,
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
    colors: Option<VertexAttributeValues>,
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
        let indices: Vec<usize> = mesh.indices()?.iter().collect();
        Some(Self {
            positions: vectors(Mesh::ATTRIBUTE_POSITION)?,
            normals: vectors(Mesh::ATTRIBUTE_NORMAL)?,
            uvs: match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs.clone()),
                _ => None,
            },
            colors: mesh.attribute(Mesh::ATTRIBUTE_COLOR).cloned(),
            triangles: indices.as_chunks::<3>().0.to_vec(),
        })
    }
}

/// A mesh with far fewer triangles, or nothing if this one can't be cut down without it showing.
pub(super) fn simpler(mesh: &Mesh) -> Option<Mesh> {
    let parts = Parts::of(mesh)?;
    let pieces = loose_pieces(&parts);
    let leafy =
        pieces.len() >= LEAST_PIECES && parts.triangles.len() <= pieces.len() * LARGEST_PIECE;
    if !leafy {
        return Some(rounded(&parts));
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
    (!outlines).then(|| thinned(&parts, &pieces))
}

/// The longest side of the box that some points fit in.
fn size_of(points: impl Iterator<Item = Vec3>) -> f32 {
    let around = points.fold((Vec3::MAX, Vec3::MIN), |(low, high), at| {
        (low.min(at), high.max(at))
    });
    (around.1 - around.0).max_element()
}

/// The triangles of each piece that touches no other. Models split a point where its normal or
/// texture changes, so points are joined by where they are.
fn loose_pieces(parts: &Parts) -> Vec<Vec<[usize; 3]>> {
    let mut spots: HashMap<IVec3, usize> = HashMap::new();
    let spot_of: Vec<usize> = parts
        .positions
        .iter()
        .map(|at| {
            let next = spots.len();
            *spots
                .entry((at * 1_000.0).round().as_ivec3())
                .or_insert(next)
        })
        .collect();
    let mut joined: Vec<usize> = (0..spots.len()).collect();
    fn root(joined: &mut [usize], mut spot: usize) -> usize {
        while joined[spot] != spot {
            joined[spot] = joined[joined[spot]];
            spot = joined[spot];
        }
        spot
    }
    for [a, b, c] in &parts.triangles {
        let first = root(&mut joined, spot_of[*a]);
        for other in [b, c] {
            let other = root(&mut joined, spot_of[*other]);
            joined[other] = first;
        }
    }
    let mut order: HashMap<usize, usize> = HashMap::new();
    let mut pieces: Vec<Vec<[usize; 3]>> = Vec::new();
    for triangle in &parts.triangles {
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
                build.point(at, parts.normals[corner], corner)
            });
            build.indices.push(index);
        }
    }
    build.mesh(parts)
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
    build.mesh(parts)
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
        build.point(average(&parts.positions), normal, cluster[0]);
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

#[derive(Default)]
struct Build {
    positions: Vec<Vec3>,
    normals: Vec<Vec3>,
    /// The point of the real model that each one takes its texture and color from.
    sources: Vec<usize>,
    indices: Vec<u32>,
}

impl Build {
    fn point(&mut self, at: Vec3, normal: Vec3, source: usize) -> u32 {
        self.positions.push(at);
        self.normals.push(normal);
        self.sources.push(source);
        self.positions.len() as u32 - 1
    }

    fn mesh(self, parts: &Parts) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_indices(Indices::U32(self.indices));
        if let Some(uvs) = &parts.uvs {
            let uvs: Vec<_> = self.sources.iter().map(|&source| uvs[source]).collect();
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
        }
        if let Some(VertexAttributeValues::Float32x4(colors)) = &parts.colors {
            let colors: Vec<_> = self.sources.iter().map(|&source| colors[source]).collect();
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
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

        given("a few big branches", || {
            let branches = leaves(12).scaled_by(Vec3::new(0.05, 5.0, 1.0));

            when("they're cut down", || {
                test("they're left as they are", || {
                    assert!(simpler(&branches).is_none());
                });
            });
        });

        given("a finely modeled solid shape", || {
            let ball = Sphere::new(5.0).mesh().uv(256, 128);

            when("it's cut down", || {
                let simple = simpler(&ball).unwrap();

                test("it has far fewer triangles", || {
                    assert!(triangles(&simple) * 5 < triangles(&ball));
                });

                test("it's still the same size", || {
                    assert!((extent(&simple) - extent(&ball)).abs().max_element() < 1.0);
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
