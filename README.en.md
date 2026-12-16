# Aether Engine — 0.0.1 (initial revision; official release 0.1.0)

> Status: the **initial public commit does not count as 0.1.0**. This is a 0.0.x preview; 0.1.0 will be tagged once the feature set is complete (gates in `docs/COMPARISON.en.md` §9).
> Language: [中文](README.md) · **English**
> Docs: [Engine comparison](docs/COMPARISON.en.md) · [AI pipeline evaluation](docs/AI_PIPELINE_EVAL.en.md) · [Assets & anti-decompile export](docs/ASSETS_AND_PROTECTION.en.md) · [**Complete genre map (60 categories)**](docs/GAME_GENRES.en.md) · [Optimization roadmap](docs/OPTIMIZATION.en.md) (Chinese originals: `*.md`)
> **All game demos (GIFs + stills)**: [`demo/index.html`](demo/index.html)
>
> A tiny, **AI-native game engine** written in **Rust** — same lane as Talos Engine:
> an AI assistant (Claude Code / Codex / Cursor / any MCP-capable agent) **builds scenes, writes behaviours, imports AI models, play-tests, captures frames, verifies and fixes** in one closed loop.
>
> Single **10.97 MB** release binary (LTO + strip + embedded showcase animation assets; engine without showcase assets ≈ 6.7 MB), zero external runtime dependencies, cold start to a 1080p PNG in **~0.8 s**, deterministic simulation with state hashes.
> Validated with **11 projects of different genres** (platformer, runner, top-down dungeon, model showcase, tower defense, breakout, flappy, physics sandbox, anime dance, skeletal-animation showcase) — all validate, all pass autoplay, all export to one encrypted executable.

## What's new in 0.0.1 (vs the initial commit)

- **Physics**: sphere/box/AABB collisions, restitution, Coulomb friction, linear damping, momentum exchange, static sphere colliders, contact stream (`hit_speed`/`hit_normal`/`hit_other`), raycasts, radius queries (`in_radius`), impulses (`apply_impulse`), explosions (`explode`).
- **VFX**: GPU particles (glow dots / expanding shockwave rings `ring` / `trail`), screen `flash`, post chromatic aberration, sky dithering.
- **Procedural material detail**: noise mottling + `bricks / planks / grid / tiles` world-space patterns.
- **Performance — built-in behaviours run as native Rust** (`src/native.rs`), bypassing the interpreter and per-tick snapshots: tower defense 3053-tick autoplay in **15 ms** (Rhai: 793 ms, ≈53×); breakout 3114 ticks in **2 ms** (Rhai: 136 ms, ≈68×); `AETHER_NO_NATIVE=1` forces Rhai for comparison.
- **New templates**: `breakout` (Prism Breaker), `flappy` (Sky Flap), `physics` (Chain Reaction), `anime` (Hoshino Stage — 45-part chibi character with procedural dance), `showcase` (Model Showcase — skeletal animation demo), `arena` (Iron Arena — sword hero action with bone-attached weapon, combat VFX and camera shake).
- **Visual upgrade**: all games re-materialed (brick roads/walls, floor tiles, neon grid) and re-FX'd (debris sparks, shockwave rings, flashes, trails, torch embers, beat sparkles).
- **HUD / text**: built-in 5×7 pixel font atlas + screen-space HUD pipeline (virtual 720p canvas, auto-scaled); API `hud_rect / hud_text / hud_text_c / hud_bar`; tower defense, breakout, flappy, orb games, physics sandbox, anime stage and showcase all render HUDs.
- **Procedural audio** (`src/audio.rs`): in-memory WAV synthesis (12+ effects: jump/coin/brick/shoot/hit/explode/win/...), triggered by `ctx.sfx(name)` and native behaviours; played live by `aether run`; `AETHER_MUTE=1` silences it.
- **Hot reload**: `aether run` polls `scenes/ behaviours/ assets/` and rebuilds the simulation on change (window title shows RELOADED).
- **Profiling**: `aether profile [dir] --ticks N` and MCP `play_profile` report ms/tick, ticks/s, realtime headroom, entity/script/particle/contact counts.
- **Skeletal animation (glTF skins/animations)**: node hierarchy, joints/weights/inverse bind matrices, keyframe clips (T/R/S linear), 64-bone GPU palette, skinned shadows; script `ctx.play_anim("Run")` / `ctx.anim_speed(x)`; deterministic clip clock advancing with the 60 Hz sim. Samples: `Fox.glb` (Survey/Run/Walk), `CesiumMan.glb` (walk), `BrainStem.glb`, `DamagedHelmet.glb` (PBR).
- **Anti-decompile single-file export**: `aether export` encrypts scenes/scripts/assets with **AES-256-GCM** (per-build salt + per-file nonce) and appends the pack to `Game.exe`; the output folder contains only the executable, decrypted in memory at runtime (VFS), with `Game.exe --shot/--info/--validate`. `--plain` keeps the old loose export for debugging. See [`docs/ASSETS_AND_PROTECTION.en.md`](docs/ASSETS_AND_PROTECTION.en.md).
- **AI pipeline evaluation**: [`docs/AI_PIPELINE_EVAL.en.md`](docs/AI_PIPELINE_EVAL.en.md) (8 stages scored + comparison with Unity/Unreal/Godot/Talos).

