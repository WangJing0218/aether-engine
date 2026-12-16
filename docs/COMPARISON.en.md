# Aether Engine vs Mainstream and Other Notable Game Engines

> Written 2026-12-17. Aether is currently **0.0.1 (initial revision; official release 0.1.0)**: the initial public commit does not count as 0.1.0; 0.1.0 is reserved for the feature-complete release.
> Language: [中文](COMPARISON.md) · **English**
> Full AI-pipeline evaluation: [`AI_PIPELINE_EVAL.en.md`](AI_PIPELINE_EVAL.en.md). High-quality assets (glTF skeletal animation) and anti-decompile export: [`ASSETS_AND_PROTECTION.en.md`](ASSETS_AND_PROTECTION.en.md).
> This document tries to stay objective: it lists Aether's differentiators *and* its real gaps against mature engines.

---

## 1. One-paragraph conclusion

- **Unreal / Unity**: industrial full stacks (visual fidelity, editors, asset ecosystems, all platforms, commercial shipping). Aether is not a replacement for them today and should not try to be.
- **Godot**: open-source all-rounder; overlaps with Aether on "lightweight + open", but Godot has a full editor, animation, audio and export pipeline — Aether is far less complete there.
- **Bevy / Fyrox / O3DE / Stride and other Rust/C# open-source engines**: architectures worth learning from (ECS, editors, render pipelines), but none is designed around an AI-agent closed loop.
- **Talos / TapTap AI Native and other AI-native engines**: same lane as Aether. Aether's differences: **single 10.97 MB binary, fully open source, deterministic & re-verifiable, MCP loop + frame-capture verification, native Rust behaviours, zero-asset procedural rendering, encrypted single-file export, 11 playable/showcase templates**.
- **Right positioning for Aether**: not "a small Unreal", but an **AI-agent-native game workbench + verifiable, deterministic lightweight engine** (0.0.x prototype).

---

## 2. Aether capability snapshot (0.0.1)

| Module | Status |
|---|---|
| Language / build | 100% Rust (wgpu 0.20 + winit 0.29 + Rhai + serde + image + aes-gcm), single release binary **10.97 MB** (incl. embedded showcase animation assets) |
| Simulation | Deterministic 60 Hz fixed step, state hash re-computable (`replay_verify` / `--determinism`) |
| Behaviours | Built-in modules run as **native Rust** (`src/native.rs`, no interpreter / no per-tick snapshots); custom logic runs in Rhai (`ctx.*` API + shared blackboard + input injection) |
| Physics | Sphere/box/AABB collisions, restitution, Coulomb friction, linear damping, momentum exchange, static sphere colliders, contact stream (`hit_speed` …), raycasts, radius queries, impulses, explosions |
| Rendering | wgpu forward pipeline: 2048 shadows, 4×MSAA HDR, PBR-lite, procedural sky/stars, animated water, 8 point lights, procedural material patterns (bricks/planks/grid/tiles/checker/stripes) + noise detail, textured + **skinned** models, bloom, ACES, vignette, chromatic aberration, screen flash, dithering, HUD (pixel font) |
| VFX | GPU particles (glow dots / expanding shockwave rings / trails), bursts, embers, beat sparkles |
| Assets | GLB (glTF 2.0 binary: multi-material, baseColor textures + mipmaps, **skins + animation clips**), OBJ + MTL; `inspect-model` / `import-model` / MCP `asset_*` |
| Audio | 12+ procedural WAV sound effects synthesized in Rust, played via winmm; `ctx.sfx(name)` + automatic hooks; `AETHER_MUTE` |
| AI interface | 25 MCP tools (scene read/patch with validation, behaviour write, asset import, play/step, offscreen capture returning images, autoplay critic, determinism check, profiling, rule explainer) + 14 CLI commands |
| Validation | 26 rule codes (AE1xx/AE2xx) + `explain_rule` |
| Templates | **11 projects**: Aether Garden (collect-a-thon), Neon Drift (runner), Ember Vault (top-down dungeon), Model Garden (GLB/OBJ showcase), Rune Siege (tower defense), Prism Breaker (breakout), Sky Flap (flappy), Chain Reaction (physics sandbox), Hoshino Stage (anime idol procedural dance), Model Showcase (skinned glTF animation) |
| Export | `aether export` → single **AES-256-GCM encrypted `Game.exe`** (no plaintext scenes/scripts/assets; decrypted in memory at runtime); `--plain` for the old loose folder |
| Measured perf | Autoplay (release bot): tower defense 3053 ticks **15 ms** (Rhai interpreter: 793 ms, **≈53×**); breakout 3114 ticks **2 ms** (Rhai: 136 ms, **≈68×**); physics sandbox 156 ticks <1 ms (Rhai: 15 ms); cold start to 1080p frame ~0.8 s; TD profile 0.006 ms/tick ≈ 175k ticks/s (~2900× realtime headroom) |

