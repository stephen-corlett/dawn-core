//! What a swing does from one tick to the next: when it starts, where it turns, how it
//! travels, and what its blow strikes.

use crate::{Attack, AttackInput, CombatConfig, Cut, SLACK, Target};
use bevy::prelude::*;

/// What the rules need to know about whoever is swinging.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wielder {
    /// Where they are on the XZ plane.
    pub position: Vec2,
    /// The velocity their movement input asks for on the XZ plane.
    pub wanted: Vec2,
    /// Whether they're on the ground and free of a roll, so a swing can start.
    pub able: bool,
}

/// Where a tick leaves a swing.
#[derive(Clone, Debug, PartialEq)]
pub struct Step<K> {
    pub attack: Attack,
    /// The velocity to move the wielder at this tick, if the swing is doing that.
    pub drive: Option<Vec2>,
    /// What the blow struck this tick.
    pub struck: Vec<K>,
}

/// Runs one tick of `delta_secs`. Targets are looked at only while a swing carries its
/// wielder, and on the tick its blow falls.
pub fn next_attack<K>(
    mut attack: Attack,
    input: &AttackInput,
    wielder: Wielder,
    targets: impl IntoIterator<Item = (K, Target), IntoIter: Clone>,
    delta_secs: f32,
    config: &CombatConfig,
) -> Step<K> {
    let targets = targets.into_iter();
    let bite = attack.bite_secs - delta_secs;
    attack.bite_secs = if bite > SLACK { bite } else { 0.0 };
    // The first count heard is only where counting starts, or a wielder who has just
    // appeared would swing for clicks made before.
    let clicked =
        input.clicks != 0 && attack.clicks_heard != 0 && input.clicks != attack.clicks_heard;
    if input.clicks != 0 {
        attack.clicks_heard = input.clicks;
    }
    attack.click_age = if clicked {
        Some(0.0)
    } else {
        attack
            .click_age
            .map(|age| age + delta_secs)
            .filter(|&age| age <= config.remember_secs + SLACK)
    };
    // The chain stays open a while after its cut has shown, so the swing's clock runs on.
    let open_until = |attack: &Attack| {
        let cut = attack.cut_in(config);
        cut.map_or(0.0, |cut| cut.total_secs + config.chain_grace_secs)
    };
    if attack.swing > 0 && !wielder.able {
        attack.broken = true;
    }
    let aim = aim(input.yaw);
    let ready = attack.swing == 0
        || attack
            .cut_in(config)
            .is_none_or(|cut| attack.elapsed_secs >= cut.chain_secs - SLACK);
    if attack.click_age.is_some() && wielder.able && ready && !config.cuts.is_empty() {
        let chained =
            attack.swing > 0 && !attack.broken && attack.elapsed_secs < open_until(&attack) - SLACK;
        // From the last cut, the chain starts over.
        let cut = match chained {
            true => (usize::from(attack.cut) + 1) % config.cuts.len(),
            false => 0,
        };
        attack = start(attack, cut as u8, aim, wielder, config);
    }
    let mut step = Step {
        attack,
        drive: None,
        struck: Vec::new(),
    };
    let Some(cut) = step
        .attack
        .cut_in(config)
        .filter(|_| step.attack.is_swinging(config))
    else {
        if step.attack.swing > 0 {
            let end = open_until(&step.attack);
            step.attack.elapsed_secs = run_on(step.attack.elapsed_secs, delta_secs, end);
        }
        return step;
    };
    let attack = &mut step.attack;
    if !attack.fallen && attack.elapsed_secs >= cut.blow_secs - SLACK {
        attack.fallen = true;
        let reached = targets
            .clone()
            .filter(|(_, target)| strikes(wielder.position, attack.direction, target, cut));
        step.struck = reached.map(|(key, _)| key).collect();
        if !step.struck.is_empty() {
            attack.hit = true;
            attack.bite_secs = cut.bite_secs;
        }
    }
    if attack.bite_secs > 0.0 {
        step.drive = attack.is_committed(config).then_some(Vec2::ZERO);
        return step;
    }
    if let Some(aim) = aim
        && !attack.fallen
    {
        attack.direction = attack
            .direction
            .rotate_towards(aim, config.turn_rate * delta_secs);
    }
    if attack.is_committed(config) {
        attack.going = match attack.running {
            true => attack.going.rotate_towards(
                steered(attack.direction, wielder.wanted, config),
                config.travel_turn_rate * delta_secs,
            ),
            false => attack.direction,
        };
        let velocity = travel(attack, delta_secs, cut);
        let targets = targets.map(|(_, target)| target);
        step.drive = Some(stop_short(
            velocity,
            wielder.position,
            targets,
            delta_secs,
            config,
        ));
    }
    let end = open_until(attack);
    attack.elapsed_secs = run_on(attack.elapsed_secs, delta_secs, end);
    step
}