---

## 1. Ten projects of different genres (one engine)

| Project (`games/`) | Genre / view | Look | Gameplay | Autoplay |
|---|---|---|---|---|
| **Aether Garden** (`aether-garden`, 50 KB) | 3D collect-a-thon · chase orbit camera | sunset island, animated water, sky, glow | roll to collect 8 orbs → gate opens | 272 ticks |
| **Neon Drift** (`runner`, 86 KB) | auto-runner · third-person chase | neon night: stars, glowing arches, skyline | auto-forward + steer, 8 energy orbs → gate | 934 ticks |
| **Ember Vault** (`dungeon`, 31 KB) | dark dungeon · top-down | torch point lights + deep fog + player light | hop low walls, 6 embers → portal ring | 510 ticks |
| **Model Garden** (`gallery`, 204 KB) | model showcase · daylight plaza | blue sky, lawn, shadows | collect 6 orbs around GLB/OBJ models → goal ring | 314 ticks |
| **Rune Siege** (`towerdefense`, 95 KB) | **tower defense · 3/4 top-down** | cartoon board: grass, brick road, crystal towers, pines | roll to glowing pads, press Space to build (20 gold), survive 5 waves / 30 enemies, 10 lives | 3053 ticks (6 towers, 30 kills, 0 leaks) |
| **Prism Breaker** (`breakout`) | breakout · fixed front view | neon grid backdrop, stars, 24 colored bricks | paddle + ball clears 24 bricks, 3 lives, ball speeds up | 3114 ticks |
| **Sky Flap** (`flappy`) | flappy · fixed side view | sun halo, clouds, hazy hills, grass+soil layers | flap through 10 pipes | 1043 ticks (10 passes) |
| **Chain Reaction** (`physics`) | physics sandbox · 3/4 view | night lab: tiles, brick walls, glowing bumpers | wrecking ball, hard landings fire shockwaves that blast crates & bouncy balls, collect 6 orbs → goal | 156 ticks (2 shockwaves, 7 crate thuds) |
| **Hoshino Stage** (`anime`) | anime idol showcase · front camera | dreamy dusk stage: pink lights, tiled round stage, glowing ring, floating stars | 45-part chibi idol: idle sway → wave → 360° spin → jump, with blink, twin-tail lag, beat sparkles | deterministic loop demo (`--seq` for frames) |
| **Model Showcase** (`showcase`) | animated asset showcase · orbit camera | dark tiled plaza + glowing rim + 3-light stage + purple dusk | skinned fox circling with Survey/Run/Walk clips, walking CesiumMan, PBR helmet turntable, robot/duck/trees | deterministic loop demo (HUD shows active clip) |
| **Iron Arena** (`arena`) | sword-hero action arena · orbit camera | dark arena: tiles, glowing rim, corner pylons | skinned hero + energy sword bone-attached to right hand (`attachTo/attachBone`), J/K/E slash arc + shockwave ring + knockback + camera shake; 2 waves of 6 drones | 382 ticks (12 hits, 6 kills, 5 hurts) |

