//! Procedural flora, boulders, ore veins, waterfalls, structures, and discoverable landmarks.

use serde::{Deserialize, Serialize};

use crate::world::biomes::{hash_2i, hash_to_unit_f32, hash_u64, BiomeId, TreeSpecies};
use crate::world::terrain::{OreKind, TerrainEdit, TerrainGenerator, CHUNK_SIZE};

/// Single procedural tree placement descriptor within a chunk.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TreeInstance {
    pub id: u64,
    pub position: [f32; 3],
    pub species: TreeSpecies,
    pub scale: f32,
    pub yaw: f32,
    pub trunk_height: f32,
    pub canopy_radius: f32,
    pub harvestable_wood: u32,
}

/// Decorative ground vegetation instance (grass blades, ferns, wildflowers, reeds).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct FloraInstance {
    pub position: [f32; 3],
    pub kind: FloraKind,
    pub scale: f32,
    pub yaw: f32,
    pub tint: [f32; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FloraKind {
    GrassTuft,
    Fern,
    Wildflower,
    BerryBush,
    Reed,
    SnowShrub,
    DesertScrub,
}

/// Natural boulder, cliff outcrop, or mineable mineral node.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct RockInstance {
    pub id: u64,
    pub position: [f32; 3],
    pub scale: [f32; 3],
    pub yaw: f32,
    pub ore: OreKind,
    pub harvestable_stone: u32,
}

/// Animated waterfall anchor placed at steep river/alpine elevation drops.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct WaterfallAnchor {
    pub origin: [f32; 3],
    pub drop_height: f32,
    pub width: f32,
    pub direction: [f32; 2],
}

/// Material category for procedural structure modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StructureMaterial {
    WeatheredStone,
    MossyBrick,
    AgedTimber,
    DarkPlanks,
    ThatchRoof,
    IronTrim,
    GlowingCrystal,
}

/// Modular box/prism placement inside a procedural structure blueprint.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct StructurePart {
    pub local_pos: [f32; 3],
    pub size: [f32; 3],
    pub yaw: f32,
    pub material: StructureMaterial,
    pub solid_collider: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum StructureKind {
    RuinedShrine,
    StoneArch,
    AbandonedCabin,
    Watchtower,
    CampRuins,
    WoodenDock,
    CaveOutcrop,
}

