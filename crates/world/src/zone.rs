use crate::{
    Block, Dressing, LowSolids, PRACTICE_POST_RADIUS, SitePart, Solid, Solids, Steps, ZoneDressing,
    ZoneShape,
};
use bevy::prelude::*;
use movement::WalkSurface;
use std::path::Path;

/// The file beside a shape that dresses it. A shape with none is a blockout.
const DRESSING_FILE: &str = "dressing.ron";
/// How many times low solids and everything else are tried in turn.
const PASSES: usize = 4;

/// A zone players can walk on: its authored shape, and the solid things standing on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    shape: ZoneShape,
    solids: Solids,
    lows: LowSolids,
    steps: Steps,
    dressing: Option<Dressing>,
}

impl Zone {
    /// Landmarks and sites are solid as well as the things passed in, so nobody walks through a
    /// tower or a house.
    pub fn new(shape: ZoneShape, solids: Vec<Solid>) -> Self {
        let solids = solids.into_iter().map(|solid| (solid, f32::INFINITY));
        Self::built(shape, solids.collect(), Vec::new())
    }

    fn built(shape: ZoneShape, mut solids: Vec<(Solid, f32)>, mut lows: Vec<(Block, f32)>) -> Self {
        let endless = |solid: Solid| (solid, f32::INFINITY);
        let built = shape.landmarks.iter().filter(|sight| !sight.natural);
        solids.extend(built.map(|sight| {
            endless(Solid {
                center: Vec2::new(sight.at.0, sight.at.1),
                radius: sight.foot.unwrap_or(sight.width) * 0.5,
            })
        }));
        solids.extend(shape.practice_posts.iter().map(|&(x, z)| {
            endless(Solid {
                center: Vec2::new(x, z),
                radius: PRACTICE_POST_RADIUS,
            })
        }));
        let parts = shape.sites.iter().flat_map(|site| &site.parts);
        let standing: Vec<&SitePart> = parts.filter(|part| !part.walkable).collect();
        for part in &standing {
            let ground = shape.height(Vec2::new(part.at.0, part.at.1));
            let rounds = part.rounds().map(|(round, top)| (round, ground + top));
            match part.shapes_its_own_ground() {
                true => solids.extend(rounds),
                false => solids.extend(part.footprint().into_iter().map(endless)),
            }
        }
        let parts = shape.sites.iter().flat_map(|site| &site.parts);
        solids.extend(parts.filter_map(SitePart::stems).map(endless));
        let rounds = solids.iter().filter(|(_, top)| top.is_finite());
        let rounds: Vec<(Solid, f32)> = rounds.copied().collect();
        let walls = standing.iter().flat_map(|part| part.walls()).collect();
        lows.extend(standing.iter().flat_map(|part| {
            let ground = shape.height(Vec2::new(part.at.0, part.at.1));
            part.lows().map(move |(block, top)| (block, ground + top))
        }));
        let steps = standing.iter().flat_map(|part| {
            let ground = shape.height(Vec2::new(part.at.0, part.at.1));
            part.steps()
                .map(move |(block, height)| (block, ground + height))
        });
        Self {
            steps: Steps::new(steps.collect()),
            lows: LowSolids::new(lows).with_rounds(rounds),
            shape,
            solids: Solids::with_tops(solids).with_walls(walls),
            dressing: None,
        }
    }

    /// A zone with everything planted on it. Trunks and rocks are solid too.
    pub fn dressed(shape: ZoneShape, dressing: ZoneDressing) -> Self {
        let dressing = Dressing::plant(dressing, &shape);
        let solids = dressing.topped_solids(&shape);
        let lows = dressing.low_solids(&shape);
        Self {
            dressing: Some(dressing),
            ..Self::built(shape, solids, lows)
        }
    }

    pub fn shape(&self) -> &ZoneShape {
        &self.shape
    }

    /// How high the ground is as it's drawn, and as things are put on it. Steps don't raise it,
    /// only what players stand at, which is [`WalkSurface::ground_height`].
    pub fn terrain_height(&self, at: Vec2) -> f32 {
        self.shape.height(at)
    }

