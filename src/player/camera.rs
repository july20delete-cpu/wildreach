//! First-person and third-person spring-arm camera controller and post-FX mapping.

use serde::{Deserialize, Serialize};

use crate::save::settings_save::{AntiAliasingMode, ControlSettings, GraphicsSettings};
use crate::world::chunks::ChunkManager;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CameraPerspective {
    FirstPerson,
    ThirdPerson,
}

#[derive(Clone, Debug)]
pub struct CameraRig {
    pub perspective: CameraPerspective,
    pub yaw: f32,
    pub pitch: f32,
    pub third_person_distance: f32,
    pub bob_phase: f32,
    pub fov_degrees: f32,
    pub world_pos: [f32; 3],
    pub forward: [f32; 3],
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            perspective: CameraPerspective::FirstPerson,
            yaw: 0.0,
            pitch: -0.06,
            third_person_distance: 5.5,
            bob_phase: 0.0,
            fov_degrees: 72.0,
            world_pos: [0.0, 10.2, 0.0],
            forward: [0.0, 0.0, -1.0],
        }
    }
}

impl CameraRig {
    pub fn toggle_perspective(&mut self) {
        self.perspective = match self.perspective {
            CameraPerspective::FirstPerson => CameraPerspective::ThirdPerson,
            CameraPerspective::ThirdPerson => CameraPerspective::FirstPerson,
        };
    }

    pub fn apply_look_delta(&mut self, dx: f32, dy: f32, controls: &ControlSettings) {
        let sens = 0.0024 * controls.mouse_sensitivity * controls.camera_sensitivity;
        self.yaw -= dx * sens;
        let y_sign = if controls.invert_camera_y { 1.0 } else { -1.0 };
        self.pitch = (self.pitch + dy * sens * y_sign).clamp(-1.48, 1.48);
        self.update_forward();
    }

    pub fn update_forward(&mut self) {
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();
        let sy = self.yaw.sin();
        let cy = self.yaw.cos();
        self.forward = [-sy * cp, sp, -cy * cp];
    }

    pub fn right_xz(&self) -> [f32; 3] {
        [self.yaw.cos(), 0.0, -self.yaw.sin()]
    }

    pub fn forward_xz(&self) -> [f32; 3] {
        [-self.yaw.sin(), 0.0, -self.yaw.cos()]
    }

    /// Computes camera world position with head bob (1st person) or terrain-aware spring arm (3rd person).
    pub fn compute_camera_position(
        &mut self,
        player_eye: [f32; 3],
        speed: f32,
        is_grounded: bool,
        dt: f32,
        chunks: &ChunkManager,
    ) -> [f32; 3] {
        self.update_forward();
        if is_grounded && speed > 0.3 {
            self.bob_phase += dt * speed * 1.45;
        } else {
            self.bob_phase = 0.0;
        }
        let bob = if matches!(self.perspective, CameraPerspective::FirstPerson) && is_grounded {
            (self.bob_phase.sin() * 0.045) * (speed / 6.0).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let target = match self.perspective {
            CameraPerspective::FirstPerson => [player_eye[0], player_eye[1] + bob, player_eye[2]],
            CameraPerspective::ThirdPerson => {
                let mut dist = self.third_person_distance;
                let back = [-self.forward[0], -self.forward[1] + 0.14, -self.forward[2]];
                let blen = (back[0] * back[0] + back[1] * back[1] + back[2] * back[2]).sqrt().max(1e-5);
                let bx = back[0] / blen;
                let by = back[1] / blen;
                let bz = back[2] / blen;
                let raw_x = player_eye[0] + bx * dist;
                let mut raw_y = player_eye[1] + by * dist;
                let raw_z = player_eye[2] + bz * dist;
                let ground = chunks.query_height(raw_x, raw_z);
                if raw_y < ground + 0.55 {
                    raw_y = ground + 0.55;
                    dist = dist.min(3.5);
                    let _ = dist;
                }
                [raw_x, raw_y, raw_z]
            }
        };
        self.world_pos = target;
        target
    }
}

/// Active post-processing configuration derived from `GraphicsSettings`.
#[derive(Clone, Copy, Debug)]
pub struct CameraPostFxConfig {
    pub bloom_enabled: bool,
    pub motion_blur_enabled: bool,
    pub depth_of_field_enabled: bool,
    pub ssao_enabled: bool,
    pub ssr_enabled: bool,
    pub volumetric_fog_enabled: bool,
    pub anti_aliasing: AntiAliasingMode,
    pub far_clip: f32,
}

impl CameraPostFxConfig {
    pub fn from_graphics(gfx: &GraphicsSettings) -> Self {
        Self {
            bloom_enabled: gfx.bloom,
            motion_blur_enabled: gfx.motion_blur,
            depth_of_field_enabled: gfx.depth_of_field,
            ssao_enabled: gfx.ambient_occlusion,
            ssr_enabled: !matches!(gfx.reflection_quality, crate::save::settings_save::QualityPreset::Low),
            volumetric_fog_enabled: gfx.volumetric_lighting,
            anti_aliasing: gfx.anti_aliasing,
            far_clip: gfx.view_distance * 1.4,
        }
    }
}