---

## 3. Mainstream general-purpose engines

| Dimension | Aether 0.2-preview | Unreal Engine 5 | Unity 6 | Godot 4.x |
|---|---|---|---|---|
| Positioning | AI-agent native / deterministic lightweight | AAA visuals + film + Blueprints | All-platform generalist + largest ecosystem | Open-source all-rounder + lightweight |
| Languages | Rust (native behaviours) + Rhai (custom scripts) | C++ / Blueprints / Verse | C# | GDScript / C# / C++ |
| Rendering | Forward PBR-lite: shadows/sky/water/material patterns/skinning/particles/post/HUD | Nanite, Lumen GI, ray tracing, virtual shadows, volumetric clouds, Niagara | URP/HDRP/SRP, ray tracing, VFX Graph | Forward+/Mobile/Compatibility, optional GI |
| Physics | Sphere/box/AABB rigid bodies + raycasts + explosions (own, lightweight) | Chaos (rigid bodies, ragdolls, vehicles, destruction, fluids) | PhysX / Box2D (2D) | Jolt / GodotPhysics (3D), GodotPhysics (2D) |
| Animation | glTF skeletal skinning + clip playback (linear; no blend trees/morph/IK); procedural part animation too | Skeletal/Sequencer/IK/Control Rig | Mecanim/Animator/Timeline | Skeleton3D/AnimationTree |
| Audio | 12+ procedural SFX (single-channel winmm, no BGM mixing) | Full (MetaSounds) | Full (FMOD/Wwise) | Full (AudioStreamPlayer) |
| UI | Pixel-font HUD (rects/text/bars; no interactive widgets) | UMG | UGUI/UI Toolkit | Control nodes |
| Editor | None (CLI + MCP + window player) | Full | Full | Full |
| Platforms | Windows tested (code cross-platform) | All + consoles | All + consoles | All + Web |
| Size / startup | **10.97 MB / ~0.8 s to a frame** | Tens of GB / minutes | GBs / ~10 s | ~100 MB / seconds |
| Asset ecosystem | GLB/OBJ only (no store) | Fab + Quixel etc. | 280k+ Asset Store | Official Asset Library |
| AI/agent fit | **25 MCP tools + autoplay + frame-capture verification + determinism + encrypted export** | Plugin ecosystem, not native | MCP/plugin ecosystem, not native | Small community MCP |
| Export protection | Single encrypted exe (AES-256-GCM, in-memory VFS) | `.pak` (+ optional AES, key shipped in build) | Asset bundles (mature ripping tools) | `.pck` (community tools can restore scenes/scripts) |
| Licence / price | MIT (own prototype) | Free + 5% royalty / seats | Subscription | MIT |

**Conclusion**: on visual ceiling, content scale, platform coverage and commercial shipping, Aether is orders of magnitude behind all three; on "tiny footprint, instant startup, and an agent that can directly read/write a project and verify the result", Aether is a different species.

---

## 4. Other notable engines (and what to learn from them)

