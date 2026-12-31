//! What a zone looks like over its shape: its mood, and what grows on each region. Dressing is
//! read from text like a shape, and every region and cleared line has a name and a reason. Both
//! sides plant it the same way, because trunks stop players. Nothing here lures or rewards a player,
//! because scatter never carries what matters. See docs/zone-pipeline.md.

use crate::shape::{Point, inside_outline, nearest_on, outline_edges, point};
use crate::{Block, PlacedProp, Solid, ZoneShape, terrain};
use bevy::math::ops;
use bevy::prelude::*;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

const SQUARE_METERS_PER_HECTARE: f32 = 10_000.0;
/// The most room a trunk or rock keeps clear of small plants.
const WIDEST_TRUNK: f32 = 3.0;
/// Keeps the random number streams of different stands apart.
const STREAM_STRIDE: u32 = 1 << 20;
/// How much a zone's ground can be drawn with. These match `client/ground_blend.wesl`.
pub(crate) const MAX_REGIONS: usize = 12;
pub(crate) const MAX_REGION_EDGES: usize = 160;
pub(crate) const MAX_DIRT_LEGS: usize = 48;

/// A color, as red, green, and blue from 0 to 1.
pub type Rgb = (f32, f32, f32);

/// How one zone is dressed. Parse it with [`ZoneDressing::parse`], which rejects anything that has
/// no reason to be there.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneDressing {
    /// Everything random about what grows comes from this.
    pub seed: u32,
    pub mood: ZoneMood,
    /// How far from a route nothing grows.
    pub route_clearance: f32,
    /// How far past the edge of bare dirt nothing grows.
    #[serde(default)]
    pub dirt_clearance: f32,
    /// How far past each part of a site nothing grows.
    pub site_clearance: f32,
    /// How wide a lane stays open from where each site is first seen, so that no tree hides its
    /// lure. Low plants still grow in it.
    #[serde(default)]
    pub lure_clearance: f32,
    /// How far from a place nothing grows.
    pub place_clearance: f32,
    /// The painted sky, or nothing to leave the plain atmosphere.
    #[serde(default)]
    pub sky: Option<Sky>,
    /// Where regions overlap, the first one listed is the one that shows.
    pub regions: Vec<DressedRegion>,
    /// Lines left open, such as sight lines and side tracks.
    #[serde(default)]
    pub keep_clear: Vec<KeepClear>,
    /// Bare earth, laid over every region in this order.
    #[serde(default)]
    pub dirt: Vec<Dirt>,
    /// Columns of smoke, from chimneys and fires.
    #[serde(default)]
    pub smoke: Vec<Smoke>,
}

/// A zone's light and open air. Regions can have air of their own.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ZoneMood {
    pub sun_color: Rgb,
    /// Sunlight strength in lux, before the atmosphere filters it.
    pub sun_illuminance: f32,
    /// A point the sun shines from, toward the world origin.
    pub sun_position: (f32, f32, f32),
    /// How much light the camera needs, where a higher value makes the image darker.
    pub exposure_ev100: f32,
    /// How strongly the sky lights the world, where 1 matches the visible sky.
    pub sky_light: f32,
    /// What sunlit land throws back into the shade. The game doesn't work it out, so it's given here.
    #[serde(default = "no_bounce")]
    pub bounce: Bounce,
    pub air: Air,
    /// How far shadows reach from the camera.
    pub shadow_distance: f32,
    /// How many layers of shadow cover that distance.
    pub shadow_cascades: usize,
    /// The width of each layer's shadow map in pixels, which must be a power of two.
    pub shadow_resolution: usize,
    /// How colorful the image is, where 1 leaves it unchanged.
    pub saturation: f32,
    /// How far apart light and dark are, where 1 leaves the image unchanged.
    #[serde(default = "unchanged")]
    pub contrast: f32,
    /// How much bright areas glow.
    pub glow: f32,
    /// How much the picture is sharpened to win back what smoothing over several frames softens,
    /// from 0, which leaves it off, to 1.
    #[serde(default)]
    pub sharpening: f32,
}

fn no_bounce() -> Bounce {
    Bounce::NONE
}

fn unchanged() -> f32 {
    1.0
}

/// A zone's sky, painted over the atmosphere. Its horizon takes the color of the air.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Sky {
    /// The color straight up.
    pub zenith: Rgb,
    /// The color of a cloud where the sun reaches it.
    pub cloud_light: Rgb,
    /// The color of a cloud's far side.
    pub cloud_shade: Rgb,
    /// How much of the sky is cloud, from 0 to 1.
    pub cloud_cover: f32,
    /// The color around the sun, in the sky and in the air.
    pub sun_glow: Rgb,
    /// How strongly the sun lights the air in front of it, where 0 leaves the air one color.
    pub sun_in_air: f32,
    /// How tightly that light gathers around the sun. A higher number is tighter.
    pub sun_spread: f32,
}

/// Short grass over a region's floor. It's only drawn, so it never stops or hides a player.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Turf {
    pub per_square_meter: f32,
    /// How tall most blades are.
    pub height: f32,
    pub width: f32,
    /// The color of a blade where it leaves the ground, and at its tip.
    pub root: Rgb,
    pub tip: Rgb,
    /// How much it gathers into clumps with bare floor between, from an even lawn at 0 to 1.
    #[serde(default)]
    pub clumps: f32,
}

/// Light that reaches the shade from sunlit ground and leaves, equally from every side. Without it, only the
/// blue sky lights the shade.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Bounce {
    pub color: Rgb,
    /// How bright it is, in candelas per square meter.
    pub strength: f32,
}

impl Bounce {
    pub const NONE: Self = Self {
        color: (1.0, 1.0, 1.0),
        strength: 0.0,
    };

    /// The bounced light partway to another.
    pub fn towards(self, other: Self, share: f32) -> Self {
        Self {
            color: color_towards(self.color, other.color, share),
            strength: self.strength + (other.strength - self.strength) * share,
        }
    }
}

fn color_towards(from: Rgb, to: Rgb, share: f32) -> Rgb {
    // Unlike adding a share of the difference, this gives exactly `to` at a share of 1.
    let mix = |a: f32, b: f32| a * (1.0 - share) + b * share;
    (mix(from.0, to.0), mix(from.1, to.1), mix(from.2, to.2))
}

/// The fog around a viewer.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Air {
    pub color: Rgb,
    /// The distance fog starts at.
    pub start: f32,
    /// The distance fog hides everything by.
    pub end: f32,
}

impl Air {
    /// The air partway to another. The distances blend by ratio, because a share of the way from
    /// 100 m to 9 km should feel the same all along it.
    pub fn towards(self, other: Self, share: f32) -> Self {
        let ratio = |a: f32, b: f32| ops::powf(a, 1.0 - share) * ops::powf(b, share);
        Self {
            color: color_towards(self.color, other.color, share),
            start: ratio(self.start, other.start),
            end: ratio(self.end, other.end),
        }
    }
}

/// How bright a place is, and how far apart its light and dark are. A zone has one sun, so this is what
/// makes the inside of a wood darker than the field beside it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Light {
    /// How much light the camera needs, where a higher value makes the image darker.
    pub exposure_ev100: f32,
    /// How strongly the sky lights the shade.
    pub sky_light: f32,
    pub bounce: Bounce,
    pub saturation: f32,
    pub contrast: f32,
}

impl Light {
    /// The light partway to another.
    pub fn towards(self, other: Self, share: f32) -> Self {
        let mix = |a: f32, b: f32| a + (b - a) * share;
        Self {
            exposure_ev100: mix(self.exposure_ev100, other.exposure_ev100),
            sky_light: mix(self.sky_light, other.sky_light),
            bounce: self.bounce.towards(other.bounce, share),
            saturation: mix(self.saturation, other.saturation),
            contrast: mix(self.contrast, other.contrast),
        }
    }
}

