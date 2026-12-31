//! What players can't walk through or can stand on, sorted into a grid so that a move only checks
//! what's nearby, however many solid things the world holds.

use bevy::math::ops;
use bevy::prelude::*;
use std::cmp::Ordering;
use std::collections::HashMap;

/// How wide one square of the grid is.
const CELL_SIZE: f32 = 8.0;

/// A circle on the XZ plane that players can't walk through.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub center: Vec2,
    pub radius: f32,
}

/// How far a step's height falls away for each meter past its edge. It's a short slope, so that a
/// body walks up a step over a few ticks instead of popping onto it.
const STEP_SLOPE: f32 = 1.25;
/// How far past a step's edge its slope can run.
const STEP_RUN: f32 = 0.5;
/// How many times walls are tried again, for a push out of one that leads into another.
const WALL_PASSES: usize = 4;

/// An upright box on the XZ plane, turned about the vertical.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub center: Vec2,
    /// Half its size along its own axes.
    half: Vec2,
    /// Where its own X axis points. Its Z axis is a quarter turn from that.
    across: Vec2,
}

impl Block {
    /// A box of a size along its own X and Z, turned the way a model is turned by the same yaw.
    pub fn new(center: Vec2, size: Vec2, turn: f32) -> Self {
        let (sin, cos) = ops::sin_cos(turn);
        Self {
            center,
            half: size * 0.5,
            across: Vec2::new(cos, -sin),
        }
    }

    pub fn corners(&self) -> [Vec2; 4] {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, z)| self.outside(self.half * Vec2::new(x, z)))
    }

    pub fn contains(&self, at: Vec2) -> bool {
        self.local(at).abs().cmple(self.half).all()
    }

    /// How far a point is from it, or zero from inside.
    pub fn distance(&self, at: Vec2) -> f32 {
        let local = self.local(at);
        local.distance(local.clamp(-self.half, self.half))
    }

    fn along(&self) -> Vec2 {
        Vec2::new(-self.across.y, self.across.x)
    }

    /// A point of the world, along the box's own axes from its center.
    fn local(&self, at: Vec2) -> Vec2 {
        let offset = at - self.center;
        Vec2::new(offset.dot(self.across), offset.dot(self.along()))
    }

    /// The point of the world at a place along the box's own axes.
    fn outside(&self, local: Vec2) -> Vec2 {
        self.center + self.across * local.x + self.along() * local.y
    }

    /// Half the size of the smallest unturned box that holds it.
    fn reach(&self) -> Vec2 {
        self.across.abs() * self.half.x + self.along().abs() * self.half.y
    }

    /// Moves a circle out of it. From inside, it leaves by the nearest side.
    fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        let local = self.local(at);
        let nearest = local.clamp(-self.half, self.half);
        let offset = local - nearest;
        if offset != Vec2::ZERO {
            return match offset.length_squared() < radius * radius {
                true => self.outside(nearest + offset.normalize() * radius),
                false => at,
            };
        }
        let depth = self.half - local.abs();
        let clear = |half: f32, side: f32| (half + radius).copysign(side);
        self.outside(if depth.x <= depth.y {
            Vec2::new(clear(self.half.x, local.x), local.y)
        } else {
            Vec2::new(local.x, clear(self.half.y, local.y))
        })
    }

    /// Everything that orders boxes, so that the order they're given in can't matter.
    fn key(&self) -> [f32; 6] {
        let (center, half, across) = (self.center, self.half, self.across);
        [center.x, center.y, half.x, half.y, across.x, across.y]
    }
}

/// Every solid thing in a world.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Solids {
    all: Vec<Solid>,
    /// How high each of `all` rises in the world. One with no top is endlessly high.
    tops: Vec<f32>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    walls: Vec<Block>,
    wall_cells: HashMap<(i32, i32), Vec<u32>>,
    /// How far the deepest point of any wall is from its nearest side.
    deepest_wall: f32,
}

