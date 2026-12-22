//! Stands a zone's sites and vignettes on its ground. A part with no art yet is a plain grey block.

use crate::Zone;
use bevy::prelude::*;
use movement::WalkSurface;
use std::sync::Arc;

const SITE_ROUGHNESS: f32 = 1.0;
/// How far a block carries on below the ground, so that a slope doesn't show under one side.
const SITE_FOOTING: f32 = 1.0;
/// A model smaller on screen than this share of the view's height isn't worth drawing.
const SMALLEST_SHARE: f32 = 0.004;
/// How far the camera moves before what's worth drawing is worked out again.
const REFRESH_DISTANCE: f32 = 6.0;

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
                  assets: Res<AssetServer>,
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
                    let turn = Quat::from_rotation_y(part.turn);
                    if let Some(model) = &part.model {
                        let scene = GltfAssetLabel::Scene(0).from_asset(model.clone());
                        commands.spawn((
                            SiteModel {
                                at,
                                size: part.height.max(part.width).max(part.depth),
                            },
                            WorldAssetRoot(assets.load(scene)),
                            Transform::from_xyz(at.x, zone.ground_height(at), at.y)
                                .with_rotation(turn)
                                .with_scale(Vec3::splat(part.scale)),
                        ));
                        continue;
                    }
                    let tall = part.height + SITE_FOOTING;
                    let middle = zone.ground_height(at) + part.height - tall * 0.5;
                    commands.spawn((
                        Mesh3d(meshes.add(Cuboid::new(part.width, tall, part.depth))),
                        MeshMaterial3d(material.clone()),
                        Transform::from_xyz(at.x, middle, at.y).with_rotation(turn),
                    ));
                }
            },
        );
        let zone = self.zone.clone();
        let mut chosen_from: Option<Vec2> = None;
        app.add_systems(
            Update,
            move |camera: Single<&GlobalTransform, With<Camera3d>>,
                  mut models: Query<(&SiteModel, &mut Visibility)>| {
                let from = camera.translation().xz();
                if chosen_from.is_some_and(|last| last.distance(from) < REFRESH_DISTANCE) {
                    return;
                }
                chosen_from = Some(from);
                let dressing = zone.dressing();
                let air_end = dressing.map_or(f32::MAX, |dressing| dressing.air_at(from).end);
                for (model, mut shown) in &mut models {
                    shown.set_if_neq(if model.can_be_seen(from, air_end) {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    });
                }
            },
        );
    }
}

/// A site's model, which is only drawn from where it can be seen.
#[derive(Component)]
struct SiteModel {
    at: Vec2,
    size: f32,
}

impl SiteModel {
    /// Whether it's big enough from here, and nearer than where the air hides everything.
    fn can_be_seen(&self, from: Vec2, air_end: f32) -> bool {
        let away = from.distance(self.at) - self.size;
        away < air_end && self.size > away * SMALLEST_SHARE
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

            when("a model's distance is weighed", || {
                let shed = SiteModel {
                    at: Vec2::ZERO,
                    size: 4.0,
                };

                test("it's drawn while it can be made out", || {
                    assert!(shed.can_be_seen(Vec2::new(500.0, 0.0), 9_000.0));
                    assert!(!shed.can_be_seen(Vec2::new(1_500.0, 0.0), 9_000.0));
                });

                test("it isn't drawn past where the air hides it", || {
                    assert!(!shed.can_be_seen(Vec2::new(300.0, 0.0), 190.0));
                });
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
