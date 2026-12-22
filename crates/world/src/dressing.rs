//! What a zone looks like over its shape: its mood, and what grows on each region. Dressing is
//! read from text like a shape, and every region and cleared line has a name and a reason. Both
//! sides plant it the same way, because trunks stop players. Nothing here lures or rewards a player,
//! because scatter never carries what matters. See docs/zone-pipeline.md.

use crate::shape::{Point, inside_outline, nearest_on, outline_edges, point};
use crate::{PlacedProp, Solid, ZoneShape, terrain};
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
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let ratio = |a: f32, b: f32| ops::powf(a, 1.0 - share) * ops::powf(b, share);
        Self {
            color: (
                mix(self.color.0, other.color.0),
                mix(self.color.1, other.color.1),
                mix(self.color.2, other.color.2),
            ),
            start: ratio(self.start, other.start),
            end: ratio(self.end, other.end),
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
    #[serde(default)]
    pub turf: Option<Turf>,
    /// The air deep inside the region, or nothing to keep the zone's own.
    #[serde(default)]
    pub air: Option<Air>,
    /// How far in from the edge its air takes to arrive.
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
    /// The radius players can't walk through. Zero means they walk straight through.
    #[serde(default)]
    pub solid_radius: f32,
    /// How far from the camera the real model is drawn.
    pub reach: f32,
    /// What stands for it past that, or nothing if it's too small to miss.
    #[serde(default)]
    pub stand_in: Option<StandIn>,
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
    pub at: Point,
    /// How far above the ground it starts.
    pub from: f32,
    /// How tall the column is.
    pub height: f32,
    /// How wide it is at its top.
    pub width: f32,
    pub color: Rgb,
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
}

impl Dirt {
    /// Each straight stretch of it.
    pub(crate) fn legs(&self) -> impl Iterator<Item = (Vec2, Vec2)> {
        line_legs(&self.line)
    }

    /// Whether a point is on the dirt, or this close to it.
    fn covers(&self, at: Vec2, margin: f32) -> bool {
        let reach = self.width * 0.5 + margin;
        self.legs()
            .any(|(from, to)| at.distance(nearest_on(from, to, at)) <= reach)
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
            ..self.mood
        })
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
            if region.air.is_some() && region.air_depth <= 0.0 {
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

    /// The trunks and rocks a player can reach. Anything on blocked land can't be touched, so it
    /// needn't be checked on every move.
    pub fn solids(&self, shape: &ZoneShape) -> Vec<Solid> {
        let stands: Vec<&Stand> = self.stands().collect();
        self.props
            .iter()
            .filter(|prop| stands[prop.planting].solid_radius > 0.0)
            .filter(|prop| !shape.is_blocked(prop.position.xz()))
            .map(|prop| Solid {
                center: prop.position.xz(),
                radius: stands[prop.planting].solid_radius * prop.scale,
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

    /// The air around a viewer here, which thickens from a region's edge towards its heart.
    pub fn air_at(&self, at: Vec2) -> Air {
        let open = self.authored.mood.air;
        let region = self.region_at(at);
        region
            .and_then(|region| Some((region, region.air?)))
            .map_or(open, |(region, air)| {
                let share = (region.depth(at) / region.air_depth).clamp(0.0, 1.0);
                open.towards(air, terrain::smooth(share))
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
