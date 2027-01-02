//! Chooses what each body's animation should be, and blends between them.

use super::AvatarSystems;
use super::flinch::FlinchConfig;
use super::motion::Stride;
use super::pivot::{Pivot, PivotTurn};
use super::swing::Swing;
use super::twist::{Turn, Waist};
use bevy::prelude::*;
use core::time::Duration;
use movement::MovementConfig;

/// How a looping movement clip follows a body's speed. Its rate stretches to keep the feet
/// planted, but only so far, so that a run under a huge speed boost still looks like a run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaitClip {
    /// How fast the clip's feet travel at normal rate, in world units per second.
    pub speed: f32,
    pub slowest_rate: f32,
    pub fastest_rate: f32,
    /// How far this clip is ahead of the step cycle that all gaits share, as a share of a
    /// cycle. A change of gait carries the step over with it, so that the feet don't slide.
    pub step_offset: f32,
}

impl GaitClip {
    fn rate(&self, speed: f32) -> f32 {
        (speed / self.speed).clamp(self.slowest_rate, self.fastest_rate)
    }

    /// Where to start `next` so that its step carries on from `share` of this clip.
    fn share_in(&self, share: f32, next: &GaitClip) -> f32 {
        (share - self.step_offset + next.step_offset).rem_euclid(1.0)
    }
}

/// Where each pose's clip sits in the animation library, as its glTF animation index.
#[derive(Clone, Debug, PartialEq)]
pub struct ClipIndices {
    pub idle: usize,
    pub sneak_idle: usize,
    pub sneak: usize,
    pub walk: usize,
    pub run: usize,
    pub roll: usize,
    pub jump_start: usize,
    pub falling: usize,
    pub landing: usize,
    /// How a body in combat stands and runs, in place of `idle` and `run`. With none, it
    /// stands and runs as ever.
    pub guard: Option<usize>,
    pub guard_run: Option<usize>,
    /// How a running body turns sharply, relaxed and in combat. With none, it just turns.
    pub pivots: Option<PivotClips>,
    pub guard_pivots: Option<PivotClips>,
    /// The clips of each cut of the chain, in order.
    pub cuts: Vec<CutClips>,
}

/// The clips of each way to turn sharply. The foot on the outside of the turn plants, so a turn
/// to the left always pushes off the right foot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PivotClips {
    pub left: usize,
    pub right: usize,
    pub back_left: usize,
    pub back_right: usize,
    /// Where in the step cycle that all gaits share a turn to each side leaves the feet, as a
    /// share of a cycle, so that a run carries on from it.
    pub left_end_step: f32,
    pub right_end_step: f32,
}

/// The clips of one cut. With no clip, that cut looks like whatever else the body is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutClips {
    pub running: Option<usize>,
    pub standing: Option<usize>,
    /// Where in the step cycle that all gaits share the running clip's last frame leaves the
    /// feet, as a share of a cycle, so that a run carries on from it.
    pub running_end_step: f32,
}

/// The clips bodies use, and how to play them.
#[derive(Resource, Clone, Debug, PartialEq)]
pub struct AnimationConfig {
    /// The glTF file holding the clips, relative to the asset folder.
    pub library: String,
    pub clips: ClipIndices,
    pub sneak_clip: GaitClip,
    pub walk_clip: GaitClip,
    pub run_clip: GaitClip,
    /// The run in combat. It has the legs of [`Self::run_clip`].
    pub guard_run_clip: GaitClip,
    /// A body upright and slower than this share of normal run speed walks.
    pub walk_below: f32,
    /// Plays the jump start and landing clips this much faster than normal.
    pub jump_rate: f32,
    /// How fast the roll clip plays during a dodge's lunge. It should reach the frame
    /// where the body lands on its back just as the lunge ends.
    pub lunge_rate: f32,
    /// How fast the roll clip plays during the roll-out. The roll should end where the
    /// clip's feet stop travelling, or the body glides through the clip's stand-up.
    pub rollout_rate: f32,
    /// How long one pose takes to blend into the next.
    pub fade_secs: f32,
    /// How long coming to a stand from a gait takes to blend. Both feet stay down while
    /// the legs close, so a longer blend than [`Self::fade_secs`] slides them less.
    pub stop_fade_secs: f32,
    /// How long it takes to blend into the start of a jump. It's shorter than [`Self::fade_secs`], so
    /// that the push off the ground still shows.
    pub jump_fade_secs: f32,
    /// How long it takes to blend into a fall that no jump led into, such as a step off a ledge. It's
    /// longer than [`Self::fade_secs`], so that a short drop barely shows it.
    pub fall_fade_secs: f32,
    /// A body moving slower than this stands idle.
    pub moving_speed: f32,
    /// How long it takes to go into or out of the guard when no swing does it.
    pub guard_fade_secs: f32,
    /// How long one cut takes to blend into the next when that one starts on time, on the
    /// very frame the last one showed.
    pub chain_fade_secs: f32,
    /// How long it takes to blend into a pivot. Its foot is only down briefly, so this is short.
    pub pivot_fade_secs: f32,
    /// What turns the chest to a swing's aim while the legs run another way.
    pub waist: Waist,
    /// The bones that keep the head level when the body leans, and how much of the lean each
    /// takes back.
    pub neck: Vec<Turn>,
    /// How the upper body takes a landing while the legs keep moving.
    pub flinch: FlinchConfig,
}

/// What a body is doing, in terms of which clip to show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Pose {
    #[default]
    Idle,
    SneakIdle,
    Sneak,
    Walk,
    Run,
    Roll,
    JumpStart,
    Falling,
    Landing,
    Guard,
    GuardRun,
    /// A cut of the chain, counting from zero.
    RunningCut(u8),
    StandingCut(u8),
    Pivot(PivotTurn),
    GuardPivot(PivotTurn),
}

impl Pose {
    fn loops(self) -> bool {
        !matches!(self, Pose::Roll | Pose::JumpStart | Pose::Landing)
            && !self.is_cut()
            && !self.is_pivot()
    }

    fn is_cut(self) -> bool {
        matches!(self, Pose::RunningCut(_) | Pose::StandingCut(_))
    }

    fn is_pivot(self) -> bool {
        matches!(self, Pose::Pivot(_) | Pose::GuardPivot(_))
    }

    /// The pose's clip, if it's one of the gaits.
    fn gait(self, config: &AnimationConfig) -> Option<&GaitClip> {
        match self {
            Pose::Sneak => Some(&config.sneak_clip),
            Pose::Walk => Some(&config.walk_clip),
            Pose::Run => Some(&config.run_clip),
            Pose::GuardRun => Some(&config.guard_run_clip),
            _ => None,
        }
    }
}

/// The body that plays animations, holding the pose it's showing. `None` means it
/// hasn't started yet.
#[derive(Component, Default)]
pub(super) struct Rig {
    pose: Option<Pose>,
    /// The pose's clip started at its beginning, rather than carrying a step over.
    from_start: bool,
    /// The swing that a cut is showing, or the pivot that a pivot is.
    number: u32,
}

impl Rig {
    /// A rig partway through a jump, for tests elsewhere.
    #[cfg(test)]
    pub(super) fn jumping() -> Self {
        Self {
            pose: Some(Pose::Falling),
            from_start: false,
            number: 0,
        }
    }

    /// Whether a landing may bend the upper body on top of the pose. The landing clip bends it
    /// already, and a jump, a roll, or a cut has its own shape.
    pub(super) fn can_flinch(&self) -> bool {
        !self.pose.is_some_and(Pose::is_cut)
            && !matches!(
                self.pose,
                Some(Pose::Landing | Pose::JumpStart | Pose::Falling | Pose::Roll)
            )
    }
}

/// The mask group holding the fingers of a hand that holds something. Every pose's clip
/// leaves the group alone, so that the grip has it to itself.
pub(super) const GRIP_GROUP: u32 = 0;

/// The shared animation graph, and where each pose's clip sits in it.
#[derive(Resource)]
pub(super) struct AvatarClips {
    pub graph: Handle<AnimationGraph>,
    nodes: Nodes,
}

