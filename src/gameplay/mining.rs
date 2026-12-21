//! Resource gathering: wood chopping, ore mining, terrain excavation, foraging, and fishing.

use crate::player::inventory::{Inventory, ItemId};
use crate::world::biomes::hash_u64;
use crate::world::structures::{RockInstance, TreeInstance};
use crate::world::terrain::{OreKind, TerrainEdit, TerrainEditKind};

#[derive(Clone, Debug)]
pub struct HarvestOutcome {
    pub items_gained: Vec<(ItemId, u32)>,
    pub xp_gained: u32,
    pub tool_broke: bool,
    pub node_depleted: bool,
    pub terrain_edit: Option<TerrainEdit>,
}

/// Harvests wood, sticks, fiber, and sapling seeds from a tree trunk.
pub fn chop_tree(tree: &TreeInstance, inv: &mut Inventory, creative: bool) -> HarvestOutcome {
    let tier = inv
        .active_item()
        .map(|s| s.item.def().tool_tier)
        .unwrap_or(0);
    let log_yield = (2 + tier as u32).min(tree.harvestable_wood.max(2));
    let mut items = vec![(ItemId::WoodLog, log_yield), (ItemId::Stick, 2)];
    if (tree.id & 3) == 0 {
        items.push((ItemId::Fiber, 2));
    }
    for &(item, count) in &items {
        inv.add_item(item, count);
    }
    let tool_broke = if creative { false } else { inv.wear_active_tool(1) };
    HarvestOutcome {
        items_gained: items,
        xp_gained: 8,
        tool_broke,
        node_depleted: true,
        terrain_edit: None,
    }
}

/// Mines a boulder or ore deposit into stone and mineral ores.
pub fn mine_rock(rock: &RockInstance, inv: &mut Inventory, creative: bool) -> HarvestOutcome {
    let tier = inv
        .active_item()
        .map(|s| s.item.def().tool_tier)
        .unwrap_or(0);
    let base_stone = (2 + tier as u32).min(rock.harvestable_stone.max(2));
    let mut items = vec![(ItemId::Stone, base_stone)];
    match rock.ore {
        OreKind::Stone => {}
        OreKind::Coal => items.push((ItemId::Coal, 2 + tier as u32)),
        OreKind::Copper => items.push((ItemId::CopperOre, 1 + tier as u32)),
        OreKind::Iron if tier >= 1 => items.push((ItemId::IronOre, 1 + tier as u32)),
        OreKind::Gold if tier >= 2 => items.push((ItemId::GoldOre, 1 + tier as u32)),
        OreKind::Crystal if tier >= 2 => items.push((ItemId::Crystal, 1)),
        _ => {}
    }
    for &(item, count) in &items {
        inv.add_item(item, count);
    }
    let tool_broke = if creative { false } else { inv.wear_active_tool(2) };
    HarvestOutcome {
        items_gained: items,
        xp_gained: 12,
        tool_broke,
        node_depleted: true,
        terrain_edit: None,
    }
}

/// Excavates smooth underground caves or surface trenches using a spherical terrain edit delta.
pub fn excavate_terrain(
    hit_pos: [f32; 3],
    radius: f32,
    inv: &mut Inventory,
    creative: bool,
) -> HarvestOutcome {
    let ore = if hit_pos[1] < -12.0 {
        ItemId::IronOre
    } else if hit_pos[1] < 0.0 {
        ItemId::Coal
    } else {
        ItemId::Stone
    };
    let items = vec![(ItemId::Stone, 2), (ore, 1)];
    for &(item, count) in &items {
        inv.add_item(item, count);
    }
    let tool_broke = if creative { false } else { inv.wear_active_tool(1) };
    HarvestOutcome {
        items_gained: items,
        xp_gained: 4,
        tool_broke,
        node_depleted: false,
        terrain_edit: Some(TerrainEdit {
            kind: TerrainEditKind::DigSphere,
            center: hit_pos,
            radius: radius.clamp(1.2, 3.8),
            strength: 0.9,
        }),
    }
}

/// Casts a fishing line into water and resolves a probabilistic catch.
pub fn attempt_fish(seed: u64, inv: &mut Inventory, over_water: bool, creative: bool) -> Result<Vec<(ItemId, u32)>, &'static str> {
    if !over_water {
        return Err("Cast into a river, lake, or ocean");
    }
    let has_rod = creative
        || inv
            .active_item()
            .map(|s| s.item == ItemId::FishingRod)
            .unwrap_or(false);
    if !has_rod {
        return Err("Equip a Fishing Rod first");
    }
    let roll = hash_u64(seed ^ 0xF154_C47C) % 100;
    let loot = if roll < 72 {
        vec![(ItemId::RawFish, 1)]
    } else if roll < 88 {
        vec![(ItemId::RawFish, 2)]
    } else if roll < 95 {
        vec![(ItemId::Clay, 2)]
    } else {
        vec![(ItemId::Crystal, 1)]
    };
    for &(item, count) in &loot {
        inv.add_item(item, count);
    }
    if !creative {
        inv.wear_active_tool(1);
    }
    Ok(loot)
}
