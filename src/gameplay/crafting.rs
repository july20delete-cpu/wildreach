//! Crafting recipes, cooking, smelting, and fuel queue logic.

use serde::{Deserialize, Serialize};

use crate::player::inventory::{Inventory, ItemId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CraftingStation {
    Hand,
    CraftingBench,
    Campfire,
    Furnace,
}

impl CraftingStation {
    pub fn label(self) -> &'static str {
        match self {
            CraftingStation::Hand => "Hand Craft",
            CraftingStation::CraftingBench => "Crafting Bench",
            CraftingStation::Campfire => "Campfire",
            CraftingStation::Furnace => "Stone Furnace",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RecipeCategory {
    Basics,
    Tools,
    Combat,
    Building,
    Furniture,
    Cooking,
    Smelting,
}

#[derive(Clone, Debug)]
pub struct Recipe {
    pub id: &'static str,
    pub name: &'static str,
    pub category: RecipeCategory,
    pub station: CraftingStation,
    pub ingredients: &'static [(ItemId, u32)],
    pub output: (ItemId, u32),
    pub craft_time_secs: f32,
}

pub fn all_recipes() -> &'static [Recipe] {
    use ItemId::*;
    use RecipeCategory::*;
    &[
        // Basics
        Recipe { id: "planks", name: "Hewn Planks", category: Basics, station: CraftingStation::Hand, ingredients: &[(WoodLog, 1)], output: (WoodPlank, 4), craft_time_secs: 0.4 },
        Recipe { id: "sticks", name: "Branch Sticks", category: Basics, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 1)], output: (Stick, 4), craft_time_secs: 0.3 },
        Recipe { id: "torch", name: "Pine Torch", category: Basics, station: CraftingStation::Hand, ingredients: &[(Stick, 2), (Coal, 1)], output: (Torch, 4), craft_time_secs: 0.5 },
        Recipe { id: "bandage", name: "Linen Bandage", category: Basics, station: CraftingStation::Hand, ingredients: &[(Fiber, 3)], output: (Bandage, 1), craft_time_secs: 0.8 },
        Recipe { id: "arrow", name: "Feathered Arrows", category: Combat, station: CraftingStation::Hand, ingredients: &[(Stick, 2), (Stone, 1), (Fiber, 1)], output: (Arrow, 8), craft_time_secs: 0.6 },
        // Stations
        Recipe { id: "bench", name: "Crafting Bench", category: Furniture, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 6)], output: (ItemId::CraftingBench, 1), craft_time_secs: 1.0 },
        Recipe { id: "campfire", name: "Campfire", category: Furniture, station: CraftingStation::Hand, ingredients: &[(WoodLog, 3), (Stone, 5)], output: (ItemId::Campfire, 1), craft_time_secs: 0.8 },
        Recipe { id: "furnace", name: "Stone Furnace", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 12)], output: (ItemId::Furnace, 1), craft_time_secs: 1.4 },
        // Tools
        Recipe { id: "wood_axe", name: "Timber Axe", category: Tools, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 3), (Stick, 2)], output: (WoodAxe, 1), craft_time_secs: 0.8 },
        Recipe { id: "stone_axe", name: "Stone Axe", category: Tools, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 3), (Stick, 2)], output: (StoneAxe, 1), craft_time_secs: 1.0 },
        Recipe { id: "iron_axe", name: "Iron Axe", category: Tools, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 3), (Stick, 2)], output: (IronAxe, 1), craft_time_secs: 1.4 },
        Recipe { id: "wood_pick", name: "Wood Pickaxe", category: Tools, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 3), (Stick, 2)], output: (WoodPickaxe, 1), craft_time_secs: 0.8 },
        Recipe { id: "stone_pick", name: "Stone Pickaxe", category: Tools, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 3), (Stick, 2)], output: (StonePickaxe, 1), craft_time_secs: 1.0 },
        Recipe { id: "iron_pick", name: "Iron Pickaxe", category: Tools, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 3), (Stick, 2)], output: (IronPickaxe, 1), craft_time_secs: 1.4 },
        Recipe { id: "shovel", name: "Stone Shovel", category: Tools, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 2), (Stick, 2)], output: (StoneShovel, 1), craft_time_secs: 0.8 },
        Recipe { id: "hoe", name: "Garden Hoe", category: Tools, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 2), (Stick, 2)], output: (Hoe, 1), craft_time_secs: 0.8 },
        Recipe { id: "rod", name: "Fishing Rod", category: Tools, station: CraftingStation::Hand, ingredients: &[(Stick, 3), (Fiber, 2)], output: (FishingRod, 1), craft_time_secs: 0.9 },
        // Weapons & armor
        Recipe { id: "spear", name: "Wood Spear", category: Combat, station: CraftingStation::Hand, ingredients: &[(Stick, 3), (Stone, 1)], output: (WoodSpear, 1), craft_time_secs: 0.9 },
        Recipe { id: "stone_sword", name: "Stone Blade", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 4), (Stick, 1)], output: (StoneSword, 1), craft_time_secs: 1.2 },
        Recipe { id: "iron_sword", name: "Iron Longsword", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 4), (Stick, 1)], output: (IronSword, 1), craft_time_secs: 1.6 },
        Recipe { id: "bow", name: "Hunting Bow", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(Stick, 4), (Fiber, 4)], output: (HuntingBow, 1), craft_time_secs: 1.5 },
        Recipe { id: "leather_tunic", name: "Leather Tunic", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(Leather, 6)], output: (LeatherTunic, 1), craft_time_secs: 1.5 },
        Recipe { id: "leather_cap", name: "Leather Cap", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(Leather, 3)], output: (LeatherCap, 1), craft_time_secs: 1.0 },
        Recipe { id: "iron_chest", name: "Iron Cuirass", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 8)], output: (IronChestplate, 1), craft_time_secs: 2.0 },
        Recipe { id: "iron_helm", name: "Iron Helm", category: Combat, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 5)], output: (IronHelm, 1), craft_time_secs: 1.5 },
        // Building
        Recipe { id: "wall_wood", name: "Timber Wall", category: Building, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 4)], output: (WallWood, 2), craft_time_secs: 0.6 },
        Recipe { id: "wall_stone", name: "Stone Wall", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 6)], output: (WallStone, 2), craft_time_secs: 0.8 },
        Recipe { id: "window_wood", name: "Windowed Wall", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 4), (GlassPane, 1)], output: (WindowWood, 1), craft_time_secs: 0.9 },
        Recipe { id: "floor_wood", name: "Timber Floor", category: Building, station: CraftingStation::Hand, ingredients: &[(WoodPlank, 4)], output: (FloorWood, 2), craft_time_secs: 0.5 },
        Recipe { id: "floor_stone", name: "Stone Flagstone", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(Stone, 5)], output: (FloorStone, 2), craft_time_secs: 0.7 },
        Recipe { id: "roof_thatch", name: "Thatch Roof", category: Building, station: CraftingStation::Hand, ingredients: &[(Fiber, 6), (Stick, 2)], output: (RoofThatch, 2), craft_time_secs: 0.7 },
        Recipe { id: "roof_wood", name: "Shingle Roof", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 6)], output: (RoofWood, 2), craft_time_secs: 0.8 },
        Recipe { id: "door_wood", name: "Oak Door", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 6)], output: (DoorWood, 1), craft_time_secs: 0.8 },
        Recipe { id: "stairs_wood", name: "Timber Stairs", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 6)], output: (StairsWood, 1), craft_time_secs: 0.8 },
        Recipe { id: "bridge", name: "Bridge Span", category: Building, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 8), (WoodLog, 2)], output: (BridgePlank, 1), craft_time_secs: 1.0 },
        Recipe { id: "fence", name: "Timber Fence", category: Building, station: CraftingStation::Hand, ingredients: &[(Stick, 4), (WoodPlank, 2)], output: (FenceWood, 2), craft_time_secs: 0.5 },
        // Furniture
        Recipe { id: "chest", name: "Storage Chest", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 8)], output: (StorageChest, 1), craft_time_secs: 1.0 },
        Recipe { id: "bed", name: "Traveler Bed", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 4), (Wool, 3)], output: (WoodenBed, 1), craft_time_secs: 1.4 },
        Recipe { id: "lantern", name: "Iron Lantern", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(IronIngot, 1), (GlassPane, 1), (Coal, 1)], output: (Lantern, 1), craft_time_secs: 0.9 },
        Recipe { id: "table", name: "Oak Table", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 6)], output: (TableWood, 1), craft_time_secs: 0.8 },
        Recipe { id: "chair", name: "Oak Chair", category: Furniture, station: CraftingStation::CraftingBench, ingredients: &[(WoodPlank, 3), (Stick, 2)], output: (ChairWood, 1), craft_time_secs: 0.6 },
        Recipe { id: "farm_plot", name: "Tilled Farm Plot", category: Furniture, station: CraftingStation::Hand, ingredients: &[(WoodLog, 1), (Fiber, 2)], output: (FarmPlotItem, 1), craft_time_secs: 0.5 },
        // Cooking
        Recipe { id: "cook_meat", name: "Roasted Meat", category: Cooking, station: CraftingStation::Campfire, ingredients: &[(RawMeat, 1)], output: (CookedMeat, 1), craft_time_secs: 4.0 },
        Recipe { id: "cook_fish", name: "Grilled Fish", category: Cooking, station: CraftingStation::Campfire, ingredients: &[(RawFish, 1)], output: (CookedFish, 1), craft_time_secs: 3.5 },
        Recipe { id: "bread", name: "Hearth Bread", category: Cooking, station: CraftingStation::Campfire, ingredients: &[(Wheat, 3)], output: (Bread, 1), craft_time_secs: 3.5 },
        Recipe { id: "jam", name: "Berry Preserve", category: Cooking, station: CraftingStation::Campfire, ingredients: &[(Berries, 4)], output: (BerryJam, 1), craft_time_secs: 3.0 },
        // Smelting
        Recipe { id: "smelt_copper", name: "Copper Ingot", category: Smelting, station: CraftingStation::Furnace, ingredients: &[(CopperOre, 1)], output: (CopperIngot, 1), craft_time_secs: 4.5 },
        Recipe { id: "smelt_iron", name: "Iron Ingot", category: Smelting, station: CraftingStation::Furnace, ingredients: &[(IronOre, 1)], output: (IronIngot, 1), craft_time_secs: 5.5 },
        Recipe { id: "smelt_gold", name: "Gold Ingot", category: Smelting, station: CraftingStation::Furnace, ingredients: &[(GoldOre, 1)], output: (GoldIngot, 1), craft_time_secs: 6.5 },
        Recipe { id: "smelt_glass", name: "Glass Pane", category: Smelting, station: CraftingStation::Furnace, ingredients: &[(Stone, 2)], output: (GlassPane, 1), craft_time_secs: 4.0 },
    ]
}

