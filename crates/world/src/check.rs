//! Measures a zone against its design: how long its routes take, how much land is blocked, and
//! what a player can see from where. These numbers can find problems, but they can't show that a
//! place is good. See docs/zone-pipeline.md.

use crate::shape::nearest_on;
use crate::{Block, Landmark, Site, SiteKind, Smoke, SmokeSource, Solid, Zone};
use bevy::prelude::*;

/// What a zone is measured with. The targets come from docs/world/bible.md, through the caller.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckRules {
    /// How high a player's eyes are above the ground.
    pub eye_height: f32,
    /// How fast a player walks a route, in meters per second.
    pub speed: f32,
    /// How many pixels one meter fills at a distance of one meter.
    pub pixels_per_meter: f32,
    /// How many pixels of a landmark have to show for it to read as a clear shape.
    pub readable_pixels: f32,
    /// How far apart ground samples are along a line of sight, in meters.
    pub sight_step: f32,
    /// How far apart a route's sample points are, in meters.
    pub route_step: f32,
    /// How far apart samples of blocked land are, in meters.
    pub area_step: f32,
    /// How far a site has to stand from a place. A player stops at a place, with the camera behind
    /// them, so anything nearer stands in the way of what the place is for.
    pub place_clearance: f32,
    /// How far a viewer inside a wood sees between the trunks before the wood closes in.
    pub wood_sight: f32,
    /// How far to either side of the way they're walking a player notices things, in radians.
    pub glance: f32,
}

/// What a zone measures.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneReport {
    pub routes: Vec<RouteReport>,
    pub places: Vec<PlaceReport>,
    pub sites: Vec<SiteReport>,
    /// How much of the zone's footprint players can't enter, from 0 to 1.
    pub blocked_share: f32,
    /// How much of the ground players can enter shows a site or smoke in some direction, from 0 to
    /// 1. Landmarks don't count, because one seen from everywhere says nothing about where to go.
    pub storied_share: f32,
    /// The spots with no site or smoke in view, one for each stretch of ground, deepest first.
    pub empty_spots: Vec<EmptySpot>,
}

/// Ground where nothing with a story is in view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmptySpot {
    /// The point deepest inside it.
    pub at: Vec2,
    /// How far the walk is from there to somewhere that does have something in view, in meters.
    pub depth: f32,
}

/// What one route measures.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteReport {
    pub name: String,
    pub meters: f32,
    pub minutes: f32,
    /// The longest walk with nothing new coming into view, in seconds.
    pub longest_gap_secs: f32,
    /// Where that walk starts.
    pub longest_gap_from: Vec2,
    /// The longest walk with no new site coming into view, in seconds. Vignettes don't count.
    pub longest_site_gap_secs: f32,
    /// The longest walk with no site or smoke ahead, new or not, in seconds.
    pub longest_empty_secs: f32,
    /// Where that walk starts.
    pub longest_empty_from: Vec2,
    /// Blocked land it runs across, by the two stops on either side.
    pub crosses_blocked: Vec<(String, String)>,
}

/// What can be seen from one place.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceReport {
    pub name: String,
    pub sees: Vec<Sighting>,
}

/// One landmark or site in view, clearly enough to read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub sight: String,
    /// What kind of site this is, or nothing for a landmark.
    pub kind: Option<SiteKind>,
    pub meters: f32,
    pub pixels: f32,
}

/// What one site measures.
#[derive(Clone, Debug, PartialEq)]
pub struct SiteReport {
    pub name: String,
    pub kind: SiteKind,
    /// How much of it shows from where a player first sees it, in pixels.
    pub lure_pixels: f32,
    /// The places it stands too close to.
    pub crowds: Vec<String>,
    /// The sight lines it cuts, as the place and what shows less from there.
    pub hides: Vec<(String, String)>,
    /// Whether any of it stands on land players can't enter.
    pub on_blocked: bool,
}

impl SiteReport {
    /// Whether it leaves every place and sight line as it found them, and can be reached.
    pub fn is_clear(&self) -> bool {
        self.crowds.is_empty() && self.hides.is_empty() && !self.on_blocked
    }
}

/// Something a player can see: a landmark or a site.
struct Sight<'a> {
    name: &'a str,
    kind: Option<SiteKind>,
    at: Vec2,
    height: f32,
    width: f32,
    natural: bool,
}

impl<'a> From<&'a Landmark> for Sight<'a> {
    fn from(landmark: &'a Landmark) -> Self {
        Self {
            name: &landmark.name,
            kind: None,
            at: Vec2::new(landmark.at.0, landmark.at.1),
            height: landmark.height,
            width: landmark.width,
            natural: landmark.natural,
        }
    }
}

impl<'a> From<&'a Site> for Sight<'a> {
    fn from(site: &'a Site) -> Self {
        Self {
            name: &site.name,
            kind: Some(site.kind),
            at: Vec2::new(site.at.0, site.at.1),
            height: site.height(),
            width: site.width(),
            natural: false,
        }
    }
}

