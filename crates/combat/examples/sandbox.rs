//! Swings at practice posts with the real attack and movement rules, with no server or
//! network. Move with WASD, turn the aim with Q and E, and click to attack. Run it with
//! `just sandbox combat`.

use bevy::prelude::*;
use combat::server::CombatServerPlugin;
use combat::{Attack, AttackInput, CombatConfig, Cut, Engaged, Struck, Target};
use lightyear::prelude::LocalTimeline;
use lightyear::prelude::input::native::ActionState;
use movement::{
    Body, Dodge, Drive, FlatSurface, MoveInput, MovementConfig, MovementSystems, PlayerPosition,
    Sneaking, VerticalSpeed, next_body,
};
use sandbox_kit::SandboxPlugin;

const MOVEMENT: MovementConfig = MovementConfig {
    sneak_speed: 1.5,
    run_speed: 6.4,
    dodge_lunge_speed: 9.0,
    dodge_lunge_secs: 0.5,
    dodge_rollout_speed: 1.7,
    dodge_rollout_secs: 0.55,
    dodge_recovery_secs: 0.3,
    dodge_recovery_speed: 1.5,
    jump_speed: 7.0,
    gravity: 18.0,
    ground_snap: 0.4,
    step_height: 0.4,
    step_speed: 2.4,
    body_radius: 0.4,
    world_half_extent: 10.0,
};
const CAPSULE_CENTER_HEIGHT: f32 = 0.9;
/// How fast Q and E turn the aim, in radians per second.
const AIM_RATE: f32 = 2.5;

/// The chain's timing, with travel that's only roughly a step into each cut.
fn combat_config() -> CombatConfig {
    let first = Cut {
        blow_secs: 0.4,
        chain_secs: 0.55,
        free_secs: 0.7,
        total_secs: 1.0,
        reach: 1.4,
        half_arc: 50.0_f32.to_radians(),
        bite_secs: 0.05,
        running_travel: vec![(0.0, 6.4), (0.2, 6.4), (0.4, 3.3), (0.7, 6.4)],
        standing_travel: vec![(0.05, 0.0), (0.25, 3.0), (0.5, 0.0)],
        way: Vec3::NEG_X,
        force: 1.0,
    };
    let back = Cut {
        blow_secs: 0.35,
        chain_secs: 0.5,
        free_secs: 0.65,
        total_secs: 0.95,
        way: Vec3::X,
        ..first.clone()
    };
    let chop = Cut {
        blow_secs: 0.5,
        chain_secs: 0.9,
        free_secs: 0.9,
        total_secs: 1.25,
        bite_secs: 0.1,
        way: Vec3::new(0.0, -1.0, -0.6),
        force: 1.8,
        ..first.clone()
    };
    CombatConfig {
        cuts: vec![first, back, chop],
        turn_rate: 10.0,
        stand_off: 1.05,
        path_half_width: 0.35,
        remember_secs: 0.3,
        running_angle: 100.0_f32.to_radians(),
        side_angle: 45.0_f32.to_radians(),
        travel_turn_rate: 8.0,
        engaged_secs: 6.0,
        chain_grace_secs: 0.35,
    }
}

/// A click waiting for the next tick, and where the player is aiming.
#[derive(Resource, Default)]
struct Aim {
    yaw: f32,
    clicked: bool,
    clicks: u8,
}

fn main() {
    let targets = [Vec3::new(0.0, 0.0, -4.0), Vec3::new(3.0, 0.0, -2.0)];
    App::new()
        .add_plugins(SandboxPlugin {
            title: "Combat".into(),
            ground_size: MOVEMENT.world_half_extent * 2.0,
            asset_folder: "assets".into(),
            processed: false,
        })
        .add_plugins(CombatServerPlugin {
            config: combat_config(),
            targets: targets.map(|at| Target { at, radius: 0.18 }).into(),
        })
        .insert_resource(MOVEMENT)
        .init_resource::<Aim>()
        // A networked app's tick counter, which staying in combat is timed by.
        .init_resource::<LocalTimeline>()
        .add_systems(FixedFirst, count_tick)
        .add_systems(Startup, spawn_player)
        .add_systems(FixedPreUpdate, read_input)
        .add_systems(FixedUpdate, move_player.in_set(MovementSystems::Simulate))
        .add_systems(Update, (aim, show_player, show_targets, draw_aim))
        .run();
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        PlayerPosition::default(),
        ActionState(MoveInput::default()),
        ActionState(AttackInput::default()),
        Mesh3d(meshes.add(Capsule3d::new(0.4, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.25, 0.65, 1.0))),
    ));
}

fn aim(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut aim: ResMut<Aim>,
) {
    let turn = f32::from(u8::from(keys.pressed(KeyCode::KeyQ)))
        - f32::from(u8::from(keys.pressed(KeyCode::KeyE)));
    aim.yaw += turn * AIM_RATE * time.delta_secs();
    aim.clicked |= buttons.just_pressed(MouseButton::Left);
}

