//! Runs the real server and real clients together over UDP on this machine.
//! The clients have no window, so rendering isn't covered here.

use ::client::build_headless_app;
use ::client::config::ClientConfig;
use ::server::build_app;
use ::server::config::ServerConfig;
use bdd::spec;
use bevy::prelude::*;
use combat::Attack;
use core::time::Duration;
use foundation::player::PlayerId;
use lightyear::prelude::*;
use movement::{Dodge, PlayerPosition, Sneaking};
use test_support::{count, local_addr, prepare, run_for, run_until};

const SAMPLE_ZONE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../world/assets/zones/sample.ron"
);

fn server_app(port: u16, zone_file: Option<&str>) -> App {
    prepare(build_app(ServerConfig {
        bind_addr: local_addr(port),
        zone_file: zone_file.map(String::from),
        ..ServerConfig::dev_default()
    }))
}

fn client_app(port: u16, client_id: u64, zone_file: Option<&str>) -> App {
    let mut app = build_headless_app(ClientConfig {
        client_id,
        server_addr: local_addr(port),
        zone_file: zone_file.map(String::from),
        ..ClientConfig::dev_default()
    });
    app.insert_resource(ButtonInput::<KeyCode>::default());
    prepare(app)
}

/// A server and two clients that have each found the other's player.
fn connected_clients(port: u16) -> (App, App, App) {
    connected_clients_on(port, None)
}

/// The same, on a zone if one is named.
fn connected_clients_on(port: u16, zone_file: Option<&str>) -> (App, App, App) {
    let mut server = server_app(port, zone_file);
    let mut first = client_app(port, 1, zone_file);
    let mut second = client_app(port, 2, zone_file);
    run_until(
        &mut [&mut server, &mut first, &mut second],
        "each client seeing the other",
        |apps| {
            [1, 2].into_iter().all(|client| {
                count::<(With<PlayerId>, With<Predicted>)>(apps[client]) == 1
                    && count::<(With<PlayerId>, With<Interpolated>)>(apps[client]) == 1
            })
        },
    );
    (server, first, second)
}

fn hold_keys(app: &mut App, keys: &[KeyCode]) {
    let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    for key in keys {
        input.press(*key);
    }
}

/// Where the first player is on the server.
fn server_position(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&PlayerPosition, With<PlayerId>>()
        .iter(app.world())
        .next()
        .expect("a player exists")
        .0
}

/// Whether a client sees a remote player whose component passes a check.
fn remote_player_has<C: Component>(app: &mut App, check: impl Fn(&C) -> bool) -> bool {
    app.world_mut()
        .query_filtered::<&C, With<Interpolated>>()
        .iter(app.world())
        .any(check)
}

/// How many ticks a client has had to run again because the server disagreed with it.
#[derive(Resource, Default)]
struct Replayed(u32);

fn count_replays(rollback: Option<Res<Rollback>>, mut replayed: ResMut<Replayed>) {
    if rollback.is_some() {
        replayed.0 += 1;
    }
}

/// The local player's swing, once the client has one.
fn own_attack(app: &mut App) -> Option<Attack> {
    app.world_mut()
        .query_filtered::<&Attack, With<Predicted>>()
        .single(app.world())
        .ok()
        .copied()
}

/// Presses and lets go of the attack button, as one frame would see it.
fn click(app: &mut App) {
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    buttons.press(MouseButton::Left);
    buttons.release(MouseButton::Left);
    app.update();
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .clear();
}

#[spec]
fn gameplay() {
    given("a client that is running", || {
        let (mut server, mut first, mut second) = connected_clients(5105);
        first.insert_resource(ButtonInput::<MouseButton>::default());
        first.init_resource::<Replayed>();
        first.add_systems(FixedUpdate, count_replays);
        hold_keys(&mut first, &[KeyCode::KeyW]);
        run_for(
            &mut [&mut server, &mut first, &mut second],
            Duration::from_secs(1),
        );

        when("it attacks on the run", || {
            let before = first.world().resource::<Replayed>().0;
            click(&mut first);
            run_for(
                &mut [&mut server, &mut first, &mut second],
                Duration::from_millis(1500),
            );

            test("it's never corrected, and the other client sees it", || {
                let attack = own_attack(&mut first).unwrap();
                assert_eq!((attack.swing, attack.running), (1, true));
                assert_eq!(first.world().resource::<Replayed>().0, before);
                run_until(
                    &mut [&mut server, &mut first, &mut second],
                    "the swing on the other client",
                    |apps| remote_player_has::<Attack>(apps[2], |attack| attack.swing == 1),
                );
            });
        });
    });

    given("two connected clients in a zone", || {
        let (mut server, mut first, mut second) = connected_clients_on(5104, Some(SAMPLE_ZONE));
        let start = server_position(&mut server);

        when("the first player holds W", || {
            hold_keys(&mut first, &[KeyCode::KeyW]);

            test(
                "the second client sees them walk the zone, far from the origin",
                || {
                    assert!(start.xz().length() > 1_000.0, "{start}");
                    run_until(
                        &mut [&mut server, &mut first, &mut second],
                        "second client seeing the first client move",
                        |apps| {
                            remote_player_has::<PlayerPosition>(apps[2], |position| {
                                position.0.z < start.z - 1.0
                            })
                        },
                    );
                },
            );
        });
    });

    given("two connected clients that can see each other", || {
        let (mut server, mut first, mut second) = connected_clients(5101);

        when("the first player holds W", || {
            hold_keys(&mut first, &[KeyCode::KeyW]);

            test("the second client sees them move", || {
                run_until(
                    &mut [&mut server, &mut first, &mut second],
                    "second client seeing the first client move",
                    |apps| {
                        remote_player_has::<PlayerPosition>(apps[2], |position| position.0.z < -1.0)
                    },
                );
            });
        });
    });

    given("two clients, one about to dodge", || {
        let (mut server, mut first, mut second) = connected_clients(5102);

        when("the first player dodges while moving", || {
            hold_keys(&mut first, &[KeyCode::KeyW, KeyCode::ControlLeft]);

            test("the second client sees them roll", || {
                run_until(
                    &mut [&mut server, &mut first, &mut second],
                    "second client seeing the first client roll",
                    |apps| remote_player_has::<Dodge>(apps[2], Dodge::is_rolling),
                );
            });
        });
    });

    given("two clients, one about to sneak", || {
        let (mut server, mut first, mut second) = connected_clients(5103);

        when("the first player switches sneaking on", || {
            hold_keys(&mut first, &[KeyCode::KeyC]);
            first.update();
            first
                .world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .clear();

            test("the second client sees them sneak", || {
                run_until(
                    &mut [&mut server, &mut first, &mut second],
                    "second client seeing the first client sneak",
                    |apps| remote_player_has::<Sneaking>(apps[2], |sneaking| sneaking.0),
                );
            });
        });
    });
}
