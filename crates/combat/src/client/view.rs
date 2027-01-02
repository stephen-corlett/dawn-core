//! Draws what can be struck, and rocks it and throws wood chips off it when a blow lands.

use super::BlowLanded;
use crate::Target;
use bevy::prelude::*;
use core::f32::consts::TAU;

/// How tall and wide the stand-in post is.
const STAND_IN_HEIGHT: f32 = 1.7;
const STAND_IN_RADIUS: f32 = 0.15;

/// How a target looks and takes a blow. The game supplies these.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct TargetLook {
    /// A glTF file, relative to the asset folder, standing on its origin. With none, a
    /// plain wooden cylinder stands in.
    pub model: Option<String>,
    /// A glTF file for what stays still round its foot while it rocks, if anything.
    pub foot: Option<String>,
    /// How far the first rock tips it, in radians.
    pub lean: f32,
    /// How many times it rocks back and forth each second.
    pub rocks_per_sec: f32,
    /// How long it takes to come to rest.
    pub settle_secs: f32,
    pub chips: ChipLook,
}

/// The wood chips a blow throws. Speeds are in meters a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipLook {
    pub count: u32,
    /// The size of each chip.
    pub size: Vec3,
    pub color: Color,
    /// How high up the target they come from.
    pub height: f32,
    /// How fast they fly back toward the striker.
    pub back_speed: f32,
    /// How fast they fly the way the axe goes.
    pub across_speed: f32,
    pub up_speed: f32,
    /// How much chips differ from each other, as a share of each speed.
    pub spread: f32,
    pub gravity: f32,
    pub life_secs: f32,
}

pub struct CombatViewPlugin {
    pub look: TargetLook,
}

impl Plugin for CombatViewPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.look.clone());
        app.add_systems(Update, ((draw_targets, rock_targets).chain(), fly_chips));
        app.add_observer(push_target);
        app.add_observer(throw_chips);
    }
}

/// A chip in the air.
#[derive(Component, Clone, Copy)]
struct Chip {
    velocity: Vec3,
    secs: f32,
}

/// The part of a drawn target that tips, about its foot.
#[derive(Component, Clone, Copy)]
struct Pivot(Entity);

/// A blow still being shaken off.
#[derive(Component, Clone, Copy)]
struct Rocking {
    /// The way it was pushed, on the XZ plane.
    away: Vec2,
    /// How hard, where 1 is an ordinary blow.
    force: f32,
    secs: f32,
}

fn draw_targets(
    look: Res<TargetLook>,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    targets: Query<(Entity, &Target), Without<Pivot>>,
    mut commands: Commands,
) {
    for (entity, target) in &targets {
        let pivot = commands
            .spawn((ChildOf(entity), Transform::default(), Visibility::default()))
            .id();
        commands.entity(entity).insert((
            Transform::from_translation(target.at),
            Visibility::default(),
            Pivot(pivot),
        ));
        if let Some(foot) = &look.foot {
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(foot.clone()));
            commands.spawn((ChildOf(entity), WorldAssetRoot(scene)));
        }
        match &look.model {
            Some(model) => {
                let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(model.clone()));
                commands.spawn((ChildOf(pivot), WorldAssetRoot(scene)));
            }
            None => {
                let wood = StandardMaterial {
                    base_color: Color::srgb(0.36, 0.24, 0.14),
                    perceptual_roughness: 0.9,
                    ..default()
                };
                commands.spawn((
                    ChildOf(pivot),
                    Mesh3d(meshes.add(Cylinder::new(STAND_IN_RADIUS, STAND_IN_HEIGHT))),
                    MeshMaterial3d(materials.add(wood)),
                    Transform::from_xyz(0.0, STAND_IN_HEIGHT * 0.5, 0.0),
                ));
            }
        }
    }
}

fn push_target(blow: On<BlowLanded>, targets: Query<&Pivot>, mut commands: Commands) {
    if let Ok(pivot) = targets.get(blow.target) {
        commands.entity(pivot.0).insert(Rocking {
            away: push(&blow),
            force: blow.force,
            secs: 0.0,
        });
    }
}

/// Which way the axe was going, in the world.
fn swept(blow: &BlowLanded) -> Vec3 {
    let along = Vec3::new(blow.direction.x, 0.0, blow.direction.y);
    let right = along.cross(Vec3::Y);
    (right * blow.way.x + Vec3::Y * blow.way.y - along * blow.way.z).normalize_or_zero()
}

/// Which way a blow pushes a target on the XZ plane: ahead of the striker, and the way the
/// axe was going.
fn push(blow: &BlowLanded) -> Vec2 {
    (blow.direction + swept(blow).xz()).normalize_or(blow.direction)
}

