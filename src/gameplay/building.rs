//! Modular building system: snapped walls/floors/roofs/doors/windows/bridges/furniture, rotation, removal, persistence.

use serde::{Deserialize, Serialize};

use crate::gameplay::crafting::CraftingStation;
use crate::player::inventory::{Inventory, ItemId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BuildingPiece {
    WallWood,
    WallStone,
    WindowWood,
    FloorWood,
    FloorStone,
    RoofThatch,
    RoofWood,
    DoorWood,
    StairsWood,
    BridgePlank,
    FenceWood,
    Campfire,
    Furnace,
    CraftingBench,
    StorageChest,
    WoodenBed,
    Lantern,
    TableWood,
    ChairWood,
    FarmPlot,
}

impl BuildingPiece {
    pub fn from_item(item: ItemId) -> Option<Self> {
        Some(match item {
            ItemId::WallWood => Self::WallWood,
            ItemId::WallStone => Self::WallStone,
            ItemId::WindowWood => Self::WindowWood,
            ItemId::FloorWood => Self::FloorWood,
            ItemId::FloorStone => Self::FloorStone,
            ItemId::RoofThatch => Self::RoofThatch,
            ItemId::RoofWood => Self::RoofWood,
            ItemId::DoorWood => Self::DoorWood,
            ItemId::StairsWood => Self::StairsWood,
            ItemId::BridgePlank => Self::BridgePlank,
            ItemId::FenceWood => Self::FenceWood,
            ItemId::Campfire => Self::Campfire,
            ItemId::Furnace => Self::Furnace,
            ItemId::CraftingBench => Self::CraftingBench,
            ItemId::StorageChest => Self::StorageChest,
            ItemId::WoodenBed => Self::WoodenBed,
            ItemId::Lantern => Self::Lantern,
            ItemId::TableWood => Self::TableWood,
            ItemId::ChairWood => Self::ChairWood,
            ItemId::FarmPlotItem => Self::FarmPlot,
            _ => return None,
        })
    }

    pub fn to_item(self) -> ItemId {
        match self {
            Self::WallWood => ItemId::WallWood,
            Self::WallStone => ItemId::WallStone,
            Self::WindowWood => ItemId::WindowWood,
            Self::FloorWood => ItemId::FloorWood,
            Self::FloorStone => ItemId::FloorStone,
            Self::RoofThatch => ItemId::RoofThatch,
            Self::RoofWood => ItemId::RoofWood,
            Self::DoorWood => ItemId::DoorWood,
            Self::StairsWood => ItemId::StairsWood,
            Self::BridgePlank => ItemId::BridgePlank,
            Self::FenceWood => ItemId::FenceWood,
            Self::Campfire => ItemId::Campfire,
            Self::Furnace => ItemId::Furnace,
            Self::CraftingBench => ItemId::CraftingBench,
            Self::StorageChest => ItemId::StorageChest,
            Self::WoodenBed => ItemId::WoodenBed,
            Self::Lantern => ItemId::Lantern,
            Self::TableWood => ItemId::TableWood,
            Self::ChairWood => ItemId::ChairWood,
            Self::FarmPlot => ItemId::FarmPlotItem,
        }
    }

    pub fn size(self) -> [f32; 3] {
        match self {
            Self::WallWood | Self::WallStone | Self::WindowWood => [3.0, 2.8, 0.28],
            Self::DoorWood => [1.4, 2.3, 0.18],
            Self::FloorWood | Self::FloorStone => [3.0, 0.22, 3.0],
            Self::RoofThatch | Self::RoofWood => [3.2, 0.36, 3.4],
            Self::StairsWood => [2.2, 1.8, 3.0],
            Self::BridgePlank => [2.8, 0.26, 6.0],
            Self::FenceWood => [3.0, 1.15, 0.16],
            Self::Campfire => [1.1, 0.35, 1.1],
            Self::Furnace => [1.2, 1.4, 1.2],
            Self::CraftingBench => [1.8, 0.95, 0.95],
            Self::StorageChest => [1.1, 0.72, 0.72],
            Self::WoodenBed => [1.2, 0.55, 2.1],
            Self::Lantern => [0.32, 0.52, 0.32],
            Self::TableWood => [1.6, 0.8, 1.0],
            Self::ChairWood => [0.55, 0.85, 0.55],
            Self::FarmPlot => [2.4, 0.16, 2.4],
        }
    }

    pub fn half_extents(self) -> [f32; 3] {
        let s = self.size();
        [s[0] * 0.5, s[1] * 0.5, s[2] * 0.5]
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            Self::WallWood | Self::FloorWood | Self::StairsWood | Self::BridgePlank => [0.52, 0.34, 0.18],
            Self::WallStone | Self::FloorStone | Self::Furnace => [0.46, 0.48, 0.50],
            Self::WindowWood => [0.60, 0.48, 0.32],
            Self::RoofThatch => [0.70, 0.56, 0.24],
            Self::RoofWood => [0.32, 0.20, 0.13],
            Self::DoorWood | Self::FenceWood | Self::TableWood | Self::ChairWood => [0.42, 0.26, 0.14],
            Self::Campfire => [0.95, 0.46, 0.12],
            Self::CraftingBench => [0.58, 0.38, 0.20],
            Self::StorageChest => [0.46, 0.29, 0.15],
            Self::WoodenBed => [0.74, 0.22, 0.20],
            Self::Lantern => [0.98, 0.82, 0.36],
            Self::FarmPlot => [0.28, 0.18, 0.10],
        }
    }

    pub fn max_health(self) -> f32 {
        match self {
            Self::WallStone | Self::FloorStone | Self::Furnace => 240.0,
            Self::WallWood | Self::FloorWood | Self::BridgePlank | Self::RoofWood => 120.0,
            _ => 80.0,
        }
    }

    pub fn is_walkable_surface(self) -> bool {
        matches!(
            self,
            Self::FloorWood | Self::FloorStone | Self::BridgePlank | Self::RoofThatch | Self::RoofWood | Self::StairsWood
        )
    }

    pub fn blocks_horizontal(self) -> bool {
        matches!(
            self,
            Self::WallWood | Self::WallStone | Self::WindowWood | Self::DoorWood | Self::FenceWood | Self::Furnace
        )
    }

    pub fn emits_light(self) -> bool {
        matches!(self, Self::Campfire | Self::Lantern | Self::Furnace)
    }

    pub fn provides_station(self) -> Option<CraftingStation> {
        match self {
            Self::CraftingBench => Some(CraftingStation::CraftingBench),
            Self::Campfire => Some(CraftingStation::Campfire),
            Self::Furnace => Some(CraftingStation::Furnace),
            _ => None,
        }
    }
}