impl Solids {
    pub fn new(all: Vec<Solid>) -> Self {
        Self::with_tops(
            all.into_iter()
                .map(|solid| (solid, f32::INFINITY))
                .collect(),
        )
    }

    /// Each circle comes with how high its top is in the world, for [`Solids::push_out_over`].
    pub fn with_tops(topped: Vec<(Solid, f32)>) -> Self {
        let (all, tops): (Vec<Solid>, Vec<f32>) = topped.into_iter().unzip();
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, solid) in all.iter().enumerate() {
            for cell in cells_within(solid.center, solid.radius) {
                cells.entry(cell).or_default().push(index as u32);
            }
        }
        Self {
            all,
            tops,
            cells,
            ..Self::default()
        }
    }

    /// Adds the boxes that players can't walk through either.
    pub fn with_walls(mut self, mut walls: Vec<Block>) -> Self {
        walls.sort_by(|a, b| {
            let pairs = a.key().into_iter().zip(b.key());
            let mut unequal = pairs.map(|(a, b)| a.total_cmp(&b));
            unequal
                .find(|order| order.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        for (index, wall) in walls.iter().enumerate() {
            for cell in cells_across(wall.center - wall.reach(), wall.center + wall.reach()) {
                self.wall_cells.entry(cell).or_default().push(index as u32);
            }
        }
        self.deepest_wall = walls
            .iter()
            .map(|wall| wall.half.min_element())
            .fold(0.0, f32::max);
        self.walls = walls;
        self
    }

    pub fn all(&self) -> &[Solid] {
        &self.all
    }

    /// Moves a circle out of anything solid, and returns its new center. Solids are always
    /// tried in the same order, so the client and server get the same answer.
    pub fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        self.push_out_over(at, radius, f32::NEG_INFINITY)
    }

    /// [`Solids::push_out`], passing over any circle whose top is no higher than `reach`.
    pub fn push_out_over(&self, at: Vec2, radius: f32, reach: f32) -> Vec2 {
        self.push_out_of_walls(self.push_out_of_circles(at, radius, reach), radius)
    }

    fn push_out_of_walls(&self, at: Vec2, radius: f32) -> Vec2 {
        // From deep inside, a push goes this far, and it can lead on to one more.
        let reach = radius + 2.0 * (self.deepest_wall + radius);
        let nearby = nearby(&self.wall_cells, at, reach);
        let mut at = at;
        for _ in 0..WALL_PASSES {
            let moved = nearby.iter().fold(at, |at, &index| {
                self.walls[index as usize].push_out(at, radius)
            });
            if moved == at {
                break;
            }
            at = moved;
        }
        at
    }

    /// The same as trying every circle once, in order. A circle that overlaps the body is held by a
    /// cell that the body touches, so only those are looked at, and they're gathered again after
    /// each push.
    fn push_out_of_circles(&self, mut at: Vec2, radius: f32, reach: f32) -> Vec2 {
        let mut next = 0;
        loop {
            let near = nearby(&self.cells, at, radius + REACH_SLACK);
            let pushed = near
                .into_iter()
                .filter(|&index| index >= next)
                .find_map(|index| {
                    let solid = self.all[index as usize];
                    let offset = at - solid.center;
                    let apart = solid.radius + radius;
                    let blocks = self.tops[index as usize] > reach + REACH_SLACK;
                    (blocks && offset.length_squared() < apart * apart).then(|| {
                        let out = offset.try_normalize().unwrap_or(Vec2::X) * apart;
                        (index + 1, solid.center + out)
                    })
                });
            let Some((after, out)) = pushed else {
                return at;
            };
            (next, at) = (after, out);
        }
    }
}

/// The flat tops that players stand on, sorted into the same kind of grid as what's solid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Steps {
    all: Vec<(Block, f32)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
}

