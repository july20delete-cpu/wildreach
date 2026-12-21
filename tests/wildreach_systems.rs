use std::fs;
use std::path::PathBuf;

use wildreach::audio::sound::{synthesize_wav, SoundEffect, SAMPLE_RATE};
use wildreach::game::WildreachSession;
use wildreach::gameplay::building::{BuildingPiece, BuildingSystem};
use wildreach::gameplay::crafting::{all_recipes, craft_instant, CraftingStation, ProcessingQueue};
use wildreach::gameplay::creatures::{CreatureKind, CreatureManager};
use wildreach::gameplay::farming::FarmingSystem;
use wildreach::gameplay::mining::{attempt_fish, chop_tree, excavate_terrain, mine_rock};
use wildreach::graphics::atmosphere::DayNightState;
use wildreach::graphics::lighting::LightingFrame;
use wildreach::graphics::shaders::{generate_pbr_textures, PbrMaterialKind};
use wildreach::graphics::water::{build_chunk_water_mesh, build_waterfall_mesh, sample_wave_height};
use wildreach::graphics::weather::{WeatherKind, WeatherState};
use wildreach::player::camera::{CameraPerspective, CameraRig};
use wildreach::player::controller::{MovementInput, PlayerController};
use wildreach::player::inventory::{ArmorSlot, Inventory, ItemId, ItemStack};
use wildreach::player::survival::SurvivalStats;
use wildreach::save::settings_save::{load_settings, save_settings, GameSettings, QualityPreset};
use wildreach::save::world_save::{delete_world, list_worlds, load_world, save_world, GameMode};
use wildreach::ui::inventory::{compass_heading, hud_summary_line};
use wildreach::ui::settings::{apply_settings_adjustment, rows_for_category, SettingsCategory};
use wildreach::world::biomes::BiomeId;
use wildreach::world::chunks::{ChunkCoord, ChunkManager, ViewCone};
use wildreach::world::structures::{generate_chunk_props, WaterfallAnchor};
use wildreach::world::terrain::{TerrainEdit, TerrainEditKind, TerrainGenerator, TerrainLod};

#[test]
fn wgsl_shaders_parse_and_validate_with_naga() {
    let shader_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/shaders");
    let entries = fs::read_dir(&shader_dir).expect("assets/shaders directory must exist");
    let mut count = 0usize;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("wgsl") {
            continue;
        }
        let src = fs::read_to_string(&path).expect("readable wgsl file");
        let module = naga::front::wgsl::parse_str(&src)
            .unwrap_or_else(|e| panic!("WGSL parse failed for {:?}:\n{}", path, e.emit_to_string(&src)));
        let mut validator = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        );
        validator
            .validate(&module)
            .unwrap_or_else(|e| panic!("WGSL validation failed for {:?}:\n{:?}", path, e));
        count += 1;
    }

    assert_eq!(count, 6, "expected 6 validated WGSL shader files");
}

#[test]
fn terrain_is_smooth_deterministic_and_multi_biome() {
    let tgen = TerrainGenerator::new(1337_2026);
    let h1 = tgen.base_height(12.5, -24.25);
    let h2 = tgen.base_height(12.5, -24.25);
    assert!((h1 - h2).abs() < 1e-6);

    let mesh0 = tgen.build_chunk_mesh(0, 0, TerrainLod::Lod0, &[]);
    let mesh1 = tgen.build_chunk_mesh(0, 0, TerrainLod::Lod1, &[]);
    let mesh2 = tgen.build_chunk_mesh(0, 0, TerrainLod::Lod2, &[]);
    assert!(mesh0.triangle_count() > mesh1.triangle_count());
    assert!(mesh1.triangle_count() > mesh2.triangle_count());
    for n in &mesh0.normals {
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        assert!((len - 1.0).abs() < 0.02, "normal not unit length: {len}");
    }

    // Confirm multiple distinct biomes appear across a large world scan.
    let mut seen = std::collections::HashSet::new();
    for iz in -15..=15 {
        for ix in -15..=15 {
            seen.insert(tgen.dominant_biome(ix as f32 * 160.0, iz as f32 * 160.0, &[]));
        }
    }
    assert!(seen.len() >= 4, "expected diverse biomes, got {:?}", seen);

    // Terrain edits persist and deform height queries.
    let before = tgen.surface_height(10.0, 10.0, &[]);
    let dig = TerrainEdit {
        kind: TerrainEditKind::DigSphere,
        center: [10.0, before, 10.0],
        radius: 3.0,
        strength: 1.0,
    };
    let after = tgen.surface_height(10.0, 10.0, &[dig]);
    assert!(after < before - 1.0);
}

