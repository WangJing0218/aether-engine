//! Project scaffolding: `aether new <dir>` writes a ready-to-play AI-native project.
#![allow(dead_code)]

use crate::templates_more::*;
use anyhow::{bail, Result};
use serde_json::{json, Value};
use std::path::Path;

pub fn create_project(dir: &Path, template: &str) -> Result<Vec<String>> {
    if dir.join("aether.project.json").exists() {
        bail!("{} already contains an Aether project", dir.display());
    }
    std::fs::create_dir_all(dir.join("scenes"))?;
    std::fs::create_dir_all(dir.join("behaviours"))?;
    let mut written = vec![];
    match template {
        "garden" | "demo" => {
            write(dir, "aether.project.json", &manifest("Aether Garden", "A tiny collect-a-thon: roll around a floating island at sunset and light up every orb."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&garden_scene())?, &mut written)?;
            write(dir, "behaviours/player.rhai", PLAYER, &mut written)?;
            write(dir, "behaviours/orb.rhai", ORB, &mut written)?;
            write(dir, "behaviours/goal.rhai", GOAL, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
                        write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
write(dir, "README.md", PROJECT_README, &mut written)?;
        }
        "runner" => {
            write(dir, "aether.project.json", &manifest("Neon Drift", "A night neon auto-runner: steer the glowing ball down the track, collect every energy orb and reach the gate."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&runner_scene())?, &mut written)?;
            write(dir, "behaviours/runner.rhai", RUNNER_SCRIPT, &mut written)?;
            write(dir, "behaviours/orb.rhai", ORB, &mut written)?;
            write(dir, "behaviours/goal.rhai", GOAL, &mut written)?;
                        write_bytes(dir, "assets/robot.glb", include_bytes!("../samples/robot.glb"), &mut written)?;
write(dir, "README.md", PROJECT_README, &mut written)?;
        }
        "dungeon" => {
            write(dir, "aether.project.json", &manifest("Ember Vault", "A dark torch-lit arena: hop the low walls, gather the ember crystals and open the portal."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&dungeon_scene())?, &mut written)?;
            write(dir, "behaviours/player.rhai", PLAYER, &mut written)?;
            write(dir, "behaviours/orb.rhai", ORB, &mut written)?;
            write(dir, "behaviours/goal.rhai", GOAL, &mut written)?;
            write(dir, "behaviours/flicker.rhai", FLICKER_SCRIPT, &mut written)?;
                        write_bytes(dir, "assets/damaged_helmet.glb", include_bytes!("../samples/DamagedHelmet.glb"), &mut written)?;
write(dir, "README.md", PROJECT_README, &mut written)?;
        }
        "gallery" => {
            write(dir, "aether.project.json", &manifest("Model Garden", "A daylight showcase where imported GLB/OBJ models (AI-generated assets) are first-class citizens."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&gallery_scene())?, &mut written)?;
            write(dir, "behaviours/player.rhai", PLAYER, &mut written)?;
            write(dir, "behaviours/orb.rhai", ORB, &mut written)?;
            write(dir, "behaviours/goal.rhai", GOAL, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
            write_bytes(dir, "assets/robot.glb", include_bytes!("../samples/robot.glb"), &mut written)?;
            write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
            write_bytes(dir, "assets/box_textured.glb", include_bytes!("../samples/BoxTextured.glb"), &mut written)?;
            write_bytes(dir, "assets/tree.obj", include_bytes!("../samples/tree.obj"), &mut written)?;
            write_bytes(dir, "assets/tree.mtl", include_bytes!("../samples/tree.mtl"), &mut written)?;
            write(dir, "README.md", GALLERY_README, &mut written)?;
        }
        "towerdefense" | "td" => {
            write(dir, "aether.project.json", &manifest("Rune Siege", "A 3/4-view tower defense: raise towers on glowing pads, survive 5 waves."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&td_scene())?, &mut written)?;
            write(dir, "behaviours/td_director.rhai", TD_DIRECTOR, &mut written)?;
            write(dir, "behaviours/td_enemy.rhai", TD_ENEMY, &mut written)?;
            write(dir, "behaviours/td_tower.rhai", TD_TOWER, &mut written)?;
            write(dir, "behaviours/td_player.rhai", TD_PLAYER, &mut written)?;
            write(dir, "behaviours/td_autoplay.rhai", TD_AUTOPLAY, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
            write_bytes(dir, "assets/tree.obj", include_bytes!("../samples/tree.obj"), &mut written)?;
            write_bytes(dir, "assets/tree.mtl", include_bytes!("../samples/tree.mtl"), &mut written)?;
                        write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
write(dir, "README.md", TD_README, &mut written)?;
        }
        "breakout" | "bricks" => {
            write(dir, "aether.project.json", &manifest("Prism Breaker", "A fixed front-view arcade brick breaker: bounce the ball, clear 24 bricks, keep 3 lives."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&breakout_scene())?, &mut written)?;
            write(dir, "behaviours/brk_paddle.rhai", BREAKOUT_PADDLE, &mut written)?;
            write(dir, "behaviours/brk_ball.rhai", BREAKOUT_BALL, &mut written)?;
            write(dir, "behaviours/brk_autoplay.rhai", BREAKOUT_AUTOPLAY, &mut written)?;
                        write_bytes(dir, "assets/box_textured.glb", include_bytes!("../samples/BoxTextured.glb"), &mut written)?;
write(dir, "README.md", BREAKOUT_README, &mut written)?;
        }
        "flappy" | "flap" => {
            write(dir, "aether.project.json", &manifest("Sky Flap", "A side-view one-button flyer: flap through 10 scrolling pipe gaps."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&flappy_scene())?, &mut written)?;
            write(dir, "behaviours/flap_director.rhai", FLAPPY_DIRECTOR, &mut written)?;
            write(dir, "behaviours/flap_bird.rhai", FLAPPY_BIRD, &mut written)?;
            write(dir, "behaviours/flap_pipe.rhai", FLAPPY_PIPE, &mut written)?;
            write(dir, "behaviours/flap_autoplay.rhai", FLAPPY_AUTOPLAY, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
                        write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
write(dir, "README.md", FLAPPY_README, &mut written)?;
        }
        "physics" | "sandbox" => {
            write(dir, "aether.project.json", &manifest("Chain Reaction", "A rigid-body sandbox: wrecking ball, crates, bouncy balls and shockwave landings."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&physics_scene())?, &mut written)?;
            write(dir, "behaviours/phy_player.rhai", PHYSICS_PLAYER, &mut written)?;
            write(dir, "behaviours/phy_crate.rhai", PHYSICS_CRATE, &mut written)?;
            write(dir, "behaviours/phy_bouncy.rhai", PHYSICS_BALL, &mut written)?;
            write(dir, "behaviours/orb.rhai", ORB, &mut written)?;
            write(dir, "behaviours/goal.rhai", GOAL, &mut written)?;
                        write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
write(dir, "README.md", PHYSICS_README, &mut written)?;
        }
        "anime" | "idol" => {
            write(dir, "aether.project.json", &manifest("Hoshino Stage", "A chibi anime idol built from procedural parts with a native Rust dance controller (idle, wave, spin, jump)."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&anime_scene())?, &mut written)?;
            write(dir, "behaviours/anime_dance.rhai", ANIME_DANCE_DOC, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
            write(dir, "README.md", ANIME_README, &mut written)?;
        }
        "showcase" | "models" => {
            write(dir, "aether.project.json", &manifest("Model Showcase", "Skinned glTF characters and PBR assets that move: fox clips, CesiumMan walk, DamagedHelmet turntable."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&showcase_scene())?, &mut written)?;
            write(dir, "behaviours/showcase.rhai", SHOWCASE_FOX, &mut written)?;
            write(dir, "behaviours/walker.rhai", SHOWCASE_WALKER, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
            write_bytes(dir, "assets/fox.glb", include_bytes!("../samples/Fox.glb"), &mut written)?;
            write_bytes(dir, "assets/cesium_man.glb", include_bytes!("../samples/CesiumMan.glb"), &mut written)?;
            write_bytes(dir, "assets/damaged_helmet.glb", include_bytes!("../samples/DamagedHelmet.glb"), &mut written)?;
            write_bytes(dir, "assets/robot.glb", include_bytes!("../samples/robot.glb"), &mut written)?;
            write_bytes(dir, "assets/duck.glb", include_bytes!("../samples/Duck.glb"), &mut written)?;
            write_bytes(dir, "assets/tree.obj", include_bytes!("../samples/tree.obj"), &mut written)?;
            write_bytes(dir, "assets/tree.mtl", include_bytes!("../samples/tree.mtl"), &mut written)?;
            write(dir, "README.md", SHOWCASE_README, &mut written)?;
        }
        "arena" | "ironarena" => {
            write(dir, "aether.project.json", &manifest("Iron Arena", "A sword-wielding skinned hero fights waves of shadow drones: bone attachment, slash VFX, knockback, camera shake."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&arena_scene())?, &mut written)?;
            write(dir, "behaviours/arena_hero.rhai", ARENA_HERO, &mut written)?;
            write(dir, "behaviours/arena_drone.rhai", ARENA_DRONE, &mut written)?;
            write(dir, "behaviours/arena_director.rhai", ARENA_DIRECTOR, &mut written)?;
            write(dir, "behaviours/arena_autoplay.rhai", ARENA_AUTOPLAY, &mut written)?;
            write(dir, "behaviours/float.rhai", FLOAT, &mut written)?;
            write_bytes(dir, "assets/hero.glb", include_bytes!("../samples/CesiumMan.glb"), &mut written)?;
            write_bytes(dir, "assets/sword.glb", include_bytes!("../samples/sword.glb"), &mut written)?;
            write(dir, "README.md", ARENA_README, &mut written)?;
        }
        "empty" => {
            write(dir, "aether.project.json", &manifest("New Aether Game", "An empty Aether project."), &mut written)?;
            write(dir, "scenes/main.scene.json", &serde_json::to_string_pretty(&empty_scene())?, &mut written)?;
            write(dir, "behaviours/spin.rhai", SPIN, &mut written)?;
            write(dir, "README.md", PROJECT_README, &mut written)?;
        }
        other => bail!("unknown template `{other}` (available: garden, empty)"),
    }
    Ok(written)
}

fn write(dir: &Path, rel: &str, content: &str, out: &mut Vec<String>) -> Result<()> {
    let p = dir.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&p, content)?;
    out.push(rel.to_string());
    Ok(())
}

fn write_bytes(dir: &Path, rel: &str, bytes: &[u8], out: &mut Vec<String>) -> Result<()> {
    let p = dir.join(rel);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&p, bytes)?;
    out.push(format!("{rel} ({} bytes)", bytes.len()));
    Ok(())
}

fn manifest(name: &str, desc: &str) -> String {
    serde_json::to_string_pretty(&json!({
        "name": name,
        "engine": format!("aether {}", crate::project::ENGINE_VERSION),
        "mainScene": "scenes/main.scene.json",
        "tickRate": 60,
        "resolution": [1600, 900],
        "description": desc
    }))
    .unwrap()
}

fn mesh(shape: &str, mat: Value) -> Value {
    json!({ "type": "mesh", "shape": shape, "material": mat })
}

fn ent(id: &str, tags: &[&str], pos: [f32; 3], rot: [f32; 3], scale: [f32; 3], components: Vec<Value>) -> Value {
    json!({
        "id": id,
        "tags": tags,
        "transform": { "position": pos, "rotation": rot, "scale": scale },
        "components": components
    })
}

fn empty_scene() -> Value {
    json!({
        "meta": {
            "environment": {},
            "render": {}
        },
        "entities": [
            ent("sun-rig", &[], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
                json!({ "type": "camera", "kind": "orbit", "target": "cube", "distance": 9.0, "yaw": 0.6, "pitch": 0.45, "fov": 55.0, "sway": 0.1 })
            ]),
            ent("ground", &["ground"], [0.0, -0.5, 0.0], [0.0, 0.0, 0.0], [14.0, 1.0, 14.0], vec![
                mesh("box", json!({ "color": [0.20, 0.42, 0.30], "roughness": 0.85, "pattern": "checker", "patternColor": [0.17, 0.36, 0.26], "patternScale": 7.0 })),
                json!({ "type": "collider", "shape": "box" }),
                json!({ "type": "rigidbody", "kind": "static" })
            ]),
            ent("cube", &["player"], [0.0, 1.2, 0.0], [0.0, 0.6, 0.0], [1.4, 1.4, 1.4], vec![
                mesh("box", json!({ "color": [0.95, 0.55, 0.25], "roughness": 0.35, "metallic": 0.15 })),
                json!({ "type": "script", "module": "spin", "props": { "speed": 0.8 } })
            ])
        ]
    })
}

fn garden_scene() -> Value {
    let mut ents: Vec<Value> = vec![];

    // ---------------- environment / camera ----------------
    ents.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "player",
        "distance": 13.6, "yaw": 0.16, "pitch": 0.205, "fov": 56.0, "sway": 0.09, "smoothing": 4.5
    })]));

    // ---------------- sea ----------------
    ents.push(ent("sea", &["sea"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [700.0, 1.0, 700.0], vec![
        mesh("plane", json!({ "color": [0.020, 0.075, 0.105], "roughness": 0.12, "metallic": 0.0, "water": true })),
    ]));

    // ---------------- island ----------------
    ents.push(ent("island-base", &["ground", "static"], [0.0, 1.0, 0.0], [0.0, 0.0, 0.0], [16.0, 2.0, 14.0], vec![
        mesh("box", json!({ "color": [0.225, 0.185, 0.18], "roughness": 0.92, "pattern": "bricks", "patternColor": [0.105, 0.088, 0.095], "patternScale": 1.8 })),
        json!({ "type": "collider", "shape": "box" }),
        json!({ "type": "rigidbody", "kind": "static" })
    ]));
    ents.push(ent("island-grass", &["ground", "static"], [0.0, 2.1, 0.0], [0.0, 0.0, 0.0], [15.6, 0.2, 13.6], vec![
        mesh("box", json!({ "color": [0.085, 0.245, 0.125], "roughness": 0.88, "pattern": "checker", "patternColor": [0.060, 0.195, 0.100], "patternScale": 11.0 })),
        json!({ "type": "collider", "shape": "box" }),
        json!({ "type": "rigidbody", "kind": "static" })
    ]));
    // a sandy rim / lower terrace for depth
    ents.push(ent("island-rim", &["static"], [0.0, 0.72, 0.0], [0.0, 0.0, 0.0], [19.0, 1.44, 17.0], vec![
        mesh("box", json!({ "color": [0.17, 0.14, 0.14], "roughness": 0.95, "pattern": "bricks", "patternColor": [0.085, 0.072, 0.078], "patternScale": 1.5 })),
    ]));

    // ---------------- pillars ----------------
    for (i, (x, z)) in [(-6.6f32, 4.6f32), (6.6, 4.6), (-6.6, -4.6), (6.6, -4.6)].iter().enumerate() {
        ents.push(ent(&format!("pillar-{i}"), &["static"], [*x, 3.5, *z], [0.0, 0.0, 0.0], [1.1, 2.6, 1.1], vec![
            mesh("cylinder", json!({ "color": [0.40, 0.355, 0.32], "roughness": 0.82 })),
            json!({ "type": "collider", "shape": "box", "size": [1.0, 1.0, 1.0] }),
            json!({ "type": "rigidbody", "kind": "static" })
        ]));
        ents.push(ent(&format!("pillar-cap-{i}"), &[], [*x, 4.95, *z], [0.0, 0.0, 0.0], [1.5, 0.3, 1.5], vec![
            mesh("box", json!({ "color": [0.47, 0.41, 0.36], "roughness": 0.8 })),
        ]));
        ents.push(ent(&format!("pillar-lamp-{i}"), &[], [*x, 5.55, *z], [0.0, 0.0, 0.0], [0.55, 0.55, 0.55], vec![
            mesh("sphere", json!({ "color": [1.0, 0.70, 0.34], "roughness": 0.3, "emissive": [1.0, 0.50, 0.15], "emissiveIntensity": 1.5 })),
        ]));
    }

    // ---------------- stepping stones (staircase) ----------------
    let stones: [(f32, f32, f32, f32); 5] = [
        (5.9, 2.86, -0.9, 2.9),   // top 3.11
        (7.3, 3.80, -3.4, 2.7),   // top 4.05
        (5.4, 4.70, -5.6, 2.5),   // top 4.95
        (2.7, 5.55, -5.0, 2.4),   // top 5.80
        (0.0, 4.55, -6.3, 2.4),   // top 4.80
    ];
    for (i, (x, y, z, w)) in stones.iter().enumerate() {
        ents.push(ent(&format!("stone-{i}"), &["static", "stone"], [*x, *y, *z], [0.0, 0.0, 0.0], [*w, 0.5, *w], vec![
            mesh("box", json!({ "color": [0.33, 0.28, 0.27], "roughness": 0.85, "pattern": "checker", "patternColor": [0.24, 0.20, 0.20], "patternScale": 3.0 })),
            json!({ "type": "collider", "shape": "box" }),
            json!({ "type": "rigidbody", "kind": "static" })
        ]));
        ents.push(ent(&format!("stone-top-{i}"), &[], [*x, y + 0.25 + 0.04, *z], [0.0, 0.0, 0.0], [*w * 0.86, 0.08, *w * 0.86], vec![
            mesh("box", json!({ "color": [0.095, 0.26, 0.135], "roughness": 0.9, "pattern": "checker", "patternColor": [0.070, 0.205, 0.105], "patternScale": 3.0 })),
        ]));
    }

    // ---------------- orbs ----------------
    let orbs: [(f32, f32, f32, bool); 8] = [
        (3.6, 3.05, 1.8, true),
        (-4.4, 3.05, 2.0, false),
        (-3.2, 3.05, -2.6, true),
        (5.9, 4.05, -0.9, false),
        (7.3, 4.95, -3.4, true),
        (5.4, 5.85, -5.6, false),
        (2.7, 6.70, -5.0, true),
        (0.0, 5.70, -6.3, false),
    ];
    for (i, (x, y, z, lit)) in orbs.iter().enumerate() {
        let mut comps = vec![
            mesh("sphere", json!({
                "color": [1.0, 0.78, 0.36], "roughness": 0.22, "metallic": 0.0,
                "emissive": [1.0, 0.52, 0.12], "emissiveIntensity": 1.7
            })),
            json!({ "type": "script", "module": "orb", "props": { "bob": 0.16, "speed": 2.1, "spin": 1.1, "pickup": 1.3 } }),
        ];
        if *lit {
            comps.push(json!({ "type": "light", "color": [1.0, 0.68, 0.32], "intensity": 2.4, "range": 8.5 }));
        }
        ents.push(ent(&format!("orb-{i}"), &["orb"], [*x, *y, *z], [0.0, 0.0, 0.0], [0.62, 0.62, 0.62], comps));
    }

    // ---------------- goal gate ----------------
    ents.push(ent("goal", &["goal"], [0.0, 4.35, -1.4], [1.5708, 0.0, 0.0], [3.1, 3.1, 3.1], vec![
        mesh("torus", json!({
            "color": [0.80, 0.50, 0.20], "roughness": 0.3, "metallic": 0.4,
            "emissive": [0.90, 0.34, 0.07], "emissiveIntensity": 1.5
        })),
        json!({ "type": "script", "module": "goal", "props": { "radius": 1.9, "spin": 0.35 } }),
    ]));
    // pedestal under the gate
    ents.push(ent("goal-pedestal", &["static"], [0.0, 2.35, -1.4], [0.0, 0.0, 0.0], [2.6, 0.3, 2.6], vec![
        mesh("box", json!({ "color": [0.42, 0.38, 0.35], "roughness": 0.8, "pattern": "checker", "patternColor": [0.30, 0.27, 0.26], "patternScale": 4.0 })),
        json!({ "type": "collider", "shape": "box" }),
        json!({ "type": "rigidbody", "kind": "static" })
    ]));

    // ---------------- floating crystals (decor) ----------------
    let crystals: [(&str, [f32; 3], [f32; 3], [f32; 3], f32, bool); 5] = [
        ("crystal-a", [-7.6, 5.6, 2.4], [0.9, 1.7, 0.9], [1.0, 0.28, 0.55], 1.25, true),
        ("crystal-b", [7.9, 6.4, 3.2], [0.8, 1.5, 0.8], [0.22, 0.62, 1.0], 1.15, false),
        ("crystal-c", [-4.8, 7.6, -7.8], [0.8, 1.6, 0.8], [0.55, 0.36, 1.0], 1.05, false),
        ("crystal-d", [8.8, 5.0, -6.4], [0.7, 1.3, 0.7], [0.22, 0.62, 1.0], 1.0, false),
        ("crystal-e", [-8.6, 4.4, -5.2], [0.75, 1.4, 0.75], [1.0, 0.28, 0.55], 1.1, true),
    ];
    for (id, pos, scale, em, inten, lit) in crystals {
        let mut comps = vec![
            mesh("octa", json!({
                "color": em, "roughness": 0.2, "metallic": 0.1, "castShadow": false,
                "emissive": em, "emissiveIntensity": inten
            })),
            json!({ "type": "script", "module": "float", "props": { "amp": 0.3, "speed": 0.9, "spin": 0.45 } }),
        ];
        if lit {
            comps.push(json!({ "type": "light", "color": em, "intensity": 1.6, "range": 9.0 }));
        }
        ents.push(ent(id, &["decor"], pos, [0.0, 0.0, 0.0], scale, comps));
    }

    // ---------------- distant mountains ----------------
    let mountains: [(&str, &str, [f32; 3], [f32; 3], [f32; 3], [f32; 3]); 7] = [
        ("peak-0", "pyramid", [-110.0, 8.0, -230.0], [0.0, 0.4, 0.0], [150.0, 62.0, 110.0], [0.085, 0.070, 0.12]),
        ("peak-1", "pyramid", [55.0, 4.0, -250.0], [0.0, 0.0, 0.0], [170.0, 52.0, 120.0], [0.075, 0.062, 0.11]),
        ("peak-2", "pyramid", [185.0, 2.0, -300.0], [0.0, 0.9, 0.0], [200.0, 48.0, 150.0], [0.070, 0.058, 0.10]),
        ("peak-3", "pyramid", [-230.0, 6.0, -310.0], [0.0, 0.2, 0.0], [190.0, 56.0, 140.0], [0.080, 0.066, 0.115]),
        ("islet-0", "sphere", [-48.0, -2.0, -80.0], [0.0, 0.3, 0.0], [38.0, 9.0, 30.0], [0.085, 0.070, 0.085]),
        ("islet-1", "sphere", [62.0, -1.5, -98.0], [0.0, 0.0, 0.0], [46.0, 10.0, 34.0], [0.080, 0.065, 0.080]),
        ("islet-2", "sphere", [-108.0, -1.0, -152.0], [0.0, 0.5, 0.0], [64.0, 14.0, 48.0], [0.085, 0.070, 0.095]),
    ];
    for (id, shape, pos, rot, scale, col) in mountains {
        ents.push(ent(id, &["decor"], pos, rot, scale, vec![
            mesh(shape, json!({ "color": col, "roughness": 1.0, "castShadow": false })),
        ]));
    }

    // ---------------- player ----------------
    ents.push(ent("player", &["player"], [0.0, 2.68, 3.6], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "player", "props": { "speed": 6.4, "jump": 9.4, "accel": 16.0 } }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.014, 0.032, 0.15],
                    "horizon": [0.66, 0.215, 0.070],
                    "bottom": [0.014, 0.020, 0.050],
                    "sunDir": [-0.46, 0.275, -0.85],
                    "sunColor": [1.0, 0.40, 0.13],
                    "sunSize": 0.034,
                    "glow": 1.0,
                    "stars": 0.85
                },
                "ambient": {
                    "sky": [0.22, 0.30, 0.55],
                    "ground": [0.22, 0.14, 0.10],
                    "intensity": 0.55
                },
                "fog": {
                    "color": [0.36, 0.20, 0.16],
                    "density": 0.0024
                },
                "sun": {
                    "color": [1.0, 0.60, 0.34],
                    "intensity": 3.4,
                    "fromSky": true
                }
            },
            "render": { "exposure": 0.90, "bloom": 0.30, "vignette": 0.45, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": ents
    })
}

