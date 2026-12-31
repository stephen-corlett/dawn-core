//! Grows short grass around the camera, on regions that have turf. Blades are built cell by cell
//! away from the main thread, and never planted as props, because nobody can touch them and the
//! server doesn't need to know.
//!
//! Every blade has its own distance to go at, so turf thins out a blade at a time and never ends in
//! an edge. The blades that are left grow wider to cover for the rest. Far cells leave out only
//! blades that are already gone, so swapping one for a fuller one changes nothing on screen.

use super::depth;
use super::stir::STIR;
use crate::dressing::OnDirt;
use crate::{Turf, Zone, terrain};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::light::NotShadowCaster;
use bevy::math::ops;
use bevy::mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology};
use bevy::pbr::{
    ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::render::storage::ShaderBuffer;
use bevy::shader::{ShaderRef, load_shader_library};
use bevy::tasks::futures::check_ready;
use bevy::tasks::{AsyncComputeTaskPool, Task};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

type TurfMaterial = ExtendedMaterial<StandardMaterial, SwayingTurf>;

/// How far turf keeps from bare dirt, so that a path's edge stays clear.
const DIRT_MARGIN: f32 = 0.15;
/// How big the patches are where turf grows thick and thin.
const PATCH_SIZE: f32 = 5.0;
/// How big patches of tall grass are, and how much of the ground they take, as heights in their noise. These, and the
/// tussocks' own sizes below, match `ground_blend.wesl`, which shades the ground at each tussock's foot.
const MASS_SIZE: f32 = 3.4;
const MASS_FROM: f32 = 0.37;
const MASS_EDGE: f32 = 0.44;
/// How big the groups are that short tussocks gather into on the lawn between, and the share of them that grow there.
const GROUP_SIZE: f32 = 0.9;
const GROUPED: f32 = 0.6;
/// The share of tussocks that grow in a tall patch, and how much of the way into one they first crowd together. Grass
/// climbs from the lawn to its full height over the rest.
const MASSED: f32 = 0.95;
const CROWDED_BY: f32 = 0.35;
/// The share of tussocks that stand alone on the lawn.
const ALONE: f32 = 0.27;
/// The share of a tall tussock's blades that are short ones round its foot, which hide where the rest are rooted.
const SKIRT: f32 = 0.38;
const SKIRT_HEIGHT: Range<f32> = 0.28..0.62;
/// Round a patch's rim, small tufts grow beside each tussock, so that a patch doesn't end in clumps on bare ground. The
/// most that one tussock has, how far their middles are from its own, and how far from its middle a tuft is rooted.
const OFFSHOOTS: u32 = 3;
const OFFSHOOT_AWAY: Range<f32> = 0.1..0.22;
const OFFSHOOT_HEART: Range<f32> = 0.03..0.05;
/// How many blades one has, and how tall it is, as a share of its tussock. Most are near the small end.
const OFFSHOOT_BLADES: Range<f32> = 4.0..9.0;
const OFFSHOOT_HEIGHT: Range<f32> = 0.35..0.7;
/// Its blades are of mixed lengths, no narrower than this, and fan out from its own middle. How far they bend, how
/// much they lean the way all tussocks do, and how soon they go, as ranks.
const OFFSHOOT_LENGTH: Range<f32> = 0.6..1.2;
const OFFSHOOT_WIDTH: f32 = 0.66;
const OFFSHOOT_BOWS: f32 = 0.9;
const OFFSHOOT_TOGETHER: f32 = 0.2;
const OFFSHOOT_RANK: Range<f32> = 0.45..1.0;
/// How often a tuft that would grow toward a patch's middle grows away from it instead, and the most of a tussock cell's
/// blades that tufts take.
const OUTWARD: f32 = 0.6;
const MOST_OFF: f32 = 0.42;
/// Round a patch's rim, the short blades at a tussock's foot lean farther out and lie lower, to cover where the rest
/// are rooted. How much farther they lean, and how much of their height they lose.
const SPLAYED: f32 = 0.45;
const LOWERED: f32 = 0.2;
/// Round a tall patch is a strip of lawn whose tussocks grow taller toward it. How wide it is, as a share of the climb
/// into the patch, which makes it about a meter, and how much taller they are at the patch, as a share of a tall patch.
const APRON: f32 = 0.35;
const APRON_HEIGHT: f32 = 0.12;
/// How far into the climb a patch's rim reaches, and where it has faded out again.
const RIM: Range<f32> = 0.45..1.0;
/// How much taller or shorter one tussock is than the next, and how much more round a patch's rim.
const VARIES: (f32, f32) = (0.26, 0.28);
/// How tall grass is on the lawn, as a share of a tall patch, and how wide its blades are.
const LAWN_HEIGHT: f32 = 0.3;
const LAWN_WIDTH: f32 = 0.52;
/// Short blades grow all over the lawn between its tussocks, so that they stand in grass and not on a carpet. The share
/// of the blades there that do, how tall they are, how wide, and how soon they go, as ranks.
const SPRIGS: f32 = 0.6;
const SPRIG_HEIGHT: Range<f32> = 0.09..0.26;
const SPRIG_WIDTH: f32 = 0.5;
const SPRIG_RANK: Range<f32> = 0.3..1.0;
/// How far tufts creep in over the edge of a rutted path, how big they are, and the share of blades that
/// stray in alone.
const CREEP: f32 = 0.5;
const TUFT_SIZE: f32 = 0.6;
const STRAYS: f32 = 0.05;
/// How far out from that edge turf still grows in tufts, and how much of the ground is covered between them.
const VERGE_COVER: f32 = 0.6;
const VERGE: f32 = 0.7;
/// How wide the strip between two ruts is, on each side of the middle, how big the islands of grass on it
/// are, and how green they are.
const STRIP: f32 = 0.22;
const ISLAND_SIZE: f32 = 1.5;
const STRIP_GREEN: f32 = 0.8;
/// How far blades over a path lean, as shares of the most that a blade can.
const OVERHANG: Range<f32> = 0.35..0.75;
/// How far from dirt turf is worn short.
const TRODDEN: f32 = 0.9;
/// How far a blade leans from upright where it's rooted, and how much farther it bends by its tip, in radians. The
/// first of each pair is for one that hardly leans, and the second is what the most lean adds.
const ROOT_LEAN: (f32, f32) = (0.06, 0.42);
const TIP_BEND: (f32, f32) = (0.25, 0.5);
/// How far apart tussocks stand, and how far blades beside a path draw in to the middle of theirs.
const TUSSOCK: f32 = 0.34;
const DRAWN_IN: f32 = 0.5;
/// How far from its middle a tussock's blades are rooted. Most are in its heart, and a few stray. The first of each pair
/// is on the lawn, and the second is in a tall patch, where tussocks run together.
const HEART: (f32, f32) = (0.085, 0.13);
const STRAGGLE: (f32, f32) = (0.14, 0.2);
const IN_HEART: f32 = 0.8;
/// How much wider the heart is halfway into a patch, where tussocks stand apart and their feet would look like sticks.
const SPREAD: f32 = 0.035;
/// How far a blade may turn from the way its tussock leans, and from straight over a path at its edge, in radians.
const FRAY: f32 = 0.9;
const SPLAY: f32 = 1.8;
/// Tussocks lean together. How far apart the lean differs, how far it turns, how much each has of its own, and the
/// share that go their own way.
const FLOW_SIZE: f32 = 4.0;
const FLOW_TURN: f32 = 2.4;
const FLOW_STRAY: f32 = 0.7;
const OWN_WAY: f32 = 0.08;
/// How much of a blade's lean is the way they all lean. The rest is out from the middle of its tussock.
const TOGETHER: f32 = 0.62;
const SKIRT_TOGETHER: f32 = 0.25;
/// Dry grass gathers in drifts. How big they are, and the share of tussocks in one that have dried out.
const DRIFT_SIZE: f32 = 2.2;
const DRIED: f32 = 0.5;
/// The share of blades that have dried out in a green tussock.
const DRY_BLADES: f32 = 0.08;
const DRY_TINT: [f32; 3] = [1.38, 1.15, 0.9];
/// How much lighter or darker one blade is than the next, in even turf and within a tussock.
const EVEN_CONTRAST: f32 = 0.25;
const TUSSOCK_CONTRAST: f32 = 0.18;
/// How far roots are sunk, so that no blade's cut end shows.
const SUNK: f32 = 0.025;
/// Blades shorter than this are lit nearly to the root.
const SHORT: f32 = 0.15;
/// How much light reaches the foot of a tall blade, with others all round it, and how far up the shade goes.
const FOOT_LIGHT: f32 = 0.28;
const FOOT_SHADE_TO: f32 = 0.7;
/// Where tussocks stand apart, from a patch's apron to most of the way up its climb, dark feet would look like pegs.
/// How much light reaches a foot there, how far its color turns to the tip's, and where on the climb that has faded out.
const OPEN_FOOT_LIGHT: f32 = 0.5;
const OPEN_ROOT: f32 = 0.24;
const OPEN_TO: Range<f32> = 0.75..1.15;
/// How much more light the tip of a blade catches than the rest of it.
const TIP_LIGHT: f32 = 0.4;
/// How far a region's edge strays, and how big its bends are.
const EDGE_STRAY: f32 = 5.0;
const EDGE_SIZE: f32 = 7.0;
/// Turf stands mostly upright to the light, as a field does, whichever way a blade faces.
const UPRIGHT: f32 = 0.75;
/// Each level of detail starts at twice the distance of the one before.
const LEVELS: u32 = 5;
/// How much nearer than it has to a cell takes on more blades, so that they're grown by the time
/// they show.
const GROW_AHEAD: f32 = 6.0;
/// The last blades go over this share of the turf's reach.
const LAST_BLADES: f32 = 0.45;

/// How turf is drawn. These are tuning, so the game supplies them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurfConfig {
    /// How wide one cell of turf is.
    pub cell_size: f32,
    /// How far from the camera every blade is drawn.
    pub full_to: f32,
    /// How far from the camera the last blades are.
    pub reach: f32,
    /// How fast blades thin out past that. At 1, half are left at twice the distance, and at 2, a
    /// quarter are.
    pub thinning: f32,
    /// The most a blade is widened to cover for the ones that have gone.
    pub widest: f32,
    /// How far the wind moves the tip of a blade.
    pub sway: f32,
    /// How many cells can start growing in one frame.
    pub cells_started_per_frame: usize,
}