/// Every chip shares one mesh and one material, made at the first blow.
fn throw_chips(
    blow: On<BlowLanded>,
    look: Res<TargetLook>,
    targets: Query<&Target>,
    mut shared: Local<Option<(Handle<Mesh>, Handle<StandardMaterial>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let Ok(target) = targets.get(blow.target) else {
        return;
    };
    let chips = look.chips;
    let (mesh, material) = shared.get_or_insert_with(|| {
        let wood = StandardMaterial {
            base_color: chips.color,
            perceptual_roughness: 0.9,
            ..default()
        };
        let mesh = meshes.add(Cuboid::from_size(chips.size));
        (mesh, materials.add(wood))
    });
    let along = Vec3::new(blow.direction.x, 0.0, blow.direction.y);
    let sweep = swept(&blow);
    let from = target.at + Vec3::Y * chips.height - along * target.radius;
    for index in 0..chips.count {
        // Steps of unlike irrational numbers scatter them without any randomness.
        let vary = |step: f32| 1.0 + chips.spread * ((index as f32 * step).fract() * 2.0 - 1.0);
        let velocity = sweep * chips.across_speed * vary(0.618)
            - along * chips.back_speed * vary(0.414)
            + Vec3::Y * chips.up_speed * vary(0.732);
        commands.spawn((
            Chip {
                velocity,
                secs: 0.0,
            },
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(from)
                .with_rotation(Quat::from_rotation_y(index as f32 * 2.4)),
        ));
    }
}

fn fly_chips(
    time: Res<Time>,
    look: Res<TargetLook>,
    mut chips: Query<(Entity, &mut Chip, &mut Transform)>,
    mut commands: Commands,
) {
    let delta_secs = time.delta_secs();
    for (entity, mut chip, mut transform) in &mut chips {
        chip.secs += delta_secs;
        if chip.secs >= look.chips.life_secs {
            commands.entity(entity).despawn();
            continue;
        }
        chip.velocity.y -= look.chips.gravity * delta_secs;
        transform.translation += chip.velocity * delta_secs;
    }
}

fn rock_targets(
    time: Res<Time>,
    look: Res<TargetLook>,
    mut pivots: Query<(Entity, &mut Rocking, &mut Transform)>,
    mut commands: Commands,
) {
    for (entity, mut rocking, mut transform) in &mut pivots {
        rocking.secs += time.delta_secs();
        if rocking.secs >= look.settle_secs {
            transform.rotation = Quat::IDENTITY;
            commands.entity(entity).remove::<Rocking>();
            continue;
        }
        let away = Vec3::new(rocking.away.x, 0.0, rocking.away.y);
        let axis = Vec3::Y.cross(away).normalize_or_zero();
        transform.rotation = match axis == Vec3::ZERO {
            true => Quat::IDENTITY,
            false => Quat::from_axis_angle(axis, tip(rocking.secs, &look) * rocking.force),
        };
    }
}

/// How far from upright a struck target is. It starts by tipping away, and dies down.
fn tip(secs: f32, look: &TargetLook) -> f32 {
    let dying = (-4.0 * secs / look.settle_secs).exp();
    look.lean * dying * (TAU * look.rocks_per_sec * secs).sin()
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use core::time::Duration;

    const FRAME: Duration = Duration::from_millis(100);

    fn app(model: Option<String>) -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<Mesh>();
        app.init_asset::<StandardMaterial>();
        app.init_asset::<WorldAsset>();
        app.insert_resource(Time::<()>::default());
        app.add_plugins(CombatViewPlugin {
            look: TargetLook {
                foot: model.as_ref().map(|_| "foot.glb".into()),
                model,
                lean: 0.2,
                rocks_per_sec: 3.0,
                settle_secs: 0.5,
                chips: ChipLook {
                    count: 10,
                    size: Vec3::splat(0.03),
                    color: Color::WHITE,
                    height: 1.2,
                    back_speed: 2.0,
                    across_speed: 2.0,
                    up_speed: 1.0,
                    spread: 0.5,
                    gravity: 10.0,
                    life_secs: 0.75,
                },
            },
        });
        app
    }

    fn post(app: &mut App) -> Entity {
        let target = app
            .world_mut()
            .spawn(Target {
                at: Vec3::new(1.0, 2.0, 3.0),
                radius: 0.2,
            })
            .id();
        app.world_mut().run_schedule(Update);
        target
    }

    fn frame(app: &mut App) {
        app.world_mut().resource_mut::<Time>().advance_by(FRAME);
        app.world_mut().run_schedule(Update);
    }

    /// Where the top of a post is, from its foot.
    fn top(app: &App, target: Entity) -> Vec3 {
        let pivot = app.world().get::<Pivot>(target).unwrap().0;
        app.world().get::<Transform>(pivot).unwrap().rotation * Vec3::Y
    }

    fn strike(app: &mut App, target: Entity, direction: Vec2) {
        swing_at(app, target, direction, Vec3::NEG_X, 1.0);
    }

    fn swing_at(app: &mut App, target: Entity, direction: Vec2, way: Vec3, force: f32) {
        app.world_mut().trigger(BlowLanded {
            target,
            direction,
            own: true,
            way,
            force,
        });
        app.world_mut().flush();
    }

    /// How far the post's top has moved a frame after a blow from the south.
    fn pushed(way: Vec3, force: f32) -> Vec3 {
        let mut app = app(None);
        let target = post(&mut app);
        frame(&mut app);
        swing_at(&mut app, target, Vec2::NEG_Y, way, force);
        frame(&mut app);
        top(&app, target)
    }

    #[spec]
    fn showing_targets() {
        given("a target with no model", || {
            let mut app = app(None);
            let target = post(&mut app);

            when("it's drawn", || {
                test("it stands where it is, as a plain post", || {
                    let transform = app.world().get::<Transform>(target).unwrap();
                    assert_eq!(transform.translation, Vec3::new(1.0, 2.0, 3.0));
                    let meshes = app.world_mut().query::<&Mesh3d>().iter(app.world()).count();
                    assert_eq!(meshes, 1);
                });
            });

            when("a blow pushes it east", || {
                strike(&mut app, target, Vec2::X);
                frame(&mut app);
                let pushed = top(&app, target);
                for _ in 0..10 {
                    frame(&mut app);
                }

                test("it tips away from the blow", || {
                    assert!(pushed.x > 0.05, "{pushed}");
                });

                test("it comes back upright", || {
                    assert_eq!(top(&app, target), Vec3::Y);
                });
            });

            when("a blow has no direction", || {
                strike(&mut app, target, Vec2::ZERO);
                frame(&mut app);

                test("it stays upright", || {
                    assert_eq!(top(&app, target), Vec3::Y);
                });
            });
        });

        given("the ways a cut can travel", || {
            when("each strikes a post from the south", || {
                let leftward = pushed(Vec3::NEG_X, 1.0);
                let rightward = pushed(Vec3::X, 1.0);
                let chop = pushed(Vec3::new(0.0, -1.0, -0.6), 1.0);
                let hard_chop = pushed(Vec3::new(0.0, -1.0, -0.6), 2.0);

                test("the post goes ahead, and the way the axe went", || {
                    assert!(leftward.x < 0.0 && leftward.z < 0.0, "{leftward}");
                    assert!(rightward.x > 0.0 && rightward.z < 0.0, "{rightward}");
                    assert!(chop.x.abs() < 1e-4 && chop.z < 0.0, "{chop}");
                });

                test("a harder blow rocks it further", || {
                    assert!(hard_chop.z < chop.z * 1.5, "{hard_chop} {chop}");
                });
            });
        });

        given("a target struck from the south", || {
            let mut app = app(None);
            let target = post(&mut app);
            strike(&mut app, target, Vec2::NEG_Y);
            let chips = |app: &mut App| -> Vec<Vec3> {
                app.world_mut()
                    .query_filtered::<&Transform, With<Chip>>()
                    .iter(app.world())
                    .map(|chip| chip.translation - Vec3::new(1.0, 2.0, 3.0))
                    .collect()
            };

            when("the blow lands", || {
                let thrown = chips(&mut app);

                test("chips start on the striker's side, up the post", || {
                    assert_eq!(thrown.len(), 10);
                    for chip in thrown {
                        assert!(chip.distance(Vec3::new(0.0, 1.2, 0.2)) < 1e-4, "{chip}");
                    }
                });
            });

            when("a moment passes", || {
                frame(&mut app);
                let flying = chips(&mut app);

                test("they fly back and to the striker's left", || {
                    for chip in flying {
                        assert!(chip.x < 0.0 && chip.z > 0.2, "{chip}");
                    }
                });
            });

            when("their time is up", || {
                for _ in 0..8 {
                    frame(&mut app);
                }

                test("they're gone", || {
                    assert!(chips(&mut app).is_empty());
                });
            });

            when("something that isn't drawn is struck", || {
                let nothing = app.world_mut().spawn_empty().id();
                strike(&mut app, nothing, Vec2::X);

                test("no more chips fly", || {
                    assert_eq!(chips(&mut app).len(), 10);
                });
            });
        });

        given("a target with a model", || {
            let mut app = app(Some("post.glb".into()));
            post(&mut app);

            when("it's drawn", || {
                test("its model tips, and its foot stays still", || {
                    let target = app
                        .world_mut()
                        .query_filtered::<Entity, With<Target>>()
                        .single(app.world())
                        .unwrap();
                    let pivot = app.world().get::<Pivot>(target).unwrap().0;
                    let mut scenes: Vec<Entity> = app
                        .world_mut()
                        .query_filtered::<&ChildOf, With<WorldAssetRoot>>()
                        .iter(app.world())
                        .map(ChildOf::parent)
                        .collect();
                    scenes.sort_by_key(|&parent| parent == pivot);
                    assert_eq!(scenes, [target, pivot]);
                });
            });
        });
    }
}
