//! The authored shape of a zone: its ground and the land players can't enter, read from text.
//! Every stroke and blocked area has a name and a reason, because a zone is a list of decisions
//! that a person can read and change. See docs/zone-pipeline.md.

use crate::{Block, Solid, terrain};
use bevy::math::ops;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::HashSet;
use std::fmt;

/// A position on the XZ plane, in meters.
pub(crate) type Point = (f32, f32);

pub(crate) fn point(at: Point) -> Vec2 {
    Vec2::new(at.0, at.1)
}

/// The shape of one zone. Parse it with [`ZoneShape::parse`], which rejects anything that has no
/// reason to be there.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneShape {
    pub name: String,
    /// Everything random about the zone's ground comes from this.
    pub seed: u32,
    /// How high the ground is before any stroke changes it.
    pub base_height: f32,
    /// Small rises and falls added over everything, so that nothing looks machined.
    pub detail: Detail,
    /// Applied in order, so that a later stroke can change what an earlier one made.
    pub strokes: Vec<Stroke>,
    pub blocked: Vec<BlockedLand>,
    /// The sights that draw a player, as plain grey shapes until they have art.
    #[serde(default)]
    pub landmarks: Vec<Landmark>,
    /// Where a player stops and looks: arrivals, junctions, and lookouts.
    #[serde(default)]
    pub places: Vec<Place>,
    /// What a player finds by exploring, as plain grey blocks until they have art.
    #[serde(default)]
    pub sites: Vec<Site>,
    /// The ways through the zone, which walk times are measured along.
    #[serde(default)]
    pub routes: Vec<Route>,
    /// Where posts stand for players to try their swings on.
    #[serde(default)]
    pub practice_posts: Vec<Point>,
}

/// How thick a practice post is, which is all of it that's solid.
pub const PRACTICE_POST_RADIUS: f32 = 0.18;

/// A sight players steer by. It's solid, and it stands on the ground wherever it's put.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Landmark {
    pub name: String,
    /// What this lures a player towards, or rewards them with.
    pub why: String,
    pub at: Point,
    /// How far it rises above the ground it stands on.
    pub height: f32,
    /// How wide it is at the ground.
    pub width: f32,
    /// Whether this is a hill already in the ground, with no shape of its own. Its position is
    /// the summit, and its height is how far that rises above the land around it.
    #[serde(default)]
    pub natural: bool,
    /// The glTF file to draw here, relative to the asset folder. With none, it's a grey cone.
    #[serde(default)]
    pub model: Option<String>,
    /// How far it's turned around the vertical, in radians.
    #[serde(default)]
    pub turn: f32,
    /// How wide its foot is, which is all that stops a player, or nothing if that's its full width.
    #[serde(default)]
    pub foot: Option<f32>,
}

/// A named spot in the zone.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub name: String,
    /// Why a player would be here.
    pub why: String,
    pub at: Point,
}

/// Something a player finds by exploring. Rewards and spawns never go here, because clients read
/// this and the repository is public.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub name: String,
    /// What lures a player here, and the story it shows.
    pub why: String,
    pub kind: SiteKind,
    /// The middle of it, which is what a player walks towards.
    pub at: Point,
    /// Where a player first sees it, which is where its lure is judged from.
    pub seen_from: Point,
    pub parts: Vec<SitePart>,
}

/// How much a site asks of a player. See "How much a zone holds" in docs/world/bible.md.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
pub enum SiteKind {
    /// A place worth stopping at.
    Site,
    /// A small scene that a player reads in passing, with no text.
    Vignette,
    /// A sign or a mark that only points at somewhere else.
    Waymark,
}

/// One grey block of a site, standing on the ground wherever it's put.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SitePart {
    /// What this block stands in for. A block nobody can name is rejected.
    pub what: String,
    pub at: Point,
    pub width: f32,
    pub depth: f32,
    /// How far it rises above the ground it stands on.
    pub height: f32,
    /// How far it's turned around the vertical, in radians.
    #[serde(default)]
    pub turn: f32,
    /// Whether a player walks over this, as with turned earth. Anything else is solid. A walkable part
    /// can still have solid stems.
    #[serde(default)]
    pub walkable: bool,
    /// How far a shrub's woody stems reach from its middle, at the model's own size. They're solid as
    /// one circle that turns nothing else solid, so the leaves past them brush by.
    #[serde(default)]
    pub stem_radius: Option<f32>,
    /// The glTF file to draw here, relative to the asset folder. Its front faces along +Z before it's
    /// turned. With none, it's a grey block.
    #[serde(default)]
    pub model: Option<String>,
    /// How much bigger than its file the model is drawn.
    #[serde(default = "unscaled")]
    pub scale: f32,
    /// What stops a player here and what they stand on, for a shape that circles can't follow.
    /// When there's any, it replaces the footprint as what's solid.
    #[serde(default)]
    pub boxes: Vec<PartBox>,
}

fn unscaled() -> f32 {
    1.0
}

