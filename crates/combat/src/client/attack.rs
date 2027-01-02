//! Sends clicks to the server, predicts the swings they start, and announces blows.

use crate::simulation::Combatant;
use crate::{Attack, AttackInput, CombatConfig, Struck, Target};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use lightyear::prelude::client::input::*;
use lightyear::prelude::input::native::*;
use lightyear::prelude::*;
use movement::{MoveHeading, MoveInput, MovementConfig, MovementSystems, PlayerPosition};

/// Which mouse buttons attack. The game supplies these, so they can later come from a
/// player's settings.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct AttackBindings {
    pub attack: Vec<MouseButton>,
}

/// A blow has struck a target. The player's own is announced as their client predicts
/// it, and anyone else's when the server says so.
#[derive(Event, Clone, Copy, Debug, PartialEq)]
pub struct BlowLanded {
    pub target: Entity,
    /// Which way the blow was aimed, on the XZ plane.
    pub direction: Vec2,
    /// Whether the local player struck it.
    pub own: bool,
    /// Which way the axe was going, in the striker's own axes. See [`Cut::way`].
    ///
    /// [`Cut::way`]: crate::Cut::way
    pub way: Vec3,
    /// How hard the blow looks. See [`Cut::force`].
    ///
    /// [`Cut::force`]: crate::Cut::force
    pub force: f32,
}

impl BlowLanded {
    fn new(target: Entity, direction: Vec2, own: bool, cut: u8, config: &CombatConfig) -> Self {
        let cut = config.cuts.get(usize::from(cut));
        Self {
            target,
            direction,
            own,
            way: cut.map_or(Vec3::ZERO, |cut| cut.way),
            force: cut.map_or(1.0, |cut| cut.force),
        }
    }
}

pub struct CombatClientPlugin {
    pub config: CombatConfig,
    pub bindings: AttackBindings,
}

impl Plugin for CombatClientPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config.clone());
        app.insert_resource(self.bindings.clone());
        app.init_resource::<MoveHeading>();
        app.init_resource::<Clicked>();
        app.init_resource::<Announced>();
        app.add_systems(
            RunFixedMainLoop,
            collect_clicks.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
        );
        // A rollback replays inputs that were already sent, so it mustn't use up a new click.
        app.add_systems(
            FixedPreUpdate,
            write_attack_input
                .in_set(InputSystems::WriteClientInputs)
                .run_if(not(is_in_rollback)),
        );
        app.add_systems(
            FixedUpdate,
            predict_attacks.before(MovementSystems::Simulate),
        );
        app.add_systems(Update, announce_confirmed_blows);
        app.add_observer(mark_controlled_entity);
    }
}

/// A click since the last tick. A click can start and end between two ticks, so it's kept
/// until a tick has used it.
#[derive(Resource)]
struct Clicked {
    pending: bool,
    /// The count every input carries. See [`AttackInput::clicks`].
    count: u8,
}

impl Default for Clicked {
    fn default() -> Self {
        Self {
            pending: false,
            count: AttackInput::NO_CLICKS,
        }
    }
}

/// The local player's blows that have been announced, by target and swing, so that the
/// server's word of them isn't announced a second time. A chain can land its next blow
/// before the server has confirmed the last, so more than one can be waiting.
#[derive(Resource, Default)]
struct Announced(HashSet<(Entity, u32)>);

/// Runs every frame. The mouse is optional so that a headless client can run without one.
fn collect_clicks(
    bindings: Res<AttackBindings>,
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    mut clicked: ResMut<Clicked>,
) {
    clicked.pending |=
        buttons.is_some_and(|buttons| buttons.any_just_pressed(bindings.attack.iter().copied()));
}

fn write_attack_input(
    heading: Res<MoveHeading>,
    mut clicked: ResMut<Clicked>,
    mut players: Query<&mut ActionState<AttackInput>, With<InputMarker<AttackInput>>>,
) {
    // Taken even with no player, so an old click doesn't make a new player swing.
    if std::mem::take(&mut clicked.pending) {
        clicked.count = AttackInput::next_click(clicked.count);
    }
    if let Ok(mut action_state) = players.single_mut() {
        action_state.0 = AttackInput {
            clicks: clicked.count,
            yaw: heading.0,
        };
    }
}

/// Swings the local player right away instead of waiting for the server.
fn predict_attacks(
    time: Res<Time<Fixed>>,
    timeline: Res<LocalTimeline>,
    config: Res<CombatConfig>,
    movement: Res<MovementConfig>,
    rollback: Option<Res<Rollback>>,
    mut players: Query<
        (
            Combatant,
            &ActionState<AttackInput>,
            Option<&ActionState<MoveInput>>,
        ),
        With<Predicted>,
    >,
    targets: Query<(Entity, &Target)>,
    mut announced: ResMut<Announced>,
    mut commands: Commands,
) {
    let delta_secs = time.timestep().as_secs_f32();
    for (mut combatant, input, movement_input) in &mut players {
        let hit = combatant.advance(
            Some(&input.0),
            movement_input.map(|input| &input.0),
            &targets,
            delta_secs,
            timeline.tick(),
            &config,
            &movement,
        );
        // A rollback replays ticks whose blows were already announced.
        if rollback.is_some() {
            continue;
        }
        for target in hit {
            let attack = *combatant.attack;
            announced.0.insert((target, attack.swing));
            let direction = attack.direction;
            commands.trigger(BlowLanded::new(
                target, direction, true, attack.cut, &config,
            ));
        }
    }
}

