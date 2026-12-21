# Wildreach

An original, realistic 3D open-world survival sandbox game built with **Rust**, **Bevy 0.20**, **WGPU**, and **WGSL**.

## Features Implemented

### 1. Procedural Open World (`src/world/`)
- **Smooth Terrain (`terrain.rs`)**: Domain-warped continental shelves, ridged multifractal mountains, rolling hills, sand dunes, winding carved rivers, 3D cave SDF (`cheese + spaghetti` caverns), ore veins (Stone, Coal, Copper, Iron, Gold, Crystal), persistent spherical excavation/sculpting edits, and **LOD0 / LOD1 / LOD2** skirted heightfield meshes (zero T-junction cracks).
- **Chunk Streaming (`chunks.rs`)**: Multithreaded asynchronous worker pool (`std::thread` + `mpsc`), view-cone frustum prioritization & culling, LOD selection by distance, LRU memory budget eviction, and edit invalidation.
- **Biomes (`biomes.rs`)**: 12 smoothly blended biomes (`DeepOcean`, `Ocean`, `Beach`, `River`, `Grassland`, `TemperateForest`, `DenseForest`, `Desert`, `Savanna`, `Alpine`, `SnowyPeaks`, `Tundra`) driven by continentalness, erosion, weirdness, temperature, humidity, and river factor.
- **Structures & Props (`structures.rs`)**: Deterministic trees (Oak, Pine, Birch, Palm, Acacia, Cactus, Deadwood), grass tufts, ferns, wildflowers, berry bushes, reeds, boulders/ore outcrops, waterfalls, procedural structures (Ancient Shrine, Stone Arch, Ranger Cabin, Watchtower, Camp Ruins, Timber Dock, Cavern Maw), and named discoverable landmarks.

### 2. Graphics, Shaders, Day/Night & Weather (`src/graphics/`, `assets/shaders/`)
- **WGSL Shaders** (syntactically & semantically validated with `naga`):
  - `terrain.wgsl` — Multi-biome height/slope splatting, triplanar cliff rock projection, GGX PBR specular, wetness modulation, hemisphere GI bounce, aerial fog, HDR tone mapping & grading.
  - `water.wgsl` — Layered Gerstner waves, Schlick Fresnel sky reflections, Beer-Lambert depth absorption, sun glints, shoreline/crest foam.
  - `foliage.wgsl` — Hierarchical wind gusts, leaf flutter, storm bending, subsurface backlit leaf translucency.
  - `sky.wgsl` — Rayleigh + Mie atmospheric scattering, sun/moon discs, twinkling stars, optional aurora borealis ribbons, volumetric FBM clouds, storm lightning pulse.
  - `weather_rain.wgsl` — GPU rain streak & snowfall flakes with wind drift.
  - `post_fx.wgsl` — Screen-space radial god rays, underwater refraction & absorption, rain lens tint, low-health pulse vignette, ACES filmic tone mapping & exposure/brightness/contrast/gamma grading.
- **Procedural PBR Textures (`shaders.rs`)**: Seamless albedo, tangent-space normal, and roughness maps generated for grass, sand, rock, snow, timber planks, carved stone, and bark.
- **Dynamic 24-Hour Cycle (`atmosphere.rs`)**: Sunrise, noon, sunset, dusk, night, moon phases, star visibility, aurora toggle, ambient temperature shifts.
- **Dynamic Weather (`weather.rs`)**: Clear, Cloudy, Fog, Rain, Heavy Rain, Thunderstorm (lightning flashes + delayed thunder), Snow (biome-aware), rotating wind gusts, wet surfaces, crop irrigation.
- **Lighting & Shadows (`lighting.rs`, `shadows.rs`)**: Real-time sun/moon directional lights, cascaded soft shadow presets, hemisphere bounce ambient light, volumetric fog density, live exposure/gamma/contrast/brightness controls.
- **Water Sync (`water.rs`)**: CPU Gerstner wave height matching `water.wgsl` for swimming/buoyancy sync plus chunk water sheets and waterfall curtains.

