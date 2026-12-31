//! Shows nothing before the graphics card can draw all of it. Bevy compiles each kind of drawing on background
//! threads, in any order, and draws what it can in the meantime. A mesh whose depth can be drawn but not its color
//! hides the sky behind it and leaves a black hole in its own shape.

use bevy::camera::CameraOutputMode;
use bevy::pbr::{
    PendingMeshMaterialQueues, PendingPrepassMeshMaterialQueues, SpecializedMaterialPipelineCache,
    SpecializedMaterialViewPipelineCache, SpecializedPrepassMaterialPipelineCache,
    SpecializedPrepassMaterialViewPipelineCache,
};
use bevy::prelude::*;
use bevy::render::camera::{DirtySpecializations, ExtractedCamera, ViewPendingQueues};
use bevy::render::render_resource::{CachedRenderPipelineId, PipelineCache};
use bevy::render::sync_world::{MainEntity, MainEntityHashSet};
use bevy::render::view::{ExtractedView, RenderVisibleEntities};
use bevy::render::{Render, RenderApp, RenderSystems};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// How many frames in a row have nothing left to compile before the world is shown. What was just finished can be
/// drawn for the first time in the next frame, and that can ask for more.
const QUIET_FRAMES: u32 = 5;
/// The world is shown after this long whatever's left, so that a broken shader can't hide it for good.
const LONGEST_WAIT: Duration = Duration::from_secs(30);

pub(super) struct ReadyPlugin;

impl Plugin for ReadyPlugin {
    fn build(&self, app: &mut App) {
        let shown = WorldShown::default();
        app.insert_resource(shown.clone());
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };
        render_app.insert_resource(Curtain::new(shown));
        render_app.add_systems(
            Render,
            (
                keep_covered
                    .after(RenderSystems::ExtractCommands)
                    .before(RenderSystems::CreateViews),
                hold_back_meshes
                    .after(RenderSystems::Specialize)
                    .before(RenderSystems::QueueMeshes),
                uncover.in_set(RenderSystems::Cleanup),
            ),
        );
    }
}

/// Whether the world has been shown yet. The window stays empty until everything first in view can be drawn.
#[derive(Resource, Clone, Default)]
pub struct WorldShown(Arc<AtomicBool>);

impl WorldShown {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// Keeps the window empty while the world is first got ready behind it.
#[derive(Resource)]
struct Curtain {
    shown: WorldShown,
    /// When there was first a camera.
    since: Option<Instant>,
    quiet_frames: u32,
}

impl Curtain {
    fn new(shown: WorldShown) -> Self {
        Self {
            shown,
            since: None,
            quiet_frames: 0,
        }
    }