impl StructureKind {
    pub fn display_name(self) -> &'static str {
        match self {
            StructureKind::RuinedShrine => "Ancient Shrine",
            StructureKind::StoneArch => "Weathered Stone Arch",
            StructureKind::AbandonedCabin => "Ranger Cabin",
            StructureKind::Watchtower => "Hilltop Watchtower",
            StructureKind::CampRuins => "Abandoned Camp",
            StructureKind::WoodenDock => "Timber Dock",
            StructureKind::CaveOutcrop => "Cavern Maw",
        }
    }

    pub fn build_parts(self) -> Vec<StructurePart> {
        match self {
            StructureKind::RuinedShrine => vec![
                StructurePart { local_pos: [0.0, 0.35, 0.0], size: [6.0, 0.7, 6.0], yaw: 0.0, material: StructureMaterial::MossyBrick, solid_collider: true },
                StructurePart { local_pos: [-2.2, 2.2, -2.2], size: [0.7, 3.2, 0.7], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [2.2, 2.6, -2.2], size: [0.7, 4.0, 0.7], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [-2.2, 1.8, 2.2], size: [0.7, 2.4, 0.7], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [2.2, 2.3, 2.2], size: [0.7, 3.4, 0.7], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [0.0, 1.4, 0.0], size: [1.1, 1.4, 1.1], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [0.0, 2.65, 0.0], size: [0.42, 0.95, 0.42], yaw: 0.78, material: StructureMaterial::GlowingCrystal, solid_collider: false },
            ],
            StructureKind::StoneArch => vec![
                StructurePart { local_pos: [-3.2, 2.4, 0.0], size: [1.4, 5.2, 1.6], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [3.2, 2.4, 0.0], size: [1.4, 5.2, 1.6], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [0.0, 5.2, 0.0], size: [8.0, 1.3, 1.8], yaw: 0.0, material: StructureMaterial::MossyBrick, solid_collider: true },
            ],
            StructureKind::AbandonedCabin => vec![
                StructurePart { local_pos: [0.0, 0.25, 0.0], size: [6.4, 0.5, 5.2], yaw: 0.0, material: StructureMaterial::DarkPlanks, solid_collider: true },
                StructurePart { local_pos: [-3.0, 1.8, 0.0], size: [0.35, 2.8, 5.0], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [3.0, 1.8, 0.0], size: [0.35, 2.8, 5.0], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [0.0, 1.8, -2.4], size: [6.0, 2.8, 0.35], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                // Front wall with doorway gap.
                StructurePart { local_pos: [-1.9, 1.8, 2.4], size: [2.2, 2.8, 0.35], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [1.9, 1.8, 2.4], size: [2.2, 2.8, 0.35], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [0.0, 3.6, 0.0], size: [7.0, 0.65, 5.9], yaw: 0.0, material: StructureMaterial::ThatchRoof, solid_collider: true },
                StructurePart { local_pos: [2.5, 4.3, -1.8], size: [0.9, 2.2, 0.9], yaw: 0.0, material: StructureMaterial::MossyBrick, solid_collider: true },
            ],
            StructureKind::Watchtower => vec![
                StructurePart { local_pos: [-1.6, 3.5, -1.6], size: [0.45, 7.2, 0.45], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [1.6, 3.5, -1.6], size: [0.45, 7.2, 0.45], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [-1.6, 3.5, 1.6], size: [0.45, 7.2, 0.45], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [1.6, 3.5, 1.6], size: [0.45, 7.2, 0.45], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [0.0, 5.2, 0.0], size: [4.2, 0.35, 4.2], yaw: 0.0, material: StructureMaterial::DarkPlanks, solid_collider: true },
                StructurePart { local_pos: [0.0, 7.3, 0.0], size: [4.8, 0.45, 4.8], yaw: 0.0, material: StructureMaterial::ThatchRoof, solid_collider: true },
            ],
            StructureKind::CampRuins => vec![
                StructurePart { local_pos: [0.0, 0.15, 0.0], size: [1.4, 0.3, 1.4], yaw: 0.0, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [2.2, 0.3, 0.8], size: [0.6, 0.55, 2.2], yaw: 0.35, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [-1.9, 0.3, -1.0], size: [0.6, 0.55, 1.8], yaw: -0.6, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [0.0, 0.75, 0.0], size: [0.22, 0.5, 0.22], yaw: 0.0, material: StructureMaterial::IronTrim, solid_collider: false },
            ],
            StructureKind::WoodenDock => vec![
                StructurePart { local_pos: [0.0, 0.6, 0.0], size: [2.8, 0.28, 7.5], yaw: 0.0, material: StructureMaterial::DarkPlanks, solid_collider: true },
                StructurePart { local_pos: [-1.2, -0.4, -3.2], size: [0.3, 2.2, 0.3], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [1.2, -0.4, -3.2], size: [0.3, 2.2, 0.3], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [-1.2, -0.4, 3.2], size: [0.3, 2.2, 0.3], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
                StructurePart { local_pos: [1.2, -0.4, 3.2], size: [0.3, 2.2, 0.3], yaw: 0.0, material: StructureMaterial::AgedTimber, solid_collider: true },
            ],
            StructureKind::CaveOutcrop => vec![
                StructurePart { local_pos: [-2.4, 1.2, 0.0], size: [2.2, 3.0, 3.2], yaw: 0.25, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [2.4, 1.2, 0.0], size: [2.2, 3.0, 3.2], yaw: -0.25, material: StructureMaterial::WeatheredStone, solid_collider: true },
                StructurePart { local_pos: [0.0, 2.9, -0.4], size: [6.0, 1.5, 3.5], yaw: 0.0, material: StructureMaterial::MossyBrick, solid_collider: true },
            ],
        }
    }
}

/// Placed procedural structure inside a chunk.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StructureInstance {
    pub id: u64,
    pub kind: StructureKind,
    pub position: [f32; 3],
    pub yaw: f32,
    pub parts: Vec<StructurePart>,
}

/// Named discoverable landmark shown on the compass and world map.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Landmark {
    pub id: u64,
    pub name: String,
    pub kind: StructureKind,
    pub position: [f32; 3],
    pub biome: BiomeId,
    pub discovery_radius: f32,
}

