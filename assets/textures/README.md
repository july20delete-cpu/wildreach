# Procedural PBR Textures

Wildreach generates high-resolution seamless PBR texture sets (albedo, tangent-space normal, roughness, and ambient occlusion) procedurally at startup in `src/graphics/shaders.rs` according to the user's **Texture Quality** setting (`Low` 256px, `Medium` 512px, `High` 1024px, `Ultra` 2048px).

Materials synthesized:
- Lush meadow grass & moss
- Forest humus & leaf litter
- Desert dune sand & ripple normals
- Beach wet/dry sand
- Granite cliff rock & layered strata
- Alpine snow & subtle sparkle micro-roughness
- Bark (oak, pine, birch, palm)
- Hewn timber planks, log walls, thatch/shingle roofing
- Cobblestone, carved stone brick, iron/copper/gold ore seams
- Glass & plaster for building interiors

External PNG/KTX2 overrides dropped here can be swapped in without altering gameplay code.
