# Procedural Audio Assets

Wildreach synthesizes its soundscape and SFX directly in PCM/WAV buffers via `src/audio/sound.rs`:
- **Environment**: wind gusts (filtered pink noise), light/heavy rain, distant & close thunder cracks, gentle water/river brook, birdsong (day) and crickets (night).
- **SFX**: footsteps (grass, sand, stone, wood, snow), wood chopping, stone/ore mining, water splash, building placement, bow/melee swoosh, harvest pop, eating, UI hover/click.
- **Music**: evolving ambient pentatonic/modal pad chords modulated by biome, weather, and time of day.

External `.ogg` or `.wav` tracks can optionally be placed here to extend the soundtrack.