fn read_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut aim: ResMut<Aim>,
    mut inputs: Query<(&mut ActionState<MoveInput>, &mut ActionState<AttackInput>)>,
) {
    if std::mem::take(&mut aim.clicked) {
        aim.clicks = AttackInput::next_click(aim.clicks);
    }
    let clicks = aim.clicks.max(AttackInput::NO_CLICKS);
    for (mut movement, mut attack) in &mut inputs {
        movement.0 = MoveInput {
            forward: keys.pressed(KeyCode::KeyW),
            back: keys.pressed(KeyCode::KeyS),
            left: keys.pressed(KeyCode::KeyA),
            right: keys.pressed(KeyCode::KeyD),
            ..default()
        };
        attack.0 = AttackInput {
            clicks,
            yaw: aim.yaw,
        };
    }
}

fn count_tick(mut timeline: ResMut<LocalTimeline>) {
    timeline.apply_delta(1);
}

/// The movement module's rules, run here because only an app may add its server plugin.
fn move_player(
    time: Res<Time<Fixed>>,
    mut players: Query<(
        &mut PlayerPosition,
        &mut VerticalSpeed,
        &mut Dodge,
        &mut Sneaking,
        &Drive,
        &ActionState<MoveInput>,
    )>,
) {
    for (mut position, mut vertical_speed, mut dodge, mut sneaking, drive, input) in &mut players {
        let body = Body {
            position: position.0,
            vertical_speed: vertical_speed.0,
            dodge: *dodge,
            sneaking: sneaking.0,
            drive: drive.0,
        };
        let delta = time.timestep().as_secs_f32();
        let next = next_body(body, input, delta, &MOVEMENT, &FlatSurface);
        position.0 = next.position;
        vertical_speed.0 = next.vertical_speed;
        *dodge = next.dodge;
        sneaking.0 = next.sneaking;
    }
}

fn show_player(mut players: Query<(&PlayerPosition, &mut Transform)>) {
    for (position, mut transform) in &mut players {
        transform.translation = position.0 + Vec3::Y * CAPSULE_CENTER_HEIGHT;
    }
}

/// Posts grow a little with each blow, which is enough to see them land.
fn show_targets(mut gizmos: Gizmos, targets: Query<(&Target, &Struck)>) {
    for (target, struck) in &targets {
        let height = 1.7 + 0.1 * struck.count as f32;
        let top = target.at + Vec3::Y * height;
        gizmos.line(target.at, top, Color::srgb(0.7, 0.45, 0.2));
        gizmos.sphere(top, target.radius, Color::srgb(0.7, 0.45, 0.2));
    }
}

/// Shows where a swing is aimed: white while it winds up, red once the blow has fallen.
/// A ring round the feet shows that the player is in combat.
fn draw_aim(
    mut gizmos: Gizmos,
    aim: Res<Aim>,
    config: Res<CombatConfig>,
    timeline: Res<LocalTimeline>,
    players: Query<(&PlayerPosition, &Attack, &Engaged)>,
) {
    for (position, attack, engaged) in &players {
        if engaged.is_engaged(timeline.tick()) {
            let flat = Quat::from_rotation_x(core::f32::consts::FRAC_PI_2);
            let ring = Isometry3d::new(position.0 + Vec3::Y * 0.05, flat);
            gizmos.circle(ring, 0.6, Color::srgb(0.9, 0.6, 0.2));
        }
        let from = position.0 + Vec3::Y * CAPSULE_CENTER_HEIGHT;
        let facing = Quat::from_rotation_y(aim.yaw) * Vec3::NEG_Z;
        gizmos.line(from, from + facing, Color::srgb(0.3, 0.9, 0.3));
        if attack.is_swinging(&config) {
            let color = match attack.fallen {
                true => Color::srgb(0.9, 0.2, 0.2),
                false => Color::WHITE,
            };
            let swing = Vec3::new(attack.direction.x, 0.0, attack.direction.y);
            gizmos.line(
                from,
                from + swing * attack.cut_in(&config).map_or(0.0, |cut| cut.reach),
                color,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    #[spec]
    fn reading_input() {
        given("a sandbox player who has clicked", || {
            let mut app = App::new();
            app.insert_resource(ButtonInput::<KeyCode>::default());
            app.insert_resource(Aim {
                yaw: 1.0,
                clicked: true,
                clicks: 0,
            });
            app.add_systems(Update, read_input);
            let player = app
                .world_mut()
                .spawn((
                    ActionState(MoveInput::default()),
                    ActionState(AttackInput::default()),
                ))
                .id();

            when("a tick reads the input", || {
                app.update();

                test("it asks for one attack where they aim", || {
                    let input = app.world().get::<ActionState<AttackInput>>(player).unwrap();
                    assert!(input.0.clicks == 2 && input.0.yaw == 1.0);
                    assert!(!app.world().resource::<Aim>().clicked);
                });
            });
        });
    }
}