#[test]
fn chunk_manager_streams_multithreaded_and_respects_budget() {
    let mut mgr = ChunkManager::new(2026, 2);
    let view = ViewCone {
        position: [0.0, 15.0, 0.0],
        forward_xz: [0.0, -1.0],
        cos_half_fov: 0.25,
        max_distance: 220.0,
    };
    for _ in 0..40 {
        mgr.update(view, 3, 64, 4);
        if mgr.loaded_count() >= 12 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    assert!(mgr.loaded_count() >= 1, "expected background workers to emit chunks");
    assert!(mgr.loaded_count() <= 64);

    let cabin_chunk = mgr.ensure_chunk_sync(ChunkCoord { x: 1, z: 0 }, TerrainLod::Lod0);
    assert!(!cabin_chunk.props.structures.is_empty());
    assert!(!cabin_chunk.props.landmarks.is_empty());
}

#[test]
fn day_night_weather_lighting_and_water_waves_work() {
    let mut clock = DayNightState::default();
    clock.time_of_day_hours = 12.0;
    let noon = clock.evaluate(true);
    assert!(!noon.is_night && noon.sun_intensity > 0.7);

    clock.time_of_day_hours = 1.0;
    let night = clock.evaluate(true);
    assert!(night.is_night && night.aurora_strength > 0.1 && night.star_visibility > 0.5);

    let mut weather = WeatherState::default();
    weather.set_weather(WeatherKind::Thunderstorm);
    for _ in 0..200 {
        weather.tick(0.25, BiomeId::Grassland);
    }
    assert!(weather.profile.precipitation > 0.7);
    assert!(weather.wetness > 0.5);
    assert!(weather.waters_crops());

    let settings = GameSettings::default();
    let frame = LightingFrame::compute(&clock, &weather, &settings.lighting, 420.0, true);
    assert!(frame.fog_density > 0.0);

    let w_a = sample_wave_height(5.0, 5.0, 0.0, 4.0, 1.5, 1.0, 0.0);
    let w_b = sample_wave_height(5.0, 5.0, 0.0, 4.0, 1.5, 1.0, 1.3);
    assert!((w_a - w_b).abs() > 1e-4, "waves should animate over time");

    let tgen = TerrainGenerator::new(77);
    let wf = build_waterfall_mesh(&WaterfallAnchor {
        origin: [0.0, 12.0, 0.0],
        drop_height: 9.0,
        width: 3.0,
        direction: [1.0, 0.0],
    });
    assert_eq!(wf.triangle_count(), 2);
    let _ = build_chunk_water_mesh(&tgen, 0, 0, 8, &[]);
}

#[test]
fn procedural_textures_and_audio_wav_buffers_are_valid() {
    let tex = generate_pbr_textures(PbrMaterialKind::GraniteRock, 32);
    assert_eq!(tex.albedo_rgba.len(), 32 * 32 * 4);
    assert_eq!(tex.normal_rgba.len(), 32 * 32 * 4);
    assert_eq!(tex.roughness_rgba.len(), 32 * 32 * 4);

    for effect in [
        SoundEffect::Footstep,
        SoundEffect::WoodChop,
        SoundEffect::StoneMine,
        SoundEffect::WaterSplash,
        SoundEffect::BuildPlace,
        SoundEffect::AttackSwing,
        SoundEffect::HarvestPop,
        SoundEffect::EatCrunch,
        SoundEffect::ThunderCrack,
        SoundEffect::UiClick,
        SoundEffect::WindLoop,
        SoundEffect::RainLoop,
        SoundEffect::AmbientMusic,
    ] {
        let wav = synthesize_wav(effect);
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        let sr = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(sr, SAMPLE_RATE);
    }
}

#[test]
fn survival_inventory_crafting_building_mining_farming_and_creatures() {
    let mut inv = Inventory::empty();
    inv.add_item(ItemId::WoodLog, 5);
    inv.add_item(ItemId::Stone, 10);
    inv.add_item(ItemId::LeatherTunic, 1);
    let tunic_slot = inv
        .slots
        .iter()
        .position(|s| s.map(|x| x.item == ItemId::LeatherTunic).unwrap_or(false))
        .unwrap();
    assert!(inv.equip_armor(tunic_slot));
    assert!(inv.armor[ArmorSlot::Chest as usize].is_some());
    assert!(inv.armor_mitigation() > 0.1);

    let planks_recipe = all_recipes().iter().find(|r| r.id == "planks").unwrap();
    craft_instant(planks_recipe, &mut inv, &[CraftingStation::Hand], false).unwrap();
    assert_eq!(inv.count_item(ItemId::WoodPlank), 4);

    let mut furnace = ProcessingQueue::new(CraftingStation::Furnace);
    furnace.add_fuel(ItemId::Coal);
    let smelt_iron = all_recipes().iter().find(|r| r.id == "smelt_iron").unwrap();
    assert!(furnace.start_job(smelt_iron));
    furnace.tick(6.0);
    assert_eq!(furnace.completed, vec![(ItemId::IronIngot, 1)]);

    // Building placement, rotation, door toggle, shelter detection, and removal refund.
    let mut bsys = BuildingSystem::new();
    inv.add_item(ItemId::DoorWood, 1);
    inv.add_item(ItemId::RoofWood, 1);
    inv.add_item(ItemId::Campfire, 1);
    bsys.rotate_step(false);
    bsys.place(BuildingPiece::DoorWood, [0.0, 0.0, 0.0], &mut inv, false).unwrap();
    assert!(bsys.toggle_nearest_door([0.0, 1.0, 0.0], 3.0));
    bsys.place(BuildingPiece::RoofWood, [0.0, 2.8, 0.0], &mut inv, false).unwrap();
    bsys.place(BuildingPiece::Campfire, [1.5, 0.0, 1.5], &mut inv, false).unwrap();
    assert!(bsys.has_overhead_shelter([0.0, 0.5, 0.0]));
    assert!(bsys.near_warmth([1.0, 0.5, 1.0]));
    assert!(bsys.remove_nearest([1.5, 0.2, 1.5], 2.0, &mut inv).is_some());
    assert_eq!(inv.count_item(ItemId::Campfire), 1);

    // Mining, chopping, excavation, fishing.
    let tgen = TerrainGenerator::new(123);
    let props = generate_chunk_props(&tgen, 0, 0, &[]);
    if let Some(tree) = props.trees.first() {
        inv.slots[0] = Some(ItemStack::new(ItemId::StoneAxe, 1));
        inv.selected_hotbar = 0;
        let out = chop_tree(tree, &mut inv, false);
        assert!(!out.items_gained.is_empty());
    }
    if let Some(rock) = props.rocks.first() {
        inv.slots[1] = Some(ItemStack::new(ItemId::StonePickaxe, 1));
        inv.selected_hotbar = 1;
        let out = mine_rock(rock, &mut inv, false);
        assert!(!out.items_gained.is_empty());
    }
    let dig = excavate_terrain([4.0, 2.0, 4.0], 2.2, &mut inv, false);
    assert!(dig.terrain_edit.is_some());
    inv.slots[2] = Some(ItemStack::new(ItemId::FishingRod, 1));
    inv.selected_hotbar = 2;
    assert!(attempt_fish(99, &mut inv, true, false).is_ok());

    // Farming growth & harvest.
    let mut farm = FarmingSystem::new();
    inv.add_item(ItemId::WheatSeed, 2);
    let pid = farm.add_plot([3.0, 8.0, 3.0]);
    farm.plant(pid, ItemId::WheatSeed, &mut inv, false).unwrap();
    farm.tick(200.0, true, 1.0);
    assert!(farm.plots[0].is_mature());
    assert!(farm.harvest(pid, &mut inv).is_some());

    // Creatures AI, fleeing/chasing, hunting drops.
    let chunks = ChunkManager::new(123, 1);
    let mut cm = CreatureManager::new(123);
    cm.spawn(CreatureKind::Deer, [2.0, 8.0, 0.0]);
    cm.spawn(CreatureKind::Wolf, [1.5, 8.0, 0.0]);
    let dmg = cm.tick(0.2, [0.0, 8.0, 0.0], true, GameMode::Survival, &chunks);
    assert!(dmg > 0.0, "hostile wolf should attack at close range in Survival mode");
    let killed = cm.attack_nearest([1.5, 8.5, 0.0], 3.0, 100.0, &mut inv);
    assert!(killed.map(|(_, dead, _)| dead).unwrap_or(false));

    // Survival stats & respawn.
    let mut stats = SurvivalStats::default();
    stats.tick(4.0, GameMode::Survival, true, true, true, -20.0, false, false);
    assert!(stats.oxygen < 100.0 && stats.stamina < 100.0 && stats.body_warmth < 100.0);
    stats.apply_damage(120.0, 0.0, "Test");
    assert!(stats.is_dead);
    stats.respawn();
    assert!(!stats.is_dead && stats.health == stats.max_health);

    // Camera toggle & movement.
    let mut cam = CameraRig::default();
    assert_eq!(cam.perspective, CameraPerspective::FirstPerson);
    cam.toggle_perspective();
    assert_eq!(cam.perspective, CameraPerspective::ThirdPerson);
    let mut player = PlayerController::default();
    player.spawn_on_ground(0.0, 0.0, &chunks);
    let _ = player.step(
        0.05,
        &MovementInput { forward: 1.0, right: 0.0, jump: false, sprint: false, crouch: false },
        cam.forward_xz(),
        cam.right_xz(),
        GameMode::Survival,
        0.5,
        1.0,
        0.0,
        &chunks,
        &[],
        &mut stats,
        0.0,
    );
    assert!(!hud_summary_line(&stats, &inv, cam.yaw, "Grassland", "Day 1 08:30", "Clear").is_empty());
    assert_eq!(compass_heading(0.0), "N");
}

#[test]
fn settings_and_world_save_load_round_trip() {
    let tmp = std::env::temp_dir().join(format!("wildreach_test_{}", std::process::id()));
    let settings_file = tmp.join("settings.json");

    let mut s = GameSettings::default();
    s.graphics.apply_preset(QualityPreset::Ultra);
    apply_settings_adjustment(&mut s, "exposure", 2.0);
    apply_settings_adjustment(&mut s, "master_volume", -2.0);
    apply_settings_adjustment(&mut s, "invert_camera_y", 1.0);
    assert!(!rows_for_category(&s, SettingsCategory::Graphics).is_empty());
    save_settings(&settings_file, &s).unwrap();
    let loaded_s = load_settings(&settings_file);
    assert_eq!(loaded_s.graphics.quality_preset, QualityPreset::Ultra);
    assert!(loaded_s.controls.invert_camera_y);
    assert!((loaded_s.lighting.exposure - 0.5).abs() < 1e-4);

    let worlds_dir = tmp.join("worlds");
    let mut session = WildreachSession::new(loaded_s);
    session.create_new_world("Alpha Valley".to_string(), 99999, GameMode::Exploration);
    session.perform_primary_action();
    let saved_path = save_world(&worlds_dir, &session.to_save_data()).unwrap();
    let list = list_worlds(&worlds_dir);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].world_name, "Alpha Valley");

    let data = load_world(&saved_path).unwrap();
    assert_eq!(data.seed, 99999);
    assert_eq!(data.game_mode, GameMode::Exploration);

    delete_world(&saved_path).unwrap();
    let _ = fs::remove_dir_all(&tmp);
}