/// Persisted building entity placed by the player.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PlacedBuilding {
    pub id: u64,
    pub piece: BuildingPiece,
    pub position: [f32; 3],
    pub yaw: f32,
    pub health: f32,
    pub is_open: bool,
}

#[derive(Clone, Debug, Default)]
pub struct BuildingSystem {
    pub placed: Vec<PlacedBuilding>,
    pub next_id: u64,
    pub grid_snap: bool,
    pub preview_yaw: f32,
}

impl BuildingSystem {
    pub fn new() -> Self {
        Self {
            placed: Vec::new(),
            next_id: 1,
            grid_snap: true,
            preview_yaw: 0.0,
        }
    }

    pub fn load(&mut self, list: Vec<PlacedBuilding>) {
        self.next_id = list.iter().map(|b| b.id).max().unwrap_or(0) + 1;
        self.placed = list;
    }

    pub fn rotate_step(&mut self, fine: bool) {
        let step = if fine {
            std::f32::consts::FRAC_PI_4
        } else {
            std::f32::consts::FRAC_PI_2
        };
        self.preview_yaw = (self.preview_yaw + step) % std::f32::consts::TAU;
    }

    pub fn snap_position(&self, pos: [f32; 3], piece: BuildingPiece) -> [f32; 3] {
        let half_y = piece.half_extents()[1];
        if self.grid_snap && !matches!(piece, BuildingPiece::Campfire | BuildingPiece::Lantern) {
            let g = 1.5;
            [
                (pos[0] / g).round() * g,
                (pos[1] / 1.4).round() * 1.4 + half_y,
                (pos[2] / g).round() * g,
            ]
        } else {
            [pos[0], pos[1] + half_y, pos[2]]
        }
    }