**How the tower defense was built** (proving "a classic 3/4-view TD can be built fast"):
- 3/4 top-down = `camera` orbit component (`target: focus`, `pitch 0.86`, `distance 26.5`, `fov 46`, no sway) framing the whole 26×22 board.
- Waves / gold / lives / enemy HP live in the **shared script blackboard** (`ctx.gset/gnum/gadd`, keys like `hp:enemy-3`, `gold`, `lives`, `wave`), shared across scripts and hashed deterministically.
- 30 enemies and 6 towers are **object pools**: entities start `"active": false`; `td_director` activates them per wave and writes HP; `td_player` activates a tower when Space is pressed on its pad.
- `td_autoplay` injects inputs via `ctx.press(action, down)`; `aether bot` / MCP `critic_play` detect any `*autoplay` module and drive the game directly (3053 ticks, 216 shots, 0 script errors).
- Visuals: emissive crystal towers + point lights, hit flash + HP shrink, procedural brick road / grass patterns, `tree.obj` pines, 2048 shadow map, HUD bar + wave banner.
- All built-in behaviours above are native Rust (`src/native.rs`); the `.rhai` files remain as readable references and are still validated/compiled.

Screenshots live in `shots/`:

| File | Content |
|---|---|
| `garden_start.png` / `garden_win.png` | sunset island start / all orbs collected, gate turns cyan |
| `runner_start.png` / `runner_mid.png` | neon runner start / mid-run |
| `dungeon_start.png` / `dungeon_win.png` | top-down dungeon (torch pools, floating ring) / unlocked cyan ring |
| `gallery_start.png` / `gallery_ai_capture.png` | model plaza / after an AI imported a new model over MCP |
| `td_start.png` / `td_mid.png` / `td_win.png` / `td_mcp_capture.png` | TD start / mid-game with HUD / win / capture inside an MCP session |
| `breakout_mid.png` / `flappy_mid.png` / `physics_mid.png` | breakout with HUD / flappy with HUD / physics shockwave |
| `anime_000.png` … `anime_003.png` | anime idol: idle / wave / spin / jump (with stage HUD) |
| `showcase_000.png` … `showcase_002.png` | animated showcase: fox SURVEY→RUN, CesiumMan walk, PBR helmet |
| `mcp_capture.png` | capture after an AI added a blue orb to the island over MCP |

---

## 2. AI-model ready: GLB / OBJ become entities (with skeletal animation)

Models from AI 3D tools (Tripo, Meshy, Hyper3D, Blender exports) drop straight in:

- **Formats**: `.glb` (glTF 2.0 binary: node hierarchy/transforms, multi-primitive, multi-material, baseColor PNG/JPEG textures, emissive + `KHR_materials_emissive_strength`, **skins + animation clips**), `.obj` + `.mtl` (`Kd`/`Ke`/`Ks`/`Ns`/`map_Kd`). Mipmaps generated automatically; missing normals are computed; white fallback texture.
- **Scene usage**: `{ "type": "mesh", "shape": "model:assets/robot.glb", "animation": "Run", "animSpeed": 1.15 }`; other components (collider / rigidbody / script / light) stack as usual; `castShadow`, `ctx.set_emissive`, `ctx.play_anim` work too.
- **Skeletal animation**: `aether inspect-model x.glb` reports `skinned`, `joints`, `clips` (name/duration/channels); up to 64 bones; the clip clock is part of the deterministic 60 Hz simulation.
- **Auto bounds**: `bounds.size` feeds the auto-sized box collider created by `import-model` / `asset_import`.
- **One-line import**:

```bash
aether inspect-model path/to/ai_model.glb          # faces / materials / textures / bounds / clips
aether import-model . path/to/ai_model.glb --name hero --id hero --scale 1.5 --collider static
#  -> copies to assets/hero.glb (OBJ also brings .mtl + textures) and appends entity `hero`
```

- **MCP tools**: `asset_list`, `asset_inspect`, `asset_import` (optional `id/position/scale/collider`, validated before writing).
- **Verified** (`python tools/mcp_model_demo.py`): `asset_inspect robot.glb` (440 tris / 6 materials / bounds 1.22×1.98×0.53) → `asset_import tree.obj` creates an entity with a collider → `critic_check` passes → bot still wins in 314 ticks → capture shows the new tree with correct materials.