/// One region of a zone, as it's dressed.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DressedRegion {
    pub name: String,
    /// Why this land looks the way it does. A region with no reason is rejected.
    pub why: String,
    /// The edge of the region. The last point joins back to the first.
    pub outline: Vec<Point>,
    /// The color of its floor, which tints the floor's texture if it has one.
    pub ground: Rgb,
    /// How dry its floor is, from green turf at 0 to dead grass at 1.
    #[serde(default)]
    pub dry: f32,
    /// How much of its floor is hidden by fallen leaves, from 0 to 1.
    #[serde(default)]
    pub litter: f32,
    #[serde(default)]
    pub turf: Option<Turf>,
    /// The air deep inside the region, or nothing to keep the zone's own.
    #[serde(default)]
    pub air: Option<Air>,
    /// The light deep inside the region, or nothing to keep the zone's own.
    #[serde(default)]
    pub light: Option<Light>,
    /// How far in from the edge its air and light take to arrive.
    #[serde(default)]
    pub air_depth: f32,
    /// How high what grows here stands, which is what hides anything behind it. Zero is open land.
    #[serde(default)]
    pub canopy: f32,
    /// How far from the regions listed before it anything grows, or everywhere with none. A wood
    /// that's only ever seen from outside doesn't need a middle.
    #[serde(default)]
    pub band: Option<f32>,
    /// Listed biggest first, so that smaller things fill in around them.
    pub stands: Vec<Stand>,
}

/// One kind of thing growing across a region.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Stand {
    /// The glTF file to draw, relative to the asset folder.
    pub model: String,
    pub per_hectare: f32,
    /// The smallest and largest size, as multiples of the model's size.
    pub scale: (f32, f32),
    /// How close the nearest other spaced thing can be. Zero allows any distance.
    #[serde(default)]
    pub spacing: f32,
    /// The radius players can't walk through, as for a trunk or a rock. It also keeps this out of
    /// sight lanes and small plants out of it. Zero means they walk straight through.
    #[serde(default)]
    pub solid_radius: f32,
    /// How far a shrub's woody stems, or a brush pile's twigs, reach from its middle, at the model's
    /// own size. Players can't walk through them, and the leaves past them brush by. Unlike `solid_radius`, it changes
    /// nothing about what grows where.
    #[serde(default)]
    pub stem_radius: Option<f32>,
    /// Low boxes that players can't walk through but can get over, for piles and fallen wood. Like
    /// `stem_radius`, they change nothing about what grows where.
    #[serde(default)]
    pub solid_boxes: Vec<StandBox>,
    /// How high the circle of `solid_radius` rises above the plant's foot, at the model's own size,
    /// for a stump or a rock that players can get over. With none, it blocks at any height. It
    /// changes nothing about what grows where.
    #[serde(default)]
    pub top: Option<f32>,
    /// More circles with tops of their own: smaller, higher ones within that one for a dome, and
    /// wider, lower ones where a rock's stone reaches past `solid_radius`.
    #[serde(default)]
    pub peaks: Vec<StandRound>,
    /// How far from the camera the real model is drawn.
    pub reach: f32,
    /// What stands for it past that, or nothing if it's too small to miss.
    #[serde(default)]
    pub stand_in: Option<StandIn>,
}

/// A low box in a stand's model. Players walk over its top if it's low enough, or jump onto it. It
/// turns and scales with each plant.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StandBox {
    /// Its middle, in meters along the model's own X and Z.
    pub at: Point,
    /// Its length along its own X and Z.
    pub size: (f32, f32),
    /// How far it's turned from the model's own axes, in radians, the way a model is turned.
    #[serde(default)]
    pub turn: f32,
    /// How high its top is above the ground the plant stands on, in meters.
    pub top: f32,
}

impl StandBox {
    /// Where it stands in the world for one plant.
    fn on(&self, prop: &PlacedProp) -> Block {
        Block::new(
            turned(prop, point(self.at)),
            point(self.size) * prop.scale,
            prop.yaw + self.turn,
        )
    }
}

/// A round part of a stand's model that players can get over. It turns and scales with each plant.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StandRound {
    /// Its middle, in meters along the model's own X and Z.
    pub at: Point,
    pub radius: f32,
    /// How high its top is above the ground the plant stands on, in meters.
    pub top: f32,
}

/// Where a point of a plant's model stands in the world.
fn turned(prop: &PlacedProp, at: Vec2) -> Vec2 {
    let (sin, cos) = ops::sin_cos(prop.yaw);
    let at = at * prop.scale;
    prop.position.xz() + Vec2::new(cos, -sin) * at.x + Vec2::new(sin, cos) * at.y
}

/// The cheap shape a distant tree is drawn as.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct StandIn {
    pub height: f32,
    pub width: f32,
    pub color: Rgb,
}

/// A line nothing grows on.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct KeepClear {
    pub name: String,
    /// What needs it open.
    pub why: String,
    pub line: Vec<Point>,
    pub width: f32,
}

/// A column of smoke. It isn't solid, and can be seen from far off.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Smoke {
    pub name: String,
    /// What's burning.
    pub why: String,
    pub rises: SmokeSource,
    /// How tall the column is.
    pub height: f32,
    /// How wide it is at its top.
    pub width: f32,
    pub color: Rgb,
}

/// Where a column of smoke starts.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum SmokeSource {
    /// This far above a point on the ground.
    Ground { at: Point, from: f32 },
    /// Whatever the models at this site mark as their chimney, so the smoke stays with it when a building is
    /// moved, turned, or remodeled.
    Chimney { site: String },
}

/// Bare earth along a line, such as a path, or around a single point, such as a yard. It only
/// changes how the ground looks, so plants need clearing from it separately.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Dirt {
    pub name: String,
    /// What wore it bare.
    pub why: String,
    pub line: Vec<Point>,
    pub width: f32,
    /// The color of the earth, which tints the dirt's texture if it has one.
    pub color: Rgb,
    /// How deep wheels have cut into it, from flat at 0 to 1. Grass creeps back over a rutted path, at its
    /// edges and between the ruts.
    #[serde(default)]
    pub ruts: f32,
    /// How far it strays to either side of its line, in meters, so that a long path isn't straight. It
    /// always meets the line at the ends of each stretch.
    #[serde(default)]
    pub bend: f32,
}

/// How far from each end of a stretch its bends start.
const BEND_FROM: f32 = 12.0;
/// How far along a stretch one bend carries on, for its broad bends and its small ones. These match
/// `ground_blend.wesl`.
const BROAD_BEND: f32 = 11.0;
const SMALL_BEND: f32 = 4.7;

/// The nearest point on a stretch of dirt that strays from its line.
fn nearest_on_bends(from: Vec2, to: Vec2, bend: f32, at: Vec2) -> Vec2 {
    let nearest = nearest_on(from, to, at);
    let Some(way) = (to - from).try_normalize() else {
        return nearest;
    };
    let along = nearest.distance(from);
    let ends = |gap: f32| terrain::smooth((gap / BEND_FROM).clamp(0.0, 1.0));
    let sway = ops::sin(along / BROAD_BEND) * 0.65 + ops::sin(along / SMALL_BEND + 1.3) * 0.35;
    nearest + way.perp() * bend * sway * ends(along) * ends(nearest.distance(to))
}

impl Dirt {
    /// Each straight stretch of it.
    pub(crate) fn legs(&self) -> impl Iterator<Item = (Vec2, Vec2)> {
        line_legs(&self.line)
    }

    /// Whether a point is on the dirt, or this close to it.
    fn covers(&self, at: Vec2, margin: f32) -> bool {
        self.off_middle(at) <= self.width * 0.5 + margin
    }

    /// How far a point is from the line the dirt follows.
    fn off_middle(&self, at: Vec2) -> f32 {
        self.to_middle(at).length()
    }