impl<'a> Sight<'a> {
    /// A column of smoke. Models aren't read here, so a chimney's is taken to start at the top of its site.
    fn of_smoke(smoke: &'a Smoke, zone: &Zone) -> Option<Self> {
        let (at, from) = match &smoke.rises {
            SmokeSource::Ground { at, from } => (*at, *from),
            SmokeSource::Chimney { site } => {
                let mut sites = zone.shape().sites.iter();
                let site = sites.find(|other| other.name == *site)?;
                (site.at, site.height())
            }
        };
        Some(Self {
            name: &smoke.name,
            kind: None,
            at: Vec2::new(at.0, at.1),
            height: from + smoke.height,
            width: smoke.width,
            natural: false,
        })
    }
}

/// Everything that tells a player something is happening somewhere: sites, signs, and smoke.
fn stories(zone: &Zone) -> impl Iterator<Item = Sight<'_>> {
    let smoke = zone.dressing().map(|dressing| &dressing.authored().smoke);
    let sites = zone.shape().sites.iter().map(Sight::from);
    let smoke = smoke.into_iter().flatten();
    sites.chain(smoke.filter_map(|smoke| Sight::of_smoke(smoke, zone)))
}

/// Whether anything with a story reads from a point. With a way to face, only what's ahead counts.
fn shows_a_story(zone: &Zone, rules: &CheckRules, from: Vec2, facing: Option<Vec2>) -> bool {
    let sites: Vec<&Site> = zone.shape().sites.iter().collect();
    stories(zone)
        .filter(|sight| {
            facing.is_none_or(|way| way.angle_to(sight.at - from).abs() <= rules.glance)
        })
        // Its full height is the most that could show, so this skips most of the slow checks.
        .filter(|sight| {
            sight.height * rules.pixels_per_meter >= rules.readable_pixels * from.distance(sight.at)
        })
        .filter_map(|sight| sighting(zone, rules, from, &sight, &sites))
        .any(|sighting| sighting.pixels >= rules.readable_pixels)
}

fn all_sights(zone: &Zone) -> impl Iterator<Item = Sight<'_>> {
    let shape = zone.shape();
    let landmarks = shape.landmarks.iter().map(Sight::from);
    landmarks.chain(shape.sites.iter().map(Sight::from))
}

/// The longest stretch of a walk between beats of one kind.
#[derive(Default)]
struct Gap {
    last: f32,
    last_at: Vec2,
    longest: f32,
    longest_from: Vec2,
}

impl Gap {
    fn beat(&mut self, walked: f32, at: Vec2) {
        if walked - self.last > self.longest {
            self.longest = walked - self.last;
            self.longest_from = self.last_at;
        }
        self.last = walked;
        self.last_at = at;
    }
}

impl ZoneReport {
    /// The places a player would stand at with nothing to walk towards.
    pub fn dead_ends(&self) -> impl Iterator<Item = &str> {
        self.places
            .iter()
            .filter(|place| place.sees.is_empty())
            .map(|place| place.name.as_str())
    }
}

/// Measures a zone.
pub fn check_zone(zone: &Zone, rules: &CheckRules) -> ZoneReport {
    let (storied_share, empty_spots) = storied_ground(zone, rules);
    ZoneReport {
        storied_share,
        empty_spots,
        routes: zone
            .shape()
            .routes
            .iter()
            .map(|route| route_report(zone, rules, &route.name, &route.stops))
            .collect(),
        places: zone
            .shape()
            .places
            .iter()
            .map(|place| PlaceReport {
                name: place.name.clone(),
                sees: sightings(
                    zone,
                    rules,
                    Vec2::new(place.at.0, place.at.1),
                    Some(&place.name),
                ),
            })
            .collect(),
        sites: zone
            .shape()
            .sites
            .iter()
            .map(|site| site_report(zone, rules, site))
            .collect(),
        blocked_share: blocked_share(zone, rules),
    }
}

fn route_report(zone: &Zone, rules: &CheckRules, name: &str, stops: &[String]) -> RouteReport {
    let shape = zone.shape();
    let at = |stop: &String| shape.position_of(stop).unwrap_or_default();

    let mut meters = 0.0;
    let mut crosses_blocked = Vec::new();
    let mut seen = Vec::new();
    let start = stops.first().map(at).unwrap_or_default();
    let end = stops.last().map(at).unwrap_or_default();
    let mut notices = Gap {
        last_at: start,
        ..Gap::default()
    };
    let mut sites = Gap::default();
    let mut stories = Gap {
        last_at: start,
        ..Gap::default()
    };
    for pair in stops.windows(2) {
        let (from, to) = (at(&pair[0]), at(&pair[1]));
        let length = from.distance(to);
        let steps = (length / rules.route_step).ceil().max(1.0) as u32;
        let mut crossed = false;
        for step in 0..=steps {
            let walked = meters + length * step as f32 / steps as f32;
            let here = from.lerp(to, step as f32 / steps as f32);
            crossed |= shape.is_blocked(here);
            if shows_a_story(zone, rules, here, Some(to - from)) {
                stories.beat(walked, here);
            }
            for sighting in sightings(zone, rules, here, None) {
                if !seen.contains(&sighting.sight) {
                    seen.push(sighting.sight);
                    notices.beat(walked, here);
                    if sighting.kind == Some(SiteKind::Site) {
                        sites.beat(walked, here);
                    }
                }
            }
        }
        if crossed {
            crosses_blocked.push((pair[0].clone(), pair[1].clone()));
        }
        meters += length;
    }
    notices.beat(meters, end);
    sites.beat(meters, end);
    stories.beat(meters, end);

    RouteReport {
        name: name.to_string(),
        meters,
        minutes: meters / rules.speed / 60.0,
        longest_gap_secs: notices.longest / rules.speed,
        longest_gap_from: notices.longest_from,
        longest_site_gap_secs: sites.longest / rules.speed,
        longest_empty_secs: stories.longest / rules.speed,
        longest_empty_from: stories.longest_from,
        crosses_blocked,
    }
}

