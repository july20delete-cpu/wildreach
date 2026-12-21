//! Items, tool tiers, armor, weapons, consumables, durability, hotbar, and backpack inventory.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ItemId {
    // Raw materials
    WoodLog,
    WoodPlank,
    Stick,
    Stone,
    Fiber,
    Coal,
    CopperOre,
    IronOre,
    GoldOre,
    Crystal,
    CopperIngot,
    IronIngot,
    GoldIngot,
    Leather,
    Wool,
    Bone,
    GlassPane,
    Clay,
    // Seeds & crops
    WheatSeed,
    CarrotSeed,
    BerrySeed,
    FlaxSeed,
    Wheat,
    Carrot,
    Berries,
    Flax,
    // Food & consumables
    RawMeat,
    CookedMeat,
    RawFish,
    CookedFish,
    Bread,
    BerryJam,
    Bandage,
    // Tools
    WoodAxe,
    StoneAxe,
    IronAxe,
    WoodPickaxe,
    StonePickaxe,
    IronPickaxe,
    StoneShovel,
    FishingRod,
    Hoe,
    Torch,
    // Weapons
    WoodSpear,
    StoneSword,
    IronSword,
    HuntingBow,
    Arrow,
    // Armor
    LeatherCap,
    LeatherTunic,
    LeatherLeggings,
    LeatherBoots,
    IronHelm,
    IronChestplate,
    IronGreaves,
    IronBoots,
    // Building & furniture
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
    FarmPlotItem,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemCategory {
    Resource,
    Food,
    Tool,
    Weapon,
    Armor,
    Seed,
    Building,
    Furniture,
    Medical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArmorSlot {
    Head = 0,
    Chest = 1,
    Legs = 2,
    Boots = 3,
}

#[derive(Clone, Copy, Debug)]
pub struct ItemDef {
    pub id: ItemId,
    pub name: &'static str,
    pub category: ItemCategory,
    pub max_stack: u32,
    pub max_durability: u32,
    pub tool_tier: u8,
    pub damage: f32,
    pub armor_defense: f32,
    pub armor_slot: Option<ArmorSlot>,
    pub nutrition: f32,
    pub heal: f32,
    pub fuel_seconds: f32,
    pub icon_color: [f32; 3],
}

impl ItemId {
    pub fn def(self) -> ItemDef {
        use ItemCategory::*;
        use ItemId::*;
        let make = |name, category, max_stack, icon_color| ItemDef {
            id: self,
            name,
            category,
            max_stack,
            max_durability: 0,
            tool_tier: 0,
            damage: 4.0,
            armor_defense: 0.0,
            armor_slot: None,
            nutrition: 0.0,
            heal: 0.0,
            fuel_seconds: 0.0,
            icon_color,
        };
        match self {
            WoodLog => ItemDef { fuel_seconds: 14.0, ..make("Timber Log", Resource, 64, [0.46, 0.29, 0.14]) },
            WoodPlank => ItemDef { fuel_seconds: 8.0, ..make("Hewn Plank", Resource, 64, [0.64, 0.45, 0.24]) },
            Stick => ItemDef { fuel_seconds: 4.0, ..make("Branch Stick", Resource, 64, [0.54, 0.36, 0.20]) },
            Stone => make("Granite Stone", Resource, 64, [0.50, 0.51, 0.53]),
            Fiber => make("Plant Fiber", Resource, 64, [0.46, 0.62, 0.22]),
            Coal => ItemDef { fuel_seconds: 40.0, ..make("Coal Lump", Resource, 64, [0.16, 0.16, 0.18]) },
            CopperOre => make("Copper Ore", Resource, 64, [0.76, 0.42, 0.24]),
            IronOre => make("Iron Ore", Resource, 64, [0.62, 0.48, 0.42]),
            GoldOre => make("Gold Ore", Resource, 64, [0.92, 0.74, 0.22]),
            Crystal => make("Aether Crystal", Resource, 32, [0.36, 0.80, 0.98]),
            CopperIngot => make("Copper Ingot", Resource, 64, [0.82, 0.48, 0.26]),
            IronIngot => make("Iron Ingot", Resource, 64, [0.74, 0.76, 0.80]),
            GoldIngot => make("Gold Ingot", Resource, 64, [0.98, 0.80, 0.20]),
            Leather => make("Tanned Leather", Resource, 64, [0.48, 0.28, 0.16]),
            Wool => make("Raw Wool", Resource, 64, [0.90, 0.88, 0.84]),
            Bone => make("Animal Bone", Resource, 64, [0.84, 0.80, 0.72]),
            GlassPane => make("Glass Pane", Resource, 32, [0.72, 0.88, 0.95]),
            Clay => make("River Clay", Resource, 64, [0.58, 0.44, 0.36]),

            WheatSeed => make("Wheat Seeds", Seed, 64, [0.74, 0.66, 0.28]),
            CarrotSeed => make("Carrot Seeds", Seed, 64, [0.82, 0.48, 0.20]),
            BerrySeed => make("Berry Cuttings", Seed, 64, [0.68, 0.20, 0.36]),
            FlaxSeed => make("Flax Seeds", Seed, 64, [0.44, 0.56, 0.78]),
            Wheat => make("Wheat Sheaf", Resource, 64, [0.86, 0.72, 0.28]),
            Carrot => ItemDef { nutrition: 14.0, heal: 4.0, ..make("Wild Carrot", Food, 32, [0.92, 0.46, 0.14]) },
            Berries => ItemDef { nutrition: 10.0, heal: 3.0, ..make("Forest Berries", Food, 32, [0.78, 0.16, 0.36]) },
            Flax => make("Flax Fiber", Resource, 64, [0.58, 0.66, 0.84]),

            RawMeat => ItemDef { nutrition: 12.0, heal: 2.0, ..make("Raw Venison", Food, 16, [0.72, 0.24, 0.22]) },
            CookedMeat => ItemDef { nutrition: 34.0, heal: 16.0, ..make("Roasted Meat", Food, 16, [0.54, 0.26, 0.14]) },
            RawFish => ItemDef { nutrition: 10.0, heal: 2.0, ..make("Fresh Trout", Food, 16, [0.44, 0.62, 0.68]) },
            CookedFish => ItemDef { nutrition: 28.0, heal: 12.0, ..make("Grilled Fish", Food, 16, [0.66, 0.48, 0.28]) },
            Bread => ItemDef { nutrition: 26.0, heal: 10.0, ..make("Hearth Bread", Food, 16, [0.82, 0.62, 0.30]) },
            BerryJam => ItemDef { nutrition: 22.0, heal: 18.0, ..make("Berry Preserve", Food, 16, [0.68, 0.12, 0.28]) },
            Bandage => ItemDef { heal: 35.0, ..make("Linen Bandage", Medical, 16, [0.92, 0.88, 0.84]) },

            WoodAxe => ItemDef { max_durability: 60, tool_tier: 1, damage: 9.0, ..make("Timber Axe", Tool, 1, [0.56, 0.38, 0.20]) },
            StoneAxe => ItemDef { max_durability: 120, tool_tier: 2, damage: 13.0, ..make("Stone Axe", Tool, 1, [0.52, 0.54, 0.56]) },
            IronAxe => ItemDef { max_durability: 280, tool_tier: 3, damage: 18.0, ..make("Iron Axe", Tool, 1, [0.74, 0.78, 0.84]) },
            WoodPickaxe => ItemDef { max_durability: 60, tool_tier: 1, damage: 7.0, ..make("Wood Pickaxe", Tool, 1, [0.54, 0.36, 0.20]) },
            StonePickaxe => ItemDef { max_durability: 130, tool_tier: 2, damage: 11.0, ..make("Stone Pickaxe", Tool, 1, [0.50, 0.52, 0.56]) },
            IronPickaxe => ItemDef { max_durability: 300, tool_tier: 3, damage: 15.0, ..make("Iron Pickaxe", Tool, 1, [0.72, 0.76, 0.84]) },
            StoneShovel => ItemDef { max_durability: 110, tool_tier: 2, damage: 8.0, ..make("Stone Shovel", Tool, 1, [0.52, 0.50, 0.48]) },
            FishingRod => ItemDef { max_durability: 80, tool_tier: 1, ..make("Fishing Rod", Tool, 1, [0.62, 0.48, 0.26]) },
            Hoe => ItemDef { max_durability: 110, tool_tier: 1, ..make("Garden Hoe", Tool, 1, [0.56, 0.44, 0.30]) },
            Torch => ItemDef { max_durability: 180, fuel_seconds: 12.0, ..make("Pine Torch", Tool, 16, [0.98, 0.64, 0.20]) },

            WoodSpear => ItemDef { max_durability: 70, tool_tier: 1, damage: 14.0, ..make("Wood Spear", Weapon, 1, [0.58, 0.40, 0.22]) },
            StoneSword => ItemDef { max_durability: 130, tool_tier: 2, damage: 20.0, ..make("Stone Blade", Weapon, 1, [0.56, 0.58, 0.60]) },
            IronSword => ItemDef { max_durability: 320, tool_tier: 3, damage: 28.0, ..make("Iron Longsword", Weapon, 1, [0.78, 0.82, 0.88]) },
            HuntingBow => ItemDef { max_durability: 180, tool_tier: 2, damage: 24.0, ..make("Hunting Bow", Weapon, 1, [0.52, 0.32, 0.16]) },
            Arrow => make("Feathered Arrow", Weapon, 64, [0.78, 0.74, 0.64]),

            LeatherCap => ItemDef { max_durability: 90, armor_defense: 4.0, armor_slot: Some(ArmorSlot::Head), ..make("Leather Cap", Armor, 1, [0.52, 0.32, 0.18]) },
            LeatherTunic => ItemDef { max_durability: 120, armor_defense: 8.0, armor_slot: Some(ArmorSlot::Chest), ..make("Leather Tunic", Armor, 1, [0.50, 0.30, 0.16]) },
            LeatherLeggings => ItemDef { max_durability: 105, armor_defense: 6.0, armor_slot: Some(ArmorSlot::Legs), ..make("Leather Leggings", Armor, 1, [0.46, 0.28, 0.15]) },
            LeatherBoots => ItemDef { max_durability: 95, armor_defense: 3.0, armor_slot: Some(ArmorSlot::Boots), ..make("Leather Boots", Armor, 1, [0.42, 0.24, 0.14]) },
            IronHelm => ItemDef { max_durability: 240, armor_defense: 9.0, armor_slot: Some(ArmorSlot::Head), ..make("Iron Helm", Armor, 1, [0.74, 0.78, 0.84]) },
            IronChestplate => ItemDef { max_durability: 320, armor_defense: 16.0, armor_slot: Some(ArmorSlot::Chest), ..make("Iron Cuirass", Armor, 1, [0.72, 0.76, 0.82]) },
            IronGreaves => ItemDef { max_durability: 280, armor_defense: 12.0, armor_slot: Some(ArmorSlot::Legs), ..make("Iron Greaves", Armor, 1, [0.68, 0.72, 0.78]) },
            IronBoots => ItemDef { max_durability: 250, armor_defense: 7.0, armor_slot: Some(ArmorSlot::Boots), ..make("Iron Boots", Armor, 1, [0.64, 0.68, 0.74]) },

            WallWood => make("Timber Wall", Building, 32, [0.58, 0.40, 0.22]),
            WallStone => make("Stone Wall", Building, 32, [0.50, 0.52, 0.54]),
            WindowWood => make("Windowed Wall", Building, 32, [0.64, 0.52, 0.36]),
            FloorWood => make("Timber Floor", Building, 32, [0.54, 0.36, 0.19]),
            FloorStone => make("Stone Flagstone", Building, 32, [0.46, 0.48, 0.50]),
            RoofThatch => make("Thatch Roof", Building, 32, [0.72, 0.58, 0.26]),
            RoofWood => make("Shingle Roof", Building, 32, [0.38, 0.24, 0.16]),
            DoorWood => make("Oak Door", Building, 16, [0.46, 0.28, 0.14]),
            StairsWood => make("Timber Stairs", Building, 24, [0.56, 0.38, 0.20]),
            BridgePlank => make("Bridge Span", Building, 24, [0.52, 0.36, 0.20]),
            FenceWood => make("Timber Fence", Building, 32, [0.54, 0.38, 0.22]),
            Campfire => make("Campfire", Furniture, 8, [0.96, 0.52, 0.16]),
            Furnace => make("Stone Furnace", Furniture, 4, [0.42, 0.40, 0.40]),
            CraftingBench => make("Crafting Bench", Furniture, 4, [0.62, 0.42, 0.22]),
            StorageChest => make("Storage Chest", Furniture, 8, [0.52, 0.34, 0.18]),
            WoodenBed => make("Traveler Bed", Furniture, 4, [0.76, 0.24, 0.22]),
            Lantern => make("Iron Lantern", Furniture, 16, [0.98, 0.80, 0.34]),
            TableWood => make("Oak Table", Furniture, 8, [0.58, 0.40, 0.22]),
            ChairWood => make("Oak Chair", Furniture, 8, [0.54, 0.36, 0.20]),
            FarmPlotItem => make("Tilled Farm Plot", Furniture, 16, [0.38, 0.24, 0.14]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    pub item: ItemId,
    pub count: u32,
    pub durability: Option<u32>,
}

impl ItemStack {
    pub fn new(item: ItemId, count: u32) -> Self {
        let def = item.def();
        let durability = if def.max_durability > 0 {
            Some(def.max_durability)
        } else {
            None
        };
        Self {
            item,
            count: count.min(def.max_stack.max(1)),
            durability,
        }
    }

    pub fn damage_durability(&mut self, amount: u32) -> bool {
        if let Some(d) = self.durability.as_mut() {
            *d = d.saturating_sub(amount);
            return *d == 0;
        }
        false
    }
}

pub const HOTBAR_SIZE: usize = 9;
pub const BACKPACK_SIZE: usize = 27;
pub const TOTAL_SLOTS: usize = HOTBAR_SIZE + BACKPACK_SIZE;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    pub slots: Vec<Option<ItemStack>>,
    pub armor: [Option<ItemStack>; 4],
    pub selected_hotbar: usize,
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new_starter()
    }
}

impl Inventory {
    pub fn empty() -> Self {
        Self {
            slots: vec![None; TOTAL_SLOTS],
            armor: [None, None, None, None],
            selected_hotbar: 0,
        }
    }

    /// Sensible starting gear so players can immediately chop, mine, fish, eat, build, and explore.
    pub fn new_starter() -> Self {
        let mut inv = Self::empty();
        inv.slots[0] = Some(ItemStack::new(ItemId::StoneAxe, 1));
        inv.slots[1] = Some(ItemStack::new(ItemId::StonePickaxe, 1));
        inv.slots[2] = Some(ItemStack::new(ItemId::WoodSpear, 1));
        inv.slots[3] = Some(ItemStack::new(ItemId::Torch, 4));
        inv.slots[4] = Some(ItemStack::new(ItemId::Berries, 8));
        inv.slots[5] = Some(ItemStack::new(ItemId::WallWood, 8));
        inv.slots[6] = Some(ItemStack::new(ItemId::FloorWood, 8));
        inv.slots[7] = Some(ItemStack::new(ItemId::Campfire, 1));
        inv.slots[8] = Some(ItemStack::new(ItemId::Hoe, 1));
        inv.add_item(ItemId::WoodLog, 12);
        inv.add_item(ItemId::Stone, 10);
        inv.add_item(ItemId::WheatSeed, 6);
        inv.add_item(ItemId::CarrotSeed, 4);
        inv.add_item(ItemId::FishingRod, 1);
        inv.add_item(ItemId::Bandage, 2);
        inv.armor[ArmorSlot::Chest as usize] = Some(ItemStack::new(ItemId::LeatherTunic, 1));
        inv
    }

    pub fn active_item(&self) -> Option<&ItemStack> {
        self.slots
            .get(self.selected_hotbar.min(HOTBAR_SIZE - 1))
            .and_then(|s| s.as_ref())
    }

    pub fn active_item_mut(&mut self) -> Option<&mut ItemStack> {
        let idx = self.selected_hotbar.min(HOTBAR_SIZE - 1);
        self.slots.get_mut(idx).and_then(|s| s.as_mut())
    }

    pub fn count_item(&self, item: ItemId) -> u32 {
        self.slots
            .iter()
            .filter_map(|s| s.as_ref())
            .filter(|s| s.item == item)
            .map(|s| s.count)
            .sum()
    }

    /// Inserts up to `count` items, returning overflow that could not fit.
    pub fn add_item(&mut self, item: ItemId, mut count: u32) -> u32 {
        let def = item.def();
        if def.max_stack > 1 {
            for slot in self.slots.iter_mut().flatten() {
                if slot.item == item && slot.count < def.max_stack {
                    let take = (def.max_stack - slot.count).min(count);
                    slot.count += take;
                    count -= take;
                    if count == 0 {
                        return 0;
                    }
                }
            }
        }
        for slot in self.slots.iter_mut() {
            if slot.is_none() {
                let take = def.max_stack.min(count);
                *slot = Some(ItemStack::new(item, take));
                count -= take;
                if count == 0 {
                    return 0;
                }
            }
        }
        count
    }

    /// Removes `count` items atomically (returns `false` without mutating if insufficient).
    pub fn remove_item(&mut self, item: ItemId, count: u32) -> bool {
        if self.count_item(item) < count {
            return false;
        }
        let mut remaining = count;
        for slot in self.slots.iter_mut() {
            if remaining == 0 {
                break;
            }
            if let Some(stack) = slot.as_mut() {
                if stack.item == item {
                    let take = stack.count.min(remaining);
                    stack.count -= take;
                    remaining -= take;
                    if stack.count == 0 {
                        *slot = None;
                    }
                }
            }
        }
        true
    }

    /// Swaps two inventory slots (drag/drop or quick equip).
    pub fn swap_slots(&mut self, a: usize, b: usize) {
        if a < self.slots.len() && b < self.slots.len() {
            self.slots.swap(a, b);
        }
    }

    /// Equips an armor item from `slot_idx`, returning any previous piece into that slot.
    pub fn equip_armor(&mut self, slot_idx: usize) -> bool {
        let Some(Some(stack)) = self.slots.get(slot_idx).cloned() else {
            return false;
        };
        let Some(armor_slot) = stack.item.def().armor_slot else {
            return false;
        };
        let prev = self.armor[armor_slot as usize].replace(stack);
        self.slots[slot_idx] = prev;
        true
    }

    /// Total flat armor damage mitigation factor (`0.0 .. 0.72`).
    pub fn armor_mitigation(&self) -> f32 {
        let total_def: f32 = self
            .armor
            .iter()
            .filter_map(|s| s.as_ref())
            .map(|s| s.item.def().armor_defense)
            .sum();
        (total_def / (total_def + 42.0)).clamp(0.0, 0.72)
    }

    /// Applies wear to currently equipped armor pieces on incoming hit.
    pub fn wear_armor(&mut self, damage: f32) {
        let wear = (damage * 0.25).ceil().max(1.0) as u32;
        for slot in &mut self.armor {
            if let Some(stack) = slot.as_mut() {
                if stack.damage_durability(wear) {
                    *slot = None;
                }
            }
        }
    }

    /// Consumes active tool durability; removes broken tool when it hits 0.
    pub fn wear_active_tool(&mut self, amount: u32) -> bool {
        let idx = self.selected_hotbar.min(HOTBAR_SIZE - 1);
        let mut broke = false;
        if let Some(Some(stack)) = self.slots.get_mut(idx) {
            if stack.durability.is_some() {
                broke = stack.damage_durability(amount);
                if broke {
                    self.slots[idx] = None;
                }
            }
        }
        broke
    }

    /// Finds and consumes the first edible or healing item in hotbar/backpack.
    pub fn consume_quick_food(&mut self) -> Option<ItemDef> {
        let idx = (0..self.slots.len()).find(|&i| {
            self.slots[i]
                .as_ref()
                .map(|s| {
                    let d = s.item.def();
                    d.nutrition > 0.0 || d.heal > 0.0
                })
                .unwrap_or(false)
        })?;
        let def = self.slots[idx]?.item.def();
        if let Some(stack) = self.slots[idx].as_mut() {
            stack.count -= 1;
            if stack.count == 0 {
                self.slots[idx] = None;
            }
        }
        Some(def)
    }
}
