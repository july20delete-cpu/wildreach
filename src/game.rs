//! Core game session orchestrator and Bevy 0.20 desktop runtime plugin.

use std::collections::HashSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::gameplay::building::{BuildingPiece, BuildingSystem};
use crate::gameplay::creatures::CreatureManager;
use crate::gameplay::farming::FarmingSystem;
use crate::gameplay::mining::{attempt_fish, chop_tree, excavate_terrain, mine_rock};
use crate::graphics::atmosphere::DayNightState;
use crate::graphics::lighting::LightingFrame;
use crate::graphics::weather::WeatherState;
use crate::player::camera::CameraRig;
use crate::player::controller::{MovementInput, PlayerController};
use crate::player::inventory::Inventory;
use crate::player::survival::SurvivalStats;
use crate::save::settings_save::{default_settings_path, load_settings, GameSettings};
use crate::save::world_save::{
    load_world, save_world, worlds_dir, GameMode, SavedPlayer, WorldSaveData, WORLD_SAVE_VERSION,
};
use crate::ui::main_menu::MainMenuState;
use crate::world::chunks::{ChunkCoord, ChunkManager, ViewCone};
use crate::world::terrain::TerrainLod;

#[cfg_attr(feature = "desktop", derive(bevy::prelude::States))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum AppScreen {
    #[default]
    MainMenu,
    Playing,
    Crafting,
    Settings,
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Graphics,
    Lighting,
    Performance,
    Audio,
    Controls,
}

/// Unified authoritative game session state shared by both desktop Bevy runtime and headless simulation.
#[cfg_attr(feature = "desktop", derive(bevy::prelude::Resource))]
pub struct WildreachSession {
    pub world_name: String,
    pub seed: u64,
    pub game_mode: GameMode,
    pub played_seconds: f64,
    pub settings: GameSettings,
    pub settings_dirty: bool,
    pub settings_tab: SettingsTab,
    pub return_screen: AppScreen,
    pub menu: MainMenuState,

    pub chunks: ChunkManager,
    pub clock: DayNightState,
    pub weather: WeatherState,
    pub player: PlayerController,
    pub camera: CameraRig,
    pub survival: SurvivalStats,
    pub inventory: Inventory,
    pub building: BuildingSystem,
    pub farming: FarmingSystem,
    pub creatures: CreatureManager,

    pub harvested_node_ids: HashSet<u64>,
    pub discovered_landmarks: HashSet<u64>,
    pub status_message: String,
    pub status_timer: f32,
    pub world_started: bool,
}

impl WildreachSession {
    pub fn new(settings: GameSettings) -> Self {
        let seed = 2026_1220;
        let workers = if settings.performance.multithreading {
            settings.performance.worker_threads
        } else {
            1
        };
        let mut chunks = ChunkManager::new(seed, workers);
        // Synchronously prepare spawn chunks so the 3D menu & initial ground collision are immediately valid.
        for dz in -1..=1 {
            for dx in -1..=1 {
                chunks.ensure_chunk_sync(ChunkCoord { x: dx, z: dz }, TerrainLod::Lod0);
            }
        }
        let mut player = PlayerController::default();
        player.spawn_on_ground(0.0, 0.0, &chunks);
        let mut creatures = CreatureManager::new(seed);
        creatures.spawn_initial_near(player.position, &chunks);

        Self {
            world_name: "New Frontier".to_string(),
            seed,
            game_mode: GameMode::Survival,
            played_seconds: 0.0,
            settings,
            settings_dirty: false,
            settings_tab: SettingsTab::Graphics,
            return_screen: AppScreen::MainMenu,
            menu: MainMenuState::default(),
            chunks,
            clock: DayNightState::default(),
            weather: WeatherState::default(),
            player,
            camera: CameraRig::default(),
            survival: SurvivalStats::default(),
            inventory: Inventory::new_starter(),
            building: BuildingSystem::new(),
            farming: FarmingSystem::new(),
            creatures,
            harvested_node_ids: HashSet::new(),
            discovered_landmarks: HashSet::new(),
            status_message: "Welcome to Wildreach!".to_string(),
            status_timer: 5.0,
            world_started: false,
        }
    }

    pub fn from_disk_settings() -> Self {
        Self::new(load_settings(&default_settings_path()))
    }

    pub fn start_or_resume_world(&mut self) {
        self.world_started = true;
        self.set_notice(format!("Exploring {} ({})", self.world_name, self.game_mode.label()));
    }

