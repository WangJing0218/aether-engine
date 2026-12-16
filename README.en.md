# Aether Engine — 0.2.0-preview (pre-1.0)

[中文 README](README.md) · [Engine comparison (CN)](docs/COMPARISON.md) · [AI pipeline evaluation (CN)](docs/AI_PIPELINE_EVAL.md) · [Assets & anti-decompile export (CN)](docs/ASSETS_AND_PROTECTION.md) · [Optimization roadmap (CN)](docs/OPTIMIZATION.md)

> **Versioning**: the initial public commit is a prototype snapshot and does **not** count as v1.0.
> This is a pre-1.0 preview; v1.0 will be tagged once the feature set is complete (gates listed in `docs/COMPARISON.md` §9).

A tiny, deterministic, **AI-native game engine** written in Rust (wgpu + winit + Rhai).
An AI assistant drives it over **MCP** (stdio): read/patch scenes, write behaviours, import GLB/OBJ models,
step the simulation, capture frames as images, run an autoplay critic and verify determinism.

- **Single 6.60 MB release binary**, zero external runtime dependencies, cold start to a 1080p PNG in ~0.8 s.
- **Deterministic 60 Hz simulation** with state hashes (`replay_verify`, `--determinism`).
- **Native Rust built-in behaviours** (`src/native.rs`): tower defense autoplay 3053 ticks in 15 ms vs 793 ms
  through the Rhai interpreter (≈53×); breakout 3114 ticks in 2 ms vs 136 ms (≈68×). Set `AETHER_NO_NATIVE=1` to benchmark Rhai.
- **Physics**: sphere/box/AABB rigid bodies, restitution, Coulomb friction, damping, momentum exchange,
  static sphere colliders, contact stream (`hit_speed` / `hit_normal` / `hit_other`), raycasts, radius queries,
  impulses and explosions.
- **Renderer (wgpu)**: 2048 shadow map, 4×MSAA HDR, PBR-lite, procedural sunset/night sky with stars,
  animated water, 8 point lights, procedural material patterns (`checker/stripes/bricks/planks/grid/tiles`) +
  noise detail, GLB/OBJ models with textures, bloom, ACES, vignette, chromatic aberration, screen flash, dithering.
- **VFX**: GPU particles (glow dots, expanding shockwave rings), trails, bursts, embers, beat sparkles.
- **AI tooling**: 25 MCP tools (scene read/patch with validation, behaviour write, asset import, play/step/capture,
  autoplay critic, replay verify, profiling, rule explainer) + 14 CLI commands + 26 validation rule codes.
- **HUD**: built-in 5x7 pixel font atlas + screen-space HUD pipeline (`hud_rect/hud_text/hud_bar`, virtual 720p canvas);
  tower defense, breakout, flappy, orb games, physics sandbox and the anime stage all render HUDs.
- **Audio**: procedural WAV synth in Rust (jump/coin/brick/shoot/hit/explode/win/...) played through winmm; `ctx.sfx(name)`.
- **Hot reload**: `aether run` watches scenes/behaviours/assets and rebuilds the simulation on change.
- **Profiling**: `aether profile [dir] --ticks N` and MCP `play_profile` (ms/tick, ticks/s, realtime headroom).
- **Skeletal animation**: glTF skins + animation clips (translation/rotation/scale, linear), 64-bone GPU palette,
  deterministic clip clock, `ctx.play_anim("Run")` / `ctx.anim_speed(x)`; skinned shadows.
  Samples: Fox (Survey/Run/Walk), CesiumMan (walk), BrainStem, DamagedHelmet (PBR).
- **`showcase` template**: a Unity/Godot-style demo scene that moves — skinned fox circling with clip switching,
  walking CesiumMan, PBR helmet turntable, robot/duck/trees, stage lights + HUD.
- **Protected single-file export**: `aether export` encrypts scenes/scripts/assets with AES-256-GCM
  (per-build salt, per-file nonce) and appends the pack to `Game.exe`; the output folder contains only the
  executable, decrypted in memory at runtime (`Game.exe --shot/--info/--validate`). `--plain` keeps the old
  loose export for debugging. See `docs/ASSETS_AND_PROTECTION.md`.
- Full AI-pipeline evaluation vs Unity/Unreal/Godot/Talos: `docs/AI_PIPELINE_EVAL.md` (Chinese).

## 9 playable / showcase projects

| Project (`games/`) | Genre / view | Highlights | Autoplay |
|---|---|---|---|
| Aether Garden | 3D collect-a-thon, orbit camera | sunset island, water, orbs | 272 ticks |
| Neon Drift | auto-runner, chase camera | neon night track, arches | 934 ticks |
| Ember Vault | top-down dark arena | torches, embers, portal ring | 510 ticks |
| Model Garden | model showcase | GLB/OBJ/MTL + textures | 314 ticks |
| Rune Siege | tower defense, 3/4 top-down | waves via blackboard, build pads | 3053 ticks |
| Prism Breaker | breakout, fixed front view | neon grid backdrop, 24 bricks | 3114 ticks |
| Sky Flap | flappy, fixed side view | sun, clouds, layered ground | 1043 ticks |
| Chain Reaction | physics sandbox | crates, bouncy balls, shockwave landings | 156 ticks |
| Hoshino Stage | anime idol showcase | 45-part chibi character, procedural dance | demo |
| Model Showcase | animated asset showcase | skinned fox clips, CesiumMan walk, PBR helmet, robot/duck/trees | demo |

## Quick start

```bash
cargo build --release
export PATH="$PWD/target/release:$PATH"

aether new my-game                          # garden (default); also runner/dungeon/gallery/towerdefense/breakout/flappy/physics/anime/empty
aether validate my-game
aether bot my-game                          # deterministic autoplay verification (no GPU needed)
aether shot my-game --out shot.png --width 1920 --height 1080
aether run my-game                          # WASD/arrows, Space, R restart, Esc quit
aether inspect-model samples/robot.glb
aether import-model . samples/robot.glb --name hero --id hero --scale 1.5
aether mcp my-game                          # MCP stdio server for AI assistants
aether export my-game --out dist            # standalone Game.exe + Play.bat
```

## MCP workflow

`project_info → scene_read / asset_inspect → scene_patch / entity_add / asset_import / behaviour_write →
validate / critic_check → play_start → play_step / play_capture (returns PNG image) → critic_play → replay_verify`

End-to-end tests: `python tools/mcp_demo.py`, `tools/mcp_model_demo.py`, `tools/mcp_td_demo.py`.

## Licence

MIT (see `LICENSE`). Sample models `samples/Duck.glb` and `samples/BoxTextured.glb` come from
KhronosGroup/glTF-Sample-Models under their own licences; `robot.glb`, `tree.obj` and `tree.mtl` are generated
by `tools/make_models.py` and released under MIT with this project.
