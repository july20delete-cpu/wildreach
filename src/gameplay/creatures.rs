//! Wildlife, farm animals, hostile creatures, wandering NPCs, behaviors, animations, and hunting.

use serde::{Deserialize, Serialize};

use crate::player::inventory::{Inventory, ItemId};
use crate::save::world_save::GameMode;
use crate::world::biomes::{hash_u64, hash_to_unit_f32};
use crate::world::chunks::ChunkManager;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CreatureKind {
    // Passive wildlife
    Deer,
    Rabbit,
    // Farm animals
    Sheep,
    Chicken,
    // Hostile creatures
    Wolf,
    ShadowStalker,
    // Friendly NPC
    RangerNpc,
}

impl CreatureKind {
    pub fn display_name(self) -> &'static str {
        match self {
            CreatureKind::Deer => "Forest Deer",
            CreatureKind::Rabbit => "Meadow Rabbit",
            CreatureKind::Sheep => "Woolly Sheep",
            CreatureKind::Chicken => "Farm Hen",
            CreatureKind::Wolf => "Timber Wolf",
            CreatureKind::ShadowStalker => "Night Stalker",
            CreatureKind::RangerNpc => "Wandering Ranger",
        }
    }

    pub fn is_hostile(self) -> bool {
        matches!(self, CreatureKind::Wolf | CreatureKind::ShadowStalker)
    }

    pub fn max_health(self) -> f32 {
        match self {
            CreatureKind::Deer => 45.0,
            CreatureKind::Rabbit => 18.0,
            CreatureKind::Sheep => 35.0,
            CreatureKind::Chicken => 14.0,
            CreatureKind::Wolf => 58.0,
            CreatureKind::ShadowStalker => 92.0,
            CreatureKind::RangerNpc => 120.0,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            CreatureKind::Deer => 5.6,
            CreatureKind::Rabbit => 6.4,
            CreatureKind::Sheep => 2.5,
            CreatureKind::Chicken => 2.8,
            CreatureKind::Wolf => 5.8,
            CreatureKind::ShadowStalker => 6.5,
            CreatureKind::RangerNpc => 3.0,
        }
    }

    pub fn attack_damage(self) -> f32 {
        match self {
            CreatureKind::Wolf => 11.0,
            CreatureKind::ShadowStalker => 19.0,
            _ => 0.0,
        }
    }

    pub fn body_color(self) -> [f32; 3] {
        match self {
            CreatureKind::Deer => [0.54, 0.36, 0.20],
            CreatureKind::Rabbit => [0.76, 0.72, 0.68],
            CreatureKind::Sheep => [0.90, 0.88, 0.84],
            CreatureKind::Chicken => [0.92, 0.88, 0.80],
            CreatureKind::Wolf => [0.34, 0.36, 0.40],
            CreatureKind::ShadowStalker => [0.10, 0.08, 0.16],
            CreatureKind::RangerNpc => [0.18, 0.38, 0.22],
        }
    }

    pub fn drops(self) -> Vec<(ItemId, u32)> {
        match self {
            CreatureKind::Deer => vec![(ItemId::RawMeat, 2), (ItemId::Leather, 2)],
            CreatureKind::Rabbit => vec![(ItemId::RawMeat, 1), (ItemId::Leather, 1)],
            CreatureKind::Sheep => vec![(ItemId::RawMeat, 2), (ItemId::Wool, 2)],
            CreatureKind::Chicken => vec![(ItemId::RawMeat, 1), (ItemId::Fiber, 1)],
            CreatureKind::Wolf => vec![(ItemId::Leather, 2), (ItemId::Bone, 2)],
            CreatureKind::ShadowStalker => vec![(ItemId::Crystal, 1), (ItemId::Bone, 3)],
            CreatureKind::RangerNpc => vec![(ItemId::Bandage, 2)],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CreatureAiState {
    Idle,
    Wander,
    Flee,
    Chase,
    Attack,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreatureState {
    pub id: u64,
    pub kind: CreatureKind,
    pub position: [f32; 3],
    pub yaw: f32,
    pub health: f32,
    pub ai_state: CreatureAiState,
    pub target_pos: [f32; 3],
    pub state_timer: f32,
    pub attack_cooldown: f32,
    pub anim_phase: f32,
}

#[derive(Clone, Debug, Default)]
pub struct CreatureManager {
    pub creatures: Vec<CreatureState>,
    next_id: u64,
    spawn_timer: f32,
    rng: u64,
}

impl CreatureManager {
    pub fn new(seed: u64) -> Self {
        Self {
            creatures: Vec::new(),
            next_id: 1,
            spawn_timer: 1.5,
            rng: seed ^ 0xC2EA_702E_1234_ABCD,
        }
    }

    pub fn load(&mut self, list: Vec<CreatureState>) {
        self.next_id = list.iter().map(|c| c.id).max().unwrap_or(0) + 1;
        self.creatures = list;
    }

    fn rand01(&mut self) -> f32 {
        self.rng = hash_u64(self.rng);
        hash_to_unit_f32(self.rng)
    }

    pub fn spawn_initial_near(&mut self, player_pos: [f32; 3], chunks: &ChunkManager) {
        let initial = [
            CreatureKind::Deer,
            CreatureKind::Deer,
            CreatureKind::Rabbit,
            CreatureKind::Sheep,
            CreatureKind::Sheep,
            CreatureKind::Chicken,
            CreatureKind::RangerNpc,
        ];
        for (idx, kind) in initial.into_iter().enumerate() {
            let angle = (idx as f32 / initial.len() as f32) * std::f32::consts::TAU;
            let dist = if matches!(kind, CreatureKind::RangerNpc) {
                14.0
            } else {
                16.0 + self.rand01() * 24.0
            };
            let x = player_pos[0] + angle.cos() * dist;
            let z = player_pos[2] + angle.sin() * dist;
            let y = chunks.query_height(x, z).max(chunks.generator.sea_level + 0.5);
            self.spawn(kind, [x, y, z]);
        }
    }

    pub fn spawn(&mut self, kind: CreatureKind, pos: [f32; 3]) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        self.creatures.push(CreatureState {
            id,
            kind,
            position: pos,
            yaw: 0.0,
            health: kind.max_health(),
            ai_state: CreatureAiState::Idle,
            target_pos: pos,
            state_timer: 2.0,
            attack_cooldown: 0.0,
            anim_phase: 0.0,
        });
        id
    }

    /// Updates AI navigation, fleeing/chasing, night/storm hostile spawning, and returns total incoming player damage.
    pub fn tick(
        &mut self,
        dt: f32,
        player_pos: [f32; 3],
        is_night: bool,
        mode: GameMode,
        chunks: &ChunkManager,
    ) -> f32 {
        // Maintain healthy local ecosystem population.
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = 14.0;
            if self.creatures.len() < 18 {
                let angle = self.rand01() * std::f32::consts::TAU;
                let dist = 28.0 + self.rand01() * 34.0;
                let x = player_pos[0] + angle.cos() * dist;
                let z = player_pos[2] + angle.sin() * dist;
                let y = chunks.query_height(x, z);
                if y > chunks.generator.sea_level + 0.8 {
                    let allow_hostile = matches!(mode, GameMode::Survival);
                    let kind = if allow_hostile && is_night && self.rand01() < 0.55 {
                        if self.rand01() < 0.45 {
                            CreatureKind::ShadowStalker
                        } else {
                            CreatureKind::Wolf
                        }
                    } else {
                        let pool = [
                            CreatureKind::Deer,
                            CreatureKind::Rabbit,
                            CreatureKind::Sheep,
                            CreatureKind::Chicken,
                        ];
                        pool[(self.rng as usize) % pool.len()]
                    };
                    self.spawn(kind, [x, y, z]);
                }
            }
        }

        // Remove far creatures to conserve memory.
        self.creatures.retain(|c| {
            let dx = c.position[0] - player_pos[0];
            let dz = c.position[2] - player_pos[2];
            dx * dx + dz * dz < 140.0 * 140.0
        });

        let mut incoming_damage = 0.0;
        let hostile_allowed = matches!(mode, GameMode::Survival);

        for i in 0..self.creatures.len() {
            let (kind, pos, state) = (
                self.creatures[i].kind,
                self.creatures[i].position,
                self.creatures[i].ai_state,
            );
            let dxp = player_pos[0] - pos[0];
            let dzp = player_pos[2] - pos[2];
            let dist_player = (dxp * dxp + dzp * dzp).sqrt();
            let c = &mut self.creatures[i];
            c.attack_cooldown = (c.attack_cooldown - dt).max(0.0);
            c.state_timer -= dt;

            // Choose AI transitions.
            if kind.is_hostile() && hostile_allowed {
                if dist_player < 2.2 {
                    c.ai_state = CreatureAiState::Attack;
                    if c.attack_cooldown <= 0.0 {
                        incoming_damage += kind.attack_damage();
                        c.attack_cooldown = 1.4;
                    }
                } else if dist_player < 28.0 {
                    c.ai_state = CreatureAiState::Chase;
                    c.target_pos = player_pos;
                } else if c.state_timer <= 0.0 {
                    c.ai_state = CreatureAiState::Wander;
                    c.state_timer = 5.0;
                }
            } else if matches!(kind, CreatureKind::Deer | CreatureKind::Rabbit) && dist_player < 9.5 {
                c.ai_state = CreatureAiState::Flee;
                let nx = if dist_player > 0.1 { -dxp / dist_player } else { 1.0 };
                let nz = if dist_player > 0.1 { -dzp / dist_player } else { 0.0 };
                c.target_pos = [pos[0] + nx * 18.0, pos[1], pos[2] + nz * 18.0];
                c.state_timer = 3.0;
            } else if c.state_timer <= 0.0 {
                if matches!(state, CreatureAiState::Idle) {
                    c.ai_state = CreatureAiState::Wander;
                    let ang = ((c.id.wrapping_mul(31) ^ (pos[0].to_bits() as u64)) % 628) as f32 * 0.01;
                    c.target_pos = [pos[0] + ang.cos() * 14.0, pos[1], pos[2] + ang.sin() * 14.0];
                    c.state_timer = 4.5;
                } else {
                    c.ai_state = CreatureAiState::Idle;
                    c.state_timer = 3.0;
                }
            }

            // Navigate smoothly toward target while keeping feet grounded on terrain and avoiding deep water.
            let move_speed = match c.ai_state {
                CreatureAiState::Idle | CreatureAiState::Attack => 0.0,
                CreatureAiState::Wander => kind.speed() * 0.55,
                CreatureAiState::Flee | CreatureAiState::Chase => kind.speed(),
            };
            if move_speed > 0.01 {
                let tx = c.target_pos[0] - c.position[0];
                let tz = c.target_pos[2] - c.position[2];
                let tlen = (tx * tx + tz * tz).sqrt();
                if tlen > 0.6 {
                    let nx = tx / tlen;
                    let nz = tz / tlen;
                    let cand_x = c.position[0] + nx * move_speed * dt;
                    let cand_z = c.position[2] + nz * move_speed * dt;
                    let cand_y = chunks.query_height(cand_x, cand_z);
                    if cand_y > chunks.generator.sea_level - 0.1 {
                        c.position[0] = cand_x;
                        c.position[2] = cand_z;
                        c.position[1] = cand_y;
                        c.yaw = nx.atan2(nz);
                        c.anim_phase += dt * move_speed * 2.2;
                    } else {
                        c.ai_state = CreatureAiState::Idle;
                        c.state_timer = 1.5;
                    }
                }
            } else {
                c.anim_phase += dt * 1.4;
            }
        }

        incoming_damage
    }

    /// Attacks the nearest creature within reach along player interaction.
    pub fn attack_nearest(
        &mut self,
        point: [f32; 3],
        max_dist: f32,
        damage: f32,
        inv: &mut Inventory,
    ) -> Option<(CreatureKind, bool, Vec<(ItemId, u32)>)> {
        let max_sq = max_dist * max_dist;
        let (idx, _) = self
            .creatures
            .iter()
            .enumerate()
            .filter_map(|(i, c)| {
                let dx = c.position[0] - point[0];
                let dy = c.position[1] + 0.8 - point[1];
                let dz = c.position[2] - point[2];
                let d2 = dx * dx + dy * dy + dz * dz;
                (d2 <= max_sq).then_some((i, d2))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let target = &mut self.creatures[idx];
        target.health -= damage;
        let kind = target.kind;
        if target.health <= 0.0 {
            self.creatures.remove(idx);
            let drops = kind.drops();
            for &(item, count) in &drops {
                inv.add_item(item, count);
            }
            Some((kind, true, drops))
        } else {
            // Passive animals flee after being hit.
            if !kind.is_hostile() {
                target.ai_state = CreatureAiState::Flee;
                target.state_timer = 4.0;
            } else {
                target.ai_state = CreatureAiState::Chase;
            }
            Some((kind, false, Vec::new()))
        }
    }

    pub fn interact_npc(&self, point: [f32; 3], max_dist: f32) -> Option<&'static str> {
        let max_sq = max_dist * max_dist;
        self.creatures.iter().find_map(|c| {
            let dx = c.position[0] - point[0];
            let dz = c.position[2] - point[2];
            if c.kind == CreatureKind::RangerNpc && dx * dx + dz * dz <= max_sq {
                Some("Ranger: \"Keep a campfire lit after dusk—wolves and stalkers roam once the sun sets.\"")
            } else {
                None
            }
        })
    }
}