    pub fn create_new_world(&mut self, name: String, seed: u64, mode: GameMode) {
        let workers = if self.settings.performance.multithreading {
            self.settings.performance.worker_threads
        } else {
            1
        };
        self.world_name = name;
        self.seed = seed;
        self.game_mode = mode;
        self.played_seconds = 0.0;
        self.chunks = ChunkManager::new(seed, workers);
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.chunks.ensure_chunk_sync(ChunkCoord { x: dx, z: dz }, TerrainLod::Lod0);
            }
        }
        self.clock = DayNightState::default();
        self.weather = WeatherState::default();
        self.player = PlayerController::default();
        self.player.spawn_on_ground(0.0, 0.0, &self.chunks);
        self.camera = CameraRig::default();
        self.survival = SurvivalStats::default();
        self.inventory = Inventory::new_starter();
        self.building = BuildingSystem::new();
        self.farming = FarmingSystem::new();
        self.creatures = CreatureManager::new(seed);
        self.creatures.spawn_initial_near(self.player.position, &self.chunks);
        self.harvested_node_ids.clear();
        self.discovered_landmarks.clear();
        self.world_started = true;
        self.set_notice(format!("Created world '{}' (seed {})", self.world_name, self.seed));
    }

    pub fn to_save_data(&self) -> WorldSaveData {
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        WorldSaveData {
            version: WORLD_SAVE_VERSION,
            world_name: self.world_name.clone(),
            seed: self.seed,
            game_mode: self.game_mode,
            played_seconds: self.played_seconds,
            saved_epoch_secs: epoch,
            time_of_day: self.clock.clone(),
            weather: self.weather.clone(),
            player: SavedPlayer {
                position: self.player.position,
                yaw: self.camera.yaw,
                pitch: self.camera.pitch,
                survival: self.survival.clone(),
                inventory: self.inventory.clone(),
            },
            terrain_edits: self.chunks.all_edits(),
            harvested_node_ids: self.harvested_node_ids.clone(),
            buildings: self.building.placed.clone(),
            farm_plots: self.farming.plots.clone(),
            discovered_landmarks: self.discovered_landmarks.clone(),
            creatures: self.creatures.creatures.clone(),
        }
    }

    pub fn save_current_world(&mut self, dir: &Path) -> std::io::Result<std::path::PathBuf> {
        let path = save_world(dir, &self.to_save_data())?;
        self.set_notice(format!("Saved world '{}'", self.world_name));
        Ok(path)
    }

    pub fn load_world_from_path(&mut self, path: &Path) -> std::io::Result<()> {
        let data = load_world(path)?;
        let workers = if self.settings.performance.multithreading {
            self.settings.performance.worker_threads
        } else {
            1
        };
        self.world_name = data.world_name;
        self.seed = data.seed;
        self.game_mode = data.game_mode;
        self.played_seconds = data.played_seconds;
        self.chunks = ChunkManager::new(self.seed, workers);
        self.chunks.load_edits(&data.terrain_edits);
        let pc = ChunkCoord::from_world(data.player.position[0], data.player.position[2]);
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.chunks.ensure_chunk_sync(
                    ChunkCoord { x: pc.x + dx, z: pc.z + dz },
                    TerrainLod::Lod0,
                );
            }
        }
        self.clock = data.time_of_day;
        self.weather = data.weather;
        self.player.position = data.player.position;
        self.camera.yaw = data.player.yaw;
        self.camera.pitch = data.player.pitch;
        self.survival = data.player.survival;
        self.inventory = data.player.inventory;
        self.harvested_node_ids = data.harvested_node_ids;
        self.building.load(data.buildings);
        self.farming.load(data.farm_plots);
        self.discovered_landmarks = data.discovered_landmarks;
        self.creatures.load(data.creatures);
        self.world_started = true;
        self.set_notice(format!("Loaded world '{}'", self.world_name));
        Ok(())
    }

    pub fn set_notice(&mut self, msg: String) {
        self.status_message = msg;
        self.status_timer = 4.0;
    }

    /// Computes instantaneous lighting parameters from clock, weather, and settings.
    pub fn current_lighting(&self) -> LightingFrame {
        LightingFrame::compute(
            &self.clock,
            &self.weather,
            &self.settings.lighting,
            self.settings.graphics.view_distance,
            self.settings.graphics.volumetric_lighting,
        )
    }

    /// Advances all authoritative game systems by `dt` seconds.
    /// Returns `(newly_ready_chunks, evicted_chunks, footstep_event, thunder_event)`.
    pub fn step_simulation(
        &mut self,
        dt: f32,
        input: &MovementInput,
    ) -> (Vec<ChunkCoord>, Vec<ChunkCoord>, bool, bool) {
        let dt = dt.clamp(0.0, 0.1);
        self.played_seconds += dt as f64;
        if self.status_timer > 0.0 {
            self.status_timer = (self.status_timer - dt).max(0.0);
            if self.status_timer == 0.0 {
                self.status_message.clear();
            }
        }

        // Day/night clock & biome-aware weather evolution.
        self.clock.tick(dt);
        let biome = self.chunks.query_biome(self.player.position[0], self.player.position[2]);
        self.weather.tick(dt, biome);
        let atm = self.clock.evaluate(self.settings.lighting.aurora_enabled);

        // Player locomotion, buoyancy, climbing, and collisions.
        let fwd_xz = self.camera.forward_xz();
        let right_xz = self.camera.right_xz();
        let armor_mit = self.inventory.armor_mitigation();
        let footstep = self.player.step(
            dt,
            input,
            fwd_xz,
            right_xz,
            self.game_mode,
            self.weather.profile.wind_strength,
            self.settings.graphics.wave_quality_scale(),
            self.played_seconds as f32,
            &self.chunks,
            &self.building.placed,
            &mut self.survival,
            armor_mit,
        );

        let speed = (self.player.velocity[0].powi(2) + self.player.velocity[2].powi(2)).sqrt();
        self.camera.compute_camera_position(
            self.player.eye_position(),
            speed,
            self.player.is_grounded,
            dt,
            &self.chunks,
        );

        // Survival vitals & ambient temperature calculation.
        let ambient_temp_c = 16.0
            + biome.temperature_offset_c()
            + self.clock.temperature_offset_c()
            + self.weather.temperature_offset_c()
            - (self.player.position[1].max(0.0) * 0.09);
        let near_fire = self.building.near_warmth(self.player.position);
        let shelter = self.building.has_overhead_shelter(self.player.position);
        self.survival.tick(
            dt,
            self.game_mode,
            self.player.is_sprinting,
            self.player.is_submerged,
            speed > 0.25,
            ambient_temp_c,
            near_fire,
            shelter,
        );

        // Farming growth tied to daylight & rain.
        self.farming
            .tick(dt, self.weather.waters_crops(), atm.sun_intensity);

        // Wildlife, farm animals, hostile night creatures, NPCs.
        let incoming = self.creatures.tick(
            dt,
            self.player.position,
            atm.is_night,
            self.game_mode,
            &self.chunks,
        );
        if incoming > 0.0 {
            self.survival.apply_damage(incoming, armor_mit, "Hostile Creature");
            self.inventory.wear_armor(incoming);
            self.set_notice(format!("Attacked! -{:.0} HP", incoming * (1.0 - armor_mit)));
        }

        // Stream chunks smoothly around camera view cone.
        let dist = self
            .settings
            .performance
            .chunk_loading_distance
            .min(self.settings.graphics.render_distance_chunks)
            .clamp(2, 16);
        let view = ViewCone {
            position: self.camera.world_pos,
            forward_xz: [self.camera.forward[0], self.camera.forward[2]],
            cos_half_fov: 0.25,
            max_distance: self.settings.graphics.view_distance,
        };
        let (ready, evicted) = self.chunks.update(
            view,
            dist,
            self.settings.performance.memory_budget.max_cached_chunks(),
            4,
        );

        // Discover nearby named landmarks. Collect first: the loaded-chunk
        // iterator borrows self, so mutation waits until the walk is done.
        let mut newly_found: Vec<(u64, String)> = Vec::new();
        for (_, chunk) in self.chunks.loaded_chunks() {
            for lm in &chunk.props.landmarks {
                if !self.discovered_landmarks.contains(&lm.id) {
                    let dx = lm.position[0] - self.player.position[0];
                    let dz = lm.position[2] - self.player.position[2];
                    if dx * dx + dz * dz <= lm.discovery_radius * lm.discovery_radius {
                        newly_found.push((lm.id, lm.name.clone()));
                    }
                }
            }
        }
        for (lm_id, lm_name) in newly_found {
            self.discovered_landmarks.insert(lm_id);
            self.survival.add_xp(50);
            self.set_notice(format!("Discovered: {} (+50 XP)", lm_name));
        }

        (ready, evicted, footstep, self.weather.thunder_triggered_this_tick)
    }

    /// Context-sensitive primary action: attack creature, place building, chop tree, mine rock, fish, or dig cave.
    pub fn perform_primary_action(&mut self) -> &'static str {
        let creative = matches!(self.game_mode, GameMode::Creative);
        let eye = self.player.eye_position();
        let fwd = self.camera.forward;
        let reach_pt = [eye[0] + fwd[0] * 3.8, eye[1] + fwd[1] * 3.8, eye[2] + fwd[2] * 3.8];

        // 1. Place active building piece if held.
        if let Some(stack) = self.inventory.active_item().copied() {
            if let Some(piece) = BuildingPiece::from_item(stack.item) {
                let ground = self.chunks.query_height(reach_pt[0], reach_pt[2]);
                let place_pos = [reach_pt[0], ground, reach_pt[2]];
                return match self.building.place(piece, place_pos, &mut self.inventory, creative) {
                    Ok(_) => {
                        if piece == BuildingPiece::FarmPlot {
                            self.farming.add_plot(place_pos);
                        }
                        self.set_notice(format!("Placed {}", stack.item.def().name));
                        "build"
                    }
                    Err(e) => {
                        self.set_notice(e.to_string());
                        "ui"
                    }
                };
            }
        }

        // 2. Attack nearby creature within reach.
        let dmg = self
            .inventory
            .active_item()
            .map(|s| s.item.def().damage)
            .unwrap_or(5.0);
        if let Some((kind, killed, drops)) =
            self.creatures.attack_nearest(reach_pt, 4.2, dmg, &mut self.inventory)
        {
            if killed {
                self.survival.add_xp(25);
                let summary: Vec<String> = drops
                    .iter()
                    .map(|(it, c)| format!("{} x{}", it.def().name, c))
                    .collect();
                self.set_notice(format!("Hunted {} — got {}", kind.display_name(), summary.join(", ")));
            } else {
                self.set_notice(format!("Hit {} for {:.0} dmg", kind.display_name(), dmg));
            }
            return "attack";
        }

        // 3. Chop nearest tree trunk in loaded chunks.
        let mut nearest_tree = None;
        let mut best_tree_d2 = 16.0_f32;
        for (_, chunk) in self.chunks.loaded_chunks() {
            for tree in &chunk.props.trees {
                if self.harvested_node_ids.contains(&tree.id) {
                    continue;
                }
                let dx = tree.position[0] - reach_pt[0];
                let dz = tree.position[2] - reach_pt[2];
                let d2 = dx * dx + dz * dz;
                if d2 < best_tree_d2 {
                    best_tree_d2 = d2;
                    nearest_tree = Some(*tree);
                }
            }
        }
        if let Some(tree) = nearest_tree {
            let outcome = chop_tree(&tree, &mut self.inventory, creative);
            self.harvested_node_ids.insert(tree.id);
            self.survival.add_xp(outcome.xp_gained);
            self.set_notice("Chopped Timber Log!".to_string());
            return "chop";
        }

        // 4. Mine nearest rock/ore deposit.
        let mut nearest_rock = None;
        let mut best_rock_d2 = 14.0_f32;
        for (_, chunk) in self.chunks.loaded_chunks() {
            for rock in &chunk.props.rocks {
                if self.harvested_node_ids.contains(&rock.id) {
                    continue;
                }
                let dx = rock.position[0] - reach_pt[0];
                let dz = rock.position[2] - reach_pt[2];
                let d2 = dx * dx + dz * dz;
                if d2 < best_rock_d2 {
                    best_rock_d2 = d2;
                    nearest_rock = Some(*rock);
                }
            }
        }
        if let Some(rock) = nearest_rock {
            let outcome = mine_rock(&rock, &mut self.inventory, creative);
            self.harvested_node_ids.insert(rock.id);
            self.survival.add_xp(outcome.xp_gained);
            self.set_notice(format!("Mined {:?} deposit!", rock.ore));
            return "mine";
        }

        // 5. Fishing if aiming over water.
        let ground = self.chunks.query_height(reach_pt[0], reach_pt[2]);
        if ground < self.chunks.generator.sea_level - 0.1 {
            if let Ok(loot) = attempt_fish(
                self.played_seconds.to_bits() ^ self.seed,
                &mut self.inventory,
                true,
                creative,
            ) {
                self.set_notice(format!("Caught {}!", loot[0].0.def().name));
                return "splash";
            }
        }

        // 6. Excavate smooth underground cave/terrain sphere.
        let dig_pos = [reach_pt[0], ground, reach_pt[2]];
        let outcome = excavate_terrain(dig_pos, 2.2, &mut self.inventory, creative);
        if let Some(edit) = outcome.terrain_edit {
            self.chunks.apply_edit(edit);
        }
        self.set_notice("Excavated terrain & gathered stone.".to_string());
        "mine"
    }

    pub fn save_default_world(&mut self) {
        let _ = self.save_current_world(&worlds_dir());
    }
}