/// A swing's clock a tick later, stopping at `end`.
fn run_on(elapsed_secs: f32, delta_secs: f32, end: f32) -> f32 {
    let elapsed = elapsed_secs + delta_secs;
    match elapsed < end - SLACK {
        true => elapsed,
        false => end,
    }
}

/// The way a yaw faces on the XZ plane, if it's a number.
fn aim(yaw: f32) -> Option<Vec2> {
    yaw.is_finite()
        .then(|| (Quat::from_rotation_y(yaw) * Vec3::NEG_Z).xz().normalize())
}

fn start(
    attack: Attack,
    cut: u8,
    aim: Option<Vec2>,
    wielder: Wielder,
    config: &CombatConfig,
) -> Attack {
    let wanted = wielder.wanted.try_normalize();
    let aim = aim.or(wanted).unwrap_or(Vec2::NEG_Y);
    // A swing that still had its wielder hands over the way it was going. Starting again from
    // their steering would spin them off the aim and back with every cut of a chain.
    let carried = attack.cut_in(config).is_some_and(|last| {
        attack.swing > 0 && !attack.broken && attack.elapsed_secs <= last.free_secs + SLACK
    });
    // Standing still, he has no facing of his own to turn from.
    let (direction, going) = match carried {
        true => (attack.direction, attack.going),
        false => (wanted.unwrap_or(aim), wanted.unwrap_or(aim)),
    };
    Attack {
        swing: attack.swing.wrapping_add(1).max(1),
        cut,
        clicks_heard: attack.clicks_heard,
        direction,
        going,
        running: wanted.is_some_and(|way| way.angle_to(aim).abs() <= config.running_angle),
        start_speed: wielder.wanted.length(),
        ..default()
    }
}

/// The way a running cut should carry a wielder: along its aim, and off to the side they're
/// steering, as far as their waist can turn. Steering back against the cut changes nothing.
fn steered(direction: Vec2, wanted: Vec2, config: &CombatConfig) -> Vec2 {
    let side = wanted
        .try_normalize()
        .map(|way| direction.angle_to(way))
        .filter(|side| side.abs() <= config.running_angle)
        .unwrap_or(0.0);
    Vec2::from_angle(side.clamp(-config.side_angle, config.side_angle)).rotate(direction)
}

/// The velocity a swing carries its wielder at over the next tick.
fn travel(attack: &Attack, delta_secs: f32, cut: &Cut) -> Vec2 {
    let midway = attack.elapsed_secs + delta_secs * 0.5;
    if !attack.running {
        return attack.going * speed_at(&cut.standing_travel, midway);
    }
    attack.going * speed_at(&cut.running_travel, midway).min(attack.start_speed)
}

