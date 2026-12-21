//! Versioned world save/load persistence using atomic JSON writes.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::gameplay::building::PlacedBuilding;
use crate::gameplay::creatures::CreatureState;
use crate::gameplay::farming::FarmPlot;
use crate::graphics::atmosphere::DayNightState;
use crate::graphics::weather::WeatherState;
use crate::player::inventory::Inventory;
use crate::player::survival::SurvivalStats;
use crate::world::terrain::TerrainEdit;

pub const WORLD_SAVE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    Survival,
    Creative,
    Peaceful,
    Exploration,
}

impl GameMode {
    pub const ALL: [GameMode; 4] = [
        GameMode::Survival,
        GameMode::Creative,
        GameMode::Peaceful,
        GameMode::Exploration,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GameMode::Survival => "Survival",
            GameMode::Creative => "Creative",
            GameMode::Peaceful => "Peaceful",
            GameMode::Exploration => "Exploration",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            GameMode::Survival => "Full hunger, health, stamina, hostile nights, and crafting.",
            GameMode::Creative => "Unlimited resources, flight, no damage, free building.",
            GameMode::Peaceful => "Relaxed survival gathering without hostile monsters.",
            GameMode::Exploration => "Scenic wandering with landmarks, weather, and reduced drain.",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedPlayer {
    pub position: [f32; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub survival: SurvivalStats,
    pub inventory: Inventory,
}

/// Complete persistent snapshot of a Wildreach world.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldSaveData {
    pub version: u32,
    pub world_name: String,
    pub seed: u64,
    pub game_mode: GameMode,
    pub played_seconds: f64,
    pub saved_epoch_secs: u64,
    pub time_of_day: DayNightState,
    pub weather: WeatherState,
    pub player: SavedPlayer,
    pub terrain_edits: Vec<TerrainEdit>,
    pub harvested_node_ids: HashSet<u64>,
    pub buildings: Vec<PlacedBuilding>,
    pub farm_plots: Vec<FarmPlot>,
    pub discovered_landmarks: HashSet<u64>,
    pub creatures: Vec<CreatureState>,
}

/// Lightweight summary shown in the Load World menu without deserializing full edit logs.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WorldSummary {
    pub file_name: String,
    pub path: PathBuf,
    pub world_name: String,
    pub seed: u64,
    pub game_mode: GameMode,
    pub played_seconds: f64,
    pub building_count: usize,
    pub landmarks_found: usize,
}

pub fn worlds_dir() -> PathBuf {
    PathBuf::from("saves").join("worlds")
}

pub fn sanitize_world_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "world".to_string()
    } else {
        trimmed.chars().take(48).collect()
    }
}

pub fn world_path(dir: &Path, world_name: &str) -> PathBuf {
    dir.join(format!("{}.json", sanitize_world_filename(world_name)))
}

pub fn save_world(dir: &Path, data: &WorldSaveData) -> std::io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = world_path(dir, &data.world_name);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(data)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, &path)?;
    Ok(path)
}

pub fn load_world(path: &Path) -> std::io::Result<WorldSaveData> {
    let text = fs::read_to_string(path)?;
    let data: WorldSaveData = serde_json::from_str(&text)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    if data.version == 0 || data.version > WORLD_SAVE_VERSION {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("Unsupported world save version: {}", data.version),
        ));
    }
    Ok(data)
}

pub fn list_worlds(dir: &Path) -> Vec<WorldSummary> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Ok(data) = load_world(&path) {
            list.push(WorldSummary {
                file_name: path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("world.json")
                    .to_string(),
                path,
                world_name: data.world_name,
                seed: data.seed,
                game_mode: data.game_mode,
                played_seconds: data.played_seconds,
                building_count: data.buildings.len(),
                landmarks_found: data.discovered_landmarks.len(),
            });
        }
    }
    list.sort_by(|a, b| a.world_name.cmp(&b.world_name));
    list
}

pub fn delete_world(path: &Path) -> std::io::Result<()> {
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}
