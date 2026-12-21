//! Complete interactive Settings menu covering Graphics, Lighting, Performance, Audio, and Controls.

use crate::save::settings_save::{
    AntiAliasingMode, GameSettings, InputAction, MemoryBudgetMode, QualityPreset, WindowDisplayMode,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsCategory {
    Graphics,
    Lighting,
    Performance,
    Audio,
    Controls,
}

impl SettingsCategory {
    pub const ALL: [SettingsCategory; 5] = [
        SettingsCategory::Graphics,
        SettingsCategory::Lighting,
        SettingsCategory::Performance,
        SettingsCategory::Audio,
        SettingsCategory::Controls,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsCategory::Graphics => "Graphics",
            SettingsCategory::Lighting => "Lighting",
            SettingsCategory::Performance => "Performance",
            SettingsCategory::Audio => "Audio",
            SettingsCategory::Controls => "Controls",
        }
    }
}

pub const RESOLUTIONS: [[u32; 2]; 5] = [
    [1280, 720],
    [1600, 900],
    [1920, 1080],
    [2560, 1440],
    [3840, 2160],
];

/// Applies a named settings action so UI buttons and headless tests share identical mutation logic.
pub fn apply_settings_adjustment(settings: &mut GameSettings, key: &str, step: f32) {
    let dir = if step >= 0.0 { 1 } else { -1 };
    match key {
        "resolution" => {
            let cur = RESOLUTIONS
                .iter()
                .position(|&r| r == settings.graphics.resolution)
                .unwrap_or(2) as i32;
            let next = (cur + dir).rem_euclid(RESOLUTIONS.len() as i32) as usize;
            settings.graphics.resolution = RESOLUTIONS[next];
        }
        "display_mode" => {
            settings.graphics.display_mode = match settings.graphics.display_mode {
                WindowDisplayMode::Windowed => WindowDisplayMode::BorderlessFullscreen,
                WindowDisplayMode::BorderlessFullscreen => WindowDisplayMode::ExclusiveFullscreen,
                WindowDisplayMode::ExclusiveFullscreen => WindowDisplayMode::Windowed,
            };
        }
        "quality_preset" => {
            let p = cycle_quality(settings.graphics.quality_preset, dir);
            settings.graphics.apply_preset(p);
        }
        "texture_quality" => {
            settings.graphics.texture_quality = cycle_quality(settings.graphics.texture_quality, dir);
            settings.graphics.quality_preset = QualityPreset::Custom;
        }
        "shadow_quality" => {
            settings.graphics.shadow_quality = cycle_quality(settings.graphics.shadow_quality, dir);
            settings.graphics.quality_preset = QualityPreset::Custom;
        }
        "shader_quality" => {
            settings.graphics.shader_quality = cycle_quality(settings.graphics.shader_quality, dir);
            settings.graphics.quality_preset = QualityPreset::Custom;
        }
        "view_distance" => settings.graphics.view_distance += step * 40.0,
        "render_distance" => settings.graphics.render_distance_chunks += dir,
        "anti_aliasing" => {
            let all = [
                AntiAliasingMode::Off,
                AntiAliasingMode::Fxaa,
                AntiAliasingMode::Smaa,
                AntiAliasingMode::Msaa4x,
                AntiAliasingMode::Taa,
            ];
            let idx = all.iter().position(|&m| m == settings.graphics.anti_aliasing).unwrap_or(0) as i32;
            settings.graphics.anti_aliasing = all[(idx + dir).rem_euclid(all.len() as i32) as usize];
        }
        "ambient_occlusion" => settings.graphics.ambient_occlusion = !settings.graphics.ambient_occlusion,
        "reflection_quality" => {
            settings.graphics.reflection_quality = cycle_quality(settings.graphics.reflection_quality, dir);
        }
        "gi_quality" => {
            settings.graphics.global_illumination_quality = cycle_quality(settings.graphics.global_illumination_quality, dir);
        }
        "bloom" => settings.graphics.bloom = !settings.graphics.bloom,
        "motion_blur" => settings.graphics.motion_blur = !settings.graphics.motion_blur,
        "depth_of_field" => settings.graphics.depth_of_field = !settings.graphics.depth_of_field,
        "volumetric_lighting" => settings.graphics.volumetric_lighting = !settings.graphics.volumetric_lighting,
        "foliage_density" => settings.graphics.foliage_density += step * 0.15,
        "grass_density" => settings.graphics.grass_density += step * 0.15,
        "water_quality" => settings.graphics.water_quality = cycle_quality(settings.graphics.water_quality, dir),
        "cloud_quality" => settings.graphics.cloud_quality = cycle_quality(settings.graphics.cloud_quality, dir),
        // Lighting
        "sun_intensity" => settings.lighting.sun_intensity += step * 0.15,
        "moon_intensity" => settings.lighting.moon_intensity += step * 0.15,
        "exposure" => settings.lighting.exposure += step * 0.25,
        "brightness" => settings.lighting.brightness += step * 0.05,
        "contrast" => settings.lighting.contrast += step * 0.08,
        "gamma" => settings.lighting.gamma += step * 0.1,
        "fog_intensity" => settings.lighting.fog_intensity += step * 0.15,
        "shadow_distance" => settings.lighting.shadow_distance += step * 20.0,
        "aurora_enabled" => settings.lighting.aurora_enabled = !settings.lighting.aurora_enabled,
        // Performance
        "fps_limit" => {
            let caps = [0u32, 30, 60, 90, 120, 144, 240];
            let idx = caps.iter().position(|&c| c == settings.performance.fps_limit).unwrap_or(0) as i32;
            settings.performance.fps_limit = caps[(idx + dir).rem_euclid(caps.len() as i32) as usize];
        }
        "vsync" => settings.performance.vsync = !settings.performance.vsync,
        "multithreading" => settings.performance.multithreading = !settings.performance.multithreading,
        "dynamic_resolution" => settings.performance.dynamic_resolution = !settings.performance.dynamic_resolution,
        "chunk_loading_distance" => settings.performance.chunk_loading_distance += dir,
        "memory_budget" => {
            let all = [
                MemoryBudgetMode::Conservative,
                MemoryBudgetMode::Balanced,
                MemoryBudgetMode::Expanded,
                MemoryBudgetMode::Maximum,
            ];
            let idx = all.iter().position(|&m| m == settings.performance.memory_budget).unwrap_or(1) as i32;
            settings.performance.memory_budget = all[(idx + dir).rem_euclid(all.len() as i32) as usize];
        }
        // Audio
        "master_volume" => settings.audio.master_volume += step * 0.05,
        "music_volume" => settings.audio.music_volume += step * 0.05,
        "sfx_volume" => settings.audio.sfx_volume += step * 0.05,
        "environment_volume" => settings.audio.environment_volume += step * 0.05,
        // Controls
        "mouse_sensitivity" => settings.controls.mouse_sensitivity += step * 0.1,
        "camera_sensitivity" => settings.controls.camera_sensitivity += step * 0.1,
        "invert_camera_y" => settings.controls.invert_camera_y = !settings.controls.invert_camera_y,
        "controller_enabled" => settings.controls.controller_enabled = !settings.controls.controller_enabled,
        _ => {}
    }
    settings.sanitize();
}