| Engine | Type / language | Strengths | Takeaway for Aether |
|---|---|---|---|
| **Bevy** | Rust ECS engine | ECS architecture, plugin ecosystem, wgpu renderer | ECS data layout and scheduling; gradual ECS migration of physics/scripts |
| **Fyrox** | Rust engine | Rare full editor in Rust + scenes/animation/physics | In-editor play; scene serialization design |
| **O3DE** | Apache-2.0 (ex-Lumberyard) | Modular render pipeline, large worlds | Pipeline abstraction and asset pipeline |
| **Stride / Flax** | C# open-source engines | Lightweight editors + C# hot reload | Hot-reload scripting experience |
| **Godot** | MIT full-featured | Scene tree + nodes + signals, fast GDScript onboarding, all-platform export | Node/component model, `@export`-style properties, export templates |
| **GameMaker** | Commercial 2D | Fastest 2D workflow, GML | 2D sprite/tilemap tooling |
| **Construct 3** | No-code Web | Event-sheet logic, runs in the browser | Event (condition-action) model maps well to AI generation |
| **Defold** | Apache-2.0 lightweight | Tiny runtime, message-driven, mobile-friendly | Messaging, collection organisation |
| **Cocos Creator / LayaAir** | Chinese Web/mini-game | WeChat mini-game ecosystem | Mini-game export, package size control |
| **PlayCanvas / Babylon.js / Three.js** | Web (JS/TS) | Instant in-browser play, shortest sharing path | **Web export is Aether's most important missing piece** |
| **MonoGame / Raylib / Love2D** | Code-first minimal frameworks | Minimal API, fast startup, low learning cost | Minimal API design and the "no editor" route |
| **Talos Engine** | Rust + wgpu, AI-native (invite) | 144 MCP tools, editor + Activity diff, TS behaviours, GI/ray tracing/virtual geometry, rollback networking, playtest bot, training/sim tooling | Direct benchmark: tool depth, editor, TS runtime, rollback networking |
| **TapTap AI Native** | Pure-code, agent-driven creation | 2D engine designed around AI-operated logic + one-click publish | Agent-oriented API design and publishing pipeline |
| **Rosebud / Ludo etc.** | Prompt-to-mini-game generators | Zero barrier, instant Web play | Not exportable as a project; Aether takes the "exportable project + verifiable" route |

---

## 5. Dimension scores (1–5, subjective but based on measurements)

| Dimension | Aether | Unreal | Unity | Godot | Bevy | Talos |
|---|---|---|---|---|---|---|
| Lightweight / startup | **5** | 1 | 2 | 4 | 4 | 3 |
| AI/agent loop (read/write → validate → playtest → capture) | **5** | 3 | 3 | 2.5 | 2 | **5** |
| Determinism / reproducible tests | **5** | 3 | 3 | 3.5 | 3 | **5** |
| Rendering ceiling | 3 | **5** | 4.5 | 3.5 | 3 | 4.5 |
| Physics completeness | 2.5 | **5** | 4.5 | 4 | 3 | 3.5 |
| Animation | 3 (glTF skinning + linear clips; no blend trees/morph/IK) | **5** | **5** | 4 | 2.5 | 4 |
| Audio | 2 | **5** | **5** | 4.5 | 2 | 3.5 |
| UI/HUD | 3 | **5** | **5** | 4.5 | 2 | 4 |
| Editor | 1 | **5** | **5** | 4.5 | 1 | 4 |
| Platform coverage | 2 | **5** | **5** | 4.5 | 3 | 2.5 |
| Asset ecosystem / community | 1 | **5** | **5** | 4 | 3 | 1.5 |
| Native performance / extensibility | 4.5 | 5 | 4 | 4 | **5** | 4.5 |
| Export hardening (anti-decompile) | **4** (single AES-256-GCM exe) | 3 | 2.5 | 2 | 2.5 | 3.5 |
| Ease of learning (higher = easier) | **4.5** | 1.5 | 3 | 4 | 2.5 | 3 |

---

## 6. Choosing an engine

| Need | Recommendation |
|---|---|
| AAA/console visuals, film-grade content, large teams | Unreal 5 |
| Mobile/cross-platform commercial projects, store assets, hiring pool | Unity 6 |
| Open source, full-featured, small teams, free commercial use | Godot 4 |
| Rust stack, engine ecosystem, ECS enthusiasts | Bevy / Fyrox |
| 2D mini-games / WeChat mini-games | Godot / Cocos Creator / GameMaker / Defold |
| Web-shareable 3D showcases / mini-games | PlayCanvas / Babylon.js / Three.js |
| Teaching / prototyping / minimal code | Raylib / Love2D / MonoGame |
| **AI-agent automated development + reproducible verification + tiny distribution + readable, editable project text + single-file encrypted export** | **Aether (initial revision; official release 0.1.0)** |
| Invite-only beta, TS behaviours, GI/ray tracing, rollback networking, training tooling | Talos |