impl Steps {
    /// Each box comes with how high its top is in the world.
    pub fn new(all: Vec<(Block, f32)>) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, (step, _)) in all.iter().enumerate() {
            let reach = step.reach() + Vec2::splat(STEP_RUN);
            for cell in cells_across(step.center - reach, step.center + reach) {
                cells.entry(cell).or_default().push(index as u32);
            }
        }
        Self { all, cells }
    }

    /// How high a body stands on the ground at a point, given how high the ground itself is.
    pub fn raise(&self, at: Vec2, ground: f32) -> f32 {
        let cell = (at / CELL_SIZE).floor().as_ivec2();
        let Some(near) = self.cells.get(&(cell.x, cell.y)) else {
            return ground;
        };
        near.iter().fold(ground, |ground, &index| {
            let (step, top) = self.all[index as usize];
            let past = step.distance(at);
            if past <= STEP_RUN {
                ground.max(top - past * STEP_SLOPE)
            } else {
                ground
            }
        })
    }
}

/// Keeps a top that's exactly in reach from being missed by rounding.
const REACH_SLACK: f32 = 0.001;

/// What has a top, which a body walks or jumps over if its feet get high enough. Boxes push a
/// body out from here. Circles are pushed out of by [`Solids`], and are here to be stood on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LowSolids {
    all: Vec<(Block, f32)>,
    cells: HashMap<(i32, i32), Vec<u32>>,
    rounds: Vec<(Solid, f32)>,
    round_cells: HashMap<(i32, i32), Vec<u32>>,
    /// How far the deepest point of any box is from its nearest side.
    deepest: f32,
}

impl LowSolids {
    /// Each box comes with how high its top is in the world.
    pub fn new(mut all: Vec<(Block, f32)>) -> Self {
        all.sort_by(|a, b| {
            let pairs = a.0.key().into_iter().chain([a.1]);
            let mut unequal = pairs.zip(b.0.key().into_iter().chain([b.1]));
            unequal
                .find(|(a, b)| a != b)
                .map_or(Ordering::Equal, |(a, b)| a.total_cmp(&b))
        });
        let mut cells: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
        for (index, (block, _)) in all.iter().enumerate() {
            for cell in cells_across(block.center - block.reach(), block.center + block.reach()) {
                cells.entry(cell).or_default().push(index as u32);
            }
        }
        let deepest = all
            .iter()
            .map(|(b, _)| b.half.min_element())
            .fold(0.0, f32::max);
        Self {
            all,
            cells,
            deepest,
            ..Self::default()
        }
    }

    /// Adds the circles that have tops.
    pub fn with_rounds(mut self, rounds: Vec<(Solid, f32)>) -> Self {
        for (index, (round, _)) in rounds.iter().enumerate() {
            for cell in cells_within(round.center, round.radius) {
                self.round_cells.entry(cell).or_default().push(index as u32);
            }
        }
        self.rounds = rounds;
        self
    }

    /// Moves a circle out of every box whose top is above `reach`.
    pub fn push_out(&self, at: Vec2, radius: f32, reach: f32) -> Vec2 {
        // From deep inside, a push goes this far, and it can lead on to one more.
        let near = nearby(&self.cells, at, radius + 2.0 * (self.deepest + radius));
        let mut at = at;
        for _ in 0..WALL_PASSES {
            let moved = near.iter().fold(at, |at, &index| {
                let (block, top) = self.all[index as usize];
                match top > reach + REACH_SLACK {
                    true => block.push_out(at, radius),
                    false => at,
                }
            });
            if moved == at {
                break;
            }
            at = moved;
        }
        at
    }

    /// What a body with its feet this high stands on, given how high the ground itself is.
    pub fn footing(&self, at: Vec2, radius: f32, feet: f32, step: f32, ground: f32) -> f32 {
        let raise = |ground: f32, past: f32, top: f32| {
            if past < radius && top <= feet + step + REACH_SLACK {
                ground.max(top - past * step / radius)
            } else {
                ground
            }
        };
        let near = cells_within(at, radius);
        near.fold(ground, |ground, cell| {
            let boxes = self.cells.get(&cell).into_iter().flatten();
            let ground = boxes.fold(ground, |ground, &index| {
                let (block, top) = self.all[index as usize];
                raise(ground, block.distance(at), top)
            });
            let rounds = self.round_cells.get(&cell).into_iter().flatten();
            rounds.fold(ground, |ground, &index| {
                let (round, top) = self.rounds[index as usize];
                raise(
                    ground,
                    (at.distance(round.center) - round.radius).max(0.0),
                    top,
                )
            })
        })
    }
}