/// A swing's velocity, slowed so that it ends the tick no nearer than the stand-off to
/// any target in its way.
fn stop_short(
    velocity: Vec2,
    from: Vec2,
    targets: impl Iterator<Item = Target>,
    delta_secs: f32,
    config: &CombatConfig,
) -> Vec2 {
    let Some(way) = velocity.try_normalize() else {
        return velocity;
    };
    let room = targets.filter_map(|target| {
        let to = target.at.xz() - from;
        let (ahead, aside) = (way.dot(to), way.perp_dot(to));
        let in_the_way = ahead > 0.0 && aside.abs() <= target.radius + config.path_half_width;
        let nearest = target.radius + config.stand_off;
        let back = (nearest * nearest - aside * aside).max(0.0).sqrt();
        in_the_way.then_some((ahead - back).max(0.0))
    });
    way * room.fold(velocity.length(), |speed, room| {
        speed.min(room / delta_secs)
    })
}

/// A travel table's speed at a time, holding its first and last speeds outside it.
fn speed_at(table: &[(f32, f32)], secs: f32) -> f32 {
    let later = table.partition_point(|&(at, _)| at <= secs);
    let before = later.checked_sub(1).and_then(|index| table.get(index));
    match (before, table.get(later)) {
        (Some(&(from, slow)), Some(&(to, fast))) => {
            slow + (fast - slow) * (secs - from) / (to - from)
        }
        (Some(&(_, speed)), None) | (None, Some(&(_, speed))) => speed,
        (None, None) => 0.0,
    }
}