/// What one site does to the zone around it.
fn site_report(zone: &Zone, rules: &CheckRules, site: &Site) -> SiteReport {
    let shape = zone.shape();
    let footprint: Vec<Solid> = site.parts.iter().flat_map(|p| p.footprint()).collect();
    let blocks: Vec<Block> = site.parts.iter().flat_map(|p| p.blocks()).collect();
    let crowded = |at: Vec2| {
        let gap = |solid: &Solid| at.distance(solid.center) - solid.radius;
        footprint
            .iter()
            .any(|solid| gap(solid) < rules.place_clearance)
            || blocks
                .iter()
                .any(|block| block.distance(at) < rules.place_clearance)
    };
    let places = || {
        let places = shape.places.iter();
        places.map(|place| (&place.name, Vec2::new(place.at.0, place.at.1)))
    };
    let seen_from = Vec2::new(site.seen_from.0, site.seen_from.1);
    let all_sites: Vec<&Site> = shape.sites.iter().collect();
    SiteReport {
        name: site.name.clone(),
        kind: site.kind,
        lure_pixels: sighting(zone, rules, seen_from, &site.into(), &all_sites)
            .map_or(0.0, |seen| seen.pixels),
        crowds: places()
            .filter(|(_, at)| crowded(*at))
            .map(|(name, _)| name.clone())
            .collect(),
        hides: places()
            .flat_map(|(place, at)| {
                all_sights(zone)
                    .filter(move |sight| sight.name != site.name)
                    .filter(move |sight| cuts(zone, rules, at, sight, site))
                    .map(move |sight| (place.clone(), sight.name.to_string()))
            })
            .collect(),
        on_blocked: footprint.iter().any(|solid| shape.is_blocked(solid.center))
            || blocks
                .iter()
                .flat_map(Block::corners)
                .any(|corner| shape.is_blocked(corner)),
    }
}

/// Whether a site makes something that reads from a point show less.
fn cuts(zone: &Zone, rules: &CheckRules, from: Vec2, sight: &Sight, site: &Site) -> bool {
    let pixels =
        |sites: &[&Site]| sighting(zone, rules, from, sight, sites).map_or(0.0, |seen| seen.pixels);
    let open = pixels(&[]);
    open >= rules.readable_pixels && pixels(&[site]) < open
}

/// Every landmark and site readable from a point, except one with the given name.
fn sightings(
    zone: &Zone,
    rules: &CheckRules,
    from: Vec2,
    standing_at: Option<&str>,
) -> Vec<Sighting> {
    let sites: Vec<&Site> = zone.shape().sites.iter().collect();
    all_sights(zone)
        .filter(|sight| standing_at != Some(sight.name))
        .filter_map(|sight| sighting(zone, rules, from, &sight, &sites))
        .filter(|sighting| sighting.pixels >= rules.readable_pixels)
        .collect()
}

/// How much of something shows from a point, past the ground and the given sites.
fn sighting(
    zone: &Zone,
    rules: &CheckRules,
    from: Vec2,
    sight: &Sight,
    sites: &[&Site],
) -> Option<Sighting> {
    let meters = from.distance(sight.at);
    if meters < 1.0 {
        return None;
    }
    let eye = zone.terrain_height(from) + rules.eye_height;
    let ground = zone.terrain_height(sight.at);
    let (base, top) = if sight.natural {
        (ground - sight.height, ground)
    } else {
        (ground, ground + sight.height)
    };
    let steepest = highest_slope(zone, rules, from, sight, eye)
        .max(highest_site(zone, from, sight, eye, sites));
    let hidden_up_to = eye + steepest * meters;
    let shown = (top - hidden_up_to.max(base)).max(0.0);
    Some(Sighting {
        sight: sight.name.to_string(),
        kind: sight.kind,
        meters,
        pixels: shown * rules.pixels_per_meter / meters,
    })
}

/// The steepest climb from the eye to any ground or canopy before the sight. Nothing below that
/// line shows. Its own footprint doesn't count, or a hill would hide its own summit. A viewer in a
/// wood sees between its nearest trunks, and past that the canopy stands in the way.
fn highest_slope(zone: &Zone, rules: &CheckRules, from: Vec2, sight: &Sight, eye: f32) -> f32 {
    let meters = from.distance(sight.at);
    let reach = meters - sight.width * 0.5;
    let steps = (meters / rules.sight_step).ceil().max(2.0) as u32;
    let canopy_at = |at| {
        zone.dressing()
            .map_or(0.0, |dressing| dressing.canopy_at(at))
    };
    let sees_through = if canopy_at(from) > 0.0 {
        rules.wood_sight
    } else {
        0.0
    };
    (1..steps)
        .map(|step| step as f32 / steps as f32)
        .filter(|share| meters * share < reach)
        .map(|share| {
            let at = from.lerp(sight.at, share);
            let canopy = if meters * share > sees_through {
                canopy_at(at)
            } else {
                0.0
            };
            (zone.terrain_height(at) + canopy - eye) / (meters * share)
        })
        .fold(f32::MIN, f32::max)
}