/// The things in the cells that a circle could touch, in the order they're held.
fn nearby(cells: &HashMap<(i32, i32), Vec<u32>>, at: Vec2, radius: f32) -> Vec<u32> {
    let mut nearby: Vec<u32> = cells_within(at, radius)
        .filter_map(|cell| cells.get(&cell))
        .flatten()
        .copied()
        .collect();
    nearby.sort_unstable();
    nearby.dedup();
    nearby
}

/// Every cell that a circle could touch.
fn cells_within(center: Vec2, radius: f32) -> impl Iterator<Item = (i32, i32)> {
    cells_across(center - Vec2::splat(radius), center + Vec2::splat(radius))
}

/// Every cell that a rectangle could touch.
fn cells_across(low: Vec2, high: Vec2) -> impl Iterator<Item = (i32, i32)> {
    let low = (low / CELL_SIZE).floor().as_ivec2();
    let high = (high / CELL_SIZE).floor().as_ivec2();
    (low.x..=high.x).flat_map(move |x| (low.y..=high.y).map(move |z| (x, z)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    /// Checks every solid in turn, which is what the grid has to match.
    fn push_out_of_all(all: &[Solid], at: Vec2, radius: f32) -> Vec2 {
        all.iter().fold(at, |at, solid| {
            let offset = at - solid.center;
            let reach = solid.radius + radius;
            if offset.length_squared() < reach * reach {
                solid.center + offset.try_normalize().unwrap_or(Vec2::X) * reach
            } else {
                at
            }
        })
    }

    /// A repeatable spread of points, about 40 meters across.
    fn spread(count: u32) -> impl Iterator<Item = Vec2> {
        (0..count).map(move |index| {
            let turn = index as f32 * 2.399;
            Vec2::from_angle(turn) * (index as f32).sqrt() * 20.0 / (count as f32).sqrt()
        })
    }

    /// Circles of every size crowded together, with one far off that's wider than all the rest
    /// are spread, and every third one with a top.
    fn crowd() -> Vec<(Solid, f32)> {
        let crowd = spread(400).enumerate().map(|(index, center)| {
            let radius = 0.2 + (index % 11) as f32 * 0.25;
            let top = match index % 3 {
                0 => 1.0 + (index % 5) as f32,
                _ => f32::INFINITY,
            };
            (Solid { center, radius }, top)
        });
        let city = Solid {
            center: Vec2::new(505.0, 0.0),
            radius: 500.0,
        };
        crowd.chain([(city, f32::INFINITY)]).collect()
    }

    #[spec]
    fn pushing_out_past_tops() {
        given("a crowd of circles beside a huge one", || {
            let topped = crowd();
            let solids = Solids::with_tops(topped.clone());

            when("bodies are pushed out from all over it", || {
                test(
                    "each lands bit for bit where trying every circle would put it",
                    || {
                        for reach in [f32::NEG_INFINITY, 2.0, 4.0] {
                            let blocking = topped.iter().filter(|(_, top)| *top > reach);
                            let all: Vec<Solid> = blocking.map(|(solid, _)| *solid).collect();
                            for at in spread(900).map(|at| at * 1.3) {
                                let fast = solids.push_out_over(at, 0.4, reach);
                                let every = push_out_of_all(&all, at, 0.4);
                                assert_eq!(fast.to_array(), every.to_array(), "{at}");
                            }
                        }
                    },
                );
            });
        });

        given("a stump", || {
            let stump = Solid {
                center: Vec2::ZERO,
                radius: 1.0,
            };
            let solids = Solids::with_tops(vec![(stump, 2.0)]);
            let footing = LowSolids::default().with_rounds(vec![(stump, 2.0)]);
            let at = Vec2::new(0.5, 0.0);

            when("the reach is below its top", || {
                test("it pushes as it would with none", || {
                    assert_eq!(solids.push_out_over(at, 0.4, 1.9), solids.push_out(at, 0.4));
                    assert_ne!(solids.push_out(at, 0.4), at);
                });
            });

            when("the reach is its top or higher", || {
                test("it lets a body in", || {
                    assert_eq!(solids.push_out_over(at, 0.4, 2.0), at);
                });
            });

            when("a body's feet are within a step of its top", || {
                test("they stand on it, and ease off round its edge", || {
                    assert_eq!(footing.footing(at, 0.4, 1.8, 0.4, 0.0), 2.0);
                    let past = footing.footing(Vec2::new(1.2, 0.0), 0.4, 1.8, 0.4, 0.0);
                    assert!((past - 1.8).abs() < 0.001, "{past}");
                    assert_eq!(
                        footing.footing(Vec2::new(1.5, 0.0), 0.4, 1.8, 0.4, 0.0),
                        0.0
                    );
                });
            });
        });
    }

    #[spec]
    fn pushing_out() {
        given("a single solid", || {
            let solids = Solids::new(vec![Solid {
                center: Vec2::new(10.0, 0.0),
                radius: 1.0,
            }]);

            when("a body walks into it", || {
                let pushed = solids.push_out(Vec2::new(9.5, 0.0), 0.5);

                test("it ends up touching the edge", || {
                    assert_eq!(pushed, Vec2::new(8.5, 0.0));
                });
            });

            when("a body stands exactly at its center", || {
                let pushed = solids.push_out(Vec2::new(10.0, 0.0), 0.5);

                test("it still gets pushed out", || {
                    assert_eq!(pushed, Vec2::new(11.5, 0.0));
                });
            });

            when("a body walks past it", || {
                let beside = Vec2::new(5.0, 0.0);

                test("it isn't moved", || {
                    assert_eq!(solids.push_out(beside, 0.5), beside);
                });
            });

            when("a body touches it from the next grid cell", || {
                let touching = Vec2::new(8.4, 0.0);
                let across = Solids::new(vec![Solid {
                    center: Vec2::new(7.9, 0.0),
                    radius: 0.1,
                }]);

                test("it's still found", || {
                    assert_ne!(across.push_out(touching, 0.5), touching);
                });
            });
        });

        given("a large solid that spans many grid cells", || {
            let solids = Solids::new(vec![Solid {
                center: Vec2::ZERO,
                radius: 30.0,
            }]);

            when("a body walks into its far edge", || {
                let pushed = solids.push_out(Vec2::new(29.0, 0.0), 0.5);

                test("it's pushed out", || {
                    assert_eq!(pushed, Vec2::new(30.5, 0.0));
                });
            });
        });

        given("a crowd of solids", || {
            let all: Vec<Solid> = spread(400)
                .map(|center| Solid {
                    center,
                    radius: 0.9,
                })
                .collect();
            let solids = Solids::new(all.clone());

            when("bodies stand all over it", || {
                let bodies: Vec<Vec2> = spread(3000).map(|at| at * 1.1).collect();

                test(
                    "the grid gives the same answer as checking everything",
                    || {
                        for at in bodies {
                            assert_eq!(solids.push_out(at, 0.4), push_out_of_all(&all, at, 0.4));
                        }
                    },
                );
            });
        });

        given("no solids", || {
            let solids = Solids::default();

            when("a body moves", || {
                let at = Vec2::new(3.0, 4.0);

                test("it isn't moved", || {
                    assert_eq!(solids.push_out(at, 0.5), at);
                });
            });
        });
    }

    /// A box 4 by 2 m, turned a quarter of the way to square so that no side is along an axis.
    fn turned() -> Block {
        Block::new(Vec2::new(20.0, 5.0), Vec2::new(4.0, 2.0), 0.4)
    }

    /// A point along the turned box's own axes, the way a model turned by the same yaw places it.
    fn beside(x: f32, z: f32) -> Vec2 {
        let turned = Quat::from_rotation_y(0.4) * Vec3::new(x, 0.0, z);
        Vec2::new(20.0, 5.0) + turned.xz()
    }

    #[spec]
    fn pushing_out_of_walls() {
        given("a turned box", || {
            let solids = Solids::default().with_walls(vec![turned()]);
            let pushed = |x, z| solids.push_out(beside(x, z), 0.5);

            when("a body walks into any side", || {
                let sides = [
                    (pushed(2.2, 0.3), beside(2.5, 0.3)),
                    (pushed(-2.2, 0.3), beside(-2.5, 0.3)),
                    (pushed(1.0, 1.2), beside(1.0, 1.5)),
                    (pushed(1.0, -1.2), beside(1.0, -1.5)),
                ];

                test("it ends up touching that side", || {
                    for (got, wanted) in sides {
                        assert!(got.distance(wanted) < 0.001, "{got} {wanted}");
                    }
                });
            });

            when("a body walks into a corner", || {
                let got = pushed(2.2, 1.2);

                test("it's pushed straight away from the corner", || {
                    let corner = beside(2.0, 1.0);
                    assert!((got.distance(corner) - 0.5).abs() < 0.001, "{got}");
                    assert!(got.distance(beside(2.354, 1.354)) < 0.001, "{got}");
                });
            });

            when("a body is inside it", || {
                let got = pushed(1.0, -0.6);
                let middle = pushed(0.0, 0.0);

                test("it leaves by the nearest side", || {
                    assert!(got.distance(beside(1.0, -1.5)) < 0.001, "{got}");
                    assert!(middle.distance(beside(0.0, 1.5)) < 0.001, "{middle}");
                });
            });

            when("a body passes clear of a corner", || {
                let at = beside(2.4, 1.4);

                test("it isn't moved", || {
                    assert_eq!(solids.push_out(at, 0.5), at);
                });
            });
        });

        given("overlapping boxes, given in either order", || {
            let other = Block::new(beside(2.0, 1.5), Vec2::new(2.0, 3.0), 0.4);
            let one = Solids::default().with_walls(vec![turned(), other]);
            let two = Solids::default().with_walls(vec![other, turned()]);

            when("bodies stand all over them", || {
                let bodies: Vec<Vec2> =
                    spread(2000).map(|at| at * 0.3 + beside(1.0, 0.5)).collect();

                test("both give the same answer, clear of both boxes", || {
                    for at in bodies {
                        let got = one.push_out(at, 0.4);
                        assert_eq!(got, two.push_out(at, 0.4));
                        let clear = turned().distance(got).min(other.distance(got));
                        assert!(clear > 0.39, "{at} {got}");
                    }
                });
            });
        });
    }

    #[spec]
    fn standing_on_steps() {
        given("a step half a meter high on flat ground", || {
            let steps = Steps::new(vec![(turned(), 0.5)]);

            when("a body stands on it", || {
                let height = steps.raise(beside(1.9, -0.9), 0.0);

                test("it's at the top", || {
                    assert_eq!(height, 0.5);
                });
            });

            when("a body is just past its edge", || {
                let height = steps.raise(beside(2.2, 0.0), 0.0);

                test("it's on the slope up to the top", || {
                    assert!((height - 0.25).abs() < 0.001, "{height}");
                });
            });

            when("a body is well clear of it", || {
                let height = steps.raise(beside(3.0, 0.0), 0.0);

                test("it's on the ground", || {
                    assert_eq!(height, 0.0);
                });
            });

            when("the ground is higher than its top", || {
                let height = steps.raise(beside(0.0, 0.0), 0.8);

                test("the ground wins", || {
                    assert_eq!(height, 0.8);
                });
            });
        });
    }
}