    /// The way from a point to the line the dirt follows.
    fn to_middle(&self, at: Vec2) -> Vec2 {
        self.legs()
            .map(|(from, to)| nearest_on_bends(from, to, self.bend, at) - at)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .unwrap_or(Vec2::MAX)
    }
}

/// Each straight stretch of a line. A single point gives one stretch with no length.
fn line_legs(line: &[Point]) -> impl Iterator<Item = (Vec2, Vec2)> {
    let last = line.len().saturating_sub(1).max(1);
    let next = move |index: usize| line.get(index + 1).unwrap_or(&line[index]);
    line.iter()
        .take(last)
        .enumerate()
        .map(move |(index, &from)| (point(from), point(*next(index))))
}

impl ZoneDressing {
    /// Reads dressing from text, and reports every problem with it at once.
    pub fn parse(text: &str) -> Result<Self, String> {
        let dressing: Self =
            ron::from_str(text).map_err(|error| format!("unreadable dressing: {error}"))?;
        let problems = dressing.problems();
        if problems.is_empty() {
            Ok(dressing)
        } else {
            Err(format!("invalid dressing: {}", problems.join("; ")))
        }
    }

    /// The zone's light deep inside the named region, where its own air has fully arrived, or
    /// nothing if the zone has no region by that name.
    pub fn mood_in(&self, region: &str) -> Option<ZoneMood> {
        let region = self.regions.iter().find(|r| r.name == region)?;
        Some(ZoneMood {
            air: region.air.unwrap_or(self.mood.air),
            ..self.mood.lit(region.light.unwrap_or(self.mood.light()))
        })
    }

    /// Smoke that names a site the zone doesn't have, or one with no models to hold a chimney.
    pub(crate) fn lost_smoke(&self, shape: &ZoneShape) -> Vec<String> {
        let lost = self.smoke.iter().filter_map(|smoke| {
            let SmokeSource::Chimney { site } = &smoke.rises else {
                return None;
            };
            let found = shape.sites.iter().find(|other| other.name == *site);
            let modeled = found.is_some_and(|site| site.parts.iter().any(|p| p.model.is_some()));
            (!modeled).then(|| format!("{}: no site called {site} has a model", smoke.name))
        });
        lost.collect()
    }

    fn problems(&self) -> Vec<String> {
        let mut problems = Vec::new();
        let mut names = HashSet::new();
        let regions = self.regions.iter().map(|r| (&r.name, &r.why));
        let lines = self.keep_clear.iter().map(|k| (&k.name, &k.why));
        let dirt = self.dirt.iter().map(|d| (&d.name, &d.why));
        let smoke = self.smoke.iter().map(|s| (&s.name, &s.why));
        for (name, why) in regions.chain(lines).chain(dirt).chain(smoke) {
            if name.trim().is_empty() {
                problems.push("something has no name".to_string());
            } else if !names.insert(name.as_str()) {
                problems.push(format!("{name}: the name is used twice"));
            }
            if why.trim().is_empty() {
                problems.push(format!("{name}: no reason given"));
            }
        }
        for region in &self.regions {
            if region.outline.len() < 3 {
                problems.push(format!("{}: an outline needs three points", region.name));
            }
            if (region.air.is_some() || region.light.is_some()) && region.air_depth <= 0.0 {
                problems.push(format!("{}: its air needs a depth", region.name));
            }
            for stand in &region.stands {
                if stand.per_hectare <= 0.0 || stand.reach <= 0.0 {
                    let model = &stand.model;
                    problems.push(format!(
                        "{}: {model} needs a density and reach",
                        region.name
                    ));
                }
                let flat = |radius: f32, top: f32| radius <= 0.0 || top <= 0.0;
                if stand.top.is_some_and(|top| top <= 0.0)
                    || stand.peaks.iter().any(|peak| flat(peak.radius, peak.top))
                {
                    let model = &stand.model;
                    problems.push(format!("{}: {model} has a top with no size", region.name));
                }
                if stand
                    .solid_boxes
                    .iter()
                    .any(|solid| solid.size.0 <= 0.0 || solid.size.1 <= 0.0 || solid.top <= 0.0)
                {
                    let model = &stand.model;
                    problems.push(format!("{}: {model} has a box with no size", region.name));
                }
                if stand.stem_radius.is_some_and(|radius| radius <= 0.0) {
                    let model = &stand.model;
                    problems.push(format!(
                        "{}: {model}'s stems need a radius above zero",
                        region.name
                    ));
                }
            }
        }
        for line in &self.keep_clear {
            if line.line.is_empty() || line.width <= 0.0 {
                problems.push(format!("{}: it needs a line and a width", line.name));
            }
        }
        for dirt in &self.dirt {
            if dirt.line.is_empty() || dirt.width <= 0.0 {
                problems.push(format!("{}: it needs a line and a width", dirt.name));
            }
        }
        let edges = self.regions.iter().map(|region| region.outline.len()).sum();
        let legs = self.dirt.iter().map(|dirt| dirt.legs().count()).sum();
        for (what, count, most) in [
            ("regions", self.regions.len(), MAX_REGIONS),
            ("outline points", edges, MAX_REGION_EDGES),
            ("legs of dirt", legs, MAX_DIRT_LEGS),
        ] {
            if count > most {
                problems.push(format!("{count} {what}, and the ground can draw {most}"));
            }
        }
        problems
    }
}

impl ZoneDressing {
    /// Whether a point is this close to any region listed before the given one.
    fn within(&self, region: &DressedRegion, at: Vec2, band: f32) -> bool {
        let before = self.regions.iter();
        let mut before = before.take_while(|other| !core::ptr::eq(*other, region));
        before.any(|other| other.depth(at) < band)
    }

    /// Whether a region's plants stand at a point, which is where it's the first region listed.
    fn grows_in(&self, region: &DressedRegion, at: Vec2) -> bool {
        if !region.contains(at) {
            return false;
        }
        for other in &self.regions {
            if core::ptr::eq(other, region) {
                break;
            }
            // A region that stops short of here leaves the ground to the ones after it.
            if other.contains(at) && other.band.is_none_or(|band| self.within(other, at, band)) {
                return false;
            }
        }
        region.band.is_none_or(|band| self.within(region, at, band))
    }
}

impl DressedRegion {
    fn contains(&self, at: Vec2) -> bool {
        inside_outline(&self.outline, at)
    }

    /// How far a point is from the region's edge, on either side of it.
    fn depth(&self, at: Vec2) -> f32 {
        outline_edges(&self.outline)
            .map(|(from, to)| at.distance(nearest_on(from, to, at)))
            .fold(f32::MAX, f32::min)
    }

    /// How much of its own air and light has arrived at a point inside it, from 0 to 1.
    fn share(&self, at: Vec2) -> f32 {
        terrain::smooth((self.depth(at) / self.air_depth).clamp(0.0, 1.0))
    }
}

impl ZoneMood {
    pub fn light(&self) -> Light {
        Light {
            exposure_ev100: self.exposure_ev100,
            sky_light: self.sky_light,
            bounce: self.bounce,
            saturation: self.saturation,
            contrast: self.contrast,
        }
    }

    fn lit(self, light: Light) -> Self {
        Self {
            exposure_ev100: light.exposure_ev100,
            sky_light: light.sky_light,
            bounce: light.bounce,
            saturation: light.saturation,
            contrast: light.contrast,
            ..self
        }
    }
}

/// Where a point is on bare dirt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OnDirt {
    /// How far in from the dirt's edge it is, or below zero outside it.
    pub depth: f32,
    pub from_middle: f32,
    /// The way to the line that dirt follows.
    pub inward: Vec2,
    pub ruts: f32,
}

/// A zone's dressing with everything planted. The same dressing and shape always plant the same way.
#[derive(Clone, Debug, PartialEq)]
pub struct Dressing {
    authored: ZoneDressing,
    props: Vec<PlacedProp>,
}

/// A stretch that nothing grows within.
struct Cleared {
    from: Vec2,
    to: Vec2,
    reach: f32,
}

