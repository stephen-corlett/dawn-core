//! What a camera can't pass through: the site shapes with a height, worked out once from the zone.
//! Each is a convex solid, so a sweep is a few sums for each of its faces.

use crate::{PartBox, SitePart, Zone};
use bevy::math::ops;
use bevy::prelude::*;
use core::f32::consts::TAU;

/// Below any ground, so that the way out of a wall is never downward.
const DEPTHS: f32 = -1000.0;
/// How many times shapes are tried again, for a way out of one that leads into another.
const FREE_PASSES: usize = 4;
/// How far past a face a freed point goes.
const CLEAR_BY: f32 = 0.001;
/// A face that looks up by more than this isn't a way out.
const UPWARD: f32 = 0.3;
/// How many flat sides stand in for a round one.
const ROUND_SIDES: u32 = 12;

/// Everything on one side of a flat face: `normal.dot(point) <= reach`.
#[derive(Clone, Copy, Debug)]
struct Face {
    normal: Vec3,
    reach: f32,
}

impl Face {
    fn new(normal: Vec3, reach: f32) -> Self {
        let length = normal.length();
        Self {
            normal: normal / length,
            reach: reach / length,
        }
    }

    /// How far a point is past it. Negative is inside.
    fn past(&self, at: Vec3) -> f32 {
        self.normal.dot(at) - self.reach
    }
}

/// The shapes of one site part, in its model's own space.
#[derive(Debug)]
struct Built {
    origin: Vec3,
    turn: Quat,
    scale: f32,
    shapes: Vec<Vec<Face>>,
}

impl Built {
    fn local(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.origin) / self.scale
    }

    fn world(&self, at: Vec3) -> Vec3 {
        self.origin + self.turn * (at * self.scale)
    }
}

/// Every shape in a zone that a camera can't pass through.
#[derive(Debug)]
pub struct CameraBlockers(Vec<Built>);

impl CameraBlockers {
    pub fn new(zone: &Zone) -> Self {
        let parts = zone.shape().sites.iter().flat_map(|site| &site.parts);
        let built = parts.filter_map(|part| {
            let at = Vec2::new(part.at.0, part.at.1);
            built(part, at.extend(zone.terrain_height(at)).xzy())
        });
        Self(built.collect())
    }

    /// The nearest point to `at` where a sphere of `radius` is clear of every shape, going sideways
    /// or down. Players are only ever beside or under a roof, so up would leave one on top of it.
    pub fn free(&self, at: Vec3, radius: f32) -> Vec3 {
        let mut at = at;
        for _ in 0..FREE_PASSES {
            let before = at;
            for part in &self.0 {
                for shape in &part.shapes {
                    let local = part.local(at);
                    let grown = radius / part.scale;
                    // The face it's least far behind is the shortest way out.
                    let nearest = shape
                        .iter()
                        .map(|face| (face.past(local) - grown, face.normal))
                        .filter(|(past, normal)| *past >= 0.0 || normal.y <= UPWARD)
                        .max_by(|a, b| a.0.total_cmp(&b.0));
                    if let Some((past, normal)) = nearest
                        && past < 0.0
                    {
                        at = part.world(local + normal * (CLEAR_BY - past));
                    }
                }
            }
            if at == before {
                break;
            }
        }
        at
    }

    /// How far a sphere of `radius` gets from `from` toward `to` before it touches a shape.
    pub fn clear_distance(&self, from: Vec3, to: Vec3, radius: f32) -> f32 {
        let mut first: f32 = 1.0;
        for part in &self.0 {
            let start = part.local(from);
            let way = part.local(to) - start;
            let grown = radius / part.scale;
            for shape in &part.shapes {
                if let Some(entry) = entry(shape, start, way, grown) {
                    first = first.min(entry);
                }
            }
        }
        from.distance(to) * first
    }
}

/// What share of the way along a segment a sphere first touches a shape, if it does.
fn entry(shape: &[Face], start: Vec3, way: Vec3, radius: f32) -> Option<f32> {
    let (mut enters, mut leaves) = (0.0_f32, 1.0_f32);
    for face in shape {
        let past = face.past(start) - radius;
        let closing = face.normal.dot(way);
        if closing == 0.0 {
            if past >= 0.0 {
                return None;
            }
        } else if closing < 0.0 {
            enters = enters.max(-past / closing);
        } else {
            leaves = leaves.min(-past / closing);
        }
    }
    (enters < leaves).then_some(enters)
}

