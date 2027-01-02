//! Works out how far into a swing each body should be shown, from the attack that `combat`
//! simulates.

use super::AvatarSystems;
use bevy::prelude::*;
use combat::{Attack, CombatConfig, Engaged};
use lightyear::prelude::{LocalTimeline, Predicted};

/// The swing a body is showing.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Swing {
    /// Which swing this is. Zero means the body has never swung.
    pub number: u32,
    /// How far into the swing to show, in seconds.
    pub secs: f32,
    /// Whether it's the running cut.
    pub running: bool,
    /// Where it's aimed, on the XZ plane.
    pub direction: Vec2,
    /// Which way it's carrying the body, on the XZ plane.
    pub going: Vec2,
    /// Whether the body is still tied up in it.
    pub committed: bool,
    /// Whether it still has some to show.
    pub playing: bool,
    /// Which cut of the chain it is.
    pub cut: u8,
    /// Whether it took over from the cut before it at that cut's chain time, so that its
    /// first frame matches the last one shown.
    pub follows_on: bool,
    /// Whether the body is in combat, and so holds itself ready.
    pub engaged: bool,
    /// The swing, and how far into it the body was, when the latest tick began. Only a body
    /// that's simulated here in ticks has this.
    pub(super) tick_start: Option<(u32, f32)>,
}

pub(super) struct SwingPlugin;

impl Plugin for SwingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedFirst, note_tick_start);
        app.add_systems(
            Update,
            follow_swings
                .after(AvatarSystems::Appear)
                .before(AvatarSystems::Move),
        );
    }
}

/// A rollback replays ticks through here too, so a glide always starts from the corrected swing.
fn note_tick_start(mut bodies: Query<(&Attack, &mut Swing), With<Predicted>>) {
    for (attack, mut swing) in &mut bodies {
        swing.tick_start = Some((attack.swing, attack.elapsed_secs));
    }
}

/// How far past a cut's chain time the next one can take over and still count as on time.
const ON_TIME_SECS: f32 = 0.01;

fn follow_swings(
    time: Res<Time>,
    timeline: Option<Res<LocalTimeline>>,
    ticks: Res<Time<Fixed>>,
    config: Option<Res<CombatConfig>>,
    mut bodies: Query<(&Attack, &mut Swing, Option<&Engaged>, Has<Predicted>)>,
) {
    let Some(config) = config else {
        return;
    };
    let now = timeline.map(|timeline| timeline.tick());
    for (attack, mut swing, engaged, predicted) in &mut bodies {
        swing.engaged = now
            .zip(engaged)
            .is_some_and(|(now, engaged)| engaged.is_engaged(now));
        let Some(cut) = attack.cut_in(&config) else {
            continue;
        };
        if attack.swing == 0 {
            continue;
        }
        let secs = if predicted {
            // The body is drawn between the last two ticks, so its swing is too.
            let from = match swing.tick_start {
                Some((number, secs)) if number == attack.swing => secs,
                Some(_) => 0.0,
                None => attack.elapsed_secs,
            };
            from.lerp(attack.elapsed_secs, ticks.overstep_fraction())
        } else if swing.number == attack.swing {
            carry_on(swing.secs, attack, &ticks, time.delta_secs())
        } else {
            attack.elapsed_secs
        };
        if swing.number != attack.swing {
            // Another player's swing is shown up to a tick ahead of the latest word.
            let ahead = match predicted {
                true => ON_TIME_SECS,
                false => ON_TIME_SECS + ticks.timestep().as_secs_f32(),
            };
            let before = config.cuts.get(usize::from(swing.cut));
            swing.follows_on = swing.number != 0
                && u32::from(attack.cut) == u32::from(swing.cut) + 1
                && before.is_some_and(|before| swing.secs <= before.chain_secs + ahead);
        }
        swing.number = attack.swing;
        swing.cut = attack.cut;
        swing.secs = secs.min(cut.total_secs);
        swing.running = attack.running;
        swing.direction = attack.direction;
        swing.going = attack.going;
        swing.committed = swing.secs < cut.free_secs;
        swing.playing = swing.secs < cut.total_secs;
    }
}