/// A shape in a part's model: `at` and `size` are meters along the model's own X and Z, and heights are
/// above the ground at the middle of the part. All of it turns and scales with the part. Walls and
/// steps are for walking. The rest only stop the camera.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum PartBox {
    /// Pushes a player out, however high it looks. It blocks the camera up to `height`, and with
    /// none it doesn't block it.
    Wall {
        at: Point,
        size: (f32, f32),
        #[serde(default)]
        height: Option<f32>,
    },
    /// Is walked up onto. Its flat top is `height` above the ground at the middle of the part.
    Step {
        at: Point,
        size: (f32, f32),
        height: f32,
    },
    /// Low wood that's walked over or jumped onto, such as a brush pile. Its top is `top` above the
    /// ground at the middle of the part. It doesn't block the camera.
    Low {
        at: Point,
        size: (f32, f32),
        top: f32,
    },
    /// A [`PartBox::Low`] that's round, such as a stump or a barrel.
    LowRound { at: Point, radius: f32, top: f32 },
    /// A box in the air or on the ground, such as a chimney.
    Mass {
        at: Point,
        size: (f32, f32),
        from: f32,
        height: f32,
    },
    /// An upright round post in the air or on the ground, such as a great tree's trunk.
    Round {
        at: Point,
        radius: f32,
        from: f32,
        height: f32,
    },
    /// A roof with its ridge along X. The ridge is `ridge.0` high at the -X end and `ridge.1` at the
    /// +X end. It falls `drop` to the eaves on each side, and the eaves are `lip` thick. `hips` cuts
    /// the ends back: how high the roof is at the -X and +X ends, and how far in they meet the ridge.
    /// With a `shell`, the roof is only that thick, with open air under it, as where it overhangs an
    /// end wall.
    Gable {
        at: Point,
        size: (f32, f32),
        ridge: (f32, f32),
        drop: f32,
        lip: f32,
        #[serde(default)]
        hips: Option<(f32, f32, f32)>,
        #[serde(default)]
        shell: Option<f32>,
    },
    /// A roof with one slope, `thickness` thick, its top `top.0` high at the -X edge and `top.1` at
    /// the +X edge.
    Shed {
        at: Point,
        size: (f32, f32),
        top: (f32, f32),
        thickness: f32,
    },
}

impl PartBox {
    fn outline(&self) -> (Point, (f32, f32)) {
        match *self {
            Self::Round { at, radius, .. } | Self::LowRound { at, radius, .. } => {
                (at, (radius * 2.0, radius * 2.0))
            }
            Self::Wall { at, size, .. }
            | Self::Step { at, size, .. }
            | Self::Low { at, size, .. }
            | Self::Mass { at, size, .. }
            | Self::Gable { at, size, .. }
            | Self::Shed { at, size, .. } => (at, size),
        }
    }
}

/// A way through the zone, from one named place or landmark to another.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Route {
    pub name: String,
    /// Why a player would walk this way.
    pub why: String,
    /// The places and landmarks it passes, in order.
    pub stops: Vec<String>,
}

/// Fine roughness on top of the strokes.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    /// How far the ground rises and falls.
    pub height: f32,
    /// The usual distance between neighboring rises.
    pub spacing: f32,
}

/// One named change to the ground, along a line.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stroke {
    pub name: String,
    /// Why the land does this here. A stroke with no reason is rejected.
    pub why: String,
    pub action: StrokeAction,
    /// The middle of the stroke. One point makes a hill or a hollow.
    pub line: Vec<Point>,
    /// How far from the line the stroke keeps its full effect.
    pub flat: f32,
    /// How far past that the stroke takes to fade out.
    pub falloff: f32,
}

/// What a stroke does to the ground.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub enum StrokeAction {
    /// Adds this height. A negative height cuts down.
    Raise(f32),
    /// Blends the ground to exactly this height, for towns and roads.
    Level(f32),
}

/// An area players can't enter, however gentle its ground looks.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BlockedLand {
    pub name: String,
    /// What stops a player here, as they'd see it. An area with no reason is rejected.
    pub why: String,
    /// The edge of the area. The last point joins back to the first.
    pub outline: Vec<Point>,
}

/// Why a zone's shape can't be used.
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeError {
    /// The text isn't a shape at all.
    Unreadable(String),
    /// The text is readable, and these are all the problems with it.
    Invalid(Vec<String>),
}

impl fmt::Display for ShapeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreadable(reason) => write!(formatter, "unreadable zone shape: {reason}"),
            Self::Invalid(problems) => {
                write!(formatter, "invalid zone shape: {}", problems.join("; "))
            }
        }
    }
}

impl std::error::Error for ShapeError {}

impl ZoneShape {
    /// Reads a shape from text, and reports every problem with it at once.
    pub fn parse(text: &str) -> Result<Self, ShapeError> {
        let shape: Self =
            ron::from_str(text).map_err(|error| ShapeError::Unreadable(error.to_string()))?;
        let problems = shape.problems();
        if problems.is_empty() {
            Ok(shape)
        } else {
            Err(ShapeError::Invalid(problems))
        }
    }

    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.name.trim().is_empty() {
            problems.push("the zone has no name".to_string());
        }
        if self.detail.spacing <= 0.0 {
            problems.push("detail spacing must be above zero".to_string());
        }

        let mut names = HashSet::new();
        let reasons = self
            .strokes
            .iter()
            .map(|stroke| (&stroke.name, &stroke.why))
            .chain(self.blocked.iter().map(|land| (&land.name, &land.why)))
            .chain(self.landmarks.iter().map(|sight| (&sight.name, &sight.why)))
            .chain(self.places.iter().map(|place| (&place.name, &place.why)))
            .chain(self.sites.iter().map(|site| (&site.name, &site.why)))
            .chain(self.routes.iter().map(|route| (&route.name, &route.why)));
        for (name, why) in reasons {
            if name.trim().is_empty() {
                problems.push("something has no name".to_string());
            } else if !names.insert(name.as_str()) {
                problems.push(format!("{name}: the name is used twice"));
            }
            if why.trim().is_empty() {
                problems.push(format!("{name}: no reason given"));
            }
        }

