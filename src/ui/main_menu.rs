//! Main menu state, world creation/loading choices, and animated 3D background camera controller.

use crate::save::world_save::{GameMode, WorldSummary};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MainMenuPanel {
    Root,
    CreateWorld,
    LoadWorld,
    About,
}

#[derive(Clone, Debug)]
pub struct MainMenuState {
    pub active_panel: MainMenuPanel,
    pub new_world_name: String,
    pub new_world_seed: u64,
    pub new_world_mode: GameMode,
    pub saved_worlds: Vec<WorldSummary>,
    pub bg_camera_angle: f32,
}

impl Default for MainMenuState {
    fn default() -> Self {
        Self {
            active_panel: MainMenuPanel::Root,
            new_world_name: "New Frontier".to_string(),
            new_world_seed: 2026_1220,
            new_world_mode: GameMode::Survival,
            saved_worlds: Vec::new(),
            bg_camera_angle: 0.0,
        }
    }
}

impl MainMenuState {
    /// Orbits the animated main menu camera smoothly above the live 3D wilderness.
    pub fn tick_background_camera(&mut self, dt: f32) -> ([f32; 3], [f32; 3]) {
        self.bg_camera_angle = (self.bg_camera_angle + dt * 0.085) % std::f32::consts::TAU;
        let radius = 48.0;
        let cam_pos = [
            self.bg_camera_angle.cos() * radius,
            26.0 + (self.bg_camera_angle * 2.0).sin() * 3.5,
            self.bg_camera_angle.sin() * radius,
        ];
        let look_at = [0.0, 9.0, 0.0];
        (cam_pos, look_at)
    }

    pub fn cycle_game_mode(&mut self) {
        let idx = GameMode::ALL
            .iter()
            .position(|&m| m == self.new_world_mode)
            .unwrap_or(0);
        self.new_world_mode = GameMode::ALL[(idx + 1) % GameMode::ALL.len()];
    }

    pub fn randomize_seed(&mut self, entropy: u64) {
        self.new_world_seed = crate::world::biomes::hash_u64(self.new_world_seed ^ entropy);
    }
}

#[cfg(feature = "desktop")]
pub mod desktop_ui {
    use bevy::app::AppExit;
    use bevy::picking::hover::Hovered;
    use bevy::prelude::*;
    use bevy::ui::Pressed;
    use bevy::ui_widgets::{Activate, Button};

    use crate::game::{AppScreen, SettingsTab, WildreachSession};
    use crate::save::world_save::{list_worlds, worlds_dir};
    use crate::ui::main_menu::MainMenuPanel;

    #[derive(Component)]
    pub struct MainMenuRoot;