#[cfg(feature = "desktop")]
pub mod desktop {
    use std::collections::HashMap;

    use bevy::anti_alias::fxaa::Fxaa;
    use bevy::audio::{AudioPlayer, AudioSource, PlaybackSettings, Volume};
    use bevy::core_pipeline::tonemapping::Tonemapping;
    use bevy::input::mouse::MouseMotion;
    use bevy::light::{CascadeShadowConfigBuilder, DirectionalLight, GlobalAmbientLight, PointLight};
    use bevy::pbr::{DistanceFog, FogFalloff, StandardMaterial};
    use bevy::post_process::{bloom::Bloom, dof::DepthOfField, motion_blur::MotionBlur};
    use bevy::prelude::*;
    use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowMode, WindowResolution};

    use crate::audio::sound::{synthesize_wav, SoundEffect};
    use crate::game::{AppScreen, WildreachSession};
    use crate::gameplay::building::BuildingPiece;
    use crate::graphics::shaders::build_bevy_mesh;
    use crate::graphics::shadows::ShadowConfig;
    use crate::graphics::water::build_chunk_water_mesh;
    use crate::player::controller::MovementInput;
    use crate::save::settings_save::WindowDisplayMode;
    use crate::ui::crafting_menu::desktop_ui as craft_ui;
    use crate::ui::inventory::desktop_ui as hud_ui;
    use crate::ui::main_menu::desktop_ui as menu_ui;
    use crate::ui::settings::desktop_ui as settings_ui;
    use crate::world::chunks::ChunkCoord;
    use crate::world::terrain::CHUNK_SIZE;

    #[derive(Component)]
    pub struct MainCamera;

    #[derive(Component)]
    pub struct SunLight;

    #[derive(Component)]
    pub struct MoonLight;

    #[derive(Component)]
    pub struct ChunkEntity(pub ChunkCoord);

    #[derive(Component)]
    pub struct DynamicPropMarker;

    #[derive(Resource, Default)]
    pub struct SpawnedChunks(pub HashMap<ChunkCoord, Vec<Entity>>);

    #[derive(Resource)]
    pub struct ProceduralAudioBank {
        pub footstep: Handle<AudioSource>,
        pub chop: Handle<AudioSource>,
        pub mine: Handle<AudioSource>,
        pub build: Handle<AudioSource>,
        pub splash: Handle<AudioSource>,
        pub thunder: Handle<AudioSource>,
        pub music: Handle<AudioSource>,
    }

    #[derive(Component)]
    pub struct PauseRoot;

    pub struct WildreachPlugin;

    impl Plugin for WildreachPlugin {
        fn build(&self, app: &mut App) {
            let session = WildreachSession::from_disk_settings();
            app.insert_resource(session)
                .init_resource::<SpawnedChunks>()
                .init_state::<AppScreen>()
                .add_systems(Startup, setup_scene)
                .add_systems(OnEnter(AppScreen::MainMenu), menu_ui::spawn_main_menu)
                .add_systems(OnExit(AppScreen::MainMenu), menu_ui::despawn_main_menu)
                .add_systems(OnEnter(AppScreen::Settings), settings_ui::spawn_settings_ui)
                .add_systems(OnExit(AppScreen::Settings), settings_ui::despawn_settings_ui)
                .add_systems(OnEnter(AppScreen::Playing), hud_ui::spawn_hud)
                .add_systems(OnExit(AppScreen::Playing), hud_ui::despawn_hud)
                .add_systems(OnEnter(AppScreen::Crafting), craft_ui::spawn_crafting_ui)
                .add_systems(OnExit(AppScreen::Crafting), craft_ui::despawn_crafting_ui)
                .add_systems(OnEnter(AppScreen::Paused), spawn_pause_menu)
                .add_systems(OnExit(AppScreen::Paused), despawn_pause_menu)
                .add_systems(
                    Update,
                    (
                        menu_ui::style_hovered_buttons,
                        menu_ui::rebuild_menu_if_flagged.run_if(in_state(AppScreen::MainMenu)),
                        settings_ui::rebuild_settings_if_flagged.run_if(in_state(AppScreen::Settings)),
                        animate_menu_camera.run_if(in_state(AppScreen::MainMenu)),
                        apply_live_settings,
                        update_atmosphere_and_lights,
                        gameplay_loop.run_if(in_state(AppScreen::Playing)),
                        hud_ui::update_hud.run_if(in_state(AppScreen::Playing)),
                        handle_modal_escape.run_if(not(in_state(AppScreen::MainMenu))),
                    ),
                );
        }
    }

    fn setup_scene(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut audio_assets: ResMut<Assets<AudioSource>>,
        mut session: ResMut<WildreachSession>,
        mut spawned: ResMut<SpawnedChunks>,
    ) {
        let bank = ProceduralAudioBank {
            footstep: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::Footstep).into() }),
            chop: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::WoodChop).into() }),
            mine: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::StoneMine).into() }),
            build: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::BuildPlace).into() }),
            splash: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::WaterSplash).into() }),
            thunder: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::ThunderCrack).into() }),
            music: audio_assets.add(AudioSource { bytes: synthesize_wav(SoundEffect::AmbientMusic).into() }),
        };
        let music_vol = SoundEffect::AmbientMusic.effective_gain(&session.settings.audio);
        commands.spawn((
            AudioPlayer::new(bank.music.clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(music_vol)),
        ));
        commands.insert_resource(bank);

        let lighting = session.current_lighting();
        commands.insert_resource(GlobalAmbientLight {
            color: Color::linear_rgb(
                lighting.ambient_color[0],
                lighting.ambient_color[1],
                lighting.ambient_color[2],
            ),
            brightness: 260.0,
            affects_lightmapped_meshes: true,
        });

        let shadow_cfg = ShadowConfig::from_settings(&session.settings.graphics, &session.settings.lighting);
        commands.spawn((
            SunLight,
            DirectionalLight {
                color: Color::linear_rgb(lighting.sun_color[0], lighting.sun_color[1], lighting.sun_color[2]),
                illuminance: 24_000.0 * lighting.sun_intensity,
                shadow_maps_enabled: shadow_cfg.enabled,
                ..default()
            },
            CascadeShadowConfigBuilder {
                num_cascades: shadow_cfg.num_cascades,
                first_cascade_far_bound: shadow_cfg.first_cascade_far_bound,
                maximum_distance: shadow_cfg.max_distance,
                ..default()
            }
            .build(),
            Transform::from_xyz(40.0, 60.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));

        commands.spawn((
            MoonLight,
            DirectionalLight {
                color: Color::linear_rgb(0.62, 0.74, 1.0),
                illuminance: 2_800.0 * lighting.moon_intensity,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_xyz(-40.0, -30.0, -20.0).looking_at(Vec3::ZERO, Vec3::Y),
        ));

        commands.spawn((
            MainCamera,
            Camera3d::default(),
            Tonemapping::AcesFitted,
            Bloom::NATURAL,
            DistanceFog {
                color: Color::linear_rgb(lighting.fog_color[0], lighting.fog_color[1], lighting.fog_color[2]),
                falloff: FogFalloff::ExponentialSquared { density: lighting.fog_density },
                ..default()
            },
            Transform::from_xyz(48.0, 26.0, 0.0).looking_at(Vec3::new(0.0, 9.0, 0.0), Vec3::Y),
        ));

        // Upload initial spawn chunks so the live 3D menu background immediately displays rich terrain.
        let initial_coords: Vec<ChunkCoord> = session.chunks.loaded_chunks().map(|(&c, _)| c).collect();
        for coord in initial_coords {
            spawn_chunk_visuals(&mut commands, &mut meshes, &mut materials, &session, &mut spawned, coord);
        }
        session.settings_dirty = true;
    }

    fn animate_menu_camera(
        time: Res<Time>,
        mut session: ResMut<WildreachSession>,
        mut cam_q: Query<&mut Transform, With<MainCamera>>,
    ) {
        let dt = time.delta_secs();
        session.clock.tick(dt * 0.35);
        let (pos, target) = session.menu.tick_background_camera(dt);
        for mut tf in &mut cam_q {
            *tf = Transform::from_xyz(pos[0], pos[1], pos[2])
                .looking_at(Vec3::new(target[0], target[1], target[2]), Vec3::Y);
        }
    }

    fn apply_live_settings(
        mut commands: Commands,
        mut session: ResMut<WildreachSession>,
        mut win_q: Query<&mut Window, With<PrimaryWindow>>,
        cam_q: Query<Entity, With<MainCamera>>,
    ) {
        if !session.settings_dirty {
            return;
        }
        session.settings_dirty = false;

        for mut win in &mut win_q {
            let [w, h] = session.settings.graphics.resolution;
            win.resolution = WindowResolution::new(w, h);
            win.mode = match session.settings.graphics.display_mode {
                WindowDisplayMode::Windowed => WindowMode::Windowed,
                WindowDisplayMode::BorderlessFullscreen => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
                WindowDisplayMode::ExclusiveFullscreen => WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current),
            };
            win.present_mode = if session.settings.performance.vsync {
                bevy::window::PresentMode::AutoVsync
            } else {
                bevy::window::PresentMode::AutoNoVsync
            };
        }

        for entity in &cam_q {
            if session.settings.graphics.bloom {
                commands.entity(entity).insert(Bloom::NATURAL);
            } else {
                commands.entity(entity).remove::<Bloom>();
            }
            if session.settings.graphics.motion_blur {
                commands.entity(entity).insert(MotionBlur { shutter_angle: 0.45, samples: 2 });
            } else {
                commands.entity(entity).remove::<MotionBlur>();
            }
            if session.settings.graphics.depth_of_field {
                commands.entity(entity).insert(DepthOfField::default());
            } else {
                commands.entity(entity).remove::<DepthOfField>();
            }
            if !matches!(session.settings.graphics.anti_aliasing, crate::save::settings_save::AntiAliasingMode::Off) {
                commands.entity(entity).insert(Fxaa::default());
            } else {
                commands.entity(entity).remove::<Fxaa>();
            }
        }
    }

    fn update_atmosphere_and_lights(
        session: Res<WildreachSession>,
        mut ambient: ResMut<GlobalAmbientLight>,
        mut sun_q: Query<(&mut DirectionalLight, &mut Transform), (With<SunLight>, Without<MoonLight>)>,
        mut moon_q: Query<(&mut DirectionalLight, &mut Transform), (With<MoonLight>, Without<SunLight>)>,
        mut fog_q: Query<&mut DistanceFog, With<MainCamera>>,
        mut clear_col: ResMut<ClearColor>,
    ) {
        let l = session.current_lighting();
        clear_col.0 = Color::linear_rgb(l.horizon_color[0], l.horizon_color[1], l.horizon_color[2]);
        ambient.color = Color::linear_rgb(l.ambient_color[0], l.ambient_color[1], l.ambient_color[2]);
        ambient.brightness = 180.0 + l.sun_intensity * 260.0 + l.lightning_flash * 900.0;

        for (mut light, mut tf) in &mut sun_q {
            light.color = Color::linear_rgb(l.sun_color[0], l.sun_color[1], l.sun_color[2]);
            light.illuminance = (28_000.0 * l.sun_intensity).max(0.0);
            *tf = Transform::from_xyz(l.sun_dir[0] * 120.0, l.sun_dir[1] * 120.0, l.sun_dir[2] * 120.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        }
        for (mut light, mut tf) in &mut moon_q {
            light.illuminance = (3_200.0 * l.moon_intensity).max(0.0);
            *tf = Transform::from_xyz(l.moon_dir[0] * 120.0, l.moon_dir[1] * 120.0, l.moon_dir[2] * 120.0)
                .looking_at(Vec3::ZERO, Vec3::Y);
        }
        for mut fog in &mut fog_q {
            fog.color = Color::linear_rgb(l.fog_color[0], l.fog_color[1], l.fog_color[2]);
            fog.falloff = FogFalloff::ExponentialSquared { density: l.fog_density };
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn gameplay_loop(
        mut commands: Commands,
        time: Res<Time>,
        keys: Res<ButtonInput<KeyCode>>,
        mouse_buttons: Res<ButtonInput<MouseButton>>,
        mut mouse_motion: MessageReader<MouseMotion>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut session: ResMut<WildreachSession>,
        mut spawned: ResMut<SpawnedChunks>,
        audio: Res<ProceduralAudioBank>,
        mut cam_q: Query<&mut Transform, With<MainCamera>>,
        mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
        mut next_state: ResMut<NextState<AppScreen>>,
        dyn_q: Query<Entity, With<DynamicPropMarker>>,
    ) {
        if let Ok(mut cursor) = cursor_q.single_mut() {
            cursor.grab_mode = CursorGrabMode::Locked;
            cursor.visible = false;
        }

        for ev in mouse_motion.read() {
            let controls = session.settings.controls.clone();
            session.camera.apply_look_delta(ev.delta.x, ev.delta.y, &controls);
        }

        if keys.just_pressed(KeyCode::KeyV) {
            session.camera.toggle_perspective();
        }
        if keys.just_pressed(KeyCode::KeyR) {
            session.building.rotate_step(keys.pressed(KeyCode::ShiftLeft));
            let yaw_deg = session.building.preview_yaw.to_degrees();
            session.set_notice(format!("Rotated preview to {:.0} deg", yaw_deg));
        }
        if keys.just_pressed(KeyCode::KeyF) {
            if let Some(food) = session.inventory.consume_quick_food() {
                session.survival.consume(&food);
                session.set_notice(format!("Consumed {}", food.name));
            }
        }
        if keys.just_pressed(KeyCode::KeyE) {
            let eye = session.player.eye_position();
            if session.building.toggle_nearest_door(eye, 4.0) {
                session.set_notice("Toggled door".to_string());
            } else if let Some(msg) = session.creatures.interact_npc(eye, 4.5) {
                session.set_notice(msg.to_string());
            }
        }
        if keys.just_pressed(KeyCode::KeyC) || keys.just_pressed(KeyCode::Tab) {
            next_state.set(AppScreen::Crafting);
            return;
        }
        if keys.just_pressed(KeyCode::Escape) {
            next_state.set(AppScreen::Paused);
            return;
        }

        for (i, k) in [
            KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5,
            KeyCode::Digit6, KeyCode::Digit7, KeyCode::Digit8, KeyCode::Digit9,
        ].into_iter().enumerate() {
            if keys.just_pressed(k) {
                session.inventory.selected_hotbar = i;
            }
        }

        let input = MovementInput {
            forward: (keys.pressed(KeyCode::KeyW) as i32 - keys.pressed(KeyCode::KeyS) as i32) as f32,
            right: (keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32) as f32,
            jump: keys.pressed(KeyCode::Space),
            sprint: keys.pressed(KeyCode::ShiftLeft),
            crouch: keys.pressed(KeyCode::ControlLeft),
        };

        let (ready, evicted, footstep, thunder) = session.step_simulation(time.delta_secs(), &input);

        if footstep {
            let v = SoundEffect::Footstep.effective_gain(&session.settings.audio);
            commands.spawn((AudioPlayer::new(audio.footstep.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v))));
        }
        if thunder {
            let v = SoundEffect::ThunderCrack.effective_gain(&session.settings.audio);
            commands.spawn((AudioPlayer::new(audio.thunder.clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v))));
        }

        if mouse_buttons.just_pressed(MouseButton::Left) {
            let cue = session.perform_primary_action();
            let (clip, eff) = match cue {
                "chop" => (audio.chop.clone(), SoundEffect::WoodChop),
                "build" => (audio.build.clone(), SoundEffect::BuildPlace),
                "splash" => (audio.splash.clone(), SoundEffect::WaterSplash),
                _ => (audio.mine.clone(), SoundEffect::StoneMine),
            };
            let v = eff.effective_gain(&session.settings.audio);
            commands.spawn((AudioPlayer::new(clip), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(v))));
        }
        if mouse_buttons.just_pressed(MouseButton::Right) {
            let eye = session.player.eye_position();
            let s: &mut WildreachSession = &mut *session;
            let removed = s.building.remove_nearest(eye, 5.5, &mut s.inventory);
            if let Some(removed) = removed {
                session.set_notice(format!("Removed {:?}", removed.piece));
            }
        }

        // Sync camera Transform with controller rig.
        for mut tf in &mut cam_q {
            let pos = session.camera.world_pos;
            let f = session.camera.forward;
            *tf = Transform::from_xyz(pos[0], pos[1], pos[2])
                .looking_at(Vec3::new(pos[0] + f[0], pos[1] + f[1], pos[2] + f[2]), Vec3::Y);
        }

        // Stream chunk meshes on/off GPU.
        for coord in evicted {
            if let Some(entities) = spawned.0.remove(&coord) {
                for e in entities {
                    commands.entity(e).despawn();
                }
            }
        }
        for coord in ready {
            if let Some(old) = spawned.0.remove(&coord) {
                for e in old {
                    commands.entity(e).despawn();
                }
            }
            spawn_chunk_visuals(&mut commands, &mut meshes, &mut materials, &session, &mut spawned, coord);
        }

        // Refresh lightweight dynamic buildings & creatures overlay entities.
        for e in &dyn_q {
            commands.entity(e).despawn();
        }
        for b in &session.building.placed {
            let size = b.piece.size();
            let col = b.piece.color();
            let mat = materials.add(StandardMaterial {
                base_color: Color::linear_rgb(col[0], col[1], col[2]),
                perceptual_roughness: 0.78,
                emissive: if b.piece.emits_light() {
                    LinearRgba::rgb(2.6, 1.3, 0.35)
                } else {
                    LinearRgba::BLACK
                },
                ..default()
            });
            let mut entity = commands.spawn((
                DynamicPropMarker,
                Mesh3d(meshes.add(Cuboid::new(size[0], size[1], size[2]))),
                MeshMaterial3d(mat),
                Transform::from_xyz(b.position[0], b.position[1], b.position[2])
                    .with_rotation(Quat::from_rotation_y(b.yaw)),
            ));
            if b.piece.emits_light() {
                entity.insert(PointLight {
                    color: Color::srgb(1.0, 0.68, 0.30),
                    intensity: 45_000.0,
                    range: 18.0,
                    shadow_maps_enabled: false,
                    ..default()
                });
            }
        }
        for c in &session.creatures.creatures {
            let col = c.kind.body_color();
            let hop = (c.anim_phase.sin().abs() * 0.14);
            commands.spawn((
                DynamicPropMarker,
                Mesh3d(meshes.add(Capsule3d::new(0.38, 0.85))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: Color::linear_rgb(col[0], col[1], col[2]),
                    perceptual_roughness: 0.72,
                    ..default()
                })),
                Transform::from_xyz(c.position[0], c.position[1] + 0.8 + hop, c.position[2])
                    .with_rotation(Quat::from_rotation_y(c.yaw)),
            ));
        }
    }

    fn spawn_chunk_visuals(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        session: &WildreachSession,
        spawned: &mut SpawnedChunks,
        coord: ChunkCoord,
    ) {
        let Some(chunk) = session.chunks.get_chunk(coord) else {
            return;
        };
        let ox = coord.x as f32 * CHUNK_SIZE;
        let oz = coord.z as f32 * CHUNK_SIZE;
        let mut entities = Vec::new();

        let terrain_mesh = meshes.add(build_bevy_mesh(&chunk.terrain_mesh));
        let terrain_mat = materials.add(StandardMaterial {
            base_color: Color::WHITE,
            perceptual_roughness: 0.84,
            ..default()
        });
        entities.push(
            commands
                .spawn((
                    ChunkEntity(coord),
                    Mesh3d(terrain_mesh),
                    MeshMaterial3d(terrain_mat),
                    Transform::from_xyz(ox, 0.0, oz),
                ))
                .id(),
        );

        if let Some(cave) = &chunk.cave_mesh {
            let cave_mesh = meshes.add(build_bevy_mesh(cave));
            let cave_mat = materials.add(StandardMaterial {
                base_color: Color::WHITE,
                perceptual_roughness: 0.90,
                ..default()
            });
            entities.push(
                commands
                    .spawn((
                        ChunkEntity(coord),
                        Mesh3d(cave_mesh),
                        MeshMaterial3d(cave_mat),
                        Transform::from_xyz(ox, 0.0, oz),
                    ))
                    .id(),
            );
        }

        if chunk.has_water {
            let edits = session.chunks.edits_for_chunk(coord);
            if let Some(wm) = build_chunk_water_mesh(&session.chunks.generator, coord.x, coord.z, 16, &edits) {
                let water_mat = materials.add(StandardMaterial {
                    base_color: Color::srgba(0.08, 0.42, 0.56, 0.68),
                    alpha_mode: AlphaMode::Blend,
                    perceptual_roughness: 0.08,
                    metallic: 0.12,
                    reflectance: 0.85,
                    ..default()
                });
                entities.push(
                    commands
                        .spawn((
                            ChunkEntity(coord),
                            Mesh3d(meshes.add(build_bevy_mesh(&wm))),
                            MeshMaterial3d(water_mat),
                            Transform::from_xyz(ox, 0.0, oz),
                        ))
                        .id(),
                );
            }
        }

        // Trees (respecting Foliage Density setting!).
        let max_trees = ((chunk.props.trees.len() as f32) * session.settings.graphics.foliage_density).ceil() as usize;
        for tree in chunk.props.trees.iter().take(max_trees) {
            if session.harvested_node_ids.contains(&tree.id) {
                continue;
            }
            let bark = tree.species.bark_color();
            let leaf = tree.species.foliage_color();
            entities.push(
                commands
                    .spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.26 * tree.scale, tree.trunk_height))),
                        MeshMaterial3d(materials.add(StandardMaterial {
                            base_color: Color::linear_rgb(bark[0], bark[1], bark[2]),
                            perceptual_roughness: 0.92,
                            ..default()
                        })),
                        Transform::from_xyz(tree.position[0], tree.position[1] + tree.trunk_height * 0.5, tree.position[2]),
                    ))
                    .id(),
            );
            entities.push(
                commands
                    .spawn((
                        Mesh3d(meshes.add(Sphere::new(tree.canopy_radius))),
                        MeshMaterial3d(materials.add(StandardMaterial {
                            base_color: Color::linear_rgb(leaf[0], leaf[1], leaf[2]),
                            perceptual_roughness: 0.86,
                            ..default()
                        })),
                        Transform::from_xyz(tree.position[0], tree.position[1] + tree.trunk_height, tree.position[2]),
                    ))
                    .id(),
            );
        }

        // Boulders & ore outcrops.
        for rock in &chunk.props.rocks {
            if session.harvested_node_ids.contains(&rock.id) {
                continue;
            }
            let col = rock.ore.color();
            entities.push(
                commands
                    .spawn((
                        Mesh3d(meshes.add(Sphere::new(0.75))),
                        MeshMaterial3d(materials.add(StandardMaterial {
                            base_color: Color::linear_rgb(col[0], col[1], col[2]),
                            perceptual_roughness: 0.84,
                            ..default()
                        })),
                        Transform::from_xyz(rock.position[0], rock.position[1], rock.position[2])
                            .with_scale(Vec3::from_array(rock.scale))
                            .with_rotation(Quat::from_rotation_y(rock.yaw)),
                    ))
                    .id(),
            );
        }

        // Structures & landmarks.
        for s in &chunk.props.structures {
            let (sy, cy) = s.yaw.sin_cos();
            for p in &s.parts {
                let wx = s.position[0] + p.local_pos[0] * cy - p.local_pos[2] * sy;
                let wz = s.position[2] + p.local_pos[0] * sy + p.local_pos[2] * cy;
                let col = match p.material {
                    crate::world::structures::StructureMaterial::WeatheredStone => [0.44, 0.44, 0.45],
                    crate::world::structures::StructureMaterial::MossyBrick => [0.34, 0.40, 0.32],
                    crate::world::structures::StructureMaterial::AgedTimber => [0.42, 0.28, 0.16],
                    crate::world::structures::StructureMaterial::DarkPlanks => [0.28, 0.18, 0.10],
                    crate::world::structures::StructureMaterial::ThatchRoof => [0.68, 0.56, 0.26],
                    crate::world::structures::StructureMaterial::IronTrim => [0.26, 0.28, 0.30],
                    crate::world::structures::StructureMaterial::GlowingCrystal => [0.35, 0.80, 1.0],
                };
                entities.push(
                    commands
                        .spawn((
                            Mesh3d(meshes.add(Cuboid::new(p.size[0], p.size[1], p.size[2]))),
                            MeshMaterial3d(materials.add(StandardMaterial {
                                base_color: Color::linear_rgb(col[0], col[1], col[2]),
                                emissive: if matches!(p.material, crate::world::structures::StructureMaterial::GlowingCrystal) {
                                    LinearRgba::rgb(0.4, 2.0, 3.0)
                                } else {
                                    LinearRgba::BLACK
                                },
                                perceptual_roughness: 0.82,
                                ..default()
                            })),
                            Transform::from_xyz(wx, s.position[1] + p.local_pos[1], wz)
                                .with_rotation(Quat::from_rotation_y(s.yaw + p.yaw)),
                        ))
                        .id(),
                );
            }
        }

        spawned.0.insert(coord, entities);
    }

    fn handle_modal_escape(
        keys: Res<ButtonInput<KeyCode>>,
        state: Res<State<AppScreen>>,
        mut next: ResMut<NextState<AppScreen>>,
        mut cursor_q: Query<&mut CursorOptions, With<PrimaryWindow>>,
    ) {
        if let Ok(mut cursor) = cursor_q.single_mut() {
            cursor.grab_mode = CursorGrabMode::None;
            cursor.visible = true;
        }
        if keys.just_pressed(KeyCode::Escape) && !matches!(state.get(), AppScreen::Playing) {
            next.set(AppScreen::Playing);
        }
    }

    fn spawn_pause_menu(mut commands: Commands) {
        use bevy::picking::hover::Hovered;
        use bevy::ui_widgets::{Activate, Button};

        let root = commands
            .spawn((
                PauseRoot,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(12.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.05, 0.07, 0.72)),
            ))
            .id();

        let title = commands.spawn((Text::new("PAUSED"), TextFont { font_size: FontSize::Px(36.0), ..default() }, TextColor(Color::WHITE))).id();
        commands.entity(root).add_child(title);

        let resume = commands
            .spawn((
                Button, Hovered::default(),
                Node { width: Val::Px(260.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgb(0.24, 0.56, 0.36)),
                children![(Text::new("Resume"), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(Color::WHITE))],
            ))
            .observe(|_: On<Activate>, mut next: ResMut<NextState<AppScreen>>| next.set(AppScreen::Playing))
            .id();
        let save_btn = commands
            .spawn((
                Button, Hovered::default(),
                Node { width: Val::Px(260.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.16, 0.28, 0.34, 0.92)),
                children![(Text::new("Save World"), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(Color::WHITE))],
            ))
            .observe(|_: On<Activate>, mut s: ResMut<WildreachSession>| s.save_default_world())
            .id();
        let settings_btn = commands
            .spawn((
                Button, Hovered::default(),
                Node { width: Val::Px(260.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.16, 0.28, 0.34, 0.92)),
                children![(Text::new("Settings"), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(Color::WHITE))],
            ))
            .observe(|_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                s.return_screen = AppScreen::Paused;
                next.set(AppScreen::Settings);
            })
            .id();
        let menu_btn = commands
            .spawn((
                Button, Hovered::default(),
                Node { width: Val::Px(260.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.38, 0.16, 0.16, 0.92)),
                children![(Text::new("Return to Main Menu"), TextFont { font_size: FontSize::Px(17.0), ..default() }, TextColor(Color::WHITE))],
            ))
            .observe(|_: On<Activate>, mut s: ResMut<WildreachSession>, mut next: ResMut<NextState<AppScreen>>| {
                s.save_default_world();
                s.return_screen = AppScreen::MainMenu;
                next.set(AppScreen::MainMenu);
            })
            .id();
        commands.entity(root).add_children(&[resume, save_btn, settings_btn, menu_btn]);
    }

    fn despawn_pause_menu(mut commands: Commands, q: Query<Entity, With<PauseRoot>>) {
        for e in &q {
            commands.entity(e).despawn();
        }
    }
}
