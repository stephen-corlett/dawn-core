//! The headless, authoritative game server. This crate assembles the game module
//! plugins and owns player connections. Game rules belong in game module crates.

pub mod config;
pub mod failures;
pub mod network;

use bevy::app::ScheduleRunnerPlugin;
use bevy::diagnostic::DiagnosticsPlugin;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use combat::Target;
use combat::server::CombatServerPlugin;
use config::ServerConfig;
use core::time::Duration;
use foundation::net::tick_duration;
use lightyear::prelude::server::ServerPlugins;
use movement::server::MovementServerPlugin;
use protocol::{Ground, ProtocolPlugin, combat_config};

/// How long the main loop sleeps between updates, so an idle server doesn't
/// spin a CPU core.
const LOOP_WAIT: Duration = Duration::from_millis(5);

/// Builds the server without starting it, so tests can step it by hand.
pub fn build_app(config: ServerConfig) -> App {
    let mut app = App::new();
    add_server(&mut app, config).expect("the zone can be loaded");
    app
}

/// Adds the whole server to an app, or explains why its zone can't be loaded.
pub fn add_server(app: &mut App, config: ServerConfig) -> Result<(), String> {
    let ground = Ground::load(config.zone_file.as_deref())?;
    app.add_plugins((
        MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(LOOP_WAIT)),
        TransformPlugin,
        StatesPlugin,
        DiagnosticsPlugin,
    ));
    app.add_plugins(ServerPlugins {
        tick_duration: tick_duration(),
    });
    app.add_plugins(ProtocolPlugin);
    app.add_plugins((
        MovementServerPlugin {
            config: ground.movement_config(),
            surface: ground.surface(),
        },
        CombatServerPlugin {
            config: combat_config(),
            targets: ground
                .practice_posts()
                .into_iter()
                .map(|(at, radius)| Target { at, radius })
                .collect(),
        },
        network::ServerNetworkPlugin {
            config,
            start: ground.start(),
        },
    ));
    Ok(())
}
