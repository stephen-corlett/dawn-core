//! Reads the attack button, predicts the local player's swings, and shows what can be
//! struck.

mod attack;
mod view;

pub use attack::{AttackBindings, BlowLanded, CombatClientPlugin};
pub use view::{ChipLook, CombatViewPlugin, TargetLook};