/// Announces blows the server reports that weren't predicted here.
fn announce_confirmed_blows(
    targets: Query<(Entity, &Struck), Changed<Struck>>,
    own: Query<(), (With<Predicted>, With<Attack>)>,
    mut announced: ResMut<Announced>,
    config: Res<CombatConfig>,
    mut counts: Local<HashMap<Entity, u32>>,
    mut commands: Commands,
) {
    for (target, struck) in &targets {
        // Blows from before this client first saw the target are old news.
        let Some(before) = counts.insert(target, struck.count) else {
            continue;
        };
        let mine = own.contains(struck.by);
        let already = mine && announced.0.remove(&(target, struck.swing));
        if struck.count != before && !already {
            let direction = struck.direction;
            commands.trigger(BlowLanded::new(
                target, direction, mine, struck.cut, &config,
            ));
        }
    }
}

/// Lightyear adds `Controlled` to the entity this client owns.
fn mark_controlled_entity(
    trigger: On<Add<Controlled>>,
    entities: Query<(), (With<PlayerPosition>, Without<InputMarker<AttackInput>>)>,
    mut commands: Commands,
) {
    if entities.contains(trigger.entity) {
        commands
            .entity(trigger.entity)
            .insert(InputMarker::<AttackInput>::default());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Cut;
    use bdd::spec;

    #[derive(Resource, Default)]
    struct Heard(Vec<BlowLanded>);

    fn config() -> CombatConfig {
        let cut = |way, force| Cut {
            blow_secs: 0.4,
            chain_secs: 0.55,
            free_secs: 0.7,
            total_secs: 1.0,
            reach: 2.0,
            half_arc: 0.9,
            bite_secs: 0.05,
            running_travel: vec![(0.0, 6.0)],
            standing_travel: vec![(0.0, 0.0)],
            way,
            force,
        };
        CombatConfig {
            cuts: vec![cut(Vec3::NEG_X, 1.0), cut(Vec3::X, 2.0)],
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
        app.add_plugins(CombatClientPlugin {
            config: config(),
            bindings: AttackBindings {
                attack: vec![MouseButton::Left],
            },
        });
        app.init_resource::<Heard>();
        app.add_observer(|blow: On<BlowLanded>, mut heard: ResMut<Heard>| heard.0.push(*blow));
        app
    }

    fn local_player(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                PlayerPosition::default(),
                Predicted,
                // As if it had already heard from this client.
                Attack {
                    clicks_heard: AttackInput::NO_CLICKS,
                    ..default()
                },
                ActionState(AttackInput::default()),
                InputMarker::<AttackInput>::default(),
            ))
            .id()
    }

    fn post(app: &mut App) -> Entity {
        app.world_mut()
            .spawn(Target {
                at: Vec3::new(0.0, 0.0, -1.5),
                radius: 0.2,
            })
            .id()
    }

    /// Presses and lets go of the attack button within one frame that has no tick.
    fn click(app: &mut App) {
        app.init_resource::<ButtonInput<MouseButton>>();
        let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        buttons.press(MouseButton::Left);
        buttons.release(MouseButton::Left);
        app.world_mut().run_schedule(RunFixedMainLoop);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear();
    }

    fn tick(app: &mut App) {
        app.world_mut().run_schedule(FixedPreUpdate);
        app.world_mut().run_schedule(FixedUpdate);
    }

    fn swing_of(app: &App, player: Entity) -> u32 {
        app.world().get::<Attack>(player).unwrap().swing
    }

    fn heard(app: &App) -> Vec<BlowLanded> {
        app.world().resource::<Heard>().0.clone()
    }

    /// The server's word that a target was struck.
    fn confirm(app: &mut App, target: Entity, by: Entity, swing: u32) {
        let mut struck = app.world_mut().get_mut::<Struck>(target).unwrap();
        struck.count += 1;
        struck.by = by;
        struck.swing = swing;
        app.world_mut().run_schedule(Update);
    }

    #[spec]
    fn reading_clicks() {
        given("a local player", || {
            let mut app = app();
            let player = local_player(&mut app);
            app.world_mut().resource_mut::<MoveHeading>().0 = 1.5;

            when("they click between two ticks", || {
                click(&mut app);
                app.world_mut().run_schedule(FixedPreUpdate);
                let first = app.world().get::<ActionState<AttackInput>>(player).cloned();
                app.world_mut().run_schedule(FixedPreUpdate);
                let second = app.world().get::<ActionState<AttackInput>>(player).cloned();

                test(
                    "the next tick alone asks to attack, aimed with the camera",
                    || {
                        assert_eq!(
                            first.unwrap().0,
                            AttackInput {
                                clicks: 2,
                                yaw: 1.5
                            }
                        );
                        assert_eq!(second.unwrap().0.clicks, 2);
                    },
                );
            });

            when("a rollback replays a tick after the click", || {
                click(&mut app);
                app.insert_resource(Rollback::FromInputs);
                app.world_mut().run_schedule(FixedPreUpdate);
                app.world_mut().remove_resource::<Rollback>();
                tick(&mut app);

                test("the next real tick still swings", || {
                    assert_eq!(swing_of(&app, player), 1);
                });
            });

            when("there's no mouse at all", || {
                app.world_mut().run_schedule(RunFixedMainLoop);
                tick(&mut app);

                test("they simply don't swing", || {
                    assert_eq!(swing_of(&app, player), 0);
                });
            });
        });

        given("a client whose player appears", || {
            let mut app = app();

            when("lightyear says it controls them", || {
                let player = app
                    .world_mut()
                    .spawn((PlayerPosition::default(), Controlled))
                    .id();
                app.world_mut().flush();

                test("its attack input goes to them", || {
                    assert!(
                        app.world()
                            .get::<InputMarker<AttackInput>>(player)
                            .is_some()
                    );
                });
            });
        });
    }

    #[spec]
    fn announcing_blows() {
        given("a local player swinging at a post", || {
            let mut app = app();
            let player = local_player(&mut app);
            let target = post(&mut app);
            app.world_mut().run_schedule(Update);
            click(&mut app);
            let own = BlowLanded {
                target,
                direction: Vec2::NEG_Y,
                own: true,
                way: Vec3::NEG_X,
                force: 1.0,
            };

            when("the blow falls", || {
                for _ in 0..20 {
                    tick(&mut app);
                }

                test("it's announced once, as their own", || {
                    assert_eq!(heard(&app), [own]);
                });

                test("the server's word of it isn't announced again", || {
                    confirm(&mut app, target, player, 1);
                    assert_eq!(heard(&app).len(), 1);
                });
            });

            when("the blow falls during a rollback", || {
                tick(&mut app);
                app.insert_resource(Rollback::FromInputs);
                for _ in 0..20 {
                    app.world_mut().run_schedule(FixedUpdate);
                }
                app.world_mut().remove_resource::<Rollback>();

                test("nothing is announced yet", || {
                    assert_eq!(heard(&app), []);
                });

                test("the server's word of it is, as their own", || {
                    confirm(&mut app, target, player, 1);
                    assert!(matches!(heard(&app)[..], [BlowLanded { own: true, .. }]));
                });
            });
        });

        given("a local player two cuts into a chain at a post", || {
            let mut app = app();
            let player = local_player(&mut app);
            let target = post(&mut app);
            app.world_mut().run_schedule(Update);
            click(&mut app);
            for _ in 0..9 {
                tick(&mut app);
            }
            let before_second = *app.world().get::<Attack>(player).unwrap();
            click(&mut app);
            for _ in 0..12 {
                tick(&mut app);
            }

            when("the server confirms both blows late", || {
                confirm(&mut app, target, player, 1);
                confirm(&mut app, target, player, 2);

                test("each was announced once, with its own cut's way", || {
                    let ways: Vec<Vec3> = heard(&app).iter().map(|blow| blow.way).collect();
                    assert_eq!(ways, [Vec3::NEG_X, Vec3::X]);
                });
            });

            when("a rollback replays the change of cut", || {
                *app.world_mut().get_mut::<Attack>(player).unwrap() = before_second;
                app.insert_resource(Rollback::FromInputs);
                app.world_mut()
                    .get_mut::<ActionState<AttackInput>>(player)
                    .unwrap()
                    .0
                    .clicks = 3;
                for _ in 0..12 {
                    app.world_mut().run_schedule(FixedUpdate);
                }
                app.world_mut().remove_resource::<Rollback>();

                test("no blow is announced again", || {
                    assert_eq!(app.world().get::<Attack>(player).unwrap().cut, 1);
                    assert_eq!(heard(&app).len(), 2);
                });
            });
        });

        given("a post that somebody else strikes", || {
            let mut app = app();
            let target = post(&mut app);
            app.world_mut().run_schedule(Update);
            let other = app.world_mut().spawn(Attack::default()).id();

            when("the server says so", || {
                confirm(&mut app, target, other, 1);

                test("it's announced as not the local player's", || {
                    assert!(matches!(heard(&app)[..], [BlowLanded { own: false, .. }]));
                });
            });

            when("nothing about the count changes", || {
                app.world_mut().get_mut::<Struck>(target).unwrap().direction = Vec2::X;
                app.world_mut().run_schedule(Update);

                test("nothing is announced", || {
                    assert_eq!(heard(&app), []);
                });
            });
        });

        given("a post struck before this client saw it", || {
            let mut app = app();
            let target = post(&mut app);
            app.world_mut().get_mut::<Struck>(target).unwrap().count = 3;

            when("it first appears", || {
                app.world_mut().run_schedule(Update);

                test("the old blows aren't announced", || {
                    assert_eq!(heard(&app), []);
                });
            });
        });
    }
}
