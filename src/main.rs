//! Wildreach — Realistic Open-World Survival Sandbox Game.

fn run_headless_smoke() {
    use wildreach::game::WildreachSession;
    use wildreach::graphics::weather::WeatherKind;
    use wildreach::player::controller::MovementInput;
    use wildreach::save::world_save::GameMode;
    use wildreach::ui::inventory::hud_summary_line;

    let mut session = WildreachSession::from_disk_settings();
    session.create_new_world("SmokeTest".to_string(), 42_026, GameMode::Survival);
    session.weather.set_weather(WeatherKind::Thunderstorm);

    let input = MovementInput {
        forward: 1.0,
        right: 0.0,
        jump: false,
        sprint: true,
        crouch: false,
    };
    for _ in 0..120 {
        session.step_simulation(0.05, &input);
    }
    let biome = session
        .chunks
        .query_biome(session.player.position[0], session.player.position[2]);
    let line = hud_summary_line(
        &session.survival,
        &session.inventory,
        session.camera.yaw,
        biome.display_name(),
        &session.clock.formatted_clock(),
        session.weather.current.label(),
    );
    println!("[Wildreach headless smoke OK]");
    println!("  {}", line);
    println!(
        "  pos=({:.2}, {:.2}, {:.2}) chunks={} creatures={} buildings={} landmarks_discovered={}",
        session.player.position[0],
        session.player.position[1],
        session.player.position[2],
        session.chunks.loaded_count(),
        session.creatures.creatures.len(),
        session.building.placed.len(),
        session.discovered_landmarks.len()
    );
}

#[cfg(feature = "desktop")]
fn main() {
    if std::env::args().any(|a| a == "--headless-smoke") {
        run_headless_smoke();
        return;
    }

    use bevy::prelude::*;
    use bevy::window::{Window, WindowPlugin};
    use wildreach::game::desktop::WildreachPlugin;
    use wildreach::save::settings_save::{default_settings_path, load_settings};

    let settings = load_settings(&default_settings_path());
    let [w, h] = settings.graphics.resolution;

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Wildreach — Open-World Survival Sandbox".into(),
                resolution: bevy::window::WindowResolution::new(w, h),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(WildreachPlugin)
        .run();
}

#[cfg(not(feature = "desktop"))]
fn main() {
    run_headless_smoke();
}