/// The steepest climb from the eye to the top of any part of the given sites on the line of sight.
/// A site doesn't hide itself.
fn highest_site(zone: &Zone, from: Vec2, sight: &Sight, eye: f32, sites: &[&Site]) -> f32 {
    let reach = from.distance(sight.at) - sight.width * 0.5;
    let others = sites.iter().filter(|site| site.name != sight.name);
    others
        .flat_map(|site| &site.parts)
        .flat_map(|part| {
            let height = part.height;
            part.footprint()
                .into_iter()
                .map(move |solid| (solid, height))
        })
        .filter_map(|(solid, height)| {
            let crossing = nearest_on(from, sight.at, solid.center);
            let along = from.distance(crossing);
            let on_line = crossing.distance(solid.center) <= solid.radius;
            (on_line && along > 0.0 && along < reach)
                .then(|| (zone.terrain_height(solid.center) + height - eye) / along)
        })
        .fold(f32::MIN, f32::max)
}

/// Points spread evenly over everything authored in the zone, in rows.
struct Footprint {
    low: Vec2,
    step: f32,
    across: usize,
}

impl Footprint {
    fn of(zone: &Zone, rules: &CheckRules) -> Self {
        let (middle, width) = zone.shape().extent();
        Self {
            low: middle - Vec2::splat(width * 0.5),
            step: rules.area_step,
            across: (width / rules.area_step).ceil() as usize,
        }
    }

    fn len(&self) -> usize {
        self.across * self.across
    }

    fn at(&self, cell: usize) -> Vec2 {
        let (row, column) = (cell / self.across, cell % self.across);
        self.low + (Vec2::new(column as f32, row as f32) + 0.5) * self.step
    }

    /// The cell a point is in, or nothing if it's outside.
    fn cell(&self, at: Vec2) -> Option<usize> {
        let spot = ((at - self.low) / self.step).floor();
        let inside = spot.min_element() >= 0.0 && spot.max_element() < self.across as f32;
        inside.then(|| spot.y as usize * self.across + spot.x as usize)
    }

    fn beside(&self, cell: usize) -> impl Iterator<Item = usize> + use<> {
        let (across, row, column) = (self.across, cell / self.across, cell % self.across);
        [
            (row > 0).then(|| cell - across),
            (row + 1 < across).then(|| cell + across),
            (column > 0).then(|| cell - 1),
            (column + 1 < across).then(|| cell + 1),
        ]
        .into_iter()
        .flatten()
    }

    /// Every open cell that joins up with the given ones, nearest first, with how many steps away
    /// it is.
    fn spread(&self, from: Vec<usize>, open: impl Fn(usize) -> bool) -> Vec<(usize, usize)> {
        let mut seen = vec![false; self.len()];
        let mut found = Vec::new();
        for cell in from {
            if !std::mem::replace(&mut seen[cell], true) {
                found.push((cell, 0));
            }
        }
        let mut next = 0;
        while let Some(&(here, steps)) = found.get(next) {
            for cell in self.beside(here) {
                if open(cell) && !std::mem::replace(&mut seen[cell], true) {
                    found.push((cell, steps + 1));
                }
            }
            next += 1;
        }
        found
    }
}

fn blocked_share(zone: &Zone, rules: &CheckRules) -> f32 {
    let ground = Footprint::of(zone, rules);
    let blocked = (0..ground.len()).filter(|cell| zone.shape().is_blocked(ground.at(*cell)));
    blocked.count() as f32 / ground.len().max(1) as f32
}