impl Cleared {
    fn covers(&self, at: Vec2) -> bool {
        at.distance(nearest_on(self.from, self.to, at)) < self.reach
    }
}

/// Every cleared stretch, sorted into a grid so that each spot only checks what's nearby.
struct Clearings {
    all: Vec<Cleared>,
    cells: HashMap<IVec2, Vec<usize>>,
}

/// How wide one square of that grid is.
const CLEARING_CELL: f32 = 32.0;

impl Clearings {
    fn new(all: Vec<Cleared>) -> Self {
        let cell = |at: Vec2| (at / CLEARING_CELL).floor().as_ivec2();
        let mut cells: HashMap<IVec2, Vec<usize>> = HashMap::new();
        for (index, gap) in all.iter().enumerate() {
            let reach = Vec2::splat(gap.reach);
            let (low, high) = (
                cell(gap.from.min(gap.to) - reach),
                cell(gap.from.max(gap.to) + reach),
            );
            for x in low.x..=high.x {
                for z in low.y..=high.y {
                    cells.entry(IVec2::new(x, z)).or_default().push(index);
                }
            }
        }
        Self { all, cells }
    }

    fn covers(&self, at: Vec2) -> bool {
        let cell = (at / CLEARING_CELL).floor().as_ivec2();
        let near = self.cells.get(&cell).into_iter().flatten();
        near.into_iter().any(|&index| self.all[index].covers(at))
    }
}

/// The spaced things planted so far, sorted into a grid so that each new one only checks nearby.
struct Spacing {
    bucket_size: f32,
    buckets: HashMap<IVec2, Vec<(Vec2, f32)>>,
}

impl Spacing {
    fn bucket(&self, at: Vec2) -> IVec2 {
        (at / self.bucket_size).floor().as_ivec2()
    }

    fn has_room(&self, at: Vec2, spacing: f32) -> bool {
        let middle = self.bucket(at);
        let nearby = (-1..=1).flat_map(|x| (-1..=1).map(move |z| middle + IVec2::new(x, z)));
        !nearby
            .filter_map(|bucket| self.buckets.get(&bucket))
            .flatten()
            .any(|&(other, gap)| at.distance(other) < gap.max(spacing))
    }

    fn add(&mut self, at: Vec2, spacing: f32) {
        let bucket = self.bucket(at);
        self.buckets.entry(bucket).or_default().push((at, spacing));
    }
}

impl Dressing {
    pub fn plant(authored: ZoneDressing, shape: &ZoneShape) -> Self {
        let cleared = cleared_ground(&authored, shape);
        let lures = lure_lanes(&authored, shape);
        let mut spacing = Spacing {
            bucket_size: all_stands(&authored)
                .map(|(_, stand)| stand.spacing)
                .fold(1.0, f32::max),
            buckets: HashMap::new(),
        };
        let mut trunks = Spacing {
            bucket_size: WIDEST_TRUNK,
            buckets: HashMap::new(),
        };
        let mut props = Vec::new();
        for (index, (region, stand)) in all_stands(&authored).enumerate() {
            let seed = authored.seed;
            for (spot, at) in stand_spots(seed, index as u32, region, stand) {
                let tall = stand.solid_radius > 0.0;
                let open = authored.grows_in(region, at)
                    && !cleared.covers(at)
                    && !(tall && lures.covers(at));
                let spaced = stand.spacing > 0.0;
                if !open || (spaced && !spacing.has_room(at, stand.spacing)) {
                    continue;
                }
                let size = terrain::random(seed, spot, 3);
                let scale = stand.scale.0 + (stand.scale.1 - stand.scale.0) * size;
                // Nothing small grows out of a trunk or a rock.
                if !tall && !trunks.has_room(at, 0.0) {
                    continue;
                }
                if spaced {
                    spacing.add(at, stand.spacing);
                }
                if tall {
                    trunks.add(at, (stand.solid_radius * scale + 0.25).min(WIDEST_TRUNK));
                }
                props.push(PlacedProp {
                    planting: index,
                    position: at.extend(shape.height(at)).xzy(),
                    yaw: terrain::random_angle(seed, spot, 2),
                    scale,
                });
            }
        }
        Self { authored, props }
    }

    pub fn authored(&self) -> &ZoneDressing {
        &self.authored
    }

    pub fn props(&self) -> &[PlacedProp] {
        &self.props
    }

    /// Every stand in the zone. [`PlacedProp::planting`] is an index into these.
    pub fn stands(&self) -> impl Iterator<Item = &Stand> {
        all_stands(&self.authored).map(|(_, stand)| stand)
    }

    /// The trunks, rocks, and stems a player can reach. Anything on blocked land can't be touched, so it
    /// needn't be checked on every move.
    pub fn solids(&self, shape: &ZoneShape) -> Vec<Solid> {
        let topped = self.topped_solids(shape).into_iter();
        topped.map(|(solid, _)| solid).collect()
    }

    /// [`Dressing::solids`], each with how high its top is in the world.
    pub fn topped_solids(&self, shape: &ZoneShape) -> Vec<(Solid, f32)> {
        let stands: Vec<&Stand> = self.stands().collect();
        self.props
            .iter()
            .filter(|prop| !shape.is_blocked(prop.position.xz()))
            .flat_map(|prop| {
                let stand = stands[prop.planting];
                let height = |top: f32| prop.position.y + top * prop.scale;
                let radius = stand.solid_radius.max(stand.stem_radius.unwrap_or(0.0));
                let outline = (radius > 0.0).then(|| {
                    let solid = Solid {
                        center: prop.position.xz(),
                        radius: radius * prop.scale,
                    };
                    (solid, stand.top.map_or(f32::INFINITY, height))
                });
                let peaks = stand.peaks.iter().map(move |peak| {
                    let solid = Solid {
                        center: turned(prop, point(peak.at)),
                        radius: peak.radius * prop.scale,
                    };
                    (solid, height(peak.top))
                });
                outline.into_iter().chain(peaks)
            })
            .collect()
    }

    /// The low boxes a player can reach, each with how high its top is in the world. A long one can
    /// lie off blocked land while its plant's middle is on it, so each box is judged by its own
    /// middle and corners.
    pub fn low_solids(&self, shape: &ZoneShape) -> Vec<(Block, f32)> {
        let stands: Vec<&Stand> = self.stands().collect();
        self.props
            .iter()
            .flat_map(|prop| {
                let boxes = stands[prop.planting].solid_boxes.iter();
                boxes.map(move |solid| (solid.on(prop), prop.position.y + solid.top * prop.scale))
            })
            .filter(|(block, _)| {
                let mut points = block.corners().into_iter().chain([block.center]);
                points.any(|at| !shape.is_blocked(at))
            })
            .collect()
    }

    /// The region a point is in, if any.
    pub fn region_at(&self, at: Vec2) -> Option<&DressedRegion> {
        let mut regions = self.authored.regions.iter();
        regions.find(|region| region.contains(at))
    }

    /// Whether a point is on bare dirt, or this close to it.
    pub fn is_dirt(&self, at: Vec2, margin: f32) -> bool {
        self.authored
            .dirt
            .iter()
            .any(|dirt| dirt.covers(at, margin))
    }

    /// How far onto bare dirt a point is, or nothing if it's farther than `margin` off it. `ruts` are the ones of
    /// that dirt, and `from_middle` is how far the point is from the line it follows.
    pub fn dirt_near(&self, at: Vec2, margin: f32) -> Option<OnDirt> {
        let on = |dirt: &Dirt| {
            let inward = dirt.to_middle(at);
            let from_middle = inward.length();
            let depth = dirt.width * 0.5 - from_middle;
            (depth > -margin).then_some(OnDirt {
                depth,
                from_middle,
                inward,
                ruts: dirt.ruts,
            })
        };
        let all = self.authored.dirt.iter().filter_map(on);
        all.max_by(|a, b| a.depth.total_cmp(&b.depth))
    }