> Bundled sample models (`samples/`): `robot.glb`, `tree.obj`+`tree.mtl` (generated by `tools/make_models.py`, MIT); Khronos official samples `Fox.glb` (24 bones / Survey·Walk·Run), `CesiumMan.glb` (walk), `BrainStem.glb`, `DamagedHelmet.glb` (PBR), `Duck.glb`, `BoxTextured.glb`. Details in [`docs/ASSETS_AND_PROTECTION.en.md`](docs/ASSETS_AND_PROTECTION.en.md).

---

## 3. Head-to-head with Talos Engine

| Dimension | Talos Engine 0.8.3 (invite beta, Dec 2026) | Aether Engine 0.2-preview (this project) |
|---|---|---|
| Access | Private invite-only builds, login to download | Source + single binary, works out of the box |
| Genres validated | Action / platform / training sim | **11 templates**: collect-a-thon, runner, top-down dungeon, model showcase, tower defense, breakout, flappy, physics sandbox, anime dance, skeletal-animation showcase |
| Install size | 174 MB installer (with editor) | **10.97 MB** single exe (embedded showcase assets); projects are 31–230 KB of text + models |
| Stack | Rust + wgpu/Vulkan (closed source) | 100% Rust: wgpu 0.20 + winit 0.29 + Rhai + serde + image + aes-gcm |
| Project format | `argus.project.json` + `*.scene.json` (entities + components) | `aether.project.json` + `*.scene.json` (same idea: entities + components + `meta` env) |
| Scene editing | `scene.patch` (RFC 6902, `@id` entity addressing) | `scene_patch` (add/replace/remove, `@id` addressing; **validated before writing**, invalid patches rejected) |
| Assets | Asset pipeline + editor | **GLB (with skinned animation) / OBJ / MTL import**, `inspect-model` / `import-model` / MCP `asset_*`, auto bounds + collider |
| Scripting | TypeScript behaviours (`@argus/api` `ctx`) | Built-in behaviours in **native Rust** (`native.rs`) + custom Rhai (`fn tick(ctx)`, `ctx.*`, shared blackboard, per-entity state) |
| AI interface | 144 MCP tools (42 default) | **25 MCP tools** + 14 CLI commands: build → edit → import model → validate → run → see → autoplay → profile → regress |
| Validation | Contract + rule codes | **26 rule codes** (AE1xx errors / AE2xx warnings) + `explain_rule` |
| Play-testing | Built-in bot `critic.play` | `critic_play` / `aether bot`: deterministic bot collects + finishes levels + stuck/no-progress diagnostics |
| Visual verification | `play.capture` frames for the AI | `play_capture` renders PNG offscreen (returned as MCP image content) + `aether shot` |
| Determinism | Same build + same input = same result, replayable | Same build + same input = same result, `state_hash`, `replay_verify` / `--determinism` |
| Rendering | High-end: GI, ray tracing, virtual geometry, volumetric clouds, VFX | wgpu forward pipeline: 4×MSAA HDR + 2048 PCF shadows + PBR-lite + procedural sky/sunset/stars + animated water + 8 point lights + procedural patterns (bricks/planks/grid/tiles) + noise + textured & skinned models + bloom + ACES + chromatic aberration + fog + HUD |
| Export | Windows/Linux, WebGPU preview | `aether export` → **single encrypted `Game.exe`** (AES-256-GCM pack appended, no plaintext scenes/scripts/assets, decrypted in memory) |
| Price | Beta free; Professional $150/user/month from Mar 2027 | This prototype is yours (MIT), modify freely |

**Honest statement**: Talos is a commercial product (editor, TS runtime, GI/ray tracing, rollback networking, training/sim tooling). This project is a **runnable, verifiable prototype with real substance**, strong at: **tiny footprint, zero dependencies, complete AI loop (including AI models and skeletal animation), deterministic verification, genre breadth, anti-decompile export, and good-looking output out of the box**; it does not claim features it lacks (see §11 and `docs/AI_PIPELINE_EVAL.en.md`).

---

## 4. Measured numbers (AMD RX 7900 XT / Vulkan / Windows)