const SPIN: &str = r#"// Spin forever around Y.
fn tick(ctx) {
    ctx.set_rot(0.0, ctx.time() * ctx.prop_num("speed", 0.8), 0.0);
}
"#;

const PLAYER: &str = r#"// Player controller: camera-relative-free world axes (W = -Z, D = +X).
// The engine handles gravity, collisions and the rolling-ball rotation.
fn start(ctx) {
    ctx.st_set("spawn_x", ctx.pos_x());
    ctx.st_set("spawn_y", ctx.pos_y());
    ctx.st_set("spawn_z", ctx.pos_z());
}

fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.2);
    let jump_v = ctx.prop_num("jump", 9.2);
    let accel = ctx.prop_num("accel", 15.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    let target_vx = ix * speed;
    let target_vz = iz * speed;
    ctx.set_vel_x(ctx.vel_x() + (target_vx - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (target_vz - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(jump_v);
        ctx.emit("jump");
    }

    // squash & stretch so jumps read clearly
    let base = ctx.prop_num("scale", 0.9);
    if ctx.grounded() {
        ctx.set_scale(base, base, base);
    } else if ctx.vel_y() > 0.0 {
        ctx.set_scale(base * 0.93, base * 1.07, base * 0.93);
    } else {
        ctx.set_scale(base * 1.05, base * 0.95, base * 1.05);
    }
}
"#;

const ORB: &str = r#"// Glowing collectible: bobs, spins, and disappears when the player rolls close.
fn start(ctx) {
    ctx.st_set("bx", ctx.pos_x());
    ctx.st_set("by", ctx.pos_y());
    ctx.st_set("bz", ctx.pos_z());
}

fn tick(ctx) {
    let t = ctx.time();
    let bx = ctx.st_num("bx", 0.0);
    let by = ctx.st_num("by", 0.0);
    let bz = ctx.st_num("bz", 0.0);
    let ph = bx * 0.7 + bz * 0.3;
    let bob = ctx.prop_num("bob", 0.15);
    let sp = ctx.prop_num("speed", 2.0);
    ctx.set_pos(bx, by + (t * sp + ph).sin() * bob, bz);
    ctx.set_rot(0.0, t * ctx.prop_num("spin", 1.2) + ph, 0.0);

    if ctx.dist_to("player") < ctx.prop_num("pickup", 1.25) {
        ctx.burst_self(14, 3.2, 1.0, 0.80, 0.38);
        ctx.set_active(ctx.self_id(), false);
        ctx.emit("orb");
    }
}
"#;

const GOAL: &str = r#"// The gate wakes up when every orb is collected; touch it to win.
fn tick(ctx) {
    let t = ctx.time();
    let spin = ctx.prop_num("spin", 0.35);
    let radius = ctx.prop_num("radius", 1.9);
    let base = ctx.prop_num("scale", 3.1);
    let tilt = ctx.prop_num("tilt", 1.5708);
    let remaining = ctx.count_active("orb");

    if remaining > 0 {
        ctx.set_rot(tilt, t * spin, 0.0);
        return;
    }

    if ctx.st_num("unlocked", 0.0) < 0.5 {
        ctx.st_set("unlocked", 1.0);
        ctx.set_emissive(0.10, 0.68, 0.95);
        ctx.emit("gate-open");
        ctx.burst_self(24, 4.5, 0.30, 0.80, 1.0);
    }
    let pulse = 1.0 + 0.07 * (t * 3.2).sin();
    ctx.set_scale(base * pulse, base * pulse, base * pulse);
    ctx.set_rot(tilt, t * 1.1, 0.0);

    if ctx.dist_to("player") < radius {
        ctx.set_emissive(0.30, 1.0, 0.62);
        ctx.emit("win");
        ctx.burst_self(36, 6.0, 0.40, 1.0, 0.70);
    }
}
"#;

const FLOAT: &str = r#"// Decorative levitation: bob up and down and turn slowly.
fn start(ctx) {
    ctx.st_set("bx", ctx.pos_x());
    ctx.st_set("by", ctx.pos_y());
    ctx.st_set("bz", ctx.pos_z());
}

fn tick(ctx) {
    let t = ctx.time();
    let bx = ctx.st_num("bx", 0.0);
    let by = ctx.st_num("by", 0.0);
    let bz = ctx.st_num("bz", 0.0);
    let ph = bx * 0.5 + bz * 0.4;
    let amp = ctx.prop_num("amp", 0.25);
    let sp = ctx.prop_num("speed", 0.8);
    ctx.set_pos(bx, by + (t * sp + ph).sin() * amp, bz);
    ctx.set_rot(0.0, t * ctx.prop_num("spin", 0.5) + ph, 0.0);
}
"#;

const PROJECT_README: &str = r#"# Aether project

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
"#;

const GALLERY_README: &str = r#"# Model Garden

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
"#;

const ANIME_DANCE_DOC: &str = r#"// anime_dance is a BUILT-IN native Rust behaviour (see src/native.rs, fn anime_tick).
// The engine runs it directly on the simulation state; this file exists as documentation and
// so the scene validates. Rename the module (e.g. to `my_dance`) to run a custom Rhai version.
//
// Loop (8 s): 0.0-2.0 idle sway | 2.0-3.3 wave | 3.3-4.6 360 spin | 4.6-5.9 jump | 5.9-8.0 sway
// Always on: blink every 1.7 s, twin-tail pendulum lag, skirt flare, beat sparkles.
fn tick(ctx) {
}
"#;
