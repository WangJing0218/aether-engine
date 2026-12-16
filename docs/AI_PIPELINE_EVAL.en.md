# Full-Pipeline AI Game Development on Aether — Suitability Evaluation (initial revision; official release 0.1.0)

> Evaluated 2026-12-17 · Engine version 0.0.1 · Method: evidence from actually building 11 real templates (platformer / runner / dungeon / model showcase / tower defense / breakout / flappy / physics sandbox / anime dance / skeletal-animation showcase), MCP end-to-end scripts, autoplay wins, frame captures and profiling. Each stage scored 1–5.
> Language: [中文](AI_PIPELINE_EVAL.md) · **English**

---

## 1. Bottom line

| Engine | Overall AI-pipeline fit (out of 10) | One line |
|---|---|---|
| **Aether 0.2-preview** | **8.0** | Tightest closed loop (MCP → validate → playtest → capture → autoplay win → profile), plus encrypted single-file export and glTF skeletal animation; still filling content-side gaps (interactive UI, web export, physics solver depth) |
| Talos (0.8 beta) | 8.0 | Most complete tooling and editor, TS behaviours + GI/ray tracing + rollback networking, but closed, invite-only, 174 MB, not self-hostable |
| Godot 4 | 5.5 | Open-source all-rounder, text-based scenes are AI-friendly, but no native MCP/autoplay loop — AI must drive the editor or build tooling |
| Unity 6 | 5.0 | Largest ecosystem, solid C#, but scenes/prefabs are binary/complex YAML — AI struggles to edit directly; verification relies on humans looking at the editor |
| Unreal 5 | 4.5 | Visual ceiling, but Blueprints/material graphs/large projects are hostile to AI, slow iteration, huge footprint |

**Aether's core suitability comes from six things — "readable text project + validate-before-write + deterministic simulation + offscreen frame capture + autoplay win proof + performance profiling" — plus (new) glTF skeletal animation and AES-256-GCM single-file export**, not from visual ceiling or feature count.

---

## 2. Stage-by-stage evaluation

