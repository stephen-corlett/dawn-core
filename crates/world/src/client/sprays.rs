//! Tells each plant's points how the wind moves them, in their second set of texture coordinates, as the model
//! loads. Every plant goes through here once, whether a zone scatters it or a site places it, and the simpler version
//! is cut down from the result, so both move alike.
//!
//! The first number is how far along its spray of leaves a point is, from 0 where the spray is joined on to 1 at its
//! free end. Wood has none. The second holds the height of the whole plant in tenths of a meter, plus the spray's own
//! number, below 1. It's negative for a plant with wood, whose leaves only give way at their free ends.

use super::simpler::loose_pieces;
use bevy::mesh::{Indices, VertexAttributeValues};
use bevy::prelude::*;

/// What a part of a model is, as far as the wind goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    /// Leaves, fronds, or blades.
    Sheets,
    Wood,
    /// Anything that doesn't move.
    Other,
}

/// Marks every part of one model. A model with no leaves or blades is left alone, so that the beams of a house don't
/// lean. So is a mesh that already says what share of the sway each point takes, as a cabbage's does.
pub(super) fn mark(parts: &[(Handle<Mesh>, Part, Transform)], meshes: &mut Assets<Mesh>) {
    if !parts.iter().any(|(_, part, _)| *part == Part::Sheets) {
        return;
    }
    let woody = parts.iter().any(|(_, part, _)| *part == Part::Wood);
    let height = parts
        .iter()
        .filter(|(_, part, _)| *part != Part::Other)
        .filter_map(|(mesh, _, placed)| {
            let points = positions(meshes.get(mesh)?)?;
            let heights = points.iter().map(|&at| placed.transform_point(at).y);
            heights.reduce(f32::max)
        })
        .fold(0.0, f32::max);

    for (handle, part, placed) in parts {
        if *part == Part::Other {
            continue;
        }
        let Some(mesh) = meshes.get(handle) else {
            continue;
        };
        if mesh.contains_attribute(Mesh::ATTRIBUTE_UV_1) {
            continue;
        }
        let tall = (height / placed.scale.y * 10.0).floor().max(1.0);
        let Some(codes) = codes(mesh, *part, tall, woody) else {
            continue;
        };
        if let Some(mut mesh) = meshes.get_mut(handle) {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, codes);
        }
    }
}

fn positions(mesh: &Mesh) -> Option<Vec<Vec3>> {
    match mesh.attribute(Mesh::ATTRIBUTE_POSITION)? {
        VertexAttributeValues::Float32x3(all) => {
            Some(all.iter().copied().map(Vec3::from).collect())
        }
        _ => None,
    }
}

fn codes(mesh: &Mesh, part: Part, tall: f32, woody: bool) -> Option<Vec<[f32; 2]>> {
    let points = positions(mesh)?;
    let code = |number: f32| {
        let code = tall + number;
        if woody { -code } else { code }
    };
    let mut codes = vec![[0.0, code(0.0)]; points.len()];
    if part == Part::Wood {
        return Some(codes);
    }
    let corners: Vec<usize> = match mesh.indices() {
        Some(Indices::U16(all)) => all.iter().map(|&i| usize::from(i)).collect(),
        Some(Indices::U32(all)) => all.iter().map(|&i| i as usize).collect(),
        None => (0..points.len()).collect(),
    };
    let uvs = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
        Some(VertexAttributeValues::Float32x2(uvs)) => Some(uvs),
        _ => None,
    };
    for piece in loose_pieces(&points, corners.as_chunks::<3>().0) {
        let own = || piece.iter().flatten().copied();
        let middle = own().map(|c| points[c]).sum::<Vec3>() / (piece.len() * 3) as f32;
        let number = numbered(middle);
        // A spray is painted with its twig at the bottom of its picture. Something with no picture grows from its
        // lowest point.
        let down = |corner: usize| match uvs {
            Some(uvs) => uvs[corner][1],
            None => -points[corner].y,
        };
        let range = own()
            .map(down)
            .fold((f32::MAX, f32::MIN), |(low, high), v| {
                (low.min(v), high.max(v))
            });
        let (tip, foot) = range;
        for corner in own() {
            let share = if foot - tip > 1.0e-4 {
                (foot - down(corner)) / (foot - tip)
            } else {
                0.0
            };
            codes[corner] = [share, code(number)];
        }
    }
    Some(codes)
}

