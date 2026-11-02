//! Stands a zone's sites and vignettes on its ground, as plain grey blocks until they have art.

use crate::Zone;
use bevy::prelude::*;
use movement::WalkSurface;
use std::sync::Arc;

const SITE_ROUGHNESS: f32 = 1.0;
/// How far a block carries on below the ground, so that a slope doesn't show under one side.
const SITE_FOOTING: f32 = 1.0;

pub(super) struct SitesPlugin {
    pub zone: Arc<Zone>,
    pub color: Color,
}

impl Plugin for SitesPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let color = self.color;
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<StandardMaterial>>| {
                let material = materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: SITE_ROUGHNESS,
                    ..default()
                });
                let parts = zone.shape().sites.iter().flat_map(|site| &site.parts);
                for part in parts {
                    let at = Vec2::new(part.at.0, part.at.1);
                    let tall = part.height + SITE_FOOTING;
                    let middle = zone.ground_height(at) + part.height - tall * 0.5;
                    commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(part.width, tall, part.depth))),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(at.x, middle, at.y)
                            .with_rotation(Quat::from_rotation_y(part.turn)),
                    ));
                }
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [],
            sites: [
                Site(name: "the pen", why: "It shows the sow broke out", kind: Vignette,
                    at: (50.0, -20.0), seen_from: (0.0, 0.0),
                    parts: [
                        SitePart(what: "the fence", at: (50.0, -20.0),
                            width: 6.0, depth: 1.0, height: 2.0, turn: 1.0),
                    ]),
            ],
        )
    "#;

    #[spec]
    fn standing_sites() {
        given("a zone with a site", || {
            let zone = Arc::new(Zone::new(ZoneShape::parse(SHAPE).unwrap(), Vec::new()));
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.add_plugins(SitesPlugin {
                zone,
                color: Color::WHITE,
            });

            when("the plugin starts", || {
                app.update();
                let mut blocks = app.world_mut().query_filtered::<&Transform, With<Mesh3d>>();
                let block = *blocks.single(app.world()).unwrap();

                test("its top stands its height above the ground", || {
                    assert_eq!(block.translation, Vec3::new(50.0, 10.5, -20.0));
                });

                test("it's turned the way the shape says", || {
                    assert_eq!(block.rotation, Quat::from_rotation_y(1.0));
                });
            });
        });
    }
}
