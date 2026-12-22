use crate::{Dressing, SitePart, Solid, Solids, ZoneDressing, ZoneShape};
use bevy::prelude::*;
use movement::WalkSurface;
use std::path::Path;

/// The file beside a shape that dresses it. A shape with none is a blockout.
const DRESSING_FILE: &str = "dressing.ron";

/// A zone players can walk on: its authored shape, and the solid things standing on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    shape: ZoneShape,
    solids: Solids,
    dressing: Option<Dressing>,
}

impl Zone {
    /// Landmarks and sites are solid as well as the things passed in, so nobody walks through a
    /// tower or a house.
    pub fn new(shape: ZoneShape, mut solids: Vec<Solid>) -> Self {
        let built = shape.landmarks.iter().filter(|sight| !sight.natural);
        solids.extend(built.map(|sight| Solid {
            center: Vec2::new(sight.at.0, sight.at.1),
            radius: sight.foot.unwrap_or(sight.width) * 0.5,
        }));
        let parts = shape.sites.iter().flat_map(|site| &site.parts);
        let standing = parts.filter(|part| !part.walkable);
        solids.extend(standing.flat_map(SitePart::footprint));
        Self {
            shape,
            solids: Solids::new(solids),
            dressing: None,
        }
    }

    /// A zone with everything planted on it. Trunks and rocks are solid too.
    pub fn dressed(shape: ZoneShape, dressing: ZoneDressing) -> Self {
        let dressing = Dressing::plant(dressing, &shape);
        let solids = dressing.solids(&shape);
        Self {
            dressing: Some(dressing),
            ..Self::new(shape, solids)
        }
    }

    pub fn shape(&self) -> &ZoneShape {
        &self.shape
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
    Ok(Zone::dressed(shape, parsed))
}

impl WalkSurface for Zone {
    fn ground_height(&self, at: Vec2) -> f32 {
        self.shape.height(at)
    }

    /// Blocked land goes last, so that nothing can push a player onto it.
    fn push_out(&self, at: Vec2, radius: f32) -> Vec2 {
        self.shape
            .push_out(self.solids.push_out(at, radius), radius)
    }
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
                model: None,
                scale: 1.0,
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
}
