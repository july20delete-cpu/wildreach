//! In-game HUD (survival bars, hotbar, compass, minimap summary, notifications) & Inventory panel.

use crate::player::inventory::{Inventory, HOTBAR_SIZE};
use crate::player::survival::SurvivalStats;

/// Formats compass cardinal heading string (`N`, `NE`, `E`, ...) from camera yaw.
pub fn compass_heading(yaw_radians: f32) -> &'static str {
    let deg = (-yaw_radians.to_degrees()).rem_euclid(360.0);
    let dirs = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];
    let idx = (((deg + 22.5) / 45.0).floor() as usize) % 8;
    dirs[idx]
}

/// Builds a concise HUD text snapshot suitable for both live rendering and headless telemetry.
pub fn hud_summary_line(
    stats: &SurvivalStats,
    inv: &Inventory,
    yaw: f32,
    biome_name: &str,
    clock_str: &str,
    weather_label: &str,
) -> String {
    let active = inv
        .active_item()
        .map(|s| format!("{} x{}", s.item.def().name, s.count))
        .unwrap_or_else(|| "Empty Hand".to_string());
    format!(
        "HP {:>3.0} | Food {:>3.0} | Stam {:>3.0} | O2 {:>3.0} | {:.0}C | {} | {} | {} | {} | Hand: {}",
        stats.health,
        stats.hunger,
        stats.stamina,
        stats.oxygen,
        stats.ambient_temp_c,
        compass_heading(yaw),
        biome_name,
        clock_str,
        weather_label,
        active,
    )
}

pub fn hotbar_labels(inv: &Inventory) -> Vec<String> {
    (0..HOTBAR_SIZE)
        .map(|i| match &inv.slots[i] {
            Some(s) => format!("[{}] {} ({})", i + 1, s.item.def().name, s.count),
            None => format!("[{}] -", i + 1),
        })
        .collect()
}

#[cfg(feature = "desktop")]
pub mod desktop_ui {
    use bevy::prelude::*;

    use crate::game::WildreachSession;
    use crate::ui::inventory::{hotbar_labels, hud_summary_line};

    #[derive(Component)]
    pub struct HudRoot;

    #[derive(Component)]
    pub struct HudTopText;

    #[derive(Component)]
    pub struct HudHotbarText;

    #[derive(Component)]
    pub struct HudNoticeText;

    pub fn spawn_hud(mut commands: Commands) {
        let root = commands
            .spawn((
                HudRoot,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::all(Val::Px(14.0)),
                    ..default()
                },
            ))
            .id();

        let top = commands
            .spawn((
                HudTopText,
                Text::new(""),
                TextFont { font_size: FontSize::Px(14.0), ..default() },
                TextColor(Color::srgb(0.95, 0.96, 0.92)),
                BackgroundColor(Color::srgba(0.05, 0.08, 0.10, 0.55)),
            ))
            .id();

        let mid = commands
            .spawn((
                Node {
                    align_self: AlignSelf::Center,
                    ..default()
                },
                Text::new("+"),
                TextFont { font_size: FontSize::Px(22.0), ..default() },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            ))
            .id();

        let bottom = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            })
            .id();

        let notice = commands
            .spawn((
                HudNoticeText,
                Text::new(""),
                TextFont { font_size: FontSize::Px(15.0), ..default() },
                TextColor(Color::srgb(0.98, 0.90, 0.52)),
            ))
            .id();

        let hotbar = commands
            .spawn((
                HudHotbarText,
                Text::new(""),
                TextFont { font_size: FontSize::Px(13.0), ..default() },
                TextColor(Color::WHITE),
                BackgroundColor(Color::srgba(0.05, 0.08, 0.10, 0.62)),
            ))
            .id();

        commands.entity(bottom).add_children(&[notice, hotbar]);
        commands.entity(root).add_children(&[top, mid, bottom]);
    }

    pub fn update_hud(
        session: Res<WildreachSession>,
        mut q_top: Query<&mut Text, (With<HudTopText>, Without<HudHotbarText>, Without<HudNoticeText>)>,
        mut q_bar: Query<&mut Text, (With<HudHotbarText>, Without<HudTopText>, Without<HudNoticeText>)>,
        mut q_notice: Query<&mut Text, (With<HudNoticeText>, Without<HudTopText>, Without<HudHotbarText>)>,
    ) {
        let biome = session
            .chunks
            .query_biome(session.player.position[0], session.player.position[2])
            .display_name();
        let line = hud_summary_line(
            &session.survival,
            &session.inventory,
            session.camera.yaw,
            biome,
            &session.clock.formatted_clock(),
            session.weather.current.label(),
        );
        for mut t in &mut q_top {
            t.0 = format!(
                "{} | Mode: {} | Pos ({:.0}, {:.0}, {:.0}) | Landmarks: {} | Chunks: {}",
                line,
                session.game_mode.label(),
                session.player.position[0],
                session.player.position[1],
                session.player.position[2],
                session.discovered_landmarks.len(),
                session.chunks.loaded_count(),
            );
        }
        let bar = hotbar_labels(&session.inventory).join("  ");
        for mut t in &mut q_bar {
            t.0 = format!("{}  |  [Tab] Inv  [C] Craft  [R] Rotate  [V] 1st/3rd  [F] Eat  [E] Interact  [Esc] Pause", bar);
        }
        for mut t in &mut q_notice {
            t.0 = session.status_message.clone();
        }
    }

    pub fn despawn_hud(mut commands: Commands, q: Query<Entity, With<HudRoot>>) {
        for e in &q {
            commands.entity(e).despawn();
        }
    }
}
