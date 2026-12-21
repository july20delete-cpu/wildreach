//! Survival statistics: health, hunger, stamina, oxygen, body temperature, and game-mode rules.

use serde::{Deserialize, Serialize};

use crate::player::inventory::ItemDef;
use crate::save::world_save::GameMode;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurvivalStats {
    pub health: f32,
    pub max_health: f32,
    pub hunger: f32,
    pub max_hunger: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub oxygen: f32,
    pub max_oxygen: f32,
    /// Perceived body temperature in degrees Celsius (ideal ~20°C; danger < 4°C or > 38°C).
    pub ambient_temp_c: f32,
    pub body_warmth: f32,
    pub is_dead: bool,
    pub death_cause: Option<String>,
    pub hurt_flash: f32,
    pub experience: u32,
}

impl Default for SurvivalStats {
    fn default() -> Self {
        Self {
            health: 100.0,
            max_health: 100.0,
            hunger: 100.0,
            max_hunger: 100.0,
            stamina: 100.0,
            max_stamina: 100.0,
            oxygen: 100.0,
            max_oxygen: 100.0,
            ambient_temp_c: 18.0,
            body_warmth: 100.0,
            is_dead: false,
            death_cause: None,
            hurt_flash: 0.0,
            experience: 0,
        }
    }
}

impl SurvivalStats {
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        dt: f32,
        mode: GameMode,
        is_sprinting: bool,
        is_swimming_submerged: bool,
        is_moving: bool,
        ambient_temp_c: f32,
        near_campfire: bool,
        shelter_bonus: bool,
    ) {
        self.hurt_flash = (self.hurt_flash - dt * 2.8).max(0.0);
        if self.is_dead {
            return;
        }

        // Creative mode keeps vitals topped off.
        if matches!(mode, GameMode::Creative) {
            self.health = self.max_health;
            self.hunger = self.max_hunger;
            self.stamina = self.max_stamina;
            self.oxygen = self.max_oxygen;
            self.body_warmth = 100.0;
            self.ambient_temp_c = ambient_temp_c;
            return;
        }

        let drain_scale = match mode {
            GameMode::Survival => 1.0,
            GameMode::Peaceful => 0.45,
            GameMode::Exploration => 0.25,
            GameMode::Creative => 0.0,
        };

        // Temperature & warmth dynamics.
        let effective_temp = ambient_temp_c
            + if near_campfire { 18.0 } else { 0.0 }
            + if shelter_bonus { 6.0 } else { 0.0 };
        self.ambient_temp_c = effective_temp;
        let warmth_target = if effective_temp < 4.0 {
            (effective_temp + 26.0).clamp(0.0, 100.0)
        } else if effective_temp > 38.0 {
            (100.0 - (effective_temp - 38.0) * 3.5).clamp(20.0, 100.0)
        } else {
            100.0
        };
        let warmth_rate = if warmth_target < self.body_warmth { 0.08 } else { 0.22 };
        self.body_warmth += (warmth_target - self.body_warmth) * (dt * warmth_rate).clamp(0.0, 1.0);

        // Stamina drain when sprinting or swimming, regen otherwise.
        if is_sprinting && is_moving {
            self.stamina = (self.stamina - 14.0 * dt * drain_scale).max(0.0);
        } else {
            let regen = if self.hunger > 25.0 { 22.0 } else { 9.0 };
            self.stamina = (self.stamina + regen * dt).min(self.max_stamina);
        }

        // Hunger drain over time.
        let hunger_rate = 0.22 + if is_sprinting { 0.26 } else { 0.0 } + if is_moving { 0.06 } else { 0.0 };
        self.hunger = (self.hunger - hunger_rate * dt * drain_scale).max(0.0);

        // Underwater oxygen.
        if is_swimming_submerged {
            self.oxygen = (self.oxygen - 11.5 * dt * drain_scale).max(0.0);
            if self.oxygen <= 0.0 {
                self.apply_damage(9.0 * dt, 0.0, "Drowned");
            }
        } else {
            self.oxygen = (self.oxygen + 36.0 * dt).min(self.max_oxygen);
        }

        // Starvation, freezing, or natural recovery.
        if self.hunger <= 0.0 && matches!(mode, GameMode::Survival) {
            self.apply_damage(2.4 * dt, 0.0, "Starvation");
        } else if self.body_warmth < 15.0 && matches!(mode, GameMode::Survival) {
            self.apply_damage(1.8 * dt, 0.0, "Hypothermia");
        } else if self.hunger > 70.0 && self.health < self.max_health {
            self.health = (self.health + 1.8 * dt).min(self.max_health);
        }
    }

    pub fn apply_damage(&mut self, raw_damage: f32, armor_mitigation: f32, cause: &str) -> f32 {
        if self.is_dead || raw_damage <= 0.0 {
            return 0.0;
        }
        let actual = raw_damage * (1.0 - armor_mitigation.clamp(0.0, 0.72));
        self.health = (self.health - actual).max(0.0);
        if actual >= 1.5 {
            self.hurt_flash = (self.hurt_flash + (actual / 25.0).clamp(0.25, 1.0)).min(1.0);
        }
        if self.health <= 0.0 {
            self.is_dead = true;
            self.death_cause = Some(cause.to_string());
        }
        actual
    }

    pub fn consume(&mut self, def: &ItemDef) {
        self.hunger = (self.hunger + def.nutrition).min(self.max_hunger);
        self.health = (self.health + def.heal).min(self.max_health);
    }

    pub fn add_xp(&mut self, amount: u32) {
        self.experience = self.experience.saturating_add(amount);
    }

    pub fn respawn(&mut self) {
        self.health = self.max_health;
        self.hunger = self.max_hunger * 0.85;
        self.stamina = self.max_stamina;
        self.oxygen = self.max_oxygen;
        self.body_warmth = 100.0;
        self.is_dead = false;
        self.death_cause = None;
        self.hurt_flash = 0.0;
    }
}