/// Lists `(key, label, formatted_value)` rows rendered inside the active Settings tab.
pub fn rows_for_category(settings: &GameSettings, tab: SettingsCategory) -> Vec<(&'static str, String, String)> {
    match tab {
        SettingsCategory::Graphics => vec![
            ("resolution", "Resolution".into(), format!("{}x{}", settings.graphics.resolution[0], settings.graphics.resolution[1])),
            ("display_mode", "Display Mode".into(), format!("{:?}", settings.graphics.display_mode)),
            ("quality_preset", "Graphics Quality".into(), settings.graphics.quality_preset.label().into()),
            ("texture_quality", "Texture Quality".into(), settings.graphics.texture_quality.label().into()),
            ("shadow_quality", "Shadow Quality".into(), settings.graphics.shadow_quality.label().into()),
            ("shader_quality", "Shader Quality".into(), settings.graphics.shader_quality.label().into()),
            ("view_distance", "View Distance".into(), format!("{:.0} m", settings.graphics.view_distance)),
            ("render_distance", "Render Distance".into(), format!("{} chunks", settings.graphics.render_distance_chunks)),
            ("anti_aliasing", "Anti-Aliasing".into(), format!("{:?}", settings.graphics.anti_aliasing)),
            ("ambient_occlusion", "Ambient Occlusion".into(), on_off(settings.graphics.ambient_occlusion).into()),
            ("reflection_quality", "Reflections".into(), settings.graphics.reflection_quality.label().into()),
            ("gi_quality", "Global Illumination".into(), settings.graphics.global_illumination_quality.label().into()),
            ("bloom", "Bloom".into(), on_off(settings.graphics.bloom).into()),
            ("motion_blur", "Motion Blur".into(), on_off(settings.graphics.motion_blur).into()),
            ("depth_of_field", "Depth of Field".into(), on_off(settings.graphics.depth_of_field).into()),
            ("volumetric_lighting", "Volumetric Lighting".into(), on_off(settings.graphics.volumetric_lighting).into()),
            ("foliage_density", "Foliage Density".into(), format!("{:.0}%", settings.graphics.foliage_density * 100.0)),
            ("grass_density", "Grass Density".into(), format!("{:.0}%", settings.graphics.grass_density * 100.0)),
            ("water_quality", "Water Quality".into(), settings.graphics.water_quality.label().into()),
            ("cloud_quality", "Cloud Quality".into(), settings.graphics.cloud_quality.label().into()),
        ],
        SettingsCategory::Lighting => vec![
            ("sun_intensity", "Sun Intensity".into(), format!("{:.2}", settings.lighting.sun_intensity)),
            ("moon_intensity", "Moon Intensity".into(), format!("{:.2}", settings.lighting.moon_intensity)),
            ("exposure", "Exposure (EV)".into(), format!("{:+.2}", settings.lighting.exposure)),
            ("brightness", "Brightness".into(), format!("{:.2}", settings.lighting.brightness)),
            ("contrast", "Contrast".into(), format!("{:.2}", settings.lighting.contrast)),
            ("gamma", "Gamma".into(), format!("{:.2}", settings.lighting.gamma)),
            ("fog_intensity", "Fog Intensity".into(), format!("{:.2}", settings.lighting.fog_intensity)),
            ("shadow_distance", "Shadow Distance".into(), format!("{:.0} m", settings.lighting.shadow_distance)),
            ("aurora_enabled", "Night Aurora".into(), on_off(settings.lighting.aurora_enabled).into()),
        ],
        SettingsCategory::Performance => vec![
            ("fps_limit", "FPS Limiter".into(), if settings.performance.fps_limit == 0 { "Unlimited".into() } else { format!("{} FPS", settings.performance.fps_limit) }),
            ("vsync", "VSync".into(), on_off(settings.performance.vsync).into()),
            ("multithreading", "Multithreading".into(), on_off(settings.performance.multithreading).into()),
            ("dynamic_resolution", "Dynamic Resolution".into(), on_off(settings.performance.dynamic_resolution).into()),
            ("chunk_loading_distance", "Chunk Load Distance".into(), format!("{} chunks", settings.performance.chunk_loading_distance)),
            ("memory_budget", "Memory Usage".into(), format!("{:?}", settings.performance.memory_budget)),
        ],
        SettingsCategory::Audio => vec![
            ("master_volume", "Master Volume".into(), format!("{:.0}%", settings.audio.master_volume * 100.0)),
            ("music_volume", "Music Volume".into(), format!("{:.0}%", settings.audio.music_volume * 100.0)),
            ("sfx_volume", "Sound Effects".into(), format!("{:.0}%", settings.audio.sfx_volume * 100.0)),
            ("environment_volume", "Environmental Audio".into(), format!("{:.0}%", settings.audio.environment_volume * 100.0)),
        ],
        SettingsCategory::Controls => {
            let mut rows = vec![
                ("mouse_sensitivity", "Mouse Sensitivity".into(), format!("{:.2}", settings.controls.mouse_sensitivity)),
                ("camera_sensitivity", "Camera Sensitivity".into(), format!("{:.2}", settings.controls.camera_sensitivity)),
                ("invert_camera_y", "Invert Camera Y".into(), on_off(settings.controls.invert_camera_y).into()),
                ("controller_enabled", "Controller Support".into(), on_off(settings.controls.controller_enabled).into()),
            ];
            for action in InputAction::ALL {
                let bound = settings
                    .controls
                    .key_bindings
                    .get(&action)
                    .cloned()
                    .unwrap_or_else(|| action.default_binding().to_string());
                rows.push(("bind_info", action.label().to_string(), bound));
            }
            rows
        }
    }
}

