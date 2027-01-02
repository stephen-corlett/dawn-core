//! The step both sides share, so client prediction runs exactly what the server runs.

use crate::{Attack, AttackInput, CombatConfig, Engaged, Target, Wielder, next_attack};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use lightyear::prelude::Tick;
use movement::{
    Dodge, Drive, MoveInput, MovementConfig, PlayerPosition, VerticalSpeed, wanted_velocity,
};

/// Every component of a wielder that a swing reads or writes.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct Combatant {
    position: &'static PlayerPosition,
    vertical_speed: &'static VerticalSpeed,
    dodge: &'static Dodge,
    pub(crate) attack: &'static mut Attack,
    engaged: &'static mut Engaged,
    drive: &'static mut Drive,
}

impl CombatantItem<'_, '_> {
    /// Runs one tick, and returns what the blow struck. A wielder whose input hasn't
    /// arrived yet asks for nothing.
    pub(crate) fn advance(
        &mut self,
        input: Option<&AttackInput>,
        movement_input: Option<&MoveInput>,
        targets: &Query<(Entity, &Target)>,
        delta_secs: f32,
        now: Tick,
        config: &CombatConfig,
        movement: &MovementConfig,
    ) -> Vec<Entity> {
        let wielder = Wielder {
            position: self.position.0.xz(),
            wanted: movement_input.map_or(Vec2::ZERO, |input| wanted_velocity(input, movement)),
            able: self.vertical_speed.0 == 0.0 && !self.dodge.is_committed(),
        };
        let step = next_attack(
            *self.attack,
            &input.cloned().unwrap_or_default(),
            wielder,
            targets.iter().map(|(entity, target)| (entity, *target)),
            delta_secs,
            config,
        );
        if step.attack.swing != self.attack.swing {
            self.engaged.renew(now, config.engaged_secs, delta_secs);
        }
        // Writing only on change keeps idle wielders out of network updates.
        self.attack.set_if_neq(step.attack);
        self.drive.set_if_neq(Drive(step.drive));
        step.struck
    }
}
