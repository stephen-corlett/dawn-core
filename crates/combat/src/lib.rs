//! Attacks, what they strike, and when they land. It's a core game module with
//! library-style boundaries: a small public API, with tuning values supplied by the caller.
//!
//! The code at this level is shared. The `server` and `client` features add their
//! plugins, and both run the same rules, so client prediction rarely disagrees with the
//! server. Combat never moves a body itself: it asks `movement` to, through [`Drive`].
//!
//! [`Drive`]: movement::Drive

#[cfg(feature = "client")]
pub mod client;
mod rules;
#[cfg(feature = "server")]
pub mod server;
#[cfg(any(feature = "client", feature = "server"))]
mod simulation;

pub use rules::{Step, Wielder, next_attack, strikes};

use bevy::ecs::entity::MapEntities;
use bevy::prelude::*;
use lightyear::prelude::*;
use serde::{Deserialize, Serialize};

/// How far each comparison of times lets rounding slide.
const SLACK: f32 = 1e-4;

/// Tuning values supplied by the game. The client and server must use the same values, or
/// prediction will disagree with the server.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct CombatConfig {
    /// The cuts of the chain, in the order they're made.
    pub cuts: Vec<Cut>,
    /// How fast the aim can turn before a blow, in radians per second.
    pub turn_rate: f32,
    /// How long before a cut can start a click is still remembered.
    pub remember_secs: f32,
    /// A moving wielder aiming less than this far from the way they're going, in radians,
    /// cuts on the run. Any other cuts from a stand.
    pub running_angle: f32,
    /// How far to either side of the aim a running cut can carry a wielder who's steering that
    /// way, in radians. Their hips and feet go with them, so the waist has to turn this far.
    pub side_angle: f32,
    /// How fast a running cut's travel can turn, in radians per second.
    pub travel_turn_rate: f32,
    /// How near a swing carries its wielder to a target in their way, from their middle to
    /// its surface. Any nearer, and the weapon would pass through it.
    pub stand_off: f32,
    /// How far to either side of a wielder's path a target's surface can be and still be in
    /// their way.
    pub path_half_width: f32,
    /// How long a wielder stays in combat after the last thing that put them there.
    pub engaged_secs: f32,
    /// How long after a cut has shown the chain stays open for the next.
    pub chain_grace_secs: f32,
}

/// One cut of the chain.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    /// How far into the cut the blow lands.
    pub blow_secs: f32,
    /// How far into the cut a click starts the next one.
    pub chain_secs: f32,
    /// How far into the cut its wielder gets control back.
    pub free_secs: f32,
    /// How long the cut takes to finish showing.
    pub total_secs: f32,
    /// How far from the wielder's middle the blow reaches, to the target's surface.
    pub reach: f32,
    /// How far to either side of the aim the blow reaches, in radians.
    pub half_arc: f32,
    /// How long a blow that lands stops the cut and its travel.
    pub bite_secs: f32,
    /// How fast the cut travels on the run, as pairs of seconds into it and speed. Speeds
    /// between two pairs are in between theirs.
    pub running_travel: Vec<(f32, f32)>,
    /// The same, from a stand.
    pub standing_travel: Vec<(f32, f32)>,
    /// Which way the axe goes as it strikes, in the wielder's own axes: X is their right,
    /// Y is up, and negative Z is ahead. It's only for show.
    pub way: Vec3,
    /// How hard the blow looks, where 1 is an ordinary one. It's only for show.
    pub force: f32,
}

/// What a wielder is asking to do this tick.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Reflect)]
pub struct AttackInput {
    /// A count of the clicks made so far, sent with every input, so that a packet that
    /// arrives too late only delays a click. Any change is a new click. Zero means nothing
    /// has been said, which is what an input that hasn't arrived holds, so a client that's
    /// sending starts at [`Self::NO_CLICKS`].
    pub clicks: u8,
    /// Where they're aiming, as radians around the up axis. Zero faces negative Z. Clients
    /// choose this, so the rules can't trust it to be a number.
    pub yaw: f32,
}

impl AttackInput {
    /// The count before any click.
    pub const NO_CLICKS: u8 = 1;

    /// The count after one more click than `clicks`. It wraps, and skips zero.
    pub fn next_click(clicks: u8) -> u8 {
        clicks
            .max(Self::NO_CLICKS)
            .checked_add(1)
            .unwrap_or(Self::NO_CLICKS)
    }
}

impl MapEntities for AttackInput {
    fn map_entities<M: EntityMapper>(&mut self, _entity_mapper: &mut M) {}
}

