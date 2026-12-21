//! Shadow cascade configuration, soft filtering presets, and quality mapping.

use crate::save::settings_save::{GraphicsSettings, LightingSettings, QualityPreset};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoftShadowFilter {
    Hardware2x2,
    Gaussian,
    Temporal,
}

#[derive(Clone, Copy, Debug)]
pub struct ShadowConfig {
    pub enabled: bool,
    pub map_size: usize,
    pub num_cascades: usize,
    pub first_cascade_far_bound: f32,
    pub max_distance: f32,
    pub depth_bias: f32,
    pub normal_bias: f32,
    pub filter: SoftShadowFilter,
}

impl ShadowConfig {
    pub fn from_settings(gfx: &GraphicsSettings, lighting: &LightingSettings) -> Self {
        let (num_cascades, filter, normal_bias) = match gfx.shadow_quality {
            QualityPreset::Low => (2, SoftShadowFilter::Hardware2x2, 1.8),
            QualityPreset::Medium => (3, SoftShadowFilter::Gaussian, 1.3),
            QualityPreset::High | QualityPreset::Custom => (4, SoftShadowFilter::Gaussian, 0.9),
            QualityPreset::Ultra => (4, SoftShadowFilter::Temporal, 0.65),
        };
        let max_distance = lighting.shadow_distance.clamp(30.0, 360.0);
        Self {
            enabled: true,
            map_size: gfx.shadow_map_size(),
            num_cascades,
            first_cascade_far_bound: (max_distance * 0.14).clamp(10.0, 42.0),
            max_distance,
            depth_bias: 0.02,
            normal_bias,
            filter,
        }
    }
}
