//! Shader asset references, uniform structs matching WGSL layouts, and procedural PBR texture generation.

use crate::world::biomes::{fbm_2d, lerp};

pub const TERRAIN_SHADER_PATH: &str = "shaders/terrain.wgsl";
pub const WATER_SHADER_PATH: &str = "shaders/water.wgsl";
pub const FOLIAGE_SHADER_PATH: &str = "shaders/foliage.wgsl";
pub const SKY_SHADER_PATH: &str = "shaders/sky.wgsl";
pub const WEATHER_RAIN_SHADER_PATH: &str = "shaders/weather_rain.wgsl";
pub const POST_FX_SHADER_PATH: &str = "shaders/post_fx.wgsl";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PbrMaterialKind {
    Grass,
    Sand,
    GraniteRock,
    Snow,
    TimberPlanks,
    CarvedStone,
    TreeBark,
}

/// CPU-synthesized seamless RGBA8 PBR texture maps ready for GPU upload.
#[derive(Clone, Debug)]
pub struct ProceduralPbrTextures {
    pub size: u32,
    pub albedo_rgba: Vec<u8>,
    pub normal_rgba: Vec<u8>,
    pub roughness_rgba: Vec<u8>,
}

/// Generates seamless albedo, normal, and roughness maps for a surface material.
pub fn generate_pbr_textures(kind: PbrMaterialKind, size: u32) -> ProceduralPbrTextures {
    let dim = size.clamp(16, 2048) as usize;
    let mut height_field = vec![0.0_f32; dim * dim];
    let mut albedo_rgba = vec![0u8; dim * dim * 4];
    let mut normal_rgba = vec![0u8; dim * dim * 4];
    let mut roughness_rgba = vec![0u8; dim * dim * 4];

    let seed = match kind {
        PbrMaterialKind::Grass => 101u64,
        PbrMaterialKind::Sand => 202,
        PbrMaterialKind::GraniteRock => 303,
        PbrMaterialKind::Snow => 404,
        PbrMaterialKind::TimberPlanks => 505,
        PbrMaterialKind::CarvedStone => 606,
        PbrMaterialKind::TreeBark => 707,
    };

    for y in 0..dim {
        let v = y as f32 / dim as f32;
        for x in 0..dim {
            let u = x as f32 / dim as f32;
            // Tileable coordinates via periodic trig warp on domain.
            let px = (u * std::f32::consts::TAU).cos() * 2.2 + 4.0;
            let py = (v * std::f32::consts::TAU).sin() * 2.2 + 4.0;
            let n = fbm_2d(seed, px, py, 4, 2.0, 0.5) * 0.5 + 0.5;
            let detail = fbm_2d(seed + 77, px * 3.1, py * 3.1, 3, 2.1, 0.5) * 0.5 + 0.5;

            let (rgb, h, rough) = match kind {
                PbrMaterialKind::Grass => {
                    let h = lerp(n, detail, 0.45);
                    ([lerp(0.10, 0.24, h), lerp(0.24, 0.44, h), lerp(0.06, 0.13, h)], h, lerp(0.80, 0.96, 1.0 - h))
                }
                PbrMaterialKind::Sand => {
                    let ripple = ((v * 10.0 + n * 1.8) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                    let h = lerp(ripple, detail, 0.35);
                    ([lerp(0.55, 0.72, h), lerp(0.45, 0.60, h), lerp(0.26, 0.38, h)], h, lerp(0.76, 0.92, detail))
                }
                PbrMaterialKind::GraniteRock => {
                    let strata = ((v * 5.0 + n * 2.4) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                    let h = lerp(n, strata, 0.5);
                    let g = lerp(0.20, 0.46, h);
                    ([g, g * 0.99, g * 0.97], h, lerp(0.68, 0.92, 1.0 - detail))
                }
                PbrMaterialKind::Snow => {
                    let h = lerp(n, detail, 0.3);
                    ([lerp(0.78, 0.94, h), lerp(0.83, 0.96, h), lerp(0.90, 0.99, h)], h, lerp(0.40, 0.68, 1.0 - detail))
                }
                PbrMaterialKind::TimberPlanks => {
                    let plank_seam = if (y % (dim / 4).max(4)) < 2 { 0.25 } else { 1.0 };
                    let grain = ((u * 2.0 + n * 0.65) * 28.0).sin() * 0.5 + 0.5;
                    let h = lerp(grain, detail, 0.35) * plank_seam;
                    ([lerp(0.32, 0.58, h), lerp(0.20, 0.39, h), lerp(0.10, 0.21, h)], h, lerp(0.66, 0.88, 1.0 - grain))
                }
                PbrMaterialKind::CarvedStone => {
                    let row = (y / (dim / 4).max(4)) % 2;
                    let mortar_y = (y % (dim / 4).max(4)) < 2;
                    let mortar_x = ((x + row * (dim / 4)) % (dim / 2).max(4)) < 2;
                    let mask = if mortar_x || mortar_y { 0.32 } else { 1.0 };
                    let h = lerp(n, detail, 0.4) * mask;
                    let g = lerp(0.28, 0.58, h);
                    ([g, g * 1.01, g * 1.02], h, lerp(0.70, 0.94, 1.0 - mask * detail))
                }
                PbrMaterialKind::TreeBark => {
                    let furrow = ((u * 14.0 + n * 2.2) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
                    let h = lerp(furrow, detail, 0.3);
                    ([lerp(0.14, 0.30, h), lerp(0.09, 0.19, h), lerp(0.05, 0.12, h)], h, lerp(0.84, 0.98, 1.0 - furrow))
                }
            };

            let idx = y * dim + x;
            height_field[idx] = h;
            let o = idx * 4;
            albedo_rgba[o] = (rgb[0].clamp(0.0, 1.0) * 255.0) as u8;
            albedo_rgba[o + 1] = (rgb[1].clamp(0.0, 1.0) * 255.0) as u8;
            albedo_rgba[o + 2] = (rgb[2].clamp(0.0, 1.0) * 255.0) as u8;
            albedo_rgba[o + 3] = 255;

            let r8 = (rough.clamp(0.0, 1.0) * 255.0) as u8;
            roughness_rgba[o] = r8;
            roughness_rgba[o + 1] = r8;
            roughness_rgba[o + 2] = r8;
            roughness_rgba[o + 3] = 255;
        }
    }

    // Derive tangent-space normal map from wrapped height gradients.
    let strength = 2.4_f32;
    for y in 0..dim {
        let ym = (y + dim - 1) % dim;
        let yp = (y + 1) % dim;
        for x in 0..dim {
            let xm = (x + dim - 1) % dim;
            let xp = (x + 1) % dim;
            let dx = (height_field[y * dim + xp] - height_field[y * dim + xm]) * strength;
            let dy = (height_field[yp * dim + x] - height_field[ym * dim + x]) * strength;
            let nx = -dx;
            let ny = -dy;
            let nz = 1.0_f32;
            let len = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-5);
            let o = (y * dim + x) * 4;
            normal_rgba[o] = ((nx / len * 0.5 + 0.5) * 255.0) as u8;
            normal_rgba[o + 1] = ((ny / len * 0.5 + 0.5) * 255.0) as u8;
            normal_rgba[o + 2] = ((nz / len * 0.5 + 0.5) * 255.0) as u8;
            normal_rgba[o + 3] = 255;
        }
    }

    ProceduralPbrTextures {
        size: dim as u32,
        albedo_rgba,
        normal_rgba,
        roughness_rgba,
    }
}

/// CPU/GPU uniform struct matching `assets/shaders/terrain.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct TerrainUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub moon_dir: [f32; 4],
    pub ambient_color: [f32; 4],
    pub fog_color: [f32; 4],
    pub grading: [f32; 4],
}

/// CPU/GPU uniform struct matching `assets/shaders/water.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct WaterUniforms {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_zenith: [f32; 4],
    pub shallow_col: [f32; 4],
    pub deep_col: [f32; 4],
}

/// CPU/GPU uniform struct matching `assets/shaders/sky.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct SkyUniforms {
    pub inv_view_proj: [[f32; 4]; 4],
    pub sun_dir: [f32; 4],
    pub moon_dir: [f32; 4],
    pub zenith_col: [f32; 4],
    pub horizon_col: [f32; 4],
    pub weather: [f32; 4],
}

#[cfg(feature = "desktop")]
pub fn build_bevy_mesh(data: &crate::world::terrain::TerrainMeshData) -> bevy::prelude::Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};
    use bevy::prelude::Mesh;

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, data.positions.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, data.normals.clone());
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, data.uvs.clone());
    if !data.colors.is_empty() {
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, data.colors.clone());
    }
    mesh.insert_indices(Indices::U32(data.indices.clone()));
    mesh
}
