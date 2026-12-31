//! Tells everything that grows where the camera is, how windy it is, and where something is walking through it, so
//! that plants part round it. All of it is in one buffer that every plant material reads, which is written in place
//! each frame, so that no material has to be made again. `wind.wesl` reads it.

use bevy::asset::{AssetEventSystems, RenderAssetUsages, uuid_handle};
use bevy::prelude::*;
use bevy::render::storage::ShaderBuffer;
use std::collections::{HashMap, VecDeque};

/// The buffer that plant materials read.
pub(super) const STIR: Handle<ShaderBuffer> = uuid_handle!("8f4a3c1e-5b7d-4e62-9a0c-2d1f6b8e3a54");

/// How many walkers can part plants at once, and how many points of each one's way are kept. These and the layout
/// below match `wind.wesl`.
const WALKERS: usize = 12;
const POINTS: usize = 12;
/// Where the walkers start in the buffer, and how long one frame's walkers are. Each has a header, then its points.
const HEADER: usize = 3;
const FRAME: usize = WALKERS * (POINTS + 1);
const LENGTH: usize = HEADER + 2 * FRAME;
/// How far a walker goes before it leaves another point behind, and how far in one frame makes it a jump.
const STEP: f32 = 0.6;
const JUMP: f32 = 3.0;
/// How far from the camera a walker still parts plants.
const NEAR: f32 = 45.0;
/// A point is forgotten once it's this many spring times old, when it has all but stopped moving.
const FORGOTTEN: f32 = 1.2;

/// How the wind blows and plants give way. These are tuning, so the game supplies them.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct WindConfig {
    /// How far a gust bends the top of a plant one meter tall, in meters. A taller one goes farther, but not in
    /// step with its height.
    pub lean: f32,
    /// How far the free end of a tree's spray of leaves trembles in a gust, in meters.
    pub flutter: f32,
    /// How many seconds there are from one gust to the next, on average.
    pub gust_every: f32,
    /// How fast a gust crosses the land, in meters per second.
    pub gust_speed: f32,
    /// How far from a walker plants give way, and how far they're pushed at its feet, in meters.
    pub part_radius: f32,
    pub part_push: f32,
    /// About how many seconds a plant takes to spring back.
    pub spring_secs: f32,
}

/// Something that moves through the plants and pushes them aside. Its transform is at its feet. The client app puts
/// this on whatever walks, because this module doesn't know what a character is.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct PlantStirrer;

/// Where one walker has been lately.
#[derive(Default)]
struct Wake {
    /// Where it is, if it's still there.
    at: Option<Vec3>,
    /// Points it has left behind, newest first, each with when it was there.
    left: VecDeque<(Vec3, f32)>,
}

impl Wake {
    fn walk(&mut self, at: Option<Vec3>, now: f32, spring_secs: f32) {
        if let (Some(was), Some(is)) = (self.at, at)
            && was.distance(is) > JUMP
        {
            self.left.clear();
        }
        self.at = at;
        if let Some(at) = at {
            let moved = self
                .left
                .front()
                .is_none_or(|(last, _)| last.distance(at) >= STEP);
            if moved {
                self.left.push_front((at, now));
                self.left.truncate(POINTS - 1);
            }
        }
        while let Some(&(_, then)) = self.left.back() {
            if now - then <= spring_secs * FORGOTTEN {
                break;
            }
            self.left.pop_back();
        }
    }

    /// Each point, and how far plants are still pushed there, from 1 for the walker itself.
    fn points(&self, now: f32, spring_secs: f32) -> impl Iterator<Item = (Vec3, f32)> {
        let here = self.at.map(|at| (at, 1.0));
        let behind = self
            .left
            .iter()
            .map(move |&(at, then)| (at, sprung((now - then) / spring_secs)));
        here.into_iter().chain(behind)
    }
}

/// How far a plant is still bent this long after it was let go, in spring times. It swings a little past upright
/// before it settles.
fn sprung(age: f32) -> f32 {
    let (sin, cos) = (6.0 * age).sin_cos();
    (-4.0 * age).exp() * (cos + sin * 4.0 / 6.0)
}

#[derive(Resource, Default)]
struct Wakes {
    walkers: HashMap<Entity, Wake>,
    /// What was written last frame, which motion vectors need.
    last: Option<(Vec2, f32, Vec<[f32; 4]>)>,
}

pub(super) struct StirPlugin {
    pub config: WindConfig,
}

impl Plugin for StirPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.config);
        app.init_resource::<Wakes>();
        app.add_systems(Startup, make_buffer);
        app.add_systems(
            PostUpdate,
            stir.after(TransformSystems::Propagate)
                .before(AssetEventSystems),
        );
    }
}