    /// Takes note of a frame that has just been drawn, and shows the world if it's time to.
    fn after_frame(&mut self, all_ready: bool, now: Instant) {
        let since = *self.since.get_or_insert(now);
        self.quiet_frames = if all_ready { self.quiet_frames + 1 } else { 0 };
        if self.quiet_frames >= QUIET_FRAMES || now - since >= LONGEST_WAIT {
            self.shown.0.store(true, Ordering::Relaxed);
        }
    }
}

/// Everything is still drawn, which is what gets it compiled, but the picture goes nowhere.
fn keep_covered(curtain: Res<Curtain>, mut cameras: Query<&mut ExtractedCamera, With<Camera3d>>) {
    if curtain.shown.get() {
        return;
    }
    for mut camera in &mut cameras {
        camera.output_mode = CameraOutputMode::Skip;
    }
}

fn uncover(
    mut curtain: ResMut<Curtain>,
    pipelines: Res<PipelineCache>,
    colors: Res<SpecializedMaterialPipelineCache>,
    cameras: Query<(), (With<ExtractedCamera>, With<Camera3d>)>,
) {
    if curtain.shown.get() || cameras.is_empty() {
        return;
    }
    let any_drawn = colors.values().any(|view| !view.is_empty());
    let compiling = pipelines.waiting_pipelines().next().is_some();
    curtain.after_frame(any_drawn && !compiling, Instant::now());
}

/// Leaves a mesh that's new to a view out of both its depth and color passes until both can be drawn. It waits the
/// way Bevy has meshes wait for their materials to load, so it's looked at again every frame.
fn hold_back_meshes(
    views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    pipelines: Res<PipelineCache>,
    changed: Res<DirtySpecializations>,
    mut depths: ResMut<SpecializedPrepassMaterialPipelineCache>,
    mut colors: ResMut<SpecializedMaterialPipelineCache>,
    mut waiting_depths: ResMut<PendingPrepassMeshMaterialQueues>,
    mut waiting_colors: ResMut<PendingMeshMaterialQueues>,
    mut seen: Local<MainEntityHashSet>,
) {
    let ready = |id| pipelines.get_render_pipeline(id).is_some();
    for (view, visible) in &views {
        let view = view.retained_view_entity;
        let (Some(visible), Some(depths), Some(waiting_depths), Some(waiting_colors)) = (
            visible.get::<Mesh3d>(),
            depths.get_mut(&view),
            waiting_depths.get_mut(&view),
            waiting_colors.get_mut(&view),
        ) else {
            continue;
        };
        let mut passes = Passes {
            depths,
            colors: colors.entry(view).or_default(),
            waiting_depths,
            waiting_colors,
        };
        let last_frame = std::mem::take(&mut passes.waiting_depths.prev_frame);
        for (&entity, &mesh) in changed.iter_to_queue(view, visible, &last_frame, &mut seen) {
            passes.hold_back((entity, mesh), ready);
        }
        passes.waiting_depths.prev_frame = last_frame;
    }
}

/// What one view is about to draw, and what it has to look at again in the next frame.
struct Passes<'a> {
    depths: &'a mut SpecializedPrepassMaterialViewPipelineCache,
    colors: &'a mut SpecializedMaterialViewPipelineCache,
    waiting_depths: &'a mut ViewPendingQueues,
    waiting_colors: &'a mut ViewPendingQueues,
}

