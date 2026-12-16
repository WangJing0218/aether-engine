# Model Showcase (assets that move)

A Unity/Godot-style demo scene built with Aether Engine: real glTF assets, skinned animation and PBR textures.

- `assets/fox.glb` — skinned fox with 3 clips (Survey / Run / Walk); `behaviours/showcase.rhai` drives its
  circular path and switches clips with `ctx.play_anim("Run")` / `ctx.anim_speed(1.15)`.
- `assets/cesium_man.glb` — skinned walking character (`behaviours/walker.rhai`).
- `assets/damaged_helmet.glb` — PBR helmet on a turntable (baseColor texture, metallic/roughness).
- `assets/robot.glb`, `assets/duck.glb`, `assets/tree.obj` — extra models.

Skeletal animation: glTF skins (joints / weights / inverse bind matrices) + animation channels
(translation / rotation / scale, linear interpolation) are evaluated every tick and skinned on the GPU
(up to 64 bones per palette). Animations are deterministic: the clip clock lives in the simulation state.

```
aether validate .
aether shot . --out frame.png --ticks 120
aether shot . --out seq.png --seq 30,120,240,330 --width 1280 --height 720
aether run .
```
