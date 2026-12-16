# Complete Game Genre Map (60 categories) and Aether Coverage

> Version 0.0.1 (initial revision; official release 0.1.0). Language: [中文](GAME_GENRES.md) · **English**
> You are right — game genres are far more than 8. Below are **11 families × 60 categories** of common game types, with Aether's current demo coverage:
> ✅ playable/showcase demo template ｜ ◐ coverable by an existing template or small change ｜ ⬜ no demo yet (roadmap)
> Current **11 demo templates** (`games/`): Aether Garden, Neon Drift, Ember Vault, Model Garden, Rune Siege, Prism Breaker, Sky Flap, Chain Reaction, Hoshino Stage, Model Showcase, Iron Arena.
> All demos as GIFs + stills: `demo/index.html`.

---

## 1. Action (10)

| Category | Core mechanic / view | Coverage | Demo / notes |
|---|---|---|---|
| Platformer | Jumping, gravity, collect/reach goal; side or 3D chase cam | ✅ | **Aether Garden** |
| Endless runner | Auto-forward, lane steering, obstacles; chase cam | ✅ | **Neon Drift** |
| Side-scrolling action platformer | Jump + combat combo | ◐ | Garden + enemy script |
| Beat'em up / melee brawler | Close-range attack, knockback, hit reactions | ✅ | **Iron Arena** (sword hero, knockback, camera shake) |
| Hack & Slash | Swarms, area attacks | ◐ | Arena + more waves |
| Shooter FPS/TPS | Crosshair, raycast hits, gallery/levels | ⬜ | Planned `shooter` (raycast + crosshair HUD + target models) |
| Bullet hell / dodge | Dense projectiles, grazing, survival | ⬜ | Planned (particles + sphere collision ready) |
| Stealth | Vision cones, alert, backstab | ⬜ | Needs vision/patrol AI |
| Rhythm action | Beat judgement, combo | ⬜ | Planned `rhythm` |
| Physics action / sandbox action | Physics-driven destruction | ✅ | **Chain Reaction** |

## 2. Adventure (5)

| Category | Coverage | Notes |
|---|---|---|
| Action-adventure | ◐ | Arena + exploration |
| Point & Click | ⬜ | Needs mouse picking (raycast ready, UI interaction pending) |
| Visual Novel | ⬜ | Planned `vn` (dialogue HUD + branches; text HUD ready) |
| Interactive story / branching | ⬜ | Same as above (blackboard stores flags) |
| Escape room / hidden object | ⬜ | Planned (raycast picking + item pool) |

## 3. RPG (6)

| Category | Coverage | Notes |
|---|---|---|
| Action RPG | ◐ | Arena (skills/gear) |
| Turn-based RPG | ⬜ | `cards` framework extends here |
| Tactical RPG (SRPG) | ◐ | Tower-defense grid + turns |
| Roguelike / Roguelite | ⬜ | Planned `survivor` |
| Dungeon crawler | ◐ | **Ember Vault** |
| Idle RPG | ⬜ | Planned `idle` |

## 4. Strategy (7)

| Category | Coverage | Notes |
|---|---|---|
| Tower defense | ✅ | **Rune Siege** (3/4 view, 5 waves / 30 enemies, autoplay win) |
| RTS | ⬜ | Unit selection/grouping (later) |
| 4X turn strategy | ⬜ | Later |
| Turn-based tactics | ◐ | TD / card framework |
| Auto battler | ⬜ | Cards + auto combat |
| MOBA | ⬜ | Needs networking/pathfinding (later) |
| Card battle | ⬜ | Planned `cards` (HUD card UI + turn-based AI) |

## 5. Simulation (7)

| Category | Coverage | Notes |
|---|---|---|
| Racing | ⬜ | Planned `racer` |
| Flight / gliding | ◐ | Sky Flap variant |
| Farming / life sim | ⬜ | Planned (idle + economy) |
| City builder | ⬜ | Later |
| Tycoon / management | ⬜ | `idle` framework |
| Physics sandbox | ✅ | **Chain Reaction** (rigid bodies, friction, restitution, explosions) |
| Creative sandbox | ◐ | Gallery + Physics |

## 6. Puzzle (7)

