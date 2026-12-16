# Sky Flap (flappy)

Side-view one-button flyer built with Aether Engine.

- Press Space (or any jump action) to flap. Fly through 10 pipe gaps to win.
- 5 pooled pipe pairs scroll left and wrap around; each wrap rolls a new deterministic gap
  (`ctx.rand()` draws from the simulation PRNG, so runs are reproducible).
- `behaviours/flap_bird.rhai` handles gravity, flapping, pipe collision and scoring through the
  shared blackboard (`gap:<k>`, `scored:<k>`, `score`).
- `behaviours/flap_autoplay.rhai` lets `aether bot .` / MCP `critic_play` play the game automatically.

```
aether validate .
aether bot .
aether run .
```