/// A spray's own number, from where it is, from 0 up to but not 1.
fn numbered(middle: Vec3) -> f32 {
    let at = (middle * 100.0).round().as_ivec3();
    let mixed = (at.x as u32).wrapping_mul(73_856_093)
        ^ (at.y as u32).wrapping_mul(19_349_663)
        ^ (at.z as u32).wrapping_mul(83_492_791);
    ((mixed >> 7) % 1000) as f32 / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::client::simpler::simpler;
    use bdd::spec;
    use bevy::asset::RenderAssetUsages;

    /// Sprays one above another, their pictures the right way up: the free end at the top.
    fn sprays(count: usize) -> Mesh {
        let spray = |place: usize| {
            let at = Transform::from_xyz(0.0, place as f32 * 0.5 + 2.0, 0.0);
            Mesh::from(Rectangle::new(1.0, 0.2)).transformed_by(at)
        };
        let mut all = spray(0);
        for place in 1..count {
            all.merge(&spray(place)).unwrap();
        }
        all
    }

    fn codes_of(meshes: &Assets<Mesh>, mesh: &Handle<Mesh>) -> Option<Vec<[f32; 2]>> {
        match meshes.get(mesh)?.attribute(Mesh::ATTRIBUTE_UV_1)? {
            VertexAttributeValues::Float32x2(codes) => Some(codes.clone()),
            _ => None,
        }
    }

    #[spec]
    fn marking_plants() {
        given("a tree's wood and sprays", || {
            let mut meshes = Assets::<Mesh>::default();
            let leaves = meshes.add(sprays(20));
            let wood = meshes.add(Mesh::from(Cuboid::new(0.5, 4.0, 0.5)));
            let stone = meshes.add(Mesh::from(Cuboid::default()));
            let parts = [
                (leaves.clone(), Part::Sheets, Transform::default()),
                (wood.clone(), Part::Wood, Transform::default()),
                (stone.clone(), Part::Other, Transform::default()),
            ];

            when("it's marked", || {
                mark(&parts, &mut meshes);
                let codes = codes_of(&meshes, &leaves).unwrap();
                let sprays: Vec<_> = codes.chunks(4).collect();

                test(
                    "each spray runs from its joined end to its free one",
                    || {
                        for spray in &sprays {
                            let shares = spray.iter().map(|code| code[0]);
                            assert_eq!(shares.clone().fold(f32::MAX, f32::min), 0.0);
                            assert_eq!(shares.fold(f32::MIN, f32::max), 1.0);
                        }
                    },
                );

                test("a spray has one number, and others have their own", || {
                    assert!(
                        sprays
                            .iter()
                            .all(|s| s.iter().all(|code| code[1] == s[0][1]))
                    );
                    assert!(sprays.windows(2).any(|two| two[0][0][1] != two[1][0][1]));
                });

                test(
                    "every part knows the whole plant's height, and that it has wood",
                    || {
                        // The highest spray's top is 11.6 m up.
                        let wood = codes_of(&meshes, &wood).unwrap();
                        for code in codes.iter().chain(&wood) {
                            assert_eq!((-code[1]).floor(), 116.0);
                        }
                        assert!(wood.iter().all(|code| code[0] == 0.0));
                    },
                );

                test("anything else is left alone", || {
                    assert!(codes_of(&meshes, &stone).is_none());
                });

                test("marking it again changes nothing", || {
                    mark(&parts, &mut meshes);
                    assert_eq!(codes_of(&meshes, &leaves).unwrap(), codes);
                });

                test(
                    "the simpler version gives each spray the same number and shares",
                    || {
                        let mut mesh = meshes.get(&leaves).unwrap().clone();
                        mesh.generate_tangents().unwrap();
                        let simple = simpler(&mesh).unwrap();
                        let Some(VertexAttributeValues::Float32x2(simple_codes)) =
                            simple.attribute(Mesh::ATTRIBUTE_UV_1)
                        else {
                            panic!("the simpler version is marked");
                        };
                        let Some(VertexAttributeValues::Float32x3(places)) =
                            simple.attribute(Mesh::ATTRIBUTE_POSITION)
                        else {
                            panic!("it has points");
                        };
                        for (spray, triangle) in simple_codes.chunks(3).enumerate() {
                            assert!(triangle.iter().all(|c| c[1] == sprays[spray][0][1]));
                            for (code, at) in triangle.iter().zip(&places[spray * 3..]) {
                                // The same share per meter as the real one, which is 0.2 m long.
                                let low = spray as f32 * 0.5 + 1.9;
                                assert!((code[0] - (at[1] - low) / 0.2).abs() < 1.0e-3);
                            }
                        }
                    },
                );
            });
        });

        given("a clump of grass with no wood", || {
            let mut meshes = Assets::<Mesh>::default();
            let mut blade = Mesh::new(
                bevy::mesh::PrimitiveTopology::TriangleList,
                RenderAssetUsages::default(),
            );
            let points = vec![[0.0, 0.0, 0.0], [0.1, 0.0, 0.0], [0.05, 0.5, 0.0]];
            blade.insert_attribute(Mesh::ATTRIBUTE_POSITION, points);
            let blade = meshes.add(blade);

            when("it's marked", || {
                mark(
                    &[(blade.clone(), Part::Sheets, Transform::default())],
                    &mut meshes,
                );
                let codes = codes_of(&meshes, &blade).unwrap();

                test("a blade with no picture grows from its foot", || {
                    assert_eq!(
                        codes.iter().map(|c| c[0]).collect::<Vec<_>>(),
                        [0.0, 0.0, 1.0]
                    );
                    assert_eq!(codes[0][1].floor(), 5.0);
                });
            });
        });

        given(
            "a house's beams, and a plant that says its own shares",
            || {
                let mut meshes = Assets::<Mesh>::default();
                let beam = meshes.add(Mesh::from(Cuboid::default()));
                let mut head = Mesh::from(Rectangle::default());
                head.insert_attribute(Mesh::ATTRIBUTE_UV_1, vec![[0.0, 0.0]; 4]);
                let head = meshes.add(head);

                when("they're marked", || {
                    mark(
                        &[(beam.clone(), Part::Wood, Transform::default())],
                        &mut meshes,
                    );
                    mark(
                        &[(head.clone(), Part::Sheets, Transform::default())],
                        &mut meshes,
                    );

                    test("neither is touched", || {
                        assert!(codes_of(&meshes, &beam).is_none());
                        assert_eq!(codes_of(&meshes, &head).unwrap(), [[0.0, 0.0]; 4]);
                    });
                });
            },
        );
    }
}
