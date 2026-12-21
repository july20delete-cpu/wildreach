//! Persistent game settings across Graphics, Lighting, Performance, Audio, and Controls.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityPreset {
    Low,
    Medium,
    High,
    Ultra,
    Custom,
}

impl QualityPreset {
    pub const ALL: [QualityPreset; 5] = [
        QualityPreset::Low,
        QualityPreset::Medium,
        QualityPreset::High,
        QualityPreset::Ultra,
        QualityPreset::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            QualityPreset::Low => "Low",
            QualityPreset::Medium => "Medium",
            QualityPreset::High => "High",
            QualityPreset::Ultra => "Ultra",
            QualityPreset::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowDisplayMode {
    Windowed,
    BorderlessFullscreen,
    ExclusiveFullscreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AntiAliasingMode {
    Off,
    Fxaa,
    Smaa,
    Msaa4x,
    Taa,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryBudgetMode {
    Conservative, // ~256 MB chunk cache
    Balanced,     // ~512 MB chunk cache
    Expanded,     // ~1024 MB chunk cache
    Maximum,      // ~2048 MB chunk cache
}

impl MemoryBudgetMode {
    pub fn max_cached_chunks(self) -> usize {
        match self {
            MemoryBudgetMode::Conservative => 64,
            MemoryBudgetMode::Balanced => 144,
            MemoryBudgetMode::Expanded => 256,
            MemoryBudgetMode::Maximum => 400,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphicsSettings {
    pub resolution: [u32; 2],
    pub display_mode: WindowDisplayMode,
    pub quality_preset: QualityPreset,
    pub texture_quality: QualityPreset,
    pub shadow_quality: QualityPreset,
    pub shader_quality: QualityPreset,
    /// View distance in meters (controls fog/horizon fade & camera far clip).
    pub view_distance: f32,
    /// Render distance in chunks (radius).
    pub render_distance_chunks: i32,
    pub anti_aliasing: AntiAliasingMode,
    pub ambient_occlusion: bool,
    pub reflection_quality: QualityPreset,
    pub global_illumination_quality: QualityPreset,
    pub bloom: bool,
    pub motion_blur: bool,
    pub depth_of_field: bool,
    pub volumetric_lighting: bool,
    /// Multiplier 0.0 .. 1.5 for trees/bushes/ferns.
    pub foliage_density: f32,
    /// Multiplier 0.0 .. 1.5 for grass tufts & wildflowers.
    pub grass_density: f32,
    pub water_quality: QualityPreset,
    pub cloud_quality: QualityPreset,
}

impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            resolution: [1920, 1080],
            display_mode: WindowDisplayMode::Windowed,
            quality_preset: QualityPreset::High,
            texture_quality: QualityPreset::High,
            shadow_quality: QualityPreset::High,
            shader_quality: QualityPreset::High,
            view_distance: 420.0,
            render_distance_chunks: 6,
            anti_aliasing: AntiAliasingMode::Msaa4x,
            ambient_occlusion: true,
            reflection_quality: QualityPreset::High,
            global_illumination_quality: QualityPreset::Medium,
            bloom: true,
            motion_blur: false,
            depth_of_field: false,
            volumetric_lighting: true,
            foliage_density: 1.0,
            grass_density: 1.0,
            water_quality: QualityPreset::High,
            cloud_quality: QualityPreset::High,
        }
    }
}

impl GraphicsSettings {
    /// Applies a unified preset across dependent graphics sub-settings.
    pub fn apply_preset(&mut self, preset: QualityPreset) {
        self.quality_preset = preset;
        match preset {
            QualityPreset::Low => {
                self.texture_quality = QualityPreset::Low;
                self.shadow_quality = QualityPreset::Low;
                self.shader_quality = QualityPreset::Low;
                self.view_distance = 220.0;
                self.render_distance_chunks = 3;
                self.anti_aliasing = AntiAliasingMode::Off;
                self.ambient_occlusion = false;
                self.reflection_quality = QualityPreset::Low;
                self.global_illumination_quality = QualityPreset::Low;
                self.bloom = false;
                self.motion_blur = false;
                self.depth_of_field = false;
                self.volumetric_lighting = false;
                self.foliage_density = 0.45;
                self.grass_density = 0.35;
                self.water_quality = QualityPreset::Low;
                self.cloud_quality = QualityPreset::Low;
            }
            QualityPreset::Medium => {
                self.texture_quality = QualityPreset::Medium;
                self.shadow_quality = QualityPreset::Medium;
                self.shader_quality = QualityPreset::Medium;
                self.view_distance = 320.0;
                self.render_distance_chunks = 5;
                self.anti_aliasing = AntiAliasingMode::Fxaa;
                self.ambient_occlusion = true;
                self.reflection_quality = QualityPreset::Medium;
                self.global_illumination_quality = QualityPreset::Low;
                self.bloom = true;
                self.motion_blur = false;
                self.depth_of_field = false;
                self.volumetric_lighting = true;
                self.foliage_density = 0.75;
                self.grass_density = 0.70;
                self.water_quality = QualityPreset::Medium;
                self.cloud_quality = QualityPreset::Medium;
            }
            QualityPreset::High => {
                let res = self.resolution;
                let mode = self.display_mode;
                *self = Self::default();
                self.resolution = res;
                self.display_mode = mode;
            }
            QualityPreset::Ultra => {
                self.texture_quality = QualityPreset::Ultra;
                self.shadow_quality = QualityPreset::Ultra;
                self.shader_quality = QualityPreset::Ultra;
                self.view_distance = 640.0;
                self.render_distance_chunks = 9;
                self.anti_aliasing = AntiAliasingMode::Taa;
                self.ambient_occlusion = true;
                self.reflection_quality = QualityPreset::Ultra;
                self.global_illumination_quality = QualityPreset::High;
                self.bloom = true;
                self.motion_blur = true;
                self.depth_of_field = true;
                self.volumetric_lighting = true;
                self.foliage_density = 1.35;
                self.grass_density = 1.35;
                self.water_quality = QualityPreset::Ultra;
                self.cloud_quality = QualityPreset::Ultra;
            }
            QualityPreset::Custom => {}
        }
    }

    pub fn texture_resolution(&self) -> u32 {
        match self.texture_quality {
            QualityPreset::Low => 256,
            QualityPreset::Medium => 512,
            QualityPreset::High | QualityPreset::Custom => 1024,
            QualityPreset::Ultra => 2048,
        }
    }

    pub fn shadow_map_size(&self) -> usize {
        match self.shadow_quality {
            QualityPreset::Low => 512,
            QualityPreset::Medium => 1024,
            QualityPreset::High | QualityPreset::Custom => 2048,
            QualityPreset::Ultra => 4096,
        }
    }

    pub fn cloud_octaves(&self) -> u32 {
        match self.cloud_quality {
            QualityPreset::Low => 2,
            QualityPreset::Medium => 3,
            QualityPreset::High | QualityPreset::Custom => 4,
            QualityPreset::Ultra => 5,
        }
    }

    pub fn wave_quality_scale(&self) -> f32 {
        match self.water_quality {
            QualityPreset::Low => 0.45,
            QualityPreset::Medium => 0.75,
            QualityPreset::High | QualityPreset::Custom => 1.0,
            QualityPreset::Ultra => 1.3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LightingSettings {
    pub sun_intensity: f32,
    pub moon_intensity: f32,
    /// EV exposure compensation (-2.5 .. +2.5).
    pub exposure: f32,
    /// Brightness midpoint (0.2 .. 0.8, neutral 0.5).
    pub brightness: f32,
    /// Contrast multiplier (0.6 .. 1.6, neutral 1.0).
    pub contrast: f32,
    /// Display gamma (1.6 .. 2.8, neutral 2.2).
    pub gamma: f32,
    /// Fog multiplier (0.0 .. 2.5).
    pub fog_intensity: f32,
    /// Shadow cascade far distance in meters.
    pub shadow_distance: f32,
    /// Optional polar aurora ribbons at night.
    pub aurora_enabled: bool,
}

impl Default for LightingSettings {
    fn default() -> Self {
        Self {
            sun_intensity: 1.0,
            moon_intensity: 1.0,
            exposure: 0.0,
            brightness: 0.5,
            contrast: 1.0,
            gamma: 2.2,
            fog_intensity: 1.0,
            shadow_distance: 140.0,
            aurora_enabled: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PerformanceSettings {
    /// 0 = unlimited.
    pub fps_limit: u32,
    pub vsync: bool,
    pub multithreading: bool,
    pub worker_threads: usize,
    pub dynamic_resolution: bool,
    pub chunk_loading_distance: i32,
    pub memory_budget: MemoryBudgetMode,
}

impl Default for PerformanceSettings {
    fn default() -> Self {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4);
        Self {
            fps_limit: 0,
            vsync: true,
            multithreading: true,
            worker_threads: (cores / 2).clamp(1, 6),
            dynamic_resolution: false,
            chunk_loading_distance: 6,
            memory_budget: MemoryBudgetMode::Balanced,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AudioSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub environment_volume: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.85,
            music_volume: 0.45,
            sfx_volume: 0.80,
            environment_volume: 0.70,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum InputAction {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Jump,
    Sprint,
    Crouch,
    ToggleCameraMode,
    Interact,
    PrimaryAction,
    SecondaryAction,
    Inventory,
    Crafting,
    BuildMenu,
    Map,
    Pause,
    RotateBuilding,
    EatQuick,
}

impl InputAction {
    pub fn default_binding(self) -> &'static str {
        match self {
            InputAction::MoveForward => "KeyW",
            InputAction::MoveBackward => "KeyS",
            InputAction::MoveLeft => "KeyA",
            InputAction::MoveRight => "KeyD",
            InputAction::Jump => "Space",
            InputAction::Sprint => "ShiftLeft",
            InputAction::Crouch => "ControlLeft",
            InputAction::ToggleCameraMode => "KeyV",
            InputAction::Interact => "KeyE",
            InputAction::PrimaryAction => "MouseLeft",
            InputAction::SecondaryAction => "MouseRight",
            InputAction::Inventory => "Tab",
            InputAction::Crafting => "KeyC",
            InputAction::BuildMenu => "KeyB",
            InputAction::Map => "KeyM",
            InputAction::Pause => "Escape",
            InputAction::RotateBuilding => "KeyR",
            InputAction::EatQuick => "KeyF",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            InputAction::MoveForward => "Move Forward",
            InputAction::MoveBackward => "Move Backward",
            InputAction::MoveLeft => "Move Left",
            InputAction::MoveRight => "Move Right",
            InputAction::Jump => "Jump / Swim Up",
            InputAction::Sprint => "Sprint",
            InputAction::Crouch => "Crouch / Dive",
            InputAction::ToggleCameraMode => "Switch 1st / 3rd Person",
            InputAction::Interact => "Interact / Harvest",
            InputAction::PrimaryAction => "Mine / Chop / Attack / Place",
            InputAction::SecondaryAction => "Remove / Alt Action",
            InputAction::Inventory => "Inventory",
            InputAction::Crafting => "Crafting Menu",
            InputAction::BuildMenu => "Building Mode",
            InputAction::Map => "World Map",
            InputAction::Pause => "Pause / Menu",
            InputAction::RotateBuilding => "Rotate Structure",
            InputAction::EatQuick => "Quick Consume",
        }
    }

    pub const ALL: [InputAction; 18] = [
        InputAction::MoveForward,
        InputAction::MoveBackward,
        InputAction::MoveLeft,
        InputAction::MoveRight,
        InputAction::Jump,
        InputAction::Sprint,
        InputAction::Crouch,
        InputAction::ToggleCameraMode,
        InputAction::Interact,
        InputAction::PrimaryAction,
        InputAction::SecondaryAction,
        InputAction::Inventory,
        InputAction::Crafting,
        InputAction::BuildMenu,
        InputAction::Map,
        InputAction::Pause,
        InputAction::RotateBuilding,
        InputAction::EatQuick,
    ];
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ControlSettings {
    pub key_bindings: BTreeMap<InputAction, String>,
    pub mouse_sensitivity: f32,
    pub camera_sensitivity: f32,
    pub invert_camera_y: bool,
    pub controller_enabled: bool,
    pub controller_deadzone: f32,
}

impl Default for ControlSettings {
    fn default() -> Self {
        let mut key_bindings = BTreeMap::new();
        for action in InputAction::ALL {
            key_bindings.insert(action, action.default_binding().to_string());
        }
        Self {
            key_bindings,
            mouse_sensitivity: 1.0,
            camera_sensitivity: 1.0,
            invert_camera_y: false,
            controller_enabled: true,
            controller_deadzone: 0.15,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameSettings {
    pub version: u32,
    pub graphics: GraphicsSettings,
    pub lighting: LightingSettings,
    pub performance: PerformanceSettings,
    pub audio: AudioSettings,
    pub controls: ControlSettings,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            version: 1,
            graphics: GraphicsSettings::default(),
            lighting: LightingSettings::default(),
            performance: PerformanceSettings::default(),
            audio: AudioSettings::default(),
            controls: ControlSettings::default(),
        }
    }
}

impl GameSettings {
    /// Clamps every user-adjustable setting into safe numeric limits.
    pub fn sanitize(&mut self) {
        self.graphics.resolution[0] = self.graphics.resolution[0].clamp(640, 7680);
        self.graphics.resolution[1] = self.graphics.resolution[1].clamp(360, 4320);
        self.graphics.view_distance = self.graphics.view_distance.clamp(120.0, 1200.0);
        self.graphics.render_distance_chunks = self.graphics.render_distance_chunks.clamp(2, 16);
        self.graphics.foliage_density = self.graphics.foliage_density.clamp(0.0, 1.5);
        self.graphics.grass_density = self.graphics.grass_density.clamp(0.0, 1.5);

        self.lighting.sun_intensity = self.lighting.sun_intensity.clamp(0.1, 3.0);
        self.lighting.moon_intensity = self.lighting.moon_intensity.clamp(0.0, 3.0);
        self.lighting.exposure = self.lighting.exposure.clamp(-2.5, 2.5);
        self.lighting.brightness = self.lighting.brightness.clamp(0.2, 0.8);
        self.lighting.contrast = self.lighting.contrast.clamp(0.6, 1.6);
        self.lighting.gamma = self.lighting.gamma.clamp(1.6, 2.8);
        self.lighting.fog_intensity = self.lighting.fog_intensity.clamp(0.0, 2.5);
        self.lighting.shadow_distance = self.lighting.shadow_distance.clamp(30.0, 360.0);

        self.performance.fps_limit = self.performance.fps_limit.min(360);
        self.performance.worker_threads = self.performance.worker_threads.clamp(1, 8);
        self.performance.chunk_loading_distance =
            self.performance.chunk_loading_distance.clamp(2, 16);

        self.audio.master_volume = self.audio.master_volume.clamp(0.0, 1.0);
        self.audio.music_volume = self.audio.music_volume.clamp(0.0, 1.0);
        self.audio.sfx_volume = self.audio.sfx_volume.clamp(0.0, 1.0);
        self.audio.environment_volume = self.audio.environment_volume.clamp(0.0, 1.0);

        self.controls.mouse_sensitivity = self.controls.mouse_sensitivity.clamp(0.1, 4.0);
        self.controls.camera_sensitivity = self.controls.camera_sensitivity.clamp(0.1, 4.0);
        self.controls.controller_deadzone = self.controls.controller_deadzone.clamp(0.02, 0.45);

        for action in InputAction::ALL {
            self.controls
                .key_bindings
                .entry(action)
                .or_insert_with(|| action.default_binding().to_string());
        }
    }

    pub fn effective_volume(&self, channel: &str) -> f32 {
        let base = self.audio.master_volume;
        match channel {
            "music" => base * self.audio.music_volume,
            "sfx" => base * self.audio.sfx_volume,
            "env" => base * self.audio.environment_volume,
            _ => base,
        }
    }
}

pub fn default_settings_path() -> PathBuf {
    PathBuf::from("saves").join("settings.json")
}

/// Loads settings from `path`, falling back cleanly to validated defaults if absent or corrupt.
pub fn load_settings(path: &Path) -> GameSettings {
    match fs::read_to_string(path) {
        Ok(text) => match serde_json::from_str::<GameSettings>(&text) {
            Ok(mut s) => {
                s.sanitize();
                s
            }
            Err(_) => GameSettings::default(),
        },
        Err(_) => GameSettings::default(),
    }
}

/// Atomically persists settings via a temporary file rename to avoid partial/corrupt writes.
pub fn save_settings(path: &Path, settings: &GameSettings) -> std::io::Result<()> {
    let mut clean = settings.clone();
    clean.sanitize();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(&clean)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