/// Another player's swing arrives a tick at a time, so it plays on by itself between them,
/// never straying more than a tick from the latest word.
fn carry_on(shown: f32, attack: &Attack, ticks: &Time<Fixed>, delta_secs: f32) -> f32 {
    let tick = ticks.timestep().as_secs_f32();
    // A blow that struck holds still.
    let latest = match attack.bite_secs > 0.0 {
        true => attack.elapsed_secs,
        false => attack.elapsed_secs + tick,
    };
    (shown + delta_secs).clamp(attack.elapsed_secs - tick, latest)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use combat::Cut;
    use core::time::Duration;
    use lightyear::prelude::Tick;

    const TICK: Duration = Duration::from_millis(50);
    const FRAME: Duration = Duration::from_millis(10);

    fn app() -> App {
        let mut app = App::new();
        app.add_plugins(SwingPlugin);
        app.insert_resource(Time::<()>::default());
        app.insert_resource(Time::<Fixed>::from_duration(TICK));
        let cut = Cut {
            blow_secs: 0.4,
            chain_secs: 0.55,
            free_secs: 0.7,
            total_secs: 1.0,
            reach: 2.0,
            half_arc: 0.9,
            bite_secs: 0.05,
            running_travel: vec![],
            standing_travel: vec![],
            way: Vec3::NEG_X,
            force: 1.0,
        };
        app.insert_resource(CombatConfig {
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
        });
        app.init_resource::<LocalTimeline>();
        app
    }

    fn body(app: &mut App, attack: Attack) -> Entity {
        app.world_mut().spawn((attack, Swing::default())).id()
    }

    fn attack(swing: u32, elapsed_secs: f32) -> Attack {
        Attack {
            swing,
            elapsed_secs,
            ..default()
        }
    }

    fn frame(app: &mut App) {
        app.world_mut().resource_mut::<Time>().advance_by(FRAME);
        app.world_mut().run_schedule(Update);
    }

    fn shown(app: &App, body: Entity) -> Swing {
        *app.world().get::<Swing>(body).unwrap()
    }

    fn set(app: &mut App, body: Entity, attack: Attack) {
        *app.world_mut().get_mut::<Attack>(body).unwrap() = attack;
    }

    #[spec]
    fn following_swings() {
        given("the local player's body, partway through a tick", || {
            let mut app = app();
            let body = body(&mut app, attack(1, 0.2));
            app.world_mut().entity_mut(body).insert(Predicted);
            app.world_mut().run_schedule(FixedFirst);
            app.world_mut()
                .resource_mut::<Time<Fixed>>()
                .accumulate_overstep(TICK / 2);

            when("the tick moved its swing on", || {
                set(&mut app, body, attack(1, 0.25));
                frame(&mut app);

                test("it shows halfway between the two", || {
                    assert!((shown(&app, body).secs - 0.225).abs() < 1e-5);
                });
            });

            when("the tick started a new swing", || {
                set(&mut app, body, attack(2, 0.05));
                frame(&mut app);

                test("it shows halfway from the new swing's start", || {
                    assert!((shown(&app, body).secs - 0.025).abs() < 1e-5);
                });
            });
        });

        given("another player's body in a swing", || {
            let mut app = app();
            let body = body(&mut app, attack(1, 0.2));
            frame(&mut app);

            when("frames pass with no word", || {
                frame(&mut app);
                let after_one = shown(&app, body).secs;
                for _ in 0..20 {
                    frame(&mut app);
                }

                test("the swing plays on, but not past a tick ahead", || {
                    assert!((after_one - 0.21).abs() < 1e-5, "{after_one}");
                    assert!((shown(&app, body).secs - 0.25).abs() < 1e-5);
                });
            });

            when("word arrives that it's far further on", || {
                set(&mut app, body, attack(1, 0.8));
                frame(&mut app);

                test("it catches up to within a tick", || {
                    let swing = shown(&app, body);
                    assert!((swing.secs - 0.75).abs() < 1e-5);
                    assert!(!swing.committed && swing.playing);
                });
            });

            when("its blow strikes", || {
                set(
                    &mut app,
                    body,
                    Attack {
                        bite_secs: 0.05,
                        ..attack(1, 0.2)
                    },
                );
                frame(&mut app);

                test("it holds still", || {
                    assert_eq!(shown(&app, body).secs, 0.2);
                });
            });
        });

        given("a body that has just cut", || {
            let second = |secs| Attack {
                cut: 1,
                ..attack(2, secs)
            };
            let follows = |shown_secs: f32, next: Attack| {
                let mut app = app();
                let body = body(&mut app, attack(1, shown_secs));
                app.world_mut().entity_mut(body).insert(Predicted);
                app.world_mut().run_schedule(FixedFirst);
                frame(&mut app);
                set(&mut app, body, next);
                frame(&mut app);
                shown(&app, body).follows_on
            };

            when("the next cut takes over", || {
                let on_time = follows(0.55, second(0.05));
                let late = follows(0.7, second(0.05));
                let over = follows(0.55, attack(2, 0.05));

                test("only one at the chain time follows straight on", || {
                    assert_eq!((on_time, late, over), (true, false, false));
                });
            });
        });

        given("a body in combat", || {
            let mut app = app();
            let body = body(&mut app, Attack::default());
            app.world_mut()
                .get_mut::<Engaged>(body)
                .unwrap()
                .renew(Tick(0), 1.0, 0.05);

            when("a frame runs", || {
                frame(&mut app);
                let during = shown(&app, body).engaged;
                app.world_mut()
                    .resource_mut::<LocalTimeline>()
                    .apply_delta(20);
                frame(&mut app);

                test("it holds itself ready until combat runs out", || {
                    assert_eq!((during, shown(&app, body).engaged), (true, false));
                });
            });
        });

        given("a body that has never swung", || {
            let mut app = app();
            let body = body(&mut app, Attack::default());

            when("a frame runs", || {
                frame(&mut app);

                test("there's nothing to show", || {
                    assert_eq!(shown(&app, body), Swing::default());
                });
            });
        });

        given("a game with no combat", || {
            let mut app = app();
            app.world_mut().remove_resource::<CombatConfig>();
            let body = body(&mut app, attack(1, 0.2));

            when("a frame runs", || {
                frame(&mut app);

                test("nothing swings", || {
                    assert_eq!(shown(&app, body).number, 0);
                });
            });
        });
    }
}
