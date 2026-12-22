use bdd::spec;
use bevy::prelude::*;
use core::time::Duration;
use foundation::player::PlayerId;
use movement::PlayerPosition;
use protocol::Ground;
use server::config::ServerConfig;
use server::{add_server, build_app};
use test_support::fake_client::{FakeClientSettings, fake_client_app};
use test_support::{count, local_addr, prepare, run_for, run_until};

const SAMPLE_ZONE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../world/assets/zones/sample.ron"
);

fn zone_server(port: u16) -> App {
    prepare(build_app(ServerConfig {
        bind_addr: local_addr(port),
        zone_file: Some(SAMPLE_ZONE.into()),
        ..ServerConfig::dev_default()
    }))
}

fn player_position(app: &mut App) -> Vec3 {
    app.world_mut()
        .query_filtered::<&PlayerPosition, With<PlayerId>>()
        .single(app.world())
        .unwrap()
        .0
}

#[spec]
fn zones() {
    given("a server told to run a zone that doesn't exist", || {
        let config = ServerConfig {
            zone_file: Some("no/such/zone.ron".into()),
            ..ServerConfig::dev_default()
        };

        when("it's put together", || {
            let error = add_server(&mut App::new(), config).unwrap_err();

            test("it names the missing file instead of panicking", || {
                assert!(error.contains("no/such/zone.ron"), "{error}");
            });
        });
    });

    given("a server running a zone and a client", || {
        let mut server = zone_server(5291);
        let mut client = prepare(fake_client_app(FakeClientSettings::new(5291, 1)));
        let start = Ground::load(Some(SAMPLE_ZONE)).unwrap().start();

        when("the client connects", || {
            run_until(&mut [&mut server, &mut client], "player to spawn", |apps| {
                count::<With<PlayerId>>(apps[0]) == 1
            });

            test(
                "the player appears at the zone's first place, and stays on the ground",
                || {
                    assert_eq!(player_position(&mut server), start);
                    run_for(&mut [&mut server, &mut client], Duration::from_secs(1));
                    assert!(player_position(&mut server).distance(start) < 0.1);
                },
            );
        });
    });
}
