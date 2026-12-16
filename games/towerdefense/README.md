# Rune Siege (tower defense)

Classic 3/4 top-down tower defense built with Aether Engine.

- Walk the hero with WASD / arrows, press **Space** on a glowing pad to raise a tower (costs 20 gold).
- Survive 5 waves (30 enemies). Kills give 10 gold; each leaked enemy costs one life (10 lives).
- `behaviours/td_director.rhai` runs the waves through the shared blackboard (`ctx.gset/gnum/gadd`).
- `behaviours/td_enemy.rhai` walks pooled enemies along the waypoints; `behaviours/td_tower.rhai` auto-fires.
- `behaviours/td_autoplay.rhai` is a built-in bot: `aether bot .` or MCP `critic_play` uses it to verify the game.
- Built-in modules run as native Rust code (`src/native.rs`); rename a module to run it through Rhai instead.

```
aether validate .
aether bot .
aether shot . --out shot.png --ticks 0
aether run .
```
