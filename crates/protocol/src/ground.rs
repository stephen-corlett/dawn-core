//! Which world a game runs on. Both sides work everything out from this, so they agree on where
//! players start and how far they can go, as long as they load the same zone.

use crate::{forest, movement_config};
use bevy::prelude::*;
use movement::{MovementConfig, Surface, WalkSurface};
use std::sync::Arc;
use world::{Forest, Zone, ZoneShape};

/// The world a game runs on.
#[derive(Clone)]
pub enum Ground {
    /// The grown forest, which is the game's world for now.
    Forest(Arc<Forest>),
    /// An authored zone, for walking a blockout in the real game.
    Zone(Arc<Zone>),
}

impl Ground {
    /// Loads a zone from a shape file, or the forest if there's no file.
    pub fn load(zone_file: Option<&str>) -> Result<Self, String> {
        let Some(file) = zone_file else {
            return Ok(Self::Forest(forest(&movement_config())));
        };
        world::load_zone(file).map(|zone| Self::Zone(Arc::new(zone)))
    }

    /// Builds a zone from a shape's text.
    pub fn from_shape(text: &str) -> Result<Self, String> {
        let shape = ZoneShape::parse(text).map_err(|error| error.to_string())?;
        Ok(Self::Zone(Arc::new(Zone::new(shape, Vec::new()))))
    }

    /// This game's tuning, with players kept inside this world.
    pub fn movement_config(&self) -> MovementConfig {
        let config = movement_config();
        match self {
            Self::Forest(_) => config,
            Self::Zone(zone) => {
                let (middle, width) = zone.shape().extent();
                MovementConfig {
                    world_half_extent: middle.abs().max_element() + width * 0.5,
                    ..config
                }
            }
        }
    }

    pub fn surface(&self) -> Surface {
        match self {
            Self::Forest(forest) => Surface(forest.clone()),
            Self::Zone(zone) => Surface(zone.clone()),
        }
    }

    /// Where new players appear. In a zone, that's its first place.
    pub fn start(&self) -> Vec3 {
        match self {
            Self::Forest(_) => Vec3::ZERO,
            Self::Zone(zone) => {
                let shape = zone.shape();
                let (middle, _) = shape.extent();
                let at = shape
                    .places
                    .first()
                    .map_or(middle, |place| Vec2::new(place.at.0, place.at.1));
                at.extend(zone.ground_height(at)).xzy()
            }
        }
    }

    /// Where the practice posts stand, and how thick each is. The forest has none.
    pub fn practice_posts(&self) -> Vec<(Vec3, f32)> {
        let Self::Zone(zone) = self else {
            return Vec::new();
        };
        let posts = zone.shape().practice_posts.iter();
        posts
            .map(|&(x, z)| {
                let at = Vec2::new(x, z);
                let foot = at.extend(zone.ground_height(at)).xzy();
                (foot, world::PRACTICE_POST_RADIUS)
            })
            .collect()
    }

    /// Which way new players face. In a zone, that's along its first route.
    pub fn start_yaw(&self) -> f32 {
        match self {
            Self::Forest(_) => 0.0,
            Self::Zone(zone) => zone.shape().start_yaw(),
        }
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
            base_height: 12.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [
                BlockedLand(
                    name: "the crag",
                    why: "A sheer rock wall",
                    outline: [(3000.0, 0.0), (4000.0, 0.0), (4000.0, 1000.0)],
                ),
            ],
            places: [
                Place(name: "the arrival", why: "Where players come in", at: (3100.0, 900.0)),
                Place(name: "the east gate", why: "Where the road goes", at: (3200.0, 900.0)),
            ],
            routes: [
                Route(
                    name: "the road",
                    why: "It leaves the arrival",
                    stops: ["the arrival", "the east gate"],
                ),
            ],
        )
    "#;

    fn zone() -> Ground {
        Ground::from_shape(SHAPE).unwrap()
    }

    #[spec]
    fn choosing_a_world() {
        given("no zone file", || {
            let ground = Ground::load(None).unwrap();

            when("the game starts", || {
                let config = ground.movement_config();

                test("it runs the forest, with this game's normal tuning", || {
                    assert!(matches!(ground, Ground::Forest(_)));
                    assert_eq!(config, movement_config());
                });

                test("players start at the middle of the world", || {
                    assert_eq!(ground.start(), Vec3::ZERO);
                });

                test("there's nothing to practise on", || {
                    assert!(ground.practice_posts().is_empty());
                });

                test("players start facing north", || {
                    assert_eq!(ground.start_yaw(), 0.0);
                });
            });
        });

        given("a zone file that doesn't exist", || {
            let result = Ground::load(Some("no/such/zone.ron"));

            when("it's loaded", || {
                let Err(error) = result else {
                    panic!("a missing file can't load");
                };

                test("the error names the file", || {
                    assert!(error.contains("no/such/zone.ron"), "{error}");
                });
            });
        });

        given("the sample zone's file", || {
            let file = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../world/assets/zones/sample.ron"
            );

            when("it's loaded", || {
                let ground = Ground::load(Some(file)).unwrap();

                test("the game runs that zone", || {
                    assert!(matches!(ground, Ground::Zone(_)));
                });
            });
        });

        given("a shape that isn't valid", || {
            let result = Ground::from_shape("not a shape");

            when("it's loaded", || {
                test("it's refused", || {
                    assert!(result.is_err());
                });
            });
        });

        given("a zone away from the world origin", || {
            let ground = zone();

            when("the game starts", || {
                let config = ground.movement_config();

                test("players can reach all of it", || {
                    assert_eq!(config.world_half_extent, 4_000.0);
                });

                test("players appear at its first place, on the ground", || {
                    assert_eq!(ground.start(), Vec3::new(3_100.0, 12.0, 900.0));
                });

                test("players face along the route leaving it", || {
                    assert_eq!(ground.start_yaw(), -core::f32::consts::FRAC_PI_2);
                });

                test("everything else keeps this game's tuning", || {
                    assert_eq!(config.run_speed, movement_config().run_speed);
                });

                test("the surface is the zone's", || {
                    let height = ground.surface().0.ground_height(Vec2::ZERO);
                    assert_eq!(height, 12.0);
                });
            });
        });

        given("a zone with a practice post", || {
            let shape = SHAPE.replace("places:", "practice_posts: [(3105.0, 900.0)],\n places:");
            let ground = Ground::from_shape(&shape).unwrap();

            when("the game starts", || {
                let posts = ground.practice_posts();

                test("it stands on the ground", || {
                    let foot = Vec3::new(3_105.0, 12.0, 900.0);
                    assert_eq!(posts, [(foot, world::PRACTICE_POST_RADIUS)]);
                });
            });
        });

        given("a zone with no places", || {
            let before_places = SHAPE.split("places:").next().unwrap();
            let ground = Ground::from_shape(&format!("{before_places})")).unwrap();

            when("the game starts", || {
                test("players appear at the middle of what's authored", || {
                    assert_eq!(ground.start(), Vec3::new(3_500.0, 12.0, 500.0));
                });
            });
        });
    }
}