pub(super) struct TurfPlugin {
    pub zone: Arc<Zone>,
    pub config: TurfConfig,
}

impl Plugin for TurfPlugin {
    fn build(&self, app: &mut App) {
        let grows = self.zone.dressing().is_some_and(|dressing| {
            let mut regions = dressing.authored().regions.iter();
            regions.any(|region| region.turf.is_some())
        });
        if !grows {
            return;
        }
        super::embed_wind(app);
        super::embed_lawn(app);
        load_shader_library!(app, "turf_blade.wesl");
        embedded_asset!(app, "turf.wesl");
        embedded_asset!(app, "turf_prepass.wesl");
        app.add_plugins(MaterialPlugin::<TurfMaterial>::default());
        let zone = self.zone.clone();
        let config = self.config;
        app.add_systems(
            Startup,
            move |mut commands: Commands, mut materials: ResMut<Assets<TurfMaterial>>| {
                commands.insert_resource(TurfCells {
                    zone: zone.clone(),
                    config,
                    material: materials.add(TurfMaterial {
                        base: StandardMaterial {
                            perceptual_roughness: 1.0,
                            reflectance: 0.1,
                            // Every blade takes light from above, whichever side of it shows.
                            double_sided: false,
                            cull_mode: None,
                            ..default()
                        },
                        extension: SwayingTurf {
                            stir: STIR,
                            settings: TurfSettings {
                                full_to: config.full_to,
                                reach: config.reach,
                                thinning: config.thinning,
                                widest: config.widest,
                                sway: config.sway,
                            },
                        },
                    }),
                    grown: HashMap::new(),
                    growing: HashMap::new(),
                });
            },
        );
        app.add_systems(Update, grow_turf);
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct SwayingTurf {
    #[uniform(100)]
    settings: TurfSettings,
    /// The wind, and what's walking through.
    #[storage(101, read_only)]
    stir: Handle<ShaderBuffer>,
}

/// This matches the struct in `turf_blade.wesl`.
#[derive(ShaderType, Clone, Copy, Debug)]
struct TurfSettings {
    full_to: f32,
    reach: f32,
    thinning: f32,
    widest: f32,
    sway: f32,
}

impl TurfConfig {
    /// How far off a blade goes. Blades are ranked from 0, the last to go, to 1.
    fn goes_at(&self, rank: f32) -> f32 {
        let thins_at = self.full_to * ops::powf(rank.max(1.0e-4), -1.0 / self.thinning);
        // What would outlast the turf's reach goes a little before it, each blade at its own time.
        let spread = (rank * 977.0).fract() * LAST_BLADES;
        thins_at.min(self.reach * (1.0 - spread))
    }

    /// How far off a level of detail is enough. It leaves out every blade that has gone by then.
    fn level_starts(&self, level: u32) -> f32 {
        match level {
            0 => 0.0,
            level => self.full_to * (1 << (level - 1)) as f32,
        }
    }

    fn level_at(&self, gap: f32) -> u32 {
        let enough = |level: &u32| self.level_starts(*level) + GROW_AHEAD <= gap;
        (1..LEVELS).rev().find(enough).unwrap_or(0)
    }
}

impl MaterialExtension for SwayingTurf {
    fn vertex_shader() -> ShaderRef {
        "embedded://world/client/turf.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://world/client/turf.wesl".into()
    }

    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://world/client/turf_prepass.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://world/client/turf_prepass.wesl".into()
    }

    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        depth::leave_to_prepass(descriptor, key.mesh_key);
        Ok(())
    }
}

#[derive(Resource)]
struct TurfCells {
    zone: Arc<Zone>,
    config: TurfConfig,
    material: Handle<TurfMaterial>,
    /// Cells that are done, and the level of each. A cell where nothing grows has no entity.
    grown: HashMap<IVec2, (u32, Option<Entity>)>,
    growing: HashMap<IVec2, (u32, Task<Option<Mesh>>)>,
}

/// The cells within reach of a point and how far off each is, nearest first.
fn cells_near(at: Vec2, size: f32, reach: f32) -> Vec<(IVec2, f32)> {
    let middle = (at / size).floor().as_ivec2();
    let across = (reach / size).ceil() as i32 + 1;
    let gap = |cell: &IVec2| {
        let low = cell.as_vec2() * size;
        at.distance(at.clamp(low, low + Vec2::splat(size)))
    };
    let mut cells: Vec<(IVec2, f32)> = (-across..=across)
        .flat_map(|x| (-across..=across).map(move |z| middle + IVec2::new(x, z)))
        .map(|cell| (cell, gap(&cell)))
        .filter(|(_, gap)| *gap < reach)
        .collect();
    cells.sort_by(|a, b| a.1.total_cmp(&b.1));
    cells
}

