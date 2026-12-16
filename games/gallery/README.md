# Model Garden

This project shows how imported 3D models (GLB / OBJ) become normal scene entities:

- `assets/robot.glb` — multi-material GLB character (body / dark / emissive eyes, antenna, chest)
- `assets/duck.glb` — textured Khronos glTF sample (512x512 base colour texture)
- `assets/box_textured.glb` — textured cube (256x256)
- `assets/tree.obj` + `tree.mtl` — OBJ with materials (bark + leaf)

Entities reference them with a mesh shape of the form `model:assets/<file>`:

```json
{ "type": "mesh", "shape": "model:assets/robot.glb", "material": { "color": [1, 1, 1] } }
```

Bring your own AI-generated model (Tripo / Meshy / Hyper3D / Blender export):

```
aether inspect-model path/to/model.glb
aether import-model . path/to/model.glb --name hero --id hero --scale 1.5 --collider static
```
