//! Deterministic seeded noise, climate fields, and smooth biome blending.

use serde::{Deserialize, Serialize};

/// Identifiers for every surface and aquatic biome in Wildreach.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BiomeId {
    DeepOcean,
    Ocean,
    Beach,
    River,
    Grassland,
    TemperateForest,
    DenseForest,
    Desert,
    Savanna,
    Alpine,
    SnowyPeaks,
    Tundra,
}

impl BiomeId {
    pub const ALL: [BiomeId; 12] = [
        BiomeId::DeepOcean,
        BiomeId::Ocean,
        BiomeId::Beach,
        BiomeId::River,
        BiomeId::Grassland,
        BiomeId::TemperateForest,
        BiomeId::DenseForest,
        BiomeId::Desert,
        BiomeId::Savanna,
        BiomeId::Alpine,
        BiomeId::SnowyPeaks,
        BiomeId::Tundra,
    ];

    pub fn display_name(self) -> &'static str {
        match self {
            BiomeId::DeepOcean => "Deep Ocean",
            BiomeId::Ocean => "Ocean",
            BiomeId::Beach => "Coastal Beach",
            BiomeId::River => "River Valley",
            BiomeId::Grassland => "Verdant Grassland",
            BiomeId::TemperateForest => "Timber Forest",
            BiomeId::DenseForest => "Elderwood Forest",
            BiomeId::Desert => "Sunbaked Desert",
            BiomeId::Savanna => "Golden Savanna",
            BiomeId::Alpine => "Alpine Ridge",
            BiomeId::SnowyPeaks => "Frostpeak Mountains",
            BiomeId::Tundra => "Frozen Tundra",
        }
    }

    /// Ambient temperature offset in degrees Celsius (relative to 16°C temperate baseline).
    pub fn temperature_offset_c(self) -> f32 {
        match self {
            BiomeId::DeepOcean => -4.0,
            BiomeId::Ocean => -2.0,
            BiomeId::Beach => 4.0,
            BiomeId::River => -1.0,
            BiomeId::Grassland => 1.0,
            BiomeId::TemperateForest => -1.0,
            BiomeId::DenseForest => 0.0,
            BiomeId::Desert => 16.0,
            BiomeId::Savanna => 10.0,
            BiomeId::Alpine => -10.0,
            BiomeId::SnowyPeaks => -22.0,
            BiomeId::Tundra => -16.0,
        }
    }

    /// Base PBR ground albedo (linear RGB) and roughness.
    pub fn ground_pbr(self) -> ([f32; 3], f32) {
        match self {
            BiomeId::DeepOcean => ([0.04, 0.06, 0.09], 0.88),
            BiomeId::Ocean => ([0.14, 0.13, 0.10], 0.84),
            BiomeId::Beach => ([0.58, 0.50, 0.34], 0.78),
            BiomeId::River => ([0.20, 0.19, 0.15], 0.72),
            BiomeId::Grassland => ([0.14, 0.30, 0.09], 0.86),
            BiomeId::TemperateForest => ([0.11, 0.22, 0.08], 0.90),
            BiomeId::DenseForest => ([0.07, 0.16, 0.06], 0.92),
            BiomeId::Desert => ([0.62, 0.48, 0.26], 0.88),
            BiomeId::Savanna => ([0.36, 0.31, 0.11], 0.89),
            BiomeId::Alpine => ([0.24, 0.25, 0.24], 0.82),
            BiomeId::SnowyPeaks => ([0.82, 0.86, 0.92], 0.58),
            BiomeId::Tundra => ([0.48, 0.52, 0.50], 0.76),
        }
    }

    /// Typical tree density per 32x32m chunk.
    pub fn tree_density(self) -> f32 {
        match self {
            BiomeId::DeepOcean | BiomeId::Ocean => 0.0,
            BiomeId::Beach => 0.18,
            BiomeId::River => 0.32,
            BiomeId::Grassland => 0.28,
            BiomeId::TemperateForest => 0.95,
            BiomeId::DenseForest => 1.45,
            BiomeId::Desert => 0.14,
            BiomeId::Savanna => 0.26,
            BiomeId::Alpine => 0.28,
            BiomeId::SnowyPeaks => 0.04,
            BiomeId::Tundra => 0.16,
        }
    }

    /// Foliage tuft & grass blade density multiplier.
    pub fn grass_density(self) -> f32 {
        match self {
            BiomeId::DeepOcean | BiomeId::Ocean | BiomeId::SnowyPeaks => 0.0,
            BiomeId::Beach => 0.15,
            BiomeId::Desert => 0.08,
            BiomeId::River => 0.85,
            BiomeId::Grassland => 1.0,
            BiomeId::TemperateForest => 0.80,
            BiomeId::DenseForest => 0.92,
            BiomeId::Savanna => 0.65,
            BiomeId::Alpine => 0.22,
            BiomeId::Tundra => 0.18,
        }
    }

    /// Primary tree species spawned in this biome.
    pub fn primary_tree_species(self) -> TreeSpecies {
        match self {
            BiomeId::Beach => TreeSpecies::Palm,
            BiomeId::TemperateForest => TreeSpecies::Oak,
            BiomeId::DenseForest => TreeSpecies::Birch,
            BiomeId::Desert => TreeSpecies::Cactus,
            BiomeId::Savanna => TreeSpecies::Acacia,
            BiomeId::Alpine | BiomeId::SnowyPeaks | BiomeId::Tundra => TreeSpecies::Pine,
            BiomeId::Grassland | BiomeId::River => TreeSpecies::Oak,
            BiomeId::Ocean | BiomeId::DeepOcean => TreeSpecies::Deadwood,
        }
    }

    /// Returns whether snowfall naturally replaces rain in this biome.
    pub fn is_cold(self) -> bool {
        matches!(self, BiomeId::SnowyPeaks | BiomeId::Tundra | BiomeId::Alpine)
    }

    /// Returns whether rain is rare (desert dry climate).
    pub fn is_arid(self) -> bool {
        matches!(self, BiomeId::Desert)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TreeSpecies {
    Oak,
    Pine,
    Birch,
    Palm,
    Acacia,
    Cactus,
    Deadwood,
}

impl TreeSpecies {
    pub fn bark_color(self) -> [f32; 3] {
        match self {
            TreeSpecies::Oak => [0.22, 0.14, 0.08],
            TreeSpecies::Pine => [0.18, 0.10, 0.07],
            TreeSpecies::Birch => [0.76, 0.74, 0.69],
            TreeSpecies::Palm => [0.32, 0.24, 0.15],
            TreeSpecies::Acacia => [0.26, 0.18, 0.12],
            TreeSpecies::Cactus => [0.14, 0.34, 0.12],
            TreeSpecies::Deadwood => [0.24, 0.21, 0.18],
        }
    }

    pub fn foliage_color(self) -> [f32; 3] {
        match self {
            TreeSpecies::Oak => [0.13, 0.32, 0.09],
            TreeSpecies::Pine => [0.06, 0.20, 0.09],
            TreeSpecies::Birch => [0.26, 0.42, 0.12],
            TreeSpecies::Palm => [0.18, 0.36, 0.10],
            TreeSpecies::Acacia => [0.32, 0.36, 0.10],
            TreeSpecies::Cactus => [0.14, 0.34, 0.12],
            TreeSpecies::Deadwood => [0.28, 0.22, 0.14],
        }
    }
}

/// Sampled climate variables at world `(x, z)`.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct ClimateSample {
    /// -1.0 (deep ocean) .. +1.0 (inland plateau).
    pub continentalness: f32,
    /// -1.0 (rugged peaks) .. +1.0 (flat eroded plains).
    pub erosion: f32,
    /// -1.0 .. +1.0 ridge/detail factor.
    pub weirdness: f32,
    /// -1.0 (polar) .. +1.0 (equatorial).
    pub temperature: f32,
    /// -1.0 (arid) .. +1.0 (humid).
    pub humidity: f32,
    /// 0.0 (no river) .. 1.0 (river centerline).
    pub river_factor: f32,
}