| Category | Coverage | Notes |
|---|---|---|
| Breakout | ✅ | **Prism Breaker** (24 textured crate bricks) |
| Sokoban / sliding puzzle | ⬜ | Planned `sokoban` (grid move + push rules) |
| Match-3 | ⬜ | Planned (swap + cascades) |
| Maze | ⬜ | Planned (grid + pathfinding) |
| Puzzle platformer | ◐ | Garden + mechanism scripts |
| Sudoku / logic | ⬜ | HUD number grid feasible |
| Music rhythm | ⬜ | Planned `rhythm` |

## 7. Arcade & Casual (6)

| Category | Coverage | Notes |
|---|---|---|
| Flappy-style one-button | ✅ | **Sky Flap** (duck through 10 pipes) |
| Arcade collection / minigames | ◐ | Existing templates are a collection |
| Whack-a-mole / reaction | ◐ | `shooter` framework |
| Idle / clicker | ⬜ | Planned `idle` |
| Virtual pet | ⬜ | Planned (stats + feeding) |
| Party minigames | ◐ | Template rotation |

## 8. Sports (4)

| Category | Coverage | Notes |
|---|---|---|
| Ball sports | ⬜ | Planned `hoop` (arc shot + physics) |
| Racing | ⬜ | Same as `racer` |
| Extreme sports | ◐ | Runner variant |
| Esports / versus | ◐ | Arena versus framework |

## 9. Board & Card (4)

| Category | Coverage | Notes |
|---|---|---|
| Trading card battle | ⬜ | Planned `cards` |
| Deck-builder | ⬜ | Same framework |
| Board / chess-like | ⬜ | Grid + turn-based |
| Mahjong / playing cards | ⬜ | Later |

## 10. Showcase (2)

| Category | Coverage | Notes |
|---|---|---|
| Model / skeletal animation showcase | ✅ | **Model Showcase** (fox clip switching + CesiumMan + PBR helmet) |
| Anime character / virtual idol dance | ✅ | **Hoshino Stage** (45-part chibi + native dance controller) |
| AI-model asset showcase | ✅ | **Model Garden** (GLB/OBJ import + MCP loop) |

## 11. Education / Other (2)

| Category | Coverage | Notes |
|---|---|---|
| Education / trivia | ⬜ | HUD text + choices |
| Multiplayer online | ⬜ | Later (deterministic sim + rollback base) |

---

## Coverage summary (60 categories)

| Status | Count | Notes |
|---|---|---|
| ✅ demo exists | **10** | Platformer, endless runner, melee brawler, physics action, tower defense, breakout, flappy, skeletal showcase, anime dance, AI-model showcase |
| ◐ coverable by variant | **12** | Action-adventure, ARPG, SRPG, dungeon crawler, turn tactics, flight, creative sandbox, puzzle platformer, arcade collection, reaction, extreme sports, esports |
| ⬜ demo pending | **38** | Top priorities: **FPS gallery, rhythm, sokoban, card battle, racing, roguelite survivor, idle clicker, visual novel, maze, hoop shot** (10 new templates lift ✅ to ~20) |

## "Real models" coverage

| Game | Real model asset |
|---|---|
| Aether Garden | player = duck `duck.glb` |
| Neon Drift | player = robot `robot.glb` |
| Ember Vault | player = PBR helmet `damaged_helmet.glb` (15,452 tris) |
| Model Garden | robot, duck, textured box, pine `tree.obj+mtl` |
| Rune Siege | enemies = duck `duck.glb`; pines `tree.obj` |
| Prism Breaker | bricks = textured crate `box_textured.glb` |
| Sky Flap | player = duck `duck.glb` |
| Chain Reaction | player = duck `duck.glb` (physics wrecking ball) |
| Hoshino Stage | 45 procedural parts (anime character is procedural by design) |
| Model Showcase | skinned fox `Fox.glb`, `CesiumMan.glb`, `DamagedHelmet.glb`, robot, duck, trees |
| Iron Arena | skinned hero `CesiumMan.glb` + energy sword `sword.glb` (bone-attached to right hand) |

> `BrainStem.glb` and `RiggedFigure.glb` sit in `samples/` for you to import; any GLB from an AI modeling tool drops in with `aether import-model` (use `inspect-model` for clips and bone names).
