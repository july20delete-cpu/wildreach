//! Asynchronous multithreaded chunk streaming, LOD switching, frustum culling, and memory eviction.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use serde::{Deserialize, Serialize};

use crate::world::biomes::BiomeId;
use crate::world::structures::{generate_chunk_props, ChunkProps};
use crate::world::terrain::{TerrainEdit, TerrainGenerator, TerrainLod, TerrainMeshData, CHUNK_SIZE};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ChunkCoord {
    pub x: i32,
    pub z: i32,
}

impl ChunkCoord {
    pub fn from_world(x: f32, z: f32) -> Self {
        Self {
            x: (x / CHUNK_SIZE).floor() as i32,
            z: (z / CHUNK_SIZE).floor() as i32,
        }
    }

    pub fn world_center(self) -> [f32; 2] {
        [
            (self.x as f32 + 0.5) * CHUNK_SIZE,
            (self.z as f32 + 0.5) * CHUNK_SIZE,
        ]
    }

    pub fn dist_chunks_sq(self, other: ChunkCoord) -> i32 {
        let dx = self.x - other.x;
        let dz = self.z - other.z;
        dx * dx + dz * dz
    }
}

/// Complete generated CPU payload for a single terrain chunk.
#[derive(Clone, Debug)]
pub struct ChunkData {
    pub coord: ChunkCoord,
    pub lod: TerrainLod,
    pub terrain_mesh: TerrainMeshData,
    pub cave_mesh: Option<TerrainMeshData>,
    pub has_water: bool,
    pub min_height: f32,
    pub max_height: f32,
    pub dominant_biome: BiomeId,
    pub props: ChunkProps,
    pub last_touched_tick: u64,
    pub version: u64,
}

struct ChunkRequest {
    coord: ChunkCoord,
    lod: TerrainLod,
    edits: Vec<TerrainEdit>,
    version: u64,
}

/// Lightweight camera view cone used for prioritization and frustum culling without requiring GPU state.
#[derive(Clone, Copy, Debug)]
pub struct ViewCone {
    pub position: [f32; 3],
    pub forward_xz: [f32; 2],
    pub cos_half_fov: f32,
    pub max_distance: f32,
}

impl Default for ViewCone {
    fn default() -> Self {
        Self {
            position: [0.0, 12.0, 0.0],
            forward_xz: [0.0, -1.0],
            cos_half_fov: 0.25, // generous margin for shadow & peripheral chunks
            max_distance: 256.0,
        }
    }
}

impl ViewCone {
    /// Conservative bounding-sphere test in XZ for chunk frustum culling.
    pub fn intersects_chunk(&self, coord: ChunkCoord) -> bool {
        let [cx, cz] = coord.world_center();
        let dx = cx - self.position[0];
        let dz = cz - self.position[2];
        let radius = CHUNK_SIZE * 0.72;
        let dist_sq = dx * dx + dz * dz;
        let max_d = self.max_distance + radius;
        if dist_sq > max_d * max_d {
            return false;
        }
        // Always keep chunks immediately surrounding the player visible for shadows & turning.
        if dist_sq < (CHUNK_SIZE * 2.2) * (CHUNK_SIZE * 2.2) {
            return true;
        }
        let dist = dist_sq.sqrt();
        let fwd_len = (self.forward_xz[0] * self.forward_xz[0]
            + self.forward_xz[1] * self.forward_xz[1])
            .sqrt()
            .max(1e-5);
        let dot = (dx * self.forward_xz[0] + dz * self.forward_xz[1]) / (dist * fwd_len);
        // Expand angle slightly to account for chunk radius.
        let angular_pad = (radius / dist).min(0.65);
        dot >= (self.cos_half_fov - angular_pad)
    }
}

/// Manages chunk streaming, background worker threads, persistent edits, LOD, and memory limits.
pub struct ChunkManager {
    pub generator: TerrainGenerator,
    loaded: HashMap<ChunkCoord, ChunkData>,
    in_flight: HashSet<(ChunkCoord, TerrainLod)>,
    chunk_edits: HashMap<ChunkCoord, Vec<TerrainEdit>>,
    global_version: u64,
    tick: u64,

