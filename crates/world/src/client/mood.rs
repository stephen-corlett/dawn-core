//! The light and air of the world. Any camera that appears takes on this mood.

use crate::{Bounce, ZoneMood};
use bevy::anti_alias::contrast_adaptive_sharpening::ContrastAdaptiveSharpening;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::camera::{Exposure, Hdr};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::light::atmosphere::ScatteringMedium;
use bevy::light::{
    Atmosphere, AtmosphereEnvironmentMapLight, CascadeShadowConfigBuilder,
    DirectionalLightShadowMap, SunDisk,
};
use bevy::pbr::{AtmosphereSettings, ScreenSpaceAmbientOcclusion};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};

/// The first shadow cascade stays this close to the camera, to keep nearby shadows sharp.
const NEAREST_SHADOW_CASCADE: f32 = 10.0;
/// How finely the atmosphere's scattering is stored, in samples along each axis.
const ATMOSPHERE_RESOLUTION: u32 = 256;

/// How the world feels. These are art direction, so the game supplies them.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Mood {
    pub sun_color: Color,
    /// Sunlight strength in lux, before the atmosphere filters it.
    pub sun_illuminance: f32,
    /// A point the sun shines from, toward the world origin. The sky's color follows it.
    pub sun_position: Vec3,
    /// How much light the camera needs, where a higher value makes the image darker.
    pub exposure_ev100: f32,
    /// How strongly the sky lights the world, where 1 matches the visible sky.
    pub sky_light: f32,
    /// What sunlit land throws back into the shade.
    pub bounce: Bounce,
    pub fog_color: Color,
    /// The distance fog starts at.
    pub fog_start: f32,
    /// The distance fog hides everything by.
    pub fog_end: f32,
    /// How far shadows reach from the camera.
    pub shadow_distance: f32,
    /// How many layers of shadow cover that distance. Each one draws everything nearby again,
    /// so this is the biggest cost in the forest.
    pub shadow_cascades: usize,
    /// The width of each layer's shadow map in pixels, which must be a power of two.
    pub shadow_resolution: usize,
    /// How colorful the image is, where 1 leaves it unchanged.
    pub saturation: f32,
    /// How far apart light and dark are, where 1 leaves the image unchanged.
    pub contrast: f32,
    /// How much bright areas glow.
    pub glow: f32,
    /// How much the picture is sharpened to win back what smoothing over several frames softens,
    /// from 0, which leaves it off, to 1.
    pub sharpening: f32,
    /// How light becomes what a screen can show.
    pub tones: Tonemapping,
}

impl From<&ZoneMood> for Mood {
    fn from(mood: &ZoneMood) -> Self {
        let color = |(red, green, blue)| Color::srgb(red, green, blue);
        Self {
            sun_color: color(mood.sun_color),
            sun_illuminance: mood.sun_illuminance,
            sun_position: mood.sun_position.into(),
            exposure_ev100: mood.exposure_ev100,
            sky_light: mood.sky_light,
            bounce: mood.bounce,
            fog_color: color(mood.air.color),
            fog_start: mood.air.start,
            fog_end: mood.air.end,
            shadow_distance: mood.shadow_distance,
            shadow_cascades: mood.shadow_cascades,
            shadow_resolution: mood.shadow_resolution,
            saturation: mood.saturation,
            contrast: mood.contrast,
            glow: mood.glow,
            sharpening: mood.sharpening,
            // The softer default keeps blacks gray and highlights dull, which reads as haze over a zone.
            tones: Tonemapping::AcesFitted,
        }
    }
}

pub(super) struct MoodPlugin {
    pub mood: Mood,
}

impl Plugin for MoodPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.mood);
        // Each camera brings its zone's bounced light instead.
        app.insert_resource(GlobalAmbientLight::NONE);
        app.insert_resource(DirectionalLightShadowMap {
            size: self.mood.shadow_resolution,
        });
        app.add_systems(Startup, (spawn_sky, spawn_sun));
        app.add_observer(grade_camera);
    }
}

fn spawn_sky(mut commands: Commands, mut media: ResMut<Assets<ScatteringMedium>>) {
    let medium = ScatteringMedium::earth(ATMOSPHERE_RESOLUTION, ATMOSPHERE_RESOLUTION);
    commands.spawn(Atmosphere::earth(media.add(medium)));
}