fn grow_turf(
    cells: Option<ResMut<TurfCells>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let (Some(mut cells), Ok(camera)) = (cells, cameras.single()) else {
        return;
    };
    let cells = &mut *cells;
    let size = cells.config.cell_size;
    let near = cells_near(camera.translation().xz(), size, cells.config.reach);
    let wanted: HashSet<IVec2> = near.iter().map(|(cell, _)| *cell).collect();

    let mut done = Vec::new();
    cells
        .growing
        .retain(|cell, (level, task)| match check_ready(task) {
            Some(mesh) => {
                done.push((*cell, *level, mesh));
                false
            }
            None => true,
        });
    for (cell, level, mesh) in done {
        let corner = (cell.as_vec2() * size).extend(0.0).xzy();
        let entity = mesh.map(|mesh| {
            let drawn = (
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(cells.material.clone()),
                Transform::from_translation(corner),
                NotShadowCaster,
            );
            commands.spawn(drawn).id()
        });
        // The cell's other version stays until this one is ready, so the ground is never bare.
        if let Some((_, Some(old))) = cells.grown.insert(cell, (level, entity)) {
            commands.entity(old).despawn();
        }
    }
    cells.grown.retain(|cell, (_, entity)| {
        let keep = wanted.contains(cell);
        if let (false, Some(entity)) = (keep, entity) {
            commands.entity(*entity).despawn();
        }
        keep
    });

    let pool = AsyncComputeTaskPool::get();
    let config = cells.config;
    let missing = near
        .into_iter()
        .map(|(cell, gap)| (cell, config.level_at(gap)))
        .filter(|(cell, level)| {
            let grown = cells.grown.get(cell).is_some_and(|(is, _)| is == level);
            !grown && !cells.growing.contains_key(cell)
        })
        .take(cells.config.cells_started_per_frame);
    for (cell, level) in missing.collect::<Vec<_>>() {
        let zone = cells.zone.clone();
        let task = pool.spawn(async move { turf_mesh(&zone, &config, cell, level) });
        cells.growing.insert(cell, (level, task));
    }
}

/// Every blade in a cell that a level of detail shows, as one mesh, or nothing where no turf grows.
fn turf_mesh(zone: &Zone, config: &TurfConfig, cell: IVec2, level: u32) -> Option<Mesh> {
    let size = config.cell_size;
    let starts = config.level_starts(level);
    let dressing = zone.dressing()?;
    let corner = cell.as_vec2() * size;
    let middle = corner + Vec2::splat(size * 0.5);
    let turf = turf_at(zone, middle).or_else(|| turf_at(zone, corner))?;
    let across = (size * turf.per_square_meter.sqrt()).ceil() as u32;
    let step = size / across as f32;
    let seed = dressing.authored().seed;
    let first = cell_stream(cell);

    let mut blades = Blades::default();
    for index in 0..across * across {
        let spot = first.wrapping_add(index);
        let random = |draw| terrain::random(seed, spot, draw);
        let place = Vec2::new((index % across) as f32, (index / across) as f32);
        let scattered = corner + (place + Vec2::new(random(10), random(11))) * step;
        let tussock = Tussock::at(seed, scattered);
        let drawn_in = scattered.lerp(tussock.middle, DRAWN_IN * turf.clumps);
        let on_path = dressing
            .dirt_near(drawn_in, VERGE)
            .filter(|dirt| dirt.ruts > 0.0);
        // Grass beside a path keeps to its edge. Away from one, it gathers into its tussock.
        let gathers = turf.clumps > 0.0 && on_path.is_none();
        let sprig = gathers && !tussock.stands && random(27) < SPRIGS;
        let per_tussock = turf.per_square_meter * TUSSOCK * TUSSOCK;
        let offshoot = if gathers {
            tussock.offshoot(seed, random(28), per_tussock)
        } else {
            None
        };
        let goes_at = config.goes_at(if sprig {
            SPRIG_RANK.start + random(18) * (SPRIG_RANK.end - SPRIG_RANK.start)
        } else if offshoot.is_some() {
            between(OFFSHOOT_RANK, random(18))
        } else if gathers {
            tussock.rank(random(18))
        } else {
            random(18)
        });
        if goes_at <= starts {
            continue;
        }
        let skirt =
            gathers && !sprig && offshoot.is_none() && random(25) < SKIRT * tussock.mass.max(0.6);
        let at = if sprig {
            scattered
        } else if let Some(offshoot) = offshoot {
            offshoot.spot(random(20), random(21))
        } else if gathers {
            let stray = if skirt { 1.0 } else { random(22) };
            tussock.spot(random(20), random(21), stray)
        } else {
            drawn_in
        };
        let Some(turf) = turf_at(zone, at) else {
            continue;
        };
        let tall = random(15);
        let (growth, height) = if sprig {
            let growth = Growth {
                wide: SPRIG_WIDTH,
                tall: 1.0,
                ..tussock.growth
            };
            let height = SPRIG_HEIGHT.start + tall * (SPRIG_HEIGHT.end - SPRIG_HEIGHT.start);
            (growth, height)
        } else if gathers {
            if !tussock.stands {
                continue;
            }
            let height = if let Some(offshoot) = offshoot {
                offshoot.height * between(OFFSHOOT_LENGTH, tall)
            } else if skirt {
                tussock.height() * between(SKIRT_HEIGHT, tall) * (1.0 - LOWERED * tussock.rim())
            } else {
                // Blades of a small tuft are of all lengths, or it looks like a comb.
                let least = 0.5 + 0.3 * tussock.mass;
                tussock.height() * (least + (1.15 - least) * tall)
            };
            let wide = if offshoot.is_some() {
                tussock.growth.wide.max(OFFSHOOT_WIDTH)
            } else {
                tussock.growth.wide
            };
            let growth = Growth {
                wide,
                ..tussock.growth
            };
            (growth, height)
        } else {
            let thick = terrain::noise(seed, at / PATCH_SIZE);
            // Nothing shades a path's edge, so turf is never thin there.
            let clump = if on_path.is_some() {
                tuft_at(seed, at).max(VERGE_COVER)
            } else {
                1.0
            };
            let grows = 0.45 + thick * 0.9;
            if random(12) > grows + (clump - grows) * turf.clumps {
                continue;
            }
            let tuft = (clump * 1.6 - 0.35) * (0.15 + 1.6 * thick);
            let thick = thick + (tuft - thick) * turf.clumps;
            let growth = if turf.clumps > 0.0 {
                tussock.growth
            } else {
                Growth::default()
            };
            (growth, (0.45 + 0.75 * tall) * (0.6 + 0.6 * thick))
        };
        let worn = match on_path {
            Some(dirt) => !creeps_onto(dirt, random(13), tuft_at(seed, at), island_at(seed, at)),
            None => dressing.is_dirt(at, DIRT_MARGIN + random(13) * 0.3),
        };
        if worn || zone.is_built_on(at) {
            continue;
        }
        let trodden = dressing.is_dirt(at, TRODDEN * (0.4 + random(19)));
        let mut blade = Blade {
            height: turf.height * height * growth.tall * if trodden { 0.7 } else { 1.0 },
            width: turf.width * (0.6 + 0.4 * tall) * growth.wide,
            turn: random(14),
            lean: random(16),
            tint: growth.tint,
            shade: 1.0 + (random(17) * 2.0 - 1.0) * EVEN_CONTRAST,
            open: 0.0,
            goes_at,
            fine: level == 0,
        };
        if turf.clumps > 0.0 {
            blade.open = tussock.open();
            let (from, together) = if let Some(offshoot) = offshoot {
                (offshoot.middle, OFFSHOOT_TOGETHER)
            } else if skirt {
                (tussock.middle, SKIRT_TOGETHER)
            } else {
                (tussock.middle, TOGETHER * (0.5 + 0.5 * tussock.mass))
            };
            let plant = Tussock {
                middle: from,
                ..tussock
            };
            blade.turn = plant.turn(at, blade.turn, together);
            blade.lean = blade.lean * 0.55
                + if offshoot.is_some() {
                    OFFSHOOT_BOWS * 0.45
                } else if skirt {
                    0.45 + SPLAYED * tussock.rim()
                } else if sprig {
                    0.45
                } else {
                    tussock.bows * 0.45
                };
            blade.shade = 1.0 + (random(17) * 2.0 - 1.0) * TUSSOCK_CONTRAST;
            if random(23) < DRY_BLADES {
                blade.tint = DRY_TINT;
            }
        }
        if let Some(dirt) = on_path.filter(|dirt| dirt.depth > 0.0 && dirt.from_middle > STRIP) {
            let over = dirt.inward.to_angle() - core::f32::consts::FRAC_PI_2;
            blade.turn = (over + (random(14) - 0.5) * SPLAY) / core::f32::consts::TAU;
            blade.lean = OVERHANG.start + blade.lean * (OVERHANG.end - OVERHANG.start);
        }
        let local = at - corner;
        let root = Vec3::new(local.x, zone.terrain_height(at), local.y);
        blades.add(root, &turf, blade);
    }
    blades.mesh()
}