impl Passes<'_> {
    fn hold_back(
        &mut self,
        mesh: (Entity, MainEntity),
        ready: impl Fn(CachedRenderPipelineId) -> bool,
    ) {
        // Something with no depth of its own, such as the sky, can't leave a hole.
        let Some(&(_, depth, _)) = self.depths.get(&mesh.1) else {
            return;
        };
        let color = self.colors.get(&mesh.1);
        if ready(depth) && color.is_some_and(|&color| ready(color)) {
            return;
        }
        self.depths.remove(&mesh.1);
        self.colors.remove(&mesh.1);
        self.waiting_depths.current_frame.insert(mesh);
        self.waiting_colors.current_frame.insert(mesh);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::ecs::change_detection::Tick;
    use bevy::ecs::schedule::ScheduleLabel;
    use bevy::material::labels::DrawFunctionId;

    const DEPTH: usize = 1;
    const COLOR: usize = 2;

    /// One mesh in one view, with its depth and color each drawn by its own pipeline.
    #[derive(Default)]
    struct OneMesh {
        depths: SpecializedPrepassMaterialViewPipelineCache,
        colors: SpecializedMaterialViewPipelineCache,
        waiting_depths: ViewPendingQueues,
        waiting_colors: ViewPendingQueues,
    }

    impl OneMesh {
        const MESH: Entity = Entity::PLACEHOLDER;

        fn new(has_depth: bool, has_color: bool) -> Self {
            let mut one = Self::default();
            if has_depth {
                let depth = CachedRenderPipelineId::new(DEPTH);
                let drawn = (Tick::new(0), depth, DrawFunctionId(0));
                one.depths.insert(Self::MESH.into(), drawn);
            }
            if has_color {
                let color = CachedRenderPipelineId::new(COLOR);
                one.colors.insert(Self::MESH.into(), color);
            }
            one
        }

        /// Whether its depth and its color are drawn, once only these pipelines are ready.
        fn drawn(&mut self, ready: &[usize]) -> (bool, bool) {
            let mut passes = Passes {
                depths: &mut self.depths,
                colors: &mut self.colors,
                waiting_depths: &mut self.waiting_depths,
                waiting_colors: &mut self.waiting_colors,
            };
            let mesh = (Self::MESH, Self::MESH.into());
            passes.hold_back(mesh, |id| ready.contains(&id.id()));
            (!self.depths.is_empty(), !self.colors.is_empty())
        }

        fn looked_at_again(&self) -> bool {
            let queues = [&self.waiting_depths, &self.waiting_colors];
            queues.iter().all(|queue| queue.current_frame.len() == 1)
        }
    }

    #[spec]
    fn holding_back_a_mesh() {
        given("a mesh with depth and color", || {
            let mut mesh = OneMesh::new(true, true);

            when("only its depth can be drawn", || {
                let drawn = mesh.drawn(&[DEPTH]);

                test("neither is, and it's looked at again", || {
                    assert_eq!(drawn, (false, false));
                    assert!(mesh.looked_at_again());
                });
            });

            when("only its color can be drawn", || {
                let drawn = mesh.drawn(&[COLOR]);

                test("neither is, and it's looked at again", || {
                    assert_eq!(drawn, (false, false));
                    assert!(mesh.looked_at_again());
                });
            });

            when("both can be drawn", || {
                let drawn = mesh.drawn(&[DEPTH, COLOR]);

                test("both are, and it's left alone", || {
                    assert_eq!(drawn, (true, true));
                    assert!(!mesh.looked_at_again());
                });
            });
        });

        given("a mesh with depth and no color yet", || {
            let mut mesh = OneMesh::new(true, false);

            when("its depth can be drawn", || {
                let drawn = mesh.drawn(&[DEPTH]);

                test("it isn't", || {
                    assert_eq!(drawn, (false, false));
                    assert!(mesh.looked_at_again());
                });
            });
        });

        given("a sky, which has no depth", || {
            let mut sky = OneMesh::new(false, true);

            when("its color can't be drawn yet", || {
                let drawn = sky.drawn(&[]);

                test("it's left to Bevy, since it can't hide anything", || {
                    assert_eq!(drawn, (false, true));
                    assert!(!sky.looked_at_again());
                });
            });
        });
    }

    #[spec]
    fn showing_the_world() {
        given("a world that's being got ready", || {
            let shown = WorldShown::default();
            let mut curtain = Curtain::new(shown.clone());
            let start = Instant::now();
            for _ in 0..QUIET_FRAMES * 2 {
                curtain.after_frame(false, start);
            }

            when("there's still something to compile", || {
                test("it isn't shown", || {
                    assert!(!shown.get());
                });
            });

            when("nothing is left for a few frames in a row", || {
                for _ in 1..QUIET_FRAMES {
                    curtain.after_frame(true, start);
                }
                let early = shown.get();
                curtain.after_frame(true, start);

                test("it's shown then, and no sooner", || {
                    assert!(!early);
                    assert!(shown.get());
                });
            });

            when("something new turns up just before then", || {
                for _ in 1..QUIET_FRAMES {
                    curtain.after_frame(true, start);
                }
                curtain.after_frame(false, start);
                curtain.after_frame(true, start);

                test("it waits again", || {
                    assert!(!shown.get());
                });
            });

            when("something never finishes", || {
                curtain.after_frame(false, start + LONGEST_WAIT);

                test("it's shown in the end", || {
                    assert!(shown.get());
                });
            });
        });

        given("a renderer with a camera", || {
            let shown = WorldShown::default();
            let mut world = World::new();
            world.insert_resource(Curtain::new(shown.clone()));
            let camera = world.spawn((Camera3d::default(), camera())).id();
            let mut cover = Schedule::default();
            cover.add_systems(keep_covered);

            when("the world isn't ready", || {
                cover.run(&mut world);
                let mode = world.get::<ExtractedCamera>(camera).unwrap().output_mode;

                test("the window stays empty", || {
                    assert!(matches!(mode, CameraOutputMode::Skip));
                });
            });

            when("the world is ready", || {
                shown.0.store(true, Ordering::Relaxed);
                cover.run(&mut world);
                let mode = world.get::<ExtractedCamera>(camera).unwrap().output_mode;

                test("the camera's picture reaches the window", || {
                    assert!(matches!(mode, CameraOutputMode::Write { .. }));
                });
            });
        });
    }

    fn camera() -> ExtractedCamera {
        ExtractedCamera {
            target: None,
            physical_viewport_size: None,
            physical_target_size: None,
            viewport: None,
            schedule: Render.intern(),
            order: 0,
            output_mode: CameraOutputMode::default(),
            msaa_writeback: default(),
            clear_color: default(),
            sorted_camera_index_for_target: 0,
            exposure: 1.0,
            hdr: true,
        }
    }
}
