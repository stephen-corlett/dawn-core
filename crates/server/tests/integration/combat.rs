use bdd::spec;
use bevy::prelude::*;
use combat::{Attack, Engaged, Struck, Target};
use core::time::Duration;
use foundation::player::PlayerId;
use server::build_app;
use server::config::ServerConfig;
use test_support::fake_client::{FakeClientSettings, ScriptedAttack, fake_client_app};
use test_support::{count, local_addr, prepare, run_for, run_until};

/// Level ground, with one post within reach of where players arrive and one beyond it.
const SHAPE: &str = r#"
    ZoneShape(
        name: "test yard",
        seed: 7,
        base_height: 5.0,
        detail: Detail(height: 0.0, spacing: 10.0),
        strokes: [],
        blocked: [],
        places: [Place(name: "the arrival", why: "Where players come in", at: (100.0, 100.0))],
        practice_posts: [(100.0, 98.5), (100.0, 94.0)],
    )
"#;

fn server_with_posts(port: u16) -> App {
    let folder = std::env::temp_dir().join(format!("dawn-combat-{}-{port}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("shape.ron");
    std::fs::write(&file, SHAPE).unwrap();
    prepare(build_app(ServerConfig {
        bind_addr: local_addr(port),
        zone_file: Some(file.to_str().unwrap().into()),
        ..ServerConfig::dev_default()
    }))
}

/// How many blows the post this far north of the arrival has taken.
fn blows(app: &mut App, north: f32) -> u32 {
    app.world_mut()
        .query::<(&Target, &Struck)>()
        .iter(app.world())
        .find(|(target, _)| (100.0 - target.at.z - north).abs() < 0.1)
        .expect("the post stands")
        .1
        .count
}

fn swings(app: &mut App) -> u32 {
    app.world_mut()
        .query::<&Attack>()
        .iter(app.world())
        .map(|attack| attack.swing)
        .sum()
}

#[spec]
fn attacking() {
    given("a client that has arrived beside a practice post", || {
        let mut server = server_with_posts(5221);
        let mut client = prepare(fake_client_app(FakeClientSettings::new(5221, 1)));
        run_until(&mut [&mut server, &mut client], "player to spawn", |apps| {
            count::<With<PlayerId>>(apps[0]) == 1
        });

        when("it attacks", || {
            // A click sent before the client's clock has settled is lost, so it clicks until
            // the server has seen one.
            run_until(&mut [&mut server, &mut client], "a swing", |apps| {
                apps[1].world_mut().resource_mut::<ScriptedAttack>().click();
                swings(apps[0]) > 0
            });
            apps_settle(&mut server, &mut client);

            test(
                "only the post within reach is struck, once, and the client knows it",
                || {
                    assert_eq!(swings(&mut server), 1);
                    assert_eq!(blows(&mut server, 1.5), 1);
                    assert_eq!(blows(&mut server, 6.0), 0);
                    run_until(&mut [&mut server, &mut client], "the record", |apps| {
                        count::<With<Target>>(apps[1]) == 2 && blows(apps[1], 1.5) == 1
                    });
                    // The record has to name the player as the client knows them.
                    let mine = client
                        .world_mut()
                        .query_filtered::<Entity, With<PlayerId>>()
                        .single(client.world())
                        .unwrap();
                    let mut records = client.world_mut().query::<&Struck>();
                    assert!(records.iter(client.world()).any(|struck| struck.by == mine));

                    // Both sides agree when combat ends.
                    let until = |app: &mut App| {
                        let mut engaged = app.world_mut().query::<&Engaged>();
                        engaged.single(app.world()).unwrap().until
                    };
                    assert!(until(&mut server).0 > 0);
                    assert_eq!(until(&mut client), until(&mut server));
                },
            );
        });
    });
}

#[spec]
fn chaining() {
    given("a client that has arrived beside a practice post", || {
        let mut server = server_with_posts(5222);
        let mut client = prepare(fake_client_app(FakeClientSettings::new(5222, 1)));
        run_until(&mut [&mut server, &mut client], "player to spawn", |apps| {
            count::<With<PlayerId>>(apps[0]) == 1
        });

        when("it clicks steadily", || {
            let mut landed = Vec::new();
            let mut blows_seen = 0;
            run_until(&mut [&mut server, &mut client], "four blows", |apps| {
                apps[1].world_mut().resource_mut::<ScriptedAttack>().click();
                let mut records = apps[0].world_mut().query::<&Struck>();
                for struck in records.iter(apps[0].world()) {
                    if struck.count > blows_seen {
                        blows_seen = struck.count;
                        landed.push(struck.cut);
                    }
                }
                landed.len() >= 4
            });

            test(
                "the three cuts land in turn, and the chain starts over",
                || {
                    assert_eq!(landed, [0, 1, 2, 0]);
                },
            );
        });
    });
}

/// Runs for long enough for a swing to finish.
fn apps_settle(server: &mut App, client: &mut App) {
    run_for(&mut [server, client], Duration::from_millis(1500));
}
