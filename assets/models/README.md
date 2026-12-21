# Procedural 3D Models

All world geometry in Wildreach is generated procedurally at runtime with smooth normals, UVs, and vertex-encoded AO/blend attributes:
- Smooth multi-LOD terrain chunks & 3D cave caverns (`src/world/terrain.rs`)
- Multi-species branching trees with wind-reactive foliage cards (`src/world/structures.rs`)
- Stratified boulders, cliffs, ore veins, waterfalls, ruined shrines, stone arches, watchtowers, cabins
- Modular building pieces: walls, window walls, door frames, doors, floors, pitched roofs, stairs, bridges, fences, furniture, crafting stations, lanterns, farm plots (`src/gameplay/building.rs`)
- Articulated wildlife, farm animals, hostile creatures, and wandering NPCs (`src/gameplay/creatures.rs`)

Optional `.glb`/`.gltf` meshes placed here can be loaded through Bevy's `AssetServer`.