### 3. Survival, Building, Crafting, Farming & AI (`src/player/`, `src/gameplay/`)
- **Survival (`survival.rs`)**: Health, hunger, stamina, underwater oxygen, ambient body temperature/warmth (affected by biome, time, weather, campfire warmth, and overhead shelter), fall damage, armor mitigation, XP, death & respawn.
- **Inventory (`inventory.rs`)**: 9-slot hotbar, 27-slot backpack, 4 armor slots, item stacking, tool tiers & durability, weapons, food/consumables, bandages.
- **Controller & Camera (`controller.rs`, `camera.rs`)**: Walk, sprint, crouch, jump, swimming/buoyancy, cliff climbing, Creative flight, terrain + building wall collision, 1st/3rd-person spring-arm camera toggle (`V`), sensitivity & invert Y.
- **Crafting / Cooking / Smelting (`crafting.rs`)**: Full recipe catalog across Hand, Crafting Bench, Campfire, and Stone Furnace stations, plus timed fuel-burning `ProcessingQueue`.
- **Building (`building.rs`)**: Walls, stone walls, windows, floors, roofs, doors (interactive toggle), stairs, bridges, fences, campfires, furnaces, crafting benches, chests, beds, lanterns, tables, chairs, tilled farm plots; grid snapping, rotation (`R`), removal with refund, persistent saves.
- **Mining & Gathering (`mining.rs`)**: Wood chopping, boulder/ore mining, smooth terrain cave excavation, fishing.
- **Farming (`farming.rs`)**: Wheat, Carrot, Berries, and Flax crops with soil hydration (rain/manual), daylight growth, and harvesting.
- **Creatures & AI (`creatures.rs`)**: Deer, Rabbit, Sheep, Chicken, Wolf, Night Stalker (hostile in Survival at night), and Wandering Ranger NPC with fleeing, chasing, attacking, animation phase, and hunting drops.

### 4. Menus, Settings, Audio & Persistence (`src/ui/`, `src/audio/`, `src/save/`)
- **Main Menu (`main_menu.rs`)**: Play, Create World (name/seed/mode), Load World, Settings, Graphics Settings, About, Exit over a live orbiting 3D wilderness camera.
- **Settings (`settings.rs`)**: Functional Graphics, Lighting, Performance, Audio, and Controls panels that apply immediately and save atomically to `saves/settings.json`.
- **Game Modes**: Survival, Creative, Peaceful, Exploration.
- **Procedural Audio (`sound.rs`)**: RIFF/WAVE PCM synthesizer for footsteps, wood chop, stone mine, water splash, build placement, swing, harvest, crunch, thunder, UI click, wind loop, rain loop, and ambient music pad chords.
- **World Save/Load (`world_save.rs`)**: Atomic versioned JSON saves in `saves/worlds/` storing seed, mode, time, weather, player state, inventory, terrain edits, harvested nodes, placed buildings, farm plots, discovered landmarks, and creatures.

## Directory Layout

```
wildreach/
├── Cargo.toml
├── assets/
│   ├── shaders/          # 6 standalone WGSL shaders
│   ├── textures/         # Procedural PBR texture notes
│   ├── audio/            # Procedural WAV synthesis notes
│   └── models/           # Procedural mesh notes
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── game.rs
│   ├── world/            # terrain.rs, chunks.rs, biomes.rs, structures.rs
│   ├── graphics/         # shaders.rs, lighting.rs, shadows.rs, water.rs, atmosphere.rs, weather.rs
│   ├── player/           # controller.rs, camera.rs, inventory.rs, survival.rs
│   ├── gameplay/         # crafting.rs, building.rs, mining.rs, farming.rs, creatures.rs
│   ├── ui/               # main_menu.rs, settings.rs, inventory.rs, crafting_menu.rs
│   ├── audio/            # sound.rs
│   └── save/             # world_save.rs, settings_save.rs
└── tests/
    └── wildreach_systems.rs
```

## Controls (Default)

| Key | Action |
|---|---|
| `WASD` | Move |
| `Space` | Jump / Swim Up / Climb |
| `Shift` | Sprint (Hold `Shift+Space` in Creative to fly) |
| `Ctrl` | Crouch / Dive |
| `1`–`9` | Select Hotbar Slot |
| `Left Click` | Place Building / Attack / Chop / Mine / Fish / Dig |
| `Right Click` | Remove Nearest Placed Structure (refunds item) |
| `E` | Toggle Door / Talk to NPC |
| `F` | Quick Eat / Heal |
| `R` | Rotate Building Preview (`Shift+R` for 45°) |
| `V` | Toggle First-Person / Third-Person Camera |
| `C` / `Tab` | Crafting, Cooking & Smelting Menu |
| `Esc` | Pause / Save / Return |

## Building & Running

### Desktop (Windows / Linux / macOS)
Requires Rust stable and platform graphics/audio libraries (on Linux: X11/Wayland, Vulkan/Mesa, ALSA, udev dev packages).
```bash
cargo run --release
```

### Headless Simulation & Verification (incl. Termux / CI without display server)
Runs the entire simulation engine, tests, and `naga` WGSL shader validator without requiring `winit`/Vulkan/audio libraries:
```bash
cargo test --no-default-features --features headless
cargo run --no-default-features --features headless -- --headless-smoke
```