| Metric | Result |
|---|---|
| Release executable | **10.97 MB** (embedded showcase GLB animation assets + PNG/JPEG decoding) |
| Cold start → 1920×1080 PNG (device init, shadows, MSAA, bloom, ACES, readback) | **~0.8 s** (whole process) |
| Autoplay (release) | Garden 272 · Runner 934 · Dungeon 510 · Gallery 314 · TowerDefense 3053 (30 kills / 0 leaks / 216 shots) · Breakout 3114 · Flappy 1043 · Physics 156 — all `passed: true`, 0 errors |
| Native Rust behaviours vs Rhai interpreter (bot time) | TD 15 ms vs 793 ms (≈53×) · Breakout 2 ms vs 136 ms (≈68×) · Physics <1 ms vs 15 ms |
| Profiling (`aether profile`) | TD 0.006 ms/tick ≈ 175k ticks/s (~2900× realtime headroom); Physics 0.003 ms/tick ≈ 290k ticks/s |
| Determinism | Two independent 600-tick runs share hash `771c87a33c5d3b96`; `replay_verify` 300 ticks consistent; packed exe renders the same state hash as the source project |
| Encrypted export (`tools/test_pack.py`) | Output folder holds only `Game.exe`; unique scene-id / Rhai-source / prop markers appear **0 times** in plaintext; packed exe passes `--validate`, renders via `--shot` with matching hash; TD single file 11.06 MB, Showcase single file 15.37 MB |
| MCP tools | 25; `tools/mcp_demo.py`, `tools/mcp_model_demo.py`, `tools/mcp_td_demo.py` all pass |
| Code size | Rust ≈ 9,000 lines + WGSL ≈ 650 lines |

---

## 5. Quick start (30 seconds)

```bash
cd aether
cargo build --release
export PATH="$PWD/target/release:$PATH"

aether new my-game                       # garden (default)
aether new stage --template showcase     # or runner/dungeon/gallery/towerdefense/breakout/flappy/physics/anime/empty
aether validate stage
aether bot my-game                       # deterministic autoplay (no GPU needed)
aether shot my-game --out shot.png --width 1920 --height 1080
aether profile my-game --ticks 3000      # ms/tick, realtime headroom
aether run my-game                       # window player (hot reload + procedural SFX): WASD/arrows, Space, R restart, Esc quit
aether inspect-model samples/Fox.glb     # model info (bones / clips / bounds)
aether import-model . samples/Fox.glb --name fox --id fox
aether mcp my-game                       # MCP stdio server for AI assistants
aether export my-game --out dist         # single encrypted Game.exe (--plain for the old loose folder)
aether rules AE117                       # rule explainer
```

---

## 6. CLI commands (14)

| Command | Purpose |
|---|---|
| `aether new <dir> [--template garden\|runner\|dungeon\|gallery\|towerdefense\|breakout\|flappy\|physics\|anime\|showcase\|empty]` | Create a project |
| `aether validate [dir] [--scene ..] [--json]` | Rule validation; exit code 2 on errors |
| `aether play [dir] --ticks N [--input "0+forward,120+jump"] [--determinism]` | Headless deterministic simulation (no window, no GPU) |
| `aether bot [dir] [--max-ticks N]` | Autoplay: bot collects `orb`s and reaches `goal`; if the project ships a `*autoplay` behaviour it is driven directly and judged by `win` (exit code 3 on failure) |
| `aether shot [dir] --out x.png [--ticks N] [--bot] [--seq 0,60,120] [--width --height]` | Offscreen PNG / frame sequence |
| `aether profile [dir] --ticks N` | Sim profiling: ms/tick, ticks/s, realtime headroom, entity/script/native-script/particle/contact counts |
| `aether run [dir]` | Interactive window (fixed 60 Hz sim + live render + hot reload + procedural SFX) |
| `aether mcp [dir]` | MCP stdio server |
| `aether inspect-model <file>` | Model info: tris / materials / textures / bounds / skin / clips |
| `aether import-model [dir] <file> [--name --id --pos x,y,z --scale --collider static\|dynamic\|none]` | Copy model into `assets/`, optionally append an entity with auto collider |
| `aether export [dir] --out dist [--plain]` | **Single encrypted `Game.exe`** by default; `--plain` writes the old loose folder |
| `aether doctor` / `aether info` / `aether rules [code]` | Environment / project summary / rule table |