    pub fn spawn_main_menu(
        mut commands: Commands,
        mut session: ResMut<WildreachSession>,
    ) {
        session.menu.saved_worlds = list_worlds(&worlds_dir());
        let panel = session.menu.active_panel;
        let bg = Color::srgba(0.06, 0.09, 0.11, 0.72);
        let accent = Color::srgb(0.24, 0.56, 0.36);

        let root = commands
            .spawn((
                MainMenuRoot,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::FlexStart,
                    padding: UiRect::left(Val::Px(72.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                },
            ))
            .id();

        let title = commands
            .spawn((
                Text::new("WILDREACH"),
                TextFont {
                    font_size: FontSize::Px(64.0),
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.96, 0.92)),
            ))
            .id();
        let subtitle = commands
            .spawn((
                Text::new("Open-World Realistic Survival Sandbox"),
                TextFont {
                    font_size: FontSize::Px(20.0),
                    ..default()
                },
                TextColor(Color::srgb(0.78, 0.85, 0.76)),
            ))
            .id();
        commands.entity(root).add_children(&[title, subtitle]);

        let card = commands
            .spawn((
                Node {
                    width: Val::Px(360.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(22.0)),
                    row_gap: Val::Px(10.0),
                    ..default()
                },
                BackgroundColor(bg),
            ))
            .id();
        commands.entity(root).add_child(card);

        match panel {
            MainMenuPanel::Root => {
                spawn_btn(&mut commands, card, "Play", accent, |_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                    s.start_or_resume_world();
                    next.set(AppScreen::Playing);
                });
                spawn_btn(&mut commands, card, "Create World", Color::srgba(0.16, 0.24, 0.26, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.active_panel = MainMenuPanel::CreateWorld;
                    cmds.insert_resource(RebuildMenuFlag);
                });
                spawn_btn(&mut commands, card, "Load World", Color::srgba(0.16, 0.24, 0.26, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.saved_worlds = list_worlds(&worlds_dir());
                    s.menu.active_panel = MainMenuPanel::LoadWorld;
                    cmds.insert_resource(RebuildMenuFlag);
                });
                spawn_btn(&mut commands, card, "Settings", Color::srgba(0.16, 0.24, 0.26, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                    s.settings_tab = SettingsTab::Graphics;
                    next.set(AppScreen::Settings);
                });
                spawn_btn(&mut commands, card, "Graphics Settings", Color::srgba(0.16, 0.24, 0.26, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                    s.settings_tab = SettingsTab::Graphics;
                    next.set(AppScreen::Settings);
                });
                spawn_btn(&mut commands, card, "About", Color::srgba(0.16, 0.24, 0.26, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.active_panel = MainMenuPanel::About;
                    cmds.insert_resource(RebuildMenuFlag);
                });
                spawn_btn(&mut commands, card, "Exit", Color::srgba(0.42, 0.14, 0.14, 0.92), |_: On<Activate>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                });
            }
            MainMenuPanel::CreateWorld => {
                let info = commands
                    .spawn((
                        Text::new(format!(
                            "World: {}\nSeed: {}\nMode: {} ({})",
                            session.menu.new_world_name,
                            session.menu.new_world_seed,
                            session.menu.new_world_mode.label(),
                            session.menu.new_world_mode.description(),
                        )),
                        TextFont {
                            font_size: FontSize::Px(15.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ))
                    .id();
                commands.entity(card).add_child(info);
                spawn_btn(&mut commands, card, "Cycle Game Mode", Color::srgba(0.18, 0.28, 0.30, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.cycle_game_mode();
                    cmds.insert_resource(RebuildMenuFlag);
                });
                spawn_btn(&mut commands, card, "Randomize Seed", Color::srgba(0.18, 0.28, 0.30, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    let seed_base = s.played_seconds.to_bits();
                    s.menu.randomize_seed(0x9E37_79B9_u64.wrapping_add(seed_base));
                    cmds.insert_resource(RebuildMenuFlag);
                });
                spawn_btn(&mut commands, card, "Launch New World", accent, |_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                    let name = s.menu.new_world_name.clone();
                    let seed = s.menu.new_world_seed;
                    let mode = s.menu.new_world_mode;
                    s.create_new_world(name, seed, mode);
                    next.set(AppScreen::Playing);
                });
                spawn_btn(&mut commands, card, "Back", Color::srgba(0.24, 0.24, 0.28, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.active_panel = MainMenuPanel::Root;
                    cmds.insert_resource(RebuildMenuFlag);
                });
            }
            MainMenuPanel::LoadWorld => {
                if session.menu.saved_worlds.is_empty() {
                    let empty = commands
                        .spawn((
                            Text::new("No saved worlds found yet.\nCreate a world and save from Pause menu."),
                            TextFont { font_size: FontSize::Px(15.0), ..default() },
                            TextColor(Color::srgb(0.82, 0.84, 0.80)),
                        ))
                        .id();
                    commands.entity(card).add_child(empty);
                } else {
                    for summary in session.menu.saved_worlds.clone() {
                        let path = summary.path.clone();
                        let label = format!("{} [{}]", summary.world_name, summary.game_mode.label());
                        let b = commands
                            .spawn((
                                Button,
                                Hovered::default(),
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(40.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(accent),
                                children![(
                                    Text::new(label),
                                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                                    TextColor(Color::WHITE),
                                )],
                            ))
                            .observe(move |_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                                if s.load_world_from_path(&path).is_ok() {
                                    next.set(AppScreen::Playing);
                                }
                            })
                            .id();
                        commands.entity(card).add_child(b);
                    }
                }
                spawn_btn(&mut commands, card, "Back", Color::srgba(0.24, 0.24, 0.28, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.active_panel = MainMenuPanel::Root;
                    cmds.insert_resource(RebuildMenuFlag);
                });
            }
            MainMenuPanel::About => {
                let about = commands
                    .spawn((
                        Text::new("Wildreach — Built in Rust, Bevy 0.20 & WGSL.\n\nSmooth multi-biome terrain, 3D caves, Gerstner water, atmospheric scattering, dynamic weather, survival crafting, building, farming, wildlife AI, and persistent worlds."),
                        TextFont { font_size: FontSize::Px(15.0), ..default() },
                        TextColor(Color::WHITE),
                    ))
                    .id();
                commands.entity(card).add_child(about);
                spawn_btn(&mut commands, card, "Back", Color::srgba(0.24, 0.24, 0.28, 0.92), |_: On<Activate>, mut s: ResMut<WildreachSession>, mut cmds: Commands| {
                    s.menu.active_panel = MainMenuPanel::Root;
                    cmds.insert_resource(RebuildMenuFlag);
                });
            }
        }
    }

    #[derive(Resource)]
    pub struct RebuildMenuFlag;

    pub fn despawn_main_menu(mut commands: Commands, q: Query<Entity, With<MainMenuRoot>>) {
        for e in &q {
            commands.entity(e).despawn();
        }
    }

    pub fn rebuild_menu_if_flagged(
        mut commands: Commands,
        flag: Option<Res<RebuildMenuFlag>>,
        q: Query<Entity, With<MainMenuRoot>>,
        session: ResMut<WildreachSession>,
    ) {
        if flag.is_some() {
            commands.remove_resource::<RebuildMenuFlag>();
            for e in &q {
                commands.entity(e).despawn();
            }
            spawn_main_menu(commands, session);
        }
    }

    pub fn style_hovered_buttons(
        mut q: Query<(&Hovered, Has<Pressed>, &mut BackgroundColor), With<Button>>,
    ) {
        for (hovered, pressed, mut bg) in &mut q {
            let mut c = bg.0.to_srgba();
            if pressed {
                c.alpha = 1.0;
            } else if hovered.get() {
                c.alpha = 0.98;
            } else {
                c.alpha = 0.84;
            }
            bg.0 = Color::Srgba(c);
        }
    }

    fn spawn_btn<M>(
        commands: &mut Commands,
        parent: Entity,
        label: &str,
        color: Color,
        handler: impl bevy::ecs::observer::IntoEntityObserver<M>,
    ) {
        let e = commands
            .spawn((
                Button,
                Hovered::default(),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(42.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(color),
                children![(
                    Text::new(label.to_string()),
                    TextFont {
                        font_size: FontSize::Px(17.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            ))
            .observe(handler)
            .id();
        commands.entity(parent).add_child(e);
    }
}
