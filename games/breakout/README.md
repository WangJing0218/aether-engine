# Prism Breaker (breakout)

Fixed front-view arcade brick breaker built with Aether Engine.

- Move the paddle with A / D or the arrow keys; keep the ball in play and clear all 24 bricks.
- 3 lives. The ball speeds up slightly with every paddle hit.
- `behaviours/brk_ball.rhai` owns the whole ball simulation (walls, paddle, bricks) and drives the shared
  blackboard (`bricks_left`, `lives`, `score`).
- `behaviours/brk_autoplay.rhai` lets `aether bot .` / MCP `critic_play` play the game automatically.

```
aether validate .
aether bot .
aether run .
```