#[derive(Clone)]
struct Nodes {
    idle: AnimationNodeIndex,
    sneak_idle: AnimationNodeIndex,
    sneak: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    run: AnimationNodeIndex,
    roll: AnimationNodeIndex,
    jump_start: AnimationNodeIndex,
    falling: AnimationNodeIndex,
    landing: AnimationNodeIndex,
    guard: Option<AnimationNodeIndex>,
    guard_run: Option<AnimationNodeIndex>,
    /// Each cut of the chain, running and standing.
    cuts: Vec<[Option<[AnimationNodeIndex; 2]>; 2]>,
    /// Each way to pivot, relaxed and on guard.
    pivots: [Option<[[AnimationNodeIndex; 2]; 4]>; 2],
    /// Plays beside every pose, for a hand that holds something.
    grip: Option<AnimationNodeIndex>,
}

impl Nodes {
    /// A pose's place in the graph. There are two of each cut and pivot, which successive ones
    /// take in turn by their `number`, so that one can blend into the next. A pose without a
    /// clip is never chosen, so it stands in as idle.
    fn of(&self, pose: Pose, number: u32) -> AnimationNodeIndex {
        let turn = (number % 2) as usize;
        let pivot = |way: PivotTurn, ready: usize| {
            self.pivots[ready].map_or(self.idle, |ways| ways[way as usize][turn])
        };
        let cut = |cut: u8, standing: usize| {
            let nodes = self.cuts.get(usize::from(cut));
            nodes
                .and_then(|nodes| nodes[standing])
                .map_or(self.idle, |nodes| nodes[turn])
        };
        match pose {
            Pose::RunningCut(index) => cut(index, 0),
            Pose::StandingCut(index) => cut(index, 1),
            Pose::Pivot(way) => pivot(way, 0),
            Pose::GuardPivot(way) => pivot(way, 1),
            Pose::Guard => self.guard.unwrap_or(self.idle),
            Pose::GuardRun => self.guard_run.unwrap_or(self.idle),
            Pose::Idle => self.idle,
            Pose::SneakIdle => self.sneak_idle,
            Pose::Sneak => self.sneak,
            Pose::Walk => self.walk,
            Pose::Run => self.run,
            Pose::Roll => self.roll,
            Pose::JumpStart => self.jump_start,
            Pose::Falling => self.falling,
            Pose::Landing => self.landing,
        }
    }
}

pub(super) struct AnimationPlugin {
    pub config: AnimationConfig,
    /// The grip for what bodies hold, as its index in the library.
    pub grip_clip: Option<usize>,
}

impl Plugin for AnimationPlugin {
    fn build(&self, app: &mut App) {
        let clips = load_clips(app, &self.config, self.grip_clip);
        app.insert_resource(self.config.clone());
        app.insert_resource(clips);
        app.add_systems(Update, drive_rigs.in_set(AvatarSystems::Present));
    }
}

fn load_clips(app: &mut App, config: &AnimationConfig, grip_clip: Option<usize>) -> AvatarClips {
    let assets = app.world().resource::<AssetServer>();
    let load = |index| {
        assets.load::<AnimationClip>(
            GltfAssetLabel::Animation(index).from_asset(config.library.clone()),
        )
    };
    let indices = &config.clips;
    let (mut graph, nodes) = AnimationGraph::from_clips([
        load(indices.idle),
        load(indices.sneak_idle),
        load(indices.sneak),
        load(indices.walk),
        load(indices.run),
        load(indices.roll),
        load(indices.jump_start),
        load(indices.falling),
        load(indices.landing),
    ]);
    let root = graph.root;
    let guard = indices
        .guard
        .map(|index| graph.add_clip(load(index), 1.0, root));
    let guard_run = indices
        .guard_run
        .map(|index| graph.add_clip(load(index), 1.0, root));
    let mut two_of = |index| {
        let clip = load(index);
        [
            graph.add_clip(clip.clone(), 1.0, root),
            graph.add_clip(clip, 1.0, root),
        ]
    };
    // In the order of `PivotTurn`.
    let pivots = [indices.pivots, indices.guard_pivots].map(|clips| {
        clips.map(|it| [it.left, it.right, it.back_left, it.back_right].map(&mut two_of))
    });
    let mut twice = |index: Option<usize>| index.map(&mut two_of);
    let cuts = indices
        .cuts
        .iter()
        .map(|cut| [twice(cut.running), twice(cut.standing)])
        .collect();
    let grip = grip_clip.map(|index| {
        let clip = load(index);
        // Only the poses' clips so far, which is all that must leave the fingers alone.
        for node in graph.nodes().collect::<Vec<_>>() {
            if node != root {
                graph[node].mask |= 1 << GRIP_GROUP;
            }
        }
        graph.add_clip(clip, 1.0, root)
    });
    let nodes = Nodes {
        grip,
        guard,
        guard_run,
        cuts,
        pivots,
        idle: nodes[0],
        sneak_idle: nodes[1],
        sneak: nodes[2],
        walk: nodes[3],
        run: nodes[4],
        roll: nodes[5],
        jump_start: nodes[6],
        falling: nodes[7],
        landing: nodes[8],
    };
    let graph = app
        .world_mut()
        .resource_mut::<Assets<AnimationGraph>>()
        .add(graph);
    AvatarClips { graph, nodes }
}

/// How long a playing clip is, once it has loaded.
fn clip_length(
    node: AnimationNodeIndex,
    graph: &AnimationGraph,
    clips: &Assets<AnimationClip>,
) -> Option<f32> {
    let AnimationNodeType::Clip(clip) = &graph.get(node)?.node_type else {
        return None;
    };
    clips.get(clip).map(AnimationClip::duration)
}

/// How long a change of pose takes to blend, in seconds. `follows_on` says that a new cut
/// starts on the frame the last one showed.
fn fade_secs(current: Option<Pose>, next: Pose, follows_on: bool, config: &AnimationConfig) -> f32 {
    let standing = matches!(next, Pose::Idle | Pose::SneakIdle | Pose::Guard);
    let stopping = current.is_some_and(|pose| pose.gait(config).is_some()) && standing;
    let relaxed = |pose| matches!(pose, Pose::Idle | Pose::Run);
    let ready = |pose| matches!(pose, Pose::Guard | Pose::GuardRun);
    let changing_guard = current.is_some_and(|current| {
        (relaxed(current) && ready(next)) || (ready(current) && relaxed(next))
    });
    let chaining = matches!(
        (current, next),
        (Some(Pose::RunningCut(_)), Pose::RunningCut(_))
            | (Some(Pose::StandingCut(_)), Pose::StandingCut(_))
    );
    match next {
        _ if chaining && follows_on => config.chain_fade_secs,
        Pose::Pivot(_) | Pose::GuardPivot(_) => config.pivot_fade_secs,
        _ if changing_guard => config.guard_fade_secs,
        _ if stopping => config.stop_fade_secs,
        Pose::JumpStart => config.jump_fade_secs,
        Pose::Falling if current != Some(Pose::JumpStart) => config.fall_fade_secs,
        _ => config.fade_secs,
    }
}

/// Where a change of gait should start the new clip, in seconds. Any other change starts
/// at the beginning, and so does one from a gait that was still fading in from its own
/// beginning, because the body hasn't taken that step yet.
fn carried_step(
    rig: &Rig,
    next: Pose,
    player: &AnimationPlayer,
    nodes: &Nodes,
    config: &AnimationConfig,
    length: impl Fn(AnimationNodeIndex) -> Option<f32>,
) -> Option<f32> {
    let current = rig.pose?;
    let to = next.gait(config)?;
    let from = current.gait(config)?;
    let node = nodes.of(current, rig.number);
    let active = player.animation(node)?;
    if rig.from_start && active.elapsed() < config.fade_secs {
        return None;
    }
    let share = active.seek_time() / length(node)?;
    Some(from.share_in(share, to) * length(nodes.of(next, 0))?)
}

/// Where a gait should start after the running cut has played out, in seconds, so that
/// the feet carry on from where it left them.
fn step_after_cut(
    rig: &Rig,
    next: Pose,
    swing: &Swing,
    nodes: &Nodes,
    config: &AnimationConfig,
    length: impl Fn(AnimationNodeIndex) -> Option<f32>,
) -> Option<f32> {
    let Some(Pose::RunningCut(cut)) = rig.pose else {
        return None;
    };
    if swing.playing {
        return None;
    }
    let to = next.gait(config)?;
    let end_step = config.clips.cuts.get(usize::from(cut))?.running_end_step;
    let share = (end_step + to.step_offset).rem_euclid(1.0);
    Some(share * length(nodes.of(next, 0))?)
}