        for stroke in &self.strokes {
            if stroke.line.is_empty() {
                problems.push(format!("{}: the line has no points", stroke.name));
            }
            if stroke.flat < 0.0 {
                problems.push(format!("{}: flat can't be negative", stroke.name));
            }
            if stroke.falloff <= 0.0 {
                problems.push(format!("{}: falloff must be above zero", stroke.name));
            }
        }
        for land in &self.blocked {
            if land.outline.len() < 3 {
                problems.push(format!("{}: an outline needs three points", land.name));
            }
        }
        for sight in &self.landmarks {
            if sight.height <= 0.0 || sight.width <= 0.0 {
                problems.push(format!("{}: a landmark needs a size", sight.name));
            }
        }
        for site in &self.sites {
            if site.parts.is_empty() {
                problems.push(format!("{}: a site needs a part", site.name));
            }
            for part in &site.parts {
                if part.what.trim().is_empty() {
                    problems.push(format!("{}: a part doesn't say what it is", site.name));
                }
                if part.width <= 0.0 || part.depth <= 0.0 || part.height <= 0.0 {
                    problems.push(format!("{}: a part needs a size", site.name));
                }
                if part.stem_radius.is_some_and(|radius| radius <= 0.0) {
                    problems.push(format!("{}: stems need a radius above zero", site.name));
                }
                let empty = |solid: &PartBox| {
                    let (_, size) = solid.outline();
                    let flat = match *solid {
                        PartBox::Step { height, .. } => height <= 0.0,
                        PartBox::Low { top, .. } | PartBox::LowRound { top, .. } => top <= 0.0,
                        PartBox::Wall { height, .. } => height.is_some_and(|height| height <= 0.0),
                        PartBox::Mass { from, height, .. }
                        | PartBox::Round { from, height, .. } => height <= from,
                        PartBox::Gable {
                            drop,
                            lip,
                            hips,
                            shell,
                            ..
                        } => {
                            drop <= 0.0
                                || lip <= 0.0
                                || hips.is_some_and(|(_, _, run)| run <= 0.0)
                                || shell.is_some_and(|shell| shell <= 0.0)
                        }
                        PartBox::Shed { thickness, .. } => thickness <= 0.0,
                    };
                    size.0 <= 0.0 || size.1 <= 0.0 || flat
                };
                if part.boxes.iter().any(empty) {
                    problems.push(format!("{}: a box needs a size", site.name));
                }
            }
        }
        for route in &self.routes {
            if route.stops.len() < 2 {
                problems.push(format!("{}: a route needs two stops", route.name));
            }
            for stop in &route.stops {
                if self.position_of(stop).is_none() {
                    problems.push(format!("{}: no place called {stop}", route.name));
                }
            }
        }
        problems
    }

    /// Where a named place or landmark is.
    pub fn position_of(&self, name: &str) -> Option<Vec2> {
        let place = self.places.iter().find(|place| place.name == name);
        let sight = self.landmarks.iter().find(|sight| sight.name == name);
        place
            .map(|place| place.at)
            .or(sight.map(|sight| sight.at))
            .map(point)
    }

    /// The straight legs of every route, from stop to stop.
    pub fn route_legs(&self) -> Vec<(Vec2, Vec2)> {
        self.routes
            .iter()
            .flat_map(|route| route.stops.windows(2))
            .filter_map(|pair| Some((self.position_of(&pair[0])?, self.position_of(&pair[1])?)))
            .collect()
    }

    /// Which way a new player faces: along the first route leaving the zone's first place.
    pub fn start_yaw(&self) -> f32 {
        let Some(first) = self.places.first() else {
            return 0.0;
        };
        let next = self.routes.iter().find_map(|route| {
            let here = route.stops.iter().position(|stop| *stop == first.name)?;
            route.stops.get(here + 1)
        });
        next.and_then(|stop| self.position_of(stop))
            .map_or(0.0, |to| yaw_towards(point(first.at), to))
    }

    /// The middle and width of the smallest square holding everything authored in the zone.
    pub fn extent(&self) -> (Vec2, f32) {
        let points = self
            .strokes
            .iter()
            .flat_map(|stroke| &stroke.line)
            .chain(self.blocked.iter().flat_map(|land| &land.outline))
            .chain(self.landmarks.iter().map(|sight| &sight.at))
            .chain(self.places.iter().map(|place| &place.at))
            .chain(self.sites.iter().map(|site| &site.at))
            .map(|&at| point(at));
        let (low, high) = points.fold(
            (Vec2::splat(f32::MAX), Vec2::splat(f32::MIN)),
            |(low, high), at| (low.min(at), high.max(at)),
        );
        if low.x > high.x {
            return (Vec2::ZERO, 0.0);
        }
        ((low + high) * 0.5, (high - low).max_element())
    }

    /// How high the ground is at a point.
    pub fn height(&self, at: Vec2) -> f32 {
        let shaped = self
            .strokes
            .iter()
            .fold(self.base_height, |ground, stroke| stroke.apply(ground, at));
        let at = at / self.detail.spacing;
        shaped + (terrain::noise(self.seed, at) * 2.0 - 1.0) * self.detail.height
    }

    /// Whether a point is on land players can't enter.
    pub fn is_blocked(&self, at: Vec2) -> bool {
        self.blocked.iter().any(|land| land.contains(at))
    }

    /// Moves a circle off any blocked land, and returns its new center.
    pub fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        self.blocked
            .iter()
            .fold(at, |at, land| land.push_out(at, radius))
    }
}

impl Site {
    /// How far its tallest part rises above the ground.
    pub fn height(&self) -> f32 {
        self.parts
            .iter()
            .map(|part| part.height)
            .fold(0.0, f32::max)
    }

    /// How wide a circle around its middle holds all of it.
    pub fn width(&self) -> f32 {
        let middle = point(self.at);
        let reach = |circle: Solid| middle.distance(circle.center) + circle.radius;
        let parts = self.parts.iter().flat_map(SitePart::footprint);
        parts.map(reach).fold(0.0, f32::max) * 2.0
    }
}

