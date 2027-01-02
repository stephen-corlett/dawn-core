//! The game client. This crate assembles the game module plugins and owns the
//! connection. Game features belong in game module crates.

pub mod config;
pub mod cook;
pub mod look;
pub mod network;

use bevy::asset::AssetMode;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use combat::client::{AttackBindings, CombatClientPlugin};
use config::ClientConfig;
use foundation::net::tick_duration;
use lightyear::prelude::client::ClientPlugins;
use movement::client::{MoveBindings, MovementClientPlugin};
use network::ClientNetworkPlugin;
use protocol::{Ground, ProtocolPlugin, combat_config};

/// Reads the cooked assets in `folder`. It never cooks them itself, because `just cook` does.
pub fn cooked_assets(folder: &str) -> AssetPlugin {
    AssetPlugin {
        file_path: folder.into(),
        processed_file_path: folder.into(),
        mode: AssetMode::Processed,
        use_asset_processor_override: Some(false),
        ..default()
    }
}

/// The movement plugin with this game's tuning and default keys.
pub fn movement_plugin(ground: &Ground) -> MovementClientPlugin {
    MovementClientPlugin {
        config: ground.movement_config(),
        bindings: MoveBindings {
            forward: vec![KeyCode::KeyW, KeyCode::ArrowUp],
            back: vec![KeyCode::KeyS, KeyCode::ArrowDown],
            left: vec![KeyCode::KeyA, KeyCode::ArrowLeft],
            right: vec![KeyCode::KeyD, KeyCode::ArrowRight],
            jump: vec![KeyCode::Space],
            dodge: vec![KeyCode::ControlLeft],
            sneak: vec![KeyCode::KeyC],
        },
        surface: ground.surface(),
    }
}

/// The combat plugin with this game's tuning and default button.
pub fn combat_plugin() -> CombatClientPlugin {
    CombatClientPlugin {
        config: combat_config(),
        bindings: AttackBindings {
            attack: vec![MouseButton::Left],
        },
    }
}

/// Builds the client without a window, for tests.
pub fn build_headless_app(config: ClientConfig) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin, StatesPlugin));
    app.add_plugins(ClientPlugins {
        tick_duration: tick_duration(),
    });
    app.add_plugins(ProtocolPlugin);
    let ground = Ground::load(config.zone_file.as_deref()).expect("the zone can be loaded");
    app.add_plugins((
        ClientNetworkPlugin { config },
        movement_plugin(&ground),
        combat_plugin(),
    ));
    app
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    #[spec]
    fn reading_assets() {
        given("a folder of cooked assets", || {
            let plugin = cooked_assets("cooked");

            when("the asset plugin is made", || {
                test("it reads processed assets from that folder", || {
                    assert_eq!(plugin.processed_file_path, "cooked");
                    assert!(matches!(plugin.mode, AssetMode::Processed));
                });

                test("it never cooks them itself", || {
                    assert_eq!(plugin.use_asset_processor_override, Some(false));
                });
            });
        });
    }
}