/// Where a run should start after a pivot has played out, in seconds, so that the feet carry on
/// from where it left them. `None` unless the run has the guard the pivot did.
fn step_after_pivot(
    rig: &Rig,
    next: Pose,
    pivot: &Pivot,
    nodes: &Nodes,
    config: &AnimationConfig,
    length: impl Fn(AnimationNodeIndex) -> Option<f32>,
) -> Option<f32> {
    let (way, clips) = match (rig.pose?, next) {
        (Pose::Pivot(way), Pose::Run) => (way, config.clips.pivots?),
        (Pose::GuardPivot(way), Pose::GuardRun) => (way, config.clips.guard_pivots?),
        _ => return None,
    };
    let end_step = match way.is_left() {
        true => clips.left_end_step,
        false => clips.right_end_step,
    };
    let share = (end_step + next.gait(config)?.step_offset).rem_euclid(1.0);
    Some(share * length(nodes.of(next, 0)).filter(|_| pivot.finished)?)
}

/// The pivot a body should be showing, if any. One that's showing keeps the guard it began with.
fn pivot_pose(rig: &Rig, pivot: &Pivot, engaged: bool, config: &AnimationConfig) -> Option<Pose> {
    if !pivot.active {
        return None;
    }
    let on_guard = match rig.pose {
        Some(Pose::Pivot(_)) if rig.number == pivot.number => false,
        Some(Pose::GuardPivot(_)) if rig.number == pivot.number => true,
        _ => engaged,
    };
    match on_guard {
        true => config
            .clips
            .guard_pivots
            .map(|_| Pose::GuardPivot(pivot.turn)),
        false => config.clips.pivots.map(|_| Pose::Pivot(pivot.turn)),
    }
}

fn drive_rigs(
    clips: Res<AvatarClips>,
    graphs: Res<Assets<AnimationGraph>>,
    lengths: Res<Assets<AnimationClip>>,
    config: Res<AnimationConfig>,
    movement: Res<MovementConfig>,
    bodies: Query<(&Stride, &Pivot, Option<&Swing>)>,
    mut rigs: Query<(
        &ChildOf,
        &mut Rig,
        &mut AnimationPlayer,
        &mut AnimationTransitions,
    )>,
) {
    for (parent, mut rig, mut player, mut transitions) in &mut rigs {
        let Ok((stride, pivot, swing)) = bodies.get(parent.parent()) else {
            continue;
        };
        let swing = swing.copied().unwrap_or_default();
        let clip_finished = rig.pose.is_some_and(|pose| {
            player
                .animation(clips.nodes.of(pose, rig.number))
                .is_none_or(|active| active.is_finished())
        });
        let current = rig.pose.unwrap_or_default();
        let showing = current.is_cut() && rig.number == swing.number;
        // A swing that's still tying the body up comes before a pivot, which comes before the
        // end of a swing.
        let pivoting = pivot_pose(&rig, pivot, swing.engaged, &config);
        let cut = cut_pose(stride, &swing, showing, &config);
        let next = pivoting.or(cut).unwrap_or_else(|| {
            let pose = next_pose(current, stride, clip_finished, &config, &movement);
            in_stance(pose, swing.engaged, stride.recovering, &config)
        });

        if let Some(grip) = clips.nodes.grip
            && !player.is_playing_animation(grip)
        {
            player.play(grip).repeat();
        }

        let number = match next.is_pivot() {
            true => pivot.number,
            false => swing.number,
        };
        let counted = next.is_cut() || next.is_pivot();
        if rig.pose != Some(next) || (counted && rig.number != number) {
            let graph = graphs.get(&clips.graph);
            let length = |node| graph.and_then(|graph| clip_length(node, graph, &lengths));
            let after_cut = step_after_cut(&rig, next, &swing, &clips.nodes, &config, length);
            let in_step = after_cut
                .or_else(|| step_after_pivot(&rig, next, pivot, &clips.nodes, &config, length));
            let start = in_step
                .or_else(|| carried_step(&rig, next, &player, &clips.nodes, &config, length));
            rig.from_start = start.is_none();
            // A run that takes over in step from a cut or a pivot already matches its last pose, and
            // blending with that frozen pose would only drag the feet.
            let fade = match in_step {
                Some(_) => Duration::ZERO,
                None => {
                    Duration::from_secs_f32(fade_secs(rig.pose, next, swing.follows_on, &config))
                }
            };
            if next.is_pivot() {
                hurry_blends(&mut player, &mut transitions, clips.nodes.grip, fade);
            }
            let node = clips.nodes.of(next, number);
            let active = transitions.play(&mut player, node, fade);
            if let Some(start) = start {
                active.set_seek_time(start);
            }
            if next.loops() {
                active.repeat();
            }
            rig.pose = Some(next);
            rig.number = number;
        }
        if let Some(active) = player.animation_mut(clips.nodes.of(next, rig.number)) {
            active.set_speed(playback_rate(next, stride, &config));
            // A cut doesn't play by itself. It shows wherever the swing has got to.
            if next.is_cut() {
                active.set_seek_time(swing.secs);
            }
            if next.is_pivot() {
                active.set_seek_time(pivot.secs);
            }
        }
    }
}

/// Makes every blend that's still going end within `fade`, from the share of the pose it has now.
/// Otherwise a slow blend, such as leaving combat, would hold back a pivot that starts during it.
fn hurry_blends(
    player: &mut AnimationPlayer,
    transitions: &mut AnimationTransitions,
    grip: Option<AnimationNodeIndex>,
    fade: Duration,
) {
    let mut showing: Vec<_> = player
        .playing_animations()
        .filter(|(node, _)| Some(**node) != grip)
        .map(|(node, active)| (*node, *active))
        .collect();
    showing.sort_by(|(_, one), (_, other)| other.weight().total_cmp(&one.weight()));
    // Each blend takes its share of what the ones above it leave, and the last to play is on top.
    let mut left = 1.0;
    for (_, active) in &mut showing {
        let weight = active.weight();
        active.set_weight((weight / f32::max(left, f32::EPSILON)).min(1.0));
        left -= weight;
    }
    *transitions = AnimationTransitions::new();
    for (node, active) in showing.into_iter().rev() {
        *transitions.play(player, node, fade) = active;
    }
}

/// The cut a body should be showing, if any. It holds for as long as the swing ties the
/// body up. After that, a cut that's already showing plays on to its end, for as long as the
/// body keeps doing what it was: running for a running cut, and standing for a standing one.
fn cut_pose(
    stride: &Stride,
    swing: &Swing,
    showing_it: bool,
    config: &AnimationConfig,
) -> Option<Pose> {
    if swing.number == 0 || !swing.playing {
        return None;
    }
    let clips = config.clips.cuts.get(usize::from(swing.cut))?;
    let (pose, clip) = match swing.running {
        true => (Pose::RunningCut(swing.cut), clips.running),
        false => (Pose::StandingCut(swing.cut), clips.standing),
    };
    clip?;
    let moving = stride.speed >= config.moving_speed;
    let plays_on = showing_it
        && swing.running == moving
        && !(stride.airborne || stride.jumped || stride.rolling);
    (swing.committed || plays_on).then_some(pose)
}

/// A body in combat stands and runs on guard. It only passes through a walk between the two,
/// so it holds the guard run there, unless it's off balance.
fn in_stance(pose: Pose, engaged: bool, recovering: bool, config: &AnimationConfig) -> Pose {
    match pose {
        Pose::Idle if engaged && config.clips.guard.is_some() => Pose::Guard,
        Pose::Run if engaged && config.clips.guard_run.is_some() => Pose::GuardRun,
        Pose::Walk if engaged && !recovering && config.clips.guard_run.is_some() => Pose::GuardRun,
        _ => pose,
    }
}