fn cycle_quality(cur: QualityPreset, dir: i32) -> QualityPreset {
    let basic = [
        QualityPreset::Low,
        QualityPreset::Medium,
        QualityPreset::High,
        QualityPreset::Ultra,
    ];
    let idx = basic.iter().position(|&p| p == cur).unwrap_or(2) as i32;
    basic[(idx + dir).rem_euclid(basic.len() as i32) as usize]
}

fn on_off(v: bool) -> &'static str {
    if v { "ON" } else { "OFF" }
}

#[cfg(feature = "desktop")]
pub mod desktop_ui {
    use bevy::picking::hover::Hovered;
    use bevy::prelude::*;
    use bevy::ui_widgets::{Activate, Button};

    use crate::game::{AppScreen, SettingsTab, WildreachSession};
    use crate::save::settings_save::{default_settings_path, save_settings};
    use crate::ui::settings::{apply_settings_adjustment, rows_for_category, SettingsCategory};

    #[derive(Component)]
    pub struct SettingsRoot;

    #[derive(Resource)]
    pub struct RebuildSettingsFlag;

    pub fn spawn_settings_ui(mut commands: Commands, session: Res<WildreachSession>) {
        let active = match session.settings_tab {
            SettingsTab::Graphics => SettingsCategory::Graphics,
            SettingsTab::Lighting => SettingsCategory::Lighting,
            SettingsTab::Performance => SettingsCategory::Performance,
            SettingsTab::Audio => SettingsCategory::Audio,
            SettingsTab::Controls => SettingsCategory::Controls,
        };

        let root = commands
            .spawn((
                SettingsRoot,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(36.0)),
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.08, 0.10, 0.88)),
            ))
            .id();

        let header = commands
            .spawn((
                Text::new("SETTINGS — Changes Apply Immediately & Save Automatically"),
                TextFont { font_size: FontSize::Px(26.0), ..default() },
                TextColor(Color::WHITE),
            ))
            .id();
        commands.entity(root).add_child(header);

        let tabs_row = commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .id();
        commands.entity(root).add_child(tabs_row);

        for cat in SettingsCategory::ALL {
            let color = if cat == active {
                Color::srgb(0.24, 0.56, 0.36)
            } else {
                Color::srgba(0.18, 0.24, 0.28, 0.92)
            };
            let btn = commands
                .spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        padding: UiRect::axes(Val::Px(18.0), Val::Px(9.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    children![(
                        Text::new(cat.label()),
                        TextFont { font_size: FontSize::Px(15.0), ..default() },
                        TextColor(Color::WHITE),
                    )],
                ))
                .observe(move |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.settings_tab = match cat {
                        SettingsCategory::Graphics => SettingsTab::Graphics,
                        SettingsCategory::Lighting => SettingsTab::Lighting,
                        SettingsCategory::Performance => SettingsTab::Performance,
                        SettingsCategory::Audio => SettingsTab::Audio,
                        SettingsCategory::Controls => SettingsTab::Controls,
                    };
                    cmds.insert_resource(RebuildSettingsFlag);
                })
                .id();
            commands.entity(tabs_row).add_child(btn);
        }

        let body = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                width: Val::Px(680.0),
                overflow: Overflow::scroll_y(),
                ..default()
            })
            .id();
        commands.entity(root).add_child(body);

        for (key, label, value) in rows_for_category(&session.settings, active) {
            let row = commands
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(5.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.12, 0.16, 0.19, 0.72)),
                ))
                .id();
            commands.entity(body).add_child(row);

            let lbl = commands
                .spawn((
                    Text::new(label),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.90, 0.92, 0.88)),
                ))
                .id();
            commands.entity(row).add_child(lbl);

            let ctrl = commands
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .id();
            commands.entity(row).add_child(ctrl);

            if key != "bind_info" {
                let dec = commands
                    .spawn((
                        Button,
                        Hovered::default(),
                        Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)), ..default() },
                        BackgroundColor(Color::srgba(0.24, 0.30, 0.34, 0.9)),
                        children![(Text::new("-"), TextFont { font_size: FontSize::Px(14.0), ..default() }, TextColor(Color::WHITE))],
                    ))
                    .observe(move |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                        apply_settings_adjustment(&mut s.settings, key, -1.0);
                        let _ = save_settings(&default_settings_path(), &s.settings);
                        s.settings_dirty = true;
                        cmds.insert_resource(RebuildSettingsFlag);
                    })
                    .id();
                commands.entity(ctrl).add_child(dec);
            }

            let val_txt = commands
                .spawn((
                    Text::new(value),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.72, 0.92, 0.76)),
                ))
                .id();
            commands.entity(ctrl).add_child(val_txt);

            if key != "bind_info" {
                let inc = commands
                    .spawn((
                        Button,
                        Hovered::default(),
                        Node { padding: UiRect::axes(Val::Px(10.0), Val::Px(3.0)), ..default() },
                        BackgroundColor(Color::srgba(0.24, 0.30, 0.34, 0.9)),
                        children![(Text::new("+"), TextFont { font_size: FontSize::Px(14.0), ..default() }, TextColor(Color::WHITE))],
                    ))
                    .observe(move |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                        apply_settings_adjustment(&mut s.settings, key, 1.0);
                        let _ = save_settings(&default_settings_path(), &s.settings);
                        s.settings_dirty = true;
                        cmds.insert_resource(RebuildSettingsFlag);
                    })
                    .id();
                commands.entity(ctrl).add_child(inc);
            }
        }

        let back = commands
            .spawn((
                Button,
                Hovered::default(),
                Node {
                    width: Val::Px(180.0),
                    height: Val::Px(40.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.24, 0.56, 0.36)),
                children![(
                    Text::new("Save & Return"),
                    TextFont { font_size: FontSize::Px(16.0), ..default() },
                    TextColor(Color::WHITE),
                )],
            ))
            .observe(|_: On<Activate>, s: Res<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                let _ = save_settings(&default_settings_path(), &s.settings);
                next.set(s.return_screen);
            })
            .id();
        commands.entity(root).add_child(back);
    }

    pub fn despawn_settings_ui(mut commands: Commands, q: Query<Entity, With<SettingsRoot>>) {
        for e in &q {
            commands.entity(e).despawn();
        }
    }

    pub fn rebuild_settings_if_flagged(
        mut commands: Commands,
        flag: Option<Res<RebuildSettingsFlag>>,
        q: Query<Entity, With<SettingsRoot>>,
        session: Res<WildreachSession>,
    ) {
        if flag.is_some() {
            commands.remove_resource::<RebuildSettingsFlag>();
            for e in &q {
                commands.entity(e).despawn();
            }
            spawn_settings_ui(commands, session);
        }
    }
}
