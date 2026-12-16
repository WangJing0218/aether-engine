# Chain Reaction (physics sandbox)

A rigid-body playground built with Aether Engine.

- Roll the wrecking ball with WASD / arrows, jump with Space.
- Every **hard landing** fires a shockwave (`ctx.explode`) that blasts crates and balls away
  and spawns a shockwave ring, sparks and a screen flash.
- 6 crates (dynamic boxes: friction 0.55, damping 0.35, restitution 0.05), 3 bouncy balls
  (restitution 0.86), 4 static sphere bumpers, 6 orbs and a goal ring.
- `behaviours/phy_player.rhai`, `phy_crate.rhai` and `phy_bouncy.rhai` read the contact stream from
  the physics step via `ctx.hit_speed()` and spawn VFX with `ctx.burst / ctx.ring / ctx.flash / ctx.trail`.

```
aether validate .
aether bot .
aether shot . --out shot.png --ticks 0
aether run .
```
