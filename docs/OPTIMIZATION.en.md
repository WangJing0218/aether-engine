# Aether Engine Optimization Roadmap (vs Unreal / Unity / Godot / Talos)

> Written 2026-12-17, based on hands-on use of Aether Engine 0.2.0-preview (Rust + wgpu + Rhai, single 10.97 MB binary, 10 playable/showcase templates).
> Language: [中文](OPTIMIZATION.md) · **English**
> Status marks: ✅ implemented since this document was first drafted; ⬜ still open.

---

## 1. Where each engine is strong

| Dimension | Unreal 5 | Unity 6 | Godot 4 | Talos (0.8 beta) | Aether 0.2-preview |
|---|---|---|---|---|---|
| Positioning | AAA visuals + Blueprints/film | All-platform generalist + ecosystem | Open-source lightweight all-platform | **AI-agent native**, Rust, deterministic | **AI-native + tiny + verifiable + encrypted export** |
| Rendering | Nanite/Lumen/ray tracing/virtual shadows | URP/HDRP, SRP | Forward+/Mobile, optional GI | wgpu: GI, ray tracing, virtual geometry, volumetric clouds, VFX | wgpu forward: shadows, PBR-lite, sky, water, material patterns, skinning, particles, bloom, ACES, HUD (no GI/RT) |
| Scripting | C++ / Blueprints | C# | GDScript / C# | TypeScript behaviours (`ctx`) | Built-in behaviours in **native Rust** + custom Rhai (`ctx`) |
| Editor | Full editor | Full editor | Full editor | Built-in editor + Activity diff | None (CLI + window player + MCP) |
| AI interface | Plugins/MCP ecosystem | MCP/plugins | A few community MCPs | **144 MCP tools + playtest bot + capture** | **25 MCP tools + playtest bot + capture + model import + profiling** |
| Assets | Store + import pipeline | Asset Store + import | Import pipeline | Asset pipeline + editor | GLB (incl. **skinning + clips**) / OBJ + MTL + baseColor textures |
| Physics | Chaos (rigid bodies/ragdolls/vehicles) | PhysX | Jolt/GodotPhysics | In-house (with rollback networking) | Sphere/box/AABB impulse bodies + raycasts + explosions |
| Animation | Skeletal/Sequencer/IK | Mecanim | Skeletal/Skeleton3D | Yes (animator component) | **glTF skeletal skinning + linear clips** ✅; procedural part animation ✅ (no blend trees/morph/IK) |
| Audio | Full | Full | Full | Yes (audio module) | 12+ procedural SFX ✅ (single-channel winmm, no BGM mixing) |
| Networking | Full | Netcode/Mirror | High-level multiplayer | **Native rollback** (5000-connection test) | None |
| Platforms | All + consoles | All + consoles | All + Web | Windows/Linux, Web preview | Windows (code cross-platform, only Windows tested) |
| Size/startup | Tens of GB / minutes | GBs / ~10 s | ~100 MB / seconds | 174 MB installer | **10.97 MB / ~0.8 s to a 1080p frame** |
| Access/cost | Free + royalty / seats | Subscription | MIT | Invite-only; $150/user/month from 2027 | Own prototype (MIT) |

**Bottom line first**: Aether should not chase Unreal/Unity/Godot's "everything for everyone" (editors, AAA rendering, all platforms, store ecosystems — decades of engineering and commercial moats). It should push **"can an AI agent independently, quickly and verifiably finish a game of a given genre and deliver it"** to the extreme, competing in Talos's lane while differentiating with open source, extreme lightness, self-hostability and encrypted single-file shipping.

---

## 2. Gap matrix (ordered by "does it block an AI from finishing a game alone")

