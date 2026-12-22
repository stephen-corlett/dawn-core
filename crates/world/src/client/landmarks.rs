//! Stands a zone's landmarks on its ground. One with no art yet is a plain grey cone.

use crate::Zone;
use bevy::prelude::*;
use movement::WalkSurface;
use std::sync::Arc;

const LANDMARK_ROUGHNESS: f32 = 1.0;

pub(super) struct LandmarksPlugin {
    pub zone: Arc<Zone>,
    pub color: Color,
}

impl Plugin for LandmarksPlugin {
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
                    perceptual_roughness: LANDMARK_ROUGHNESS,
                    ..default()
                });
                for sight in zone.shape().landmarks.iter().filter(|sight| !sight.natural) {
                    let at = Vec2::new(sight.at.0, sight.at.1);
                    let ground = zone.ground_height(at);
                    if let Some(model) = &sight.model {
                        let scene = GltfAssetLabel::Scene(0).from_asset(model.clone());
                        commands.spawn((
                            WorldAssetRoot(assets.load(scene)),
                            Transform::from_xyz(at.x, ground, at.y)
                                .with_rotation(Quat::from_rotation_y(sight.turn)),
                        ));
                        continue;
                    }
                    commands.spawn((
                        Mesh3d(meshes.add(Cone::new(sight.width * 0.5, sight.height))),
                        MeshMaterial3d(material.clone()),
                        Transform::from_translation(Vec3::new(
                            at.x,
                            ground + sight.height * 0.5,
                            at.y,
                        )),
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
            landmarks: [
                Landmark(name: "the oak", why: "Draws the eye", at: (50.0, -20.0),
                    height: 120.0, width: 40.0),
                Landmark(name: "the knoll", why: "Already in the ground", at: (0.0, 0.0),
                    height: 30.0, width: 90.0, natural: true),
            ],
        )
    "#;

    #[spec]
    fn standing_landmarks() {
        given("a zone with a landmark", || {
            let zone = Arc::new(Zone::new(ZoneShape::parse(SHAPE).unwrap(), Vec::new()));
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<StandardMaterial>();
            app.add_plugins(LandmarksPlugin {
                zone,
                color: Color::WHITE,
            });

            when("the plugin starts", || {
                app.update();
                let mut shapes = app.world_mut().query_filtered::<&Transform, With<Mesh3d>>();
                let at = shapes.single(app.world()).unwrap().translation;

                test("it stands on the ground where the shape says", || {
                    assert_eq!(at, Vec3::new(50.0, 70.0, -20.0));
                });
            });
        });
    }
}