    req_tx: Option<Sender<ChunkRequest>>,
    res_rx: Mutex<Receiver<ChunkData>>,
    workers: Vec<JoinHandle<()>>,
    worker_count: usize,
    pending_versions: HashMap<ChunkCoord, u64>,
}

impl ChunkManager {
    pub fn new(seed: u64, worker_threads: usize) -> Self {
        let generator = TerrainGenerator::new(seed);
        let workers_n = worker_threads.clamp(1, 8);
        let (req_tx, req_rx) = mpsc::channel::<ChunkRequest>();
        let (res_tx, res_rx) = mpsc::channel::<ChunkData>();
        let shared_rx = Arc::new(Mutex::new(req_rx));
        let mut workers = Vec::with_capacity(workers_n);

        for i in 0..workers_n {
            let rx = Arc::clone(&shared_rx);
            let tx = res_tx.clone();
            let terrain = generator.clone();
            let handle = thread::Builder::new()
                .name(format!("wildreach-chunk-{}", i))
                .spawn(move || loop {
                    let req = {
                        let guard = match rx.lock() {
                            Ok(g) => g,
                            Err(_) => break,
                        };
                        guard.recv()
                    };
                    let Ok(req) = req else {
                        break;
                    };
                    let data = build_chunk_sync(&terrain, req.coord, req.lod, &req.edits, req.version);
                    if tx.send(data).is_err() {
                        break;
                    }
                })
                .expect("failed to spawn chunk worker thread");
            workers.push(handle);
        }

        Self {
            generator,
            loaded: HashMap::new(),
            in_flight: HashSet::new(),
            chunk_edits: HashMap::new(),
            global_version: 1,
            tick: 0,
            req_tx: Some(req_tx),
            res_rx: Mutex::new(res_rx),
            workers,
            worker_count: workers_n,
            pending_versions: HashMap::new(),
        }
    }

    pub fn worker_count(&self) -> usize {
        self.worker_count
    }

    pub fn loaded_count(&self) -> usize {
        self.loaded.len()
    }

    pub fn in_flight_count(&self) -> usize {
        self.in_flight.len()
    }

    pub fn loaded_chunks(&self) -> impl Iterator<Item = (&ChunkCoord, &ChunkData)> {
        self.loaded.iter()
    }

    pub fn get_chunk(&self, coord: ChunkCoord) -> Option<&ChunkData> {
        self.loaded.get(&coord)
    }

    pub fn all_edits(&self) -> Vec<TerrainEdit> {
        let mut all = Vec::new();
        for list in self.chunk_edits.values() {
            all.extend_from_slice(list);
        }
        all
    }

    pub fn load_edits(&mut self, edits: &[TerrainEdit]) {
        self.chunk_edits.clear();
        for &edit in edits {
            self.record_edit(edit);
        }
    }

    /// Applies a persistent terrain edit and returns affected chunks that should regenerate.
    pub fn apply_edit(&mut self, edit: TerrainEdit) -> Vec<ChunkCoord> {
        let touched = self.record_edit(edit);
        self.global_version += 1;
        let version = self.global_version;
        for coord in &touched {
            if let Some(chunk) = self.loaded.get_mut(coord) {
                chunk.version = 0; // force refresh
            }
            self.pending_versions.insert(*coord, version);
            if let Some(tx) = &self.req_tx {
                let edits = self.edits_for_chunk(*coord);
                let lod = self
                    .loaded
                    .get(coord)
                    .map(|c| c.lod)
                    .unwrap_or(TerrainLod::Lod0);
                let _ = tx.send(ChunkRequest {
                    coord: *coord,
                    lod,
                    edits,
                    version,
                });
                self.in_flight.insert((*coord, lod));
            }
        }
        touched
    }

    fn record_edit(&mut self, edit: TerrainEdit) -> Vec<ChunkCoord> {
        let min_cx = ((edit.center[0] - edit.radius - 1.0) / CHUNK_SIZE).floor() as i32;
        let max_cx = ((edit.center[0] + edit.radius + 1.0) / CHUNK_SIZE).floor() as i32;
        let min_cz = ((edit.center[2] - edit.radius - 1.0) / CHUNK_SIZE).floor() as i32;
        let max_cz = ((edit.center[2] + edit.radius + 1.0) / CHUNK_SIZE).floor() as i32;
        let mut touched = Vec::new();
        for cz in min_cz..=max_cz {
            for cx in min_cx..=max_cx {
                let coord = ChunkCoord { x: cx, z: cz };
                self.chunk_edits.entry(coord).or_default().push(edit);
                touched.push(coord);
            }
        }
        touched
    }