fn built(part: &SitePart, origin: Vec3) -> Option<Built> {
    let shapes: Vec<Vec<Face>> = part.boxes.iter().flat_map(solids).collect();
    (!shapes.is_empty()).then(|| Built {
        origin,
        turn: Quat::from_rotation_y(part.turn),
        scale: part.scale,
        shapes,
    })
}

/// The convex solids that a shape blocks the camera with, each as its faces.
fn solids(shape: &PartBox) -> Vec<Vec<Face>> {
    match *shape {
        PartBox::Wall {
            at,
            size,
            height: Some(height),
        } => vec![upright(at, size, DEPTHS, height)],
        PartBox::Wall { height: None, .. }
        | PartBox::Step { .. }
        | PartBox::Low { .. }
        | PartBox::LowRound { .. } => Vec::new(),
        PartBox::Mass {
            at,
            size,
            from,
            height,
        } => vec![upright(at, size, from, height)],
        PartBox::Round {
            at,
            radius,
            from,
            height,
        } => vec![round(at, radius, from, height)],
        PartBox::Gable {
            at,
            size,
            ridge,
            drop,
            lip,
            hips,
            shell,
        } => {
            let half = size.0 * 0.5;
            // The ridge as `middle + rise * x`, from the middle of the roof.
            let (middle, rise) = ((ridge.0 + ridge.1) * 0.5, (ridge.1 - ridge.0) / size.0);
            let fall = drop / (size.1 * 0.5);
            let face = |normal: Vec3, reach: f32| {
                let moved = normal.x * at.0 + normal.z * at.1;
                Face::new(normal, reach + moved)
            };
            let mut roof = sides(at, size);
            if let Some((west, east, run)) = hips {
                let west_rise = (middle + rise * (run - half) - west) / run;
                let east_rise = (middle + rise * (half - run) - east) / run;
                roof.push(face(
                    Vec3::new(-west_rise, 1.0, 0.0),
                    west + west_rise * half,
                ));
                roof.push(face(
                    Vec3::new(east_rise, 1.0, 0.0),
                    east + east_rise * half,
                ));
            }
            let slopes = [1.0, -1.0].map(|side| Vec3::new(-rise, 1.0, fall * side));
            match shell {
                None => {
                    roof.extend(slopes.map(|slope| face(slope, middle)));
                    roof.push(face(Vec3::new(rise, -1.0, 0.0), drop + lip - middle));
                    vec![roof]
                }
                // Open air under it isn't convex, so each side of the ridge is a slab of its own.
                Some(shell) => slopes
                    .map(|slope| {
                        let mut slab = roof.clone();
                        slab.push(face(slope, middle));
                        slab.push(face(-slope, shell - middle));
                        slab.push(face(Vec3::new(0.0, 0.0, -slope.z), 0.0));
                        slab
                    })
                    .into(),
            }
        }
        PartBox::Shed {
            at,
            size,
            top,
            thickness,
        } => {
            let (middle, rise) = ((top.0 + top.1) * 0.5, (top.1 - top.0) / size.0);
            let mut faces = sides(at, size);
            let over = Vec3::new(-rise, 1.0, 0.0);
            faces.push(Face::new(over, middle - rise * at.0));
            faces.push(Face::new(-over, thickness - middle + rise * at.0));
            vec![faces]
        }
    }
}

/// A prism with enough sides to pass for round, its faces `radius` from the middle.
fn round(at: (f32, f32), radius: f32, from: f32, height: f32) -> Vec<Face> {
    let mut faces: Vec<Face> = (0..ROUND_SIDES)
        .map(|side| {
            let turn = side as f32 / ROUND_SIDES as f32 * TAU;
            let (sin, cos) = ops::sin_cos(turn);
            let out = Vec3::new(cos, 0.0, sin);
            Face::new(out, out.dot(Vec3::new(at.0, 0.0, at.1)) + radius)
        })
        .collect();
    faces.push(Face::new(Vec3::Y, height));
    faces.push(Face::new(Vec3::NEG_Y, -from));
    faces
}

