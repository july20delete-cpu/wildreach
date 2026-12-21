//! Dynamic weather system: Clear, Cloudy, Fog, Rain, Heavy Rain, Thunderstorm, Snow, Wind, Lightning.

use serde::{Deserialize, Serialize};

use crate::world::biomes::{hash_u64, lerp, BiomeId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeatherKind {
    Clear,
    Cloudy,
    Fog,
    Rain,
    HeavyRain,
    Thunderstorm,
    Snow,
}

impl WeatherKind {
    pub const ALL: [WeatherKind; 7] = [
        WeatherKind::Clear,
        WeatherKind::Cloudy,
        WeatherKind::Fog,
        WeatherKind::Rain,
        WeatherKind::HeavyRain,
        WeatherKind::Thunderstorm,
        WeatherKind::Snow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            WeatherKind::Clear => "Clear Skies",
            WeatherKind::Cloudy => "Cloudy",
            WeatherKind::Fog => "Dense Fog",
            WeatherKind::Rain => "Light Rain",
            WeatherKind::HeavyRain => "Heavy Rain",
            WeatherKind::Thunderstorm => "Thunderstorm",
            WeatherKind::Snow => "Snowfall",
        }
    }

    pub fn target_profile(self) -> WeatherProfile {
        match self {
            WeatherKind::Clear => WeatherProfile {
                cloud_coverage: 0.24,
                overcast: 0.0,
                precipitation: 0.0,
                fog_multiplier: 1.0,
                wind_strength: 0.45,
                snow_mode: 0.0,
                wetness_target: 0.0,
            },
            WeatherKind::Cloudy => WeatherProfile {
                cloud_coverage: 0.68,
                overcast: 0.45,
                precipitation: 0.0,
                fog_multiplier: 1.25,
                wind_strength: 0.72,
                snow_mode: 0.0,
                wetness_target: 0.05,
            },
            WeatherKind::Fog => WeatherProfile {
                cloud_coverage: 0.74,
                overcast: 0.55,
                precipitation: 0.0,
                fog_multiplier: 3.4,
                wind_strength: 0.30,
                snow_mode: 0.0,
                wetness_target: 0.25,
            },
            WeatherKind::Rain => WeatherProfile {
                cloud_coverage: 0.80,
                overcast: 0.68,
                precipitation: 0.52,
                fog_multiplier: 1.8,
                wind_strength: 1.15,
                snow_mode: 0.0,
                wetness_target: 0.78,
            },
            WeatherKind::HeavyRain => WeatherProfile {
                cloud_coverage: 0.92,
                overcast: 0.84,
                precipitation: 0.92,
                fog_multiplier: 2.3,
                wind_strength: 1.65,
                snow_mode: 0.0,
                wetness_target: 1.0,
            },
            WeatherKind::Thunderstorm => WeatherProfile {
                cloud_coverage: 0.97,
                overcast: 0.94,
                precipitation: 1.0,
                fog_multiplier: 2.6,
                wind_strength: 2.15,
                snow_mode: 0.0,
                wetness_target: 1.0,
            },
            WeatherKind::Snow => WeatherProfile {
                cloud_coverage: 0.82,
                overcast: 0.65,
                precipitation: 0.74,
                fog_multiplier: 2.2,
                wind_strength: 1.05,
                snow_mode: 1.0,
                wetness_target: 0.30,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeatherProfile {
    pub cloud_coverage: f32,
    pub overcast: f32,
    pub precipitation: f32,
    pub fog_multiplier: f32,
    pub wind_strength: f32,
    pub snow_mode: f32,
    pub wetness_target: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeatherState {
    pub current: WeatherKind,
    pub target: WeatherKind,
    pub transition_timer: f32,
    pub hold_timer: f32,
    pub profile: WeatherProfile,
    pub wind_dir: [f32; 2],
    pub wetness: f32,
    pub lightning_flash: f32,
    pub next_lightning_in: f32,
    pub thunder_pending_delay: Option<f32>,
    pub thunder_triggered_this_tick: bool,
    pub rng_state: u64,
}

impl Default for WeatherState {
    fn default() -> Self {
        Self {
            current: WeatherKind::Clear,
            target: WeatherKind::Clear,
            transition_timer: 180.0,
            hold_timer: 180.0,
            profile: WeatherKind::Clear.target_profile(),
            wind_dir: [0.85, 0.52],
            wetness: 0.0,
            lightning_flash: 0.0,
            next_lightning_in: 11.0,
            thunder_pending_delay: None,
            thunder_triggered_this_tick: false,
            rng_state: 0x57E4_7AE2_91C3_5501,
        }
    }
}

impl WeatherState {
    fn next_rand01(&mut self) -> f32 {
        self.rng_state = hash_u64(self.rng_state);
        ((self.rng_state >> 40) as f32) / ((1u32 << 24) as f32)
    }

    pub fn set_weather(&mut self, kind: WeatherKind) {
        self.target = kind;
        self.hold_timer = 150.0;
    }

    /// Steps weather evolution, wind drift, wetness buildup, lightning flashes, and thunder delay.
    pub fn tick(&mut self, dt: f32, biome: BiomeId) {
        self.thunder_triggered_this_tick = false;
        self.hold_timer -= dt;
        if self.hold_timer <= 0.0 {
            let roll = self.next_rand01();
            let next = if biome.is_cold() {
                if roll < 0.35 {
                    WeatherKind::Clear
                } else if roll < 0.60 {
                    WeatherKind::Cloudy
                } else if roll < 0.72 {
                    WeatherKind::Fog
                } else {
                    WeatherKind::Snow
                }
            } else if biome.is_arid() {
                if roll < 0.72 {
                    WeatherKind::Clear
                } else if roll < 0.90 {
                    WeatherKind::Cloudy
                } else {
                    WeatherKind::Fog
                }
            } else if roll < 0.36 {
                WeatherKind::Clear
            } else if roll < 0.56 {
                WeatherKind::Cloudy
            } else if roll < 0.68 {
                WeatherKind::Fog
            } else if roll < 0.82 {
                WeatherKind::Rain
            } else if roll < 0.92 {
                WeatherKind::HeavyRain
            } else {
                WeatherKind::Thunderstorm
            };
            self.target = next;
            self.hold_timer = 95.0 + self.next_rand01() * 145.0;
        }

        // Convert incoming rain to snow smoothly when entering alpine/tundra biomes.
        let mut desired = self.target.target_profile();
        if biome.is_cold() && desired.precipitation > 0.01 {
            desired.snow_mode = 1.0;
        }

        let rate = (dt * 0.14).clamp(0.0, 1.0);
        self.profile.cloud_coverage = lerp(self.profile.cloud_coverage, desired.cloud_coverage, rate);
        self.profile.overcast = lerp(self.profile.overcast, desired.overcast, rate);
        self.profile.precipitation = lerp(self.profile.precipitation, desired.precipitation, rate);
        self.profile.fog_multiplier = lerp(self.profile.fog_multiplier, desired.fog_multiplier, rate);
        self.profile.wind_strength = lerp(self.profile.wind_strength, desired.wind_strength, rate);
        self.profile.snow_mode = lerp(self.profile.snow_mode, desired.snow_mode, rate);
        self.profile.wetness_target = lerp(self.profile.wetness_target, desired.wetness_target, rate);

        // Ground dries slowly after rain stops.
        let wet_rate = if self.profile.wetness_target > self.wetness {
            dt * 0.08
        } else {
            dt * 0.025
        };
        self.wetness = lerp(self.wetness, self.profile.wetness_target, wet_rate.clamp(0.0, 1.0));

        if (self.profile.cloud_coverage - desired.cloud_coverage).abs() < 0.05 {
            self.current = self.target;
        }

        // Gently rotate wind vector over time.
        let angle_delta = (self.rng_state as f32 * 1e-19).sin() * 0.02 * dt + 0.015 * dt;
        let (s, c) = angle_delta.sin_cos();
        let wx = self.wind_dir[0] * c - self.wind_dir[1] * s;
        let wz = self.wind_dir[0] * s + self.wind_dir[1] * c;
        let len = (wx * wx + wz * wz).sqrt().max(1e-5);
        self.wind_dir = [wx / len, wz / len];

        // Lightning flash decay & scheduled thunderstorm bolts.
        self.lightning_flash = (self.lightning_flash - dt * 3.8).max(0.0);
        if let Some(delay) = self.thunder_pending_delay.as_mut() {
            *delay -= dt;
            if *delay <= 0.0 {
                self.thunder_pending_delay = None;
                self.thunder_triggered_this_tick = true;
            }
        }
        if matches!(self.target, WeatherKind::Thunderstorm) && self.profile.overcast > 0.72 {
            self.next_lightning_in -= dt;
            if self.next_lightning_in <= 0.0 {
                self.lightning_flash = 1.0;
                self.thunder_pending_delay = Some(0.35 + self.next_rand01() * 1.9);
                self.next_lightning_in = 5.0 + self.next_rand01() * 11.0;
            }
        }
    }

    pub fn temperature_offset_c(&self) -> f32 {
        -self.profile.overcast * 3.5 - self.profile.precipitation * 3.0 - self.profile.snow_mode * 5.0
    }

    pub fn waters_crops(&self) -> bool {
        self.profile.precipitation > 0.25 && self.profile.snow_mode < 0.5
    }
}