fn make_buffer(buffers: Option<ResMut<Assets<ShaderBuffer>>>) {
    let Some(mut buffers) = buffers else {
        return;
    };
    let empty = vec![[0.0_f32; 4]; LENGTH];
    let usage = RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD;
    // A fixed handle is free to take, as nothing else has it.
    let _ = buffers.insert(&STIR, ShaderBuffer::new(empty, usage));
}

fn stir(
    time: Option<Res<Time>>,
    config: Res<WindConfig>,
    mut wakes: ResMut<Wakes>,
    walkers: Query<(Entity, &GlobalTransform), With<PlantStirrer>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    buffers: Option<ResMut<Assets<ShaderBuffer>>>,
) {
    let (Some(mut buffers), Ok(camera), Some(time)) = (buffers, cameras.single(), time) else {
        return;
    };
    let now = time.elapsed_secs();
    let eye = camera.translation().xz();
    let wakes = &mut *wakes;
    for (entity, _) in &walkers {
        wakes.walkers.entry(entity).or_default();
    }
    wakes.walkers.retain(|&entity, wake| {
        let at = walkers.get(entity).ok().map(|(_, at)| at.translation());
        wake.walk(at, now, config.spring_secs);
        wake.at.is_some() || !wake.left.is_empty()
    });

    let walked = written(&wakes.walkers, eye, now, &config);
    let count = walked.len() / (POINTS + 1);
    let (last_eye, last_count, last) = wakes
        .last
        .take()
        .unwrap_or_else(|| (eye, count as f32, walked.clone()));
    let mut data = vec![[0.0_f32; 4]; LENGTH];
    data[0] = [eye.x, eye.y, last_eye.x, last_eye.y];
    data[1] = [
        config.lean,
        config.flutter,
        config.part_radius,
        config.part_push,
    ];
    data[2] = [
        config.gust_every,
        config.gust_speed,
        count as f32,
        last_count,
    ];
    data[HEADER..HEADER + walked.len()].copy_from_slice(&walked);
    data[HEADER + FRAME..HEADER + FRAME + last.len()].copy_from_slice(&last);
    wakes.last = Some((eye, count as f32, walked));

    if let Some(mut buffer) = buffers.get_mut(&STIR)
        && let Some(stirred) = buffer.cast_slice_mut::<[f32; 4]>()
    {
        stirred.copy_from_slice(&data);
    }
}

