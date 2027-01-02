//! Authoritative attacks. It decides what every swing strikes.

use crate::simulation::Combatant;
use crate::{Attack, AttackInput, CombatConfig, Struck, Target};
use bevy::prelude::*;
use lightyear::prelude::input::native::ActionState;
use lightyear::prelude::*;
use movement::{MoveInput, MovementConfig, MovementSystems, PlayerPosition};

pub struct CombatServerPlugin {
    pub config: CombatConfig,
    /// What stands in the world to be struck.
    pub targets: Vec<Target>,
}

impl Plugin for CombatServerPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config.clone());
        app.insert_resource(Standing(self.targets.clone()));
        app.add_systems(Startup, stand_targets);
        app.add_systems(FixedUpdate, apply_attacks.before(MovementSystems::Simulate));
        app.add_observer(arm_player);
    }
}

#[derive(Resource)]
struct Standing(Vec<Target>);

fn stand_targets(mut commands: Commands, targets: Res<Standing>) {
    for target in &targets.0 {
        commands.spawn((
            Name::from("Target"),
            *target,
            Replicate::to_clients(NetworkTarget::All),
        ));
    }
}

/// Every player can swing.
fn arm_player(trigger: On<Add<PlayerPosition>>, mut commands: Commands) {
    commands.entity(trigger.entity).insert(Attack::default());
}

fn apply_attacks(
    time: Res<Time<Fixed>>,
    timeline: Res<LocalTimeline>,
    config: Res<CombatConfig>,
    movement: Res<MovementConfig>,
    mut players: Query<(
        Entity,
        Combatant,
        Option<&ActionState<AttackInput>>,
        Option<&ActionState<MoveInput>>,
    )>,
    targets: Query<(Entity, &Target)>,
    mut struck: Query<&mut Struck>,
) {
    let delta_secs = time.timestep().as_secs_f32();
    for (player, mut combatant, input, movement_input) in &mut players {
        let hit = combatant.advance(
            input.map(|input| &input.0),
            movement_input.map(|input| &input.0),
            &targets,
            delta_secs,
            timeline.tick(),
            &config,
            &movement,
        );
        for target in hit {
            if let Ok(mut record) = struck.get_mut(target) {
                record.count += 1;
                record.direction = combatant.attack.direction;
                record.by = player;
                record.swing = combatant.attack.swing;
                record.cut = combatant.attack.cut;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cut, Engaged};
    use bdd::spec;
    use movement::Drive;

    fn config() -> CombatConfig {
        let cut = Cut {
            blow_secs: 0.4,
            chain_secs: 0.55,
            free_secs: 0.7,
            total_secs: 1.0,
            reach: 2.0,
            half_arc: 0.9,
            bite_secs: 0.05,
            running_travel: vec![(0.0, 6.0)],
            standing_travel: vec![(0.0, 1.0)],
            way: Vec3::NEG_X,
            force: 1.0,
        };
        CombatConfig {
            cuts: vec![cut.clone(), cut],
            turn_rate: 10.0,
            stand_off: 1.0,
            path_half_width: 0.35,
            remember_secs: 0.3,
            running_angle: 1.75,
            side_angle: 0.8,
            travel_turn_rate: 8.0,
            engaged_secs: 6.0,
            chain_grace_secs: 0.35,
        }
    }

    fn app() -> App {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_hz(20.0));
        app.init_resource::<LocalTimeline>();
        app.insert_resource(MovementConfig {
            sneak_speed: 2.0,
            run_speed: 6.0,
            dodge_lunge_speed: 7.0,
            dodge_lunge_secs: 0.4,
            dodge_rollout_speed: 2.0,
            dodge_rollout_secs: 0.3,
            dodge_recovery_secs: 0.6,
            dodge_recovery_speed: 1.5,
            jump_speed: 7.0,
            gravity: 18.0,
            ground_snap: 0.4,
            step_height: 0.4,
            step_speed: 2.4,
            body_radius: 0.4,
            world_half_extent: 30.0,
        });
        app.add_plugins(CombatServerPlugin {
            config: config(),
            targets: vec![Target {
                at: Vec3::new(0.0, 0.0, -1.5),
                radius: 0.2,
            }],
        });
        app.world_mut().run_schedule(Startup);
        app
    }

    fn clicking(app: &mut App) -> Entity {
        let click = AttackInput {
            clicks: 2,
            yaw: 0.0,
        };
        let player = app
            .world_mut()
            .spawn((PlayerPosition::default(), ActionState(click)))
            .id();
        // As if it had already heard from this client.
        app.world_mut()
            .get_mut::<Attack>(player)
            .unwrap()
            .clicks_heard = AttackInput::NO_CLICKS;
        player
    }

    fn run_ticks(app: &mut App, ticks: u32) {
        for _ in 0..ticks {
            app.world_mut().run_schedule(FixedUpdate);
            app.world_mut()
                .resource_mut::<LocalTimeline>()
                .apply_delta(1);
        }
    }

    fn record(app: &mut App) -> Struck {
        *app.world_mut()
            .query::<&Struck>()
            .single(app.world())
            .unwrap()
    }

    #[spec]
    fn server_plugin() {
        given("a player who clicks beside a target", || {
            let mut app = app();
            let player = clicking(&mut app);

            when("a tick runs", || {
                run_ticks(&mut app, 1);

                test("they're in combat for six seconds", || {
                    let engaged = app.world().get::<Engaged>(player).unwrap();
                    assert_eq!(engaged.until.0, 120);
                });

                test("a swing starts and drives them", || {
                    assert_eq!(app.world().get::<Attack>(player).unwrap().swing, 1);
                    assert!(app.world().get::<Drive>(player).unwrap().0.is_some());
                });
            });

            when("the swing finishes", || {
                run_ticks(&mut app, 30);

                test("the target records one blow from them", || {
                    let record = record(&mut app);
                    assert_eq!((record.count, record.by, record.swing), (1, player, 1));
                    assert!(record.direction.distance(Vec2::NEG_Y) < 1e-4);
                });

                test("it lets go of them", || {
                    assert_eq!(app.world().get::<Drive>(player).unwrap().0, None);
                });
            });
        });

        given("a player whose input hasn't arrived", || {
            let mut app = app();
            let player = app.world_mut().spawn(PlayerPosition::default()).id();

            when("ticks run", || {
                app.world_mut().run_schedule(FixedUpdate);

                test("they don't swing", || {
                    assert_eq!(app.world().get::<Attack>(player).unwrap().swing, 0);
                });
            });
        });
    }
}