    /// The air around a viewer here, which thickens from a region's edge towards its heart.
    pub fn air_at(&self, at: Vec2) -> Air {
        let open = self.authored.mood.air;
        let region = self.region_at(at);
        region
            .and_then(|region| Some((region, region.air?)))
            .map_or(open, |(region, air)| open.towards(air, region.share(at)))
    }

    /// The light a viewer sees by here, which changes from a region's edge towards its heart as its air
    /// does.
    pub fn light_at(&self, at: Vec2) -> Light {
        let open = self.authored.mood.light();
        let region = self.region_at(at);
        region
            .and_then(|region| Some((region, region.light?)))
            .map_or(open, |(region, light)| {
                open.towards(light, region.share(at))
            })
    }

    /// How high what grows here stands.
    pub fn canopy_at(&self, at: Vec2) -> f32 {
        self.region_at(at).map_or(0.0, |region| region.canopy)
    }
}

fn all_stands(authored: &ZoneDressing) -> impl Iterator<Item = (&DressedRegion, &Stand)> {
    let regions = authored.regions.iter();
    regions.flat_map(|region| region.stands.iter().map(move |stand| (region, stand)))
}

/// Everywhere nothing grows: routes, dirt, each part of a site, places, and the zone's named lines.
fn cleared_ground(authored: &ZoneDressing, shape: &ZoneShape) -> Clearings {
    let legs = shape.route_legs().into_iter().map(|(from, to)| Cleared {
        from,
        to,
        reach: authored.route_clearance,
    });
    let dirt = authored.dirt.iter().flat_map(|dirt| {
        dirt.legs().map(|(from, to)| Cleared {
            from,
            to,
            reach: dirt.width * 0.5 + authored.dirt_clearance,
        })
    });
    let sites = shape.sites.iter().flat_map(|site| &site.parts);
    let sites = sites
        .flat_map(|part| part.footprint())
        .map(|solid| Cleared {
            from: solid.center,
            to: solid.center,
            reach: solid.radius + authored.site_clearance,
        });
    let places = shape.places.iter().map(|place| Cleared {
        from: point(place.at),
        to: point(place.at),
        reach: authored.place_clearance,
    });
    let lines = authored.keep_clear.iter().flat_map(|clear| {
        line_legs(&clear.line).map(|(from, to)| Cleared {
            from,
            to,
            reach: clear.width * 0.5,
        })
    });
    Clearings::new(
        legs.chain(dirt)
            .chain(sites)
            .chain(places)
            .chain(lines)
            .collect(),
    )
}

/// The ground between each site and where a player first sees it.
fn lure_lanes(authored: &ZoneDressing, shape: &ZoneShape) -> Clearings {
    let lanes = shape.sites.iter().map(|site| Cleared {
        from: point(site.seen_from),
        to: point(site.at),
        reach: authored.lure_clearance * 0.5,
    });
    Clearings::new(lanes.collect())
}