/// The nearest walkers as the shader reads them: for each, the middle and reach of its wake and how many points it
/// has, then each point and how hard it still pushes there.
fn written(
    walkers: &HashMap<Entity, Wake>,
    eye: Vec2,
    now: f32,
    config: &WindConfig,
) -> Vec<[f32; 4]> {
    let mut near: Vec<(f32, Entity, Vec<(Vec3, f32)>)> = walkers
        .iter()
        .filter_map(|(&entity, wake)| {
            let points: Vec<_> = wake.points(now, config.spring_secs).take(POINTS).collect();
            let away = points.first()?.0.xz().distance(eye);
            (away <= NEAR).then_some((away, entity, points))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    near.truncate(WALKERS);

    let mut out = Vec::with_capacity(near.len() * (POINTS + 1));
    for (_, _, points) in near {
        let middle = points[0].0.xz();
        let far = points.iter().map(|(at, _)| at.xz().distance(middle));
        let reach = far.fold(0.0, f32::max) + config.part_radius;
        out.push([middle.x, middle.y, reach, points.len() as f32]);
        let written = points
            .iter()
            .map(|&(at, pushes)| [at.x, at.y, at.z, pushes]);
        out.extend(written);
        out.resize(out.len() + POINTS - points.len(), [0.0; 4]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const CONFIG: WindConfig = WindConfig {
        lean: 0.05,
        flutter: 0.06,
        gust_every: 9.0,
        gust_speed: 9.0,
        part_radius: 0.8,
        part_push: 0.4,
        spring_secs: 1.0,
    };

    fn stirred_app() -> (App, Entity) {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.add_plugins(bevy::time::TimePlugin);
        app.init_asset::<ShaderBuffer>();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
            100,
        )));
        app.add_plugins(StirPlugin { config: CONFIG });
        app.world_mut()
            .spawn((Camera3d::default(), GlobalTransform::IDENTITY));
        let walker = app
            .world_mut()
            .spawn((PlantStirrer, GlobalTransform::from_xyz(1.0, 0.0, 0.0)))
            .id();
        (app, walker)
    }

    fn buffer(app: &App) -> Vec<[f32; 4]> {
        let buffers = app.world().resource::<Assets<ShaderBuffer>>();
        let buffer = buffers.get(&STIR).unwrap();
        buffer.cast_slice::<[f32; 4]>().unwrap().to_vec()
    }

    fn walk_to(app: &mut App, walker: Entity, x: f32) {
        let at = GlobalTransform::from_xyz(x, 0.0, 0.0);
        app.world_mut().entity_mut(walker).insert(at);
        app.update();
    }

    #[spec]
    fn springing_back() {
        given("a plant that has just been let go", || {
            let after = |tenths: u32| sprung(tenths as f32 / 10.0);

            when("time passes", || {
                test(
                    "it starts where it was held, and ends all but upright",
                    || {
                        assert_eq!(after(0), 1.0);
                        assert!(sprung(FORGOTTEN).abs() < 0.02);
                    },
                );

                test("it swings a little past upright on the way", || {
                    let farthest = (0..12).map(after).fold(1.0, f32::min);
                    assert!((-0.2..-0.05).contains(&farthest), "{farthest}");
                });
            });
        });
    }

    #[spec]
    fn parting_round_walkers() {
        given("a walker near the camera", || {
            let (mut app, walker) = stirred_app();
            app.update();

            when("it stands still", || {
                for _ in 0..30 {
                    app.update();
                }
                let data = buffer(&app);

                test("the buffer says where the camera and it are", || {
                    assert_eq!(data[0], [0.0; 4]);
                    assert_eq!(data[1], [0.05, 0.06, 0.8, 0.4]);
                    assert_eq!(data[2], [9.0, 9.0, 1.0, 1.0]);
                    assert_eq!(data[HEADER + 1], [1.0, 0.0, 0.0, 1.0]);
                });

                test("it keeps its plants parted", || {
                    assert_eq!(data[HEADER + 1][3], 1.0);
                });
            });

            when("it runs on", || {
                for step in 1..=8 {
                    walk_to(&mut app, walker, 1.0 + step as f32 * 0.7);
                }
                let data = buffer(&app);
                let points = data[HEADER][3] as usize;
                let way = &data[HEADER + 1..HEADER + 1 + points];

                test("it leaves points behind, each pushing less", || {
                    assert!(points > 4, "{points}");
                    assert!(way[0][0] > way[points - 1][0] + 2.0);
                    assert!(way[points - 1][3].abs() < way[0][3]);
                });

                test("its reach covers all of them", || {
                    let middle = data[HEADER][0];
                    assert!(way.iter().all(|at| middle - at[0] < data[HEADER][2]));
                });

                test("last frame's way is kept for motion", || {
                    let before = &data[HEADER + FRAME..];
                    assert!(before[1][0] < data[HEADER + 1][0]);
                });
            });

            when("it jumps far off and back", || {
                walk_to(&mut app, walker, 20.0);
                let data = buffer(&app);

                test("nothing is left trailing across the jump", || {
                    assert!(data[HEADER][3] <= 2.0);
                });
            });

            when("it leaves", || {
                app.world_mut().despawn(walker);
                app.update();
                let soon = buffer(&app)[2][2];
                for _ in 0..30 {
                    app.update();
                }

                test("its way fades before it's forgotten", || {
                    assert_eq!(soon, 1.0);
                    assert_eq!(buffer(&app)[2][2], 0.0);
                    assert!(app.world().resource::<Wakes>().walkers.is_empty());
                });
            });
        });

        given("more walkers than plants can part for", || {
            let (mut app, _) = stirred_app();
            for place in 0..20 {
                let x = 2.0 + place as f32;
                app.world_mut()
                    .spawn((PlantStirrer, GlobalTransform::from_xyz(x, 0.0, 0.0)));
            }
            app.world_mut()
                .spawn((PlantStirrer, GlobalTransform::from_xyz(500.0, 0.0, 0.0)));

            when("a frame runs", || {
                app.update();
                let data = buffer(&app);

                test("the nearest ones do", || {
                    assert_eq!(data[2][2], WALKERS as f32);
                    let farthest = (0..WALKERS)
                        .map(|walker| data[HEADER + walker * (POINTS + 1)][0])
                        .fold(0.0, f32::max);
                    assert!(farthest <= 12.0, "{farthest}");
                });
            });
        });

        given("an app that draws nothing", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), bevy::time::TimePlugin));
            app.add_plugins(StirPlugin { config: CONFIG });

            when("a frame runs", || {
                app.update();

                test("there's nothing to tell", || {
                    assert!(app.world().resource::<Wakes>().last.is_none());
                });
            });
        });
    }
}
