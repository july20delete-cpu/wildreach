//! Dynamic 24-hour day/night cycle, solar/lunar orbital math, sky colors, stars, and aurora.

use serde::{Deserialize, Serialize};

use crate::world::biomes::lerp;

/// Persistent 24-hour world clock state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayNightState {
    /// Hour of day in `[0.0, 24.0)`.
    pub time_of_day_hours: f32,
    /// Full days elapsed since world creation.
    pub day_count: u32,
    /// Real seconds required to advance 1 in-game hour (default: 45s => 18min full day).
    pub seconds_per_hour: f32,
    /// Pause cycle advancement (e.g. screenshot mode or menu preview).
    pub paused: bool,
    /// Enable polar aurora borealis ribbons on clear nights.
    pub aurora_enabled: bool,
}

impl Default for DayNightState {
    fn default() -> Self {
        Self {
            time_of_day_hours: 8.5, // crisp golden morning at spawn
            day_count: 1,
            seconds_per_hour: 45.0,
            paused: false,
            aurora_enabled: true,
        }
    }
}

/// Instantaneous astronomical and atmospheric parameters derived from `DayNightState`.
#[derive(Clone, Copy, Debug)]
pub struct AtmosphereSample {
    pub sun_dir: [f32; 3],
    pub moon_dir: [f32; 3],
    pub sun_elevation: f32,
    pub sun_intensity: f32,
    pub moon_intensity: f32,
    pub moon_phase: f32,
    pub zenith_color: [f32; 3],
    pub horizon_color: [f32; 3],
    pub sun_color: [f32; 3],
    pub ambient_color: [f32; 3],
    pub fog_color: [f32; 3],
    pub star_visibility: f32,
    pub aurora_strength: f32,
    pub is_night: bool,
}

impl DayNightState {
    pub fn tick(&mut self, dt_seconds: f32) {
        if self.paused || self.seconds_per_hour <= 0.01 {
            return;
        }
        self.time_of_day_hours += dt_seconds / self.seconds_per_hour;
        while self.time_of_day_hours >= 24.0 {
            self.time_of_day_hours -= 24.0;
            self.day_count = self.day_count.saturating_add(1);
        }
        while self.time_of_day_hours < 0.0 {
            self.time_of_day_hours += 24.0;
        }
    }

    pub fn formatted_clock(&self) -> String {
        let total_minutes = (self.time_of_day_hours * 60.0).floor() as u32 % (24 * 60);
        let h = total_minutes / 60;
        let m = total_minutes % 60;
        format!("Day {}  {:02}:{:02}", self.day_count, h, m)
    }

    pub fn phase_label(&self) -> &'static str {
        let h = self.time_of_day_hours;
        if (5.0..7.5).contains(&h) {
            "Dawn"
        } else if (7.5..11.0).contains(&h) {
            "Morning"
        } else if (11.0..16.5).contains(&h) {
            "Midday"
        } else if (16.5..19.5).contains(&h) {
            "Sunset"
        } else if (19.5..21.0).contains(&h) {
            "Dusk"
        } else {
            "Night"
        }
    }

    /// Ambient temperature offset (°C) driven by solar angle.
    pub fn temperature_offset_c(&self) -> f32 {
        let angle = ((self.time_of_day_hours - 14.0) / 24.0) * std::f32::consts::TAU;
        angle.cos() * 6.5
    }

    pub fn evaluate(&self, aurora_setting: bool) -> AtmosphereSample {
        // Sunrise near 6:00, solar noon at 12:00, sunset near 18:00.
        let t = (self.time_of_day_hours - 6.0) / 24.0 * std::f32::consts::TAU;
        let sun_elev = t.sin();
        let sun_x = t.cos() * 0.92;
        let sun_z = -0.34;
        let sun_len = (sun_x * sun_x + sun_elev * sun_elev + sun_z * sun_z).sqrt().max(1e-5);
        let sun_dir = [sun_x / sun_len, sun_elev / sun_len, sun_z / sun_len];
        let moon_dir = [-sun_dir[0], -sun_dir[1], -sun_dir[2]];

        // 28-day lunar phase cycle in [0.15, 1.0].
        let phase_angle = (self.day_count as f32 / 28.0) * std::f32::consts::TAU;
        let moon_phase = 0.55 + 0.45 * phase_angle.cos();

        let daylight = smooth(sun_elev, -0.10, 0.28);
        let twilight = smooth(sun_elev, -0.22, 0.08) * (1.0 - smooth(sun_elev, 0.05, 0.36));
        let night = 1.0 - smooth(sun_elev, -0.12, 0.14);

        let sun_intensity = smooth(sun_elev, -0.05, 0.25) * (0.45 + 0.55 * sun_elev.max(0.0));
        let moon_intensity = smooth(moon_dir[1], -0.02, 0.22) * moon_phase * 0.32;

        // Sky colors blend smoothly across night -> dawn/dusk -> noon.
        let day_zenith = [0.11, 0.32, 0.72];
        let dusk_zenith = [0.16, 0.14, 0.32];
        let night_zenith = [0.012, 0.020, 0.052];

        let day_horizon = [0.56, 0.72, 0.90];
        let dusk_horizon = [0.96, 0.44, 0.20];
        let night_horizon = [0.035, 0.052, 0.10];

        let zenith_color = mix3(
            mix3(night_zenith, dusk_zenith, twilight),
            day_zenith,
            daylight,
        );
        let horizon_color = mix3(
            mix3(night_horizon, dusk_horizon, twilight),
            day_horizon,
            daylight,
        );
        let sun_color = mix3([1.0, 0.46, 0.20], [1.0, 0.95, 0.86], smooth(sun_elev, 0.02, 0.34));
        let ambient_color = mix3(
            [0.05, 0.08, 0.16],
            mix3([0.38, 0.26, 0.24], [0.34, 0.44, 0.58], daylight),
            (daylight + twilight * 0.75).clamp(0.0, 1.0),
        );
        let fog_color = mix3(horizon_color, ambient_color, 0.22);

        let aurora_strength = if self.aurora_enabled && aurora_setting {
            night * (0.45 + 0.55 * ((self.time_of_day_hours * 0.7).sin() * 0.5 + 0.5))
        } else {
            0.0
        };

        AtmosphereSample {
            sun_dir,
            moon_dir,
            sun_elevation: sun_elev,
            sun_intensity,
            moon_intensity,
            moon_phase,
            zenith_color,
            horizon_color,
            sun_color,
            ambient_color,
            fog_color,
            star_visibility: night,
            aurora_strength,
            is_night: sun_elev < -0.06,
        }
    }
}

#[inline]
fn smooth(x: f32, edge0: f32, edge1: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
