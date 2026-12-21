//! Smooth procedural terrain generation, river carving, 3D cave SDF, ore veins, and multi-LOD meshing.

use serde::{Deserialize, Serialize};

use crate::world::biomes::{
    evaluate_biome_blend, fbm_2d, fbm_3d, hash_3i, hash_to_unit_f32, lerp, perlin_2d, ridged_2d,
    sample_climate, smoothstep, BiomeId, BiomeInfo, ClimateSample,
};

pub const SEA_LEVEL: f32 = 0.0;
pub const CHUNK_SIZE: f32 = 32.0;
pub const CHUNK_GRID_LOD0: usize = 32; // 1.0 m vertex spacing

/// Level-of-detail resolution for terrain chunk meshes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TerrainLod {
    /// 32x32 quads (1.0m resolution) with seamless skirts.
    Lod0 = 0,
    /// 16x16 quads (2.0m resolution) with seamless skirts.
    Lod1 = 1,
    /// 8x8 quads (4.0m resolution) with seamless skirts.
    Lod2 = 2,
}

impl TerrainLod {
    pub fn subdivisions(self) -> usize {
        match self {
            TerrainLod::Lod0 => 32,
            TerrainLod::Lod1 => 16,
            TerrainLod::Lod2 => 8,
        }
    }

    pub fn skirt_depth(self) -> f32 {
        match self {
            TerrainLod::Lod0 => 2.5,
            TerrainLod::Lod1 => 5.0,
            TerrainLod::Lod2 => 9.0,
        }
    }
}

/// Persistent terrain sculpting or cave excavation delta.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum TerrainEditKind {
    DigSphere,
    RaiseSphere,
    FlattenDisc,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TerrainEdit {
    pub kind: TerrainEditKind,
    pub center: [f32; 3],
    pub radius: f32,
    pub strength: f32,
}

/// Raw CPU mesh buffers convertible directly into Bevy `Mesh` assets or verified headlessly.
#[derive(Clone, Debug, Default)]
pub struct TerrainMeshData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    /// RGBA vertex attributes: linear albedo RGB + A (cave AO / surface moisture factor).
    pub colors: Vec<[f32; 4]>,
    /// Optional packed blend weights (snow, sand, rock, grass) for custom WGSL splat shaders.
    pub blend_weights: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

impl TerrainMeshData {
    pub fn is_empty(&self) -> bool {
        self.indices.is_empty()
    }

    pub fn triangle_count(&self) -> usize {
        self.indices.len() / 3
    }
}

/// Underground mineral type detected in cave walls or rock outcrops.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OreKind {
    Stone,
    Coal,
    Copper,
    Iron,
    Gold,
    Crystal,
}

impl OreKind {
    pub fn color(self) -> [f32; 3] {
        match self {
            OreKind::Stone => [0.36, 0.36, 0.37],
            OreKind::Coal => [0.09, 0.09, 0.10],
            OreKind::Copper => [0.68, 0.36, 0.18],
            OreKind::Iron => [0.56, 0.44, 0.36],
            OreKind::Gold => [0.90, 0.72, 0.22],
            OreKind::Crystal => [0.35, 0.76, 0.96],
        }
    }
}

/// Seeded procedural terrain and underground cave generator.
#[derive(Clone, Debug)]
pub struct TerrainGenerator {
    pub seed: u64,
    pub sea_level: f32,
}