/// A wielder's attack: all that's needed to simulate it and to show it.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Reflect, Default)]
#[reflect(Component, Default)]
#[require(Engaged)]
pub struct Attack {
    /// Goes up with each new swing, so viewers can tell them apart. Zero means never.
    pub swing: u32,
    /// How far into the swing its wielder has got by the end of the latest tick.
    pub elapsed_secs: f32,
    /// Where the swing is aimed, on the XZ plane.
    pub direction: Vec2,
    /// Which way it's carrying the wielder, on the XZ plane. It's the way their feet point,
    /// which differs from the aim while they steer to one side.
    pub going: Vec2,
    /// Whether it's the running cut.
    pub running: bool,
    /// How fast the wielder was going when it started. A running cut never goes faster.
    pub start_speed: f32,
    /// Whether the blow has fallen, whatever it met.
    pub fallen: bool,
    /// Whether the blow struck anything.
    pub hit: bool,
    /// How much longer a blow that struck holds the swing still.
    pub bite_secs: f32,
    /// The latest click count heard from the wielder's input. Zero means none yet.
    pub clicks_heard: u8,
    /// Seconds since a click that no swing has answered yet.
    pub click_age: Option<f32>,
    /// Which cut of the chain this swing is, counting from zero.
    pub cut: u8,
    /// Whether a roll, a jump, or a drop has broken the chain since this swing started.
    pub broken: bool,
}

impl Attack {
    /// The tuning of the cut this is, or was last.
    pub fn cut_in<'a>(&self, config: &'a CombatConfig) -> Option<&'a Cut> {
        config.cuts.get(usize::from(self.cut))
    }

    /// Whether a swing is still to be shown.
    pub fn is_swinging(&self, config: &CombatConfig) -> bool {
        let cut = self.cut_in(config);
        self.swing > 0 && cut.is_some_and(|cut| self.elapsed_secs < cut.total_secs - SLACK)
    }

    /// Whether the wielder is still tied up in a swing.
    pub fn is_committed(&self, config: &CombatConfig) -> bool {
        let cut = self.cut_in(config);
        self.swing > 0 && cut.is_some_and(|cut| self.elapsed_secs < cut.free_secs - SLACK)
    }
}

/// Whether a wielder is in combat. It keeps the tick combat ends on, and not a countdown,
/// so that it only changes, and only crosses the network, when something renews it. Both
/// sides number their ticks alike, so prediction and rollback read it the same way.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Reflect, Default)]
#[reflect(Component, Default)]
pub struct Engaged {
    /// The first tick the wielder is no longer in combat.
    pub until: Tick,
}

impl Engaged {
    /// Keeps the wielder in combat for at least `secs` from the tick `now`. The server's
    /// word is final, so anything but a prediction has to call this there.
    pub fn renew(&mut self, now: Tick, secs: f32, tick_secs: f32) {
        let ticks = (secs / tick_secs).round() as u32;
        self.until = Tick(now.0.saturating_add(ticks).max(self.until.0));
    }

    pub fn is_engaged(&self, now: Tick) -> bool {
        now.0 < self.until.0
    }

    /// How much longer the wielder is in combat, in seconds.
    pub fn secs_left(&self, now: Tick, tick_secs: f32) -> f32 {
        self.until.0.saturating_sub(now.0) as f32 * tick_secs
    }
}

/// Something a blow can strike.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Reflect, Default)]
#[reflect(Component, Default)]
#[require(Struck)]
pub struct Target {
    /// Where its foot is.
    pub at: Vec3,
    pub radius: f32,
}

/// The last blow a [`Target`] took, as the server saw it.
#[derive(Component, Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Reflect)]
#[reflect(Component, Default)]
pub struct Struck {
    /// How many blows it has taken.
    pub count: u32,
    /// Which way the last one was aimed.
    pub direction: Vec2,
    /// Who struck it last, so a client can tell its own blows from others'.
    #[entities]
    pub by: Entity,
    /// Which of their swings that was.
    pub swing: u32,
    /// Which cut of the chain it was.
    pub cut: u8,
}

impl Default for Struck {
    fn default() -> Self {
        Self {
            count: 0,
            direction: Vec2::ZERO,
            by: Entity::PLACEHOLDER,
            swing: 0,
            cut: 0,
        }
    }
}

/// Registers this game module's network types. Add it after lightyear's client or server
/// plugins.
pub struct CombatProtocolPlugin;

impl Plugin for CombatProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(input::native::InputPlugin::<AttackInput>::default());
        app.component::<Attack>().replicate().predict();
        app.component::<Engaged>().replicate().predict();
        app.component::<Target>().replicate();
        app.component::<Struck>().replicate();
    }
}