    pub fn edits_for_chunk(&self, coord: ChunkCoord) -> Vec<TerrainEdit> {
        self.chunk_edits.get(&coord).cloned().unwrap_or_default()
    }

    /// Chooses LOD based on chunk distance from camera.
    pub fn desired_lod(chunk_dist_sq: i32, view_distance_chunks: i32) -> TerrainLod {
        let r0 = (view_distance_chunks / 3).max(2);
        let r1 = ((view_distance_chunks * 2) / 3).max(4);
        if chunk_dist_sq <= r0 * r0 {
            TerrainLod::Lod0
        } else if chunk_dist_sq <= r1 * r1 {
            TerrainLod::Lod1
        } else {
            TerrainLod::Lod2
        }
    }

    /// Streams in chunks around `view`, drains completed worker outputs, and evicts distant chunks.
    /// Returns `(newly_ready, evicted)`.
    pub fn update(
        &mut self,
        view: ViewCone,
        view_distance_chunks: i32,
        max_cached_chunks: usize,
        max_uploads_per_frame: usize,
    ) -> (Vec<ChunkCoord>, Vec<ChunkCoord>) {
        self.tick += 1;
        let center = ChunkCoord::from_world(view.position[0], view.position[2]);
        let radius = view_distance_chunks.clamp(2, 16);
        let max_r_sq = radius * radius;

        // 1. Receive completed background chunks.
        let mut newly_ready = Vec::new();
        while let Ok(mut data) = self.res_rx.lock().unwrap_or_else(|e| e.into_inner()).try_recv() {
            self.in_flight.remove(&(data.coord, data.lod));
            if let Some(&expected) = self.pending_versions.get(&data.coord) {
                if data.version < expected {
                    continue; // discard stale build
                }
            }
            let dist_sq = data.coord.dist_chunks_sq(center);
            if dist_sq > (radius + 2) * (radius + 2) {
                continue;
            }
            data.last_touched_tick = self.tick;
            let coord = data.coord;
            self.loaded.insert(coord, data);
            newly_ready.push(coord);
        }

        // 2. Collect desired missing/outdated LOD chunks prioritized by distance & view cone.
        let mut candidates: Vec<(i32, ChunkCoord, TerrainLod)> = Vec::new();
        for dz in -radius..=radius {
            for dx in -radius..=radius {
                let d2 = dx * dx + dz * dz;
                if d2 > max_r_sq {
                    continue;
                }
                let coord = ChunkCoord {
                    x: center.x + dx,
                    z: center.z + dz,
                };
                let target_lod = Self::desired_lod(d2, radius);
                let needs_build = match self.loaded.get_mut(&coord) {
                    Some(c) => {
                        c.last_touched_tick = self.tick;
                        let expected = self.pending_versions.get(&coord).copied().unwrap_or(1);
                        c.lod != target_lod || c.version < expected
                    }
                    None => true,
                };
                if needs_build && !self.in_flight.contains(&(coord, target_lod)) {
                    let priority_penalty = if view.intersects_chunk(coord) { 0 } else { 100 };
                    candidates.push((d2 + priority_penalty, coord, target_lod));
                }
            }
        }
        candidates.sort_by_key(|c| c.0);

        if let Some(tx) = &self.req_tx {
            for (_, coord, lod) in candidates.into_iter().take(max_uploads_per_frame.max(1)) {
                let version = self.pending_versions.get(&coord).copied().unwrap_or(1);
                let edits = self.edits_for_chunk(coord);
                if tx
                    .send(ChunkRequest {
                        coord,
                        lod,
                        edits,
                        version,
                    })
                    .is_ok()
                {
                    self.in_flight.insert((coord, lod));
                }
            }
        }

        // 3. Evict chunks beyond unload hysteresis or above memory cap (LRU).
        let unload_r_sq = (radius + 2) * (radius + 2);
        let mut evicted = Vec::new();
        self.loaded.retain(|coord, _| {
            if coord.dist_chunks_sq(center) > unload_r_sq {
                evicted.push(*coord);
                false
            } else {
                true
            }
        });

        let cap = max_cached_chunks.max(25);
        if self.loaded.len() > cap {
            let mut order: Vec<(u64, i32, ChunkCoord)> = self
                .loaded
                .values()
                .map(|c| (c.last_touched_tick, -c.coord.dist_chunks_sq(center), c.coord))
                .collect();
            order.sort();
            let remove_count = self.loaded.len() - cap;
            for (_, _, coord) in order.into_iter().take(remove_count) {
                self.loaded.remove(&coord);
                evicted.push(coord);
            }
        }

        (newly_ready, evicted)
    }

