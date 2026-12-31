//! What the client and server must agree on: the order network types are
//! registered in, and the tuning values both sides simulate with. Module types
//! and logic belong in their own crates.

mod forest;
mod ground;

pub use forest::forest;
pub use ground::Ground;

use bevy::prelude::*;
use foundation::player::PlayerId;
use lightyear::prelude::*;
use movement::{MovementConfig, MovementProtocolPlugin};

/// Add this after lightyear's client or server plugins.
pub struct ProtocolPlugin;

impl Plugin for ProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.component::<PlayerId>().replicate();
        app.add_plugins(MovementProtocolPlugin);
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

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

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
