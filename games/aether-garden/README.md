# Aether project

- `aether.project.json` — manifest (main scene, tick rate, resolution)
- `scenes/*.scene.json` — entities (transform + components), `meta` holds environment/render settings
- `behaviours/*.rhai` — deterministic game logic (`fn tick(ctx)`, optional `fn start(ctx)`)

Useful commands (run from the project folder):

```
aether validate .
aether shot . --out shot.png --ticks 0
aether bot . --max-ticks 3000
aether run .
aether mcp .
```