pub fn can_craft(recipe: &Recipe, inv: &Inventory, available_stations: &[CraftingStation], creative: bool) -> bool {
    if creative {
        return true;
    }
    if recipe.station != CraftingStation::Hand && !available_stations.contains(&recipe.station) {
        return false;
    }
    recipe
        .ingredients
        .iter()
        .all(|&(item, count)| inv.count_item(item) >= count)
}

/// Immediately crafts `recipe` into `inv` when station and ingredient checks pass.
pub fn craft_instant(
    recipe: &Recipe,
    inv: &mut Inventory,
    available_stations: &[CraftingStation],
    creative: bool,
) -> Result<(ItemId, u32), &'static str> {
    if !creative && recipe.station != CraftingStation::Hand && !available_stations.contains(&recipe.station) {
        return Err("Required crafting station not nearby");
    }
    if !creative {
        for &(item, count) in recipe.ingredients {
            if inv.count_item(item) < count {
                return Err("Missing required ingredients");
            }
        }
        for &(item, count) in recipe.ingredients {
            inv.remove_item(item, count);
        }
    }
    let overflow = inv.add_item(recipe.output.0, recipe.output.1);
    if overflow > 0 && !creative {
        // Inventory full; refund ingredients safely.
        for &(item, count) in recipe.ingredients {
            inv.add_item(item, count);
        }
        return Err("Inventory full");
    }
    Ok(recipe.output)
}