/// All deterministic world props emitted for one chunk.
#[derive(Clone, Debug, Default)]
pub struct ChunkProps {
    pub trees: Vec<TreeInstance>,
    pub flora: Vec<FloraInstance>,
    pub rocks: Vec<RockInstance>,
    pub waterfalls: Vec<WaterfallAnchor>,
    pub structures: Vec<StructureInstance>,
    pub landmarks: Vec<Landmark>,
}

const LANDMARK_PREFIXES: [&str; 12] = [
    "Whispering", "Ashen", "Sunlit", "Ironwood", "Mossy", "Frostveil",
    "Amber", "Stormwatch", "Silent", "Gilded", "Shattered", "Emerald",
];

const LANDMARK_SUFFIXES: [&str; 10] = [
    "Hollow", "Spire", "Overlook", "Sanctuary", "Crossing",
    "Rest", "Crag", "Clearing", "Bastion", "Landing",
];

/// Generates deterministic trees, vegetation, boulders, ore veins, waterfalls, and structures for a chunk.
pub fn generate_chunk_props(
    terrain: &TerrainGenerator,
    chunk_x: i32,
    chunk_z: i32,
    edits: &[TerrainEdit],
) -> ChunkProps {
    let mut props = ChunkProps::default();
    let origin_x = chunk_x as f32 * CHUNK_SIZE;
    let origin_z = chunk_z as f32 * CHUNK_SIZE;
    let seed = hash_2i(terrain.seed.wrapping_add(4409), chunk_x, chunk_z);

    // 1. Check macro grid for rare landmarks/structures (max 1 per chunk).
    let macro_roll = hash_to_unit_f32(hash_u64(seed ^ 0xA1B2_C3D4));
    let center_x = origin_x + CHUNK_SIZE * 0.5;
    let center_z = origin_z + CHUNK_SIZE * 0.5;
    let center_h = terrain.surface_height(center_x, center_z, edits);
    let center_n = terrain.surface_normal(center_x, center_z, edits);
    let center_biome = terrain.dominant_biome(center_x, center_z, edits);

    let near_spawn_demo = chunk_x == 1 && chunk_z == 0;
    if near_spawn_demo
        || (macro_roll > 0.935
            && center_h > terrain.sea_level + 1.0
            && center_n[1] > 0.80
            && !matches!(center_biome, BiomeId::DeepOcean | BiomeId::Ocean))
    {
        let kind = if near_spawn_demo {
            StructureKind::AbandonedCabin
        } else {
            match center_biome {
                BiomeId::Beach => StructureKind::WoodenDock,
                BiomeId::Alpine | BiomeId::SnowyPeaks => StructureKind::Watchtower,
                BiomeId::Desert | BiomeId::Savanna => StructureKind::StoneArch,
                BiomeId::DenseForest | BiomeId::TemperateForest => StructureKind::RuinedShrine,
                _ => {
                    let pick = (hash_u64(seed ^ 99) % 4) as usize;
                    [
                        StructureKind::CampRuins,
                        StructureKind::AbandonedCabin,
                        StructureKind::RuinedShrine,
                        StructureKind::CaveOutcrop,
                    ][pick]
                }
            }
        };
        let yaw = if near_spawn_demo {
            -1.4
        } else {
            hash_to_unit_f32(hash_u64(seed ^ 771)) * std::f32::consts::TAU
        };
        let struct_id = hash_u64(seed ^ 0x51A7_E001);
        props.structures.push(StructureInstance {
            id: struct_id,
            kind,
            position: [center_x, center_h - 0.15, center_z],
            yaw,
            parts: kind.build_parts(),
        });

        let prefix = LANDMARK_PREFIXES[(struct_id as usize) % LANDMARK_PREFIXES.len()];
        let suffix = LANDMARK_SUFFIXES[((struct_id >> 8) as usize) % LANDMARK_SUFFIXES.len()];
        props.landmarks.push(Landmark {
            id: struct_id,
            name: if near_spawn_demo {
                "First Shelter Cabin".to_string()
            } else {
                format!("{} {}", prefix, suffix)
            },
            kind,
            position: [center_x, center_h, center_z],
            biome: center_biome,
            discovery_radius: 26.0,
        });
    }

    // 2. Trees scattered naturally via jittered sub-cells.
    let tree_cells = 4usize;
    let cell_size = CHUNK_SIZE / tree_cells as f32;
    for cz in 0..tree_cells {
        for cx in 0..tree_cells {
            let h0 = hash_u64(seed ^ ((cz * tree_cells + cx) as u64 * 7919 + 17));
            let jx = hash_to_unit_f32(hash_u64(h0 ^ 1));
            let jz = hash_to_unit_f32(hash_u64(h0 ^ 2));
            let wx = origin_x + (cx as f32 + 0.15 + jx * 0.7) * cell_size;
            let wz = origin_z + (cz as f32 + 0.15 + jz * 0.7) * cell_size;

            // Keep small clearing around any structure in the chunk.
            if props.structures.iter().any(|s| {
                let dx = wx - s.position[0];
                let dz = wz - s.position[2];
                dx * dx + dz * dz < 64.0
            }) {
                continue;
            }
            // Keep immediate spawn origin clear.
            if wx * wx + wz * wz < 36.0 {
                continue;
            }

            let h = terrain.surface_height(wx, wz, edits);
            if h < terrain.sea_level + 1.0 {
                continue;
            }
            let n = terrain.surface_normal(wx, wz, edits);
            if n[1] < 0.72 {
                continue;
            }
            let biome = terrain.dominant_biome(wx, wz, edits);
            let density = biome.tree_density();
            let prob = (density / (tree_cells * tree_cells) as f32 * 4.5).clamp(0.0, 0.92);
            if hash_to_unit_f32(hash_u64(h0 ^ 3)) > prob {
                continue;
            }

            let scale = 0.78 + hash_to_unit_f32(hash_u64(h0 ^ 4)) * 0.62;
            let yaw = hash_to_unit_f32(hash_u64(h0 ^ 5)) * std::f32::consts::TAU;
            let species = biome.primary_tree_species();
            let trunk_height = match species {
                TreeSpecies::Pine => 7.0 * scale,
                TreeSpecies::Palm => 6.2 * scale,
                TreeSpecies::Cactus => 2.6 * scale,
                TreeSpecies::Acacia => 4.8 * scale,
                _ => 4.4 * scale,
            };
            let canopy_radius = match species {
                TreeSpecies::Pine => 2.3 * scale,
                TreeSpecies::Acacia => 3.5 * scale,
                TreeSpecies::Cactus => 0.45 * scale,
                _ => 2.7 * scale,
            };

            props.trees.push(TreeInstance {
                id: h0,
                position: [wx, h - 0.1, wz],
                species,
                scale,
                yaw,
                trunk_height,
                canopy_radius,
                harvestable_wood: (4.0 + scale * 3.0).round() as u32,
            });
        }
    }

    // 3. Boulders, cliffs, and ore outcrops.
    for i in 0..5u64 {
        let h0 = hash_u64(seed ^ (i * 4111 + 881));
        let wx = origin_x + hash_to_unit_f32(hash_u64(h0 ^ 1)) * CHUNK_SIZE;
        let wz = origin_z + hash_to_unit_f32(hash_u64(h0 ^ 2)) * CHUNK_SIZE;
        let h = terrain.surface_height(wx, wz, edits);
        let n = terrain.surface_normal(wx, wz, edits);
        if h < terrain.sea_level - 1.5 {
            continue;
        }
        let rock_chance = if n[1] < 0.80 { 0.72 } else { 0.34 };
        if hash_to_unit_f32(hash_u64(h0 ^ 3)) > rock_chance {
            continue;
        }
        let base_s = 0.65 + hash_to_unit_f32(hash_u64(h0 ^ 4)) * 1.45;
        let ore_roll = hash_to_unit_f32(hash_u64(h0 ^ 5));
        let ore = if ore_roll > 0.92 {
            OreKind::Gold
        } else if ore_roll > 0.78 {
            OreKind::Iron
        } else if ore_roll > 0.62 {
            OreKind::Copper
        } else if ore_roll > 0.48 {
            OreKind::Coal
        } else {
            OreKind::Stone
        };

        props.rocks.push(RockInstance {
            id: h0,
            position: [wx, h - base_s * 0.22, wz],
            scale: [
                base_s * (0.85 + hash_to_unit_f32(hash_u64(h0 ^ 6)) * 0.5),
                base_s * (0.65 + hash_to_unit_f32(hash_u64(h0 ^ 7)) * 0.6),
                base_s * (0.85 + hash_to_unit_f32(hash_u64(h0 ^ 8)) * 0.5),
            ],
            yaw: hash_to_unit_f32(hash_u64(h0 ^ 9)) * std::f32::consts::TAU,
            ore,
            harvestable_stone: (3.0 + base_s * 4.0).round() as u32,
        });
    }

    // 4. Grass tufts, wildflowers, ferns, berry bushes, reeds.
    for i in 0..32u64 {
        let h0 = hash_u64(seed ^ (i * 2383 + 557));
        let wx = origin_x + hash_to_unit_f32(hash_u64(h0 ^ 1)) * CHUNK_SIZE;
        let wz = origin_z + hash_to_unit_f32(hash_u64(h0 ^ 2)) * CHUNK_SIZE;
        let h = terrain.surface_height(wx, wz, edits);
        if h < terrain.sea_level + 0.2 {
            continue;
        }
        let n = terrain.surface_normal(wx, wz, edits);
        if n[1] < 0.74 {
            continue;
        }
        let biome = terrain.dominant_biome(wx, wz, edits);
        if hash_to_unit_f32(hash_u64(h0 ^ 3)) > biome.grass_density() {
            continue;
        }
        let roll = hash_to_unit_f32(hash_u64(h0 ^ 4));
        let (kind, tint) = match biome {
            BiomeId::Desert => (FloraKind::DesertScrub, [0.46, 0.42, 0.22]),
            BiomeId::Tundra | BiomeId::SnowyPeaks | BiomeId::Alpine => {
                (FloraKind::SnowShrub, [0.42, 0.48, 0.44])
            }
            BiomeId::River | BiomeId::Beach if h < terrain.sea_level + 2.2 => {
                (FloraKind::Reed, [0.28, 0.36, 0.14])
            }
            _ => {
                if roll > 0.90 {
                    (FloraKind::BerryBush, [0.16, 0.32, 0.12])
                } else if roll > 0.76 {
                    let flower_tint = match (h0 & 3) as u8 {
                        0 => [0.92, 0.80, 0.18],
                        1 => [0.85, 0.36, 0.48],
                        2 => [0.56, 0.66, 0.96],
                        _ => [0.95, 0.92, 0.86],
                    };
                    (FloraKind::Wildflower, flower_tint)
                } else if roll > 0.56 {
                    (FloraKind::Fern, [0.10, 0.30, 0.08])
                } else {
                    (FloraKind::GrassTuft, [0.18, 0.38, 0.10])
                }
            }
        };

        props.flora.push(FloraInstance {
            position: [wx, h, wz],
            kind,
            scale: 0.65 + hash_to_unit_f32(hash_u64(h0 ^ 5)) * 0.75,
            yaw: hash_to_unit_f32(hash_u64(h0 ^ 6)) * std::f32::consts::TAU,
            tint,
        });
    }

    // 5. Waterfall detection on steep elevation drops near rivers or alpine slopes.
    let c = terrain.sample_climate(center_x, center_z);
    if c.river_factor > 0.35 || matches!(center_biome, BiomeId::Alpine) {
        let step = 6.0;
        let h_px = terrain.surface_height(center_x + step, center_z, edits);
        let h_nx = terrain.surface_height(center_x - step, center_z, edits);
        let h_pz = terrain.surface_height(center_x, center_z + step, edits);
        let h_nz = terrain.surface_height(center_x, center_z - step, edits);
        let dx = h_nx - h_px;
        let dz = h_nz - h_pz;
        let drop = (dx * dx + dz * dz).sqrt();
        if drop > 7.5 && center_h > terrain.sea_level + 6.0 {
            let dir_x = dx / drop;
            let dir_z = dz / drop;
            props.waterfalls.push(WaterfallAnchor {
                origin: [center_x, center_h + 0.3, center_z],
                drop_height: drop.min(28.0),
                width: 3.4,
                direction: [dir_x, dir_z],
            });
        }
    }

    props
}