/// One random spot in each square of a grid over the region, sized to give the stand's density.
fn stand_spots(
    seed: u32,
    stand_index: u32,
    region: &DressedRegion,
    stand: &Stand,
) -> impl Iterator<Item = (u32, Vec2)> {
    let cell = (SQUARE_METERS_PER_HECTARE / stand.per_hectare).sqrt();
    let points = region.outline.iter().map(|&at| point(at));
    let low = points.clone().fold(Vec2::splat(f32::MAX), Vec2::min);
    let high = points.fold(Vec2::splat(f32::MIN), Vec2::max);
    let across = ((high - low) / cell).ceil().as_uvec2();
    (0..across.x).flat_map(move |x| {
        (0..across.y).map(move |z| {
            let spot = stand_index * STREAM_STRIDE + z * across.x + x;
            let jitter = Vec2::new(
                terrain::random(seed, spot, 0),
                terrain::random(seed, spot, 1),
            );
            (spot, low + (Vec2::new(x as f32, z as f32) + jitter) * cell)
        })
    })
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
            strokes: [],
            blocked: [
                BlockedLand(
                    name: "the crag",
                    why: "A sheer rock wall",
                    outline: [(100.0, -200.0), (200.0, -200.0), (200.0, 200.0), (100.0, 200.0)],
                ),
            ],
            places: [
                Place(name: "the hut", why: "The arrival", at: (-150.0, 0.0)),
                Place(name: "the ford", why: "The way out", at: (150.0, 0.0)),
            ],
            sites: [
                Site(name: "the pen", why: "Something burst it", kind: Site,
                    at: (0.0, 100.0), seen_from: (0.0, 50.0),
                    parts: [SitePart(what: "a wall", at: (0.0, 100.0),
                        width: 10.0, depth: 10.0, height: 2.0)]),
            ],
            routes: [
                Route(name: "the road", why: "The way across", stops: ["the hut", "the ford"]),
            ],
        )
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
            route_clearance: 6.0,
            site_clearance: 4.0,
            place_clearance: 20.0,
            regions: [
                DressedRegion(
                    name: "the wood",
                    why: "It was never felled",
                    outline: [(-200.0, -200.0), (200.0, -200.0), (200.0, 200.0), (-200.0, 200.0)],
                    ground: (0.2, 0.15, 0.1),
                    air: Some(Air(color: (0.3, 0.3, 0.3), start: 10.0, end: 90.0)),
                    air_depth: 40.0,
                    canopy: 15.0,
                    stands: [
                        Stand(model: "oak.gltf", per_hectare: 100.0, scale: (1.0, 2.0),
                            spacing: 5.0, solid_radius: 0.5, reach: 150.0,
                            stand_in: Some(StandIn(height: 15.0, width: 8.0,
                                color: (0.2, 0.3, 0.2)))),
                        Stand(model: "fern.gltf", per_hectare: 200.0, scale: (1.0, 1.0),
                            reach: 50.0),
                    ],
                ),
            ],
            keep_clear: [
                KeepClear(name: "the side track", why: "It leads to the pen",
                    line: [(0.0, 0.0), (0.0, 100.0)], width: 12.0),
            ],
        )
    "#;

    fn shape() -> ZoneShape {
        ZoneShape::parse(SHAPE).unwrap()
    }

    fn planted() -> Dressing {
        Dressing::plant(ZoneDressing::parse(DRESSING).unwrap(), &shape())
    }

    #[spec]
    fn reading_dressing() {
        given("a dressing with nothing wrong", || {
            when("it's read", || {
                let dressing = ZoneDressing::parse(DRESSING);

                test("it's accepted", || {
                    assert!(dressing.is_ok(), "{dressing:?}");
                });
            });
        });

        given("text that isn't dressing", || {
            when("it's read", || {
                let error = ZoneDressing::parse("nonsense").unwrap_err();

                test("it says so", || {
                    assert!(error.starts_with("unreadable dressing"), "{error}");
                });
            });
        });

        given("dressing with several problems", || {
            let text = DRESSING
                .replace("why: \"It was never felled\"", "why: \" \"")
                .replace("name: \"the side track\"", "name: \"the wood\"")
                .replace("line: [(0.0, 0.0), (0.0, 100.0)]", "line: []")
                .replace(
                    "outline: [(-200.0, -200.0), (200.0, -200.0), ",
                    "outline: [",
                )
                .replace("air_depth: 40.0", "air_depth: 0.0")
                .replace("per_hectare: 200.0", "per_hectare: 0.0");

            when("it's read", || {
                let error = ZoneDressing::parse(&text).unwrap_err();

                test("every problem is reported at once", || {
                    for problem in [
                        "the wood: no reason given",
                        "the wood: the name is used twice",
                        "the wood: it needs a line and a width",
                        "an outline needs three points",
                        "its air needs a depth",
                        "fern.gltf needs a density and reach",
                    ] {
                        assert!(error.contains(problem), "{problem} in {error}");
                    }
                });
            });
        });

        given("dressing with a blank name", || {
            let text = DRESSING.replace("name: \"the wood\"", "name: \"\"");

            when("it's read", || {
                let error = ZoneDressing::parse(&text).unwrap_err();

                test("it's reported", || {
                    assert!(error.contains("something has no name"), "{error}");
                });
            });
        });
    }

    #[spec]
    fn planting() {
        given("a dressed zone", || {
            let dressing = planted();
            let trees: Vec<_> = dressing
                .props()
                .iter()
                .filter(|prop| prop.planting == 0)
                .collect();
            let near = |at: Vec2, reach: f32| {
                let props = dressing.props().iter();
                props
                    .map(|prop| prop.position.xz().distance(at))
                    .any(|meters| meters < reach)
            };

            when("it's planted a second time", || {
                test("everything lands in the same spot", || {
                    assert_eq!(dressing, planted());
                });
            });

            when("a stand's model and far color are swapped in place", || {
                let text = DRESSING
                    .replace("oak.gltf", "oak_green.gltf")
                    .replace("color: (0.2, 0.3, 0.2)", "color: (0.1, 0.2, 0.1)");
                let swapped = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

                test("everything lands in the same spot", || {
                    assert_ne!(swapped.authored(), dressing.authored());
                    assert_eq!(swapped.props(), dressing.props());
                });
            });

            when("its trees are counted", || {
                test(
                    "there are about as many as asked for, less what's kept clear",
                    || {
                        assert!((1_000..1_600).contains(&trees.len()), "{}", trees.len());
                    },
                );

                test("every tree stands on the ground", || {
                    assert!(trees.iter().all(|tree| tree.position.y == 10.0));
                });

                test("they keep their distance", || {
                    for (index, tree) in trees.iter().enumerate() {
                        for other in &trees[index + 1..] {
                            assert!(tree.position.distance(other.position) >= 5.0);
                        }
                    }
                });

                test("they vary in size", || {
                    let scales = trees.iter().map(|tree| tree.scale);
                    assert!(scales.clone().fold(0.0, f32::max) > 1.8);
                    assert!(scales.fold(9.0, f32::min) < 1.2);
                });
            });

            when("what must stay open is checked", || {
                test("nothing grows on the road", || {
                    let on_road = |prop: &PlacedProp| {
                        prop.position.z.abs() < 6.0 && prop.position.x.abs() < 150.0
                    };
                    assert!(!dressing.props().iter().any(on_road));
                });

                test("nothing grows around a place", || {
                    assert!(!near(Vec2::new(-150.0, 0.0), 20.0));
                });

                test("nothing grows on a site", || {
                    assert!(!near(Vec2::new(0.0, 100.0), 9.0));
                });

                test("nothing grows on a line kept clear", || {
                    assert!(!near(Vec2::new(0.0, 50.0), 6.0));
                });

                test("things do grow beside those", || {
                    assert!(near(Vec2::new(0.0, -100.0), 10.0));
                });
            });

            when("its solid things are listed", || {
                let solids = dressing.solids(&shape());

                test("only trees within reach are solid", || {
                    let off_crag = trees.iter().filter(|tree| tree.position.x < 100.0);
                    let off_crag = off_crag.count();
                    assert!(off_crag > 0 && off_crag < trees.len());
                    assert_eq!(solids.len(), off_crag);
                });

                test("a trunk's radius grows with the tree", || {
                    let tree = trees.iter().find(|tree| tree.position.x < 100.0).unwrap();
                    let solid = solids.iter().find(|s| s.center == tree.position.xz());
                    assert_eq!(solid.unwrap().radius, 0.5 * tree.scale);
                });
            });
        });
    }

    /// The test dressing with this dirt on it.
    fn with_dirt(dirt: &str) -> String {
        let end = DRESSING.rfind(')').unwrap();
        format!("{} dirt: [{dirt}], )", &DRESSING[..end])
    }

    #[spec]
    fn shrubs_with_stems() {
        given("a wood whose undergrowth has woody stems", || {
            let text = DRESSING.replace("reach: 50.0)", "reach: 50.0, stem_radius: Some(0.3))");
            let stemmed = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());
            let plain = planted();
            let off_crag = |dressing: &Dressing, planting: usize| -> Vec<PlacedProp> {
                let props = dressing.props().iter();
                props
                    .filter(|prop| prop.planting == planting && prop.position.x < 100.0)
                    .copied()
                    .collect()
            };

            when("it's planted", || {
                test("everything lands where it did without them", || {
                    assert_eq!(stemmed.props(), plain.props());
                });
            });

            when("its solid things are listed", || {
                let solids = stemmed.solids(&shape());
                let shrubs = off_crag(&stemmed, 1);

                test("every shrub is solid as wide as its stems", || {
                    assert!(!shrubs.is_empty());
                    for shrub in &shrubs {
                        let solid = solids.iter().find(|s| s.center == shrub.position.xz());
                        assert_eq!(solid.map(|s| s.radius), Some(0.3 * shrub.scale));
                    }
                    assert_eq!(solids.len(), shrubs.len() + off_crag(&stemmed, 0).len());
                });

                test("without stems they're walked through", || {
                    let solids = plain.solids(&shape());
                    let mut shrubs = off_crag(&plain, 1).into_iter();
                    assert!(
                        shrubs.all(|shrub| {
                            solids.iter().all(|s| s.center != shrub.position.xz())
                        })
                    );
                });
            });
        });

        given("stems with no width", || {
            let problem = |radius: &str| {
                let with = format!("reach: 50.0, stem_radius: Some({radius}))");
                ZoneDressing::parse(&DRESSING.replace("reach: 50.0)", &with)).unwrap_err()
            };

            when("it's read", || {
                test("zero and less are rejected", || {
                    for radius in ["0.0", "-1.0"] {
                        let error = problem(radius);
                        assert!(
                            error.contains("fern.gltf's stems need a radius above zero"),
                            "{error}"
                        );
                    }
                });
            });
        });
    }

    #[spec]
    fn wood_with_tops() {
        given("a wood whose oaks are stumps with a peak", || {
            let plain = "reach: 150.0,";
            let topped = "reach: 150.0, top: Some(0.6), peaks: \
                [StandRound(at: (1.0, 0.0), radius: 0.2, top: 0.9)],";
            assert!(DRESSING.contains(plain));
            let text = DRESSING.replace(plain, topped);
            let stumps = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

            when("it's planted", || {
                test("everything lands where it did without them", || {
                    assert_eq!(stumps.props(), planted().props());
                });

                test(
                    "each has its circle and a peak that turns and grows with it",
                    || {
                        let solids = stumps.topped_solids(&shape());
                        let at = solids.iter().position(|(_, top)| top.is_finite()).unwrap();
                        let ((trunk, low), (peak, high)) = (solids[at], solids[at + 1]);
                        let prop = stumps
                            .props()
                            .iter()
                            .find(|p| p.position.xz() == trunk.center);
                        let prop = prop.unwrap();
                        assert_eq!(low, prop.position.y + 0.6 * prop.scale);
                        assert_eq!(high, prop.position.y + 0.9 * prop.scale);
                        assert!((peak.center.distance(trunk.center) - prop.scale).abs() < 0.001);
                        assert_eq!(peak.radius, 0.2 * prop.scale);
                    },
                );
            });
        });

        given(
            "a wood whose oaks have a low skirt off their middle",
            || {
                let skirted = "reach: 150.0, top: Some(1.0), peaks: \
                [StandRound(at: (0.4, 0.3), radius: 0.8, top: 0.3)],";
                let text = DRESSING.replace("reach: 150.0,", skirted);
                let wood = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

                when("it's planted", || {
                    let solids = wood.topped_solids(&shape());

                    test(
                        "each skirt is wider and lower than its circle, and turns with it",
                        || {
                            let mut oaks = wood.props().iter().filter(|prop| prop.planting == 0);
                            let oak = oaks.find(|prop| prop.position.x < 100.0).unwrap();
                            let at = solids
                                .iter()
                                .position(|(solid, _)| solid.center == oak.position.xz())
                                .unwrap();
                            let ((trunk, high), (skirt, low)) = (solids[at], solids[at + 1]);
                            let offset = Quat::from_rotation_y(oak.yaw) * Vec3::new(0.4, 0.0, 0.3);
                            let middle = oak.position.xz() + offset.xz() * oak.scale;

                            assert!(skirt.center.distance(middle) < 0.001, "{}", skirt.center);
                            assert_eq!(skirt.radius, 0.8 * oak.scale);
                            assert!(skirt.radius > trunk.radius && low < high);
                        },
                    );
                });
            },
        );

        given("tops with no size", || {
            let problem = |top: &str| {
                let with = format!("reach: 50.0, {top})");
                ZoneDressing::parse(&DRESSING.replace("reach: 50.0)", &with)).unwrap_err()
            };

            when("it's read", || {
                test("they're rejected", || {
                    for top in [
                        "top: Some(0.0)",
                        "peaks: [StandRound(at: (0.0, 0.0), radius: 0.0, top: 1.0)]",
                        "peaks: [StandRound(at: (0.0, 0.0), radius: 1.0, top: 0.0)]",
                    ] {
                        let error = problem(top);
                        assert!(error.contains("has a top with no size"), "{error}");
                    }
                });
            });
        });
    }

    #[spec]
    fn wood_with_boxes() {
        given("a wood whose ferns are fallen limbs", || {
            let boxes = "reach: 50.0, solid_boxes: [StandBox(at: (2.0, 1.0), size: (4.0, 1.0), turn: 0.5, top: 0.5)])";
            let text = DRESSING.replace("reach: 50.0)", boxes);
            let boxed = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

            when("it's planted", || {
                test("everything lands where it did without them", || {
                    assert_eq!(boxed.props(), planted().props());
                });
            });

            when("its boxes are listed", || {
                let walls = boxed.low_solids(&shape());
                let limbs: Vec<_> = boxed
                    .props()
                    .iter()
                    .filter(|prop| prop.planting == 1 && prop.position.x < 90.0)
                    .collect();

                test("each turns and scales with its plant", || {
                    assert!(!limbs.is_empty());
                    for limb in &limbs {
                        let turned = Quat::from_rotation_y(limb.yaw) * Vec3::new(2.0, 0.0, 1.0);
                        let middle = limb.position.xz() + turned.xz() * limb.scale;
                        let wanted =
                            Block::new(middle, Vec2::new(4.0, 1.0) * limb.scale, limb.yaw + 0.5);
                        let near = |wall: &Block| wall.center.distance(wanted.center) < 0.001;
                        let (wall, top) = walls.iter().find(|(wall, _)| near(wall)).unwrap();
                        assert_eq!(*top, limb.position.y + 0.5 * limb.scale);
                        for (got, corner) in wall.corners().into_iter().zip(wanted.corners()) {
                            assert!(got.distance(corner) < 0.001, "{got} {corner}");
                        }
                    }
                });

                test("none lies wholly on blocked land", || {
                    let shape = shape();
                    assert!(walls.iter().all(|(wall, _)| {
                        wall.corners()
                            .into_iter()
                            .chain([wall.center])
                            .any(|at| !shape.is_blocked(at))
                    }));
                });
            });
        });

        given("boxes with no size", || {
            let problem = |size: &str| {
                let with = format!("reach: 50.0, solid_boxes: [StandBox(at: (0.0, 0.0), {size})])");
                ZoneDressing::parse(&DRESSING.replace("reach: 50.0)", &with)).unwrap_err()
            };

            when("it's read", || {
                test("they're rejected", || {
                    for size in [
                        "size: (0.0, 1.0), top: 1.0",
                        "size: (1.0, -1.0), top: 1.0",
                        "size: (1.0, 1.0), top: 0.0",
                    ] {
                        let error = problem(size);
                        assert!(
                            error.contains("fern.gltf has a box with no size"),
                            "{error}"
                        );
                    }
                });
            });
        });
    }

    #[spec]
    fn keeping_lures_in_sight() {
        given("a site that's first seen across a wood", || {
            let text = DRESSING.replace(
                "site_clearance: 4.0,",
                "site_clearance: 4.0, lure_clearance: 20.0,",
            );
            let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());
            let (from, to) = (Vec2::new(0.0, 50.0), Vec2::new(0.0, 100.0));
            let in_lane = |prop: &&PlacedProp| {
                let at = prop.position.xz();
                at.distance(nearest_on(from, to, at)) < 10.0
            };
            let stands: Vec<&Stand> = dressing.stands().collect();
            let tall = |prop: &&PlacedProp| stands[prop.planting].solid_radius > 0.0;

            when("it's planted", || {
                test("no tree stands in the way", || {
                    assert_eq!(
                        dressing.props().iter().filter(in_lane).filter(tall).count(),
                        0
                    );
                });

                test("ferns still grow there", || {
                    assert!(dressing.props().iter().filter(in_lane).count() > 0);
                });
            });
        });
    }

    #[spec]
    fn overlapping_regions() {
        given(
            "a wood with a glade listed before it, planted only near the glade",
            || {
                let glade = r#"DressedRegion(name: "the glade", why: "Deer keep it open",
                outline: [(-150.0, -150.0), (-50.0, -150.0), (-50.0, -50.0), (-150.0, -50.0)],
                ground: (0.3, 0.4, 0.2), stands: []),"#;
                let text = DRESSING
                    .replacen("regions: [", &format!("regions: [{glade}"), 1)
                    .replace("canopy: 15.0,", "canopy: 15.0, band: Some(30.0),");
                let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());
                let authored = dressing.authored();

                when("it's planted", || {
                    test("the glade stays open, because it's listed first", || {
                        let inside =
                            |prop: &PlacedProp| authored.regions[0].contains(prop.position.xz());
                        assert!(!dressing.props().iter().any(inside));
                    });

                    test("the wood only grows within its band", || {
                        let far = |prop: &PlacedProp| authored.regions[0].depth(prop.position.xz());
                        assert!(!dressing.props().is_empty());
                        assert!(dressing.props().iter().all(|prop| far(prop) < 30.0));
                    });
                });
            },
        );
    }

    #[spec]
    fn wearing_ground_bare() {
        given("dirt that bends at the hut", || {
            let text = with_dirt(
                r#"Dirt(name: "the path", why: "Feet wore it", width: 4.0, color: (0.4, 0.3, 0.2),
                    line: [(-150.0, 100.0), (-150.0, 0.0), (0.0, 0.0)])"#,
            );
            let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

            when("spots on and beside it are checked", || {
                test(
                    "it reaches half its width, and as far past as asked",
                    || {
                        let beside = Vec2::new(-75.0, 3.0);
                        assert!(dressing.is_dirt(Vec2::new(-75.0, 1.0), 0.0));
                        assert!(!dressing.is_dirt(beside, 0.0));
                        assert!(dressing.is_dirt(beside, 1.5));
                    },
                );

                test("it stops where its line does", || {
                    assert!(!dressing.is_dirt(Vec2::new(50.0, 0.0), 0.0));
                });
            });

            when("it's planted", || {
                test("nothing grows on it", || {
                    let mut props = dressing.props().iter();
                    assert!(props.all(|prop| !dressing.is_dirt(prop.position.xz(), 0.0)));
                    assert!(dressing.props().len() < planted().props().len());
                });
            });
        });

        given(
            "a rutted path that strays from its line, over a yard",
            || {
                let text = with_dirt(
                    r#"Dirt(name: "the path", why: "Carts wore it", width: 4.0, color: (0.4, 0.3, 0.2),
                    ruts: 0.8, bend: 2.0, line: [(-100.0, 0.0), (100.0, 0.0)]),
                Dirt(name: "the yard", why: "Pigs wore it", width: 20.0, color: (0.4, 0.3, 0.2),
                    line: [(100.0, 0.0)])"#,
                );
                let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());
                let path = &dressing.authored().dirt[0];
                let ends = [point(path.line[0]), point(path.line[1])];
                let strays =
                    |x: f32| nearest_on_bends(ends[0], ends[1], path.bend, Vec2::new(x, 0.0)).y;

                when("the middle of the path is followed", || {
                    let all: Vec<_> = (-100..=100).map(|x| strays(x as f32)).collect();

                    test("it bends to both sides, and no farther than asked", || {
                        assert!(all.iter().any(|y| *y > 0.8), "{all:?}");
                        assert!(all.iter().any(|y| *y < -0.8), "{all:?}");
                        assert!(all.iter().all(|y| y.abs() <= 2.0), "{all:?}");
                    });

                    test("it meets its line at both ends", || {
                        assert_eq!((strays(-100.0), strays(100.0)), (0.0, 0.0));
                    });
                });

                when("spots on it are asked about", || {
                    test(
                        "a spot in its middle is half its width deep, in its ruts",
                        || {
                            let dirt = dressing
                                .dirt_near(Vec2::new(0.0, strays(0.0)), 0.0)
                                .unwrap();
                            assert!(dirt.from_middle < 0.01, "{dirt:?}");
                            assert!((dirt.depth - 2.0).abs() < 0.01, "{dirt:?}");
                            assert_eq!(dirt.ruts, 0.8);
                        },
                    );

                    test("where it meets the yard, the deeper dirt counts", || {
                        let dirt = dressing.dirt_near(Vec2::new(100.0, 0.0), 0.0).unwrap();
                        assert_eq!((dirt.depth, dirt.ruts), (10.0, 0.0));
                    });

                    test("there's no dirt beside it", || {
                        assert_eq!(dressing.dirt_near(Vec2::new(0.0, 10.0), 0.0), None);
                    });

                    test(
                        "a spot just off it has a depth below zero, and points back to it",
                        || {
                            let spot = Vec2::new(0.0, strays(0.0) + 2.5);
                            assert_eq!(dressing.dirt_near(spot, 0.0), None);
                            let dirt = dressing.dirt_near(spot, 1.0).unwrap();
                            assert!(dirt.depth < 0.0 && dirt.depth > -1.0, "{dirt:?}");
                            assert!(dirt.inward.y < 0.0, "{dirt:?}");
                        },
                    );
                });
            },
        );

        given("dirt with no width, no line, and no reason", || {
            let problems = |dirt: &str| ZoneDressing::parse(&with_dirt(dirt)).unwrap_err();

            when("it's read", || {
                test("each problem is reported", || {
                    let flat = r#"Dirt(name: "a", why: "w", width: 0.0, color: (0.0, 0.0, 0.0), line: [(0.0, 0.0)])"#;
                    let empty =
                        r#"Dirt(name: "b", why: "", width: 4.0, color: (0.0, 0.0, 0.0), line: [])"#;
                    assert!(problems(flat).contains("a: it needs a line and a width"));
                    assert!(problems(empty).contains("b: it needs a line and a width"));
                    assert!(problems(empty).contains("b: no reason given"));
                });
            });
        });

        given("a path with more bends than the ground can draw", || {
            let points = vec!["(0.0, 0.0)"; MAX_DIRT_LEGS + 2].join(", ");
            let text = with_dirt(&format!(
                r#"Dirt(name: "the path", why: "w", width: 4.0, color: (0.0, 0.0, 0.0), line: [{points}])"#
            ));

            when("it's read", || {
                let error = ZoneDressing::parse(&text).unwrap_err();

                test("it says how many legs the ground can draw", || {
                    assert!(
                        error.contains("49 legs of dirt, and the ground can draw 48"),
                        "{error}"
                    );
                });
            });
        });
    }

    #[spec]
    fn following_a_place() {
        given("a wood with air of its own", || {
            let dressing = planted();
            let open = dressing.authored().mood.air;

            when("the air is asked for outside it", || {
                let at = Vec2::new(500.0, 0.0);

                test("it's the zone's", || {
                    assert_eq!(dressing.air_at(at), open);
                });

                test("nothing stands there", || {
                    assert_eq!(dressing.canopy_at(at), 0.0);
                    assert!(dressing.region_at(at).is_none());
                });
            });

            when("the air is asked for deep inside it", || {
                let air = dressing.air_at(Vec2::ZERO);

                test("it's the wood's", || {
                    assert_eq!(air, dressing.authored().regions[0].air.unwrap());
                    assert_eq!(dressing.canopy_at(Vec2::ZERO), 15.0);
                });
            });

            when("the air is asked for halfway in from the edge", || {
                let air = dressing.air_at(Vec2::new(-180.0, 0.0));

                test("it's halfway between the two, by ratio", || {
                    let wood = dressing.authored().regions[0].air.unwrap();
                    let halfway = open.towards(wood, 0.5);
                    assert!((air.end - halfway.end).abs() < 1.0, "{air:?}");
                    assert!((air.end - (9_000.0_f32 * 90.0).sqrt()).abs() < 1.0);
                });
            });

            when("the light inside it is asked for by name", || {
                let authored = dressing.authored();
                let mood = authored.mood_in("the wood").unwrap();

                test("it's the zone's light, in the wood's air", || {
                    let wood = authored.regions[0].air.unwrap();
                    assert_eq!(
                        mood,
                        ZoneMood {
                            air: wood,
                            ..authored.mood
                        }
                    );
                });
            });

            when("the light is asked for in a region it doesn't have", || {
                test("there's none", || {
                    assert_eq!(dressing.authored().mood_in("the marsh"), None);
                });
            });
        });

        given("a wood with light of its own", || {
            let text = DRESSING.replace(
                "air_depth: 40.0,",
                "air_depth: 40.0, light: Some(Light(exposure_ev100: 12.0, sky_light: 3.0, bounce: Bounce(color: (0.8, 0.6, 0.4), strength: 200.0), saturation: 0.6, contrast: 1.2)),",
            );
            let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());
            let open = dressing.authored().mood.light();
            let wood = dressing.authored().regions[0].light.unwrap();

            when("a viewer walks in", || {
                test(
                    "the light is the zone's outside, and the wood's inside",
                    || {
                        assert_eq!(dressing.light_at(Vec2::new(500.0, 0.0)), open);
                        assert_eq!(dressing.light_at(Vec2::ZERO), wood);
                    },
                );

                test("it's halfway between the two at half the depth", || {
                    let light = dressing.light_at(Vec2::new(-180.0, 0.0));
                    assert!((light.exposure_ev100 - 13.0).abs() < 0.01, "{light:?}");
                    assert!((light.sky_light - 2.0).abs() < 0.01, "{light:?}");
                    assert!((light.saturation - 0.7).abs() < 0.01, "{light:?}");
                    assert!((light.bounce.strength - 100.0).abs() < 1.0, "{light:?}");
                    assert!((light.bounce.color.0 - 0.9).abs() < 0.01, "{light:?}");
                });
            });

            when("its light is asked for by name", || {
                test("it's the wood's", || {
                    let mood = dressing.authored().mood_in("the wood").unwrap();
                    assert_eq!(mood.light(), wood);
                });
            });
        });

        given("a region that keeps the zone's air", || {
            let line = "air: Some(Air(color: (0.3, 0.3, 0.3), start: 10.0, end: 90.0)),";
            let text = DRESSING.replace(line, "");
            let dressing = Dressing::plant(ZoneDressing::parse(&text).unwrap(), &shape());

            when("the air is asked for inside it", || {
                test("it's the zone's", || {
                    assert_eq!(dressing.air_at(Vec2::ZERO), dressing.authored().mood.air);
                });

                test("its light is the zone's own", || {
                    let authored = dressing.authored();
                    assert_eq!(authored.mood_in("the wood"), Some(authored.mood));
                });
            });
        });
    }
}
