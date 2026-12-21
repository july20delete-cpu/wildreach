//! Farming system: tilling, planting crops, hydration from rain/water, growth stages, and harvesting.

use serde::{Deserialize, Serialize};

use crate::player::inventory::{Inventory, ItemId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CropKind {
    Wheat,
    Carrot,
    Berries,
    Flax,
}

impl CropKind {
    pub fn from_seed(item: ItemId) -> Option<Self> {
        match item {
            ItemId::WheatSeed => Some(Self::Wheat),
            ItemId::CarrotSeed => Some(Self::Carrot),
            ItemId::BerrySeed => Some(Self::Berries),
            ItemId::FlaxSeed => Some(Self::Flax),
            _ => None,
        }
    }

    pub fn harvest_items(self) -> Vec<(ItemId, u32)> {
        match self {
            CropKind::Wheat => vec![(ItemId::Wheat, 3), (ItemId::WheatSeed, 2)],
            CropKind::Carrot => vec![(ItemId::Carrot, 3), (ItemId::CarrotSeed, 2)],
            CropKind::Berries => vec![(ItemId::Berries, 4), (ItemId::BerrySeed, 1)],
            CropKind::Flax => vec![(ItemId::Flax, 3), (ItemId::FlaxSeed, 2)],
        }
    }

    pub fn full_growth_seconds(self) -> f32 {
        match self {
            CropKind::Wheat => 140.0,
            CropKind::Carrot => 110.0,
            CropKind::Berries => 160.0,
            CropKind::Flax => 125.0,
        }
    }

    pub fn color(self) -> [f32; 3] {
        match self {
            CropKind::Wheat => [0.88, 0.72, 0.22],
            CropKind::Carrot => [0.92, 0.44, 0.14],
            CropKind::Berries => [0.68, 0.16, 0.36],
            CropKind::Flax => [0.46, 0.60, 0.90],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FarmPlot {
    pub id: u64,
    pub position: [f32; 3],
    pub crop: Option<CropKind>,
    /// Growth progress in `[0.0, 1.0]`.
    pub growth: f32,
    /// Soil moisture in `[0.0, 1.0]`.
    pub hydration: f32,
}

impl FarmPlot {
    pub fn is_mature(&self) -> bool {
        self.crop.is_some() && self.growth >= 1.0
    }
}

#[derive(Clone, Debug, Default)]
pub struct FarmingSystem {
    pub plots: Vec<FarmPlot>,
    pub next_id: u64,
}

impl FarmingSystem {
    pub fn new() -> Self {
        Self {
            plots: Vec::new(),
            next_id: 1,
        }
    }

    pub fn load(&mut self, plots: Vec<FarmPlot>) {
        self.next_id = plots.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.plots = plots;
    }

    pub fn add_plot(&mut self, position: [f32; 3]) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.plots.push(FarmPlot {
            id,
            position,
            crop: None,
            growth: 0.0,
            hydration: 0.45,
        });
        id
    }

    pub fn plant(&mut self, plot_id: u64, seed_item: ItemId, inv: &mut Inventory, creative: bool) -> Result<(), &'static str> {
        let crop = CropKind::from_seed(seed_item).ok_or("Not a valid seed")?;
        if !creative && inv.count_item(seed_item) == 0 {
            return Err("No seeds remaining");
        }
        let plot = self.plots.iter_mut().find(|p| p.id == plot_id).ok_or("Plot not found")?;
        if plot.crop.is_some() {
            return Err("Plot already planted");
        }
        if !creative {
            inv.remove_item(seed_item, 1);
        }
        plot.crop = Some(crop);
        plot.growth = 0.0;
        Ok(())
    }

    pub fn water_plot(&mut self, plot_id: u64) {
        if let Some(plot) = self.plots.iter_mut().find(|p| p.id == plot_id) {
            plot.hydration = 1.0;
        }
    }

    pub fn harvest(&mut self, plot_id: u64, inv: &mut Inventory) -> Option<Vec<(ItemId, u32)>> {
        let plot = self.plots.iter_mut().find(|p| p.id == plot_id)?;
        if !plot.is_mature() {
            return None;
        }
        let crop = plot.crop.take()?;
        plot.growth = 0.0;
        let drops = crop.harvest_items();
        for &(item, count) in &drops {
            inv.add_item(item, count);
        }
        Some(drops)
    }

    pub fn tick(&mut self, dt: f32, raining: bool, daylight_factor: f32) {
        let sun_bonus = 0.35 + daylight_factor.clamp(0.0, 1.0) * 0.95;
        for plot in &mut self.plots {
            if raining {
                plot.hydration = (plot.hydration + dt * 0.16).min(1.0);
            } else {
                plot.hydration = (plot.hydration - dt * 0.008).max(0.0);
            }
            if let Some(crop) = plot.crop {
                if plot.growth < 1.0 {
                    let wet_bonus = 0.25 + plot.hydration * 1.1;
                    plot.growth = (plot.growth + dt * sun_bonus * wet_bonus / crop.full_growth_seconds()).min(1.0);
                }
            }
        }
    }
}
