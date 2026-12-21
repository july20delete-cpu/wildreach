//! Player locomotion: walking, sprinting, crouching, jumping, swimming, climbing, collision, and fall damage.

use crate::gameplay::building::PlacedBuilding;
use crate::graphics::water::sample_wave_height;
use crate::player::survival::SurvivalStats;
use crate::save::world_save::GameMode;
use crate::world::chunks::ChunkManager;

pub const PLAYER_EYE_HEIGHT: f32 = 1.65;
pub const PLAYER_CROUCH_EYE_HEIGHT: f32 = 1.15;
pub const PLAYER_RADIUS: f32 = 0.42;

#[derive(Clone, Debug)]
pub struct MovementInput {
    pub forward: f32,
    pub right: f32,
    pub jump: bool,
    pub sprint: bool,
    pub crouch: bool,
}

impl Default for MovementInput {
    fn default() -> Self {
        Self {
            forward: 0.0,
            right: 0.0,
            jump: false,
            sprint: false,
            crouch: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PlayerController {
    pub position: [f32; 3],
    pub velocity: [f32; 3],
    pub is_grounded: bool,
    pub is_swimming: bool,
    pub is_submerged: bool,
    pub is_climbing: bool,
    pub is_sprinting: bool,
    pub is_crouching: bool,
    pub air_peak_y: f32,
    pub walk_speed: f32,
    pub sprint_speed: f32,
    pub jump_speed: f32,
    pub swim_speed: f32,
    pub footstep_timer: f32,
}

impl Default for PlayerController {
    fn default() -> Self {
        Self {
            position: [0.0, 9.5, 0.0],
            velocity: [0.0, 0.0, 0.0],
            is_grounded: false,
            is_swimming: false,
            is_submerged: false,
            is_climbing: false,
            is_sprinting: false,
            is_crouching: false,
            air_peak_y: 9.5,
            walk_speed: 5.4,
            sprint_speed: 9.2,
            jump_speed: 7.4,
            swim_speed: 4.4,
            footstep_timer: 0.0,
        }
    }
}

impl PlayerController {
    pub fn eye_position(&self) -> [f32; 3] {
        let h = if self.is_crouching {
            PLAYER_CROUCH_EYE_HEIGHT
        } else {
            PLAYER_EYE_HEIGHT
        };
        [self.position[0], self.position[1] + h, self.position[2]]
    }

    pub fn spawn_on_ground(&mut self, x: f32, z: f32, chunks: &ChunkManager) {
        let h = chunks.query_height(x, z).max(chunks.generator.sea_level + 1.0);
        self.position = [x, h + 0.05, z];
        self.velocity = [0.0, 0.0, 0.0];
        self.is_grounded = true;
        self.air_peak_y = self.position[1];
    }

    /// Steps player movement, buoyancy, climbing, collision resolution, and fall damage.
    /// Returns `true` if a footstep sound should play this tick.
    #[allow(clippy::too_many_arguments)]
    pub fn step(
        &mut self,
        dt: f32,
        input: &MovementInput,
        forward_xz: [f32; 3],
        right_xz: [f32; 3],
        mode: GameMode,
        wind_strength: f32,
        wave_quality: f32,
        world_time: f32,
        chunks: &ChunkManager,
        buildings: &[PlacedBuilding],
        survival: &mut SurvivalStats,
        armor_mitigation: f32,
    ) -> bool {
        if survival.is_dead {
            self.velocity = [0.0; 3];
            return false;
        }

        let dir_x = forward_xz[0] * input.forward + right_xz[0] * input.right;
        let dir_z = forward_xz[2] * input.forward + right_xz[2] * input.right;
        let dir_len = (dir_x * dir_x + dir_z * dir_z).sqrt();
        let (mx, mz) = if dir_len > 1e-4 {
            (dir_x / dir_len, dir_z / dir_len)
        } else {
            (0.0, 0.0)
        };
        let moving = dir_len > 0.05;

        self.is_crouching = input.crouch && !self.is_swimming;
        self.is_sprinting =
            input.sprint && moving && !self.is_crouching && (survival.stamina > 3.0 || matches!(mode, GameMode::Creative));

        // Check water wave height at player position.
        let ground_y = self.support_height(self.position[0], self.position[2], chunks, buildings);
        let sea_level = chunks.generator.sea_level;
        let depth = (sea_level - chunks.query_height(self.position[0], self.position[2])).max(0.0);
        let water_y = sample_wave_height(
            self.position[0],
            self.position[2],
            sea_level,
            depth,
            wind_strength,
            wave_quality,
            world_time,
        );
        self.is_swimming = depth > 0.5 && self.position[1] < water_y - 0.85;
        self.is_submerged = depth > 1.2 && (self.position[1] + PLAYER_EYE_HEIGHT) < water_y;

        // Creative flight allows effortless vertical control.
        if matches!(mode, GameMode::Creative) && input.sprint && input.jump {
            self.position[1] += 11.0 * dt;
            self.is_grounded = false;
        }

        // Check slope ahead for cliff scrambling / climbing.
        let normal = chunks.query_normal(self.position[0], self.position[2]);
        let steep_cliff = normal[1] < 0.62 && moving && !self.is_swimming;
        self.is_climbing = steep_cliff && input.jump;

        let target_speed = if self.is_swimming {
            if self.is_sprinting { self.swim_speed * 1.4 } else { self.swim_speed }
        } else if self.is_crouching {
            self.walk_speed * 0.52
        } else if self.is_sprinting {
            self.sprint_speed
        } else {
            self.walk_speed
        };

        let accel = if self.is_grounded || matches!(mode, GameMode::Creative) {
            14.0
        } else if self.is_swimming {
            6.5
        } else {
            4.5
        };
        let blend = (accel * dt).clamp(0.0, 1.0);
        self.velocity[0] += (mx * target_speed - self.velocity[0]) * blend;
        self.velocity[2] += (mz * target_speed - self.velocity[2]) * blend;

        if self.is_swimming {
            let target_vy = if input.jump {
                4.2
            } else if input.crouch {
                -3.6
            } else {
                // Gentle buoyancy pulling head toward surface.
                ((water_y - 1.1) - self.position[1]).clamp(-2.5, 2.5) * 1.8
            };
            self.velocity[1] += (target_vy - self.velocity[1]) * (dt * 6.0).clamp(0.0, 1.0);
            self.is_grounded = false;
            self.air_peak_y = self.position[1];
        } else if self.is_climbing {
            self.velocity[1] = 3.8;
            self.is_grounded = false;
            self.air_peak_y = self.position[1];
        } else {
            self.velocity[1] -= 21.5 * dt; // Earth-like gravity
            if self.is_grounded && input.jump {
                self.velocity[1] = self.jump_speed;
                self.is_grounded = false;
                self.air_peak_y = self.position[1];
            }
        }

        // Integrate horizontal motion with simple wall check against solid building walls.
        let next_x = self.position[0] + self.velocity[0] * dt;
        let next_z = self.position[2] + self.velocity[2] * dt;
        if !self.blocked_by_wall(next_x, self.position[1], self.position[2], buildings) {
            self.position[0] = next_x;
        } else {
            self.velocity[0] = 0.0;
        }
        if !self.blocked_by_wall(self.position[0], self.position[1], next_z, buildings) {
            self.position[2] = next_z;
        } else {
            self.velocity[2] = 0.0;
        }

        self.position[1] += self.velocity[1] * dt;
        let new_ground = self.support_height(self.position[0], self.position[2], chunks, buildings);

        if !self.is_grounded {
            self.air_peak_y = self.air_peak_y.max(self.position[1]);
        }

        if self.position[1] <= new_ground {
            if !self.is_grounded && !self.is_swimming && !matches!(mode, GameMode::Creative) {
                let fall_dist = self.air_peak_y - new_ground;
                if fall_dist > 5.2 {
                    let dmg = (fall_dist - 4.8) * 5.8;
                    survival.apply_damage(dmg, armor_mitigation * 0.5, "Fall Impact");
                }
            }
            self.position[1] = new_ground;
            self.velocity[1] = 0.0;
            self.is_grounded = true;
            self.air_peak_y = new_ground;
        } else if self.position[1] > new_ground + 0.12 {
            self.is_grounded = false;
        }

        // Safety floor above bedrock.
        if self.position[1] < -44.0 {
            self.position[1] = -44.0;
            self.velocity[1] = 0.0;
            self.is_grounded = true;
        }

        let _ = ground_y;
        // Footstep rhythm cue.
        let horiz_speed = (self.velocity[0] * self.velocity[0] + self.velocity[2] * self.velocity[2]).sqrt();
        if self.is_grounded && horiz_speed > 0.6 {
            self.footstep_timer -= dt * (horiz_speed / 5.2);
            if self.footstep_timer <= 0.0 {
                self.footstep_timer = 0.44;
                return true;
            }
        } else {
            self.footstep_timer = 0.12;
        }
        false
    }

    /// Returns highest walkable surface below or slightly above player feet (terrain + floors/bridges/roofs).
    fn support_height(&self, x: f32, z: f32, chunks: &ChunkManager, buildings: &[PlacedBuilding]) -> f32 {
        let mut h = chunks.query_height(x, z);
        for b in buildings {
            if !b.piece.is_walkable_surface() {
                continue;
            }
            let half = b.piece.half_extents();
            let dx = x - b.position[0];
            let dz = z - b.position[2];
            if dx.abs() <= half[0] + 0.25 && dz.abs() <= half[2] + 0.25 {
                let top = b.position[1] + half[1];
                if top <= self.position[1] + 1.25 && top > h {
                    h = top;
                }
            }
        }
        h
    }

    fn blocked_by_wall(&self, x: f32, y: f32, z: f32, buildings: &[PlacedBuilding]) -> bool {
        for b in buildings {
            if !b.piece.blocks_horizontal() || b.is_open {
                continue;
            }
            let half = b.piece.half_extents();
            if y + 1.4 < b.position[1] - half[1] || y + 0.2 > b.position[1] + half[1] {
                continue;
            }
            let (s, c) = (-b.yaw).sin_cos();
            let rx = x - b.position[0];
            let rz = z - b.position[2];
            let lx = rx * c - rz * s;
            let lz = rx * s + rz * c;
            if lx.abs() < half[0] + PLAYER_RADIUS && lz.abs() < half[2] + PLAYER_RADIUS {
                return true;
            }
        }
        false
    }
}