/// How much of the ground players can reach shows a story, and where the rest is. Reachable ground
/// is what joins up with the zone's places without crossing blocked land, because the country past a
/// zone's edges isn't blocked where nobody can get to it.
fn storied_ground(zone: &Zone, rules: &CheckRules) -> (f32, Vec<EmptySpot>) {
    let ground = Footprint::of(zone, rules);
    let places = zone.shape().places.iter();
    let starts = places.filter_map(|place| ground.cell(Vec2::new(place.at.0, place.at.1)));
    let reachable = ground.spread(starts.collect(), |cell| {
        !zone.shape().is_blocked(ground.at(cell))
    });
    let (storied, empty): (Vec<usize>, Vec<usize>) = reachable
        .iter()
        .map(|(cell, _)| *cell)
        .partition(|cell| shows_a_story(zone, rules, ground.at(*cell), None));

    let mut is_empty = vec![false; ground.len()];
    for cell in &empty {
        is_empty[*cell] = true;
    }
    let share = storied.len() as f32 / reachable.len().max(1) as f32;
    let mut depths = vec![f32::INFINITY; ground.len()];
    for (cell, steps) in ground.spread(storied, |cell| is_empty[cell]) {
        depths[cell] = steps as f32 * ground.step;
    }

    let mut spots = Vec::new();
    for cell in empty {
        if !is_empty[cell] {
            continue;
        }
        let stretch = ground.spread(vec![cell], |cell| is_empty[cell]);
        let deepest = stretch.iter().map(|(cell, _)| *cell);
        let deepest = deepest.max_by(|a, b| depths[*a].total_cmp(&depths[*b]));
        spots.extend(deepest.map(|cell| EmptySpot {
            at: ground.at(cell),
            depth: depths[cell],
        }));
        for (cell, _) in stretch {
            is_empty[cell] = false;
        }
    }
    spots.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    (share, spots)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;
    use movement::WalkSurface;

    const RULES: CheckRules = CheckRules {
        eye_height: 1.6,
        speed: 5.0,
        pixels_per_meter: 869.0,
        readable_pixels: 35.0,
        sight_step: 10.0,
        route_step: 50.0,
        area_step: 10.0,
        place_clearance: 8.0,
        wood_sight: 85.0,
        glance: 1.05,
    };

    /// Flat land, with a wall of hill between the south and the tower behind it.
    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 0.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [
                Stroke(
                    name: "the wall",
                    why: "It hides the tower",
                    action: Raise(200.0),
                    line: [(-3000.0, 0.0), (3000.0, 0.0)],
                    flat: 20.0,
                    falloff: 10.0,
                ),
            ],
            blocked: [
                BlockedLand(
                    name: "the west",
                    why: "A sheer rock wall",
                    outline: [(-1000.0, 1000.0), (-900.0, 1000.0), (-900.0, 3000.0), (-1000.0, 3000.0)],
                ),
            ],
            landmarks: [
                Landmark(name: "the tower", why: "A lure", at: (0.0, -1000.0),
                    height: 100.0, width: 20.0),
                Landmark(name: "the mast", why: "A lure", at: (0.0, 2000.0),
                    height: 100.0, width: 20.0),
                Landmark(name: "the tick", why: "Too small", at: (300.0, 2000.0),
                    height: 2.0, width: 1.0),
            ],
            places: [
                Place(name: "the south", why: "The arrival", at: (0.0, 1500.0)),
                Place(name: "the north", why: "A lookout", at: (0.0, -500.0)),
                Place(name: "the pit", why: "Behind the wall from everything", at: (-3000.0, 30.0)),
            ],
            routes: [
                Route(name: "the walk", why: "The way across", stops: ["the south", "the mast"]),
                Route(name: "the bad road", why: "It cuts the corner",
                    stops: ["the south", "the west end"]),
            ],
        )
    "#;

    fn zone() -> Zone {
        let text = SHAPE.replace("\"the west end\"", "\"the far west\"").replace(
            "places: [",
            "places: [Place(name: \"the far west\", why: \"A dead end\", at: (-2000.0, 1500.0)),",
        );
        Zone::new(ZoneShape::parse(&text).unwrap(), Vec::new())
    }

    fn place<'a>(report: &'a ZoneReport, name: &str) -> &'a PlaceReport {
        report.places.iter().find(|p| p.name == name).unwrap()
    }

    fn sees(report: &ZoneReport, from: &str, landmark: &str) -> bool {
        place(report, from).sees.iter().any(|s| s.sight == landmark)
    }

    /// Flat land with a tower, a place looking at it, and the given sites.
    fn zone_with_sites(sites: &str) -> Zone {
        let text = format!(
            r#"ZoneShape(
                name: "test vale",
                seed: 7,
                base_height: 0.0,
                detail: Detail(height: 0.0, spacing: 10.0),
                strokes: [],
                blocked: [
                    BlockedLand(name: "the crag", why: "A sheer rock wall",
                        outline: [(0.0, 900.0), (900.0, 900.0), (900.0, 990.0), (0.0, 990.0)]),
                ],
                landmarks: [
                    Landmark(name: "the tower", why: "A lure", at: (0.0, 0.0),
                        height: 100.0, width: 20.0),
                ],
                places: [Place(name: "the gate", why: "The arrival", at: (0.0, 600.0))],
                sites: [{sites}],
                routes: [Route(name: "the walk", why: "The way in",
                    stops: ["the gate", "the tower"])],
            )"#
        );
        Zone::new(ZoneShape::parse(&text).unwrap(), Vec::new())
    }

    fn site(name: &str, kind: &str, at: (f32, f32), height: f32) -> String {
        let (x, y) = at;
        format!(
            r#"Site(name: "{name}", why: "A story", kind: {kind}, at: ({x:?}, {y:?}),
                seen_from: (0.0, 300.0), parts: [
                    SitePart(what: "a block", at: ({x:?}, {y:?}),
                        width: 4.0, depth: 4.0, height: {height:?}),
                ]),"#
        )
    }

    #[spec]
    fn measuring_sites() {
        given("a site well away from the place and its sight line", || {
            let zone = zone_with_sites(&site("the hut", "Site", (100.0, 300.0), 6.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);
                let hut = &report.sites[0];

                test("it's clear", || {
                    assert_eq!(hut.name, "the hut");
                    assert_eq!(hut.kind, SiteKind::Site);
                    assert!(hut.is_clear(), "{hut:?}");
                });

                test("its lure is measured from where it's first seen", || {
                    let expected = 6.0 * RULES.pixels_per_meter / 100.0;
                    assert!((hut.lure_pixels - expected).abs() < 1.0, "{hut:?}");
                });
            });
        });

        given("a site standing on a place's spot", || {
            let zone = zone_with_sites(&site("the post", "Vignette", (0.0, 594.0), 3.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("it's reported, because it's in a player's way", || {
                    assert_eq!(report.sites[0].crowds, vec!["the gate".to_string()]);
                    assert!(!report.sites[0].is_clear());
                });
            });
        });

        given("a post just past a place, in front of the tower", || {
            let zone = zone_with_sites(&site("the post", "Vignette", (0.0, 580.0), 30.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("it's reported as hiding the tower from the place", || {
                    let line = ("the gate".to_string(), "the tower".to_string());
                    assert_eq!(report.sites[0].hides, vec![line]);
                    assert!(!report.sites[0].is_clear());
                });

                test("the place no longer sees what it hides", || {
                    assert!(!sees(&report, "the gate", "the tower"));
                });
            });
        });

        given("a low site on the line, below the view", || {
            let zone = zone_with_sites(&site("the mound", "Vignette", (0.0, 500.0), 0.5));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("it's clear, because the view passes over it", || {
                    assert!(report.sites[0].hides.is_empty(), "{:?}", report.sites[0]);
                });
            });
        });

        given("a site behind the tower", || {
            let zone = zone_with_sites(&site("the barn", "Site", (0.0, -200.0), 300.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("it hides nothing", || {
                    assert!(report.sites[0].hides.is_empty(), "{:?}", report.sites[0]);
                });
            });
        });

        given("a site on blocked land", || {
            let zone = zone_with_sites(&site("the cave", "Site", (100.0, 950.0), 6.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("it's reported, because nobody can reach it", || {
                    assert!(report.sites[0].on_blocked);
                    assert!(!report.sites[0].is_clear());
                });
            });
        });

        given("a site whose lure is judged from its own spot", || {
            let zone = zone_with_sites(&site("the hut", "Site", (0.0, 300.0), 6.0));

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("nothing shows from there", || {
                    assert_eq!(report.sites[0].lure_pixels, 0.0);
                });
            });
        });

        given("a site beside the middle of a route", || {
            let zone = zone_with_sites(&site("the hut", "Site", (20.0, 300.0), 6.0));

            when("the route is measured", || {
                let report = check_zone(&zone, &RULES);
                let walk = &report.routes[0];

                test("it breaks both gaps where it comes into view", || {
                    // It reads 149 m off, so the 50 m samples first show it 200 m along.
                    assert_eq!(walk.longest_gap_secs, 400.0 / RULES.speed);
                    assert_eq!(walk.longest_site_gap_secs, 400.0 / RULES.speed);
                });
            });
        });

        given("a vignette beside the middle of a route", || {
            let zone = zone_with_sites(&site("the grave", "Vignette", (20.0, 300.0), 3.0));

            when("the route is measured", || {
                let report = check_zone(&zone, &RULES);
                let walk = &report.routes[0];

                test("it's something to notice", || {
                    assert!(walk.longest_gap_secs < 600.0 / RULES.speed, "{walk:?}");
                });

                test("it isn't a site worth stopping at", || {
                    assert_eq!(walk.longest_site_gap_secs, 600.0 / RULES.speed);
                });
            });
        });

        given("a place that only a site is in view of", || {
            let hut = site("the hut", "Site", (2000.0, 600.0), 6.0);
            let mut shape = zone_with_sites(&hut).shape().clone();
            shape.landmarks.clear();
            shape.routes.clear();
            shape.places[0].at = (1980.0, 600.0);
            let zone = Zone::new(shape, Vec::new());

            when("it looks around", || {
                let report = check_zone(&zone, &RULES);

                test("the site is its next thing, so it isn't a dead end", || {
                    assert!(sees(&report, "the gate", "the hut"));
                    assert!(report.dead_ends().next().is_none());
                });
            });
        });

        given("a hut beside the start of a route", || {
            let zone = zone_with_sites(&site("the hut", "Waymark", (20.0, 500.0), 3.0));

            when("the route is measured", || {
                let report = check_zone(&zone, &RULES);
                let walk = &report.routes[0];

                test("nothing is ahead once a player has walked past it", || {
                    // The tower is ahead the whole way, but landmarks don't count.
                    let from = walk.longest_empty_from.y;
                    assert!((500.0..=550.0).contains(&from), "{walk:?}");
                    assert_eq!(walk.longest_empty_secs, from / RULES.speed);
                });
            });

            when("the ground is measured", || {
                let report = check_zone(&zone, &RULES);

                test("only the ground near it has a story", || {
                    assert!((0.0..0.5).contains(&report.storied_share), "{report:?}");
                    assert!(report.storied_share > 0.0);
                });

                test(
                    "the emptiest spot is far from it, and none is on blocked land",
                    || {
                        let worst = report.empty_spots[0];
                        assert!(worst.at.distance(Vec2::new(20.0, 500.0)) > 250.0);
                        let mut depths = report.empty_spots.windows(2);
                        assert!(depths.all(|pair| pair[0].depth >= pair[1].depth));
                        let blocked = |spot: &EmptySpot| zone.shape().is_blocked(spot.at);
                        assert!(!report.empty_spots.iter().any(blocked));
                    },
                );
            });
        });

        given("a route with no sites", || {
            let zone = zone_with_sites("");

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("the whole walk is the gap between sites", || {
                    let whole = 600.0 / RULES.speed;
                    assert!((report.routes[0].longest_site_gap_secs - whole).abs() < 0.01);
                });
            });
        });
    }

    #[spec]
    fn seeing_hills() {
        given("a hill with a place on the flat land before it", || {
            let text = r#"
                ZoneShape(
                    name: "test vale",
                    seed: 7,
                    base_height: 0.0,
                    detail: Detail(height: 0.0, spacing: 10.0),
                    strokes: [
                        Stroke(
                            name: "the knoll",
                            why: "It hides what's behind it",
                            action: Raise(100.0),
                            line: [(0.0, 0.0)],
                            flat: 0.0,
                            falloff: 300.0,
                        ),
                    ],
                    blocked: [],
                    landmarks: [
                        Landmark(name: "the top", why: "It draws the eye", at: (0.0, 0.0),
                            height: 100.0, width: 600.0, natural: true),
                    ],
                    places: [Place(name: "the road", why: "The way past", at: (0.0, 1000.0))],
                )
            "#;
            let shape = ZoneShape::parse(text).unwrap();
            let zone = Zone::new(shape.clone(), Vec::new());

            when("it's looked at from a distance", || {
                let report = check_zone(&zone, &RULES);

                test("its own slopes don't hide it", || {
                    let seen = &place(&report, "the road").sees[0];
                    let whole = 100.0 * RULES.pixels_per_meter / 1000.0;
                    assert!((seen.pixels - whole).abs() < 5.0, "{}", seen.pixels);
                });
            });

            when("a body walks onto it", || {
                let pushed = zone.push_out(Vec2::ZERO, 0.5);

                test("it isn't solid, because it's only ground", || {
                    assert_eq!(pushed, Vec2::ZERO);
                });
            });
        });
    }

    /// Flat land where a wood stands between the meadow and a tower. The glade is inside the wood,
    /// and a lantern stands near it.
    const WOODED_SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 0.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [
                BlockedLand(name: "the crag", why: "A sheer rock wall",
                    outline: [(500.0, 900.0), (900.0, 900.0), (900.0, 990.0), (500.0, 990.0)]),
            ],
            landmarks: [
                Landmark(name: "the tower", why: "A lure", at: (0.0, 0.0),
                    height: 100.0, width: 20.0),
                Landmark(name: "the lantern", why: "A lure", at: (0.0, 540.0),
                    height: 50.0, width: 4.0),
            ],
            places: [
                Place(name: "the glade", why: "The arrival", at: (0.0, 600.0)),
                Place(name: "the meadow", why: "The way out", at: (0.0, 800.0)),
            ],
        )
    "#;

    const WOOD: &str = r#"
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
                DressedRegion(
                    name: "the wood", why: "It was never felled",
                    outline: [(-100.0, 500.0), (100.0, 500.0), (100.0, 700.0), (-100.0, 700.0)],
                    ground: (0.2, 0.15, 0.1),
                    air_depth: 40.0, canopy: 30.0,
                    stands: [
                        Stand(model: "oak.gltf", per_hectare: 10.0, scale: (1.0, 1.0),
                            reach: 100.0),
                    ],
                ),
            ],
        )
    "#;

    #[spec]
    fn boxes_count_as_built() {
        given(
            "a small hut whose step reaches out onto a place and a crag",
            || {
                let site = r#"sites: [Site(name: "the holding", why: "Home", kind: Site,
                at: (480.0, 950.0), seen_from: (0.0, 600.0), parts: [
                    SitePart(what: "the hut", at: (480.0, 950.0), width: 2.0, depth: 2.0,
                        height: 3.0, boxes: [Step(at: (15.0, 0.0), size: (12.0, 2.0), height: 0.2)])])],
                places: [Place(name: "the porch", why: "A rest", at: (502.0, 950.0)), "#;
                let shape = WOODED_SHAPE.replace("places: [", site);
                let zone = Zone::new(ZoneShape::parse(&shape).unwrap(), Vec::new());
                let rules = CheckRules {
                    place_clearance: 5.0,
                    ..RULES
                };

                when("the site is measured", || {
                    let report = site_report(&zone, &rules, &zone.shape().sites[0]);

                    test(
                        "the step crowds the place and stands on blocked land",
                        || {
                            assert_eq!(report.crowds, ["the porch"]);
                            assert!(report.on_blocked);
                        },
                    );
                });
            },
        );
    }

    #[spec]
    fn smoke_over_a_house() {
        given(
            "a house whose chimney smokes, and a fire on open ground",
            || {
                let site = r#"sites: [Site(name: "the holding", why: "Home", kind: Site,
                at: (30.0, 600.0), seen_from: (0.0, 600.0), parts: [
                    SitePart(what: "the house", at: (30.0, 600.0), width: 9.0, depth: 6.0,
                        height: 7.0, model: Some("house.gltf"))])], places: ["#;
                let smoke = r#"smoke: [
                Smoke(name: "the hearth", why: "Supper", rises: Chimney(site: "the holding"),
                    height: 11.0, width: 2.0, color: (1.0, 1.0, 1.0)),
                Smoke(name: "the fire", why: "Charcoal", rises: Ground(at: (5.0, 9.0), from: 1.0),
                    height: 11.0, width: 2.0, color: (1.0, 1.0, 1.0)),
            ], regions: ["#;
                let shape = WOODED_SHAPE.replace("places: [", site);
                let zone = Zone::dressed(
                    ZoneShape::parse(&shape).unwrap(),
                    crate::ZoneDressing::parse(&WOOD.replace("regions: [", smoke)).unwrap(),
                );

                when("what tells a story is listed", || {
                    let column = |name| stories(&zone).find(|sight| sight.name == name).unwrap();

                    test("the hearth's smoke stands on the house", || {
                        let hearth = column("the hearth");
                        assert_eq!((hearth.at, hearth.height), (Vec2::new(30.0, 600.0), 18.0));
                    });

                    test("the fire's smoke stands where it was put", || {
                        let fire = column("the fire");
                        assert_eq!((fire.at, fire.height), (Vec2::new(5.0, 9.0), 12.0));
                    });
                });
            },
        );
    }

    #[spec]
    fn seeing_through_a_wood() {
        given("a zone with a wood in it", || {
            let zone = Zone::dressed(
                ZoneShape::parse(WOODED_SHAPE).unwrap(),
                crate::ZoneDressing::parse(WOOD).unwrap(),
            );

            when("sight lines are checked", || {
                let report = check_zone(&zone, &RULES);

                test(
                    "someone in the wood sees between its nearest trunks",
                    || {
                        assert!(sees(&report, "the glade", "the lantern"));
                    },
                );

                test("past those trunks the canopy stands in the way", || {
                    assert!(!sees(&report, "the glade", "the tower"));
                });

                test("someone outside can't see through it either", || {
                    assert!(!sees(&report, "the meadow", "the tower"));
                });
            });
        });

        given("the same land with no wood", || {
            let zone = Zone::new(ZoneShape::parse(WOODED_SHAPE).unwrap(), Vec::new());

            when("sight lines are checked", || {
                let report = check_zone(&zone, &RULES);

                test("the tower shows from both places", || {
                    assert!(sees(&report, "the glade", "the tower"));
                    assert!(sees(&report, "the meadow", "the tower"));
                });
            });
        });
    }

    #[spec]
    fn measuring_a_zone() {
        given("a zone with a wall of hill across it", || {
            let report = check_zone(&zone(), &RULES);

            when("its routes are measured", || {
                let walk = &report.routes[0];
                let bad = &report.routes[1];

                test("length and time follow the stops and the speed", || {
                    assert_eq!(walk.meters, 500.0);
                    assert!((walk.minutes - 500.0 / 5.0 / 60.0).abs() < 0.001);
                });

                test("a clear route crosses nothing", || {
                    assert!(walk.crosses_blocked.is_empty());
                });

                test("a route across blocked land says where", || {
                    let leg = ("the south".to_string(), "the far west".to_string());
                    assert_eq!(bad.crosses_blocked, vec![leg]);
                });
            });

            when("sight lines are checked", || {
                let report = &report;

                test("a landmark in the open can be seen", || {
                    assert!(sees(report, "the south", "the mast"));
                });

                test("the wall hides what's behind it", || {
                    assert!(!sees(report, "the south", "the tower"));
                });

                test("something too small to read doesn't count", || {
                    assert!(!sees(report, "the south", "the tick"));
                });

                test("seeing it is reported with its distance and size", || {
                    let seen = &place(report, "the south").sees[0];
                    assert_eq!(seen.meters, 500.0);
                    assert!(
                        seen.pixels > 150.0 && seen.pixels < 180.0,
                        "{}",
                        seen.pixels
                    );
                });

                test("a place that sees nothing is a dead end", || {
                    assert!(report.dead_ends().any(|name| name == "the pit"));
                });

                test("a place that sees something isn't", || {
                    assert!(!report.dead_ends().any(|name| name == "the south"));
                });
            });

            when("blocked land is measured", || {
                let share = report.blocked_share;

                test("it's the blocked area's share of the footprint", || {
                    let expected = 100.0 * 2000.0 / (6000.0 * 6000.0);
                    assert!((share - expected).abs() < 0.001, "{share}");
                });
            });
        });

        given("a route that goes a long way between new sights", || {
            let text = SHAPE
                .replace(
                    "stops: [\"the south\", \"the mast\"]",
                    "stops: [\"the south\", \"the south end\"]",
                )
                .replace(
                    "places: [",
                    "places: [Place(name: \"the south end\", why: \"Far off\", at: (0.0, 2900.0)),",
                )
                .replace(
                    "stops: [\"the south\", \"the west end\"]",
                    "stops: [\"the south\", \"the north\"]",
                );
            let zone = Zone::new(ZoneShape::parse(&text).unwrap(), Vec::new());

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("the longest gap counts the walk with nothing new", || {
                    let walk = &report.routes[0];
                    assert!((walk.longest_gap_secs - 1400.0 / 5.0).abs() < 1.0);
                    assert_ne!(walk.longest_gap_from, Vec2::ZERO);
                });
            });
        });

        given("a zone with nothing authored", || {
            let text = "ZoneShape(name: \"empty\", seed: 1, base_height: 0.0, \
                detail: Detail(height: 0.0, spacing: 1.0), strokes: [], blocked: [])";
            let zone = Zone::new(ZoneShape::parse(text).unwrap(), Vec::new());

            when("it's measured", || {
                let report = check_zone(&zone, &RULES);

                test("nothing is blocked", || {
                    assert_eq!(report.blocked_share, 0.0);
                });
            });
        });

        given("a place standing on a landmark", || {
            let mut zone_shape = zone().shape().clone();
            zone_shape.places[0].at = (0.0, 2000.0);
            let zone = Zone::new(zone_shape, Vec::new());

            when("it looks around", || {
                let report = check_zone(&zone, &RULES);
                let name = report.places[0].name.clone();

                test("it doesn't see the landmark under its feet", || {
                    assert!(!sees(&report, &name, "the mast"));
                });
            });
        });
    }
}