impl SitePart {
    /// Where one of its boxes stands in the world.
    fn block(&self, solid: &PartBox) -> Block {
        let (middle, size) = solid.outline();
        let (sin, cos) = ops::sin_cos(self.turn);
        let middle = point(middle) * self.scale;
        let turned = Vec2::new(cos, -sin) * middle.x + Vec2::new(sin, cos) * middle.y;
        Block::new(point(self.at) + turned, point(size) * self.scale, self.turn)
    }

    /// Every box it has for walking, walls and steps alike.
    pub fn blocks(&self) -> impl Iterator<Item = Block> {
        let walked = self.boxes.iter();
        let walked =
            walked.filter(|solid| matches!(solid, PartBox::Wall { .. } | PartBox::Step { .. }));
        walked.map(|solid| self.block(solid))
    }

    /// Its boxes that push players out.
    pub fn walls(&self) -> impl Iterator<Item = Block> {
        let walls = self.boxes.iter();
        let walls = walls.filter(|solid| matches!(solid, PartBox::Wall { .. }));
        walls.map(|solid| self.block(solid))
    }

    /// Its boxes that players stand on, each with how high its top is above the part's ground.
    pub fn steps(&self) -> impl Iterator<Item = (Block, f32)> {
        self.boxes.iter().filter_map(|solid| match *solid {
            PartBox::Step { height, .. } => Some((self.block(solid), height * self.scale)),
            _ => None,
        })
    }

    /// Its low boxes, each with how high its top is above the part's ground.
    pub fn lows(&self) -> impl Iterator<Item = (Block, f32)> {
        self.boxes.iter().filter_map(|solid| match *solid {
            PartBox::Low { top, .. } => Some((self.block(solid), top * self.scale)),
            _ => None,
        })
    }

    /// Its low rounds, each with how high its top is above the part's ground.
    pub fn rounds(&self) -> impl Iterator<Item = (Solid, f32)> {
        self.boxes.iter().filter_map(|solid| match *solid {
            PartBox::LowRound { radius, top, .. } => Some((
                Solid {
                    center: self.block(solid).center,
                    radius: radius * self.scale,
                },
                top * self.scale,
            )),
            _ => None,
        })
    }

    /// Whether its boxes say what's solid on the ground, in place of its footprint.
    pub(crate) fn shapes_its_own_ground(&self) -> bool {
        self.blocks().next().is_some()
            || self.lows().next().is_some()
            || self.rounds().next().is_some()
    }

    /// Whether a point is under it, or under one of its boxes.
    pub fn covers(&self, at: Vec2) -> bool {
        let (sin, cos) = ops::sin_cos(self.turn);
        let offset = at - point(self.at);
        let across = offset.dot(Vec2::new(cos, -sin)).abs();
        let along = offset.dot(Vec2::new(sin, cos)).abs();
        (across <= self.width * 0.5 && along <= self.depth * 0.5)
            || self.blocks().any(|block| block.contains(at))
    }

    /// The circle round its woody stems, if it has any.
    pub fn stems(&self) -> Option<Solid> {
        self.stem_radius.map(|radius| Solid {
            center: point(self.at),
            radius: radius * self.scale,
        })
    }

    /// The circles that cover its ground: one, or a row along its longer side.
    pub fn footprint(&self) -> Vec<Solid> {
        let (sin, cos) = ops::sin_cos(self.turn);
        let (long, short, along) = if self.width >= self.depth {
            (self.width, self.depth, Vec2::new(cos, -sin))
        } else {
            (self.depth, self.width, Vec2::new(sin, cos))
        };
        let count = (long / short).ceil() as u32;
        let span = long - short;
        let step = span / count.saturating_sub(1).max(1) as f32;
        (0..count)
            .map(|index| Solid {
                center: point(self.at) + along * (index as f32 * step - span * 0.5),
                radius: short * 0.5,
            })
            .collect()
    }
}

impl Stroke {
    fn apply(&self, ground: f32, at: Vec2) -> f32 {
        let past_flat = (self.distance(at) - self.flat) / self.falloff;
        let strength = 1.0 - terrain::smooth(past_flat.clamp(0.0, 1.0));
        match self.action {
            StrokeAction::Raise(height) => ground + height * strength,
            StrokeAction::Level(height) => ground + (height - ground) * strength,
        }
    }

    fn distance(&self, at: Vec2) -> f32 {
        match self.line.as_slice() {
            [only] => at.distance(point(*only)),
            line => line
                .windows(2)
                .map(|pair| at.distance(nearest_on(point(pair[0]), point(pair[1]), at)))
                .fold(f32::MAX, f32::min),
        }
    }
}

impl BlockedLand {
    fn edges(&self) -> impl Iterator<Item = (Vec2, Vec2)> {
        outline_edges(&self.outline)
    }

    fn contains(&self, at: Vec2) -> bool {
        inside_outline(&self.outline, at)
    }

    fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        let Some((nearest, along)) = self
            .edges()
            .map(|(from, to)| (nearest_on(from, to, at), to - from))
            .min_by(|a, b| {
                a.0.distance_squared(at)
                    .total_cmp(&b.0.distance_squared(at))
            })
        else {
            return at;
        };
        let inside = self.contains(at);
        if !inside && at.distance_squared(nearest) >= radius * radius {
            return at;
        }
        let away = if inside { nearest - at } else { at - nearest };
        let away = away
            .try_normalize()
            .unwrap_or_else(|| self.outward(nearest, along, radius));
        nearest + away * radius
    }

    /// Which way is out from a point exactly on the edge, where the body's position gives no
    /// direction of its own.
    fn outward(&self, on_edge: Vec2, along: Vec2, step: f32) -> Vec2 {
        let across = along.perp().try_normalize().unwrap_or(Vec2::X);
        if self.contains(on_edge + across * step) {
            -across
        } else {
            across
        }
    }
}