    /// Places a piece at `target_pos`, consuming inventory unless `creative` is true.
    pub fn place(
        &mut self,
        piece: BuildingPiece,
        target_pos: [f32; 3],
        inv: &mut Inventory,
        creative: bool,
    ) -> Result<u64, &'static str> {
        let item = piece.to_item();
        if !creative && inv.count_item(item) == 0 {
            return Err("No building piece available in inventory");
        }
        let pos = self.snap_position(target_pos, piece);
        if self.placed.iter().any(|b| {
            let dx = b.position[0] - pos[0];
            let dy = b.position[1] - pos[1];
            let dz = b.position[2] - pos[2];
            dx * dx + dy * dy + dz * dz < 0.35
        }) {
            return Err("Space already occupied");
        }
        if !creative {
            inv.remove_item(item, 1);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.placed.push(PlacedBuilding {
            id,
            piece,
            position: pos,
            yaw: self.preview_yaw,
            health: piece.max_health(),
            is_open: false,
        });
        Ok(id)
    }

    /// Removes the nearest placed piece within `max_dist` of `point` and refunds its item.
    pub fn remove_nearest(&mut self, point: [f32; 3], max_dist: f32, inv: &mut Inventory) -> Option<PlacedBuilding> {
        let max_sq = max_dist * max_dist;
        let (idx, _) = self
            .placed
            .iter()
            .enumerate()
            .filter_map(|(i, b)| {
                let d2 = dist_sq(b.position, point);
                (d2 <= max_sq).then_some((i, d2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let removed = self.placed.remove(idx);
        inv.add_item(removed.piece.to_item(), 1);
        Some(removed)
    }

    /// Toggles nearest door within reach.
    pub fn toggle_nearest_door(&mut self, point: [f32; 3], max_dist: f32) -> bool {
        let max_sq = max_dist * max_dist;
        if let Some(door) = self
            .placed
            .iter_mut()
            .filter(|b| b.piece == BuildingPiece::DoorWood && dist_sq(b.position, point) <= max_sq)
            .min_by(|a, b| dist_sq(a.position, point).total_cmp(&dist_sq(b.position, point)))
        {
            door.is_open = !door.is_open;
            return true;
        }
        false
    }

    pub fn nearby_stations(&self, point: [f32; 3], radius: f32) -> Vec<CraftingStation> {
        let r2 = radius * radius;
        let mut stations = Vec::new();
        for b in &self.placed {
            if dist_sq(b.position, point) <= r2 {
                if let Some(s) = b.piece.provides_station() {
                    if !stations.contains(&s) {
                        stations.push(s);
                    }
                }
            }
        }
        stations
    }

    pub fn near_warmth(&self, point: [f32; 3]) -> bool {
        self.placed.iter().any(|b| {
            matches!(b.piece, BuildingPiece::Campfire | BuildingPiece::Furnace)
                && dist_sq(b.position, point) <= 64.0
        })
    }

    pub fn has_overhead_shelter(&self, point: [f32; 3]) -> bool {
        self.placed.iter().any(|b| {
            matches!(b.piece, BuildingPiece::RoofThatch | BuildingPiece::RoofWood | BuildingPiece::FloorWood | BuildingPiece::FloorStone)
                && b.position[1] > point[1] + 1.0
                && b.position[1] < point[1] + 8.0
                && (b.position[0] - point[0]).abs() < 2.6
                && (b.position[2] - point[2]).abs() < 2.6
        })
    }
}

#[inline]
fn dist_sq(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}
