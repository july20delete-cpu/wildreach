//! Wildreach library root exporting all simulation, graphics, gameplay, UI, audio, and save modules.

pub mod audio;
pub mod game;
pub mod gameplay;
pub mod graphics;
pub mod player;
pub mod save;
pub mod ui;
pub mod world;

#[cfg(all(feature = "desktop", target_os = "android"))]
#[bevy::prelude::bevy_main]
fn main() {
    use bevy::prelude::*;
    use bevy::window::{Window, WindowPlugin};
    use crate::game::desktop::WildreachPlugin;
    use crate::save::settings_save::{default_settings_path, load_settings};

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