    /// Whether something solid at a site stands on a point.
    pub fn is_built_on(&self, at: Vec2) -> bool {
        let parts = self.shape.sites.iter().flat_map(|site| &site.parts);
        parts
            .filter(|part| !part.walkable)
            .any(|part| part.covers(at))
    }

    /// What's planted here, if this isn't a blockout.
    pub fn dressing(&self) -> Option<&Dressing> {
        self.dressing.as_ref()
    }
}

/// Reads a zone from its shape file, and the dressing beside it if there is one.
pub fn load_zone(file: &str) -> Result<Zone, String> {
    let read = |path: &Path| {
        std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))
    };
    let shape = read(Path::new(file))?;
    let shape = ZoneShape::parse(&shape).map_err(|error| format!("{file}: {error}"))?;
    let dressing = Path::new(file).with_file_name(DRESSING_FILE);
    if !dressing.exists() {
        return Ok(Zone::new(shape, Vec::new()));
    }
    let parsed = ZoneDressing::parse(&read(&dressing)?);
    let parsed = parsed.map_err(|error| format!("{}: {error}", dressing.display()))?;
    let lost = parsed.lost_smoke(&shape);
    if !lost.is_empty() {
        return Err(format!("{}: {}", dressing.display(), lost.join("; ")));
    }
    Ok(Zone::dressed(shape, parsed))
}

impl WalkSurface for Zone {
    fn ground_height(&self, at: Vec2) -> f32 {
        self.steps.raise(at, self.terrain_height(at))
    }

    fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        self.push_out_over(at, radius, f32::NEG_INFINITY)
    }

    /// Blocked land goes last, so that nothing can push a player onto it.
    fn push_out_over(&self, at: Vec2, radius: f32, reach: f32) -> Vec2 {
        let mut out = self.solids.push_out_over(at, radius, reach);
        // A push out of a low solid can lead into something else, so they take turns.
        for _ in 0..PASSES {
            let over = self.lows.push_out(out, radius, reach);
            if over == out {
                break;
            }
            out = self.solids.push_out_over(over, radius, reach);
        }
        self.shape.push_out(out, radius)
    }

    fn footing(&self, at: Vec2, radius: f32, feet: f32, step: f32) -> f32 {
        let ground = self.ground_height(at);
        self.lows.footing(at, radius, feet, step, ground)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bdd::spec;
    use movement::WalkSurface;
    use movement::{Body, Dodge, MoveInput, MovementConfig, next_body};

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [
                BlockedLand(
                    name: "the wall",
                    why: "A sheer rock wall",
                    outline: [(10.0, -50.0), (20.0, -50.0), (20.0, 50.0), (10.0, 50.0)],
                ),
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
            route_clearance: 6.0, site_clearance: 4.0, place_clearance: 20.0,
            regions: [
                DressedRegion(
                    name: "the wood", why: "It was never felled",
                    outline: [(-200.0, -200.0), (0.0, -200.0), (0.0, 200.0), (-200.0, 200.0)],
                    ground: (0.2, 0.15, 0.1),
                    air_depth: 40.0, canopy: 15.0,
                    stands: [
                        Stand(model: "oak.gltf", per_hectare: 100.0, scale: (1.0, 1.0),
                            spacing: 8.0, solid_radius: 0.5, reach: 100.0),
                    ],
                ),
            ],
        )
    "#;

    /// Writes zone files into a folder of their own, and returns the shape's path.
    fn zone_files(name: &str, shape: &str, dressing: Option<&str>) -> String {
        let folder = std::env::temp_dir()
            .join(format!("dawn-zone-{}", std::process::id()))
            .join(name);
        std::fs::create_dir_all(&folder).unwrap();
        if let Some(dressing) = dressing {
            std::fs::write(folder.join(DRESSING_FILE), dressing).unwrap();
        }
        let file = folder.join("shape.ron");
        std::fs::write(&file, shape).unwrap();
        file.to_str().unwrap().to_string()
    }

    #[spec]
    fn practice_posts() {
        given("a zone with a practice post", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            shape.practice_posts.push((-5.0, 0.0));
            let zone = Zone::new(shape, Vec::new());

            when("a body walks into it", || {
                let out = zone.push_out(Vec2::new(-5.0, 0.1), 0.4);

                test("the post pushes it out", || {
                    let clear = out.distance(Vec2::new(-5.0, 0.0));
                    assert!((clear - 0.4 - PRACTICE_POST_RADIUS).abs() < 1e-4, "{clear}");
                });
            });
        });
    }

    #[spec]
    fn loading_a_zone() {
        given("a shape with nothing beside it", || {
            let file = zone_files("blockout", SHAPE, None);

            when("it's loaded", || {
                let zone = load_zone(&file).unwrap();

                test("it's a blockout", || {
                    assert!(zone.dressing().is_none());
                });
            });
        });

        given("a shape with a dressing beside it", || {
            let file = zone_files("dressed", SHAPE, Some(DRESSING));

            when("it's loaded", || {
                let zone = load_zone(&file).unwrap();

                test("it's dressed", || {
                    assert!(zone.dressing().is_some());
                });
            });
        });

        given("a dressing that can't be read", || {
            let file = zone_files("bad_dressing", SHAPE, Some("nonsense"));

            when("it's loaded", || {
                let error = load_zone(&file).unwrap_err();

                test("the error names the dressing", || {
                    assert!(error.contains(DRESSING_FILE), "{error}");
                });
            });
        });

        given("smoke from the chimney of a site that isn't there", || {
            let smoke = r#"smoke: [Smoke(
                name: "the hearth", why: "Supper", rises: Chimney(site: "the holding"),
                height: 9.0, width: 2.0, color: (1.0, 1.0, 1.0))], regions: ["#;
            let dressing = DRESSING.replace("regions: [", smoke);
            let file = zone_files("lost_smoke", SHAPE, Some(&dressing));

            when("it's loaded", || {
                let error = load_zone(&file).unwrap_err();

                test("the error names the smoke and the site", || {
                    assert!(error.contains("the hearth"), "{error}");
                    assert!(error.contains("the holding"), "{error}");
                });
            });
        });

        given("a shape that can't be read", || {
            let file = zone_files("bad_shape", "nonsense", None);

            when("it's loaded", || {
                let error = load_zone(&file).unwrap_err();

                test("the error names the shape", || {
                    assert!(error.contains(&file), "{error}");
                });
            });
        });

        given("a shape that isn't there", || {
            let file = "no/such/shape.ron";

            when("it's loaded", || {
                let error = load_zone(file).unwrap_err();

                test("the error names the shape", || {
                    assert!(error.contains(file), "{error}");
                });
            });
        });
    }

    #[spec]
    fn dressed_zones_are_solid() {
        given("a zone with a wood planted on it", || {
            let zone = Zone::dressed(
                ZoneShape::parse(SHAPE).unwrap(),
                ZoneDressing::parse(DRESSING).unwrap(),
            );
            let dressing = zone.dressing().expect("the zone is dressed");
            let trunk = dressing.solids(zone.shape())[0];

            when("a body walks into a trunk", || {
                let pushed = zone.push_out(trunk.center + Vec2::X * 0.1, 0.5);

                test("it stops at the trunk's edge", || {
                    let edge = trunk.radius + 0.5;
                    assert!(pushed.distance(trunk.center) >= edge - 0.001, "{pushed}");
                });
            });
        });
    }

    #[spec]
    fn landmarks_are_solid() {
        given("a zone with a landmark", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            shape.landmarks.push(crate::Landmark {
                name: "the oak".into(),
                why: "Draws the eye".into(),
                at: (-100.0, 0.0),
                height: 120.0,
                width: 40.0,
                natural: false,
                model: None,
                turn: 0.0,
                foot: None,
            });
            let zone = Zone::new(shape, Vec::new());

            when("a body walks into it", || {
                let pushed = zone.push_out(Vec2::new(-90.0, 0.0), 0.5);

                test("it stops at the landmark's edge", || {
                    assert_eq!(pushed, Vec2::new(-79.5, 0.0));
                });
            });
        });
    }

    #[spec]
    fn stems_at_sites_are_solid() {
        given("a site with a shrub that's walkable but has stems", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            shape.sites.push(crate::Site {
                name: "the garden".into(),
                why: "It shows someone kept it".into(),
                kind: crate::SiteKind::Site,
                at: (-100.0, 0.0),
                seen_from: (-200.0, 0.0),
                parts: vec![crate::SitePart {
                    what: "a hazel".into(),
                    at: (-100.0, 0.0),
                    width: 2.0,
                    depth: 2.0,
                    height: 2.0,
                    turn: 0.0,
                    walkable: true,
                    stem_radius: Some(0.5),
                    model: None,
                    scale: 2.0,
                    boxes: Vec::new(),
                }],
            });
            let zone = Zone::new(shape, Vec::new());

            when("a body walks into it", || {
                let pushed = zone.push_out(Vec2::new(-99.5, 0.0), 0.5);

                test("it stops at the stems, scaled with the part", || {
                    assert_eq!(pushed, Vec2::new(-98.5, 0.0));
                });

                test("nothing is built over the ground there", || {
                    assert!(!zone.is_built_on(Vec2::new(-100.0, 0.0)));
                });
            });
        });
    }

    #[spec]
    fn sites_are_solid() {
        given("a zone with a site of a wall and turned earth", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            let part = |what: &str, at, walkable| crate::SitePart {
                what: what.into(),
                at,
                width: 2.0,
                depth: 2.0,
                height: 2.0,
                turn: 0.0,
                walkable,
                stem_radius: None,
                model: None,
                scale: 1.0,
                boxes: Vec::new(),
            };
            shape.sites.push(crate::Site {
                name: "the pen".into(),
                why: "It shows the sow broke out".into(),
                kind: crate::SiteKind::Site,
                at: (-100.0, 0.0),
                seen_from: (-200.0, 0.0),
                parts: vec![
                    part("the wall", (-100.0, 0.0), false),
                    part("the turned earth", (-100.0, 40.0), true),
                ],
            });
            let zone = Zone::new(shape, Vec::new());

            when("a body walks into the wall", || {
                let pushed = zone.push_out(Vec2::new(-99.5, 0.0), 0.5);

                test("it stops at the wall's edge", || {
                    assert_eq!(pushed, Vec2::new(-98.5, 0.0));
                });
            });

            when("a body walks onto the turned earth", || {
                let at = Vec2::new(-99.5, 40.0);

                test("it walks straight over", || {
                    assert_eq!(zone.push_out(at, 0.5), at);
                });
            });
        });
    }

    #[spec]
    fn walking_a_zone() {
        given("a zone with a tree beside a wall", || {
            let zone = Zone::new(
                ZoneShape::parse(SHAPE).unwrap(),
                vec![Solid {
                    center: Vec2::new(8.5, 0.0),
                    radius: 1.0,
                }],
            );

            when("the ground is asked for", || {
                let height = zone.ground_height(Vec2::ZERO);

                test("it comes from the shape", || {
                    assert_eq!(height, zone.shape().base_height);
                });
            });

            when("the tree pushes a body towards the wall", || {
                let pushed = zone.push_out(Vec2::new(8.6, 0.0), 0.5);

                test("the body stays off the wall", || {
                    assert!(pushed.x <= 9.5, "{pushed}");
                });
            });

            when("a body walks into the tree away from the wall", || {
                let pushed = zone.push_out(Vec2::new(7.0, 0.0), 0.5);

                test("the tree stops it", || {
                    assert_eq!(pushed, Vec2::new(7.0, 0.0));
                });
            });
        });
    }

    /// The game's tuning, near enough.
    const WALKING: MovementConfig = MovementConfig {
        sneak_speed: 2.5,
        run_speed: 6.4,
        dodge_lunge_speed: 12.0,
        dodge_lunge_secs: 0.3,
        dodge_rollout_speed: 3.0,
        dodge_rollout_secs: 0.2,
        dodge_recovery_secs: 0.3,
        dodge_recovery_speed: 1.0,
        jump_speed: 7.0,
        gravity: 18.0,
        ground_snap: 0.4,
        step_height: 0.4,
        step_speed: 2.4,
        body_radius: 0.4,
        world_half_extent: 10_000.0,
    };

    /// Holds forward towards a point for some ticks, and returns every body along the way.
    fn walk(zone: &Zone, from: Vec2, to: Vec2, ticks: u32) -> Vec<Body> {
        let along = to - from;
        let input = MoveInput {
            forward: true,
            yaw: crate::yaw_towards(from, to),
            ..default()
        };
        let delta = 1.0 / 64.0;
        let ticks = ticks.min((along.length() / (WALKING.run_speed * delta)).ceil() as u32);
        let start = Body {
            position: from.extend(zone.ground_height(from)).xzy(),
            vertical_speed: 0.0,
            dodge: Dodge::default(),
            sneaking: false,
            drive: None,
        };
        (0..ticks)
            .scan(start, |body, _| {
                *body = next_body(*body, &input, delta, &WALKING, zone);
                Some(*body)
            })
            .collect()
    }

    /// The biggest change of height in one tick, and whether the body ever left the ground.
    fn smoothness(bodies: &[Body]) -> (f32, bool) {
        let rises = bodies.windows(2);
        let rises = rises.map(|pair| (pair[1].position.y - pair[0].position.y).abs());
        let airborne = bodies.iter().any(|body| body.vertical_speed != 0.0);
        (rises.fold(0.0, f32::max), airborne)
    }

    /// A flat zone with one low box across the way east, this wide along the way and this tall.
    fn zone_with_low(wide: f32, top: f32) -> Zone {
        let mut shape = ZoneShape::parse(SHAPE).unwrap();
        let part = ron::from_str(&format!(
            r#"(what: "a pile", at: (-100.0, 0.0), width: 1.0, depth: 1.0, height: 1.0,
                boxes: [Low(at: (0.0, 0.0), size: ({wide:?}, 4.0), top: {top:?})])"#
        ))
        .unwrap();
        shape.sites.push(crate::Site {
            name: "the heap".into(),
            why: "Someone left it".into(),
            kind: crate::SiteKind::Site,
            at: (-100.0, 0.0),
            seen_from: (-200.0, 0.0),
            parts: vec![part],
        });
        Zone::new(shape, Vec::new())
    }

    /// The game's tick.
    const TICK: f32 = 1.0 / 20.0;

    /// Runs east from a spot for some ticks, with whatever else `held` adds at each body.
    fn run(zone: &Zone, from: Vec2, ticks: u32, held: impl Fn(&Body, &mut MoveInput)) -> Vec<Body> {
        let start = Body {
            position: from.extend(zone.footing(from, 0.4, 20.0, 0.4)).xzy(),
            vertical_speed: 0.0,
            dodge: Dodge::default(),
            sneaking: false,
            drive: None,
        };
        let east = crate::yaw_towards(from, from + Vec2::X);
        (0..ticks)
            .scan(start, |body, _| {
                let mut input = MoveInput {
                    forward: true,
                    yaw: east,
                    ..default()
                };
                held(body, &mut input);
                *body = next_body(*body, &input, TICK, &WALKING, zone);
                Some(*body)
            })
            .collect()
    }

    /// Presses jump on the way past a point.
    fn jump_at(x: f32) -> impl Fn(&Body, &mut MoveInput) {
        move |body, input| input.jump = (x..x + 0.4).contains(&body.position.x)
    }

    fn highest(bodies: &[Body]) -> f32 {
        bodies.iter().map(|b| b.position.y).fold(f32::MIN, f32::max)
    }

    /// Whether every tick covered a full stride east, and never strayed to a side.
    fn never_pushed(bodies: &[Body]) -> bool {
        bodies.windows(2).all(|pair| {
            let moved = pair[1].position.xz() - pair[0].position.xz();
            (moved.x - WALKING.run_speed * TICK).abs() < 0.001 && moved.y.abs() < 0.001
        })
    }

    const WEST_OF_IT: Vec2 = Vec2::new(-105.0, 0.0);

    #[spec]
    fn getting_over_low_things() {
        given("a pile lower than a step", || {
            let zone = zone_with_low(1.5, 0.3);

            when("a body runs across it", || {
                let bodies = run(&zone, WEST_OF_IT, 32, |_, _| {});
                let (rise, airborne) = smoothness(&bodies);

                test("it walks up over the top and down the far side", || {
                    assert!((highest(&bodies) - 10.3).abs() < 0.001);
                    assert_eq!(bodies[31].position.y, 10.0);
                    assert!(never_pushed(&bodies) && !airborne);
                });

                test("its feet never pop", || {
                    assert!(rise < 0.121, "{rise}");
                });
            });

            when("a body rolls across it", || {
                let bodies = run(&zone, Vec2::new(-102.0, 0.0), 16, |_, input| {
                    input.dodge = true;
                });

                test("it ends up on the far side, on the ground", || {
                    let end = bodies[15].position;
                    assert!(end.x > -98.5 && (end.y - 10.0).abs() < 0.001, "{end}");
                });
            });
        });

        given("a pile taller than a step", || {
            let zone = zone_with_low(1.0, 1.0);

            when("a body walks at it", || {
                let bodies = run(&zone, WEST_OF_IT, 40, |_, _| {});

                test("it stops against the side", || {
                    assert!((bodies[39].position.x - -100.9).abs() < 0.001);
                    assert_eq!(highest(&bodies), 10.0);
                });
            });

            when("a body jumps at it", || {
                let bodies = run(&zone, WEST_OF_IT, 40, jump_at(-102.6));

                test("it clears it and lands beyond", || {
                    let end = bodies[39];
                    assert!(end.position.x > -98.0, "{}", end.position);
                    assert_eq!((end.position.y, end.vertical_speed), (10.0, 0.0));
                });
            });
        });

        given("a broad pile taller than a step", || {
            let zone = zone_with_low(8.0, 1.0);
            let landed = |body: &Body| body.position.x > -102.0 && body.vertical_speed == 0.0;

            when("a body jumps onto it and stops", || {
                let bodies = run(&zone, Vec2::new(-108.0, 0.0), 40, |body, input| {
                    jump_at(-106.0)(body, input);
                    input.forward = !landed(body);
                });

                test("it stands on the top", || {
                    let end = bodies[39];
                    assert!((end.position.y - 11.0).abs() < 0.001, "{}", end.position);
                    assert_eq!(end.vertical_speed, 0.0);
                    assert_eq!(end.position, bodies[38].position);
                });
            });

            when("a body walks off the far side", || {
                let bodies = run(&zone, Vec2::new(-100.0, 0.0), 40, |_, _| {});

                test("it falls to the ground without being pushed", || {
                    assert!(bodies.iter().any(|body| body.vertical_speed < 0.0));
                    assert_eq!(bodies[39].position.y, 10.0);
                    assert!(never_pushed(&bodies));
                });
            });

            when("a body steps off its side", || {
                let north = |_: &Body, input: &mut MoveInput| input.yaw = 0.0;
                let bodies = run(&zone, Vec2::new(-100.0, 0.0), 30, north);

                test("it drops to the ground where it was heading", || {
                    let end = bodies[29].position;
                    assert_eq!((end.x, end.y), (-100.0, 10.0));
                    assert!(end.z < -8.0, "{end}");
                });
            });
        });

        given("a pile taller than any jump", || {
            let zone = zone_with_low(1.0, 3.0);

            when("a body jumps at it", || {
                let bodies = run(&zone, WEST_OF_IT, 40, jump_at(-102.0));

                test("it stays on its own side", || {
                    assert!(bodies.iter().all(|body| body.position.x < -100.89));
                });
            });
        });

        given("something with no top", || {
            let solids = vec![Solid {
                center: Vec2::new(-90.0, 0.0),
                radius: 1.0,
            }];
            let zone = Zone::new(ZoneShape::parse(SHAPE).unwrap(), solids);

            when("a body high in the air is pushed out of it", || {
                let at = Vec2::new(-90.5, 0.2);

                test("it's pushed just as far", || {
                    assert_eq!(zone.push_out_over(at, 0.4, 500.0), zone.push_out(at, 0.4));
                });
            });
        });
    }

    /// A dome on a hillside that rises to the east: a low wide skirt, with a peak within it.
    struct Hillside {
        rise: f32,
        solids: Solids,
        lows: LowSolids,
    }

    impl Hillside {
        fn new(rise: f32) -> Self {
            let round = |radius| Solid {
                center: Vec2::ZERO,
                radius,
            };
            let dome = vec![(round(1.0), 0.3), (round(0.6), 1.2)];
            Self {
                rise,
                solids: Solids::with_tops(dome.clone()),
                lows: LowSolids::default().with_rounds(dome),
            }
        }

        /// Runs at the dome's middle, from a spot, and returns where it gets to.
        fn walk_in(&self, from: Vec2) -> Body {
            let start = Body {
                position: from.extend(self.ground_height(from)).xzy(),
                vertical_speed: 0.0,
                dodge: Dodge::default(),
                sneaking: false,
                drive: None,
            };
            let input = MoveInput {
                forward: true,
                yaw: crate::yaw_towards(from, Vec2::ZERO),
                ..default()
            };
            (0..40).fold(start, |body, _| {
                next_body(body, &input, TICK, &WALKING, self)
            })
        }
    }

    impl WalkSurface for Hillside {
        fn ground_height(&self, at: Vec2) -> f32 {
            at.x * self.rise
        }

        fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
            self.solids.push_out(at, radius)
        }

        fn push_out_over(&self, at: Vec2, radius: f32, reach: f32) -> Vec2 {
            self.solids.push_out_over(at, radius, reach)
        }

        fn footing(&self, at: Vec2, radius: f32, feet: f32, step: f32) -> f32 {
            self.lows
                .footing(at, radius, feet, step, self.ground_height(at))
        }
    }

    #[spec]
    fn a_peak_on_a_skirt() {
        given("a dome on flat ground", || {
            let dome = Hillside::new(0.0);

            when("a body walks onto its skirt and on at the peak", || {
                let end = dome.walk_in(Vec2::new(-4.0, 0.0));

                test("the peak stops it, standing on the skirt", || {
                    assert!((end.position.x - -1.0).abs() < 0.001, "{}", end.position);
                    assert!((end.position.y - 0.3).abs() < 0.001, "{}", end.position);
                });
            });
        });

        given("a dome on a slope", || {
            let dome = Hillside::new(0.25);

            when("a body walks at it from any side", || {
                let ends = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                    .map(|side| dome.walk_in(side * 4.0));

                test("its middle never gets inside the peak", || {
                    for end in ends {
                        assert!(end.position.xz().length() > 0.999, "{}", end.position);
                    }
                });
            });
        });
    }

    #[spec]
    fn getting_over_round_things() {
        given("stumps of two heights", || {
            let zone = |top: f32| {
                let mut shape = ZoneShape::parse(SHAPE).unwrap();
                let part = ron::from_str(&format!(
                    r#"(what: "a stump", at: (-100.0, 0.0), width: 2.0, depth: 2.0, height: {top:?},
                        boxes: [LowRound(at: (0.0, 0.0), radius: 1.0, top: {top:?})])"#
                ))
                .unwrap();
                shape.sites.push(crate::Site {
                    name: "the clearing".into(),
                    why: "It was felled".into(),
                    kind: crate::SiteKind::Site,
                    at: (-100.0, 0.0),
                    seen_from: (-200.0, 0.0),
                    parts: vec![part],
                });
                Zone::new(shape, Vec::new())
            };
            let (low, tall) = (zone(0.3), zone(1.0));

            when("a body walks at the low one", || {
                let bodies = run(&low, WEST_OF_IT, 32, |_, _| {});

                test("it walks over it", || {
                    assert!((highest(&bodies) - 10.3).abs() < 0.001);
                    assert!(never_pushed(&bodies) && smoothness(&bodies).0 < 0.121);
                });
            });

            when("a body walks at the tall one", || {
                let bodies = run(&tall, WEST_OF_IT, 40, |_, _| {});

                test("it stops at its edge", || {
                    assert!((bodies[39].position.x - -101.4).abs() < 0.001);
                });
            });

            when("a body jumps at the tall one", || {
                let bodies = run(&tall, WEST_OF_IT, 40, jump_at(-103.4));

                test("it gets over", || {
                    assert!(highest(&bodies) > 11.0 && bodies[39].position.x > -98.0);
                });
            });
        });
    }

    #[spec]
    fn climbing_steps() {
        given("a porch of two steps against a wall", || {
            let mut shape = ZoneShape::parse(SHAPE).unwrap();
            let part = ron::from_str(
                r#"(what: "the porch", at: (-100.0, 0.0), width: 2.0, depth: 2.0, height: 3.0,
                    boxes: [
                        Wall(at: (0.0, 0.0), size: (4.0, 2.0)),
                        Step(at: (0.0, 1.8), size: (2.0, 1.6), height: 0.22),
                        Step(at: (0.0, 1.4), size: (2.0, 0.8), height: 0.45),
                    ])"#,
            );
            shape.sites.push(crate::Site {
                name: "the holding".into(),
                why: "Home".into(),
                kind: crate::SiteKind::Site,
                at: (-100.0, 0.0),
                seen_from: (-200.0, 0.0),
                parts: vec![part.unwrap()],
            });
            let zone = Zone::new(shape, Vec::new());
            let ground = zone.shape().base_height;
            let (yard, door) = (Vec2::new(-100.0, 6.0), Vec2::new(-100.0, 0.0));

            when("a body walks up to the wall", || {
                let up = walk(&zone, yard, door, 200);
                let end = up.last().unwrap().position;

                test(
                    "it stops at the wall, on the top step, without popping",
                    || {
                        assert!((end.z - 1.4).abs() < 0.001, "{end}");
                        assert_eq!(end.y, ground + 0.45);
                        let (rise, airborne) = smoothness(&up);
                        assert!(rise < 0.15 && !airborne, "{rise} {airborne}");
                    },
                );
            });

            when("a body walks back down", || {
                let down = walk(&zone, Vec2::new(-100.0, 1.4), yard, 200);
                let end = down.last().unwrap().position;

                test("it follows the steps to the ground without falling", || {
                    assert_eq!(end.y, ground);
                    let (drop, airborne) = smoothness(&down);
                    assert!(drop < 0.15 && !airborne, "{drop} {airborne}");
                });
            });

            when("the drawn ground is asked for on a step", || {
                let drawn = zone.terrain_height(Vec2::new(-100.0, 1.4));

                test("the step doesn't raise it", || {
                    assert_eq!(drawn, ground);
                });
            });
        });
    }

    #[spec]
    fn the_house_in_oakhallow() {
        given("the real zone", || {
            let file = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/zones/oakhallow/shape.ron"
            );
            let zone = load_zone(file).unwrap();
            let parts = zone.shape().sites.iter().flat_map(|site| &site.parts);
            let house = parts.into_iter().find(|part| part.what == "the house");
            let house = house.expect("the zone has a house").clone();
            let at = |x: f32, z: f32| {
                let turned = Quat::from_rotation_y(house.turn) * Vec3::new(x, 0.0, z);
                Vec2::new(house.at.0, house.at.1) + turned.xz()
            };

            when("a body walks from the yard to the door", || {
                let way = walk(&zone, at(-0.77, 9.0), at(-0.77, 0.0), 200);
                let end = way.last().unwrap().position;

                test("it climbs the steps and stops at the door", || {
                    let middle = zone.terrain_height(at(0.0, 0.0));
                    assert!((end.y - middle - 0.45).abs() < 0.001, "{end} {middle}");
                    let short = end.xz().distance(at(-0.77, 4.47));
                    assert!(short < 0.01, "{end}");
                    let (rise, airborne) = smoothness(&way);
                    assert!(rise < 0.15 && !airborne, "{rise} {airborne}");
                });
            });
        });
    }
}