/// Decides the next pose. A roll beats everything else, and recovery comes next, so that
/// being caught off balance never looks like choosing to sneak. A body that stands still
/// after a roll is already upright, so it idles rather than landing a second time. Jumps play through start,
/// falling, and landing in order. A body that lands on the move goes straight back to its gait, and
/// a body that starts moving cuts its landing short. A body that leaves the ground without having
/// jumped falls straight away.
fn next_pose(
    current: Pose,
    stride: &Stride,
    clip_finished: bool,
    config: &AnimationConfig,
    movement: &MovementConfig,
) -> Pose {
    if stride.rolling {
        return Pose::Roll;
    }
    let on_foot = gait_pose(stride, config, movement);
    let moving = stride.speed >= config.moving_speed;
    if stride.recovering && !stride.airborne {
        return if moving { Pose::Walk } else { Pose::Idle };
    }
    match (current, stride.airborne) {
        (Pose::JumpStart, true) if !clip_finished => Pose::JumpStart,
        (Pose::JumpStart | Pose::Falling, true) => Pose::Falling,
        (_, true) if stride.jumped => Pose::JumpStart,
        (_, true) => Pose::Falling,
        (Pose::JumpStart | Pose::Falling, false) if !moving => Pose::Landing,
        (Pose::Landing, false) if !clip_finished && !moving => Pose::Landing,
        (_, false) => on_foot,
    }
}

/// Picks the pose for a body on its feet from its speed as a share of normal run speed,
/// so that anything that changes a body's speed changes its gait too.
fn gait_pose(stride: &Stride, config: &AnimationConfig, movement: &MovementConfig) -> Pose {
    let moving = stride.speed >= config.moving_speed;
    let share_of_run = stride.speed / movement.run_speed;
    match (stride.sneaking, moving) {
        (true, true) => Pose::Sneak,
        (true, false) => Pose::SneakIdle,
        (false, false) => Pose::Idle,
        (false, true) if share_of_run < config.walk_below => Pose::Walk,
        (false, true) => Pose::Run,
    }
}