/// How the blades of one tussock differ from the turf round it, as shares of its own look.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Growth {
    tall: f32,
    wide: f32,
    tint: [f32; 3],
}

impl Default for Growth {
    fn default() -> Self {
        Self {
            tall: 1.0,
            wide: 1.0,
            tint: [1.0; 3],
        }
    }
}

/// A small tuft beside a tussock.
#[derive(Clone, Copy, Debug)]
struct Offshoot {
    middle: Vec2,
    /// How far from its middle its blades are rooted.
    heart: f32,
    /// How tall it stands, as a share of a tall patch, before its tussock's own variation.
    height: f32,
    blades: f32,
}

impl Offshoot {
    /// Where one of its blades is rooted.
    fn spot(&self, turn: f32, away: f32) -> Vec2 {
        self.middle + Vec2::from_angle(turn * core::f32::consts::TAU) * away.sqrt() * self.heart
    }
}

/// One plant that several blades grow from.
#[derive(Clone, Copy)]
struct Tussock {
    cell: IVec2,
    middle: Vec2,
    growth: Growth,
    /// How far into a patch of tall grass it is, from the lawn at 0 to 1.
    mass: f32,
    /// How far up the climb into a patch it is. Below 0 is out on the lawn, and above 1 is deep inside.
    climb: f32,
    /// Whether anything grows here at all.
    stands: bool,
    /// Which way it leans, as an angle, and how far, from 0 to 1.
    flow: f32,
    bows: f32,
    /// A number of its own from 0 to 1, for when it goes.
    order: f32,
}

impl Tussock {
    /// The tussock that a blade here belongs to. `ground_blend.wesl` works out the same middle, height, and whether it
    /// stands.
    fn at(seed: u32, at: Vec2) -> Self {
        let cell = (at / TUSSOCK).floor();
        let random = |draw| terrain::random(seed + 7, cell_stream(cell.as_ivec2()), draw);
        let middle = (cell + Vec2::new(0.2 + 0.6 * random(0), 0.2 + 0.6 * random(1))) * TUSSOCK;
        let (tall, warm) = (random(2), random(4));
        let climb = climb_at(seed, middle);
        let mass = mass_of(climb);
        let share = ALONE + group_at(seed, middle) * GROUPED;
        let crowded = terrain::smooth((mass / CROWDED_BY).min(1.0));
        let light = 1.0 + (random(6) * 2.0 - 1.0) * 0.24;
        let dry = mass > 0.5 && terrain::noise(seed + 12, middle / DRIFT_SIZE) > 0.68;
        let (wide, tint) = if dry && random(7) < DRIED {
            (0.8, DRY_TINT)
        } else {
            let tint = [0.88 + 0.2 * warm, 0.97 + 0.06 * warm, 1.03 - 0.16 * warm];
            (1.0, tint)
        };
        let own = if random(8) < OWN_WAY {
            core::f32::consts::TAU
        } else {
            FLOW_STRAY
        };
        let varies = VARIES.0 + VARIES.1 * rim(climb);
        Self {
            cell: cell.as_ivec2(),
            middle,
            growth: Growth {
                tall: 0.94 + (tall * 2.0 - 1.0) * varies,
                wide: wide * (LAWN_WIDTH + (1.0 - LAWN_WIDTH) * mass),
                tint: tint.map(|part| part * light),
            },
            mass,
            climb,
            stands: random(5) < share + (MASSED - share) * crowded,
            bows: random(26),
            flow: terrain::noise(seed + 10, middle / FLOW_SIZE) * FLOW_TURN
                + (random(9) - 0.5) * own,
            order: random(24),
        }
    }

    /// How tall it stands, as a share of a tall patch. It rises through the apron, then evenly to a patch's middle.
    fn height(&self) -> f32 {
        let inside = 1.0 - LAWN_HEIGHT - APRON_HEIGHT;
        LAWN_HEIGHT + APRON_HEIGHT * self.apron() + inside * self.climb.clamp(0.0, 1.0)
    }

    /// How far across the apron round a patch it is, from the open lawn at 0 to the patch at 1.
    fn apron(&self) -> f32 {
        terrain::smooth(((self.climb + APRON) / APRON).clamp(0.0, 1.0))
    }

    fn rim(&self) -> f32 {
        rim(self.climb)
    }

    /// How much its feet stand in the open. The open lawn's are too short to need it.
    fn open(&self) -> f32 {
        let inward = (OPEN_TO.end - self.climb) / (OPEN_TO.end - OPEN_TO.start);
        self.apron().min(inward).clamp(0.0, 1.0)
    }

    /// The small tufts beside it. It works from the tussock's own numbers, so every cell and level of detail agrees.
    fn offshoots(&self, seed: u32) -> impl Iterator<Item = Offshoot> + use<> {
        let tussock = *self;
        let random = move |draw| terrain::random(seed + 14, cell_stream(tussock.cell), draw);
        let count = if tussock.stands {
            ((random(0) * (OFFSHOOTS + 1) as f32 * tussock.rim()) as u32).min(OFFSHOOTS)
        } else {
            0
        };
        (0..count).map(move |index| {
            let own = |draw| random(1 + index * 5 + draw);
            let size = own(0) * own(0).sqrt();
            let mut away =
                Vec2::from_angle(own(1) * core::f32::consts::TAU) * between(OFFSHOOT_AWAY, own(2));
            if climb_at(seed, tussock.middle + away) > tussock.climb && own(3) < OUTWARD {
                away = -away;
            }
            Offshoot {
                middle: tussock.middle + away,
                heart: between(OFFSHOOT_HEART, own(4)),
                height: tussock.height() * between(OFFSHOOT_HEIGHT, size),
                blades: between(OFFSHOOT_BLADES, size),
            }
        })
    }

    /// The tuft that a blade of this tussock's cell grows in, if not the tussock or its foot. `chance` is the blade's
    /// own, and `among` is how many blades the cell has.
    fn offshoot(&self, seed: u32, chance: f32, among: f32) -> Option<Offshoot> {
        if self.rim() <= 0.0 {
            return None;
        }
        let all: f32 = self.offshoots(seed).map(|one| one.blades).sum();
        let mut pick = chance * among.max(all / MOST_OFF);
        self.offshoots(seed).find(|one| {
            pick -= one.blades;
            pick < 0.0
        })
    }