---

## 7. Project format

```
my-game/
  aether.project.json     # name / mainScene / tickRate / resolution
  scenes/main.scene.json  # meta(environment, render, gravity) + entities[]
  behaviours/*.rhai       # behaviour scripts
  assets/*.glb|*.obj      # imported models (GLB with skinned animation / OBJ + MTL / textures)
```

**Entity**: `id`, `tags`, `transform`, `components`, optional `active: false` (pools / unbuilt towers start asleep). **Components**:
- `mesh`: `shape` (8 built-in shapes or `model:assets/x.glb`), `material`, `castShadow`, `animation` (clip name), `animSpeed`
- `collider`: `shape` (box/sphere/capsule), `size`, `radius`
- `rigidbody`: `kind` (static/dynamic/kinematic), `radius`, `gravityScale`, `bounciness`, `friction`, `damping`
- `script`: `module`, `props`
- `light`: `color`, `intensity`, `range` (up to 8 active point lights)
- `camera`: `kind` (orbit/follow/fixed), `target`, `distance`, `yaw`, `pitch`, `fov`, `sway`, `smoothing`, `position`, `lookAt`

**Material**: `color`, `roughness`, `metallic`, `emissive`, `emissiveIntensity`, `pattern` (none/checker/stripes/bricks/planks/grid/tiles), `patternColor`, `patternScale`, `water`.
**Environment**: `sky`(top/horizon/bottom/sunDir/sunColor/sunSize/glow/stars), `ambient`(sky/ground/intensity), `fog`(color/density), `sun`(color/intensity/fromSky); `render`: `exposure`, `bloom`, `vignette`, `fog`.
**Scene patch addressing**: `/entities/@player/transform/position` (`@id` locates an entity directly).

---

## 8. MCP tools (25) and the AI loop

`aether mcp <project>` starts a stdio JSON-RPC server (protocol `2024-11-05`).

**Read**: `project_info`, `scene_read`, `behaviour_list`, `behaviour_read`, `asset_list`, `asset_inspect`, `validate`, `critic_check`, `explain_rule`, `notes_read`
**Write (validate/compile/parse first, never touch files on failure)**: `scene_patch`, `entity_add`, `entity_remove`, `behaviour_write`, `asset_import`, `project_create`, `notes_append`
**Run & see**: `play_start`, `play_step`, `play_input`, `play_query`, `play_capture` (returns PNG as MCP image content), `critic_play` (autoplay win proof), `replay_verify` (determinism check), `play_profile` (ms/tick + headroom)

Recommended loop: `project_info → scene_read / asset_inspect → scene_patch / entity_add / asset_import / behaviour_write → validate / critic_check → play_start → play_step / play_capture (look at it) → critic_play (win proof) → replay_verify / play_profile`.

End-to-end summary (`python tools/mcp_demo.py`):

```
invalid patch rejected: True | validation failed: AE102: `orb-0.components[0]`: unknown shape `dodecahedron` — nothing was written
bad behaviour rejected: True | compile error — nothing was written
play_capture: shots/mcp_capture.png | image content: True
critic_play: {'passed': True, 'outcome': 'win', 'collected': 9, 'ticks': 306, ...}
replay_verify: {'deterministic': True, ...}
```

Claude Code / Cursor config: `{ "command": "<abs path>/aether.exe", "args": ["mcp", "<project dir>"] }`.

---

## 9. Behaviour script API (Rhai; built-in modules run as native Rust)

```rhai
fn start(ctx) { }   // optional: once before the first tick
fn tick(ctx) { }    // every fixed tick (entity order, fully deterministic)
```

