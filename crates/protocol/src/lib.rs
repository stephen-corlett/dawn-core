//! What the client and server must agree on: the order network types are
//! registered in, and the tuning values both sides simulate with. Module types
//! and logic belong in their own crates.

mod forest;
mod ground;

pub use forest::forest;
pub use ground::Ground;

use bevy::prelude::*;
use combat::{CombatConfig, CombatProtocolPlugin, Cut};
use foundation::player::PlayerId;
use lightyear::prelude::*;
use movement::{MovementConfig, MovementProtocolPlugin};

/// Add this after lightyear's client or server plugins.
pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.component::<PlayerId>().replicate();
        app.add_plugins((MovementProtocolPlugin, CombatProtocolPlugin));
    }
}

pub fn movement_config() -> MovementConfig {
    MovementConfig {
        sneak_speed: 1.5,
        run_speed: 6.4,
        dodge_lunge_speed: 9.0,
        dodge_lunge_secs: 0.5,
        dodge_rollout_speed: 1.7,
        dodge_rollout_secs: 0.55,
        dodge_recovery_secs: 0.3,
        dodge_recovery_speed: 1.5,
        jump_speed: 7.0,
        gravity: 18.0,
        ground_snap: 0.4,
        step_height: 0.4,
        step_speed: 2.4,
        body_radius: 0.4,
        world_half_extent: 50.0,
    }
}

/// The two-handed axe's chain: across to the left, down to the right from over the left
/// shoulder, and a chop from overhead. The travel tables are measured off the cuts' clips, so
/// that the feet stay planted: each value is the speed held through one tick.
pub fn combat_config() -> CombatConfig {
    let first = Cut {
        blow_secs: 0.40,
        // Each cut's follow-through winds up the next, and the axe needs time to come round.
        chain_secs: 0.60,
        free_secs: 0.70,
        total_secs: 1.10,
        // The axe's edge is about 1.25 m ahead of him at the blow, and 1.35 in the second cut.
        reach: 1.4,
        half_arc: 50.0_f32.to_radians(),
        bite_secs: 0.05,
        running_travel: by_tick(&[
            6.30, 5.93, 5.17, 4.20, 3.35, 2.76, 2.54, 2.43, 2.38, 2.36, 2.41, 2.70, 3.24, 4.16,
            5.08, 5.85, 6.30, 6.39, 6.40,
        ]),
        standing_travel: by_tick(&[
            0.33, 1.05, 1.69, 1.75, 1.62, 1.43, 1.20, 0.93, 0.62, 0.30, 0.08, 0.00,
        ]),
        way: Vec3::NEG_X,
        force: 1.0,
    };
    let back = Cut {
        blow_secs: 0.50,
        chain_secs: 0.65,
        free_secs: 0.75,
        total_secs: 1.15,
        running_travel: by_tick(&[
            3.08, 3.28, 3.28, 3.19, 2.79, 2.28, 1.92, 1.78, 1.70, 1.66, 1.68, 1.81, 2.13, 2.87,
            3.84, 5.07, 5.93, 6.31, 6.40,
        ]),
        standing_travel: by_tick(&[
            0.35, 0.64, 0.95, 1.20, 1.26, 1.27, 1.25, 1.06, 0.75, 0.49, 0.26, 0.10, 0.01, 0.00,
        ]),
        // Across to his right, and falling.
        way: Vec3::new(1.0, -0.5, 0.0),
        ..first.clone()
    };
    let chop = Cut {
        blow_secs: 0.50,
        chain_secs: 0.90,
        free_secs: 0.90,
        total_secs: 1.25,
        running_travel: by_tick(&[
            2.91, 3.56, 3.68, 3.57, 3.37, 3.02, 2.67, 2.37, 2.15, 2.05, 2.01, 2.06, 2.33, 2.81,
            3.70, 4.69, 5.63, 6.20, 6.39, 6.40,
        ]),
        standing_travel: by_tick(&[
            0.18, 0.59, 1.21, 1.81, 1.93, 1.76, 1.51, 1.12, 0.65, 0.24, 0.01, 0.00,
        ]),
        bite_secs: 0.10,
        way: Vec3::new(0.0, -1.0, -0.6),
        force: 1.8,
        ..first.clone()
    };
    CombatConfig {
        cuts: vec![first, back, chop],
        turn_rate: 10.0,
        // The axe bites a hand's width into what he stops at.
        stand_off: 1.05,
        path_half_width: 0.35,
        remember_secs: 0.30,
        running_angle: 100.0_f32.to_radians(),
        side_angle: 45.0_f32.to_radians(),
        travel_turn_rate: 8.0,
        engaged_secs: 6.0,
        chain_grace_secs: 0.35,
    }
}

/// A travel table from the speed of each tick in turn.
fn by_tick(speeds: &[f32]) -> Vec<(f32, f32)> {
    let tick = foundation::net::tick_duration().as_secs_f32();
    let midway = |index: usize| (index as f32 + 0.5) * tick;
    let speeds = speeds.iter().enumerate();
    speeds
        .map(|(index, &speed)| (midway(index), speed))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    #[spec]
    fn cut_travel() {
        given("a standing swing under this game's tuning", || {
            let config = combat_config();
            let delta = foundation::net::tick_duration().as_secs_f32();
            let click = combat::AttackInput {
                clicks: 2,
                yaw: 0.0,
            };
            let wielder = combat::Wielder {
                position: Vec2::ZERO,
                wanted: Vec2::ZERO,
                able: true,
            };

            when("its ticks run", || {
                let mut attack = combat::Attack {
                    clicks_heard: combat::AttackInput::NO_CLICKS,
                    ..default()
                };
                let mut speeds = Vec::new();
                for tick in 0..6 {
                    let input = combat::AttackInput {
                        clicks: if tick == 0 { 2 } else { 0 },
                        ..click.clone()
                    };
                    let step =
                        combat::next_attack::<()>(attack, &input, wielder, [], delta, &config);
                    attack = step.attack;
                    speeds.push(step.drive.unwrap().length());
                }

                test("each travels at its own entry", || {
                    let entries = config.cuts[0].standing_travel.iter();
                    for (speed, (_, entry)) in speeds.iter().zip(entries) {
                        assert!((speed - entry).abs() < 1e-3, "{speeds:?}");
                    }
                });
            });
        });
    }

    #[spec]
    fn dodge_tuning() {
        given("this game's movement tuning", || {
            let config = movement_config();

            when("a roll is compared with running away", || {
                let (lunge, run) = (config.dodge_lunge_speed, config.run_speed);

                test("a lunge outruns a run", || {
                    assert!(lunge > run);
                });
            });

            when("the two halves of a roll are compared", || {
                let (lunge, rollout) = (config.dodge_lunge_speed, config.dodge_rollout_speed);

                test("the roll-out covers far less ground", || {
                    assert!(rollout < lunge / 2.0);
                });
            });

            when("recovery is compared with normal movement", || {
                let recovery = config.dodge_recovery_speed;

                test("recovery is much slower than running", || {
                    assert!(recovery < config.run_speed / 2.0);
                });
            });
        });
    }
}