/// Whether a blow from a spot, aimed a way, strikes a target. Height doesn't count.
pub fn strikes(from: Vec2, direction: Vec2, target: &Target, cut: &Cut) -> bool {
    let to = target.at.xz() - from;
    let near = to.length() - target.radius <= cut.reach;
    // On top of it, there's no telling which side it's on.
    let ahead = to.length() <= target.radius || direction.angle_to(to).abs() <= cut.half_arc;
    near && ahead
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Engaged;
    use bdd::spec;
    use core::f32::consts::{FRAC_PI_2, PI};
    use lightyear::prelude::Tick;

    const TICK: f32 = 0.05;

    /// Three cuts. The first is the one most specs use.
    fn config() -> CombatConfig {
        let cut = |blow_secs, chain_secs, free_secs, total_secs| Cut {
            blow_secs,
            chain_secs,
            free_secs,
            total_secs,
            reach: 2.0,
            half_arc: 50.0_f32.to_radians(),
            bite_secs: 0.05,
            running_travel: vec![(0.0, 6.0), (0.2, 6.0), (0.4, 3.0), (0.7, 6.0)],
            standing_travel: vec![(0.05, 0.0), (0.25, 3.0), (0.5, 0.0)],
            way: Vec3::NEG_X,
            force: 1.0,
        };
        CombatConfig {
            cuts: vec![
                cut(0.4, 0.55, 0.7, 1.0),
                cut(0.35, 0.5, 0.65, 0.95),
                cut(0.5, 0.9, 0.9, 1.25),
            ],
            turn_rate: 10.0,
            stand_off: 1.0,
            path_half_width: 0.35,
            remember_secs: 0.3,
            running_angle: 100.0_f32.to_radians(),
            side_angle: 45.0_f32.to_radians(),
            travel_turn_rate: 8.0,
            engaged_secs: 6.0,
            chain_grace_secs: 0.35,
        }
    }

    fn standing() -> Wielder {
        Wielder {
            position: Vec2::ZERO,
            wanted: Vec2::ZERO,
            able: true,
        }
    }

    /// Running north, which is where a yaw of zero aims.
    fn running() -> Wielder {
        Wielder {
            wanted: Vec2::new(0.0, -6.0),
            ..standing()
        }
    }

    const CLICK: AttackInput = AttackInput {
        clicks: 2,
        yaw: 0.0,
    };
    const HOLD: AttackInput = AttackInput {
        clicks: 0,
        yaw: 0.0,
    };

    /// The wielder has been heard from before, and an input with a count is one more click.
    fn clicking(mut attack: Attack, input: &AttackInput) -> (Attack, AttackInput) {
        let mut input = input.clone();
        attack.clicks_heard = attack.clicks_heard.max(AttackInput::NO_CLICKS);
        if input.clicks != 0 {
            input.clicks = AttackInput::next_click(attack.clicks_heard);
        }
        (attack, input)
    }

    fn tick(attack: Attack, input: &AttackInput, wielder: Wielder) -> Step<u8> {
        let (attack, input) = clicking(attack, input);
        next_attack(attack, &input, wielder, [], TICK, &config())
    }

    /// Runs on with no more clicks.
    fn after(mut attack: Attack, ticks: u32, wielder: Wielder) -> Attack {
        for _ in 0..ticks {
            attack = tick(attack, &HOLD, wielder).attack;
        }
        attack
    }

    /// A swing that `ticks` ticks have run, its first included.
    fn swung(ticks: u32, wielder: Wielder) -> Attack {
        after(
            tick(Attack::default(), &CLICK, wielder).attack,
            ticks - 1,
            wielder,
        )
    }

    /// A post this far north of the start.
    fn post(north: f32) -> Target {
        Target {
            at: Vec3::new(0.0, 0.0, -north),
            radius: 0.2,
        }
    }

    fn blow(attack: Attack, target: Target) -> Step<u8> {
        next_attack(attack, &HOLD, standing(), [(7, target)], TICK, &config())
    }

    #[spec]
    fn starting() {
        given("a wielder who can swing", || {
            when("they haven't clicked", || {
                let step = tick(Attack::default(), &HOLD, standing());

                test("nothing happens", || {
                    assert_eq!(step.attack.swing, 0);
                    assert_eq!(step.drive, None);
                });
            });

            when("they click", || {
                let step = tick(Attack::default(), &CLICK, standing());

                test("their first swing starts", || {
                    assert_eq!(step.attack.swing, 1);
                    assert_eq!(step.attack.elapsed_secs, TICK);
                    assert!(step.drive.is_some());
                });
            });
        });

        given("a wielder in the air or in a roll", || {
            let busy = Wielder {
                able: false,
                ..standing()
            };
            let clicked = tick(Attack::default(), &CLICK, busy).attack;

            when("they click", || {
                test("no swing starts", || {
                    assert_eq!(clicked.swing, 0);
                });
            });

            when(
                "they're able again within the time a click is remembered",
                || {
                    let attack = after(after(clicked, 5, busy), 1, standing());

                    test("the swing starts", || {
                        assert_eq!(attack.swing, 1);
                    });
                },
            );

            when("they're able again too late", || {
                let attack = after(after(clicked, 6, busy), 1, standing());

                test("the click is forgotten", || {
                    assert_eq!((attack.swing, attack.click_age), (0, None));
                });
            });
        });

        given("a finished swing", || {
            let done = swung(40, standing());

            when("it's looked at", || {
                test("it stops at its full length and drives nobody", || {
                    assert_eq!(done.elapsed_secs, 1.35);
                    assert!(!done.is_swinging(&config()));
                    assert_eq!(tick(done, &HOLD, standing()).drive, None);
                });
            });
        });
    }

    /// How far north a swing started here has carried its wielder by the time it frees them.
    fn carried(start: Wielder, target: Target) -> f32 {
        let (mut attack, mut wielder) = (Attack::default(), start);
        for index in 0..14 {
            let input = if index == 0 { CLICK } else { HOLD };
            let (heard, input) = clicking(attack, &input);
            let step = next_attack(heard, &input, wielder, [(7, target)], TICK, &config());
            attack = step.attack;
            wielder.position += step.drive.unwrap_or_default() * TICK;
        }
        -wielder.position.y
    }

    #[spec]
    fn stopping_short() {
        given("a target in a swing's way", || {
            when("the swing would carry its wielder up to it", || {
                let run = carried(running(), post(2.5));
                let stand = carried(standing(), post(1.4));

                test("it stops them the stand-off short of it", || {
                    assert!((run - 1.3).abs() < 1e-3, "{run}");
                    assert!((stand - 0.2).abs() < 1e-3, "{stand}");
                });
            });

            when("the wielder is already nearer than that", || {
                let moved = carried(standing(), post(0.6));

                test("the swing leaves them where they are", || {
                    assert_eq!(moved, 0.0);
                });
            });
        });

        given("a target beside a swing's way, or behind it", || {
            let open = carried(running(), post(50.0));
            let beside = Target {
                at: Vec3::new(0.8, 0.0, -1.5),
                radius: 0.2,
            };

            when("the swing carries its wielder past", || {
                test("it goes as far as it would with nothing there", || {
                    assert_eq!(carried(running(), beside), open);
                    assert_eq!(carried(running(), post(-0.5)), open);
                });
            });
        });
    }

    #[spec]
    fn aiming() {
        given("a wielder running north", || {
            when("they aim the way they're going", || {
                let attack = swung(1, running());

                test("they cut on the run", || {
                    assert!(attack.running);
                });
            });

            when("they aim a little past square to it", || {
                let input = AttackInput {
                    yaw: 99.0_f32.to_radians(),
                    ..CLICK
                };
                let attack = tick(Attack::default(), &input, running()).attack;

                test("they still cut on the run", || {
                    assert!(attack.running);
                });
            });

            when("they aim behind them", || {
                let input = AttackInput { yaw: PI, ..CLICK };
                let attack = tick(Attack::default(), &input, running()).attack;

                test("they cut from a stand", || {
                    assert!(!attack.running);
                });
            });
        });

        given("a standing wielder aiming west", || {
            let input = AttackInput {
                yaw: FRAC_PI_2,
                ..CLICK
            };

            when("they swing", || {
                let attack = tick(Attack::default(), &input, standing()).attack;

                test("the swing is aimed there at once, from a stand", || {
                    assert!(attack.direction.distance(Vec2::NEG_X) < 1e-4);
                    assert!(!attack.running);
                });
            });
        });

        given("a running swing aimed ahead", || {
            let attack = swung(1, running());
            let east = AttackInput {
                yaw: -FRAC_PI_2,
                clicks: 0,
            };

            when("the aim jumps a quarter turn", || {
                let turned = tick(attack, &east, running()).attack;

                test("the swing turns toward it no faster than its rate", || {
                    let turn = attack.direction.angle_to(turned.direction);
                    assert!((turn - 10.0 * TICK).abs() < 1e-4, "{turn}");
                });
            });

            when("the aim jumps after the blow", || {
                let fallen = after(attack, 10, running());
                let later = tick(fallen, &east, running()).attack;

                test("the direction stays fixed", || {
                    assert!(fallen.fallen);
                    assert_eq!(later.direction, fallen.direction);
                });
            });
        });

        given("a yaw that isn't a number", || {
            let input = AttackInput {
                yaw: f32::NAN,
                ..CLICK
            };

            when("a standing wielder swings with it", || {
                let step = tick(Attack::default(), &input, standing());

                test("the swing is still aimed somewhere real", || {
                    assert!(step.attack.direction.is_finite());
                    assert!(step.drive.unwrap().is_finite());
                });
            });

            when("it arrives partway through a swing", || {
                let attack = swung(2, running());
                let turned = tick(attack, &input, running()).attack;

                test("the swing keeps its aim", || {
                    assert_eq!(turned.direction, attack.direction);
                });
            });
        });
    }

    #[spec]
    fn travelling() {
        given("a running swing", || {
            when("it starts", || {
                let drive = tick(Attack::default(), &CLICK, running()).drive.unwrap();

                test("the wielder carries on as fast as before", || {
                    assert!(drive.distance(running().wanted) < 1e-4, "{drive}");
                });
            });

            when("the blow is about to fall", || {
                let drive = tick(swung(7, running()), &HOLD, running()).drive.unwrap();

                test("it has slowed them", || {
                    assert!((drive.length() - 3.375).abs() < 1e-3, "{drive}");
                });
            });

            when("control has returned", || {
                let step = tick(swung(14, running()), &HOLD, running());

                test("it no longer drives them", || {
                    assert_eq!(step.drive, None);
                });
            });
        });

        given("a sneaking wielder", || {
            let sneaking = Wielder {
                wanted: Vec2::new(0.0, -1.5),
                ..standing()
            };

            when("they swing on the move", || {
                let drive = tick(Attack::default(), &CLICK, sneaking).drive.unwrap();

                test("the swing doesn't speed them up", || {
                    assert!((drive.length() - 1.5).abs() < 1e-4, "{drive}");
                });
            });
        });

        given("a wielder going east who aims north", || {
            let east = Wielder {
                wanted: Vec2::new(6.0, 0.0),
                ..standing()
            };
            let first = tick(Attack::default(), &CLICK, east).drive.unwrap();
            let wound_up = swung(7, east);
            let off_aim = |drive: Option<Vec2>| Vec2::NEG_Y.angle_to(drive.unwrap()).to_degrees();

            when("they keep steering east as the swing winds up", || {
                let last = tick(wound_up, &HOLD, east);

                test(
                    "travel bends toward the aim, and stays off to their side",
                    || {
                        assert!(off_aim(Some(first)) > 60.0, "{first}");
                        let off = off_aim(last.drive);
                        assert!((off - 45.0).abs() < 0.1, "{off}");
                    },
                );

                test("the swing itself is aimed north", || {
                    assert!(last.attack.direction.distance(Vec2::NEG_Y) < 1e-3);
                });
            });

            when("they let go, or steer back against the swing", || {
                let back = Wielder {
                    wanted: Vec2::new(0.0, 6.0),
                    ..standing()
                };

                test("travel comes round to the aim", || {
                    for wielder in [standing(), back] {
                        let drive = tick(after(wound_up, 2, wielder), &HOLD, wielder).drive;
                        let off = off_aim(drive);
                        assert!(off.abs() < 0.1, "{off}");
                    }
                });
            });

            when("they chain the next cut", || {
                // The chain time comes after 11 ticks, and control returns after 14.
                let before = swung(11, east);
                let next = tick(before, &CLICK, east).attack;

                test("it carries on the way the last one went", || {
                    assert_eq!((next.swing, next.cut), (2, 1));
                    assert!(next.going.distance(before.going) < 1e-3);
                    assert!(next.direction.distance(before.direction) < 1e-3);
                });
            });

            when("they swing again after running on", || {
                let next = tick(swung(18, east), &CLICK, east).attack;

                test("it sets off the way they're running", || {
                    assert_eq!(next.swing, 2);
                    let off = off_aim(Some(next.going));
                    assert!(off > 60.0, "{off}");
                });
            });
        });

        given("a standing swing", || {
            when("it starts, steps in, and settles", || {
                let speed = |ticks| {
                    tick(swung(ticks, standing()), &HOLD, standing())
                        .drive
                        .unwrap()
                };

                test("it takes one step toward the aim", || {
                    let first = tick(Attack::default(), &CLICK, standing()).drive.unwrap();
                    assert_eq!(first, Vec2::ZERO);
                    assert!(speed(4).y < -2.0);
                    assert_eq!(speed(11), Vec2::ZERO);
                });
            });
        });

        given("a travel table", || {
            when("it's read outside its times", || {
                test("its ends hold, and an empty one stands still", || {
                    assert_eq!(speed_at(&[(0.1, 2.0), (0.2, 4.0)], 0.0), 2.0);
                    assert_eq!(speed_at(&[(0.1, 2.0), (0.2, 4.0)], 0.9), 4.0);
                    assert_eq!(speed_at(&[], 0.1), 0.0);
                });
            });
        });
    }

    #[spec]
    fn striking() {
        given("a swing whose blow falls next tick", || {
            let attack = swung(8, standing());

            when("a target is in front and within reach", || {
                let step = blow(attack, post(2.1));

                test("it's struck", || {
                    assert_eq!(step.struck, [7]);
                    assert!(step.attack.hit);
                });

                test(
                    "the bite stops the swing and the travel for one tick",
                    || {
                        assert_eq!(step.drive, Some(Vec2::ZERO));
                        assert_eq!(step.attack.elapsed_secs, attack.elapsed_secs);
                        let next = blow(step.attack, post(2.1));
                        assert!(next.attack.elapsed_secs > attack.elapsed_secs);
                        assert!(next.struck.is_empty());
                    },
                );
            });

            when("a target is out of reach", || {
                let step = blow(attack, post(2.3));

                test("the blow meets nothing and the swing carries on", || {
                    assert!(step.struck.is_empty());
                    assert!(step.attack.fallen && !step.attack.hit);
                    assert!(step.attack.elapsed_secs > attack.elapsed_secs);
                });
            });
        });

        given("a blow aimed north", || {
            let at = |degrees: f32| {
                let way = Vec2::from_angle(degrees.to_radians()).rotate(Vec2::NEG_Y);
                Target {
                    at: Vec3::new(way.x, 0.0, way.y),
                    radius: 0.2,
                }
            };
            let hits = |target| strikes(Vec2::ZERO, Vec2::NEG_Y, &target, &config().cuts[0]);

            when("targets stand around the wielder", || {
                test("only those inside the arc are struck", || {
                    assert!(hits(at(0.0)) && hits(at(49.0)) && hits(at(-49.0)));
                    assert!(!hits(at(51.0)) && !hits(at(-51.0)) && !hits(at(180.0)));
                });
            });

            when("the wielder is on top of one", || {
                test("it's struck whatever the aim", || {
                    assert!(hits(post(-0.1)));
                });
            });
        });
    }

    /// Clicks once `attack` has run `ticks` ticks, then runs on until a tick after `until`.
    fn click_after(ticks: u32, attack: Attack, until: u32) -> Attack {
        let waiting = after(attack, ticks - 1, standing());
        let clicked = tick(waiting, &CLICK, standing()).attack;
        after(clicked, until.saturating_sub(ticks), standing())
    }

    fn cut_of(attack: Attack) -> (u32, u8) {
        (attack.swing, attack.cut)
    }

    #[spec]
    fn chaining() {
        // The first cut's 11 ticks reach its chain time, so the 12th tick can start the next.
        given("a first cut", || {
            let first = swung(1, standing());

            when("they click too long before its chain time", || {
                let attack = click_after(4, first, 30);

                test("the click is forgotten", || {
                    assert_eq!(cut_of(attack), (1, 0));
                });
            });

            when("they click shortly before it", || {
                let waiting = click_after(6, first, 10);
                let next = after(waiting, 1, standing());

                test("the second cut starts at the chain time", || {
                    assert_eq!(cut_of(waiting), (1, 0));
                    assert_eq!((cut_of(next), next.elapsed_secs), ((2, 1), TICK));
                });
            });

            when("they click after it, before control is back", || {
                let attack = click_after(12, first, 12);

                test("the second cut starts at once", || {
                    assert_eq!(cut_of(attack), (2, 1));
                });
            });

            when("they don't click", || {
                let attack = after(first, 11, standing());

                test("it carries on as one cut", || {
                    assert_eq!(cut_of(attack), (1, 0));
                    assert!((attack.elapsed_secs - 0.6).abs() < 1e-4);
                });
            });

            when("they click in the grace after it has shown", || {
                let attack = click_after(25, first, 25);

                test("the chain is still open", || {
                    assert_eq!(cut_of(attack), (2, 1));
                });
            });

            when("they click once the grace has passed", || {
                let attack = click_after(28, first, 28);

                test("the chain starts over", || {
                    assert_eq!(cut_of(attack), (2, 0));
                });
            });

            when("a roll or a jump comes before the click", || {
                let busy = Wielder {
                    able: false,
                    ..standing()
                };
                let rolled = after(first, 2, busy);
                let attack = click_after(12, rolled, 12);

                test("the chain is broken", || {
                    assert_eq!(cut_of(attack), (2, 0));
                    assert!(!attack.broken);
                });
            });
        });

        given("a wielder who keeps clicking", || {
            let mut attack = Attack::default();
            let mut started = Vec::new();
            for tick_number in 0..80 {
                let next = tick(attack, &CLICK, standing()).attack;
                if next.swing != attack.swing {
                    started.push((tick_number, next.cut));
                }
                attack = next;
            }

            when("the chain runs out", || {
                test(
                    "each cut starts at its chain time, and the chain starts over",
                    || {
                        assert_eq!(started[..4], [(0, 0), (11, 1), (21, 2), (39, 0)]);
                    },
                );
            });
        });

        given("a game with no cuts", || {
            let config = CombatConfig {
                cuts: Vec::new(),
                ..config()
            };

            when("they click", || {
                let step: Step<u8> =
                    next_attack(Attack::default(), &CLICK, standing(), [], TICK, &config);

                test("nothing happens", || {
                    assert_eq!(step.attack.swing, 0);
                });
            });
        });
    }

    /// A tick that hears this click count, with no help from the other specs' helpers.
    fn hear(attack: Attack, clicks: u8) -> Attack {
        let input = AttackInput { clicks, yaw: 0.0 };
        let step: Step<u8> = next_attack(attack, &input, standing(), [], TICK, &config());
        step.attack
    }

    #[spec]
    fn hearing_clicks() {
        given("a wielder heard from before any click", || {
            let heard = hear(Attack::default(), 1);

            when("the packet for the click's own tick is missing", || {
                let missed = hear(heard, 0);
                let late = hear(missed, 2);

                test("the click only comes a tick late, and only once", || {
                    assert_eq!((missed.swing, missed.clicks_heard), (0, 1));
                    assert_eq!(late.swing, 1);
                    let later = (0..20).fold(late, |attack, _| hear(attack, 2));
                    assert_eq!(later.swing, 1);
                });
            });

            when("the count has wrapped", || {
                let wrapped = AttackInput::next_click(u8::MAX);
                let attack = hear(hear(Attack::default(), u8::MAX), wrapped);

                test("it's still a click, and never zero", || {
                    assert_eq!((wrapped, attack.swing), (1, 1));
                });
            });
        });

        given("a body that has just appeared", || {
            when("its client has clicked before", || {
                let attack = hear(hear(Attack::default(), 0), 7);

                test("it doesn't swing by itself", || {
                    assert_eq!((attack.swing, attack.clicks_heard), (0, 7));
                });
            });
        });
    }

    #[spec]
    fn staying_in_combat() {
        given(
            "a wielder who has just been put in combat for six seconds",
            || {
                let mut engaged = Engaged::default();
                engaged.renew(Tick(100), 6.0, TICK);

                when("time passes", || {
                    test("it runs out by itself", || {
                        assert!(engaged.is_engaged(Tick(219)));
                        assert!(!engaged.is_engaged(Tick(220)));
                        assert!((engaged.secs_left(Tick(200), TICK) - 1.0).abs() < 1e-4);
                        assert_eq!(engaged.secs_left(Tick(300), TICK), 0.0);
                    });
                });

                when("something asks for less than is left", || {
                    engaged.renew(Tick(110), 1.0, TICK);

                    test("it keeps what it had", || {
                        assert_eq!(engaged.until, Tick(220));
                    });
                });
            },
        );
    }
}