/// Each side of an outline. The last point joins back to the first.
pub(crate) fn outline_edges(outline: &[Point]) -> impl Iterator<Item = (Vec2, Vec2)> {
    let next = outline.iter().cycle().skip(1);
    outline
        .iter()
        .zip(next)
        .map(|(&from, &to)| (point(from), point(to)))
}

/// Whether a point is inside an outline.
pub(crate) fn inside_outline(outline: &[Point], at: Vec2) -> bool {
    outline_edges(outline)
        .filter(|(from, to)| {
            (from.y > at.y) != (to.y > at.y)
                && at.x < from.x + (at.y - from.y) / (to.y - from.y) * (to.x - from.x)
        })
        .count()
        % 2
        == 1
}

/// The yaw that faces from one point towards another. A yaw of zero faces north, which is -Z.
pub fn yaw_towards(from: Vec2, to: Vec2) -> f32 {
    let along = to - from;
    ops::atan2(-along.x, -along.y)
}

/// The point on a line segment nearest to another point.
pub(crate) fn nearest_on(from: Vec2, to: Vec2, at: Vec2) -> Vec2 {
    let along = to - from;
    let length_squared = along.length_squared();
    if length_squared == 0.0 {
        return from;
    }
    from + along * ((at - from).dot(along) / length_squared).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [
                Stroke(
                    name: "the long ridge",
                    why: "It hides the far valley",
                    action: Raise(100.0),
                    line: [(0.0, 0.0), (100.0, 0.0)],
                    flat: 5.0,
                    falloff: 20.0,
                ),
                Stroke(
                    name: "the town green",
                    why: "People built where it was level",
                    action: Level(30.0),
                    line: [(50.0, 0.0)],
                    flat: 8.0,
                    falloff: 4.0,
                ),
                Stroke(
                    name: "the hollow",
                    why: "Water gathers here",
                    action: Raise(-5.0),
                    line: [(0.0, 500.0)],
                    flat: 0.0,
                    falloff: 10.0,
                ),
            ],
            blocked: [
                BlockedLand(
                    name: "the crag",
                    why: "A sheer rock wall",
                    outline: [(200.0, 0.0), (300.0, 0.0), (300.0, 100.0), (200.0, 100.0)],
                ),
            ],
        )
    "#;

    fn shape() -> ZoneShape {
        ZoneShape::parse(SHAPE).unwrap()
    }

    fn problems(text: &str) -> Vec<String> {
        match ZoneShape::parse(text) {
            Err(ShapeError::Invalid(problems)) => problems,
            other => panic!("expected problems, got {other:?}"),
        }
    }

    #[spec]
    fn reading_a_shape() {
        given("a shape that breaks several rules", || {
            let text = SHAPE
                .replace("It hides the far valley", " ")
                .replace("the town green", "the long ridge")
                .replace("falloff: 4.0", "falloff: 0.0")
                .replace("flat: 8.0", "flat: -1.0")
                .replace("line: [(0.0, 500.0)]", "line: []")
                .replace("name: \"test vale\"", "name: \"\"")
                .replace("spacing: 10.0", "spacing: 0.0")
                .replace("name: \"the crag\"", "name: \"\"")
                .replace(
                    "[(200.0, 0.0), (300.0, 0.0), (300.0, 100.0), (200.0, 100.0)]",
                    "[(200.0, 0.0)]",
                );

            when("it's read", || {
                let found = problems(&text).join("\n");

                test("a missing reason is reported", || {
                    assert!(found.contains("the long ridge: no reason given"), "{found}");
                });

                test("a repeated name is reported", || {
                    assert!(found.contains("used twice"), "{found}");
                });

                test("every other problem is reported with it", || {
                    for problem in [
                        "the zone has no name",
                        "detail spacing",
                        "something has no name",
                        "flat can't be negative",
                        "falloff must be above zero",
                        "the line has no points",
                        "an outline needs three points",
                    ] {
                        assert!(found.contains(problem), "{problem} in {found}");
                    }
                });
            });
        });

        given("the sample zone that the tools are tried on", || {
            let text = include_str!("../assets/zones/sample.ron");

            when("it's read", || {
                let shape = ZoneShape::parse(text);

                test("it's valid", || {
                    assert!(shape.is_ok(), "{shape:?}");
                });
            });
        });

        given("text with a misspelled field", || {
            let text = SHAPE.replace("base_height", "base_hieght");

            when("it's read", || {
                let error = ZoneShape::parse(&text).unwrap_err();

                test("it's refused, and the message says why", || {
                    assert!(matches!(error, ShapeError::Unreadable(_)));
                    assert!(error.to_string().contains("base_hieght"), "{error}");
                });
            });
        });

        given("a list of problems", || {
            let error = ShapeError::Invalid(vec!["one".into(), "two".into()]);

            when("it's shown", || {
                let shown = error.to_string();

                test("it lists them all", || {
                    assert_eq!(shown, "invalid zone shape: one; two");
                });
            });
        });
    }

    #[spec]
    fn sights_and_routes() {
        given("a shape with a landmark, a place, and a route", || {
            let tail = r#"
                landmarks: [
                    Landmark(name: "the oak", why: "Draws the eye", at: (10.0, 20.0),
                        height: 120.0, width: 40.0),
                ],
                places: [Place(name: "the gate", why: "The arrival", at: (-400.0, 0.0))],
                routes: [
                    Route(name: "the road", why: "The way in",
                        stops: ["the gate", "the oak"]),
                ],
            )"#;
            let text = format!("{}{tail}", SHAPE.trim_end().trim_end_matches(')'));

            when("it's read", || {
                let shape = ZoneShape::parse(&text).unwrap();

                test("places and landmarks can both be found by name", || {
                    assert_eq!(shape.position_of("the gate"), Some(Vec2::new(-400.0, 0.0)));
                    assert_eq!(shape.position_of("the oak"), Some(Vec2::new(10.0, 20.0)));
                    assert_eq!(shape.position_of("the sea"), None);
                });

                test("its extent holds everything authored", || {
                    let (middle, width) = shape.extent();
                    assert_eq!(middle, Vec2::new(-50.0, 250.0));
                    assert_eq!(width, 700.0);
                });

                test("the route's legs run from stop to stop", || {
                    let leg = (Vec2::new(-400.0, 0.0), Vec2::new(10.0, 20.0));
                    assert_eq!(shape.route_legs(), vec![leg]);
                });

                test("a new player faces along the route", || {
                    let (from, to) = (Vec2::new(-400.0, 0.0), Vec2::new(10.0, 20.0));
                    assert_eq!(shape.start_yaw(), yaw_towards(from, to));
                });
            });

            when("the route doesn't leave the first place", || {
                let turned = text.replace(
                    "stops: [\"the gate\", \"the oak\"]",
                    "stops: [\"the oak\", \"the gate\"]",
                );
                let shape = ZoneShape::parse(&turned).unwrap();

                test("a new player faces north", || {
                    assert_eq!(shape.start_yaw(), 0.0);
                });
            });

            when("a route names a place that doesn't exist", || {
                let found = problems(&text.replace("\"the oak\"]", "\"the sea\"]")).join("\n");

                test("it's reported", || {
                    assert!(found.contains("no place called the sea"), "{found}");
                });
            });

            when("a route has one stop", || {
                let broken = text.replace(
                    "stops: [\"the gate\", \"the oak\"]",
                    "stops: [\"the gate\"]",
                );
                let found = problems(&broken).join("\n");

                test("it's reported", || {
                    assert!(found.contains("needs two stops"), "{found}");
                });
            });

            when("a landmark has no size", || {
                let found = problems(&text.replace("height: 120.0", "height: 0.0")).join("\n");

                test("it's reported", || {
                    assert!(found.contains("needs a size"), "{found}");
                });
            });
        });

        given("a shape with a site", || {
            let tail = r#"
                sites: [
                    Site(name: "the pen", why: "It shows the sow broke out", kind: Site,
                        at: (600.0, 0.0), seen_from: (500.0, 0.0),
                        parts: [
                            SitePart(what: "the fence", at: (610.0, 0.0),
                                width: 8.0, depth: 2.0, height: 1.0),
                            SitePart(what: "the post", at: (600.0, 0.0),
                                width: 1.0, depth: 1.0, height: 3.0),
                        ]),
                ],
            )"#;
            let text = format!("{}{tail}", SHAPE.trim_end().trim_end_matches(')'));

            when("it's read", || {
                let shape = ZoneShape::parse(&text).unwrap();
                let site = &shape.sites[0];

                test("its height is its tallest part", || {
                    assert_eq!(site.height(), 3.0);
                });

                test("its width reaches its farthest part", || {
                    assert_eq!(site.width(), 28.0);
                });

                test("its extent counts it", || {
                    let (middle, width) = shape.extent();
                    assert_eq!(width, 600.0);
                    assert_eq!(middle.x, 300.0);
                });
            });

            when("a part doesn't say what it is", || {
                let found = problems(&text.replace("the fence", " ")).join("\n");

                test("it's reported", || {
                    assert!(found.contains("doesn't say what it is"), "{found}");
                });
            });

            when("a part has no size", || {
                let found = problems(&text.replace("depth: 2.0", "depth: 0.0")).join("\n");

                test("it's reported", || {
                    assert!(found.contains("a part needs a size"), "{found}");
                });
            });

            when("it has no reason", || {
                let found = problems(&text.replace("It shows the sow broke out", "")).join("\n");

                test("it's reported", || {
                    assert!(found.contains("the pen: no reason given"), "{found}");
                });
            });
        });

        given("a site with no parts", || {
            let tail = r#"
                sites: [
                    Site(name: "the pen", why: "It shows the sow broke out", kind: Vignette,
                        at: (0.0, 0.0), seen_from: (10.0, 0.0), parts: []),
                ],
            )"#;
            let text = format!("{}{tail}", SHAPE.trim_end().trim_end_matches(')'));

            when("it's read", || {
                let found = problems(&text).join("\n");

                test("it's reported", || {
                    assert!(found.contains("a site needs a part"), "{found}");
                });
            });
        });

        given("a long, thin part", || {
            let mut part = SitePart {
                what: "the rail".into(),
                at: (10.0, 20.0),
                width: 4.0,
                depth: 1.0,
                height: 1.0,
                turn: 0.0,
                walkable: false,
                stem_radius: None,
                model: None,
                scale: 1.0,
                boxes: Vec::new(),
            };

            when("its footprint is worked out", || {
                let circles = part.footprint();

                test("a row of circles covers its length", || {
                    assert_eq!(circles.len(), 4);
                    assert_eq!(circles[0].center, Vec2::new(8.5, 20.0));
                    assert_eq!(circles[3].center, Vec2::new(11.5, 20.0));
                    assert_eq!(circles[0].radius, 0.5);
                });
            });

            when("it's turned a quarter of the way round", || {
                part.turn = core::f32::consts::FRAC_PI_2;
                let drawn = Quat::from_rotation_y(part.turn) * Vec3::X * 1.5;
                let end = part.footprint()[3].center;

                test("its footprint turns the way its block is drawn", || {
                    assert!((end.x - (10.0 + drawn.x)).abs() < 0.001, "{end}");
                    assert!((end.y - (20.0 + drawn.z)).abs() < 0.001, "{end}");
                });
            });

            when("it's deeper than it's wide", || {
                let deep = SitePart {
                    width: 1.0,
                    depth: 4.0,
                    ..part.clone()
                };
                let circles = deep.footprint();

                test("the row runs along its depth", || {
                    assert_eq!(circles[3].center, Vec2::new(10.0, 21.5));
                });
            });

            when("it's square", || {
                let square = SitePart {
                    width: 2.0,
                    depth: 2.0,
                    ..part.clone()
                };
                let circles = square.footprint();

                test("one circle covers it", || {
                    assert_eq!(circles.len(), 1);
                    assert_eq!(circles[0].center, Vec2::new(10.0, 20.0));
                });
            });
        });

        given("a shape with nothing authored", || {
            let mut shape = shape();
            shape.strokes.clear();
            shape.blocked.clear();

            when("its extent is asked for", || {
                let extent = shape.extent();

                test("it's empty", || {
                    assert_eq!(extent, (Vec2::ZERO, 0.0));
                });
            });

            when("a new player's facing is asked for", || {
                test("they face north", || {
                    assert_eq!(shape.start_yaw(), 0.0);
                });
            });
        });

        given("two points", || {
            let from = Vec2::new(5.0, 5.0);

            when("the yaw from one to the other is worked out", || {
                test("north is zero", || {
                    assert_eq!(yaw_towards(from, Vec2::new(5.0, -5.0)), 0.0);
                });

                test("east is a right turn, which is negative", || {
                    let east = yaw_towards(from, Vec2::new(15.0, 5.0));
                    assert_eq!(east, -core::f32::consts::FRAC_PI_2);
                });
            });
        });
    }

    #[spec]
    fn the_ground() {
        given("a shape", || {
            let shape = shape();

            when("a point is far from every stroke", || {
                let height = shape.height(Vec2::new(0.0, -900.0));

                test("the ground is at its base height", || {
                    assert_eq!(height, 10.0);
                });
            });

            when("a point is on the ridge's flat part", || {
                let height = shape.height(Vec2::new(20.0, 3.0));

                test("the ridge has its full height", || {
                    assert_eq!(height, 110.0);
                });
            });

            when("a point is partway down the ridge's side", || {
                let height = shape.height(Vec2::new(20.0, 15.0));

                test("the height is between the two", || {
                    assert!(height > 10.0 && height < 110.0, "{height}");
                });
            });

            when("a point is past the end of the ridge", || {
                let height = shape.height(Vec2::new(103.0, 0.0));

                test("the end of the line counts as the ridge", || {
                    assert_eq!(height, 110.0);
                });
            });

            when(
                "a later stroke levels ground that an earlier one raised",
                || {
                    let height = shape.height(Vec2::new(50.0, 0.0));

                    test("the later stroke wins", || {
                        assert_eq!(height, 30.0);
                    });
                },
            );

            when("a stroke has one point and a negative height", || {
                let height = shape.height(Vec2::new(0.0, 500.0));

                test("it cuts a hollow", || {
                    assert_eq!(height, 5.0);
                });
            });
        });

        given("a shape with detail", || {
            let mut shape = shape();
            shape.detail.height = 1.0;

            when("the same point is asked for twice", || {
                let at = Vec2::new(0.37, -900.2);

                test(
                    "the answer matches, because both sides have to agree",
                    || {
                        assert_eq!(shape.height(at), shape.height(at));
                    },
                );

                test("the ground stays within the detail's height", || {
                    assert!((shape.height(at) - 10.0).abs() <= 1.0);
                });
            });
        });

        given("a stroke whose line repeats a point", || {
            let mut shape = shape();
            shape.strokes[0].line = vec![(20.0, 0.0), (20.0, 0.0)];

            when("a point is on it", || {
                let height = shape.height(Vec2::new(20.0, 0.0));

                test("it still counts", || {
                    assert_eq!(height, 110.0);
                });
            });
        });
    }

    #[spec]
    fn blocked_land() {
        given("a shape with a blocked square", || {
            let shape = shape();

            when("points are checked", || {
                let inside = Vec2::new(250.0, 50.0);
                let outside = Vec2::new(150.0, 50.0);

                test("only the point inside is blocked", || {
                    assert!(shape.is_blocked(inside));
                    assert!(!shape.is_blocked(outside));
                });
            });

            when("a body is well clear of it", || {
                let at = Vec2::new(150.0, 50.0);

                test("it isn't moved", || {
                    assert_eq!(shape.push_out(at, 0.5), at);
                });
            });

            when("a body brushes its edge from outside", || {
                let pushed = shape.push_out(Vec2::new(199.8, 50.0), 0.5);

                test("it's held one radius away", || {
                    assert_eq!(pushed, Vec2::new(199.5, 50.0));
                });
            });

            when("a body has crossed into it", || {
                let pushed = shape.push_out(Vec2::new(202.0, 50.0), 0.5);

                test("it's put back out through the nearest edge", || {
                    assert_eq!(pushed, Vec2::new(199.5, 50.0));
                    assert!(!shape.is_blocked(pushed));
                });
            });

            when("a body is exactly on any of its edges", || {
                let west = shape.push_out(Vec2::new(200.0, 50.0), 0.5);
                let east = shape.push_out(Vec2::new(300.0, 50.0), 0.5);
                let south = shape.push_out(Vec2::new(250.0, 0.0), 0.5);
                let north = shape.push_out(Vec2::new(250.0, 100.0), 0.5);

                test("it's always moved out, never through", || {
                    assert_eq!(west, Vec2::new(199.5, 50.0));
                    assert_eq!(east, Vec2::new(300.5, 50.0));
                    assert_eq!(south, Vec2::new(250.0, -0.5));
                    assert_eq!(north, Vec2::new(250.0, 100.5));
                });
            });
        });
    }

    #[spec]
    fn a_part_with_boxes() {
        given("a turned, doubled part with a wall and a step", || {
            let part: SitePart = ron::from_str(
                r#"(what: "the porch", at: (10.0, 20.0), width: 2.0, depth: 2.0, height: 3.0,
                    turn: 1.5707964, scale: 2.0, boxes: [
                        Wall(at: (0.0, 0.0), size: (1.0, 1.0)),
                        Step(at: (0.0, 3.0), size: (1.0, 0.5), height: 0.25),
                    ])"#,
            )
            .unwrap();

            when("its boxes are stood in the world", || {
                let (step, height) = part.steps().next().unwrap();
                let walls = part.walls().count();

                test("they turn and scale with it", || {
                    assert!(step.center.distance(Vec2::new(16.0, 20.0)) < 0.001);
                    assert!(step.contains(Vec2::new(16.4, 20.9)));
                    assert_eq!((height, walls), (0.5, 1));
                });
            });

            when("a point under its step is asked about", || {
                let under = part.covers(Vec2::new(16.0, 20.0));

                test(
                    "it's covered, though past the part's width and depth",
                    || {
                        assert!(under);
                        assert!(!part.covers(Vec2::new(19.0, 20.0)));
                    },
                );
            });

            when("its footprint is worked out", || {
                let circles = part.footprint();

                test("the boxes leave it as it was", || {
                    assert_eq!(circles.len(), 1);
                    assert_eq!(circles[0].radius, 1.0);
                });
            });
        });

        given("a shape with a flat step", || {
            let site = r#"sites: [Site(name: "the holding", why: "Home", kind: Site,
                at: (0.0, 0.0), seen_from: (0.0, 9.0), parts: [SitePart(what: "the porch",
                at: (0.0, 0.0), width: 1.0, depth: 1.0, height: 1.0,
                boxes: [Step(at: (0.0, 0.0), size: (1.0, 1.0), height: 0.0)])])], strokes: ["#;
            let text = SHAPE.replace("strokes: [", site);

            when("it's read", || {
                let error = ZoneShape::parse(&text).unwrap_err().to_string();

                test("the box is reported", || {
                    assert!(error.contains("a box needs a size"), "{error}");
                });
            });
        });
    }

    #[spec]
    fn low_rounds_at_a_site() {
        given("a part turned and drawn at twice its size", || {
            let part: SitePart = ron::from_str(
                r#"(what: "barrels", at: (10.0, 20.0), width: 2.0, depth: 2.0, height: 2.0,
                    turn: 1.5707964, scale: 2.0,
                    boxes: [LowRound(at: (1.0, 0.0), radius: 0.3, top: 0.9)])"#,
            )
            .unwrap();

            when("its rounds are stood in the world", || {
                let (round, top) = part.rounds().next().unwrap();

                test("they turn and grow with it", || {
                    assert!(round.center.distance(Vec2::new(10.0, 18.0)) < 0.001);
                    assert_eq!((round.radius, top), (0.6, 1.8));
                });
            });
        });
    }

    #[spec]
    fn low_boxes_at_a_site() {
        given("low boxes with no size or top", || {
            let problem = |solid: &str| {
                let text = format!(
                    r#"ZoneShape(name: "v", seed: 1, base_height: 0.0,
                    detail: Detail(height: 0.0, spacing: 1.0), strokes: [], blocked: [],
                    places: [], routes: [], sites: [Site(
                    name: "the heap", why: "w", kind: Site, at: (0.0, 0.0),
                    seen_from: (0.0, 9.0), parts: [SitePart(what: "a pile", at: (0.0, 0.0),
                    width: 1.0, depth: 1.0, height: 1.0, boxes: [{solid}])])])"#
                );
                ZoneShape::parse(&text).unwrap_err().to_string()
            };

            when("it's read", || {
                test("they're rejected", || {
                    for solid in [
                        "Low(at: (0.0, 0.0), size: (0.0, 1.0), top: 1.0)",
                        "Low(at: (0.0, 0.0), size: (1.0, 1.0), top: 0.0)",
                        "LowRound(at: (0.0, 0.0), radius: 0.0, top: 1.0)",
                        "LowRound(at: (0.0, 0.0), radius: 1.0, top: 0.0)",
                    ] {
                        assert!(problem(solid).contains("a box needs a size"));
                    }
                });
            });
        });
    }

    #[spec]
    fn stems_at_a_site() {
        given("stems with no width", || {
            let problem = |radius: &str| {
                let text = format!(
                    r#"ZoneShape(name: "v", seed: 1, base_height: 0.0,
                    detail: Detail(height: 0.0, spacing: 1.0), strokes: [], blocked: [],
                    places: [], routes: [], sites: [Site(
                    name: "the garden", why: "w", kind: Site, at: (0.0, 0.0),
                    seen_from: (0.0, 9.0), parts: [SitePart(what: "a hazel", at: (0.0, 0.0),
                    width: 1.0, depth: 1.0, height: 1.0, stem_radius: Some({radius}))])])"#
                );
                ZoneShape::parse(&text).unwrap_err().to_string()
            };

            when("it's read", || {
                test("zero and less are rejected", || {
                    for radius in ["0.0", "-1.0"] {
                        let error = problem(radius);
                        assert!(error.contains("stems need a radius above zero"), "{error}");
                    }
                });
            });
        });
    }
}