fn spawn_sun(mut commands: Commands, mood: Res<Mood>) {
    commands.spawn((
        DirectionalLight {
            color: mood.sun_color,
            illuminance: mood.sun_illuminance,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_translation(mood.sun_position).looking_at(Vec3::ZERO, Vec3::Y),
        SunDisk::EARTH,
        CascadeShadowConfigBuilder {
            num_cascades: mood.shadow_cascades,
            first_cascade_far_bound: NEAREST_SHADOW_CASCADE,
            maximum_distance: mood.shadow_distance,
            ..default()
        }
        .build(),
    ));
}

/// Bounced light, as the renderer takes it.
pub(super) fn bounced(bounce: Bounce) -> AmbientLight {
    let (red, green, blue) = bounce.color;
    AmbientLight {
        color: Color::srgb(red, green, blue),
        brightness: bounce.strength,
        ..default()
    }
}

fn grade_camera(trigger: On<Add<Camera3d>>, mood: Res<Mood>, mut commands: Commands) {
    let contrast = ColorGradingSection {
        contrast: mood.contrast,
        ..default()
    };
    commands.entity(trigger.entity).insert((
        Hdr,
        Exposure {
            ev100: mood.exposure_ev100,
        },
        AtmosphereSettings::default(),
        AtmosphereEnvironmentMapLight {
            intensity: mood.sky_light,
            ..default()
        },
        bounced(mood.bounce),
        DistanceFog {
            color: mood.fog_color,
            falloff: FogFalloff::Linear {
                start: mood.fog_start,
                end: mood.fog_end,
            },
            ..default()
        },
        mood.tones,
        ColorGrading {
            global: ColorGradingGlobal {
                post_saturation: mood.saturation,
                ..default()
            },
            shadows: contrast,
            midtones: contrast,
            highlights: contrast,
        },
        Bloom {
            intensity: mood.glow,
            ..Bloom::NATURAL
        },
        // Contact shadows can't run with multisampling, so edges smooth another way: over several
        // frames, which keeps fine leaves apart where smoothing one frame closes them into lumps.
        Msaa::Off,
        ScreenSpaceAmbientOcclusion::default(),
        TemporalAntiAliasing::default(),
        ContrastAdaptiveSharpening {
            // At no strength it would still sharpen a little.
            enabled: mood.sharpening > 0.0,
            sharpening_strength: mood.sharpening,
            ..default()
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Air;
    use bdd::spec;
    use bevy::anti_alias::smaa::Smaa;
    use bevy::core_pipeline::prepass::MotionVectorPrepass;

    const BOUNCE: Bounce = Bounce {
        color: (0.8, 0.6, 0.4),
        strength: 200.0,
    };

    const MOOD: Mood = Mood {
        sun_color: Color::srgb(1.0, 0.8, 0.6),
        sun_illuminance: 130_000.0,
        sun_position: Vec3::new(30.0, 20.0, 10.0),
        exposure_ev100: 13.0,
        sky_light: 1.5,
        bounce: BOUNCE,
        fog_color: Color::srgb(0.2, 0.3, 0.3),
        fog_start: 10.0,
        fog_end: 80.0,
        shadow_distance: 60.0,
        shadow_cascades: 2,
        shadow_resolution: 1024,
        saturation: 0.8,
        contrast: 1.1,
        glow: 0.1,
        sharpening: 0.4,
        tones: Tonemapping::AgX,
    };

    fn mood_app() -> App {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()));
        app.init_asset::<ScatteringMedium>();
        app.add_plugins(MoodPlugin { mood: MOOD });
        app
    }

    #[spec]
    fn world_mood() {
        given("a zone's mood, as written in its dressing", || {
            let written = ZoneMood {
                sun_color: (1.0, 0.5, 0.0),
                sun_illuminance: 100.0,
                sun_position: (1.0, 2.0, 3.0),
                exposure_ev100: 12.0,
                sky_light: 2.0,
                bounce: BOUNCE,
                air: Air {
                    color: (0.0, 0.5, 1.0),
                    start: 30.0,
                    end: 400.0,
                },
                shadow_distance: 500.0,
                shadow_cascades: 3,
                shadow_resolution: 512,
                saturation: 0.5,
                contrast: 1.2,
                glow: 0.2,
                sharpening: 0.5,
            };

            when("it's turned into a mood", || {
                let mood = Mood::from(&written);

                test("every value carries over", || {
                    assert_eq!(
                        mood,
                        Mood {
                            sun_color: Color::srgb(1.0, 0.5, 0.0),
                            sun_illuminance: 100.0,
                            sun_position: Vec3::new(1.0, 2.0, 3.0),
                            exposure_ev100: 12.0,
                            sky_light: 2.0,
                            bounce: BOUNCE,
                            fog_color: Color::srgb(0.0, 0.5, 1.0),
                            fog_start: 30.0,
                            fog_end: 400.0,
                            shadow_distance: 500.0,
                            shadow_cascades: 3,
                            shadow_resolution: 512,
                            saturation: 0.5,
                            contrast: 1.2,
                            glow: 0.2,
                            sharpening: 0.5,
                            tones: Tonemapping::AcesFitted,
                        }
                    );
                });
            });
        });

        given("an app with the mood plugin", || {
            let mut app = mood_app();

            when("it starts", || {
                app.update();
                let mut suns = app.world_mut().query::<(&DirectionalLight, &Transform)>();
                let (sun, transform) = suns.single(app.world()).expect("there is one sun");

                test("the sun has the mood's color and strength", || {
                    assert_eq!(sun.color, MOOD.sun_color);
                    assert_eq!(sun.illuminance, MOOD.sun_illuminance);
                });

                test("the sun shines toward the world origin", || {
                    let forward = transform.forward().as_vec3();
                    let toward_origin = -MOOD.sun_position.normalize();
                    assert!(forward.distance(toward_origin) < 0.001);
                });

                test("shadows use the mood's quality", || {
                    let mut layers = app.world_mut().query::<&bevy::light::CascadeShadowConfig>();
                    let layers = layers.single(app.world()).expect("there is one sun");
                    assert_eq!(layers.bounds.len(), MOOD.shadow_cascades);
                    let map = app.world().resource::<DirectionalLightShadowMap>();
                    assert_eq!(map.size, MOOD.shadow_resolution);
                });

                test("the world has one atmosphere", || {
                    let mut skies = app.world_mut().query::<&Atmosphere>();
                    assert_eq!(skies.iter(app.world()).count(), 1);
                });

                test("flat ambient light is off", || {
                    let ambient = app.world().resource::<GlobalAmbientLight>();
                    assert_eq!(ambient.brightness, 0.0);
                });
            });

            when("a camera appears", || {
                let camera = app.world_mut().spawn(Camera3d::default()).id();
                app.update();

                test("it gets the mood's fog", || {
                    let fog = app.world().get::<DistanceFog>(camera).unwrap();
                    assert_eq!(fog.color, MOOD.fog_color);
                });

                test("it gets the mood's color grading", || {
                    let grading = app.world().get::<ColorGrading>(camera).unwrap();
                    assert_eq!(grading.global.post_saturation, MOOD.saturation);
                    assert_eq!(grading.midtones.contrast, MOOD.contrast);
                });

                test("it gets the mood's tones", || {
                    let mapping = app.world().get::<Tonemapping>(camera);
                    assert_eq!(mapping, Some(&MOOD.tones));
                });

                test("it gets the mood's glow", || {
                    let bloom = app.world().get::<Bloom>(camera).unwrap();
                    assert_eq!(bloom.intensity, MOOD.glow);
                });

                test("it gets contact shadows, with multisampling off", || {
                    let contact_shadows = app.world().get::<ScreenSpaceAmbientOcclusion>(camera);
                    assert!(contact_shadows.is_some());
                    assert_eq!(app.world().get::<Msaa>(camera), Some(&Msaa::Off));
                });

                test("its edges are smoothed over several frames", || {
                    let camera = app.world().entity(camera);
                    assert!(camera.contains::<TemporalAntiAliasing>());
                    assert!(camera.contains::<MotionVectorPrepass>());
                    assert!(!camera.contains::<Smaa>());
                });

                test("it gets the mood's sharpening", || {
                    let camera = app.world().entity(camera);
                    let sharpening = camera.get::<ContrastAdaptiveSharpening>().unwrap();
                    assert!(sharpening.enabled);
                    assert_eq!(sharpening.sharpening_strength, MOOD.sharpening);
                });

                test("it sees the sky and is lit by it", || {
                    assert!(app.world().get::<AtmosphereSettings>(camera).is_some());
                    let sky = app.world().get::<AtmosphereEnvironmentMapLight>(camera);
                    assert_eq!(sky.unwrap().intensity, MOOD.sky_light);
                });

                test("it's lit by what the land throws back", || {
                    let bounce = app.world().get::<AmbientLight>(camera).unwrap();
                    assert_eq!(bounce.color, Color::srgb(0.8, 0.6, 0.4));
                    assert_eq!(bounce.brightness, 200.0);
                });

                test("it gets the mood's exposure", || {
                    let exposure = app.world().get::<Exposure>(camera).unwrap();
                    assert_eq!(exposure.ev100, MOOD.exposure_ev100);
                });
            });
        });
    }
}
