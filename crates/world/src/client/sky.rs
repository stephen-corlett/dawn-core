//! Paints a dressed zone's sky on a dome around the camera, and lets the sun warm the air. The
//! dome's horizon takes the color of the air, so a far wood fades into the sky and never ends in a
//! hard edge.

use super::mood::Mood;
use crate::{Sky, Zone};
use bevy::asset::embedded_asset;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{Material, MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::ShaderRef;
use std::sync::Arc;

/// How far off the sky is drawn, as a share of how far the camera sees.
const DOME_SHARE: f32 = 0.8;

pub(super) struct SkyPlugin {
    pub zone: Arc<Zone>,
    /// How far the camera can see.
    pub view_limit: f32,
}

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        let dressing = self.zone.dressing();
        let Some(sky) = dressing.and_then(|dressing| dressing.authored().sky) else {
            return;
        };
        embedded_asset!(app, "sky.wesl");
        app.add_plugins(MaterialPlugin::<SkyMaterial>::default());
        let radius = self.view_limit * DOME_SHARE;
        app.add_systems(
            Startup,
            move |mut commands: Commands,
                  mood: Res<Mood>,
                  mut meshes: ResMut<Assets<Mesh>>,
                  mut materials: ResMut<Assets<SkyMaterial>>| {
                commands.spawn((
                    SkyDome,
                    Mesh3d(meshes.add(Sphere::new(radius).mesh().uv(48, 24))),
                    MeshMaterial3d(materials.add(SkyMaterial {
                        layers: SkyLayers::new(sky, &mood),
                    })),
                    NoFrustumCulling,
                    NotShadowCaster,
                    NotShadowReceiver,
                ));
            },
        );
        app.add_systems(
            PostUpdate,
            follow_camera.before(TransformSystems::Propagate),
        );
        app.add_observer(
            move |trigger: On<Add<DistanceFog>>, mut fogs: Query<&mut DistanceFog>| {
                if let Ok(mut fog) = fogs.get_mut(trigger.entity) {
                    fog.directional_light_color = color(sky.sun_glow).with_alpha(sky.sun_in_air);
                    fog.directional_light_exponent = sky.sun_spread;
                }
            },
        );
    }
}

fn color((red, green, blue): crate::Rgb) -> Color {
    Color::srgb(red, green, blue)
}

#[derive(Component)]
struct SkyDome;

/// Keeps the dome around the camera, and its horizon the color of the air there.
fn follow_camera(
    camera: Single<(&Transform, &DistanceFog), (With<Camera3d>, Without<SkyDome>)>,
    dome: Single<(&mut Transform, &MeshMaterial3d<SkyMaterial>), With<SkyDome>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
) {
    let (camera, fog) = *camera;
    let (mut dome, material) = dome.into_inner();
    dome.translation = camera.translation;
    let horizon = fog.color.to_linear().to_vec4();
    let changed = materials
        .get(material)
        .is_some_and(|sky| sky.layers.horizon.distance_squared(horizon) > 1e-6);
    if changed && let Some(mut sky) = materials.get_mut(material) {
        sky.layers.horizon = horizon;
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct SkyMaterial {
    #[uniform(0)]
    layers: SkyLayers,
}

/// This matches the struct in `sky.wesl`.
#[derive(ShaderType, Clone, Copy, Debug)]
struct SkyLayers {
    horizon: Vec4,
    zenith: Vec4,
    cloud_light: Vec4,
    cloud_shade: Vec4,
    glow: Vec4,
    sun_and_cover: Vec4,
}

impl SkyLayers {
    fn new(sky: Sky, mood: &Mood) -> Self {
        let linear = |rgb| color(rgb).to_linear().to_vec4();
        Self {
            horizon: mood.fog_color.to_linear().to_vec4(),
            zenith: linear(sky.zenith),
            cloud_light: linear(sky.cloud_light),
            cloud_shade: linear(sky.cloud_shade),
            glow: linear(sky.sun_glow),
            sun_and_cover: mood.sun_position.normalize().extend(sky.cloud_cover),
        }
    }
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://world/client/sky.wesl".into()
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The camera is inside it.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ZoneDressing, ZoneShape};
    use bdd::spec;

    const SHAPE: &str = r#"
        ZoneShape(name: "test vale", seed: 7, base_height: 5.0,
            detail: Detail(height: 0.0, spacing: 10.0), strokes: [], blocked: [])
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
            sky: Some(Sky(zenith: (0.2, 0.3, 0.4), cloud_light: (1.0, 0.9, 0.8),
                cloud_shade: (0.4, 0.4, 0.5), cloud_cover: 0.4, sun_glow: (1.0, 0.7, 0.4),
                sun_in_air: 0.3, sun_spread: 9.0)),
            regions: [],
        )
    "#;

    #[spec]
    fn painting_the_sky() {
        given("a zone with a sky, and a camera", || {
            let zone = Zone::dressed(
                ZoneShape::parse(SHAPE).unwrap(),
                ZoneDressing::parse(DRESSING).unwrap(),
            );
            let mood = Mood::from(&zone.dressing().unwrap().authored().mood);
            let mut app = App::new();
            app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
            app.init_asset::<Mesh>();
            app.init_asset::<bevy::shader::Shader>();
            app.insert_resource(mood);
            app.add_plugins(SkyPlugin {
                zone: Arc::new(zone),
                view_limit: 1000.0,
            });
            let fog = DistanceFog {
                color: Color::srgb(0.9, 0.1, 0.2),
                ..default()
            };
            let at = Transform::from_xyz(30.0, 8.0, -4.0);
            let camera = app.world_mut().spawn((Camera3d::default(), at, fog)).id();

            when("a frame is drawn", || {
                app.update();
                app.update();
                let world = app.world_mut();
                let mut domes =
                    world.query::<(&Transform, &MeshMaterial3d<SkyMaterial>, &SkyDome)>();
                let (dome, material, _) = domes.single(world).unwrap();

                test("the dome is around the camera", || {
                    assert_eq!(dome.translation, at.translation);
                });

                test("its horizon is the color of the air", || {
                    let sky = world
                        .resource::<Assets<SkyMaterial>>()
                        .get(material)
                        .unwrap();
                    let air = Color::srgb(0.9, 0.1, 0.2).to_linear().to_vec4();
                    assert_eq!(sky.layers.horizon, air);
                });

                test("the sun lights the air", || {
                    let fog = world.get::<DistanceFog>(camera).unwrap();
                    assert_eq!(fog.directional_light_exponent, 9.0);
                    assert!((fog.directional_light_color.alpha() - 0.3).abs() < 1e-6);
                });
            });
        });
    }
}