| Category | API |
|---|---|
| Self | `self_id()`, `pos_x/y/z()`, `vel_x/y/z()`, `grounded()`, `tick()`, `time()`, `dt()` |
| Mutate self | `set_pos`, `set_vel`, `set_vel_x/y/z`, `add_vel`, `set_rot`, `set_scale`, `set_emissive(r,g,b)` |
| Input | `input("jump")`, `input_axis("left","right")` (forward/back/left/right/jump) |
| World queries | `find(key)`, `find_all(key)`, `active(key)`, `count_active(key)`, `count_total(key)`, `dist(a,b)`, `dist_to(key)`, `pos_of_x/y/z(key)`, `grounded_of(key)`, `in_radius(x,y,z,r,tag)` |
| Mutate world | `set_active(key,bool)`, `set_emissive_of(key,r,g,b)`, `set_rot_of(key,x,y,z)`, `apply_impulse(key,ix,iy,iz)`, `explode(x,y,z,radius,force)` |
| Physics queries | `hit_count()`, `hit_speed()`, `hit_normal_x/y/z()`, `hit_other()`; `raycast(ox,oy,oz,dx,dy,dz,maxd)` → distance, `ray_id()`, `ray_normal_x/y/z()` |
| VFX | `burst(x,y,z,count,speed,r,g,b)`, `burst_self(...)`, `ring(x,y,z,r,g,b,radius)`, `ring_self(...)`, `trail(r,g,b,size)`, `flash(r,g,b,strength)` |
| HUD | `hud_rect(x,y,w,h,r,g,b,a)`, `hud_text(x,y,px,text,r,g,b,a)`, `hud_text_c(cx,y,px,text,r,g,b,a)`, `hud_bar(x,y,w,h,frac,r,g,b)` (virtual 720p canvas, top-left origin) |
| Audio / anim | `sfx(name)`; `play_anim("Run")`, `anim_speed(x)` |
| Props & state | `prop_num/str/bool`; `st_num`, `st_set`, `st_add`, `st_has` (per-entity persistent state) |
| Events & logs | `emit`, `emit_str`, `emit_num`, `log`; `rand()` deterministic RNG |
| Shared blackboard | `gnum(key, def)`, `gset(key, v)`, `gadd(key, delta)`, `ghas(key)` — one key/value table shared by all scripts, hashed deterministically |
| Autoplay | `press(action, down)` injects input (for a project's `*autoplay` module); `aether bot` / `critic_play` step directly and judge by `outcome == "win"` |
| Misc | `to_i(x)`, `id_of(prefix, i)` |

Built-in events: `orb`, `gate-open`, `win`/`lose` (set `outcome`), `fell` (respawn); tower defense: `wave`, `build`, `shot`, `kill`, `leak`; physics sandbox: `shockwave`, `thud`. Scripts have operation limits (expression depth 512/256); runtime errors are captured in `errors` and reported, never crash.

---

## 10. Validation rule codes (26, `aether rules`)

- **Errors**: AE101 unknown component · AE102 unknown mesh shape · AE103 duplicate entity id · AE104 missing/malformed field · AE105 behaviour not found · AE106 invalid transform · AE107 unknown rigidbody kind · AE108 colour out of range · AE109 camera target missing · AE110 script compile error · AE111 roughness/metallic out of range · AE112 unknown pattern · AE113 unknown collider shape · AE114 unknown camera kind · AE115 FOV out of range · AE116 empty scene · AE117 model asset not found · AE118 model failed to parse
- **Warnings**: AE201 no camera · AE202 multiple cameras · AE203 no mesh · AE204 sun intensity 0 · AE205 unknown top-level key · AE206 water material on non-plane · AE207 dynamic body without collider · AE208 script props hint

---

## 11. Source map and limitations

```
src/
  main.rs           CLI (clap) + encrypted player entry run_packed
  project.rs        manifest/scene schema, typed parsing, disk/pack dual VFS
  validate.rs       26 rule-code validator
  script.rs         Rhai engine + ctx API + WorldBuf
  native.rs         native Rust built-in behaviours (53–68× faster than Rhai)
  sim.rs            deterministic fixed-step sim: behaviours → physics → particles → camera → events
  physics.rs        sphere/box collision detection, contact solving, ray intersection
  assets.rs         GLB (nodes/skins/animations/textures) / OBJ+MTL parsing, cache
  pack.rs           AES-256-GCM pack builder, exe append/locator, in-memory decrypt
  font.rs           built-in 5×7 pixel font atlas
  audio.rs          procedural WAV synthesis + winmm playback
  math.rs/quat_inc.rs  hand-written vectors/matrices/quaternions (no glam)
  mesh.rs           8 procedural meshes
  render.rs         wgpu: shadows → HDR MSAA main pass (sky + procedural/models + skinning + water + particles) → bloom → ACES → HUD; PNG readback
  shaders/          mesh / sky / shadow / particles / hud / blur / composite (WGSL)
  headless.rs       scripted input, autoplay bot, offscreen shots, profiling, import_model
  window.rs         winit interactive window (hot reload + SFX)
  mcp.rs            MCP stdio server + JSON Patch + 25 tools
  template.rs / templates_more.rs   11 templates (garden/runner/dungeon/gallery/towerdefense/breakout/flappy/physics/anime/showcase/empty)
docs/               COMPARISON / AI_PIPELINE_EVAL / ASSETS_AND_PROTECTION / OPTIMIZATION (CN + EN)
samples/            robot.glb, tree.obj+mtl, Fox.glb, CesiumMan.glb, BrainStem.glb, DamagedHelmet.glb, Duck.glb, BoxTextured.glb
tools/              make_models.py, mcp_demo.py, mcp_model_demo.py, mcp_td_demo.py, test_pack.py
```

**Known limitations (no hiding)**: scripting is Rhai, not TypeScript (built-in modules are native Rust); HUD is rects/text/bars only, no buttons or mouse picking; no graphical editor (AI-driven + window player by design); physics is sphere/box/AABB impulse-based, no capsules/triggers/CCD; skeletal animation plays glTF clips linearly (no blend trees/morph/IK) and materials only sample baseColor textures (no normal/ORM/emissive maps); audio is single-channel winmm procedural SFX (no BGM mixing); no networking; forward PBR-lite, no GI/ray tracing/volumetric clouds; single scene; 25 MCP tools (Talos: 144); only Windows tested. Client-side encryption raises the cost of unpacking/patching but is not absolute (see [`docs/ASSETS_AND_PROTECTION.en.md`](docs/ASSETS_AND_PROTECTION.en.md) §II.4).

**Roadmap** (see [`docs/COMPARISON.en.md`](docs/COMPARISON.en.md) §9 and [`docs/OPTIMIZATION.en.md`](docs/OPTIMIZATION.en.md)): TypeScript (QuickJS) scripting → interactive UI (buttons/mouse picking) → web export → sequential-impulse physics/capsules/triggers → animation blending & more texture channels → replay files & screenshot diff → multi-channel audio → multi-scene & editor preview.

---

## 12. Licence and third-party assets

- Code released under the **MIT License**, see [`LICENSE`](LICENSE).
- `samples/Duck.glb`, `samples/BoxTextured.glb`, `samples/Fox.glb`, `samples/CesiumMan.glb`, `samples/BrainStem.glb`, `samples/DamagedHelmet.glb` come from [KhronosGroup/glTF-Sample-Models](https://github.com/KhronosGroup/glTF-Sample-Models) under their original licences, used as sample assets only (`robot.glb`, `tree.obj`, `tree.mtl` are generated by `tools/make_models.py` and released under MIT with this project).
- Runtime dependencies keep their own open-source licences: wgpu (MIT/Apache-2.0), winit (Apache-2.0), rhai (MIT/Apache-2.0), serde (MIT/Apache-2.0), image (MIT/Apache-2.0), clap (MIT/Apache-2.0), anyhow (MIT/Apache-2.0), aes-gcm (MIT/Apache-2.0), sha2 (MIT/Apache-2.0).

---

## 13. Versioning policy

- `0.0.1`: current stage (initial revision; official release 0.1.0). The initial public commit (`f992eea`) is a prototype snapshot and **does not count as 0.1.0**.
- `0.1.0`: tagged once the gates in [`docs/COMPARISON.en.md`](docs/COMPARISON.en.md) §9 are met — **done**: skeletal animation, HUD, procedural SFX, hot reload, profiling, encrypted single-file export, CN/EN docs; **still open**: TS/JS scripting (or equivalent behaviour library), interactive UI (buttons/mouse), web export, two-platform verification, sequential-impulse physics/capsules/triggers, CI over all templates.
