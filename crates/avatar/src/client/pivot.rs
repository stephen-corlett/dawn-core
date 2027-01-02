//! Notices when a running body turns sharply, so that it can plant a foot and push off the new
//! way. It only shows: the simulation has already turned the body, and never waits for this.

use bevy::math::ops;
use bevy::prelude::*;
use core::f32::consts::{FRAC_PI_2, PI, TAU};

/// When a turn is sharp enough to pivot on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PivotConfig {
    /// The smallest turn that's a pivot, in radians. Anything gentler only leans.
    pub sharp: f32,
    /// A turn past this, in radians, is one right back.
    pub back: f32,
    /// A body must be going at least this share of normal run speed, before and after.
    pub speed: f32,
    /// A turn must last this long to count, so that a correction from the server doesn't.
    pub notice_secs: f32,
    /// How long the clips last.
    pub secs: f32,
}

/// Which way a body pivots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum PivotTurn {
    #[default]
    Left,
    Right,
    BackLeft,
    BackRight,
}

impl PivotTurn {
    /// The turn for an angle, where left is positive.
    fn new(angle: f32, config: &PivotConfig) -> Self {
        match (angle > 0.0, angle.abs() > config.back) {
            (true, false) => Self::Left,
            (false, false) => Self::Right,
            (true, true) => Self::BackLeft,
            (false, true) => Self::BackRight,
        }
    }

    pub(super) fn is_left(self) -> bool {
        matches!(self, Self::Left | Self::BackLeft)
    }
}

/// The pivot a body is showing.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Pivot {
    /// Counts the body's pivots, to tell one from the next.
    pub number: u32,
    pub turn: PivotTurn,
    /// How far into the pivot to show, in seconds.
    pub secs: f32,
    pub active: bool,
    /// Whether the last one played to its end, so that a run can carry on from it.
    pub finished: bool,
    /// The way the pivot goes, as an angle about the vertical.
    heading: f32,
    /// How long a turn has looked sharp.
    sharp_for: f32,
    /// How long the body has looked too slow to pivot.
    slow_for: f32,
    /// The way the body was going a frame ago, as an angle about the vertical.
    last: f32,
}

/// The way a velocity points, as an angle about the vertical. Left is positive.
fn heading(velocity: Vec2) -> f32 {
    ops::atan2(-velocity.x, -velocity.y)
}

/// The shortest way round from one heading to another.
fn between(from: f32, to: f32) -> f32 {
    (to - from + PI).rem_euclid(TAU) - PI
}

impl Pivot {
    /// Starts, carries on, or ends a pivot. `going` is where the simulation is taking the body,
    /// and `speed` is how fast it has been running. A body that isn't `able` never pivots.
    pub(super) fn follow(
        &mut self,
        facing: Quat,
        going: Vec2,
        speed: f32,
        able: bool,
        run_speed: f32,
        config: &PivotConfig,
        delta_secs: f32,
    ) {
        let fast = config.speed * run_speed;
        let slow = going.length() < fast;
        // A frame that straddles a turn right back sees hardly any movement, which isn't a stop.
        if !able || (slow && !(self.active && self.slow_for < config.notice_secs)) {
            self.active = false;
            self.finished = false;
            self.sharp_for = 0.0;
            self.slow_for = 0.0;
            return;
        }
        self.slow_for = if slow {
            self.slow_for + delta_secs
        } else {
            0.0
        };
        if self.active {
            // A body that runs faster leaves its planted foot behind sooner.
            self.secs += delta_secs * (going.length() / run_speed).min(1.5);
            if self.secs >= config.secs {
                self.active = false;
                self.finished = true;
            }
        }
        if slow {
            return;
        }

        let to = heading(going);
        // A frame that straddles a turn also sees a way between the old and the new, which the
        // body never really goes.
        let steady = between(self.last, to).abs() < config.sharp / 2.0;
        self.last = to;
        let from = match self.active {
            true => self.heading,
            false => heading((facing * Vec3::NEG_Z).xz()),
        };
        let angle = between(from, to);
        // A body that turns right back slows for a moment in between, so only its speed when the
        // turn began counts.
        let crawling = speed < fast && !self.active && self.sharp_for == 0.0;
        if angle.abs() < config.sharp || crawling {
            self.sharp_for = 0.0;
            if self.active && steady {
                self.heading = to;
            }
            return;
        }
        self.sharp_for += delta_secs;
        if self.sharp_for < config.notice_secs {
            return;
        }
        *self = Self {
            number: self.number.wrapping_add(1),
            turn: PivotTurn::new(angle, config),
            secs: self.sharp_for,
            active: true,
            finished: false,
            heading: to,
            sharp_for: 0.0,
            slow_for: 0.0,
            last: to,
        };
    }