    /// Where one of its blades is rooted.
    fn spot(&self, turn: f32, away: f32, stray: f32) -> Vec2 {
        let (lawn, massed) = if stray < IN_HEART { HEART } else { STRAGGLE };
        let halfway = 4.0 * self.mass * (1.0 - self.mass);
        let reach = lawn + (massed - lawn) * self.mass + SPREAD * halfway;
        self.middle + Vec2::from_angle(turn * core::f32::consts::TAU) * away.sqrt() * reach
    }

    /// When a blade goes, from 0 for the last to 1. Most of a tussock goes together, and the lawn goes before tall
    /// grass, but any share of blades is still gone by the same distance.
    fn rank(&self, chance: f32) -> f32 {
        let both = (self.order + chance) * 0.5;
        let even = if both < 0.5 {
            2.0 * both * both
        } else {
            1.0 - 2.0 * (1.0 - both) * (1.0 - both)
        };
        ops::powf(even, 0.6 + 0.4 * self.mass)
    }

    /// Which way a blade here turns, as a share of a full turn. It leans the way they all do, and out from the middle.
    fn turn(&self, at: Vec2, chance: f32, together: f32) -> f32 {
        let out = (at - self.middle).normalize_or_zero();
        let way = Vec2::from_angle(self.flow) * together + out * (1.0 - together);
        let side = way.to_angle() - core::f32::consts::FRAC_PI_2;
        (side + (chance - 0.5) * FRAY) / core::f32::consts::TAU
    }
}

/// A number this far along a range, from 0 at its start to 1 at its end.
fn between(range: Range<f32>, share: f32) -> f32 {
    range.start + share * (range.end - range.start)
}

/// How much a point is on the rim of a tall patch, from 0 to 1. The rim runs from the outside of the apron to a way
/// into the patch.
fn rim(climb: f32) -> f32 {
    let out = (climb + APRON) / APRON;
    let inward = (RIM.end - climb) / (RIM.end - RIM.start);
    out.min(inward).clamp(0.0, 1.0)
}

/// How far into a patch of tall grass a point is, from the lawn at 0 to 1.
fn mass_of(climb: f32) -> f32 {
    terrain::smooth(climb.clamp(0.0, 1.0))
}

/// The climb into a patch of tall grass, which reaches 0 at its edge and 1 where it's full. Patches crowd together where
/// turf is thick.
fn climb_at(seed: u32, at: Vec2) -> f32 {
    let broad = terrain::noise(seed + 5, at / MASS_SIZE);
    let finer = terrain::noise(seed + 6, at / (MASS_SIZE * 0.36));
    let thick = terrain::noise(seed, at / PATCH_SIZE);
    let height = broad * 0.68 + finer * 0.32 + (thick - 0.5) * 0.4;
    (height - MASS_FROM) / MASS_EDGE
}

/// How far into a group of short tussocks a point on the lawn is, from 0 to 1.
fn group_at(seed: u32, at: Vec2) -> f32 {
    let height = terrain::noise(seed + 13, at / GROUP_SIZE);
    terrain::smooth(((height - 0.58) / 0.16).clamp(0.0, 1.0))
}

/// How deep into a tuft of a path's edge a point is, from 0 to 1. They hide most of it.
fn tuft_at(seed: u32, at: Vec2) -> f32 {
    let height = terrain::noise(seed + 8, at / TUFT_SIZE);
    terrain::smooth(((height - 0.36) / 0.16).clamp(0.0, 1.0))
}

/// The same for an island of grass between two ruts. Bare earth parts them.
fn island_at(seed: u32, at: Vec2) -> f32 {
    let height = terrain::noise(seed + 9, at / ISLAND_SIZE);
    terrain::smooth(((height - 0.5) / 0.12).clamp(0.0, 1.0))
}

/// Whether a blade has grown back over a rutted path here, at its edge or between its ruts.
fn creeps_onto(dirt: OnDirt, chance: f32, tuft: f32, island: f32) -> bool {
    if dirt.depth <= 0.0 {
        return true;
    }
    let edge = (1.0 - dirt.depth / CREEP) * tuft.max(STRAYS);
    let strip = if dirt.from_middle < STRIP {
        STRIP_GREEN * island * dirt.ruts
    } else {
        0.0
    };
    chance < f32::max(edge, strip)
}