| Capability | Status | Impact on the AI loop | Priority |
|---|---|---|---|
| Scripting language (Rhai) | Usable; no type checking, functions cannot capture script constants, no closures, nesting limits (raised to 512/256), error messages average | **High**: complex gameplay scripts cause friction and rework | **P0** ⬜ (TS/QuickJS) |
| Physics / raycasts / triggers | ✅ sphere/box/AABB impulse solver, raycasts, `in_radius`, `explode`, `apply_impulse`, contact events; ⬜ no capsules, triggers, CCD, sequential impulses | **High**: shooters, click-to-place, mechanisms need more primitives | **P0** ⬜ (solver/capsule/trigger) |
| UI / HUD / mouse picking | ✅ pixel-font HUD (rects/text/bars) + `hud_*` API; ⬜ no buttons/interactive widgets, no mouse picking | **High**: menus, clickable UI still missing | **P0** ⬜ (interactive UI + mouse) |
| Skeletal animation | ✅ glTF skins + clips (linear), 64-bone GPU palette, deterministic clock; ⬜ no blending, morph targets, IK | Medium-High: AI-generated characters usually ship with clips — now playable | **P0** ✅ |
| Asset texture channels | baseColor only; no alpha, normal, ORM, emissive maps; plain `.gltf` unsupported | Medium: visual ceiling and asset compatibility | P1 ⬜ |
| Multi-scene / prefab / parent-child | Single scene; no prefab; no parent hierarchy | Medium: big levels and reuse | P1 ⬜ |
| Hot reload / live editing | ✅ `aether run` watches files and rebuilds the sim | Medium: iteration speed | P1 ✅ |
| Rendering | ✅ material patterns/noise, particles, shockwave rings, chromatic aberration, HUD; ⬜ no SSAO/TAA/CSM, no terrain | Medium: visual polish | P1 partial |
| Audio | ✅ procedural SFX (12+); ⬜ no multi-channel mixing, BGM, positional audio | Medium: "finished feel" | P1 partial |
| Export platforms | ✅ single encrypted Windows exe (AES-256-GCM); ⬜ no Web export | **High (reach)**: Web export = share with one link | P1 ⬜ |
| Anti-decompile | ✅ encrypted single-file export, in-memory VFS, tamper-evident GCM | High for commercial/competitive use | ✅ |
| Networking / multiplayer | None | Low (for now) | P2 ⬜ |
| Editor | None (by design) | Low for AI-driven work | P2 ⬜ |
| MCP tool breadth | 25 tools (Talos 144) | Medium: more verification/profiling/recording tools | P1 partial |
| Docs | ✅ CN/EN README + 4 bilingual docs | — | ✅ |

---

## 3. Optimization directions (by priority)

### P0-1 Scripting upgrade: Rhai → TypeScript (QuickJS / Boa), or strengthen Rhai
- **Why**: Talos picking TS is right — most training data is TS, so AI writes it most reliably. Building the tower defense exposed three Rhai pitfalls: statement nesting depth limit (had to raise to 256), functions cannot reference top-level constants (path/coordinate tables rebuilt per call), weak error locations.
- **How**:
  - A: embed `rquickjs` (QuickJS, fast compile, ~1 MB) or `boa_engine` (pure Rust), keep the same `ctx` API names, auto-generate `.d.ts` for AI; support async/callbacks/modules.
  - B: keep Rhai as a lightweight mode and add event subscriptions, type hints and better diagnostics.
- **Acceptance**: rewrite the TD `td_enemy`/`td_tower` in TS with fewer lines and higher first-try correctness.

### P0-2 Physics & query primitives — partially done ✅
- ✅ Sphere/box/AABB collisions, restitution, Coulomb friction, damping, momentum exchange, contact events, raycasts, radius queries, impulses, explosions, static sphere colliders.
- ⬜ Capsule character controller; sequential-impulse solver with persistent contacts; trigger volumes (`trigger` component + enter/exit events); runtime `ctx.spawn(entityTemplate, pos)`.
- **Acceptance**: raycast-driven "click ground to place a tower"; triggers for zones; spawn for dynamic bullets/enemies.

### P0-3 Interactive UI / mouse — HUD done ✅, widgets open ⬜
- ✅ Screen-space HUD layer: `hud_rect / hud_text / hud_text_c / hud_bar`, built-in 5×7 pixel font atlas, virtual 720p canvas; wired into TD, breakout, flappy, orb games, physics sandbox, anime stage, showcase.
- ⬜ Buttons / images / sliders, mouse picking (screen → ray → entity), `ui.tree` / `ui.click` MCP tools for AI verification.
- **Acceptance**: TD shows gold/wave/lives and win/lose banners (✅ done); mouse-click placement on pads (⬜).