    /// Blocks briefly to synchronously generate a chunk (useful for spawn ground readiness & tests).
    pub fn ensure_chunk_sync(&mut self, coord: ChunkCoord, lod: TerrainLod) -> &ChunkData {
        let edits = self.edits_for_chunk(coord);
        let version = self.pending_versions.get(&coord).copied().unwrap_or(1);
        let mut data = build_chunk_sync(&self.generator, coord, lod, &edits, version);
        data.last_touched_tick = self.tick;
        self.loaded.entry(coord).or_insert(data)
    }

    /// Queries ground height accounting for loaded chunk edits.
    pub fn query_height(&self, x: f32, z: f32) -> f32 {
        let coord = ChunkCoord::from_world(x, z);
        let edits = self.chunk_edits.get(&coord).map(Vec::as_slice).unwrap_or(&[]);
        self.generator.surface_height(x, z, edits)
    }

    pub fn query_normal(&self, x: f32, z: f32) -> [f32; 3] {
        let coord = ChunkCoord::from_world(x, z);
        let edits = self.chunk_edits.get(&coord).map(Vec::as_slice).unwrap_or(&[]);
        self.generator.surface_normal(x, z, edits)
    }

    pub fn query_biome(&self, x: f32, z: f32) -> BiomeId {
        let coord = ChunkCoord::from_world(x, z);
        let edits = self.chunk_edits.get(&coord).map(Vec::as_slice).unwrap_or(&[]);
        self.generator.dominant_biome(x, z, edits)
    }

    pub fn is_solid(&self, x: f32, y: f32, z: f32) -> bool {
        let coord = ChunkCoord::from_world(x, z);
        let edits = self.chunk_edits.get(&coord).map(Vec::as_slice).unwrap_or(&[]);
        self.generator.is_solid(x, y, z, edits)
    }
}

impl Drop for ChunkManager {
    fn drop(&mut self) {
        self.req_tx.take();
        for handle in self.workers.drain(..) {
            let _ = handle.join();
        }
    }
}

/// Pure CPU chunk generation entry point executed by worker threads and synchronous bootstrap.
pub fn build_chunk_sync(
    generator: &TerrainGenerator,
    coord: ChunkCoord,
    lod: TerrainLod,
    edits: &[TerrainEdit],
    version: u64,
) -> ChunkData {
    let terrain_mesh = generator.build_chunk_mesh(coord.x, coord.z, lod, edits);
    let mut min_h = f32::INFINITY;
    let mut max_h = f32::NEG_INFINITY;
    for p in &terrain_mesh.positions {
        min_h = min_h.min(p[1]);
        max_h = max_h.max(p[1]);
    }
    let has_water = min_h < generator.sea_level + 0.35;
    let cave_mesh = if matches!(lod, TerrainLod::Lod0) {
        generator.build_cave_mesh(coord.x, coord.z, edits)
    } else {
        None
    };
    let [cx, cz] = coord.world_center();
    let dominant_biome = generator.dominant_biome(cx, cz, edits);
    let props = if matches!(lod, TerrainLod::Lod0 | TerrainLod::Lod1) {
        generate_chunk_props(generator, coord.x, coord.z, edits)
    } else {
        ChunkProps::default()
    };

    ChunkData {
        coord,
        lod,
        terrain_mesh,
        cave_mesh,
        has_water,
        min_height: min_h,
        max_height: max_h,
        dominant_biome,
        props,
        last_touched_tick: 0,
        version,
    }
}