/// Where a cell's own run of random numbers starts, so that no two cells look alike.
fn cell_stream(cell: IVec2) -> u32 {
    (cell.x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((cell.y as u32).wrapping_mul(0x85EB_CA77))
}

/// The turf at a point. A region's edge strays by a few meters, so that it never runs straight.
fn turf_at(zone: &Zone, at: Vec2) -> Option<Turf> {
    let dressing = zone.dressing()?;
    let seed = dressing.authored().seed;
    let stray = |stream| terrain::noise(seed + stream, at / EDGE_SIZE) * 2.0 - 1.0;
    let strayed = at + Vec2::new(stray(1), stray(2)) * EDGE_STRAY;
    dressing.region_at(strayed)?.turf
}

/// One blade, once everything about it is settled.
#[derive(Clone, Copy, Debug)]
struct Blade {
    height: f32,
    /// How wide it is at its widest.
    width: f32,
    /// Which way its side points, as a share of a full turn.
    turn: f32,
    /// How far it leans, from 0 to 1.
    lean: f32,
    tint: [f32; 3],
    /// How light it is, as a share of its color.
    shade: f32,
    /// How much its foot stands in the open, from 0, deep among others, to 1.
    open: f32,
    goes_at: f32,
    /// Whether it's near enough to curve smoothly.
    fine: bool,
}

/// How far up a blade each row of its points is, and how wide it is there.
const FINE_ROWS: [(f32, f32); 4] = [(0.0, 0.6), (0.36, 1.0), (0.74, 0.7), (1.0, 0.0)];
const PLAIN_ROWS: [(f32, f32); 3] = [(0.0, 0.7), (0.5, 0.95), (1.0, 0.0)];

#[derive(Default)]
struct Blades {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    /// How far up its blade a vertex is, and how far off the blade goes.
    up: Vec<[f32; 2]>,
    /// How high a vertex stands above its root, and how far to the blade's side it is.
    rise: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

fn linear((red, green, blue): crate::dressing::Rgb) -> LinearRgba {
    LinearRgba::from(Color::srgb(red, green, blue))
}

fn tinted(color: LinearRgba, [red, green, blue]: [f32; 3]) -> [f32; 4] {
    [color.red * red, color.green * green, color.blue * blue, 1.0]
}

impl Blades {
    fn add(&mut self, root: Vec3, turf: &Turf, blade: Blade) {
        let Blade { height, lean, .. } = blade;
        let side = Vec2::from_angle(blade.turn * core::f32::consts::TAU);
        let out = Vec3::new(-side.y, 0.0, side.x);
        let half = blade.width * 0.5;
        let side = Vec3::new(side.x, 0.0, side.y);
        let normal = out.lerp(Vec3::Y, UPRIGHT).normalize().to_array();
        let first = self.positions.len() as u32;
        let (low, high) = (linear(turf.root), linear(turf.tip));
        // Little shade gathers at the foot of a short blade.
        let short = 0.8 * (1.0 - height / SHORT).clamp(0.0, 1.0);
        let low = low.mix(&high, short.max(OPEN_ROOT * blade.open));
        let foot_light = FOOT_LIGHT + (OPEN_FOOT_LIGHT - FOOT_LIGHT) * blade.open;
        // It follows an arc, so it bends all the way up and never has an elbow.
        let foot = ROOT_LEAN.0 + ROOT_LEAN.1 * lean;
        let bend = TIP_BEND.0 + TIP_BEND.1 * lean;
        let rows: &[_] = if blade.fine { &FINE_ROWS } else { &PLAIN_ROWS };
        for &(up, width) in rows {
            let there = foot + bend * up;
            let over = height * (ops::cos(foot) - ops::cos(there)) / bend;
            let rise = height * (ops::sin(there) - ops::sin(foot)) / bend;
            let sunk = if up > 0.0 { 0.0 } else { SUNK };
            let middle = root + Vec3::Y * (rise - sunk) + out * over;
            let deep = (1.0 - up / FOOT_SHADE_TO).max(0.0) * (height / SHORT).min(1.0);
            let light = 1.0 - (1.0 - foot_light) * deep + TIP_LIGHT * up * up;
            let color = low.mix(&high, up) * blade.shade * light;
            let ends: &[f32] = if width > 0.0 { &[-1.0, 1.0] } else { &[0.0] };
            for end in ends {
                let aside = half * width * end;
                self.point(middle + side * aside, normal, tinted(color, blade.tint));
                self.up.push([up, blade.goes_at]);
                self.rise.push([rise, aside]);
            }
        }
        let pairs = rows.len() as u32 - 2;
        for pair in 0..pairs {
            let corners = [0, 1, 2, 2, 1, 3].map(|corner| first + pair * 2 + corner);
            self.indices.extend(corners);
        }
        let last = first + pairs * 2;
        self.indices.extend([last, last + 1, last + 2]);
    }

    fn point(&mut self, at: Vec3, normal: [f32; 3], color: [f32; 4]) {
        self.positions.push(at.to_array());
        self.normals.push(normal);
        self.colors.push(color);
    }

    fn mesh(self) -> Option<Mesh> {
        if self.positions.is_empty() {
            return None;
        }
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.up)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.rise)
            .with_inserted_indices(Indices::U32(self.indices)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;
    use bevy::mesh::VertexAttributeValues;

    const SHAPE: &str = r#"
        ZoneShape(name: "test vale", seed: 7, base_height: 5.0,
            detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [],
            sites: [
                Site(name: "the hut", why: "Someone lives here", kind: Site,
                    at: (20.0, 4.0), seen_from: (0.0, 0.0),
                    parts: [SitePart(what: "the hut", at: (20.0, 4.0),
                        width: 7.9, depth: 7.9, height: 3.0)]),
            ])
    "#;

    const DRESSING: &str = r#"
        ZoneDressing(
            seed: 3,
            mood: ZoneMood(
                sun_color: (1.0, 0.8, 0.6), sun_illuminance: 100.0,
                sun_position: (10.0, 10.0, 10.0), exposure_ev100: 14.0, sky_light: 1.0,
                air: Air(color: (0.5, 0.5, 0.5), start: 100.0, end: 9000.0),
                shadow_distance: 3000.0, shadow_cascades: 3, shadow_resolution: 1024,
                saturation: 0.8, glow: 0.1,
            ),
            route_clearance: 6.0, site_clearance: 4.0, place_clearance: 20.0,
            regions: [
                DressedRegion(name: "the meadow", why: "Sheep keep it short",
                    outline: [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)],
                    ground: (0.2, 0.3, 0.1), stands: [],
                    turf: Some(Turf(per_square_meter: 9.0, height: 0.3, width: 0.04,
                        root: (0.2, 0.2, 0.1), tip: (0.5, 0.6, 0.2)))),
            ],
            dirt: [Dirt(name: "the path", why: "Feet wore it", width: 8.0,
                color: (0.4, 0.3, 0.2), line: [(0.0, 12.0), (8.0, 12.0)])],
        )
    "#;

    fn mass_at(seed: u32, at: Vec2) -> f32 {
        mass_of(climb_at(seed, at))
    }

    /// Where each blade is rooted. Its foot is the two points before the ones that stand higher.
    fn feet(mesh: &Mesh, corner: Vec2) -> Vec<Vec2> {
        let (
            Some(VertexAttributeValues::Float32x3(at)),
            Some(VertexAttributeValues::Float32x2(up)),
        ) = (
            mesh.attribute(Mesh::ATTRIBUTE_POSITION),
            mesh.attribute(Mesh::ATTRIBUTE_UV_0),
        )
        else {
            panic!("the mesh doesn't say where its points are");
        };
        (2..up.len())
            .filter(|&i| up[i][0] > 0.0 && up[i - 1][0] == 0.0 && up[i - 2][0] == 0.0)
            .map(|i| {
                corner + (Vec2::new(at[i - 2][0] + at[i - 1][0], at[i - 2][2] + at[i - 1][2])) * 0.5
            })
            .collect()
    }

    fn zone() -> Zone {
        Zone::dressed(
            ZoneShape::parse(SHAPE).unwrap(),
            ZoneDressing::parse(DRESSING).unwrap(),
        )
    }

    const CONFIG: TurfConfig = TurfConfig {
        cell_size: 8.0,
        full_to: 4.0,
        reach: 40.0,
        thinning: 1.5,
        widest: 6.0,
        sway: 0.1,
        cells_started_per_frame: 64,
    };

    /// How many blades there are. Each has one tip.
    fn roots(mesh: &Mesh) -> usize {
        match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
            Some(VertexAttributeValues::Float32x2(up)) => {
                up.iter().filter(|up| up[0] == 1.0).count()
            }
            _ => panic!("the mesh doesn't say how far up its points are"),
        }
    }

    #[spec]
    fn growing_turf() {
        given("a meadow with a path and a hut", || {
            let zone = zone();
            let grow = |x, z, level| turf_mesh(&zone, &CONFIG, IVec2::new(x, z), level);

            when("a cell of open meadow grows", || {
                let full = roots(&grow(5, 5, 0).unwrap());

                test("it's most of the blades asked for", || {
                    assert!((300..=576).contains(&full), "{full} blades");
                });

                test("each level farther off has fewer", || {
                    let blades = |level| roots(&grow(5, 5, level).unwrap());
                    let all: Vec<_> = (0..LEVELS).map(blades).collect();
                    assert!(all[1..].is_sorted_by(|near, far| near > far), "{all:?}");
                    assert!(all[LEVELS as usize - 1] * 5 < full, "{all:?}");
                });

                test(
                    "a level leaves out only blades that have gone where it starts",
                    || {
                        for level in 1..LEVELS {
                            let starts = CONFIG.level_starts(level);
                            let lasting = |mesh: &Mesh| match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                                Some(VertexAttributeValues::Float32x2(up)) => up
                                    .iter()
                                    .filter(|up| up[0] == 1.0 && up[1] > starts)
                                    .count(),
                                _ => panic!("the mesh has no distances"),
                            };
                            let (near, far) = (grow(5, 5, 0).unwrap(), grow(5, 5, level).unwrap());
                            assert_eq!(lasting(&near), lasting(&far));
                        }
                    },
                );

                test("it grows the same way every time", || {
                    assert_eq!(roots(&grow(5, 5, 0).unwrap()), full);
                });
            });

            when("a cell lies outside the meadow", || {
                test("nothing grows", || {
                    assert!(grow(-3, -3, 0).is_none());
                });
            });

            when("a cell is covered by the path", || {
                test("nothing grows", || {
                    assert!(grow(0, 1, 0).is_none());
                });
            });

            when("a cell is covered by the hut", || {
                test("only its edge grows", || {
                    let blades = grow(2, 0, 0).map_or(0, |mesh| roots(&mesh));
                    assert!(blades < 30, "{blades} blades");
                });
            });
        });
    }

    #[spec]
    fn gathering_into_clumps() {
        given("the same meadow, with its turf in clumps", || {
            let text =
                DRESSING.replace("tip: (0.5, 0.6, 0.2)", "tip: (0.5, 0.6, 0.2), clumps: 1.0");
            let clumped = Zone::dressed(
                ZoneShape::parse(SHAPE).unwrap(),
                ZoneDressing::parse(&text).unwrap(),
            );
            let blades =
                |zone: &Zone| roots(&turf_mesh(zone, &CONFIG, IVec2::new(5, 5), 0).unwrap());

            when("a cell grows", || {
                test("short grass fills in between the clumps", || {
                    let (even, gathered) = (blades(&zone()), blades(&clumped));
                    assert!(gathered > even * 7 / 10, "{gathered} of {even}");
                });
            });

            when("several cells grow", || {
                let heights = |cell: IVec2| {
                    let mesh = turf_mesh(&clumped, &CONFIG, cell, 0).unwrap();
                    let (
                        Some(VertexAttributeValues::Float32x2(up)),
                        Some(VertexAttributeValues::Float32x2(rise)),
                    ) = (
                        mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                        mesh.attribute(Mesh::ATTRIBUTE_UV_1),
                    )
                    else {
                        panic!("the mesh doesn't say how high its points are");
                    };
                    let tips = up.iter().zip(rise).filter(|(up, _)| up[0] == 1.0);
                    tips.map(|(_, rise)| rise[0]).collect::<Vec<_>>()
                };
                let all: Vec<_> = (4..9).flat_map(|x| heights(IVec2::new(x, 5))).collect();
                let share = |heights: Range<f32>| {
                    all.iter().filter(|tip| heights.contains(*tip)).count() as f32
                        / all.len() as f32
                };

                test("short blades, tall ones, and ones between all grow", || {
                    let shares = [share(0.0..0.07), share(0.07..0.18), share(0.18..1.0)];
                    assert!(shares.iter().all(|share| *share > 0.08), "{shares:?}");
                });
            });

            when("the edge of a tall patch grows", || {
                let cells = (3..10).flat_map(|x| (3..10).map(move |z| IVec2::new(x, z)));
                let grown: Vec<_> = cells
                    .filter_map(|cell| Some((cell, turf_mesh(&clumped, &CONFIG, cell, 0)?)))
                    .flat_map(|(cell, mesh)| feet(&mesh, cell.as_vec2() * CONFIG.cell_size))
                    .collect();

                test(
                    "blades share roots in small tufts beside its tussocks",
                    || {
                        let in_tufts = grown.iter().filter(|&&at| {
                            let near = (-1..=1).flat_map(|x| {
                                (-1..=1).map(move |z| at + Vec2::new(x as f32, z as f32) * TUSSOCK)
                            });
                            near.flat_map(|near| Tussock::at(3, near).offshoots(3))
                                .any(|tuft| tuft.middle.distance(at) <= tuft.heart + 0.001)
                        });
                        let count = in_tufts.count();
                        assert!(count * 20 > grown.len(), "{count} of {}", grown.len());
                    },
                );
            });

            when("the ground is searched for clumps", || {
                let spots = (0..2500).map(|i| Vec2::new((i % 50) as f32, (i / 50) as f32) * 0.3);
                let depths: Vec<_> = spots.map(|at| mass_at(3, at)).collect();
                let share = |found: fn(&&f32) -> bool| {
                    depths.iter().filter(found).count() as f32 / depths.len() as f32
                };

                test("there's lawn, and there are tall patches", || {
                    let (lawn, tall) =
                        (share(|depth| **depth < 0.05), share(|depth| **depth > 0.95));
                    assert!(lawn > 0.15 && tall > 0.15, "{lawn} {tall}");
                });

                test("one climbs to the other, with no hard edge", || {
                    let along = (0..2000).map(|i| mass_at(3, Vec2::new(i as f32 * 0.02, 7.0)));
                    let along: Vec<_> = along.collect();
                    let steepest = along.windows(2).map(|two| (two[1] - two[0]).abs());
                    let steepest = steepest.fold(0.0, f32::max);
                    assert!(steepest < 0.1, "{steepest} in two centimeters");
                });
            });
        });
    }

    #[spec]
    fn growing_in_tussocks() {
        given("a meadow's tussocks", || {
            let spots = (0..2500).map(|i| Vec2::new((i % 50) as f32, (i / 50) as f32) * TUSSOCK);
            let tussocks: Vec<_> = spots.map(|at| Tussock::at(3, at)).collect();

            when("they're compared", || {
                let share = |kind: fn(&Tussock) -> bool| {
                    let found = tussocks.iter().filter(|tussock| kind(tussock));
                    found.count() as f32 / tussocks.len() as f32
                };

                test("dry ones gather in tall patches", || {
                    let dried = |one: &Tussock| one.growth.wide < 0.9 && one.mass > 0.99;
                    assert!((0.01..0.2).contains(&share(dried)), "{}", share(dried));
                });

                test(
                    "tall patches are nearly full, and the lawn is mostly bare",
                    || {
                        let full = share(|one| one.mass == 1.0 && one.stands)
                            / share(|one| one.mass == 1.0);
                        let lawn = share(|one| one.mass == 0.0 && one.stands)
                            / share(|one| one.mass == 0.0);
                        assert!(full > 0.9, "{full}");
                        assert!((0.05..0.5).contains(&lawn), "{lawn}");
                    },
                );
            });

            when(
                "they're followed from the open lawn into a tall patch",
                || {
                    let height = |climb| {
                        let tussock = Tussock {
                            climb,
                            ..Tussock::at(3, Vec2::ZERO)
                        };
                        tussock.height()
                    };

                    test("they grow taller all the way, a little at a time", || {
                        let along: Vec<_> = (-60..=120).map(|i| height(i as f32 * 0.01)).collect();
                        let steps = along.windows(2).map(|two| two[1] - two[0]);
                        assert!(steps.into_iter().all(|step| (0.0..0.02).contains(&step)));
                        assert_eq!(height(-APRON), LAWN_HEIGHT);
                        assert!(height(0.0) > LAWN_HEIGHT);
                        assert!((height(1.0) - 1.0).abs() < 0.001);
                    });

                    test(
                        "their feet are in the open only where they stand apart",
                        || {
                            let open = |climb| {
                                let tussock = Tussock {
                                    climb,
                                    ..Tussock::at(3, Vec2::ZERO)
                                };
                                tussock.open()
                            };
                            assert_eq!(
                                [open(-APRON), open(0.5), open(OPEN_TO.end)],
                                [0.0, 1.0, 0.0]
                            );
                        },
                    );

                    test("they differ most from one another round its rim", || {
                        let spread = |rim: f32| {
                            let tall = tussocks.iter().filter(|one| one.rim() == rim);
                            let tall = tall.map(|one| one.growth.tall);
                            tall.clone().fold(0.0, f32::max) - tall.fold(2.0, f32::min)
                        };
                        assert!(spread(1.0) > spread(0.0) * 1.3);
                    });
                },
            );

            when("small tufts grow beside them", || {
                let tufts = |one: &Tussock| one.offshoots(3).collect::<Vec<_>>();
                let rim = || tussocks.iter().filter(|one| one.stands && one.rim() == 1.0);

                test(
                    "they grow only round a patch's rim, and not by every tussock",
                    || {
                        let outside = tussocks.iter().filter(|one| one.rim() == 0.0);
                        assert!(outside.into_iter().all(|one| tufts(one).is_empty()));
                        assert!(rim().any(|one| tufts(one).is_empty()));
                        assert!(rim().any(|one| tufts(one).len() == OFFSHOOTS as usize));
                    },
                );

                test(
                    "each is near its tussock, small, and shorter than it",
                    || {
                        for one in rim() {
                            for tuft in tufts(one) {
                                let away = tuft.middle.distance(one.middle);
                                assert!((0.099..0.221).contains(&away), "{away}");
                                assert!((4.0..=9.0).contains(&tuft.blades));
                                assert!(tuft.height <= one.height() * OFFSHOOT_HEIGHT.end);
                            }
                        }
                    },
                );

                test(
                    "they take some of the cell's blades and no more than half",
                    || {
                        for one in rim().filter(|one| !tufts(one).is_empty()) {
                            let taken = (0..100)
                                .filter(|i| one.offshoot(3, *i as f32 / 100.0, 9.0).is_some())
                                .count();
                            assert!((1..=51).contains(&taken), "{taken}");
                        }
                    },
                );
            });

            when("a tussock's blades are ranked by when they go", || {
                let ranks = |tussock: &Tussock| [0.0, 0.5, 1.0].map(|chance| tussock.rank(chance));

                test("they stay in range", || {
                    let all = tussocks.iter().flat_map(ranks);
                    assert!(all.into_iter().all(|rank| (0.0..=1.0).contains(&rank)));
                });

                test("tall grass outlasts the lawn", || {
                    let with = |mass| Tussock {
                        mass,
                        order: 0.4,
                        ..Tussock::at(3, Vec2::ZERO)
                    };
                    assert!(with(1.0).rank(0.4) < with(0.0).rank(0.4));
                });
            });

            when("two blades grow near each other", || {
                let one = Tussock::at(3, Vec2::splat(TUSSOCK * 0.3));
                let other = Tussock::at(3, Vec2::splat(TUSSOCK * 0.6));

                test("they belong to the same tussock", || {
                    assert_eq!(one.middle, other.middle);
                    assert_eq!(one.growth, other.growth);
                });
            });

            when("a blade stands to one side of its tussock", || {
                let tussock = &tussocks[0];
                let away = Vec2::new(0.6, 0.8);
                let turn = tussock.turn(tussock.middle + away * 0.1, 0.5, TOGETHER);

                test("it leans out, and the way its tussock does", || {
                    let side = Vec2::from_angle(turn * core::f32::consts::TAU);
                    let out = Vec2::new(-side.y, side.x);
                    let both = Vec2::from_angle(tussock.flow) * TOGETHER + away * (1.0 - TOGETHER);
                    assert!(out.distance(both.normalize()) < 0.001, "{out}");
                });
            });

            when("its blades are rooted", || {
                let tussock = &tussocks[0];
                let far = |stray| tussock.spot(0.3, 1.0, stray).distance(tussock.middle);

                test("most stay in its heart, and a few stray", || {
                    let within = |(lawn, massed): (f32, f32), far| {
                        (lawn - 0.001..massed + 0.001).contains(&far)
                    };
                    assert!(within(HEART, far(0.0)));
                    assert!(within(STRAGGLE, far(0.99)));
                    assert!(far(0.0) < far(0.99));
                });
            });
        });
    }

    #[spec]
    fn growing_back_over_a_path() {
        given("a rutted path four meters wide", || {
            let grown_in = |tuft: f32, from_middle: f32, chance| {
                let dirt = OnDirt {
                    depth: 2.0 - from_middle,
                    from_middle,
                    inward: Vec2::X * -from_middle,
                    ruts: 1.0,
                };
                creeps_onto(dirt, chance, tuft, tuft)
            };
            let grown = |from_middle, chance| grown_in(1.0, from_middle, chance);

            when("blades try to grow on it", || {
                test("they take its edge and the strip between the ruts", || {
                    assert!(grown(1.95, 0.5));
                    assert!(grown(0.0, 0.3));
                });

                test("all of them grow outside it", || {
                    assert!(grown_in(0.0, 2.1, 0.99));
                });

                test("some of the strip stays bare", || {
                    assert!(!grown(0.0, 0.9));
                });

                test("only strays grow between tufts", || {
                    assert!(!grown_in(0.0, 1.95, 0.1));
                    assert!(grown_in(0.0, 1.95, 0.01));
                    assert!(!grown_in(0.0, 0.0, 0.0));
                });

                test("none grow where wheels run", || {
                    assert!(!grown(0.74, 0.0));
                });
            });
        });
    }

    #[spec]
    fn streaming_turf() {
        given("an app with a camera in the meadow", || {
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<bevy::shader::Shader>();
            app.add_plugins(TurfPlugin {
                zone: Arc::new(zone()),
                config: CONFIG,
            });
            let at = |x: f32| GlobalTransform::from_translation(Vec3::new(x, 5.0, 50.0));
            let camera = app.world_mut().spawn((Camera3d::default(), at(50.0))).id();
            let settle = |app: &mut App| {
                for _ in 0..200 {
                    app.update();
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    let cells = app.world().resource::<TurfCells>();
                    if cells.growing.is_empty() && !cells.grown.is_empty() {
                        break;
                    }
                }
                app.update();
            };
            settle(&mut app);

            when("its material names its shaders", || {
                test("each is one the app embeds", || {
                    let shaders = [
                        SwayingTurf::vertex_shader(),
                        SwayingTurf::fragment_shader(),
                        SwayingTurf::prepass_vertex_shader(),
                        SwayingTurf::prepass_fragment_shader(),
                    ];
                    for shader in shaders {
                        assert!(crate::client::is_embedded(&app, shader));
                    }
                });
            });

            when("the turf has grown", || {
                test(
                    "far cells have fewer blades and near ones have them all",
                    || {
                        let cells = app.world().resource::<TurfCells>();
                        assert!(cells.grown.values().any(|(level, _)| *level > 1));
                        assert_eq!(cells.grown[&IVec2::new(6, 6)].0, 0);
                    },
                );
            });

            when("the camera leaves the meadow", || {
                app.world_mut().entity_mut(camera).insert(at(-500.0));
                settle(&mut app);
                let mut drawn = app.world_mut().query::<&Mesh3d>();

                test("its turf is gone", || {
                    assert_eq!(drawn.iter(app.world()).count(), 0);
                });
            });
        });
    }

    #[spec]
    fn thinning_out() {
        given("blades from the last to go to the first", || {
            let goes_at = |step: u32| CONFIG.goes_at(step as f32 / 1000.0);

            when("the camera moves off", || {
                test(
                    "they're all there up close, and all gone at the turf's reach",
                    || {
                        let all = || (0..=1000).map(goes_at);
                        assert!(all().all(|away| away >= CONFIG.full_to - 0.001));
                        assert!(all().all(|away| away <= CONFIG.reach));
                    },
                );

                test("no stretch loses many at once", || {
                    for meters in CONFIG.full_to as u32 + 2..CONFIG.reach as u32 {
                        let here = |away: &f32| *away as u32 == meters;
                        let going = (0..=1000).map(goes_at).filter(here).count();
                        assert!(going < 200, "{going} of 1000 go at {meters} m");
                    }
                });
            });

            when("a cell's level is chosen", || {
                test("it's one that still has every blade that shows", || {
                    for gap in 0..40 {
                        let level = CONFIG.level_at(gap as f32);
                        assert!(CONFIG.level_starts(level) <= gap as f32);
                    }
                });
            });
        });
    }
}
