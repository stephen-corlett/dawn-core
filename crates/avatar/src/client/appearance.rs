//! Gives each displayed player a body, built from separate glTF parts on one skeleton. A
//! part can cover regions of another, such as clothes over skin, and those aren't drawn.
//!
//! The models hold no animations, and the clips live in their own file so that every
//! body can share them. glTF only wires bones to an animation player when a file has
//! both, so this does that wiring itself. It also puts what a player holds in their hand.

use super::AvatarSystems;
use super::animation::{AvatarClips, GRIP_GROUP, Rig};
use super::lean::Upright;
use super::motion::{Glide, Stride};
use super::swing::Swing;
use bevy::animation::{AnimatedBy, AnimationTargetId};
use bevy::camera::visibility::VisibilitySystems;
use bevy::platform::collections::HashSet;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use lightyear::prelude::*;
use movement::PlayerPosition;

/// What a player looks like.
#[derive(Clone, Debug, PartialEq)]
pub struct AppearanceConfig {
    /// What to wear together, the body included. They must share a skeleton with the
    /// animation clips.
    pub parts: Vec<WornPart>,
    /// Turns the models to face negative Z, as radians around the up axis.
    pub model_yaw: f32,
    /// What every player holds, if anything.
    pub held: Option<HeldItem>,
}

/// Something held, such as a tool. Its model's origin goes where the bone is.
#[derive(Clone, Debug, PartialEq)]
pub struct HeldItem {
    /// A glTF file, relative to the asset folder.
    pub file: String,
    /// The name of the bone in the first worn part, the body, that it hangs from.
    pub bone: String,
    /// The glTF animation index, in the clip library, of the grip that the fingers of the
    /// bone's hand keep while they hold this, whatever else the body does.
    pub grip_clip: Option<usize>,
}

/// Marks the part whose bone is to hold something.
#[derive(Component)]
struct Holds(HeldItem);

/// One thing a player wears: the bare body itself, or an item on it.
#[derive(Clone, Debug, PartialEq)]
pub struct WornPart {
    /// A glTF file, relative to the asset folder.
    pub file: String,
    /// Names of the glTF nodes that this part covers, such as regions of the body. They
    /// aren't drawn while it's worn.
    pub covers: Vec<String>,
}

/// The names a worn part covers. Changing or removing the part updates what's drawn.
#[derive(Component)]
struct Covers(Vec<String>);

/// Marks a part whose glTF nodes exist.
#[derive(Component)]
struct Loaded;

/// Marks a node that isn't drawn because something worn covers it.
#[derive(Component)]
struct Covered;

/// Covered names that nothing worn has, kept so that each is only warned about once.
#[derive(Resource, Default)]
struct UnknownRegions(HashSet<String>);

/// Marks a player that has been given a body.
#[derive(Component)]
pub(super) struct Avatar;

pub(super) struct AppearancePlugin {
    pub config: AppearanceConfig,
}

impl Plugin for AppearancePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Appearance(self.config.clone()));
        app.init_resource::<UnknownRegions>();
        app.add_systems(Update, add_avatars.in_set(AvatarSystems::Appear));
        // After scenes spawn, so that a covered region is never drawn, even for a frame.
        app.add_systems(
            PostUpdate,
            (hold_items, cover_regions).before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

#[derive(Resource)]
struct Appearance(AppearanceConfig);

/// Filtering on `Predicted` and `Interpolated` skips the replicated data before it's
/// ready to display.
fn add_avatars(
    mut commands: Commands,
    assets: Res<AssetServer>,
    appearance: Res<Appearance>,
    clips: Res<AvatarClips>,
    players: Query<
        (Entity, &PlayerPosition),
        (Or<(With<Predicted>, With<Interpolated>)>, Without<Avatar>),
    >,
) {
    for (player, position) in &players {
        commands.entity(player).insert((
            Avatar,
            Glide::default(),
            Stride::default(),
            Swing::default(),
            Transform::from_translation(position.0),
            Visibility::default(),
        ));
        let upright = Quat::from_rotation_y(appearance.0.model_yaw);
        let rig = commands
            .spawn((
                ChildOf(player),
                Rig::default(),
                AnimationPlayer::default(),
                AnimationTransitions::new(),
                AnimationGraphHandle(clips.graph.clone()),
                Upright(upright),
                Transform::from_rotation(upright),
                Visibility::default(),
            ))
            .id();
        for (index, part) in appearance.0.parts.iter().enumerate() {
            let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(part.file.clone()));
            let mut worn = commands.spawn((
                ChildOf(rig),
                Covers(part.covers.clone()),
                WorldAssetRoot(scene),
            ));
            worn.observe(connect_bones);
            // Each part has a skeleton of its own, and only the body's hand holds things.
            if let (0, Some(held)) = (index, &appearance.0.held) {
                worn.insert(Holds(held.clone()));
            }
        }
    }
}