fn playback_rate(pose: Pose, stride: &Stride, config: &AnimationConfig) -> f32 {
    if let Some(gait) = pose.gait(config) {
        return gait.rate(stride.speed);
    }
    match pose {
        Pose::Roll if stride.rolling_out => config.rollout_rate,
        Pose::Roll => config.lunge_rate,
        Pose::JumpStart | Pose::Landing => config.jump_rate,
        _ if pose.is_cut() || pose.is_pivot() => 0.0,
        _ => 1.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use bevy::animation::transition::advance_transitions;
    use bevy::ecs::system::RunSystemOnce;

    const MOVEMENT: MovementConfig = MovementConfig {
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
    };

    /// Off the ground after a jump.
    const IN_AIR: Stride = Stride {
        highest: 0.0,
        impact: 0.0,
        since_landing: 0.0,
        speed: 0.0,
        airborne: true,
        jumped: true,
        rolling: false,
        rolling_out: false,
        recovering: false,
        sneaking: false,
    };

    fn config() -> AnimationConfig {
        AnimationConfig {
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
                guard: Some(13),
                guard_run: Some(14),
                pivots: Some(PivotClips {
                    left: 17,
                    right: 18,
                    back_left: 19,
                    back_right: 20,
                    left_end_step: 0.25,
                    right_end_step: 0.75,
                }),
                guard_pivots: Some(PivotClips {
                    left: 21,
                    right: 22,
                    back_left: 23,
                    back_right: 24,
                    left_end_step: 0.25,
                    right_end_step: 0.75,
                }),
                cuts: [(11, 12, 0.5), (15, 16, 0.25)]
                    .map(|(running, standing, running_end_step)| CutClips {
                        running: Some(running),
                        standing: Some(standing),
                        running_end_step,
                    })
                    .to_vec(),
            },
            guard_run_clip: GaitClip {
                speed: 6.0,
                slowest_rate: 0.5,
                fastest_rate: 1.2,
                step_offset: 0.2,
            },
            guard_fade_secs: 0.45,
            chain_fade_secs: 0.03,
            pivot_fade_secs: 0.02,
            sneak_clip: GaitClip {
                speed: 1.0,
                slowest_rate: 0.5,
                fastest_rate: 2.0,
                step_offset: 0.0,
            },
            walk_clip: GaitClip {
                speed: 1.0,
                slowest_rate: 0.5,
                fastest_rate: 2.0,
                step_offset: 0.0,
            },
            run_clip: GaitClip {
                speed: 6.0,
                slowest_rate: 0.5,
                fastest_rate: 1.2,
                step_offset: 0.2,
            },
            walk_below: 0.5,
            jump_rate: 2.0,
            lunge_rate: 2.5,
            rollout_rate: 1.5,
            fade_secs: 0.1,
            stop_fade_secs: 0.4,
            jump_fade_secs: 0.05,
            fall_fade_secs: 0.2,
            moving_speed: 0.3,
            waist: Waist::default(),
            neck: Vec::new(),
            flinch: FlinchConfig {
                soft_speed: 3.0,
                hard_speed: 8.0,
                in_secs: 0.05,
                out_secs: 0.25,
                bends: vec![],
                drops: vec![],
            },
        }
    }

    fn on_ground(speed: f32) -> Stride {
        Stride { speed, ..default() }
    }

    fn rate(pose: Pose, speed: f32) -> f32 {
        playback_rate(pose, &on_ground(speed), &config())
    }

    fn recovering(speed: f32) -> Stride {
        Stride {
            speed,
            recovering: true,
            ..default()
        }
    }

    fn sneaking(speed: f32) -> Stride {
        Stride {
            speed,
            sneaking: true,
            ..default()
        }
    }

    const ROLLING: Stride = Stride {
        highest: 0.0,
        impact: 0.0,
        since_landing: 0.0,
        speed: 7.0,
        airborne: false,
        jumped: false,
        rolling: true,
        rolling_out: false,
        recovering: false,
        sneaking: false,
    };

    fn next(current: Pose, stride: &Stride, clip_finished: bool) -> Pose {
        next_pose(current, stride, clip_finished, &config(), &MOVEMENT)
    }

    /// Gives each gait's clip a length, as loading it would.
    fn load_gaits(app: &mut App) {
        let nodes = app.world().resource::<AvatarClips>().nodes.clone();
        let graph = app.world().resource::<AvatarClips>().graph.clone();
        for (node, seconds) in [(nodes.walk, 1.0), (nodes.run, 0.5), (nodes.sneak, 2.0)]
            .into_iter()
            .chain(nodes.guard_run.map(|node| (node, 0.5)))
        {
            let graphs = app.world().resource::<Assets<AnimationGraph>>();
            let AnimationNodeType::Clip(handle) = &graphs.get(&graph).unwrap()[node].node_type
            else {
                panic!("a gait's node holds a clip");
            };
            let id = handle.id();
            let mut clip = AnimationClip::default();
            clip.set_duration(seconds);
            app.world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .insert(id, clip)
                .expect("the handle is live");
        }
    }

    /// Puts the clip a rig is showing this far through, in seconds, then changes how its
    /// body moves. Returns where the clip for `shown` then starts.
    fn change_gait(app: &mut App, rig: Entity, body: Entity, at: f32, stride: Stride) -> f32 {
        let nodes = app.world().resource::<AvatarClips>().nodes.clone();
        let pose = pose_of(app, rig).unwrap();
        let mut player = app.world_mut().get_mut::<AnimationPlayer>(rig).unwrap();
        player
            .animation_mut(nodes.of(pose, 0))
            .unwrap()
            .set_seek_time(at);
        *app.world_mut().get_mut::<Stride>(body).unwrap() = stride;
        app.world_mut().run_schedule(Update);
        let shown = nodes.of(pose_of(app, rig).unwrap(), 0);
        let player = app.world().get::<AnimationPlayer>(rig).unwrap();
        player.animation(shown).unwrap().seek_time()
    }

    /// Treats every clip as faded in, since nothing here lets time pass.
    fn take_fades_as_done(app: &mut App) {
        app.world_mut().resource_mut::<AnimationConfig>().fade_secs = 0.0;
    }

    fn animation_app() -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<AnimationClip>();
        app.init_asset::<AnimationGraph>();
        app.insert_resource(MOVEMENT);
        app.add_plugins(AnimationPlugin {
            config: config(),
            grip_clip: None,
        });
        app
    }

    /// Runs the real animation systems over a body of two bones, a finger of a holding hand
    /// and its spine. Each pose's clip puts both at one, and the grip puts the finger at two.
    fn gripping_app() -> (App, Entity, Entity) {
        use bevy::animation::{AnimatedBy, AnimationTargetId, animated_field};

        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::animation::AnimationPlugin,
        ));
        app.insert_resource(MOVEMENT);
        app.add_plugins(AnimationPlugin {
            config: config(),
            grip_clip: Some(3),
        });
        let [finger_id, spine_id] =
            ["finger", "spine"].map(|name| AnimationTargetId::from_names([Name::new(name)].iter()));
        let nodes = app.world().resource::<AvatarClips>().nodes.clone();
        let handle = app.world().resource::<AvatarClips>().graph.clone();
        let graph = app.world().resource::<Assets<AnimationGraph>>();
        let graph = graph.get(&handle).unwrap();
        let clip_at = |node| match &graph[node].node_type {
            AnimationNodeType::Clip(clip) => clip.id(),
            _ => panic!("a pose's node holds a clip"),
        };
        let held_at = |targets: &[AnimationTargetId], x: f32| {
            let mut clip = AnimationClip::default();
            for &target in targets {
                clip.add_curve_to_target(
                    target,
                    AnimatableCurve::new(
                        animated_field!(Transform::translation),
                        ConstantCurve::new(Interval::EVERYWHERE, Vec3::X * x),
                    ),
                );
            }
            clip.set_duration(1.0);
            clip
        };
        let idle = (clip_at(nodes.idle), held_at(&[finger_id, spine_id], 1.0));
        let grip = (clip_at(nodes.grip.unwrap()), held_at(&[finger_id], 2.0));
        for (id, clip) in [idle, grip] {
            app.world_mut()
                .resource_mut::<Assets<AnimationClip>>()
                .insert(id, clip)
                .expect("the handle is live");
        }
        app.world_mut()
            .resource_mut::<Assets<AnimationGraph>>()
            .get_mut(&handle)
            .unwrap()
            .add_target_to_mask_group(finger_id, GRIP_GROUP);
        let (_, rig) = spawn_body(&mut app, on_ground(0.0));
        app.world_mut()
            .entity_mut(rig)
            .insert(AnimationGraphHandle(handle));
        let [finger, spine] = [finger_id, spine_id].map(|id| {
            app.world_mut()
                .spawn((id, AnimatedBy(rig), Transform::default()))
                .id()
        });
        (app, finger, spine)
    }

    #[spec]
    fn gripping() {
        given("a body holding something", || {
            let (mut app, finger, spine) = gripping_app();

            when("it stands idle", || {
                for _ in 0..3 {
                    app.update();
                }
                let at = |bone| app.world().get::<Transform>(bone).unwrap().translation.x;

                test(
                    "its fingers take the grip whole, and the rest its pose",
                    || {
                        assert_eq!((at(finger), at(spine)), (2.0, 1.0));
                    },
                );
            });
        });
    }

    fn spawn_rig(app: &mut App, parent: Entity) -> Entity {
        app.world_mut()
            .spawn((
                ChildOf(parent),
                Rig::default(),
                AnimationPlayer::default(),
                AnimationTransitions::new(),
            ))
            .id()
    }

    fn spawn_body(app: &mut App, stride: Stride) -> (Entity, Entity) {
        let body = app.world_mut().spawn(stride).id();
        let rig = spawn_rig(app, body);
        (body, rig)
    }

    fn pose_of(app: &App, rig: Entity) -> Option<Pose> {
        app.world().get::<Rig>(rig).unwrap().pose
    }

    #[spec]
    fn pose_rules() {
        given("a body on the ground", || {
            when("it stands still", || {
                let pose = next(Pose::Idle, &on_ground(0.0), false);

                test("it idles", || {
                    assert_eq!(pose, Pose::Idle);
                });
            });

            when("it moves under half of run speed", || {
                let pose = next(Pose::Idle, &on_ground(2.0), false);

                test("it walks", || {
                    assert_eq!(pose, Pose::Walk);
                });
            });

            when("it moves over half of run speed", || {
                let pose = next(Pose::Walk, &on_ground(3.5), false);

                test("it runs", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("it moves near running speed", || {
                let pose = next(Pose::Idle, &on_ground(6.0), false);

                test("it runs", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("a speed boost takes it far past run speed", || {
                let pose = next(Pose::Run, &on_ground(10.0), false);

                test("it keeps running", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("it jumps", || {
                let pose = next(Pose::Run, &IN_AIR, false);

                test("it starts a jump", || {
                    assert_eq!(pose, Pose::JumpStart);
                });
            });

            when("it leaves the ground without jumping", || {
                let stride = Stride {
                    jumped: false,
                    ..IN_AIR
                };
                let pose = next(Pose::Run, &stride, false);

                test("it falls without taking off", || {
                    assert_eq!(pose, Pose::Falling);
                });
            });
        });

        given("a sneaking body", || {
            when("it stands still", || {
                let pose = next(Pose::Idle, &sneaking(0.0), false);

                test("it crouches in place", || {
                    assert_eq!(pose, Pose::SneakIdle);
                });
            });

            when("it moves", || {
                let pose = next(Pose::SneakIdle, &sneaking(1.5), false);

                test("it sneaks", || {
                    assert_eq!(pose, Pose::Sneak);
                });
            });
        });

        given("a body starting a roll", || {
            when("it was running", || {
                let pose = next(Pose::Run, &ROLLING, false);

                test("it rolls", || {
                    assert_eq!(pose, Pose::Roll);
                });
            });

            when("it was in the middle of landing", || {
                let pose = next(Pose::Landing, &ROLLING, false);

                test("the roll takes over", || {
                    assert_eq!(pose, Pose::Roll);
                });
            });

            when("it was sneaking", || {
                let pose = next(Pose::Sneak, &ROLLING, false);

                test("the roll takes over", || {
                    assert_eq!(pose, Pose::Roll);
                });
            });
        });

        given("a body that has finished rolling", || {
            when("it keeps running", || {
                let pose = next(Pose::Roll, &on_ground(6.0), true);

                test("it runs", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("it was sneaking", || {
                let pose = next(Pose::Roll, &sneaking(0.0), true);

                test("it goes back to crouching", || {
                    assert_eq!(pose, Pose::SneakIdle);
                });
            });
        });

        given("a body recovering from a roll", || {
            when("it keeps moving", || {
                let pose = next(Pose::Roll, &recovering(1.5), false);

                test("it walks", || {
                    assert_eq!(pose, Pose::Walk);
                });
            });

            when("it stands still", || {
                let pose = next(Pose::Roll, &recovering(0.0), false);

                test("it idles rather than landing again", || {
                    assert_eq!(pose, Pose::Idle);
                });
            });

            when("it stands still with sneaking switched on", || {
                let stride = Stride {
                    sneaking: true,
                    ..recovering(0.0)
                };
                let pose = next(Pose::Roll, &stride, false);

                test("it still doesn't crouch", || {
                    assert_eq!(pose, Pose::Idle);
                });
            });

            when("its player has sneaking switched on", || {
                let stride = Stride {
                    sneaking: true,
                    ..recovering(1.5)
                };
                let pose = next(Pose::Roll, &stride, false);

                test("it still looks off balance, not sneaky", || {
                    assert_eq!(pose, Pose::Walk);
                });
            });

            when("it runs off a ledge", || {
                let stride = Stride {
                    airborne: true,
                    ..recovering(1.5)
                };
                let pose = next(Pose::Walk, &stride, false);

                test("it starts to fall", || {
                    assert_eq!(pose, Pose::Falling);
                });
            });
        });

        given("a body whose recovery has just ended", || {
            when("its player has sneaking off", || {
                let pose = next(Pose::Walk, &on_ground(6.0), false);

                test("it runs again", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("its player has sneaking on", || {
                let pose = next(Pose::Walk, &sneaking(1.5), false);

                test("it goes back to sneaking", || {
                    assert_eq!(pose, Pose::Sneak);
                });
            });
        });

        given("a body starting a jump", || {
            when("the clip is still playing", || {
                let pose = next(Pose::JumpStart, &IN_AIR, false);

                test("it stays in the jump start", || {
                    assert_eq!(pose, Pose::JumpStart);
                });
            });

            when("the clip finishes in the air", || {
                let pose = next(Pose::JumpStart, &IN_AIR, true);

                test("it starts falling", || {
                    assert_eq!(pose, Pose::Falling);
                });
            });

            when("it reaches the ground early", || {
                let pose = next(Pose::JumpStart, &on_ground(0.0), false);

                test("it lands", || {
                    assert_eq!(pose, Pose::Landing);
                });
            });
        });

        given("a body falling", || {
            when("it stays in the air", || {
                let pose = next(Pose::Falling, &IN_AIR, false);

                test("it keeps falling", || {
                    assert_eq!(pose, Pose::Falling);
                });
            });

            when("it reaches the ground", || {
                let pose = next(Pose::Falling, &on_ground(0.0), false);

                test("it lands", || {
                    assert_eq!(pose, Pose::Landing);
                });
            });
        });

        given("a body touching down on the move", || {
            when("it was jumping", || {
                let pose = next(Pose::JumpStart, &on_ground(6.0), false);

                test("it goes straight back to running", || {
                    assert_eq!(pose, Pose::Run);
                });
            });

            when("it was falling at a walk", || {
                let pose = next(Pose::Falling, &on_ground(2.0), false);

                test("it goes straight back to walking", || {
                    assert_eq!(pose, Pose::Walk);
                });
            });
        });

        given("a body landing", || {
            when("it stands still with the clip playing", || {
                let pose = next(Pose::Landing, &on_ground(0.0), false);

                test("it finishes landing", || {
                    assert_eq!(pose, Pose::Landing);
                });
            });

            when("the clip finishes", || {
                let pose = next(Pose::Landing, &on_ground(0.0), true);

                test("it goes back to idling", || {
                    assert_eq!(pose, Pose::Idle);
                });
            });

            when("it starts to run", || {
                let pose = next(Pose::Landing, &on_ground(6.0), false);

                test("it cuts the landing short", || {
                    assert_eq!(pose, Pose::Run);
                });
            });
        });
    }

    #[spec]
    fn playback_rates() {
        given("a run clip whose feet travel at 6 units per second", || {
            let config = config();

            when("a body runs at that speed", || {
                let rate = rate(Pose::Run, 6.0);

                test("the clip plays at normal speed", || {
                    assert_eq!(rate, 1.0);
                });
            });

            when("a body runs at half that speed", || {
                let rate = rate(Pose::Run, 3.0);

                test("the clip slows down to match", || {
                    assert_eq!(rate, 0.5);
                });
            });

            when("a body runs far too fast", || {
                let rate = rate(Pose::Run, 60.0);

                test("the clip stops speeding up", || {
                    assert_eq!(rate, config.run_clip.fastest_rate);
                });
            });

            when("a run is barely moving", || {
                let rate = rate(Pose::Run, 1.0);

                test("the clip stops slowing down", || {
                    assert_eq!(rate, config.run_clip.slowest_rate);
                });
            });

            when("a sneaking body is measured", || {
                let rate = rate(Pose::Sneak, 1.5);

                test("it uses its own clip's speed", || {
                    assert_eq!(rate, 1.5);
                });
            });

            when("a walking body is measured", || {
                let rate = rate(Pose::Walk, 1.5);

                test("it uses its own clip's speed", || {
                    assert_eq!(rate, 1.5);
                });
            });

            when("a roll is in its lunge", || {
                let rate = playback_rate(Pose::Roll, &ROLLING, &config);

                test("it uses the lunge rate", || {
                    assert_eq!(rate, config.lunge_rate);
                });
            });

            when("a roll is rolling out", || {
                let stride = Stride {
                    rolling_out: true,
                    ..ROLLING
                };
                let rate = playback_rate(Pose::Roll, &stride, &config);

                test("the animation slows down", || {
                    assert_eq!(rate, config.rollout_rate);
                });
            });

            when("a jump is played", || {
                let rate = rate(Pose::JumpStart, 0.0);

                test("it uses the jump rate", || {
                    assert_eq!(rate, config.jump_rate);
                });
            });

            when("a body stands idle", || {
                let rate = rate(Pose::Idle, 0.0);

                test("the clip plays at normal speed", || {
                    assert_eq!(rate, 1.0);
                });
            });
        });
    }

    fn swing(running: bool, committed: bool) -> Swing {
        Swing {
            number: 1,
            secs: if committed { 0.3 } else { 0.8 },
            running,
            direction: Vec2::NEG_Y,
            committed,
            playing: true,
            ..default()
        }
    }

    fn cut(stride: &Stride, swing: Swing) -> Option<Pose> {
        cut_pose(stride, &swing, true, &config())
    }

    #[spec]
    fn cut_rules() {
        given("a swing still tying a body up", || {
            when("the body was running into it", || {
                test("it shows the running cut, whatever else it's doing", || {
                    assert_eq!(cut(&IN_AIR, swing(true, true)), Some(Pose::RunningCut(0)));
                    assert_eq!(cut(&ROLLING, swing(true, true)), Some(Pose::RunningCut(0)));
                });
            });

            when("the body was standing", || {
                test("it shows the standing cut", || {
                    let pose = cut(&on_ground(0.0), swing(false, true));
                    assert_eq!(pose, Some(Pose::StandingCut(0)));
                });
            });

            when("there's no clip for it", || {
                let mut config = config();
                config.clips.cuts[0].running = None;
                let pose = cut_pose(&on_ground(6.0), &swing(true, true), false, &config);

                test("the body carries on as it was", || {
                    assert_eq!(pose, None);
                });
            });
        });

        given("a swing that has let its body go", || {
            let running = swing(true, false);

            when("the body keeps running", || {
                test("the running cut plays out", || {
                    assert_eq!(cut(&on_ground(6.0), running), Some(Pose::RunningCut(0)));
                });
            });

            when("the body had already blended out of it", || {
                let pose = cut_pose(&on_ground(6.0), &running, false, &config());

                test("it doesn't come back", || {
                    assert_eq!(pose, None);
                });
            });

            when("the body stops, jumps, or rolls", || {
                test("the cut lets go at once", || {
                    assert_eq!(cut(&on_ground(0.0), running), None);
                    assert_eq!(cut(&IN_AIR, running), None);
                    assert_eq!(cut(&ROLLING, running), None);
                });
            });

            when("the standing cut is left alone", || {
                test(
                    "it plays out while the body stands still, and moving lets it go",
                    || {
                        let standing = swing(false, false);
                        let pose = cut(&on_ground(0.0), standing);
                        assert_eq!(pose, Some(Pose::StandingCut(0)));
                        assert_eq!(cut(&on_ground(6.0), standing), None);
                        assert_eq!(cut(&IN_AIR, standing), None);
                        assert_eq!(cut(&ROLLING, standing), None);
                    },
                );
            });

            when("it's the third cut of the chain, which has no clip", || {
                let third = Swing {
                    cut: 2,
                    ..swing(true, true)
                };

                test("the body carries on as it was", || {
                    assert_eq!(cut(&on_ground(6.0), third), None);
                });
            });

            when("it has played out", || {
                let done = Swing {
                    playing: false,
                    ..running
                };

                test("there's no cut", || {
                    assert_eq!(cut(&on_ground(6.0), done), None);
                });
            });
        });
    }

    /// A running body partway through its first pivot, and its rig.
    fn pivoting(engaged: bool) -> (App, Entity, Entity) {
        let mut app = animation_app();
        load_gaits(&mut app);
        let (body, rig) = spawn_body(&mut app, on_ground(6.0));
        let mut pivot = Pivot::default();
        pivot.number = 1;
        pivot.turn = PivotTurn::BackLeft;
        pivot.secs = 0.1;
        pivot.active = true;
        let swing = Swing {
            engaged,
            ..default()
        };
        app.world_mut().entity_mut(body).insert((pivot, swing));
        app.world_mut().run_schedule(Update);
        (app, body, rig)
    }

    #[spec]
    fn showing_pivots() {
        given("a relaxed body that turns right back", || {
            let (mut app, body, rig) = pivoting(false);
            let nodes = app.world().resource::<AvatarClips>().nodes.clone();
            let shown = |app: &App, pose, number| {
                let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                let active = player.animation(nodes.of(pose, number));
                active.map(|active| active.seek_time())
            };
            let pose = Pose::Pivot(PivotTurn::BackLeft);

            when("a frame runs", || {
                test("its clip shows where the pivot has got to", || {
                    assert_eq!(pose_of(&app, rig), Some(pose));
                    assert_eq!(shown(&app, pose, 1), Some(0.1));
                });
            });

            when("it goes into combat partway", || {
                app.world_mut().get_mut::<Swing>(body).unwrap().engaged = true;
                app.world_mut().run_schedule(Update);

                test("it finishes the pivot it began", || {
                    assert_eq!(pose_of(&app, rig), Some(pose));
                });
            });

            when("it turns right back again", || {
                let mut pivot = app.world_mut().get_mut::<Pivot>(body).unwrap();
                pivot.number = 2;
                pivot.secs = 0.02;
                app.world_mut().run_schedule(Update);

                test("the new pivot blends in from the old one", || {
                    assert_eq!(shown(&app, pose, 2), Some(0.02));
                    assert!(shown(&app, pose, 1).is_some());
                });
            });

            when("the pivot has played out", || {
                let mut pivot = app.world_mut().get_mut::<Pivot>(body).unwrap();
                pivot.active = false;
                pivot.finished = true;
                app.world_mut().run_schedule(Update);

                test("the run carries on from where it left the feet", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::Run));
                    let run = nodes.of(Pose::Run, 0);
                    let clips = app.world().resource::<AvatarClips>();
                    let graphs = app.world().resource::<Assets<AnimationGraph>>();
                    let lengths = app.world().resource::<Assets<AnimationClip>>();
                    let length = clip_length(run, graphs.get(&clips.graph).unwrap(), lengths);
                    let step = shown(&app, Pose::Run, 0).unwrap() / length.unwrap();
                    let wanted = (0.25 + config().run_clip.step_offset).rem_euclid(1.0);
                    assert!((step - wanted).abs() < 1e-3, "{step}");
                });
            });
        });

        given("a body in combat that turns right back", || {
            let (mut app, body, rig) = pivoting(true);

            when("a frame runs", || {
                test("it stays on guard", || {
                    let pose = Pose::GuardPivot(PivotTurn::BackLeft);
                    assert_eq!(pose_of(&app, rig), Some(pose));
                });
            });

            when("the pivot has played out", || {
                let mut pivot = app.world_mut().get_mut::<Pivot>(body).unwrap();
                pivot.active = false;
                pivot.finished = true;
                app.world_mut().run_schedule(Update);

                test("it runs on guard", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::GuardRun));
                });
            });
        });
    }

    /// Runs a frame of this length, with its blending.
    fn blend(app: &mut App, millis: u64) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(millis));
        app.world_mut().run_schedule(Update);
        app.world_mut()
            .run_system_once(advance_transitions)
            .unwrap();
    }

    #[spec]
    fn pivoting_while_another_blend_is_going() {
        given("a running body that has only just left combat", || {
            let mut app = animation_app();
            app.init_resource::<Time>();
            load_gaits(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(6.0));
            let engaged = Swing {
                engaged: true,
                ..default()
            };
            app.world_mut().entity_mut(body).insert(engaged);
            blend(&mut app, 10);
            app.world_mut().get_mut::<Swing>(body).unwrap().engaged = false;
            blend(&mut app, 10);
            blend(&mut app, 10);
            let nodes = app.world().resource::<AvatarClips>().nodes.clone();
            let weight = |app: &App, pose| {
                let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                let active = player.animation(nodes.of(pose, 1));
                active.map_or(0.0, |active| active.weight())
            };
            let guard_run = nodes.of(Pose::GuardRun, 0);
            let guard = |app: &App| {
                let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                player.animation(guard_run).unwrap().weight()
            };
            let before = guard(&app);

            when("it pivots", || {
                let mut pivot = app.world_mut().get_mut::<Pivot>(body).unwrap();
                pivot.number = 1;
                pivot.active = true;
                blend(&mut app, 1);
                let after = guard(&app);
                blend(&mut app, 25);

                test("what it was showing doesn't jump", || {
                    assert!(before > 0.5 && before - after < 0.1, "{before} {after}");
                });

                test("the pivot takes over as quickly as ever", || {
                    let shown = weight(&app, Pose::Pivot(PivotTurn::Left));
                    assert!(shown > 0.99, "{shown}");
                });
            });
        });
    }

    #[spec]
    fn driving_rigs() {
        given("a rig on a running body that swings", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(6.0));
            app.world_mut().entity_mut(body).insert(swing(true, true));
            app.world_mut().run_schedule(Update);
            let nodes = app.world().resource::<AvatarClips>().nodes.clone();
            let shown = |app: &App, node| {
                let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                player.animation(node).map(|active| active.seek_time())
            };

            when("a frame runs", || {
                test("the cut shows where the swing has got to", || {
                    let node = nodes.of(Pose::RunningCut(0), 1);
                    assert_eq!(pose_of(&app, rig), Some(Pose::RunningCut(0)));
                    assert_eq!(shown(&app, node), Some(0.3));
                    assert!(!app.world().get::<Rig>(rig).unwrap().can_flinch());
                });
            });

            when("it swings again", || {
                let next = Swing {
                    number: 2,
                    secs: 0.05,
                    ..swing(true, true)
                };
                app.world_mut().entity_mut(body).insert(next);
                app.world_mut().run_schedule(Update);

                test("the new cut blends in from the old one", || {
                    assert_eq!(shown(&app, nodes.of(Pose::RunningCut(0), 2)), Some(0.05));
                    assert!(shown(&app, nodes.of(Pose::RunningCut(0), 1)).is_some());
                });
            });

            when("the cut plays out", || {
                let done = Swing {
                    playing: false,
                    committed: false,
                    secs: 1.0,
                    ..swing(true, true)
                };
                app.world_mut().entity_mut(body).insert(done);
                app.world_mut().run_schedule(Update);
                app.world_mut().run_schedule(PostUpdate);

                test("the run carries on from the cut's last step", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::Run));
                    // The cut ends half a cycle through, and the run is 0.2 ahead.
                    let start = shown(&app, nodes.run).unwrap();
                    assert!((start - 0.7 * 0.5).abs() < 1e-5, "it starts at {start}");
                });

                test("the cut's last frame isn't blended in", || {
                    assert_eq!(shown(&app, nodes.of(Pose::RunningCut(0), 2)), None);
                });
            });
        });

        given("a rig whose second cut has played out in combat", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(6.0));
            let second = Swing {
                cut: 1,
                engaged: true,
                ..swing(true, true)
            };
            app.world_mut().entity_mut(body).insert(second);
            app.world_mut().run_schedule(Update);

            when("the run takes over", || {
                let done = Swing {
                    playing: false,
                    committed: false,
                    ..second
                };
                app.world_mut().entity_mut(body).insert(done);
                app.world_mut().run_schedule(Update);
                let nodes = app.world().resource::<AvatarClips>().nodes.clone();
                let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                let start = player.animation(nodes.guard_run.unwrap());
                let start = start.map(|active| active.seek_time());

                test("it runs on guard from that cut's own last step", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::GuardRun));
                    // The second cut ends a quarter through, and the guard run is 0.2 ahead.
                    let start = start.unwrap();
                    assert!((start - 0.45 * 0.5).abs() < 1e-5, "it starts at {start}");
                });
            });
        });

        given("a rig on a standing body that swings", || {
            let mut app = animation_app();
            let (body, rig) = spawn_body(&mut app, on_ground(0.0));
            app.world_mut().entity_mut(body).insert(swing(false, true));

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);

                test("it shows the standing cut", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::StandingCut(0)));
                });
            });
        });
        given("a new rig on a running body", || {
            let mut app = animation_app();
            let (_, rig) = spawn_body(&mut app, on_ground(6.0));

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);

                test("it starts running", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::Run));
                });

                test("its player is showing the run clip", || {
                    let run = app.world().resource::<AvatarClips>().nodes.run;
                    let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                    assert!(player.is_playing_animation(run));
                });
            });
        });

        given("a rig that has started running", || {
            let mut app = animation_app();
            let (body, rig) = spawn_body(&mut app, on_ground(6.0));
            app.world_mut().run_schedule(Update);

            when("its body stops", || {
                *app.world_mut().get_mut::<Stride>(body).unwrap() = on_ground(0.0);
                app.world_mut().run_schedule(Update);

                test("it changes pose", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::Idle));
                });
            });

            when("its body slows a little", || {
                *app.world_mut().get_mut::<Stride>(body).unwrap() = on_ground(5.0);
                app.world_mut().run_schedule(Update);

                test("its clip slows down to match", || {
                    let run = app.world().resource::<AvatarClips>().nodes.run;
                    let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                    assert_eq!(player.animation(run).unwrap().speed(), 5.0 / 6.0);
                });
            });
        });

        given("a running body that goes into combat", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(6.0));
            app.world_mut().run_schedule(Update);
            let engaged = Swing {
                engaged: true,
                ..default()
            };

            when("a frame runs partway through a stride", || {
                // A share of 0.4 of the run, which the guard run matches step for step.
                app.world_mut().entity_mut(body).insert(engaged);
                let nodes = app.world().resource::<AvatarClips>().nodes.clone();
                app.world_mut()
                    .get_mut::<AnimationPlayer>(rig)
                    .unwrap()
                    .animation_mut(nodes.run)
                    .unwrap()
                    .set_seek_time(0.2);
                app.world_mut().get_mut::<Rig>(rig).unwrap().from_start = false;
                app.world_mut().run_schedule(Update);

                test("it runs on guard with the same step", || {
                    assert_eq!(pose_of(&app, rig), Some(Pose::GuardRun));
                    let player = app.world().get::<AnimationPlayer>(rig).unwrap();
                    let start = player.animation(nodes.guard_run.unwrap()).unwrap();
                    assert!((start.seek_time() - 0.2).abs() < 1e-5);
                });
            });
        });

        given("the stances", || {
            let config = config();

            when("a body in combat would stand or run", || {
                test(
                    "it stands and runs on guard, and does the rest as ever",
                    || {
                        assert_eq!(in_stance(Pose::Idle, true, false, &config), Pose::Guard);
                        assert_eq!(in_stance(Pose::Run, true, false, &config), Pose::GuardRun);
                        assert_eq!(in_stance(Pose::Walk, true, false, &config), Pose::GuardRun);
                        assert_eq!(in_stance(Pose::Walk, true, true, &config), Pose::Walk);
                        for pose in [Pose::Sneak, Pose::SneakIdle, Pose::Roll] {
                            assert_eq!(in_stance(pose, true, false, &config), pose);
                        }
                        assert_eq!(in_stance(Pose::Idle, false, false, &config), Pose::Idle);
                    },
                );
            });

            when("there are no guard clips", || {
                let mut config = config.clone();
                config.clips.guard = None;
                config.clips.guard_run = None;

                test("combat changes nothing", || {
                    assert_eq!(in_stance(Pose::Idle, true, false, &config), Pose::Idle);
                    assert_eq!(in_stance(Pose::Run, true, false, &config), Pose::Run);
                });
            });

            when("it goes into or out of the guard", || {
                let fades = [
                    fade_secs(Some(Pose::Idle), Pose::Guard, false, &config),
                    fade_secs(Some(Pose::GuardRun), Pose::Run, false, &config),
                ];
                let stopping = fade_secs(Some(Pose::GuardRun), Pose::Guard, false, &config);

                test("it takes its time, and stopping on guard is a stop", || {
                    assert_eq!(fades, [0.45, 0.45]);
                    assert_eq!(stopping, 0.4);
                });
            });

            when("one cut leads into the next", || {
                let (first, second) = (Pose::RunningCut(0), Pose::RunningCut(1));
                let fades = [
                    fade_secs(Some(first), second, true, &config),
                    fade_secs(Some(first), second, false, &config),
                    fade_secs(Some(first), Pose::StandingCut(1), true, &config),
                ];

                test(
                    "only one that follows straight on blends very quickly",
                    || {
                        assert_eq!(fades, [0.03, 0.1, 0.1]);
                    },
                );
            });
        });

        given("the ways a pose can change", || {
            let config = config();

            when("a body comes to a stand from a gait", || {
                let fades = [
                    fade_secs(Some(Pose::Walk), Pose::Idle, false, &config),
                    fade_secs(Some(Pose::Sneak), Pose::SneakIdle, false, &config),
                ];

                test("it takes its time", || {
                    assert_eq!(fades, [0.4, 0.4]);
                });
            });

            when("a jump starts", || {
                let fade = fade_secs(Some(Pose::Run), Pose::JumpStart, false, &config);

                test("it blends quickly enough to show the push off", || {
                    assert_eq!(fade, 0.05);
                });
            });

            when("a body falls without having jumped", || {
                let fade = fade_secs(Some(Pose::Run), Pose::Falling, false, &config);

                test("it eases into the fall", || {
                    assert_eq!(fade, 0.2);
                });
            });

            when("anything else changes", || {
                let fades = [
                    fade_secs(Some(Pose::Walk), Pose::Run, false, &config),
                    fade_secs(Some(Pose::Idle), Pose::Walk, false, &config),
                    fade_secs(Some(Pose::Landing), Pose::Idle, false, &config),
                    fade_secs(Some(Pose::JumpStart), Pose::Falling, false, &config),
                ];

                test("it blends as quickly as usual", || {
                    assert_eq!(fades, [0.1; 4]);
                });
            });
        });

        given("a rig that has only just set off walking", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(2.0));
            app.world_mut().run_schedule(Update);

            when("it breaks into a run", || {
                let start = change_gait(&mut app, rig, body, 0.1, on_ground(6.0));

                test("the run still starts at the beginning", || {
                    assert_eq!(start, 0.0);
                });
            });
        });

        given("a walking rig a tenth through its step cycle", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            take_fades_as_done(&mut app);
            let (body, rig) = spawn_body(&mut app, on_ground(2.0));
            app.world_mut().run_schedule(Update);

            when("it breaks into a run", || {
                let start = change_gait(&mut app, rig, body, 0.1, on_ground(6.0));

                test("the run starts that far through, plus its offset", || {
                    assert!((start - 0.3 * 0.5).abs() < 1e-5, "it starts at {start}");
                });
            });

            when("it starts to sneak", || {
                let start = change_gait(&mut app, rig, body, 0.1, sneaking(1.5));

                test("the sneak starts that far through too", || {
                    assert!((start - 0.1 * 2.0).abs() < 1e-5, "it starts at {start}");
                });
            });

            when("it stops", || {
                let start = change_gait(&mut app, rig, body, 0.1, on_ground(0.0));

                test("idle starts at the beginning", || {
                    assert_eq!(start, 0.0);
                });
            });
        });

        given(
            "a running rig just past the start of its step cycle",
            || {
                let mut app = animation_app();
                load_gaits(&mut app);
                take_fades_as_done(&mut app);
                let (body, rig) = spawn_body(&mut app, on_ground(6.0));
                app.world_mut().run_schedule(Update);

                when("it slows to a walk", || {
                    let start = change_gait(&mut app, rig, body, 0.05, on_ground(2.0));

                    test("the walk starts where the run's offset leaves it", || {
                        assert!((start - 0.9).abs() < 1e-5, "it starts at {start}");
                    });
                });
            },
        );

        given("a standing rig, and one that has just landed", || {
            let mut app = animation_app();
            load_gaits(&mut app);
            let (standing, rig) = spawn_body(&mut app, on_ground(0.0));
            let (landed, other) = spawn_body(&mut app, IN_AIR);
            app.world_mut().run_schedule(Update);
            *app.world_mut().get_mut::<Stride>(landed).unwrap() = on_ground(0.0);
            app.world_mut().run_schedule(Update);

            when("each sets off", || {
                let from_standing = change_gait(&mut app, rig, standing, 0.4, on_ground(6.0));
                let from_landing = change_gait(&mut app, other, landed, 0.4, on_ground(6.0));

                test("the run starts at the beginning", || {
                    assert_eq!((from_standing, from_landing), (0.0, 0.0));
                });
            });
        });

        given("a rig with nothing above it that has a stride", || {
            let mut app = animation_app();
            let parent = app.world_mut().spawn_empty().id();
            let rig = spawn_rig(&mut app, parent);

            when("a frame runs", || {
                app.world_mut().run_schedule(Update);

                test("it's left alone", || {
                    assert_eq!(pose_of(&app, rig), None);
                });
            });
        });
    }
}