### P0-4 Skeletal skinning animation — done ✅ (blending open)
- ✅ glTF `skins` / `animations` (JOINTS_0/WEIGHTS_0, inverse bind matrices, T/R/S linear keyframes), GPU skinning (64-bone palette), skinned shadows, deterministic clip clock, `ctx.play_anim("Run")` / `ctx.anim_speed(x)`.
- ✅ Showcase: Fox (Survey/Run/Walk), CesiumMan (walk), DamagedHelmet (PBR), robot/duck/trees.
- ⬜ Clip cross-fade / blend trees, morph targets, IK, animation events.

### P1-1 Web export (WASM / WebGPU) ⬜
- wgpu/winit support wasm32; work items: bundle project files into a virtual filesystem (or embed), make Rhai/TS wasm-friendly, `aether export --web` producing a single static page. This is the **overtake point vs Talos** (Web preview only): an AI finishes a game and shares a link.

### P1-2 Hot reload ✅ + replay / profiling ✅ + screenshot diff ⬜
- ✅ `aether run` watches `scenes/ behaviours/ assets/` and rebuilds the sim (title shows RELOADED).
- ✅ `aether profile [dir] --ticks N` and MCP `play_profile` (ms/tick, ticks/s, realtime headroom, entity/script/particle/contact counts).
- ⬜ `--record` replay files; MCP `replay.save/load`, `screenshot.diff` (before/after pixel diff).

### P1-3 Rendering & audio completion
- Rendering: CSM cascaded shadows, SSAO, TAA/FXAA, configurable particle emitters, trails, terrain heightmaps, HDRI sky, volumetric fog; `aether shot --gif/--mp4`.
- Audio: ✅ procedural SFX (`ctx.sfx`, 12+ effects, winmm). ⬜ multi-channel mixer, BGM loops, positional audio, `ctx.audio.play` with options.

### P1-4 Scene engineering & protection
- Multi-scene switching, prefab/entity templates, parent-child transform hierarchy, save/load of globals.
- Assets: normal/ORM/alpha textures, OBJ/GLB export, automatic convex colliders.
- ✅ Protected export: AES-256-GCM single-file `Game.exe`, per-build salt + per-file nonce, in-memory VFS, tamper-evident; `--plain` kept for debugging. ⬜ Integrity self-check, on-demand chunk decryption, anti-debug (see `ASSETS_AND_PROTECTION.en.md` §II.4).

### P2 Differentiation & ecosystem
- **AI-native tooling depth**: expand MCP from 25 to 60+ (`critic.difficulty`, `play.coverage`, `hud.read`, `screenshot.diff`, `asset.generate` hooks, `scene.search`).
- Platforms: Linux/macOS build verification, mobile later.
- Multiplayer: lockstep/rollback on top of the deterministic simulation (the state hash foundation exists).
- Selective rendering advances (SSR, soft shadows) — no ray tracing, stay light.

---

## 4. Three suggested milestones

| Milestone | Content | Acceptance criteria |
|---|---|---|
| **M1 "AI can finish a complete small game"** (≈1–2 weeks of work) | P0-2 remaining physics (capsule/trigger/spawn) + P0-3 interactive UI/mouse + script diagnostics | TD upgraded to mouse-click placement + interactive HUD; `aether bot` and MCP `critic_play` still pass |
| **M2 "Characters & reach"** | Animation blending + P1-1 Web export | Imported animated GLB hero in a third-person runner; `aether export --web` gives a shareable link |
| **M3 "AI-native edge"** | P0-1 TS scripting + replay/screenshot diff + multi-channel audio/particles | AI edits a script → window hot-reloads instantly; MCP returns difficulty & frame-time reports; TS template game passes |

---

## 5. One-sentence summary

Versus Unreal/Unity/Godot: **don't chase breadth; learn their "finished feel" ingredients (UI, animation, audio, particles) and expose them as primitives an AI can call directly**.
Versus Talos: **keep thickening the core loop (determinism, capture verification, profiling, autoplay) and differentiate with open source, ~11 MB, zero dependencies, encrypted single-file export and Web one-link sharing**.
Top three next things: **① TypeScript scripting (or more Rust built-ins) ② interactive UI + mouse picking ③ Web export** — these decide whether AI can deliver TD-class games at a finished level.