impl TerrainGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            sea_level: SEA_LEVEL,
        }
    }

    pub fn sample_climate(&self, x: f32, z: f32) -> ClimateSample {
        sample_climate(self.seed, x, z)
    }

    /// Computes base smooth terrain height (excluding dynamic player edits).
    pub fn base_height(&self, x: f32, z: f32) -> f32 {
        let climate = self.sample_climate(x, z);
        self.height_from_climate(x, z, &climate)
    }

    pub fn height_from_climate(&self, x: f32, z: f32, c: &ClimateSample) -> f32 {
        // Continental elevation curve: deep ocean -> shelf -> beach -> plains -> uplands.
        let cont = c.continentalness;
        let base_elev = if cont < -0.35 {
            lerp(-34.0, -14.0, smoothstep(-1.0, -0.35, cont))
        } else if cont < 0.0 {
            lerp(-14.0, 0.8, smoothstep(-0.35, 0.0, cont))
        } else if cont < 0.32 {
            lerp(0.8, 12.0, smoothstep(0.0, 0.32, cont))
        } else {
            lerp(12.0, 34.0, smoothstep(0.32, 1.0, cont))
        };

        // Erosion shapes flat plains vs rugged alpine mountains.
        let mountain_mask = (1.0 - smoothstep(-0.25, 0.45, c.erosion)) * smoothstep(0.08, 0.42, cont);
        let ridges = ridged_2d(self.seed.wrapping_add(701), x * 0.0024, z * 0.0024, 5);
        let peaks = ridges.powf(1.55) * mountain_mask * 72.0;

        // Rolling hills across grasslands and forests.
        let hills = fbm_2d(self.seed.wrapping_add(809), x * 0.0055, z * 0.0055, 4, 2.0, 0.48)
            * lerp(2.2, 10.5, smoothstep(-0.1, 0.55, cont));

        // Micro-undulation for natural ground silhouettes.
        let detail = perlin_2d(self.seed.wrapping_add(907), x * 0.024, z * 0.024) * 1.15
            + perlin_2d(self.seed.wrapping_add(997), x * 0.068, z * 0.068) * 0.30;

        // Carve gentle winding riverbeds dipping slightly below sea/water level inland.
        let desert_mask =
            smoothstep(0.18, 0.45, c.temperature) * (1.0 - smoothstep(-0.18, 0.14, c.humidity));
        let river_depth = c.river_factor * (1.0 - desert_mask * 0.55) * 9.5;
        let river_bed_floor = self.sea_level - 2.6;

        // Dune ripples in dry deserts.
        let dune_wave = ((x * 0.055 + z * 0.028 + perlin_2d(self.seed + 1301, x * 0.015, z * 0.015) * 2.5).sin() * 0.5 + 0.5)
            * desert_mask
            * smoothstep(0.05, 0.25, cont)
            * 3.2;

        // Smooth valley flattening near (0, 0) spawn plateau so the first view feels curated.
        let raw_h = base_elev + peaks + hills + detail + dune_wave;
        let carved = if river_depth > 0.01 {
            let target = lerp(raw_h, river_bed_floor.min(raw_h - river_depth), c.river_factor);
            lerp(raw_h, target, smoothstep(0.0, 0.4, c.river_factor))
        } else {
            raw_h
        };

        let spawn_dist = (x * x + z * z).sqrt();
        let plateau_blend = 1.0 - smoothstep(18.0, 68.0, spawn_dist);
        let spawn_h = 8.5 + perlin_2d(self.seed.wrapping_add(1429), x * 0.03, z * 0.03) * 1.4;
        lerp(carved, spawn_h, plateau_blend * 0.65)
    }

    /// Surface height including any persistent terrain edits overlapping `(x, z)`.
    pub fn surface_height(&self, x: f32, z: f32, edits: &[TerrainEdit]) -> f32 {
        let mut h = self.base_height(x, z);
        for edit in edits {
            let dx = x - edit.center[0];
            let dz = z - edit.center[2];
            let dist_sq = dx * dx + dz * dz;
            let r = edit.radius.max(0.5);
            if dist_sq < r * r {
                let d = dist_sq.sqrt();
                let falloff = 1.0 - smoothstep(0.0, r, d);
                match edit.kind {
                    TerrainEditKind::DigSphere => {
                        // Only depress the surface when the sphere reaches near the surface.
                        if (edit.center[1] + r) >= h - 0.5 {
                            let bottom = edit.center[1] - (r * r - dist_sq).max(0.0).sqrt() * edit.strength.clamp(0.2, 1.5);
                            if bottom < h {
                                h = lerp(h, bottom, falloff);
                            }
                        }
                    }
                    TerrainEditKind::RaiseSphere => {
                        h += falloff * edit.strength;
                    }
                    TerrainEditKind::FlattenDisc => {
                        h = lerp(h, edit.center[1], falloff * edit.strength.clamp(0.0, 1.0));
                    }
                }
            }
        }
        h
    }

    /// Central-difference surface normal (unit length, pointing upward `+Y`).
    pub fn surface_normal(&self, x: f32, z: f32, edits: &[TerrainEdit]) -> [f32; 3] {
        let eps = 0.65;
        let hl = self.surface_height(x - eps, z, edits);
        let hr = self.surface_height(x + eps, z, edits);
        let hd = self.surface_height(x, z - eps, edits);
        let hu = self.surface_height(x, z + eps, edits);
        normalize3([hl - hr, 2.0 * eps, hd - hu])
    }

    /// Full blended biome info at `(x, z)`.
    pub fn sample_biome(&self, x: f32, z: f32, edits: &[TerrainEdit]) -> BiomeInfo {
        let climate = self.sample_climate(x, z);
        let height = self.surface_height(x, z, edits);
        let normal = self.surface_normal(x, z, edits);
        evaluate_biome_blend(climate, height, normal[1], self.sea_level)
    }

    pub fn dominant_biome(&self, x: f32, z: f32, edits: &[TerrainEdit]) -> BiomeId {
        self.sample_biome(x, z, edits).dominant
    }

    /// Returns true when local water surface covers `(x, z)` (ocean, lake, or river).
    pub fn water_height_at(&self, x: f32, z: f32, edits: &[TerrainEdit]) -> Option<f32> {
        let c = self.sample_climate(x, z);
        let ground = self.surface_height(x, z, edits);
        if ground < self.sea_level {
            return Some(self.sea_level);
        }
        // Inland perched river pools above sea level when carved deeply enough.
        if c.river_factor > 0.52 && ground < self.sea_level + 18.0 {
            let local_bank = ground + 1.4;
            if local_bank > self.sea_level {
                return Some(self.sea_level);
            }
        }
        None
    }

    /// 3D Cave signed density field: `< 0.0` means carved air cavern, `>= 0.0` means solid rock.
    pub fn cave_density(&self, x: f32, y: f32, z: f32, edits: &[TerrainEdit]) -> f32 {
        let surf = self.surface_height(x, z, edits);
        // Solid above surface is handled separately by heightfield; underground starts below surf - 2.5m.
        let depth = surf - y;
        if depth <= 0.0 {
            return -1.0;
        }
        // Winding "cheese + spaghetti" cave tunnels using 3D noise intersection.
        let worm_a = fbm_3d(self.seed.wrapping_add(3109), x * 0.032, y * 0.048, z * 0.032, 3);
        let worm_b = fbm_3d(self.seed.wrapping_add(3313), x * 0.032, y * 0.048, z * 0.032, 3);
        let tunnel_dist = (worm_a * worm_a + worm_b * worm_b).sqrt();
        let chambers = fbm_3d(self.seed.wrapping_add(3541), x * 0.022, y * 0.034, z * 0.022, 3);

        // Keep caves safely deeper than shallow soil unless an opening aligns cleanly.
        let roof_guard = 1.0 - smoothstep(1.5, 8.5, depth);
        let mut density = tunnel_dist - 0.165;
        let chamber_sdf = 0.42 - chambers;
        density = density.min(chamber_sdf) + roof_guard * 0.35;

        // Hard bedrock floor around y = -46m.
        if y < -42.0 {
            density += (-42.0 - y) * 0.25;
        }

        // Apply manual spherical excavation edits.
        for edit in edits {
            if matches!(edit.kind, TerrainEditKind::DigSphere) {
                let dx = x - edit.center[0];
                let dy = y - edit.center[1];
                let dz = z - edit.center[2];
                let d = (dx * dx + dy * dy + dz * dz).sqrt();
                if d < edit.radius {
                    density = density.min((d - edit.radius) * 0.25);
                }
            }
        }
        density
    }

    pub fn is_solid(&self, x: f32, y: f32, z: f32, edits: &[TerrainEdit]) -> bool {
        let surf = self.surface_height(x, z, edits);
        if y > surf {
            return false;
        }
        if y <= -46.0 {
            return true;
        }
        self.cave_density(x, y, z, edits) >= 0.0
    }

    /// Samples ore mineral type embedded in rock at `(x, y, z)`.
    pub fn sample_ore(&self, x: f32, y: f32, z: f32) -> OreKind {
        let h = hash_to_unit_f32(hash_3i(
            self.seed.wrapping_add(8831),
            (x * 0.45).floor() as i32,
            (y * 0.45).floor() as i32,
            (z * 0.45).floor() as i32,
        ));
        if y < -26.0 && h > 0.94 {
            OreKind::Crystal
        } else if y < -14.0 && h > 0.87 {
            OreKind::Gold
        } else if y < -2.0 && h > 0.72 {
            OreKind::Iron
        } else if y < 10.0 && h > 0.62 {
            OreKind::Copper
        } else if h > 0.50 {
            OreKind::Coal
        } else {
            OreKind::Stone
        }
    }

    /// Generates a smooth, skirted terrain chunk mesh for `lod`.
    pub fn build_chunk_mesh(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        lod: TerrainLod,
        edits: &[TerrainEdit],
    ) -> TerrainMeshData {
        let n = lod.subdivisions();
        let step = CHUNK_SIZE / n as f32;
        let origin_x = chunk_x as f32 * CHUNK_SIZE;
        let origin_z = chunk_z as f32 * CHUNK_SIZE;
        let stride = n + 1;

        let mut mesh = TerrainMeshData {
            positions: Vec::with_capacity(stride * stride + stride * 4),
            normals: Vec::with_capacity(stride * stride + stride * 4),
            uvs: Vec::with_capacity(stride * stride + stride * 4),
            colors: Vec::with_capacity(stride * stride + stride * 4),
            blend_weights: Vec::with_capacity(stride * stride + stride * 4),
            indices: Vec::with_capacity(n * n * 6 + n * 24),
        };

        for iz in 0..=n {
            for ix in 0..=n {
                let lx = ix as f32 * step;
                let lz = iz as f32 * step;
                let wx = origin_x + lx;
                let wz = origin_z + lz;

                let h = self.surface_height(wx, wz, edits);
                let normal = self.surface_normal(wx, wz, edits);
                let climate = self.sample_climate(wx, wz);
                let info = evaluate_biome_blend(climate, h, normal[1], self.sea_level);

                // Subtle vertex ambient occlusion from curvature (depressed valleys darker than ridges).
                let avg_nbr = (self.surface_height(wx - step, wz, edits)
                    + self.surface_height(wx + step, wz, edits)
                    + self.surface_height(wx, wz - step, edits)
                    + self.surface_height(wx, wz + step, edits))
                    * 0.25;
                let concavity = ((avg_nbr - h) * 0.16).clamp(-0.15, 0.35);
                let ao = (1.0 - concavity).clamp(0.55, 1.0);

                mesh.positions.push([lx, h, lz]);
                mesh.normals.push(normal);
                mesh.uvs.push([wx * 0.125, wz * 0.125]);
                mesh.colors.push([
                    info.albedo[0] * ao,
                    info.albedo[1] * ao,
                    info.albedo[2] * ao,
                    info.wetness,
                ]);
                mesh.blend_weights.push([
                    info.snow_weight,
                    info.sand_weight,
                    info.rock_weight,
                    info.grass_weight,
                ]);
            }
        }

        // Standard counter-clockwise front-facing grid triangles (+Y normal).
        for iz in 0..n {
            for ix in 0..n {
                let i00 = (iz * stride + ix) as u32;
                let i10 = i00 + 1;
                let i01 = ((iz + 1) * stride + ix) as u32;
                let i11 = i01 + 1;

                mesh.indices.push(i00);
                mesh.indices.push(i01);
                mesh.indices.push(i10);

                mesh.indices.push(i10);
                mesh.indices.push(i01);
                mesh.indices.push(i11);
            }
        }

        // Add downward skirts along chunk borders to completely hide LOD T-junction cracks.
        let skirt = lod.skirt_depth();
        self.append_border_skirt(&mut mesh, n, stride, skirt, Edge::North);
        self.append_border_skirt(&mut mesh, n, stride, skirt, Edge::South);
        self.append_border_skirt(&mut mesh, n, stride, skirt, Edge::West);
        self.append_border_skirt(&mut mesh, n, stride, skirt, Edge::East);

        mesh
    }

    fn append_border_skirt(
        &self,
        mesh: &mut TerrainMeshData,
        n: usize,
        stride: usize,
        skirt_depth: f32,
        edge: Edge,
    ) {
        let base_start = mesh.positions.len() as u32;
        for i in 0..=n {
            let idx = match edge {
                Edge::North => i,
                Edge::South => n * stride + i,
                Edge::West => i * stride,
                Edge::East => i * stride + n,
            };
            let mut p = mesh.positions[idx];
            p[1] -= skirt_depth;
            mesh.positions.push(p);
            mesh.normals.push(mesh.normals[idx]);
            mesh.uvs.push(mesh.uvs[idx]);
            let mut c = mesh.colors[idx];
            c[0] *= 0.85;
            c[1] *= 0.85;
            c[2] *= 0.85;
            mesh.colors.push(c);
            mesh.blend_weights.push(mesh.blend_weights[idx]);
        }

        for i in 0..n {
            let top_a = match edge {
                Edge::North => i,
                Edge::South => n * stride + i,
                Edge::West => i * stride,
                Edge::East => i * stride + n,
            } as u32;
            let top_b = match edge {
                Edge::North => i + 1,
                Edge::South => n * stride + i + 1,
                Edge::West => (i + 1) * stride,
                Edge::East => (i + 1) * stride + n,
            } as u32;
            let bot_a = base_start + i as u32;
            let bot_b = bot_a + 1;
            match edge {
                Edge::North | Edge::East => {
                    mesh.indices.extend_from_slice(&[top_a, top_b, bot_a, top_b, bot_b, bot_a]);
                }
                Edge::South | Edge::West => {
                    mesh.indices.extend_from_slice(&[top_b, top_a, bot_a, top_b, bot_a, bot_b]);
                }
            }
        }
    }

    /// Generates smooth underground cave wall quads via a compact dual-surface extractor
    /// where the cave SDF crosses zero between `-34m` and `surface - 3.5m`.
    pub fn build_cave_mesh(
        &self,
        chunk_x: i32,
        chunk_z: i32,
        edits: &[TerrainEdit],
    ) -> Option<TerrainMeshData> {
        let cell = 4.0_f32;
        let nx = (CHUNK_SIZE / cell) as usize;
        let y_min = -32.0_f32;
        let y_max = 8.0_f32;
        let ny = ((y_max - y_min) / cell) as usize;
        let origin_x = chunk_x as f32 * CHUNK_SIZE;
        let origin_z = chunk_z as f32 * CHUNK_SIZE;

        let mut mesh = TerrainMeshData::default();
        let mut solid_grid = vec![false; (nx + 1) * (ny + 1) * (nx + 1)];
        let idx3 = |ix: usize, iy: usize, iz: usize| (iy * (nx + 1) + iz) * (nx + 1) + ix;

        let mut has_air = false;
        let mut has_rock = false;

        for iy in 0..=ny {
            let wy = y_min + iy as f32 * cell;
            for iz in 0..=nx {
                let wz = origin_z + iz as f32 * cell;
                for ix in 0..=nx {
                    let wx = origin_x + ix as f32 * cell;
                    let surf = self.surface_height(wx, wz, edits);
                    let solid = if wy > surf - 3.0 {
                        false
                    } else {
                        self.cave_density(wx, wy, wz, edits) >= 0.0
                    };
                    solid_grid[idx3(ix, iy, iz)] = solid;
                    if wy < surf - 4.0 {
                        if solid {
                            has_rock = true;
                        } else {
                            has_air = true;
                        }
                    }
                }
            }
        }

        if !has_air || !has_rock {
            return None;
        }

        // Emit smooth inward-facing cave shell faces using SDF gradient normals so lighting looks organic.
        let mut push_face = |base: [f32; 3], tangent_a: [f32; 3], tangent_b: [f32; 3], wx_mid: f32, wy_mid: f32, wz_mid: f32| {
            let eps = 0.85;
            let gx = self.cave_density(wx_mid + eps, wy_mid, wz_mid, edits)
                - self.cave_density(wx_mid - eps, wy_mid, wz_mid, edits);
            let gy = self.cave_density(wx_mid, wy_mid + eps, wz_mid, edits)
                - self.cave_density(wx_mid, wy_mid - eps, wz_mid, edits);
            let gz = self.cave_density(wx_mid, wy_mid, wz_mid + eps, edits)
                - self.cave_density(wx_mid, wy_mid, wz_mid - eps, edits);
            // Normal points into carved air (decreasing density).
            let n = normalize3([-gx, -gy, -gz]);
            let ore = self.sample_ore(wx_mid, wy_mid, wz_mid);
            let base_col = ore.color();
            let depth_ao = smoothstep(-34.0, 2.0, wy_mid) * 0.25 + 0.55;
            let col = [base_col[0] * depth_ao, base_col[1] * depth_ao, base_col[2] * depth_ao, 0.25];

            let start = mesh.positions.len() as u32;
            let p0 = base;
            let p1 = add3(base, tangent_a);
            let p2 = add3(add3(base, tangent_a), tangent_b);
            let p3 = add3(base, tangent_b);
            for (p, uv) in [
                (p0, [0.0, 0.0]),
                (p1, [1.0, 0.0]),
                (p2, [1.0, 1.0]),
                (p3, [0.0, 1.0]),
            ] {
                mesh.positions.push(p);
                mesh.normals.push(n);
                mesh.uvs.push(uv);
                mesh.colors.push(col);
                mesh.blend_weights.push([0.0, 0.0, 1.0, 0.0]);
            }
            mesh.indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
        };

        for iy in 0..ny {
            let ly = y_min + iy as f32 * cell;
            for iz in 0..nx {
                let lz = iz as f32 * cell;
                for ix in 0..nx {
                    let lx = ix as f32 * cell;
                    let wx = origin_x + lx;
                    let wy = ly;
                    let wz = origin_z + lz;
                    if wy > self.surface_height(wx, wz, edits) - 4.0 {
                        continue;
                    }
                    let a = solid_grid[idx3(ix, iy, iz)];
                    if ix + 1 < nx {
                        let b = solid_grid[idx3(ix + 1, iy, iz)];
                        if a != b {
                            if a {
                                push_face([lx + cell, ly, lz], [0.0, 0.0, cell], [0.0, cell, 0.0], wx + cell, wy + cell * 0.5, wz + cell * 0.5);
                            } else {
                                push_face([lx + cell, ly, lz], [0.0, cell, 0.0], [0.0, 0.0, cell], wx + cell, wy + cell * 0.5, wz + cell * 0.5);
                            }
                        }
                    }
                    if iy + 1 < ny {
                        let b = solid_grid[idx3(ix, iy + 1, iz)];
                        if a != b {
                            if a {
                                push_face([lx, ly + cell, lz], [cell, 0.0, 0.0], [0.0, 0.0, cell], wx + cell * 0.5, wy + cell, wz + cell * 0.5);
                            } else {
                                push_face([lx, ly + cell, lz], [0.0, 0.0, cell], [cell, 0.0, 0.0], wx + cell * 0.5, wy + cell, wz + cell * 0.5);
                            }
                        }
                    }
                    if iz + 1 < nx {
                        let b = solid_grid[idx3(ix, iy, iz + 1)];
                        if a != b {
                            if a {
                                push_face([lx, ly, lz + cell], [0.0, cell, 0.0], [cell, 0.0, 0.0], wx + cell * 0.5, wy + cell * 0.5, wz + cell);
                            } else {
                                push_face([lx, ly, lz + cell], [cell, 0.0, 0.0], [0.0, cell, 0.0], wx + cell * 0.5, wy + cell * 0.5, wz + cell);
                            }
                        }
                    }
                }
            }
        }

        if mesh.is_empty() {
            None
        } else {
            Some(mesh)
        }
    }
}

enum Edge {
    North,
    South,
    West,
    East,
}

#[inline]
fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 1e-6 {
        [v[0] / len, v[1] / len, v[2] / len]
    } else {
        [0.0, 1.0, 0.0]
    }
}