/// Smoothly blended biome descriptor for terrain texturing and flora.
#[derive(Clone, Copy, Debug)]
pub struct BiomeInfo {
    pub dominant: BiomeId,
    pub albedo: [f32; 3],
    pub roughness: f32,
    pub snow_weight: f32,
    pub sand_weight: f32,
    pub rock_weight: f32,
    pub grass_weight: f32,
    pub wetness: f32,
    pub climate: ClimateSample,
}

/// Fast deterministic SplitMix64 hash suitable for world generation.
#[inline]
pub fn hash_u64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[inline]
pub fn hash_2i(seed: u64, x: i32, z: i32) -> u64 {
    let a = (x as i64 as u64).wrapping_mul(0x517C_C1B7_2722_0A95);
    let b = (z as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    hash_u64(seed ^ a ^ b.rotate_left(23))
}

#[inline]
pub fn hash_3i(seed: u64, x: i32, y: i32, z: i32) -> u64 {
    let a = (x as i64 as u64).wrapping_mul(0x517C_C1B7_2722_0A95);
    let b = (y as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB);
    let c = (z as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    hash_u64(seed ^ a ^ b.rotate_left(17) ^ c.rotate_left(37))
}

#[inline]
pub fn hash_to_unit_f32(h: u64) -> f32 {
    ((h >> 40) as f32) * (1.0 / ((1u32 << 24) as f32))
}

/// Quintic smoothstep interpolation curve (`6t^5 - 15t^4 + 10t^3`) for C2-continuous normals.
#[inline]
pub fn fade(t: f32) -> f32 {
    t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

#[inline]
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
pub fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn grad2(hash: u64, dx: f32, dz: f32) -> f32 {
    match hash & 7 {
        0 => dx + dz,
        1 => -dx + dz,
        2 => dx - dz,
        3 => -dx - dz,
        4 => dx * 1.414_213_5,
        5 => -dx * 1.414_213_5,
        6 => dz * 1.414_213_5,
        _ => -dz * 1.414_213_5,
    }
}

#[inline]
fn grad3(hash: u64, dx: f32, dy: f32, dz: f32) -> f32 {
    match hash & 15 {
        0 => dx + dy,
        1 => -dx + dy,
        2 => dx - dy,
        3 => -dx - dy,
        4 => dx + dz,
        5 => -dx + dz,
        6 => dx - dz,
        7 => -dx - dz,
        8 => dy + dz,
        9 => -dy + dz,
        10 => dy - dz,
        11 => -dy - dz,
        12 => dy + dx,
        13 => -dy + dz,
        14 => -dx + dy,
        _ => -dy - dz,
    }
}

/// Deterministic 2D gradient noise in approximately `[-1.0, 1.0]`.
pub fn perlin_2d(seed: u64, x: f32, z: f32) -> f32 {
    let xi = x.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - xi as f32;
    let zf = z - zi as f32;
    let u = fade(xf);
    let v = fade(zf);

    let g00 = grad2(hash_2i(seed, xi, zi), xf, zf);
    let g10 = grad2(hash_2i(seed, xi + 1, zi), xf - 1.0, zf);
    let g01 = grad2(hash_2i(seed, xi, zi + 1), xf, zf - 1.0);
    let g11 = grad2(hash_2i(seed, xi + 1, zi + 1), xf - 1.0, zf - 1.0);

    let nx0 = lerp(g00, g10, u);
    let nx1 = lerp(g01, g11, u);
    lerp(nx0, nx1, v) * 0.72
}

/// Deterministic 3D gradient noise in approximately `[-1.0, 1.0]` used for caves and clouds.
pub fn perlin_3d(seed: u64, x: f32, y: f32, z: f32) -> f32 {
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let zi = z.floor() as i32;
    let xf = x - xi as f32;
    let yf = y - yi as f32;
    let zf = z - zi as f32;
    let u = fade(xf);
    let v = fade(yf);
    let w = fade(zf);

    let c000 = grad3(hash_3i(seed, xi, yi, zi), xf, yf, zf);
    let c100 = grad3(hash_3i(seed, xi + 1, yi, zi), xf - 1.0, yf, zf);
    let c010 = grad3(hash_3i(seed, xi, yi + 1, zi), xf, yf - 1.0, zf);
    let c110 = grad3(hash_3i(seed, xi + 1, yi + 1, zi), xf - 1.0, yf - 1.0, zf);
    let c001 = grad3(hash_3i(seed, xi, yi, zi + 1), xf, yf, zf - 1.0);
    let c101 = grad3(hash_3i(seed, xi + 1, yi, zi + 1), xf - 1.0, yf, zf - 1.0);
    let c011 = grad3(hash_3i(seed, xi, yi + 1, zi + 1), xf, yf - 1.0, zf - 1.0);
    let c111 = grad3(
        hash_3i(seed, xi + 1, yi + 1, zi + 1),
        xf - 1.0,
        yf - 1.0,
        zf - 1.0,
    );

    let x00 = lerp(c000, c100, u);
    let x10 = lerp(c010, c110, u);
    let x01 = lerp(c001, c101, u);
    let x11 = lerp(c011, c111, u);
    let y0 = lerp(x00, x10, v);
    let y1 = lerp(x01, x11, v);
    lerp(y0, y1, w) * 0.85
}

/// Multi-octave fractional Brownian motion in `[-1, 1]`.
pub fn fbm_2d(seed: u64, x: f32, z: f32, octaves: u32, lacunarity: f32, gain: f32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        sum += perlin_2d(seed.wrapping_add(i as u64 * 1013), x * freq, z * freq) * amp;
        norm += amp;
        freq *= lacunarity;
        amp *= gain;
    }
    if norm > 0.0 {
        (sum / norm).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Ridged multifractal noise in `[0, 1]` ideal for mountain spines and cliffs.
pub fn ridged_2d(seed: u64, x: f32, z: f32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        let n = perlin_2d(seed.wrapping_add(i as u64 * 1543), x * freq, z * freq);
        let ridge = 1.0 - n.abs();
        sum += ridge * ridge * amp;
        norm += amp;
        freq *= 2.05;
        amp *= 0.5;
    }
    if norm > 0.0 {
        (sum / norm).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// Deterministic 3D FBM in `[-1, 1]` for volumetric clouds and cavern chambers.
pub fn fbm_3d(seed: u64, x: f32, y: f32, z: f32, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;
    for i in 0..octaves {
        sum += perlin_3d(
            seed.wrapping_add(i as u64 * 2089),
            x * freq,
            y * freq,
            z * freq,
        ) * amp;
        norm += amp;
        freq *= 2.02;
        amp *= 0.5;
    }
    if norm > 0.0 {
        (sum / norm).clamp(-1.0, 1.0)
    } else {
        0.0
    }
}

/// Samples macro climate fields at world `(x, z)`.
pub fn sample_climate(seed: u64, x: f32, z: f32) -> ClimateSample {
    let warp_x = fbm_2d(seed.wrapping_add(11), x * 0.0008, z * 0.0008, 3, 2.0, 0.5) * 140.0;
    let warp_z = fbm_2d(seed.wrapping_add(29), x * 0.0008, z * 0.0008, 3, 2.0, 0.5) * 140.0;
    let wx = x + warp_x;
    let wz = z + warp_z;

    let mut continentalness = fbm_2d(seed.wrapping_add(101), wx * 0.00065, wz * 0.00065, 5, 2.0, 0.52);
    // Keep the starting region near (0, 0) safely above sea level so spawn is scenic land.
    let spawn_dist = (x * x + z * z).sqrt();
    let spawn_boost = (1.0 - smoothstep(140.0, 380.0, spawn_dist)) * 0.42;
    continentalness = (continentalness + spawn_boost).clamp(-1.0, 1.0);

    let erosion = fbm_2d(seed.wrapping_add(211), wx * 0.0011, wz * 0.0011, 4, 2.03, 0.5);
    let weirdness = fbm_2d(seed.wrapping_add(307), wx * 0.0017, wz * 0.0017, 4, 2.1, 0.48);
    let temperature = fbm_2d(seed.wrapping_add(409), x * 0.00055, z * 0.00055, 3, 2.0, 0.5);
    let humidity = fbm_2d(seed.wrapping_add(503), x * 0.00062, z * 0.00062, 3, 2.0, 0.5);

    // Winding rivers carved along the zero-crossing of a smooth warped noise field.
    let river_noise = fbm_2d(seed.wrapping_add(613), wx * 0.00125, wz * 0.00125, 3, 2.0, 0.5).abs();
    let inland_mask = smoothstep(-0.02, 0.25, continentalness);
    let river_factor = (1.0 - smoothstep(0.012, 0.055, river_noise)) * inland_mask;

    ClimateSample {
        continentalness,
        erosion,
        weirdness,
        temperature,
        humidity,
        river_factor,
    }
}

/// Determines dominant biome ID from climate, terrain elevation, and sea level.
pub fn classify_biome(climate: &ClimateSample, height: f32, sea_level: f32) -> BiomeId {
    let rel_h = height - sea_level;
    if rel_h < -14.0 {
        return BiomeId::DeepOcean;
    }
    if rel_h < -1.5 {
        return BiomeId::Ocean;
    }
    if climate.river_factor > 0.55 && rel_h < 10.0 {
        return BiomeId::River;
    }
    if rel_h < 3.6 && climate.continentalness < 0.24 {
        return BiomeId::Beach;
    }
    if rel_h > 64.0 || (rel_h > 48.0 && climate.temperature < 0.08) {
        return BiomeId::SnowyPeaks;
    }
    if rel_h > 36.0 {
        return BiomeId::Alpine;
    }
    if climate.temperature < -0.35 {
        return BiomeId::Tundra;
    }
    if climate.temperature > 0.28 {
        return if climate.humidity < -0.05 {
            BiomeId::Desert
        } else {
            BiomeId::Savanna
        };
    }
    if climate.humidity > 0.35 {
        BiomeId::DenseForest
    } else if climate.humidity > -0.05 {
        BiomeId::TemperateForest
    } else {
        BiomeId::Grassland
    }
}

/// Computes smooth blended PBR weights for a terrain vertex using climate, elevation, and slope.
pub fn evaluate_biome_blend(
    climate: ClimateSample,
    height: f32,
    slope_up: f32,
    sea_level: f32,
) -> BiomeInfo {
    let dominant = classify_biome(&climate, height, sea_level);
    let rel_h = height - sea_level;

    // Smooth elevation/climate weights prevent hard biome seams.
    let snow_alt = smoothstep(42.0 - climate.temperature * 16.0, 58.0 - climate.temperature * 16.0, rel_h);
    let tundra_snow = smoothstep(-0.28, -0.58, climate.temperature) * smoothstep(-1.0, 4.0, rel_h) * 0.72;
    let slope_clear = smoothstep(0.45, 0.78, slope_up);
    let snow_weight = (snow_alt.max(tundra_snow) * slope_clear).clamp(0.0, 1.0);

    let beach_band = (1.0 - smoothstep(1.2, 5.2, rel_h)) * smoothstep(-5.0, -0.5, rel_h);
    let desert_sand = smoothstep(0.18, 0.48, climate.temperature) * (1.0 - smoothstep(-0.18, 0.16, climate.humidity));
    let sand_weight = beach_band.max(desert_sand * (1.0 - snow_weight)).clamp(0.0, 1.0);

    let steep_rock = 1.0 - smoothstep(0.55, 0.86, slope_up);
    let alpine_rock = smoothstep(28.0, 44.0, rel_h) * 0.65;
    let rock_weight = steep_rock.max(alpine_rock * (1.0 - snow_weight * 0.75)).clamp(0.0, 1.0);

    let dry_grass = smoothstep(0.12, 0.35, climate.temperature) * smoothstep(-0.18, 0.16, climate.humidity);
    let forest_depth = smoothstep(-0.10, 0.45, climate.humidity) * (1.0 - desert_sand);
    let grass_base = (1.0 - sand_weight) * (1.0 - snow_weight) * (1.0 - rock_weight * 0.9);
    let grass_weight = (grass_base * smoothstep(-0.2, 1.8, rel_h)).clamp(0.0, 1.0);

    let lush_grass = [
        lerp(0.14, 0.08, forest_depth),
        lerp(0.31, 0.21, forest_depth),
        lerp(0.08, 0.06, forest_depth),
    ];
    let savanna_grass = [0.38, 0.32, 0.11];
    let grass_col = [
        lerp(lush_grass[0], savanna_grass[0], dry_grass),
        lerp(lush_grass[1], savanna_grass[1], dry_grass),
        lerp(lush_grass[2], savanna_grass[2], dry_grass),
    ];
    let sand_col = [0.60, 0.49, 0.30];
    let rock_col = [0.26, 0.26, 0.25];
    let snow_col = [0.85, 0.89, 0.94];
    let bed_col = [0.16, 0.14, 0.11];

    let mut albedo = grass_col;
    albedo = [
        lerp(albedo[0], sand_col[0], sand_weight),
        lerp(albedo[1], sand_col[1], sand_weight),
        lerp(albedo[2], sand_col[2], sand_weight),
    ];
    albedo = [
        lerp(albedo[0], rock_col[0], rock_weight),
        lerp(albedo[1], rock_col[1], rock_weight),
        lerp(albedo[2], rock_col[2], rock_weight),
    ];
    albedo = [
        lerp(albedo[0], snow_col[0], snow_weight),
        lerp(albedo[1], snow_col[1], snow_weight),
        lerp(albedo[2], snow_col[2], snow_weight),
    ];

    let underwater = 1.0 - smoothstep(-1.8, 0.6, rel_h);
    let river_wet = climate.river_factor * (1.0 - smoothstep(0.0, 4.0, rel_h));
    let wetness = underwater.max(river_wet * 0.85).clamp(0.0, 1.0);
    albedo = [
        lerp(albedo[0], bed_col[0], underwater * 0.65),
        lerp(albedo[1], bed_col[1], underwater * 0.65),
        lerp(albedo[2], bed_col[2], underwater * 0.65),
    ];

    let roughness = lerp(
        lerp(0.88, 0.80, rock_weight),
        0.56,
        snow_weight,
    );
    let roughness = lerp(roughness, 0.35, wetness * 0.7);

    BiomeInfo {
        dominant,
        albedo,
        roughness,
        snow_weight,
        sand_weight,
        rock_weight,
        grass_weight,
        wetness,
        climate,
    }
}