| Stage | How an AI does it in Aether (tools) | Evidence | Score | Unity / Unreal / Godot / Talos | Gaps → what changed |
|---|---|---|---|---|---|
| ① Requirements → scaffold | `aether new <dir> --template <10 choices>` / MCP `project_create` | 11 templates generated with one command, all pass `validate` | **5** | Talos 5 / Godot 4 / Unity 3 / Unreal 2 | Templates now cover 9 genres + an animated showcase |
| ② Scene building | `scene_read` / `scene_patch` (`@id` addressing, validate before writing) / `entity_add/remove` | Invalid patch (unknown shape) rejected with AE102, file untouched; AI adds a blue orb → validate → win in 306 ticks | **5** | Talos 5 / Godot 3.5 (tscn text) / Unity 2 / Unreal 1.5 | No parent-child hierarchy/prefab yet (P1) |
| ③ Behaviour logic | `behaviour_write` (compile first) → built-in modules run as **native Rust**, custom logic in Rhai; shared blackboard / input injection / contact events / raycasts / explosions | TD 5 waves 30 enemies; physics sandbox shockwaves; bad AI script rejected with compile error | **4.5** | Talos 5 (TS) / Unity 4 (C#) / Godot 4 (GDScript) / Unreal 3 (Blueprints unfriendly to AI) | Scripting still Rhai, not TS (P0); Rhai nesting limits relaxed and diagnostics improved |
| ④ Assets / AI modeling | `asset_list/inspect/import`, `inspect-model/import-model`; GLB (**incl. skins + animation clips**) / OBJ + MTL + baseColor textures; auto bounds & collider | `mcp_model_demo.py`: import tree.obj → entity → bot wins in 314 ticks → capture shows correct materials; showcase loads Fox/CesiumMan/DamagedHelmet with animation | **4.5** | Unity 5 (store) / Unreal 5 (Fab) / Godot 4 / Talos 4.5 | No normal/ORM/alpha textures, no morph/IK yet; GLB skeletal animation ✅ done |
| ⑤ Visuals & VFX | Procedural sky/water/material patterns/noise, particles/shockwave rings/trails/flashes/chromatic aberration, HUD pixel font, skinned models; `play_capture` returns images to the AI | 10 games with 1080p captures; AI-added orb confirmed in capture; HUD text readable in captures | **4** | Unreal 5 / Unity 4.5 / Godot 4 / Talos 4.5 | No GI/ray tracing (not chasing); **HUD/text, skeletal animation, shockwave VFX all added** |
| ⑥ Play-test verification | `play_start/step/input/query`, `critic_play` / `aether bot` (driven by project `*_autoplay` behaviours), `replay_verify` | 11 templates validate + deterministic hashes match; TD 3053 ticks, breakout 3114 ticks fully automated | **5** | Talos 5 / Unity 3 / Unreal 2.5 / Godot 2.5 | Only two bot modes (orb/goal and autoplay); could add more strategies |
| ⑦ Tuning & regression | `validate` (26 rule codes), `critic_check`, `explain_rule`, `play_profile` / `aether profile`, `--determinism` | TD profile: 0.006 ms/tick ≈ 175k ticks/s (~2900× realtime headroom); native behaviours 53–68× faster than Rhai | **4.5** | Talos 5 (profiler/replay/difficulty reports) / Godot 3 / Unity 3 / Unreal 3 | No replay files or difficulty-curve reports yet; **profiling added** (CLI + MCP) |
| ⑧ Shipping | `aether shot` (PNG/sequences), `aether run` (**hot reload** + procedural SFX), `aether export` (**single AES-256-GCM encrypted `Game.exe`**) | Release 10.97 MB single binary; export output folder holds only `Game.exe`, decrypted in memory, renders identically (same state hash); hot reload rebuilds on file change | **4** | Unity 5 / Unreal 5 / Godot 5 / Talos 4 (Web preview) | **No web export** (top P1); **audio + hot reload + encrypted single-file export added** |

---

## 3. Overall comparison (AI-suitability lens)

| Dimension | Aether | Talos | Godot | Unity | Unreal |
|---|---|---|---|---|---|
| Project readability / direct AI editing | **5** (pure JSON + text scripts) | 5 | 3.5 (tscn) | 2 (scene YAML/binary) | 1.5 |
| Native agent interface (MCP) | **5** (25 tools) | **5** (144) | 2 | 2.5 | 2.5 |
| Validate-before-write / reject invalid edits | **5** (26 rule codes) | **5** | 2 | 2 | 2 |
| Deterministic reproduction / regression tests | **5** (state hash) | **5** | 3.5 | 3 | 3 |
| Visual self-check (capture for the AI) | **5** | **5** | 2.5 | 2.5 | 2.5 |
| Autoplay / win proof | **5** | **5** | 2 | 2.5 | 2.5 |
| Performance profiling | 4.5 (ms/tick, headroom) | **5** (full profiler) | 3 | 3.5 | 4.5 |
| Content ceiling (animation/audio/UI/visuals) | 3 | 4.5 | 4 | 5 | 5 |
| Distribution (Web / platforms / stores) | 2.5 (Windows single exe, encrypted) | 3 | 4.5 | 5 | 5 |
| Anti-decompile export | **4.5** (AES-256-GCM in-exe pack) | 3.5 | 2 (`.pck` restorable) | 2.5 | 3 |
| Ease & size | **5** (10.97 MB / ~0.8 s) | 3 | 4 | 2.5 | 1.5 |

---

## 4. Shortcomings closed / strengths strengthened (this round and the previous ones)

**Closed and verifiable**
1. **HUD / text** (previous round): 5×7 pixel font atlas (`src/font.rs`) + screen-space HUD pipeline (`hud.wgsl`, virtual 720p canvas); API `hud_rect / hud_text / hud_text_c / hud_bar`. Wired into TD, breakout, flappy, orb games, physics sandbox, anime stage, showcase.
2. **Procedural audio** (previous round): in-memory WAV synthesis (`src/audio.rs`), 12+ effects, winmm playback, `ctx.sfx(name)`, `AETHER_MUTE`.
3. **Hot reload** (previous round): `aether run` polls `scenes/ behaviours/ assets/` and rebuilds the sim.
4. **Profiling** (previous round): `aether profile` + MCP `play_profile`.
5. **Physics + VFX + native Rust behaviours** (earlier rounds): collisions/friction/restitution/momentum/contacts/raycasts/explosions; particles/rings/trails/flash/chromatic aberration; 53–68× faster built-in behaviours.
6. **Skeletal animation (new)**: glTF skins + animation clips (T/R/S linear), 64-bone GPU palette, skinned shadows, deterministic clip clock, `ctx.play_anim / ctx.anim_speed`; `showcase` template with Fox (Survey/Run/Walk), CesiumMan (walk), DamagedHelmet (PBR).
7. **Anti-decompile export (new)**: `aether export` → single `Game.exe` with AES-256-GCM encrypted pack (per-build salt, per-file nonce), in-memory VFS, `Game.exe --shot/--info/--validate`; unique markers appear 0 times in plaintext; packed exe renders the same state hash as the source project. `--plain` keeps the loose export for debugging.

**Still missing (by priority)**
- P0: TypeScript/JS scripting runtime (QuickJS) or more native Rust behaviours; interactive UI (buttons, mouse picking — raycast exists); physics solver upgrade (sequential impulses, capsules, triggers, CCD).
- P1: Web export (wasm32 single page); replay files & screenshot diff; difficulty-curve report; multi-channel audio mixing; animation blending; normal/ORM/emissive texture maps.
- P2: editor/preview panel, multi-scene flow, Linux/macOS verification, rollback multiplayer.

---

## 5. Next moves to strengthen the edge (AI-native differentiation)

1. **Deeper "see it" verification**: `screenshot.diff` (before/after pixel diff + region highlights), `hud.read` (structured JSON of current HUD text so AI can assert UI strings/values), GIF/MP4 recording.
2. **Stronger autoplay**: multi-strategy bots (dodge/build/race/dialogue choices), difficulty reports (lives left per wave, kill timings), random-seed sweeps (win rate over 100 runs).
3. **Tighter performance loop**: `play_profile` baselines in regression (alert when ms/tick regresses >20%); hot reload + MCP `play_capture` for second-scale "edit → see" loops.
4. **Templates as a dataset**: 11 templates serve as few-shot examples; MCP `project_create` supports `--from <template> --variant` so AI starts by editing a template instead of from scratch.

---

## 6. 0.1.0 gates (updated)

Tag 0.1.0 only when all of the following are met (currently 0.0.1; the initial commit `f992eea` does not count as 0.1.0):
1. TS/JS scripting runtime (or an equivalent Rust behaviour library covering all templates) ⬜
2. Skeletal animation ✅ (blending ⬜) 3. Multi-channel audio ⬜ (basic SFX ✅) 4. Sequential-impulse physics + capsules + triggers ⬜ 5. Web export + two-platform verification ⬜ (encrypted Windows export ✅) 6. Hot reload ✅ / replay files ⬜ / profiling ✅ / screenshot diff ⬜ 7. CI regression across all templates ⬜ 8. CN/EN docs ✅