    /// Turns a body towards the way its pivot goes, always round the side the clip shows.
    pub(super) fn swivel(&self, rotation: Quat, smoothing: f32, delta_secs: f32) -> Quat {
        let mut left = between(heading((rotation * Vec3::NEG_Z).xz()), self.heading);
        if self.turn.is_left() && left < -FRAC_PI_2 {
            left += TAU;
        } else if !self.turn.is_left() && left > FRAC_PI_2 {
            left -= TAU;
        }
        Quat::from_rotation_y(left * (1.0 - ops::exp(-smoothing * delta_secs))) * rotation
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    const CONFIG: PivotConfig = PivotConfig {
        sharp: 1.0,
        back: 2.1,
        speed: 0.5,
        notice_secs: 0.02,
        secs: 0.4,
    };
    const RUN: f32 = 6.0;
    const FRAME_SECS: f32 = 1.0 / 60.0;

    /// A body facing negative Z, which then goes this way for a few frames.
    struct Runner {
        pivot: Pivot,
        rotation: Quat,
    }

    impl Runner {
        fn new() -> Self {
            Self {
                pivot: Pivot::default(),
                rotation: Quat::IDENTITY,
            }
        }

        fn go(&mut self, going: Vec2, frames: u32) {
            self.go_while(going, frames, true);
        }

        fn go_while(&mut self, going: Vec2, frames: u32, able: bool) {
            for _ in 0..frames {
                let pivot = &mut self.pivot;
                pivot.follow(self.rotation, going, RUN, able, RUN, &CONFIG, FRAME_SECS);
                if self.pivot.active {
                    self.rotation = self.pivot.swivel(self.rotation, 12.0, FRAME_SECS);
                }
            }
        }
    }

    /// The pivot a body shows after turning to go this way for a few frames.
    fn pivot_to(going: Vec2) -> Option<PivotTurn> {
        let mut runner = Runner::new();
        runner.go(going, 3);
        runner.pivot.active.then_some(runner.pivot.turn)
    }

    #[spec]
    fn starting_a_pivot() {
        given("a body running along negative Z", || {
            when("it turns only a little", || {
                test("it doesn't pivot", || {
                    assert_eq!(pivot_to(Vec2::new(3.0, -5.0)), None);
                });
            });

            when("it turns to the side", || {
                test("it pivots that way", || {
                    assert_eq!(pivot_to(Vec2::NEG_X * RUN), Some(PivotTurn::Left));
                    assert_eq!(pivot_to(Vec2::X * RUN), Some(PivotTurn::Right));
                });
            });

            when("it turns nearly right back", || {
                test("it pivots back, round the shorter side", || {
                    let (left, right) = (Vec2::new(-1.0, 5.0), Vec2::new(1.0, 5.0));
                    assert_eq!(pivot_to(left), Some(PivotTurn::BackLeft));
                    assert_eq!(pivot_to(right), Some(PivotTurn::BackRight));
                });
            });

            when("it turns but slows to a crawl", || {
                test("it doesn't pivot", || {
                    assert_eq!(pivot_to(Vec2::X), None);
                });
            });

            when("it jolts sideways for a single frame", || {
                let mut runner = Runner::new();
                runner.go(Vec2::X * RUN, 1);
                runner.go(Vec2::NEG_Y * RUN, 5);

                test("it doesn't pivot", || {
                    assert_eq!(runner.pivot.number, 0);
                });
            });

            when("it turns sharply in the air", || {
                let mut runner = Runner::new();
                runner.go_while(Vec2::X * RUN, 5, false);

                test("it doesn't pivot", || {
                    assert_eq!(runner.pivot.number, 0);
                });
            });
        });
    }

    #[spec]
    fn carrying_on_a_pivot() {
        given("a body that has started to turn right back", || {
            let back = Vec2::new(-0.1, RUN);
            let mut runner = Runner::new();
            runner.go(back, 3);

            when("it keeps going", || {
                runner.go(back, 40);

                test("it ends after one pivot, facing the new way", || {
                    let (pivot, ahead) = (runner.pivot, runner.rotation * Vec3::NEG_Z);
                    assert!(!pivot.active && pivot.finished && pivot.number == 1);
                    assert!(ahead.z > 0.95, "{ahead}");
                });
            });

            when("it stops", || {
                runner.go(Vec2::ZERO, 3);

                test("the pivot ends early", || {
                    assert!(!runner.pivot.active && !runner.pivot.finished);
                });
            });

            when("it seems to stop for a single frame", || {
                runner.go(Vec2::ZERO, 1);
                runner.go(back, 3);

                test("it carries on with the same pivot", || {
                    assert!(runner.pivot.active);
                    assert_eq!(runner.pivot.number, 1);
                });
            });

            when("it turns to the side, with a frame partway between", || {
                runner.go(Vec2::new(4.0, 4.0), 1);
                runner.go(Vec2::X * RUN, 3);

                test("it starts another pivot", || {
                    assert!(runner.pivot.active);
                    assert_eq!(runner.pivot.number, 2);
                });
            });

            when("it turns sharply again", || {
                runner.go(Vec2::X * RUN, 3);

                test("it starts another pivot", || {
                    assert_eq!(runner.pivot.number, 2);
                    assert!(runner.pivot.active);
                });
            });
        });

        given("a pivot whose way has drifted past straight back", || {
            let pivot = |turn, heading| Pivot {
                turn,
                heading,
                ..default()
            };
            let side = |pivot: Pivot| {
                let turned = pivot.swivel(Quat::IDENTITY, 12.0, FRAME_SECS);
                (turned * Vec3::NEG_Z).x
            };

            when("the body swivels", || {
                test("it still goes round the side it started on", || {
                    assert!(side(pivot(PivotTurn::BackLeft, -3.0)) < -0.1);
                    assert!(side(pivot(PivotTurn::BackRight, 3.0)) > 0.1);
                });
            });
        });
    }
}