/// Hangs each held item from its bone, once the body that has the bone has loaded, and
/// hands the fingers of that hand over to the grip. The item's bone stays with the pose, so
/// that a swing can turn and slide the item in the hand.
fn hold_items(
    assets: Res<AssetServer>,
    clips: Res<AvatarClips>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    parents: Query<&ChildOf>,
    targets: Query<&AnimationTargetId>,
    bodies: Query<(Entity, &Holds), Added<Loaded>>,
    descendants: Query<&Children>,
    names: Query<&Name>,
    mut commands: Commands,
) {
    for (body, Holds(held)) in &bodies {
        let bone = descendants
            .iter_descendants(body)
            .find(|&node| names.get(node).is_ok_and(|name| name.as_str() == held.bone));
        let Some(bone) = bone else {
            warn!(
                "The body has no bone named {:?} to hold things with",
                held.bone
            );
            continue;
        };
        if held.grip_clip.is_some()
            && let Ok(hand) = parents.get(bone)
            && let Some(mut graph) = graphs.get_mut(&clips.graph)
        {
            let fingers = descendants
                .iter_descendants(hand.parent())
                .filter(|&below| below != bone);
            for below in fingers {
                if let Ok(&target) = targets.get(below) {
                    graph.add_target_to_mask_group(target, GRIP_GROUP);
                }
            }
        }
        let scene = assets.load(GltfAssetLabel::Scene(0).from_asset(held.file.clone()));
        commands.spawn((ChildOf(bone), WorldAssetRoot(scene)));
    }
}

/// Connects a finished part's bones to the animation player of the rig it belongs to.
/// Bevy wraps each glTF scene in an entity of its own, which clips don't count as part
/// of a bone's path, so the walk starts on the wrapper's children.
fn connect_bones(
    ready: On<WorldInstanceReady>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut commands: Commands,
) {
    connect_part(ready.entity, &parents, &children, &names, &mut commands);
}

fn connect_part(
    part: Entity,
    parents: &Query<&ChildOf>,
    children: &Query<&Children>,
    names: &Query<&Name>,
    commands: &mut Commands,
) {
    let Ok(rig) = parents.get(part).map(ChildOf::parent) else {
        return;
    };
    let wrappers = children.get(part).into_iter().flatten();
    for root in wrappers.flat_map(|&wrapper| children.get(wrapper).into_iter().flatten()) {
        connect_node(*root, rig, &mut Vec::new(), children, names, commands);
    }
    commands.entity(part).insert(Loaded);
}

/// Clips find a bone by the chain of names leading to it, starting at the glTF root.
fn connect_node(
    node: Entity,
    rig: Entity,
    path: &mut Vec<Name>,
    children: &Query<&Children>,
    names: &Query<&Name>,
    commands: &mut Commands,
) {
    let Ok(name) = names.get(node) else {
        return;
    };
    path.push(name.clone());
    commands
        .entity(node)
        .insert((AnimationTargetId::from_names(path.iter()), AnimatedBy(rig)));
    for child in children.get(node).into_iter().flatten() {
        connect_node(*child, rig, path, children, names, commands);
    }
    path.pop();
}

