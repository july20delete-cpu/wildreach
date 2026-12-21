//! Dynamic lighting solver combining sun, moon, weather attenuation, lightning, GI bounce, and tone settings.

use crate::graphics::atmosphere::{mix3, AtmosphereSample, DayNightState};
use crate::graphics::weather::WeatherState;
use crate::save::settings_save::LightingSettings;

/// Computed lighting state fed directly to Bevy lights, fog, and custom WGSL uniforms.
#[derive(Clone, Copy, Debug)]
pub struct LightingFrame {
    pub sun_dir: [f32; 3],
    pub sun_color: [f32; 3],
    pub sun_intensity: f32,
    pub moon_dir: [f32; 3],
    pub moon_intensity: f32,
    pub ambient_color: [f32; 3],
    pub fog_color: [f32; 3],
    pub fog_density: f32,
    pub zenith_color: [f32; 3],
    pub horizon_color: [f32; 3],
    pub volumetric_god_rays: f32,
    pub exposure_ev: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub gamma: f32,
    pub aurora_strength: f32,
    pub lightning_flash: f32,
    pub wetness: f32,
}

impl LightingFrame {
    pub fn compute(
        clock: &DayNightState,
        weather: &WeatherState,
        settings: &LightingSettings,
        view_distance: f32,
        volumetric_enabled: bool,
    ) -> Self {
        let atm: AtmosphereSample = clock.evaluate(settings.aurora_enabled);
        let overcast = weather.profile.overcast;
        let sun_attenuation = 1.0 - overcast * 0.78;
        let storm_tint = [0.24, 0.28, 0.34];

        let sun_intensity = atm.sun_intensity * sun_attenuation * settings.sun_intensity
            + weather.lightning_flash * 1.4;
        let moon_intensity =
            atm.moon_intensity * (1.0 - overcast * 0.65) * settings.moon_intensity;

        let zenith_color = mix3(atm.zenith_color, storm_tint, overcast * 0.85);
        let horizon_color = mix3(atm.horizon_color, [0.36, 0.40, 0.46], overcast * 0.82);
        let ambient_color = mix3(
            atm.ambient_color,
            [0.18, 0.21, 0.26],
            overcast * 0.65,
        );
        let fog_color = mix3(horizon_color, ambient_color, 0.25);

        let base_fog = (1.65 / view_distance.max(120.0)).clamp(0.0012, 0.012);
        let fog_density = (base_fog * weather.profile.fog_multiplier * settings.fog_intensity)
            .clamp(0.0, 0.032);

        let god_rays = if volumetric_enabled {
            (1.0 - overcast * 0.9) * atm.sun_intensity.clamp(0.0, 1.0) * 0.85
        } else {
            0.0
        };

        Self {
            sun_dir: atm.sun_dir,
            sun_color: atm.sun_color,
            sun_intensity,
            moon_dir: atm.moon_dir,
            moon_intensity,
            ambient_color: [
                ambient_color[0] + weather.lightning_flash * 0.35,
                ambient_color[1] + weather.lightning_flash * 0.38,
                ambient_color[2] + weather.lightning_flash * 0.48,
            ],
            fog_color,
            fog_density,
            zenith_color,
            horizon_color,
            volumetric_god_rays: god_rays,
            exposure_ev: settings.exposure,
            brightness: settings.brightness,
            contrast: settings.contrast,
            gamma: settings.gamma,
            aurora_strength: atm.aurora_strength * (1.0 - overcast),
            lightning_flash: weather.lightning_flash,
            wetness: weather.wetness,
        }
    }
}