---

## 7. Aether vs Talos: what we already have / what is missing

**Where Aether differs today**
- Open source MIT, single 10.97 MB binary, zero dependencies, no invite; Talos is closed, invite-only, 174 MB installer.
- Deterministic state hashes + `replay_verify` + autoplay + capture-as-image → a complete "edit → validate → run → see → win" loop reproducible from scripts (`mcp_demo.py` etc.).
- Native Rust built-in behaviours (53–68× faster than the interpreter) while custom scripts still work in Rhai.
- Real glTF skeletal animation (Fox/CesiumMan/DamagedHelmet showcase) and PBR-textured models on top of zero-asset procedural rendering.
- Single-file encrypted export (AES-256-GCM, in-memory VFS) with no plaintext scenes/scripts/assets on disk.
- 11 templates covering 9 genres + an animated showcase, all validated, all exportable.

**Where Aether still trails Talos**
- Tool count & depth (25 vs 144; missing UI tree, replay files, difficulty reports, semantic search, deeper profiler).
- Editor and Activity diff (human collaboration experience).
- TypeScript behaviour runtime (the language AI knows best).
- Rendering ceiling (no GI/ray tracing/virtual geometry/volumetric clouds), full animation blending, multi-channel audio, interactive UI, rollback networking.
- Platforms (only Windows tested), community/docs/test coverage.

---

## 8. Key implementations worth borrowing → Aether plan

| Source | Key implementation | Aether plan |
|---|---|---|
| Unity | Prefab / component Inspector / Addressables | Entity templates + runtime `spawn`; asset reference table |
| Unreal | Blueprint/material graphs (node scripting); GAS; Niagara | Data-driven behaviour graphs; modular particle emitters |
| Godot | Scene tree/signals, export templates, `@export` | Parent/child hierarchy, event subscriptions, export templates |
| Bevy | ECS, system scheduling, plugins | ECS for physics/scripts, staged scheduling |
| Fyrox / Godot | Embedded editor + hot reload | egui inspector, file-watched hot reload (hot reload already in window player) |
| Rapier / Box2D / PhysX | Iterative solvers, contact manifolds, CCD | Upgrade impulse method to sequential impulses + persistent contacts |
| Three.js / PlayCanvas | Web distribution | wasm32 + WebGPU single-page export |
| Talos | 144 MCP tools, replay/profiling, TS behaviours | More tools, replay files, TS/QuickJS scripts |
| Defold / Cocos | Tiny runtime / mini-game export | Even smaller builds, Web share links |

---

## 9. Conclusion and 0.0.x → 0.1.0 gates

Aether today is a **distinctive but still incomplete** engine: first-tier thinking on "AI-native loop + determinism + lightweight", still an early prototype on "engine completeness" (animation blending, multi-channel audio, interactive UI, editor, platforms, ecosystem are all missing or partial). It should not compete with Unreal/Unity on visual ceiling or content scale; its moat is "**can an agent independently, quickly and verifiably finish a game and ship it**".

Proposed **0.1.0 acceptance gates** (tag 0.1.0 only after all are met):
1. Scripting: TypeScript/JS (QuickJS) or a Rust behaviour library covering all templates; precise script error locations.
2. Interaction: interactive UI (buttons, mouse picking via raycast) on top of the existing HUD.
3. Content: skeletal animation ✅ (glTF skins/animations, linear clips), audio ✅ basic procedural SFX (multi-channel mixing still open), configurable particle emitters.
4. Physics: sequential-impulse solver, capsules, triggers, collision layers/masks, CCD.
5. Distribution: `aether export --web` single-page WebGPU/HTML ✅ encrypted native single-file export; at least two platforms verified.
6. Engineering: hot reload ✅, replay files, profiling report ✅, CI covering all templates; editor/preview panel.
7. Docs: CN/EN README ✅ + guides + sample library; MCP tools ≥ 40.