/// Active timed cooking/smelting job running inside a campfire or furnace.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProcessingQueue {
    pub station: CraftingStation,
    pub fuel_remaining: f32,
    pub active_recipe_id: Option<String>,
    pub progress_secs: f32,
    pub required_secs: f32,
    pub completed: Vec<(ItemId, u32)>,
}

impl ProcessingQueue {
    pub fn new(station: CraftingStation) -> Self {
        Self {
            station,
            fuel_remaining: 0.0,
            active_recipe_id: None,
            progress_secs: 0.0,
            required_secs: 1.0,
            completed: Vec::new(),
        }
    }

    pub fn add_fuel(&mut self, item: ItemId) -> bool {
        let secs = item.def().fuel_seconds;
        if secs <= 0.0 {
            return false;
        }
        self.fuel_remaining += secs;
        true
    }

    pub fn start_job(&mut self, recipe: &Recipe) -> bool {
        if recipe.station != self.station || self.active_recipe_id.is_some() {
            return false;
        }
        self.active_recipe_id = Some(recipe.id.to_string());
        self.progress_secs = 0.0;
        self.required_secs = recipe.craft_time_secs.max(0.5);
        true
    }

    pub fn tick(&mut self, dt: f32) {
        if self.active_recipe_id.is_none() || self.fuel_remaining <= 0.0 {
            return;
        }
        let step = dt.min(self.fuel_remaining);
        self.fuel_remaining -= step;
        self.progress_secs += step;
        if self.progress_secs >= self.required_secs {
            if let Some(id) = self.active_recipe_id.take() {
                if let Some(recipe) = all_recipes().iter().find(|r| r.id == id) {
                    self.completed.push(recipe.output);
                }
            }
            self.progress_secs = 0.0;
        }
    }
}
