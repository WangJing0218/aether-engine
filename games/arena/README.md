# Iron Arena (sword hero action)

A small action game built with Aether Engine: a skinned hero with a sword attached to the right-hand
bone fights waves of shadow drones.

- WASD / arrows: move (the hero smoothly turns to face travel, walk cycle speeds up)
- Space: jump
- J / K / E: slash — smoothstep sword arc + glowing trail + shockwave ring + sparks; drones inside the
  forward radius lose 1 HP and get knocked back with a hit flash; drones deal contact damage (0.95 s
  invulnerability + knockback + camera shake).
- Two waves of three drones; defeat all six to win (HP 0 = lose). HUD shows HP / SCORE / ENEMIES.

Implementation notes:
- `assets/hero.glb` = skinned character (CesiumMan); `assets/sword.glb` = generated sword (steel blade,
  gold guard, energy glow).
- The sword entity uses `"attachTo": "hero", "attachBone": "Skeleton_arm_joint_R__3_"` — the engine
  multiplies `parentModel * boneWorld * localTransform` every frame, so the sword follows the hand bone.
- `arena_hero.rhai` drives movement, facing, sword swing (via `ctx.set_rot_of("sword", ...)`), hit
  detection (`ctx.in_radius`), damage, knockback and camera shake (`ctx.shake`).
- `arena_drone.rhai` handles chase AI, knockback decay, hit flash and death VFX.
- `arena_director.rhai` runs waves, HUD and win/lose; `arena_autoplay.rhai` lets `aether bot` play.

```
aether validate .
aether bot .
aether shot . --out frame.png --ticks 90
aether run .
```
