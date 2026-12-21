//! Realistic water surface meshing, waterfall ribbons, and CPU Gerstner wave height sync.

use crate::world::structures::WaterfallAnchor;
use crate::world::terrain::{TerrainEdit, TerrainGenerator, TerrainMeshData, CHUNK_SIZE};

/// Evaluates Gerstner vertical displacement at `(x, z, time)` matching `assets/shaders/water.wgsl`.
/// Used for swimming depth, floating drops, and shoreline buoyancy sync.
pub fn sample_wave_height(
    x: f32,
    z: f32,
    sea_level: f32,
    depth: f32,
    wind_strength: f32,
    wave_quality_scale: f32,
    time: f32,
) -> f32 {
    if depth <= 0.0 {
        return sea_level;
    }
    let shore_damp = smoothstep(0.0, 2.4, depth);
    let wind = wind_strength.clamp(0.25, 2.5);
    let q = wave_quality_scale.clamp(0.2, 1.5);

    let y1 = gerstner_y(x, z, [0.86, 0.51], 0.14 * wind * q, 11.0, time);
    let y2 = gerstner_y(x, z, [-0.32, 0.94], 0.10 * wind * q, 6.4, time * 1.18);
    let y3 = gerstner_y(x, z, [0.44, -0.89], 0.06 * wind * q, 3.2, time * 1.45);
    sea_level + (y1 + y2 + y3) * shore_damp
}

fn gerstner_y(x: f32, z: f32, dir: [f32; 2], steep: f32, wavelength: f32, time: f32) -> f32 {
    let k = std::f32::consts::TAU / wavelength;
    let c = (9.8 / k).sqrt();
    let len = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-5);
    let dx = dir[0] / len;
    let dz = dir[1] / len;
    let phase = k * ((dx * x + dz * z) - c * time);
    (steep / k) * phase.sin()
}

/// Builds a subdivided water surface sheet for one chunk storing per-vertex seabed depth in `colors[..][3]`.
pub fn build_chunk_water_mesh(
    terrain: &TerrainGenerator,
    chunk_x: i32,
    chunk_z: i32,
    subdivisions: usize,
    edits: &[TerrainEdit],
) -> Option<TerrainMeshData> {
    let n = subdivisions.clamp(4, 32);
    let step = CHUNK_SIZE / n as f32;
    let origin_x = chunk_x as f32 * CHUNK_SIZE;
    let origin_z = chunk_z as f32 * CHUNK_SIZE;
    let stride = n + 1;

    let mut any_wet = false;
    let mut depths = Vec::with_capacity(stride * stride);
    for iz in 0..=n {
        for ix in 0..=n {
            let wx = origin_x + ix as f32 * step;
            let wz = origin_z + iz as f32 * step;
            let h = terrain.surface_height(wx, wz, edits);
            let d = (terrain.sea_level - h).max(-0.5);
            if d > 0.02 {
                any_wet = true;
            }
            depths.push(d.max(0.0));
        }
    }
    if !any_wet {
        return None;
    }

    let mut mesh = TerrainMeshData {
        positions: Vec::with_capacity(stride * stride),
        normals: Vec::with_capacity(stride * stride),
        uvs: Vec::with_capacity(stride * stride),
        colors: Vec::with_capacity(stride * stride),
        blend_weights: Vec::new(),
        indices: Vec::with_capacity(n * n * 6),
    };

    for iz in 0..=n {
        for ix in 0..=n {
            let lx = ix as f32 * step;
            let lz = iz as f32 * step;
            let depth = depths[iz * stride + ix];
            mesh.positions.push([lx, terrain.sea_level, lz]);
            mesh.normals.push([0.0, 1.0, 0.0]);
            mesh.uvs.push([lx / CHUNK_SIZE, lz / CHUNK_SIZE]);
            // Store precomputed seabed depth inside alpha channel.
            mesh.colors.push([0.08, 0.42, 0.56, depth]);
        }
    }

    for iz in 0..n {
        for ix in 0..n {
            let i00 = (iz * stride + ix) as u32;
            let i10 = i00 + 1;
            let i01 = ((iz + 1) * stride + ix) as u32;
            let i11 = i01 + 1;
            // Skip quads completely buried far inland.
            if depths[i00 as usize] > 0.0
                || depths[i10 as usize] > 0.0
                || depths[i01 as usize] > 0.0
                || depths[i11 as usize] > 0.0
            {
                mesh.indices.extend_from_slice(&[i00, i01, i10, i10, i01, i11]);
            }
        }
    }

    if mesh.is_empty() {
        None
    } else {
        Some(mesh)
    }
}

/// Builds a vertical waterfall curtain mesh with cascading UVs.
pub fn build_waterfall_mesh(anchor: &WaterfallAnchor) -> TerrainMeshData {
    let hw = anchor.width * 0.5;
    let perp_x = -anchor.direction[1] * hw;
    let perp_z = anchor.direction[0] * hw;
    let ox = anchor.origin[0];
    let oy = anchor.origin[1];
    let oz = anchor.origin[2];
    let fx = anchor.direction[0] * 1.4;
    let fz = anchor.direction[1] * 1.4;

    TerrainMeshData {
        positions: vec![
            [ox - perp_x, oy, oz - perp_z],
            [ox + perp_x, oy, oz + perp_z],
            [ox + perp_x + fx, oy - anchor.drop_height, oz + perp_z + fz],
            [ox - perp_x + fx, oy - anchor.drop_height, oz - perp_z + fz],
        ],
        normals: vec![[anchor.direction[0], 0.15, anchor.direction[1]]; 4],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [1.0, 3.0], [0.0, 3.0]],
        colors: vec![
            [0.72, 0.88, 0.96, 0.72],
            [0.72, 0.88, 0.96, 0.72],
            [0.92, 0.96, 1.0, 0.88],
            [0.92, 0.96, 1.0, 0.88],
        ],
        blend_weights: Vec::new(),
        indices: vec![0, 2, 1, 0, 3, 2],
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
