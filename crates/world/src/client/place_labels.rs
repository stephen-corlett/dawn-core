//! Floats each of a zone's place names over its spot, so a blockout can be walked before it has
//! anything else to recognize a place by.

use crate::Zone;
use bevy::prelude::*;
use movement::WalkSurface;
use std::sync::Arc;

/// How a zone's place names are shown. These are tuning, so the game supplies them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaceLabelConfig {
    /// How far above the ground a name floats.
    pub height: f32,
    /// How far away a name can be read.
    pub reach: f32,
    pub font_size: f32,
}

pub(super) struct PlaceLabelsPlugin {
    pub zone: Arc<Zone>,
    pub config: PlaceLabelConfig,
}

impl Plugin for PlaceLabelsPlugin {
    fn build(&self, app: &mut App) {
        let zone = self.zone.clone();
        let config = self.config;
        app.add_systems(Startup, move |mut commands: Commands| {
            for place in &zone.shape().places {
                let at = Vec2::new(place.at.0, place.at.1);
                commands.spawn((
                    PlaceLabel {
                        at: Vec3::new(at.x, zone.ground_height(at) + config.height, at.y),
                        reach: config.reach,
                    },
                    Text::new(place.name.clone()),
                    TextFont::from_font_size(config.font_size),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            }
        });
        app.add_systems(PostUpdate, place_labels);
    }
}

#[derive(Component)]
struct PlaceLabel {
    at: Vec3,
    reach: f32,
}

/// Puts each name where its place is on screen, and hides any that's too far off or out of view.
fn place_labels(
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut labels: Query<(&PlaceLabel, &mut Node, &mut Visibility)>,
) {
    let (camera, view) = *camera;
    for (label, mut node, mut visibility) in &mut labels {
        let close = view.translation().distance(label.at) <= label.reach;
        match camera.world_to_viewport(view, label.at) {
            Ok(at) if close => {
                node.left = Val::Px(at.x);
                node.top = Val::Px(at.y);
                *visibility = Visibility::Visible;
            }
            _ => *visibility = Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ZoneShape;
    use bdd::spec;
    use bevy::camera::RenderTargetInfo;

    const SHAPE: &str = r#"
        ZoneShape(
            name: "test vale",
            seed: 7,
            base_height: 10.0,
            detail: Detail(height: 0.0, spacing: 10.0),
            strokes: [],
            blocked: [],
            places: [
                Place(name: "the mill", why: "Somewhere to walk", at: (50.0, -20.0)),
            ],
        )
    "#;

    fn labelled_zone() -> App {
        let zone = Arc::new(Zone::new(ZoneShape::parse(SHAPE).unwrap(), Vec::new()));
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.add_plugins(PlaceLabelsPlugin {
            zone,
            config: PlaceLabelConfig {
                height: 3.0,
                reach: 100.0,
                font_size: 16.0,
            },
        });
        app
    }

    /// A camera looking north, with what rendering would work out already filled in.
    fn camera_at(at: Vec3) -> impl Bundle {
        let mut camera = Camera::default();
        camera.computed.clip_from_view =
            Mat4::perspective_infinite_reverse_rh(core::f32::consts::FRAC_PI_4, 16.0 / 9.0, 0.1);
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(1280, 720),
            scale_factor: 1.0,
        });
        (
            Camera3d::default(),
            camera,
            GlobalTransform::from_translation(at),
        )
    }

    fn label(app: &mut App) -> (String, Vec3, Visibility) {
        let mut labels = app.world_mut().query::<(&PlaceLabel, &Text, &Visibility)>();
        let (label, text, visibility) = labels.single(app.world()).unwrap();
        (text.0.clone(), label.at, *visibility)
    }

    #[spec]
    fn naming_places() {
        given("a zone with a place", || {
            let mut app = labelled_zone();

            when("the plugin starts", || {
                app.update();
                let (name, at, visibility) = label(&mut app);

                test("the place's name floats above the ground there", || {
                    assert_eq!(name, "the mill");
                    assert_eq!(at, Vec3::new(50.0, 13.0, -20.0));
                });

                test("it waits, hidden, for a camera", || {
                    assert_eq!(visibility, Visibility::Hidden);
                });
            });

            when("a camera looks straight at the name from nearby", || {
                app.world_mut().spawn(camera_at(Vec3::new(50.0, 13.0, 0.0)));
                app.update();
                let mut nodes = app.world_mut().query_filtered::<&Node, With<PlaceLabel>>();
                let node = nodes.single(app.world()).unwrap().clone();

                test("it shows in the middle of the screen", || {
                    assert_eq!(label(&mut app).2, Visibility::Visible);
                    assert_eq!(node.left, Val::Px(640.0));
                    assert_eq!(node.top, Val::Px(360.0));
                });
            });

            when("a camera looks at the name from too far away", || {
                app.world_mut()
                    .spawn(camera_at(Vec3::new(50.0, 13.0, 500.0)));
                app.update();

                test("it stays hidden", || {
                    assert_eq!(label(&mut app).2, Visibility::Hidden);
                });
            });

            when("a camera has no view of the name", || {
                app.world_mut()
                    .spawn((Camera3d::default(), GlobalTransform::default()));
                app.update();

                test("the name stays hidden", || {
                    assert_eq!(label(&mut app).2, Visibility::Hidden);
                });
            });
        });
    }
}
