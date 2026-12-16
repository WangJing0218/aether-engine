# Rune Siege (tower defense)

Classic 3/4 top-down tower defense built with Aether Engine.

- Walk the hero with WASD / arrows, press **Space** on a glowing pad to raise a tower (costs 20 gold).
- Survive 5 waves (30 enemies). Kills give 10 gold; each leaked enemy costs one life (10 lives).
- `behaviours/director.rhai` runs the waves through the shared blackboard (`ctx.gset/gnum/gadd`).
- `behaviours/enemy.rhai` walks pooled enemies along the waypoints; `behaviours/tower.rhai` auto-fires.
- `behaviours/autoplay.rhai` is a built-in bot: `aether bot .` or MCP `critic_play` uses it to verify the game.

```
aether validate .
aether bot .
aether shot . --out shot.png --ticks 0
aether run .
```