/// Hides what the loaded parts of each body cover, and shows again what they no longer do.
/// Hidden nodes cast no shadows either.
fn cover_regions(
    rigs: Query<(Entity, Ref<Children>), With<Rig>>,
    parts: Query<(Ref<Covers>, Option<Ref<Loaded>>)>,
    descendants: Query<&Children>,
    nodes: Query<(&Name, Has<Covered>)>,
    mut unknown: ResMut<UnknownRegions>,
    mut commands: Commands,
) {
    for (rig, worn) in &rigs {
        let worn_parts = || worn.iter().filter_map(|part| parts.get(part).ok());
        let changed = worn.is_changed()
            || worn_parts().any(|(covers, loaded)| {
                covers.is_changed() || loaded.is_some_and(|loaded| loaded.is_added())
            });
        if !changed {
            continue;
        }
        let covered: HashSet<&str> = worn_parts()
            .filter(|(_, loaded)| loaded.is_some())
            .flat_map(|(covers, _)| &covers.into_inner().0)
            .map(String::as_str)
            .collect();
        let mut found = HashSet::new();
        for node in descendants.iter_descendants(rig) {
            let Ok((name, was_covered)) = nodes.get(node) else {
                continue;
            };
            if let Some(&name) = covered.get(name.as_str()) {
                found.insert(name);
                commands.entity(node).insert((Covered, Visibility::Hidden));
            } else if was_covered {
                commands
                    .entity(node)
                    .remove::<Covered>()
                    .insert(Visibility::Inherited);
            }
        }
        // A name may only be missing because its part is still loading.
        if worn_parts().any(|(_, loaded)| loaded.is_none()) {
            continue;
        }
        for name in covered.difference(&found) {
            if unknown.0.insert((*name).to_owned()) {
                warn!(
                    "A worn part covers {name:?}, but nothing worn has that name, so it hides nothing"
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::animation::AnimationPlugin;
    use super::super::{AnimationConfig, ClipIndices, FlinchConfig, GaitClip};
    use super::*;
    use bdd::spec;
    use bevy::ecs::system::RunSystemOnce;
    use core::f32::consts::PI;
    use movement::MovementConfig;

    const GAIT_CLIP: GaitClip = GaitClip {
        speed: 1.0,
        slowest_rate: 0.5,
        fastest_rate: 2.0,
        step_offset: 0.0,
    };

    fn appearance_app() -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<AnimationClip>();
        app.init_asset::<AnimationGraph>();
        app.init_asset::<WorldAsset>();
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
        app.add_plugins(AnimationPlugin {
            grip_clip: None,
            config: AnimationConfig {
                library: "clips.glb".into(),
                clips: ClipIndices {
                    idle: 0,
                    sneak_idle: 7,
                    sneak: 1,
                    walk: 9,
                    run: 2,
                    roll: 8,
                    jump_start: 4,
                    falling: 5,
                    landing: 6,
                    guard: None,
                    guard_run: None,
                    pivots: None,
                    guard_pivots: None,
                    cuts: Vec::new(),
                },
                guard_fade_secs: 0.4,
                chain_fade_secs: 0.05,
                pivot_fade_secs: 0.06,
                sneak_clip: GAIT_CLIP,
                walk_clip: GAIT_CLIP,
                run_clip: GAIT_CLIP,
                guard_run_clip: GAIT_CLIP,
                walk_below: 0.5,
                jump_rate: 2.0,
                lunge_rate: 2.5,
                rollout_rate: 1.5,
                fade_secs: 0.1,
                stop_fade_secs: 0.4,
                jump_fade_secs: 0.06,
                fall_fade_secs: 0.25,
                moving_speed: 0.3,
                waist: default(),
                neck: Vec::new(),
                flinch: FlinchConfig {
                    soft_speed: 3.0,
                    hard_speed: 8.0,
                    in_secs: 0.05,
                    out_secs: 0.25,
                    bends: vec![],
                    drops: vec![],
                },
            },
        });
        app.add_plugins(AppearancePlugin {
            config: AppearanceConfig {
                parts: vec![
                    worn("body.gltf", &[]),
                    worn("item.gltf", &["hips", "thighs"]),
                ],
                model_yaw: PI,
                held: None,
            },
        });
        app
    }

    fn worn(file: &str, covers: &[&str]) -> WornPart {
        WornPart {
            file: file.into(),
            covers: covers.iter().map(|&name| name.to_owned()).collect(),
        }
    }

    /// A dressed player, and their body and item parts, neither loaded yet.
    fn dressed_player(app: &mut App) -> [Entity; 2] {
        app.world_mut()
            .spawn((PlayerPosition::default(), Predicted));
        app.world_mut().run_schedule(Update);
        let mut parts = app.world_mut().query::<(Entity, &Covers)>();
        let mut parts: Vec<(Entity, usize)> = parts
            .iter(app.world())
            .map(|(part, covers)| (part, covers.0.len()))
            .collect();
        parts.sort_by_key(|&(_, covered)| covered);
        [parts[0].0, parts[1].0]
    }

    /// Gives a part the nodes its glTF scene would, and finishes loading it.
    fn load(app: &mut App, part: Entity, names: &[&str]) -> Vec<Entity> {
        let wrapper = named(app, "Scene", part);
        let armature = named(app, "Armature", wrapper);
        let nodes = names
            .iter()
            .map(|name| {
                let node = named(app, name, armature);
                app.world_mut()
                    .entity_mut(node)
                    .insert(Visibility::default());
                node
            })
            .collect();
        finish_loading(app, part);
        app.world_mut().run_schedule(PostUpdate);
        nodes
    }

    fn hidden(app: &App, nodes: &[Entity]) -> Vec<bool> {
        nodes
            .iter()
            .map(|&node| app.world().get::<Visibility>(node) == Some(&Visibility::Hidden))
            .collect()
    }

    fn unknown_names(app: &App) -> Vec<String> {
        let unknown = &app.world().resource::<UnknownRegions>().0;
        let mut names: Vec<String> = unknown.iter().cloned().collect();
        names.sort();
        names
    }

    fn rig_count(app: &mut App) -> usize {
        let mut rigs = app.world_mut().query::<&Rig>();
        rigs.iter(app.world()).count()
    }

    fn named(app: &mut App, name: &str, parent: Entity) -> Entity {
        app.world_mut()
            .spawn((Name::new(name.to_owned()), ChildOf(parent)))
            .id()
    }

    fn target_of(app: &App, bone: Entity) -> Option<AnimationTargetId> {
        app.world().get::<AnimationTargetId>(bone).copied()
    }

    fn id_for(names: &[&str]) -> Option<AnimationTargetId> {
        let names: Vec<Name> = names
            .iter()
            .map(|name| Name::new((*name).to_owned()))
            .collect();
        Some(AnimationTargetId::from_names(names.iter()))
    }

    fn finish_loading(app: &mut App, part: Entity) {
        app.world_mut()
            .run_system_once(
                move |parents: Query<&ChildOf>,
                      children: Query<&Children>,
                      names: Query<&Name>,
                      mut commands: Commands| {
                    connect_part(part, &parents, &children, &names, &mut commands);
                },
            )
            .expect("the system runs");
    }

    #[spec]
    fn holding_things() {
        given("a player who holds an axe", || {
            let mut app = appearance_app();
            app.world_mut().resource_mut::<Appearance>().0.held = Some(HeldItem {
                file: "axe.glb".into(),
                bone: "grip_r".into(),
                grip_clip: Some(11),
            });
            app.world_mut()
                .spawn((PlayerPosition::default(), Predicted));
            app.world_mut().run_schedule(Update);
            let body = app
                .world_mut()
                .query_filtered::<Entity, With<Holds>>()
                .single(app.world())
                .expect("only the body holds things");
            let items = |app: &mut App, bone: Entity| {
                let children = app.world().get::<Children>(bone);
                children.map_or(0, |children| children.len())
            };

            when("the body loads with that bone", || {
                let bones = load(&mut app, body, &["grip_r", "index_01_r"]);

                test("the axe hangs from it", || {
                    assert_eq!(items(&mut app, bones[0]), 1);
                });

                test(
                    "the grip has the hand's fingers, and the pose keeps the hand and the axe",
                    || {
                        let graph = app.world().resource::<AvatarClips>().graph.clone();
                        let graphs = app.world().resource::<Assets<AnimationGraph>>();
                        let masked = &graphs.get(&graph).unwrap().mask_groups;
                        let hand = app.world().get::<ChildOf>(bones[0]).unwrap().parent();
                        let gripped = [bones[1], hand, bones[0]]
                            .map(|bone| masked.contains_key(&target_of(&app, bone).unwrap()));
                        assert_eq!(gripped, [true, false, false]);
                    },
                );
            });

            when("the body loads without that bone", || {
                let bones = load(&mut app, body, &["hand_r"]);

                test("nothing is held", || {
                    assert_eq!(items(&mut app, bones[0]), 0);
                });
            });
        });
    }

    #[spec]
    fn giving_players_bodies() {
        given("a predicted player", || {
            let mut app = appearance_app();
            let start = Vec3::new(1.0, 2.0, 3.0);
            let player = app
                .world_mut()
                .spawn((PlayerPosition(start), Predicted))
                .id();

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);
                let (rig, parent) = app
                    .world_mut()
                    .query_filtered::<(Entity, &ChildOf), With<Rig>>()
                    .single(app.world())
                    .map(|(rig, parent)| (rig, parent.parent()))
                    .expect("there is one rig");

                test("the rig belongs to the player", || {
                    assert_eq!(parent, player);
                });

                test("the body starts where the player is", || {
                    let transform = app.world().get::<Transform>(player).unwrap();
                    assert_eq!(transform.translation, start);
                });

                test("the rig turns the model to face forward", || {
                    let transform = app.world().get::<Transform>(rig).unwrap();
                    assert_eq!(transform.rotation, Quat::from_rotation_y(PI));
                });

                test("the rig wears every part", || {
                    assert_eq!(app.world().get::<Children>(rig).unwrap().len(), 2);
                });
            });

            when("two frames run", || {
                app.world_mut().run_schedule(Update);
                app.world_mut().run_schedule(Update);

                test("the player only gets one body", || {
                    assert_eq!(rig_count(&mut app), 1);
                });
            });
        });

        given("an interpolated player", || {
            let mut app = appearance_app();
            app.world_mut()
                .spawn((PlayerPosition::default(), Interpolated));

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);

                test("they get a body too", || {
                    assert_eq!(rig_count(&mut app), 1);
                });
            });
        });

        given("replicated data that isn't ready to display", || {
            let mut app = appearance_app();
            app.world_mut().spawn(PlayerPosition::default());

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);

                test("it gets no body", || {
                    assert_eq!(rig_count(&mut app), 0);
                });
            });
        });
    }

    #[spec]
    fn covering_regions() {
        given("a player wearing an item that covers two regions", || {
            let mut app = appearance_app();
            let [body, item] = dressed_player(&mut app);
            let regions = ["hips", "thighs", "calves"];

            when("the body loads first", || {
                let skin = load(&mut app, body, &regions);
                let before = hidden(&app, &skin);
                load(&mut app, item, &["cloth"]);

                test("nothing is covered before the item loads", || {
                    assert_eq!(before, [false, false, false]);
                });

                test("only the covered regions are hidden", || {
                    assert_eq!(hidden(&app, &skin), [true, true, false]);
                });

                test("they stay hidden on later frames", || {
                    app.world_mut().run_schedule(PostUpdate);
                    assert_eq!(hidden(&app, &skin), [true, true, false]);
                });

                test("no name is reported as unknown", || {
                    assert!(unknown_names(&app).is_empty());
                });
            });

            when("the item loads first", || {
                load(&mut app, item, &["cloth"]);
                let early = unknown_names(&app);
                let skin = load(&mut app, body, &regions);

                test("the covered regions are hidden once the body loads", || {
                    assert_eq!(hidden(&app, &skin), [true, true, false]);
                });

                test("regions still loading aren't reported as unknown", || {
                    assert!(early.is_empty() && unknown_names(&app).is_empty());
                });
            });

            when("the item stops covering a region", || {
                let skin = load(&mut app, body, &regions);
                load(&mut app, item, &["cloth"]);
                app.world_mut().get_mut::<Covers>(item).unwrap().0.pop();
                app.world_mut().run_schedule(PostUpdate);

                test("that region is drawn again", || {
                    assert_eq!(hidden(&app, &skin), [true, false, false]);
                });
            });

            when("the item is taken off", || {
                let skin = load(&mut app, body, &regions);
                load(&mut app, item, &["cloth"]);
                app.world_mut().despawn(item);
                app.world_mut().run_schedule(PostUpdate);

                test("everything is drawn again", || {
                    assert_eq!(hidden(&app, &skin), [false, false, false]);
                });
            });

            when("a covered name is nowhere on the body", || {
                let skin = load(&mut app, body, &["hips", "calves"]);
                load(&mut app, item, &["cloth"]);

                test("the regions it does name are still hidden", || {
                    assert_eq!(hidden(&app, &skin), [true, false]);
                });

                test("the unknown name is reported once", || {
                    app.world_mut()
                        .get_mut::<Covers>(item)
                        .unwrap()
                        .set_changed();
                    app.world_mut().run_schedule(PostUpdate);
                    assert_eq!(unknown_names(&app), ["thighs"]);
                });
            });
        });
    }

    #[spec]
    fn connecting_bones() {
        given("a part that has finished loading", || {
            let mut app = App::new();
            let rig = app.world_mut().spawn_empty().id();
            let part = app.world_mut().spawn(ChildOf(rig)).id();
            let wrapper = named(&mut app, "Scene", part);
            let armature = named(&mut app, "Armature", wrapper);
            let root = named(&mut app, "root", armature);
            let left = named(&mut app, "thigh_l", root);
            let right = named(&mut app, "thigh_r", root);
            let unnamed = app.world_mut().spawn(ChildOf(armature)).id();

            when("it's ready", || {
                finish_loading(&mut app, part);

                test("bones are found by their path from the glTF root", || {
                    assert_eq!(target_of(&app, armature), id_for(&["Armature"]));
                    let path = id_for(&["Armature", "root", "thigh_l"]);
                    assert_eq!(target_of(&app, left), path);
                });

                test("sibling bones keep separate paths", || {
                    let path = id_for(&["Armature", "root", "thigh_r"]);
                    assert_eq!(target_of(&app, right), path);
                });

                test("the wrapper isn't treated as a bone", || {
                    assert_eq!(target_of(&app, wrapper), None);
                });

                test("nodes without names are skipped", || {
                    assert_eq!(target_of(&app, unnamed), None);
                });

                test("bones answer to the rig's animation player", || {
                    assert_eq!(app.world().get::<AnimatedBy>(left).unwrap().0, rig);
                });
            });
        });

        given("a part with no rig above it", || {
            let mut app = App::new();
            let part = app.world_mut().spawn_empty().id();
            let wrapper = named(&mut app, "Scene", part);
            let armature = named(&mut app, "Armature", wrapper);

            when("it's ready", || {
                finish_loading(&mut app, part);

                test("nothing is connected", || {
                    assert_eq!(target_of(&app, armature), None);
                });
            });
        });
    }
}
