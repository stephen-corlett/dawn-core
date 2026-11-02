//! Measures a zone against its design: how long its routes take, how much land is blocked, and
//! what a player can see from where. These numbers can find problems, but they can't show that a
//! place is good. See docs/zone-pipeline.md.

use crate::{Landmark, Zone};
use bevy::prelude::*;
use movement::WalkSurface;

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
}

/// What a zone measures.
#[derive(Clone, Debug, PartialEq)]
pub struct ZoneReport {
    pub routes: Vec<RouteReport>,
    pub places: Vec<PlaceReport>,
    /// How much of the zone's footprint players can't enter, from 0 to 1.
    pub blocked_share: f32,
}

/// What one route measures.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteReport {
    pub name: String,
    pub meters: f32,
    pub minutes: f32,
    /// The longest walk with no new landmark coming into view, in seconds.
    pub longest_gap_secs: f32,
    /// Blocked land it runs across, by the two stops on either side.
    pub crosses_blocked: Vec<(String, String)>,
}

/// What can be seen from one place.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceReport {
    pub name: String,
    pub sees: Vec<Sighting>,
}

/// One landmark in view, clearly enough to read.
#[derive(Clone, Debug, PartialEq)]
pub struct Sighting {
    pub landmark: String,
    pub meters: f32,
    pub pixels: f32,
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
    ZoneReport {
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
        blocked_share: blocked_share(zone, rules),
    }
}

fn route_report(zone: &Zone, rules: &CheckRules, name: &str, stops: &[String]) -> RouteReport {
    let shape = zone.shape();
    let at = |stop: &String| shape.position_of(stop).unwrap_or_default();

    let mut meters = 0.0;
    let mut crosses_blocked = Vec::new();
    let mut seen = Vec::new();
    let mut last_new = 0.0;
    let mut longest_gap: f32 = 0.0;
    for pair in stops.windows(2) {
        let (from, to) = (at(&pair[0]), at(&pair[1]));
        let length = from.distance(to);
        let steps = (length / rules.route_step).ceil().max(1.0) as u32;
        let mut crossed = false;
        for step in 0..=steps {
            let walked = meters + length * step as f32 / steps as f32;
            let here = from.lerp(to, step as f32 / steps as f32);
            crossed |= shape.is_blocked(here);
            for sighting in sightings(zone, rules, here, None) {
                if !seen.contains(&sighting.landmark) {
                    seen.push(sighting.landmark);
                    longest_gap = longest_gap.max(walked - last_new);
                    last_new = walked;
                }
            }
        }
        if crossed {
            crosses_blocked.push((pair[0].clone(), pair[1].clone()));
        }
        meters += length;
    }
    longest_gap = longest_gap.max(meters - last_new);

    RouteReport {
        name: name.to_string(),
        meters,
        minutes: meters / rules.speed / 60.0,
        longest_gap_secs: longest_gap / rules.speed,
        crosses_blocked,
    }
}

/// Every landmark readable from a point, except one with the given name.
fn sightings(
    zone: &Zone,
    rules: &CheckRules,
    from: Vec2,
    standing_at: Option<&str>,
) -> Vec<Sighting> {
    zone.shape()
        .landmarks
        .iter()
        .filter(|sight| standing_at != Some(sight.name.as_str()))
        .filter_map(|sight| sighting(zone, rules, from, sight))
        .filter(|sighting| sighting.pixels >= rules.readable_pixels)
        .collect()
}

fn sighting(zone: &Zone, rules: &CheckRules, from: Vec2, sight: &Landmark) -> Option<Sighting> {
    let target = Vec2::new(sight.at.0, sight.at.1);
    let meters = from.distance(target);
    if meters < 1.0 {
        return None;
    }
    let eye = zone.ground_height(from) + rules.eye_height;
    let ground = zone.ground_height(target);
    let (base, top) = if sight.natural {
        (ground - sight.height, ground)
    } else {
        (ground, ground + sight.height)
    };
    let steepest = highest_slope(zone, rules, from, sight, meters, eye);
    let hidden_up_to = eye + steepest * meters;
    let shown = (top - hidden_up_to.max(base)).max(0.0);
    Some(Sighting {
        landmark: sight.name.clone(),
        meters,
        pixels: shown * rules.pixels_per_meter / meters,
    })
}

/// The steepest climb from the eye to any ground before the landmark. Nothing below that line
/// shows. The landmark's own footprint doesn't count, or a hill would hide its own summit.
fn highest_slope(
    zone: &Zone,
    rules: &CheckRules,
    from: Vec2,
    sight: &Landmark,
    meters: f32,
    eye: f32,
) -> f32 {
    let target = Vec2::new(sight.at.0, sight.at.1);
    let reach = meters - sight.width * 0.5;
    let steps = (meters / rules.sight_step).ceil().max(2.0) as u32;
    (1..steps)
        .map(|step| step as f32 / steps as f32)
        .filter(|share| meters * share < reach)
        .map(|share| {
            let ground = zone.ground_height(from.lerp(target, share));
            (ground - eye) / (meters * share)
        })
        .fold(f32::MIN, f32::max)
}

fn blocked_share(zone: &Zone, rules: &CheckRules) -> f32 {
    let shape = zone.shape();
    let (middle, width) = shape.extent();
    let across = (width / rules.area_step).ceil() as u32;
    if across == 0 {
        return 0.0;
    }
    let low = middle - Vec2::splat(width * 0.5);
    let blocked = (0..across)
        .flat_map(|x| (0..across).map(move |z| Vec2::new(x as f32 + 0.5, z as f32 + 0.5)))
        .filter(|cell| shape.is_blocked(low + cell * rules.area_step))
        .count();
    blocked as f32 / (across * across) as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;

    const RULES: CheckRules = CheckRules {
        eye_height: 1.6,
        speed: 5.0,
        pixels_per_meter: 869.0,
        readable_pixels: 35.0,
        sight_step: 10.0,
        route_step: 50.0,
        area_step: 10.0,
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
        place(report, from)
            .sees
            .iter()
            .any(|s| s.landmark == landmark)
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