/// The four upright faces over a footprint.
fn sides(at: (f32, f32), size: (f32, f32)) -> Vec<Face> {
    let (x, z) = (size.0 * 0.5, size.1 * 0.5);
    vec![
        Face::new(Vec3::X, at.0 + x),
        Face::new(Vec3::NEG_X, x - at.0),
        Face::new(Vec3::Z, at.1 + z),
        Face::new(Vec3::NEG_Z, z - at.1),
    ]
}

fn upright(at: (f32, f32), size: (f32, f32), from: f32, height: f32) -> Vec<Face> {
    let mut faces = sides(at, size);
    faces.push(Face::new(Vec3::Y, height));
    faces.push(Face::new(Vec3::NEG_Y, -from));
    faces
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;
    use movement::WalkSurface;

    /// A part at (20, 30) on flat ground 10 m up, with these shapes.
    fn zone(turn: f32, scale: f32, boxes: &str) -> Zone {
        let shape = format!(
            r#"ZoneShape(
                name: "test", seed: 1, base_height: 10.0,
                detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [],
                sites: [Site(name: "a yard", why: "To test", kind: Site, at: (0.0, 0.0), seen_from: (0.0, 50.0), parts: [
                    SitePart(what: "a thing", at: (20.0, 30.0), width: 4.0, depth: 4.0, height: 3.0,
                        turn: {turn:?}, scale: {scale:?}, boxes: [{boxes}]),
                ])],
            )"#
        );
        Zone::new(ZoneShape::parse(&shape).unwrap(), Vec::new())
    }

    /// A point given along the part's own axes and above its ground.
    fn beside(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(20.0, 10.0, 30.0) + Vec3::new(x, y, z)
    }

    /// How far a sphere of 0.5 gets along a path, from and to points beside a part.
    fn reach(boxes: &str, from: (f32, f32, f32), to: (f32, f32, f32)) -> f32 {
        let blockers = CameraBlockers::new(&zone(0.0, 1.0, boxes));
        let at = |p: (f32, f32, f32)| beside(p.0, p.1, p.2);
        blockers.clear_distance(at(from), at(to), 0.5)
    }

    const WALL: &str = "Wall(at: (0.0, 0.0), size: (4.0, 2.0), height: Some(3.0))";
    const GABLE: &str = "Gable(at: (0.0, 0.0), size: (10.0, 8.0), ridge: (6.0, 6.0), \
                         drop: 4.0, lip: 0.5, hips: Some((3.0, 4.0, 2.0)))";
    const SHED: &str = "Shed(at: (0.0, 0.0), size: (4.0, 4.0), top: (4.0, 2.0), thickness: 0.5)";
    const CHIMNEY: &str = "Mass(at: (0.0, 0.0), size: (2.0, 2.0), from: 4.0, height: 9.0)";

    fn near(got: f32, wanted: f32) {
        assert!((got - wanted).abs() < 0.01, "{got} {wanted}");
    }

    #[spec]
    fn sweeping_against_shapes() {
        given("a wall with a height", || {
            when("the camera sweeps into it", || {
                let clear = reach(WALL, (0.0, 1.0, 5.0), (0.0, 1.0, -5.0));

                test("it stops the sphere's radius short", || {
                    near(clear, 3.5);
                });
            });

            when("the camera sweeps over it", || {
                let clear = reach(WALL, (0.0, 3.6, 5.0), (0.0, 3.6, -5.0));

                test("nothing stops it", || {
                    near(clear, 10.0);
                });
            });

            when("the camera sweeps along its face", || {
                let clear = reach(WALL, (-5.0, 1.0, 1.6), (5.0, 1.0, 1.6));

                test("nothing stops it", || {
                    near(clear, 10.0);
                });
            });
        });

        given("walls with no height and steps", || {
            let low = "Wall(at: (0.0, 0.0), size: (4.0, 2.0)), \
                       Step(at: (0.0, 0.0), size: (4.0, 2.0), height: 0.5)";

            when("the camera sweeps through them", || {
                let clear = reach(low, (0.0, 0.2, 5.0), (0.0, 0.2, -5.0));

                test("nothing stops it", || {
                    near(clear, 10.0);
                });
            });
        });

        given("a chimney in the air", || {
            when("the camera sweeps into it", || {
                let clear = reach(CHIMNEY, (0.0, 5.0, 5.0), (0.0, 5.0, -5.0));

                test("it stops short", || {
                    near(clear, 3.5);
                });
            });

            when("the camera sweeps under it", || {
                let clear = reach(CHIMNEY, (0.0, 3.0, 5.0), (0.0, 3.0, -5.0));

                test("nothing stops it", || {
                    near(clear, 10.0);
                });
            });
        });

        given("a round post", || {
            let post = "Round(at: (1.0, 0.0), radius: 1.0, from: 0.0, height: 4.0)";

            when("the camera sweeps into it from two sides", || {
                let along = reach(post, (6.0, 1.0, 0.0), (-4.0, 1.0, 0.0));
                let across = reach(post, (1.0, 1.0, 5.0), (1.0, 1.0, -5.0));

                test("it stops the same way short of each", || {
                    near(along, 3.5);
                    near(across, 3.5);
                });
            });

            when("the camera passes the corner of the box around it", || {
                let clear = reach(post, (2.45, 1.0, 5.0), (2.45, 1.0, 0.9));

                test("it isn't stopped there", || {
                    assert!(clear > 4.09, "{clear}");
                });
            });
        });

        given("a gabled roof with hipped ends", || {
            when("the camera sweeps down onto the ridge", || {
                let clear = reach(GABLE, (0.0, 9.0, 0.0), (0.0, 4.0, 0.0));

                test("it stops above the ridge", || {
                    near(clear, 2.29);
                });
            });

            when("the camera sweeps down onto a slope", || {
                let clear = reach(GABLE, (0.0, 9.0, 2.0), (0.0, 1.0, 2.0));

                test("it stops above the slope there", || {
                    near(clear, 4.29);
                });
            });

            when("the camera sweeps up from under the eaves", || {
                let clear = reach(GABLE, (0.0, 0.0, 3.5), (0.0, 5.0, 3.5));

                test("it stops under them", || {
                    near(clear, 1.0);
                });
            });

            when("the camera sweeps down past a hipped end", || {
                let low = reach(GABLE, (-4.5, 9.0, 0.0), (-4.5, 3.0, 0.0));
                let high = reach(GABLE, (4.5, 9.0, 0.0), (4.5, 3.0, 0.0));

                test("each end is cut to its own height", || {
                    near(low, 9.0 - 3.75 - 0.9);
                    near(high, 9.0 - 4.5 - 0.71);
                });
            });
        });

        given("a roof that's only a shell", || {
            let shell = "Gable(at: (0.0, 0.0), size: (2.0, 8.0), ridge: (6.0, 6.0), \
                         drop: 4.0, lip: 0.5, shell: Some(1.0))";

            when("the camera sweeps up under either slope", || {
                let south = reach(shell, (0.0, 0.0, 2.0), (0.0, 6.0, 2.0));
                let north = reach(shell, (0.0, 0.0, -2.0), (0.0, 6.0, -2.0));

                test("it gets up to the underside there", || {
                    near(south, 2.29);
                    near(north, 2.29);
                });
            });

            when("the camera sweeps down onto it", || {
                let clear = reach(shell, (0.0, 9.0, 2.0), (0.0, 0.0, 2.0));

                test("it stops on top of it", || {
                    near(clear, 4.29);
                });
            });
        });

        given("a roof with one slope", || {
            when("the camera sweeps down onto it", || {
                let high = reach(SHED, (-1.0, 9.0, 0.0), (-1.0, 0.0, 0.0));
                let low = reach(SHED, (1.0, 9.0, 0.0), (1.0, 0.0, 0.0));

                test("it stops higher at the high side", || {
                    near(low - high, 1.0);
                });
            });

            when("the camera sweeps up from under it", || {
                let clear = reach(SHED, (0.0, 0.0, 0.0), (0.0, 6.0, 0.0));

                test("it stops under its thickness", || {
                    near(clear, 1.94);
                });
            });
        });

        given("a wall on a part that's turned and twice the size", || {
            let turn = core::f32::consts::FRAC_PI_2;
            let blockers = CameraBlockers::new(&zone(turn, 2.0, WALL));

            when("the camera sweeps into its long side", || {
                let clear =
                    blockers.clear_distance(beside(8.0, 5.0, 1.0), beside(-8.0, 5.0, 1.0), 0.5);

                test("it meets the turned, larger face", || {
                    near(clear, 5.5);
                });
            });
        });
    }

    #[spec]
    fn finding_room() {
        given("a wall with a height", || {
            let blockers = CameraBlockers::new(&zone(0.0, 1.0, WALL));

            when("a point is just inside one face", || {
                let free = blockers.free(beside(0.0, 1.0, 1.2), 0.5);

                test("it leaves by that face", || {
                    assert!(free.distance(beside(0.0, 1.0, 1.5)) < 0.01, "{free}");
                });
            });

            when("a point is just under its top", || {
                let free = blockers.free(beside(0.0, 2.9, 0.2), 0.5);

                test("it leaves by a side, not over the top", || {
                    assert!(free.distance(beside(0.0, 2.9, 1.5)) < 0.01, "{free}");
                });
            });

            when("a point is clear of it", || {
                let at = beside(0.0, 1.0, 2.0);

                test("it isn't moved", || {
                    assert_eq!(blockers.free(at, 0.5), at);
                });
            });
        });

        given("a roof's eaves", || {
            let blockers = CameraBlockers::new(&zone(0.0, 1.0, GABLE));

            when("a jump takes the focus just into them", || {
                let free = blockers.free(beside(0.0, 1.3, 3.0), 0.5);

                test("it comes back down", || {
                    assert!(free.distance(beside(0.0, 1.0, 3.0)) < 0.01, "{free}");
                });
            });
        });
    }

    #[spec]
    fn leaving_walking_alone() {
        given("a building with and without what blocks the camera", || {
            let walked = "Wall(at: (0.0, 0.0), size: (4.0, 2.0)), \
                          Step(at: (0.0, 1.5), size: (2.0, 1.0), height: 0.4)";
            let plain = zone(0.3, 1.0, walked);
            let tall = walked.replacen("2.0))", "2.0), height: Some(3.0))", 1);
            let blocking = zone(0.3, 1.0, &format!("{tall}, {GABLE}, {SHED}, {CHIMNEY}"));

            when("bodies stand all over it", || {
                let bodies = (-30..30).flat_map(|x| (-30..30).map(move |z| (x, z)));
                let bodies: Vec<Vec2> = bodies
                    .map(|(x, z)| Vec2::new(20.0, 30.0) + Vec2::new(x as f32, z as f32) * 0.2)
                    .collect();

                test("they're pushed, raised, and built over alike", || {
                    for at in bodies {
                        assert_eq!(plain.push_out(at, 0.4), blocking.push_out(at, 0.4));
                        assert_eq!(plain.ground_height(at), blocking.ground_height(at));
                        assert_eq!(plain.is_built_on(at), blocking.is_built_on(at));
                    }
                });
            });
        });

        given("a part that lists only what blocks the camera", || {
            let trunk = "Round(at: (0.5, 0.0), radius: 1.0, from: 0.0, height: 4.0)";
            let plain = zone(0.3, 1.0, "");
            let blocking = zone(0.3, 1.0, &format!("{trunk}, {CHIMNEY}"));

            when("bodies stand all over it", || {
                let bodies = (-30..30).flat_map(|x| (-30..30).map(move |z| (x, z)));
                let bodies: Vec<Vec2> = bodies
                    .map(|(x, z)| Vec2::new(20.0, 30.0) + Vec2::new(x as f32, z as f32) * 0.2)
                    .collect();

                test("its circles stop them as they did", || {
                    let middle = Vec2::new(20.1, 30.0);
                    assert_ne!(plain.push_out(middle, 0.4), middle);
                    for at in bodies {
                        assert_eq!(plain.push_out(at, 0.4), blocking.push_out(at, 0.4));
                        assert_eq!(plain.is_built_on(at), blocking.is_built_on(at));
                    }
                });
            });
        });

        given("a part with only a chimney", || {
            let zone = zone(0.0, 1.0, CHIMNEY);

            when("a body walks into the part", || {
                let at = Vec2::new(20.5, 30.0);

                test("its footprint still stops them", || {
                    assert_ne!(zone.push_out(at, 0.4), at);
                });
            });
        });
    }
}
