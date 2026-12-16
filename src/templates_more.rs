//! Additional game templates: runner (night neon), dungeon (dark arena), gallery (imported models).
#![allow(dead_code)]

use serde_json::{json, Value};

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
fn collider_box() -> Value {
    json!({ "type": "collider", "shape": "box" })
}
fn rb(kind: &str) -> Value {
    json!({ "type": "rigidbody", "kind": kind })
}
fn orb_entity(id: &str, pos: [f32; 3], emissive: [f32; 3], light: Option<[f32; 3]>, props: Value) -> Value {
    let mut comps = vec![
        mesh("sphere", json!({ "color": emissive, "roughness": 0.22, "emissive": emissive, "emissiveIntensity": 1.7 })),
        json!({ "type": "script", "module": "orb", "props": props }),
    ];
    if let Some(lc) = light {
        comps.push(json!({ "type": "light", "color": lc, "intensity": 2.2, "range": 9.0 }));
    }
    ent(id, &["orb"], pos, [0.0, 0.0, 0.0], [0.62, 0.62, 0.62], comps)
}
fn goal_entity(pos: [f32; 3], scale: f32, tilt: f32, color: [f32; 3], emissive: [f32; 3], props: Value) -> Value {
    ent(
        "goal",
        &["goal"],
        pos,
        [tilt, 0.0, 0.0],
        [scale, scale, scale],
        vec![
            mesh("torus", json!({ "color": color, "roughness": 0.3, "metallic": 0.4, "emissive": emissive, "emissiveIntensity": 1.7 })),
            json!({ "type": "script", "module": "goal", "props": props }),
        ],
    )
}

// ===========================================================================
// RUNNER — "Neon Drift": auto-running night track, steer left/right, collect orbs
// ===========================================================================

pub fn runner_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "player",
        "distance": 10.0, "yaw": 0.0, "pitch": 0.21, "fov": 62.0, "sway": 0.0, "smoothing": 7.0
    })]));

    // track floor
    e.push(ent("track", &["ground", "static"], [0.0, -0.5, -80.0], [0.0, 0.0, 0.0], [10.4, 1.0, 190.0], vec![
        mesh("box", json!({ "color": [0.030, 0.034, 0.080], "roughness": 0.55, "metallic": 0.1, "pattern": "checker", "patternColor": [0.055, 0.060, 0.125], "patternScale": 76.0 })),
        collider_box(),
        rb("static"),
    ]));
    // glowing edge rails
    e.push(ent("rail-left", &[], [-5.25, 0.08, -80.0], [0.0, 0.0, 0.0], [0.2, 0.14, 190.0], vec![
        mesh("box", json!({ "color": [0.2, 0.9, 1.0], "roughness": 0.3, "emissive": [0.08, 0.75, 1.0], "emissiveIntensity": 3.4 })),
    ]));
    e.push(ent("rail-right", &[], [5.25, 0.08, -80.0], [0.0, 0.0, 0.0], [0.2, 0.14, 190.0], vec![
        mesh("box", json!({ "color": [1.0, 0.3, 0.8], "roughness": 0.3, "emissive": [1.0, 0.16, 0.72], "emissiveIntensity": 3.4 })),
    ]));
    // dashed lane dividers
    for (li, lx) in [-1.75f32, 1.75f32].iter().enumerate() {
        for k in 0..26 {
            let z = 4.0 - k as f32 * 6.5;
            e.push(ent(&format!("dash-{li}-{k}"), &[], [*lx, 0.015, z], [0.0, 0.0, 0.0], [0.07, 0.02, 1.7], vec![
                mesh("box", json!({ "color": [0.3, 0.4, 1.0], "roughness": 0.4, "emissive": [0.15, 0.25, 0.9], "emissiveIntensity": 1.2 })),
            ]));
        }
    }
    // neon arches across the track
    for k in 0..7 {
        let z = -6.0 - k as f32 * 24.0;
        let col = if k % 2 == 0 { [0.10, 0.80, 1.0] } else { [1.0, 0.20, 0.78] };
        e.push(ent(&format!("arch-l-{k}"), &[], [-5.6, 2.6, z], [0.0, 0.0, 0.0], [0.26, 5.2, 0.26], vec![
            mesh("box", json!({ "color": col, "roughness": 0.3, "emissive": col, "emissiveIntensity": 2.6 })),
        ]));
        e.push(ent(&format!("arch-r-{k}"), &[], [5.6, 2.6, z], [0.0, 0.0, 0.0], [0.26, 5.2, 0.26], vec![
            mesh("box", json!({ "color": col, "roughness": 0.3, "emissive": col, "emissiveIntensity": 2.6 })),
        ]));
        e.push(ent(&format!("arch-t-{k}"), &[], [0.0, 5.15, z], [0.0, 0.0, 0.0], [11.46, 0.26, 0.26], vec![
            mesh("box", json!({ "color": col, "roughness": 0.3, "emissive": col, "emissiveIntensity": 2.6 })),
        ]));
    }
    // skyline: dark towers with a few lit windows on the sides
    let towers: [(f32, f32, f32, f32, f32, f32); 14] = [
        (-11.5, 6.0, -10.0, 4.0, 12.0, 4.0), (12.0, 8.0, -18.0, 4.5, 16.0, 5.0),
        (-13.0, 5.0, -32.0, 4.0, 10.0, 6.0), (11.0, 10.0, -44.0, 4.0, 20.0, 4.0),
        (-12.0, 7.0, -58.0, 5.0, 14.0, 5.0), (13.0, 6.0, -70.0, 4.0, 12.0, 6.0),
        (-11.0, 9.0, -86.0, 4.0, 18.0, 4.0), (12.0, 5.0, -100.0, 4.0, 10.0, 5.0),
        (-13.0, 8.0, -114.0, 4.0, 16.0, 5.0), (11.5, 7.0, -128.0, 4.5, 14.0, 4.0),
        (-12.0, 6.0, -142.0, 4.0, 12.0, 5.0), (12.5, 9.0, -156.0, 4.0, 18.0, 5.0),
        (-11.0, 5.0, -170.0, 4.0, 10.0, 4.0), (11.0, 6.0, -184.0, 4.0, 12.0, 4.0),
    ];
    for (k, (x, y, z, sx, sy, sz)) in towers.iter().enumerate() {
        e.push(ent(&format!("tower-{k}"), &["decor"], [*x, *y, *z], [0.0, 0.0, 0.0], [*sx, *sy, *sz], vec![
            mesh("box", json!({ "color": [0.035, 0.040, 0.075], "roughness": 0.7, "metallic": 0.2, "pattern": "stripes", "patternColor": [0.10, 0.13, 0.26], "patternScale": 6.0 })),
        ]));
    }

    // energy orbs along the track
    let orbs: [(f32, f32, bool); 8] = [
        (0.0, -14.0, true), (-3.1, -30.0, false), (3.1, -46.0, true), (0.0, -62.0, false),
        (-3.1, -78.0, true), (3.1, -94.0, false), (0.0, -110.0, true), (3.1, -128.0, false),
    ];
    for (k, (x, z, lit)) in orbs.iter().enumerate() {
        e.push(orb_entity(&format!("orb-{k}"), [*x, 1.15, *z], [1.0, 0.72, 0.25], if *lit { Some([1.0, 0.65, 0.25]) } else { None },
            json!({ "bob": 0.14, "speed": 2.4, "spin": 1.6, "pickup": 1.35 })));
    }

    // goal gate at the end of the track
    e.push(goal_entity([0.0, 2.3, -148.0], 3.4, 1.5708, [1.0, 0.4, 0.8], [0.95, 0.22, 0.75],
        json!({ "radius": 2.6, "spin": 0.6, "scale": 3.4, "tilt": 1.5708 })));

    // player
    e.push(ent("player", &["player"], [0.0, 0.47, 2.0], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("model:assets/robot.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "runner", "props": { "runSpeed": 9.5, "steerSpeed": 8.5, "jump": 8.6, "accel": 13.0 } }),
        json!({ "type": "light", "color": [1.0, 0.55, 0.25], "intensity": 1.6, "range": 7.0 }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.008, 0.008, 0.035],
                    "horizon": [0.050, 0.020, 0.105],
                    "bottom": [0.008, 0.008, 0.028],
                    "sunDir": [0.28, 0.52, -0.80],
                    "sunColor": [0.55, 0.66, 1.0],
                    "sunSize": 0.030,
                    "glow": 0.32,
                    "stars": 1.0
                },
                "ambient": { "sky": [0.09, 0.11, 0.27], "ground": [0.055, 0.04, 0.10], "intensity": 0.44 },
                "fog": { "color": [0.032, 0.020, 0.078], "density": 0.0078 },
                "sun": { "color": [0.48, 0.58, 0.98], "intensity": 0.95, "fromSky": true }
            },
            "render": { "exposure": 1.0, "bloom": 0.55, "vignette": 0.46, "fog": 1.0 },
            "gravity": 24.0
        },
        "entities": e
    })
}

pub const RUNNER_SCRIPT: &str = r#"// Auto-runner: always moves forward (-Z), steers on X, jumps, stays on the track.
fn tick(ctx) {
    let run = ctx.prop_num("runSpeed", 9.5);
    let steer = ctx.prop_num("steerSpeed", 8.5);
    let accel = ctx.prop_num("accel", 13.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    ctx.set_vel_z(-run);
    ctx.set_vel_x(ctx.vel_x() + (ix * steer - ctx.vel_x()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(ctx.prop_num("jump", 8.6));
        ctx.emit("jump");
    }

    // keep the ball inside the rails
    let x = ctx.pos_x();
    if x > 4.35 {
        ctx.set_pos(4.35, ctx.pos_y(), ctx.pos_z());
        ctx.set_vel_x(0.0);
    }
    if x < -4.35 {
        ctx.set_pos(-4.35, ctx.pos_y(), ctx.pos_z());
        ctx.set_vel_x(0.0);
    }

    // squash while airborne, normal on the ground
    if ctx.grounded() {
        ctx.set_scale(0.9, 0.9, 0.9);
    } else if ctx.vel_y() > 0.0 {
        ctx.set_scale(0.85, 0.96, 0.85);
    } else {
        ctx.set_scale(0.94, 0.86, 0.94);
    }
}
"#;

// ===========================================================================
// DUNGEON — "Ember Vault": dark torch-lit arena, collect embers, reach the portal
// ===========================================================================

pub fn dungeon_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "player",
        "distance": 16.0, "yaw": 0.55, "pitch": 0.92, "fov": 50.0, "sway": 0.0, "smoothing": 4.0
    })]));

    // floor
    e.push(ent("floor", &["ground", "static"], [0.0, -0.5, 0.0], [0.0, 0.0, 0.0], [25.0, 1.0, 25.0], vec![
        mesh("box", json!({ "color": [0.105, 0.098, 0.132], "roughness": 0.72, "metallic": 0.05, "pattern": "tiles", "patternColor": [0.042, 0.040, 0.060], "patternScale": 0.85 })),
        collider_box(),
        rb("static"),
    ]));
    // outer walls
    let stone = json!({ "color": [0.175, 0.158, 0.195], "roughness": 0.86, "pattern": "bricks", "patternColor": [0.068, 0.062, 0.085], "patternScale": 2.0 });
    let walls: [(&str, [f32; 3], [f32; 3]); 4] = [
        ("wall-n", [0.0, 1.4, -12.4], [25.4, 2.8, 0.8]),
        ("wall-s", [0.0, 1.4, 12.4], [25.4, 2.8, 0.8]),
        ("wall-w", [-12.4, 1.4, 0.0], [0.8, 2.8, 24.0]),
        ("wall-e", [12.4, 1.4, 0.0], [0.8, 2.8, 24.0]),
    ];
    for (id, p, s) in walls {
        e.push(ent(id, &["static"], p, [0.0, 0.0, 0.0], s, vec![mesh("box", stone.clone()), collider_box(), rb("static")]));
    }
    // low interior walls (jumpable)
    let low: [(&str, [f32; 3], [f32; 3]); 3] = [
        ("low-w", [-4.5, 0.55, -2.5], [0.55, 1.1, 6.5]),
        ("low-e", [4.5, 0.55, 2.5], [0.55, 1.1, 6.5]),
        ("low-s", [0.0, 0.55, 8.2], [8.0, 1.1, 0.55]),
    ];
    for (id, p, s) in low {
        e.push(ent(id, &["static", "wall"], p, [0.0, 0.0, 0.0], s, vec![
            mesh("box", json!({ "color": [0.21, 0.18, 0.21], "roughness": 0.88, "pattern": "bricks", "patternColor": [0.085, 0.072, 0.09], "patternScale": 2.6 })),
            collider_box(),
            rb("static"),
        ]));
    }
    // corner pillars with torches (4 point lights)
    let pillars: [(f32, f32); 4] = [(-9.5, -9.5), (9.5, -9.5), (-9.5, 9.5), (9.5, 9.5)];
    for (k, (x, z)) in pillars.iter().enumerate() {
        e.push(ent(&format!("pillar-{k}"), &["static"], [*x, 2.0, *z], [0.0, 0.0, 0.0], [1.3, 4.0, 1.3], vec![
            mesh("cylinder", json!({ "color": [0.24, 0.21, 0.22], "roughness": 0.85 })),
            json!({ "type": "collider", "shape": "box", "size": [1.0, 1.0, 1.0] }),
            rb("static"),
        ]));
        e.push(ent(&format!("torch-{k}"), &[], [*x, 4.35, *z], [0.0, 0.0, 0.0], [0.7, 0.7, 0.7], vec![
            mesh("sphere", json!({ "color": [1.0, 0.62, 0.25], "roughness": 0.3, "emissive": [1.0, 0.50, 0.15], "emissiveIntensity": 2.3 })),
            json!({ "type": "light", "color": [1.0, 0.52, 0.20], "intensity": 3.0, "range": 11.5 }),
            json!({ "type": "script", "module": "flicker", "props": { "amp": 0.18, "speed": 9.0 } }),
        ]));
    }
    // ember crystals (orbs)
    let orbs: [(f32, f32, bool); 6] = [
        (5.6, -5.2, true), (-5.8, -4.8, false), (6.4, 5.6, false), (-6.2, 5.2, true), (0.0, -8.6, false), (0.0, 8.2, false),
    ];
    for (k, (x, z, lit)) in orbs.iter().enumerate() {
        e.push(orb_entity(&format!("orb-{k}"), [*x, 0.95, *z], [1.0, 0.52, 0.16], if *lit { Some([1.0, 0.5, 0.2]) } else { None },
            json!({ "bob": 0.16, "speed": 2.0, "spin": 1.3, "pickup": 1.3 })));
    }
    // portal goal in the centre
    e.push(goal_entity([0.0, 0.62, 0.0], 2.9, 0.0, [1.0, 0.42, 0.12], [0.90, 0.32, 0.08],
        json!({ "radius": 2.0, "spin": 0.5, "scale": 2.9, "tilt": 0.0 })));
    e.push(ent("portal-base", &[], [0.0, 0.06, 0.0], [0.0, 0.0, 0.0], [3.2, 0.12, 3.2], vec![
        mesh("cylinder", json!({ "color": [0.18, 0.15, 0.18], "roughness": 0.8, "emissive": [0.25, 0.10, 0.03], "emissiveIntensity": 1.2 })),
    ]));

    // player: steel-blue ball with a faint personal light so it reads in the dark
    e.push(ent("player", &["player"], [0.0, 0.95, 5.6], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("model:assets/damaged_helmet.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "player", "props": { "speed": 6.0, "jump": 9.6, "accel": 15.0 } }),
        json!({ "type": "light", "color": [0.45, 0.58, 1.0], "intensity": 1.25, "range": 7.0 }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.010, 0.012, 0.030],
                    "horizon": [0.030, 0.028, 0.060],
                    "bottom": [0.005, 0.005, 0.012],
                    "sunDir": [0.30, 0.90, -0.30],
                    "sunColor": [0.40, 0.50, 0.90],
                    "sunSize": 0.02,
                    "glow": 0.15,
                    "stars": 0.25
                },
                "ambient": { "sky": [0.060, 0.075, 0.175], "ground": [0.040, 0.032, 0.050], "intensity": 0.24 },
                "fog": { "color": [0.014, 0.012, 0.030], "density": 0.016 },
                "sun": { "color": [0.32, 0.42, 0.80], "intensity": 0.24, "fromSky": true }
            },
            "render": { "exposure": 1.02, "bloom": 0.66, "vignette": 0.58, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const FLICKER_SCRIPT: &str = r#"// Torch flicker: bobs the flame and pulses its emissive glow deterministically.
fn start(ctx) {
    ctx.st_set("by", ctx.pos_y());
    ctx.st_set("seed", ctx.pos_x() * 3.1 + ctx.pos_z() * 1.7);
}

fn tick(ctx) {
    let t = ctx.time();
    let s = ctx.st_num("seed", 0.0);
    let amp = ctx.prop_num("amp", 0.16);
    let sp = ctx.prop_num("speed", 8.0);
    let wob = (t * sp + s).sin() * 0.6 + (t * sp * 1.7 + s * 2.3).sin() * 0.4;
    ctx.set_pos(ctx.pos_x(), ctx.st_num("by", 0.0) + wob * amp * 0.35, ctx.pos_z());
    let k = 1.0 + wob * 0.25;
    ctx.set_emissive(1.0, 0.52 * k.min(1.0), 0.16 * k);
    ctx.set_scale(0.7 * (0.9 + 0.12 * k), 0.7 * (0.9 + 0.12 * k), 0.7 * (0.9 + 0.12 * k));
    // rising embers
    let em = ctx.st_num("emb", 0.0) - ctx.dt();
    if em <= 0.0 {
        ctx.burst_self(1, 0.9, 1.0, 0.55, 0.22);
        em = 0.24;
    }
    ctx.st_set("emb", em);
}
"#;

// ===========================================================================
// GALLERY — "Model Garden": AI-generated GLB/OBJ models as first-class citizens
// ===========================================================================

pub fn gallery_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "player",
        "distance": 12.8, "yaw": 0.34, "pitch": 0.30, "fov": 54.0, "sway": 0.10, "smoothing": 4.5
    })]));

    // lawn
    e.push(ent("lawn", &["ground", "static"], [0.0, -0.5, 0.0], [0.0, 0.0, 0.0], [90.0, 1.0, 90.0], vec![
        mesh("box", json!({ "color": [0.105, 0.285, 0.145], "roughness": 0.9, "pattern": "checker", "patternColor": [0.082, 0.235, 0.120], "patternScale": 52.0 })),
        collider_box(),
        rb("static"),
    ]));
    // stone plaza
    e.push(ent("plaza", &[], [0.0, 0.03, 0.6], [0.0, 0.0, 0.0], [10.5, 0.08, 10.5], vec![
        mesh("cylinder", json!({ "color": [0.40, 0.37, 0.335], "roughness": 0.78, "pattern": "tiles", "patternColor": [0.235, 0.215, 0.195], "patternScale": 1.1 })),
    ]));
    // pedestals + imported models
    let stone = json!({ "color": [0.47, 0.43, 0.39], "roughness": 0.8, "pattern": "bricks", "patternColor": [0.28, 0.255, 0.235], "patternScale": 3.2 });
    let peds: [(&str, [f32; 3], [f32; 3]); 3] = [
        ("ped-robot", [0.0, 0.3, -1.6], [3.1, 0.6, 3.1]),
        ("ped-duck", [-3.4, 0.3, 0.9], [2.4, 0.6, 2.4]),
        ("ped-box", [3.3, 0.3, 0.7], [2.2, 0.6, 2.2]),
    ];
    for (id, p, s) in peds {
        e.push(ent(id, &["static"], p, [0.0, 0.0, 0.0], s, vec![mesh("box", stone.clone()), collider_box(), rb("static")]));
    }
    // robot.glb: multi-material GLB character, slowly turning on its pedestal
    e.push(ent("robot", &["model"], [0.0, 0.6, -1.6], [0.0, 0.0, 0.0], [1.5, 1.5, 1.5], vec![
        mesh("model:assets/robot.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.05, "speed": 1.4, "spin": 0.45 } }),
        json!({ "type": "light", "color": [1.0, 0.62, 0.25], "intensity": 1.8, "range": 8.0 }),
    ]));
    // duck.glb: textured Khronos sample (512x512 base colour texture)
    e.push(ent("duck", &["model"], [-3.4, 0.6, 0.9], [0.0, 0.7, 0.0], [1.15, 1.15, 1.15], vec![
        mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.04, "speed": 1.1, "spin": 0.35 } }),
    ]));
    // box_textured.glb: textured cube
    e.push(ent("tbox", &["model"], [3.3, 1.35, 0.7], [0.0, 0.5, 0.0], [1.5, 1.5, 1.5], vec![
        mesh("model:assets/box_textured.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.07, "speed": 1.2, "spin": 0.5 } }),
    ]));
    // tree.obj + tree.mtl: OBJ with materials (bark + leaf)
    let trees: [(&str, [f32; 3], f32); 5] = [
        ("tree-0", [-7.6, 0.0, -4.2], 1.3), ("tree-1", [7.8, 0.0, -4.8], 1.15), ("tree-2", [-8.2, 0.0, 4.6], 1.0),
        ("tree-3", [8.0, 0.0, 4.2], 1.25), ("tree-4", [-5.6, 0.0, -8.6], 1.05),
    ];
    for (id, p, s) in trees {
        e.push(ent(id, &["model"], p, [0.0, 0.0, 0.0], [s, s, s], vec![
            mesh("model:assets/tree.obj", json!({ "color": [1.0, 1.0, 1.0] })),
        ]));
    }

    // collectible orbs around the plaza
    let orbs: [(f32, f32, f32, bool); 6] = [
        (2.6, 1.0, 4.4, true), (-3.0, 1.0, 4.0, false), (-6.2, 1.0, -0.6, false),
        (6.4, 1.0, -0.8, true), (0.0, 1.0, 5.6, false), (5.8, 1.0, -6.4, false),
    ];
    for (k, (x, y, z, lit)) in orbs.iter().enumerate() {
        e.push(orb_entity(&format!("orb-{k}"), [*x, *y, *z], [1.0, 0.68, 0.26], if *lit { Some([1.0, 0.62, 0.28]) } else { None },
            json!({ "bob": 0.15, "speed": 2.0, "spin": 1.2, "pickup": 1.35 })));
    }
    // goal ring in front of the robot
    e.push(goal_entity([0.0, 2.05, -5.6], 3.0, 1.5708, [0.95, 0.60, 0.25], [0.85, 0.40, 0.12],
        json!({ "radius": 2.2, "spin": 0.4, "scale": 3.0, "tilt": 1.5708 })));
    // player
    e.push(ent("player", &["player"], [0.0, 0.96, 5.2], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("sphere", json!({ "color": [1.0, 0.40, 0.22], "roughness": 0.30, "metallic": 0.05, "pattern": "stripes", "patternColor": [1.0, 0.70, 0.45], "patternScale": 3.0 })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "player", "props": { "speed": 6.4, "jump": 9.4, "accel": 16.0 } }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.030, 0.105, 0.38],
                    "horizon": [0.42, 0.54, 0.76],
                    "bottom": [0.08, 0.11, 0.18],
                    "sunDir": [0.34, 0.52, -0.78],
                    "sunColor": [1.0, 0.84, 0.58],
                    "sunSize": 0.036,
                    "glow": 0.5,
                    "stars": 0.0
                },
                "ambient": { "sky": [0.32, 0.43, 0.68], "ground": [0.22, 0.18, 0.14], "intensity": 0.56 },
                "fog": { "color": [0.46, 0.56, 0.74], "density": 0.0030 },
                "sun": { "color": [1.0, 0.88, 0.68], "intensity": 3.3, "fromSky": true }
            },
            "render": { "exposure": 0.95, "bloom": 0.36, "vignette": 0.40, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}


// ===========================================================================
// TOWER DEFENSE — "Rune Siege": classic 3/4 top-down view, build towers on pads,
// survive 5 waves. Exercises: global blackboard, input injection, entity pools.
// ===========================================================================

pub fn td_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    // camera: classic 3/4 top-down framing of the whole board
    e.push(ent("focus", &[], [0.0, 0.3, -0.3], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![]));
    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "focus",
        "distance": 26.5, "yaw": 0.0, "pitch": 0.86, "fov": 46.0, "sway": 0.0, "smoothing": 0.0
    })]));

    // lawn + play board
    e.push(ent("lawn", &["ground", "static"], [0.0, -0.5, 0.0], [0.0, 0.0, 0.0], [80.0, 1.0, 80.0], vec![
        mesh("box", json!({ "color": [0.075, 0.215, 0.105], "roughness": 0.9, "pattern": "checker", "patternColor": [0.058, 0.175, 0.088], "patternScale": 44.0 })),
        collider_box(),
        rb("static"),
    ]));
    // stone curbs around the board (also keep the hero inside)
    let curb = json!({ "color": [0.34, 0.31, 0.285], "roughness": 0.82, "pattern": "bricks", "patternColor": [0.20, 0.185, 0.17], "patternScale": 2.8 });
    let curbs: [(&str, [f32; 3], [f32; 3]); 4] = [
        ("curb-n", [0.0, 0.42, -11.35], [27.4, 0.84, 0.7]),
        ("curb-s", [0.0, 0.42, 11.35], [27.4, 0.84, 0.7]),
        ("curb-w", [-13.35, 0.42, 0.0], [0.7, 0.84, 22.0]),
        ("curb-e", [13.35, 0.42, 0.0], [0.7, 0.84, 22.0]),
    ];
    for (id, p, sc) in curbs {
        e.push(ent(id, &["static"], p, [0.0, 0.0, 0.0], sc, vec![mesh("box", curb.clone()), collider_box(), rb("static")]));
    }

    // the winding road (visual only; enemies follow the same waypoints in enemy.rhai)
    let pts: [(f32, f32); 9] = [(-11.8, 0.0), (-6.5, 0.0), (-6.5, -6.0), (-0.5, -6.0), (-0.5, 6.0), (5.0, 6.0), (5.0, -5.5), (9.6, -5.5), (9.6, 0.4)];
    for k in 0..pts.len() - 1 {
        let (x0, z0) = pts[k];
        let (x1, z1) = pts[k + 1];
        let cx = (x0 + x1) * 0.5;
        let cz = (z0 + z1) * 0.5;
        let (sx, sz) = if (x1 - x0).abs() > (z1 - z0).abs() { ((x1 - x0).abs() + 1.8, 1.8) } else { (1.8, (z1 - z0).abs() + 1.8) };
        e.push(ent(&format!("road-{k}"), &["road"], [cx, 0.03, cz], [0.0, 0.0, 0.0], [sx, 0.06, sz], vec![
            mesh("box", json!({ "color": [0.40, 0.33, 0.225], "roughness": 0.86, "pattern": "bricks", "patternColor": [0.21, 0.165, 0.105], "patternScale": 2.2 })),
        ]));
    }
    // spawn rune at the road start
    e.push(ent("spawn-rune", &[], [-12.4, 0.08, 0.0], [0.0, 0.0, 0.0], [1.9, 0.16, 1.9], vec![
        mesh("cylinder", json!({ "color": [0.85, 0.30, 0.25], "roughness": 0.5, "emissive": [0.85, 0.16, 0.12], "emissiveIntensity": 1.6 })),
    ]));
    // base crystal at the road end
    e.push(ent("base-pad", &[], [11.7, 0.1, 0.4], [0.0, 0.0, 0.0], [2.6, 0.2, 2.6], vec![
        mesh("cylinder", json!({ "color": [0.28, 0.26, 0.245], "roughness": 0.8, "pattern": "tiles", "patternColor": [0.185, 0.175, 0.165], "patternScale": 1.4 })),
    ]));
    e.push(ent("base", &["base"], [11.7, 1.15, 0.4], [0.0, 0.0, 0.0], [1.35, 2.2, 1.35], vec![
        mesh("octa", json!({ "color": [0.35, 0.75, 1.0], "roughness": 0.2, "metallic": 0.1, "emissive": [0.12, 0.62, 1.0], "emissiveIntensity": 2.5 })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.12, "speed": 1.1, "spin": 0.5 } }),
        json!({ "type": "light", "color": [0.30, 0.70, 1.0], "intensity": 2.2, "range": 9.5 }),
    ]));

    // build pads + unbuilt towers (tower entities start inactive and are switched on by the player)
    let pads: [(f32, f32); 6] = [(-8.8, -2.0), (-8.8, 2.2), (-3.5, -3.0), (-3.5, 3.2), (2.2, 3.0), (7.2, -2.6)];
    for (k, (x, z)) in pads.iter().enumerate() {
        e.push(ent(&format!("pad-{k}"), &["pad"], [*x, 0.18, *z], [0.0, 0.0, 0.0], [1.55, 0.36, 1.55], vec![
            mesh("cylinder", json!({ "color": [0.27, 0.25, 0.23], "roughness": 0.8, "emissive": [0.95, 0.58, 0.14], "emissiveIntensity": 0.85 })),
        ]));
        e.push(json!({
            "id": format!("tower-{k}"),
            "tags": ["tower"],
            "active": false,
            "transform": { "position": [*x, 1.30, *z], "rotation": [0.0, 0.0, 0.0], "scale": [1.0, 1.95, 1.0] },
            "components": [
                mesh("octa", json!({ "color": [0.35, 0.72, 1.0], "roughness": 0.25, "metallic": 0.2, "emissive": [0.12, 0.52, 1.0], "emissiveIntensity": 2.3 })),
                json!({ "type": "script", "module": "td_tower", "props": { "range": 5.8, "dmg": 13.0, "rate": 1.5 } }),
                json!({ "type": "light", "color": [0.35, 0.65, 1.0], "intensity": 1.7, "range": 7.0 }),
            ]
        }));
    }

    // enemy pool (30 pooled entities; the director switches them on wave by wave)
    for k in 0..30 {
        e.push(json!({
            "id": format!("enemy-{k}"),
            "tags": ["enemy"],
            "active": false,
            "transform": { "position": [-11.8, 0.5, 0.0], "rotation": [0.0, 0.0, 0.0], "scale": [0.86, 0.86, 0.86] },
            "components": [
                mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0] })),
                json!({ "type": "script", "module": "td_enemy", "props": { "speed": 1.75, "reward": 10.0 } }),
            ]
        }));
    }

    // decor trees outside the board (imported OBJ model)
    let trees: [(&str, [f32; 3], f32); 6] = [
        ("tree-0", [-16.4, 0.0, -13.6], 1.45), ("tree-1", [16.2, 0.0, -12.6], 1.25), ("tree-2", [-15.6, 0.0, 12.9], 1.15),
        ("tree-3", [15.8, 0.0, 13.2], 1.35), ("tree-4", [-17.6, 0.0, 3.2], 1.2), ("tree-5", [17.4, 0.0, -2.4], 1.1),
    ];
    for (id, p, sc) in trees {
        e.push(ent(id, &["model"], p, [0.0, 0.0, 0.0], [sc, sc, sc], vec![
            mesh("model:assets/tree.obj", json!({ "color": [1.0, 1.0, 1.0] })),
        ]));
    }

    // director + autoplay come before the player so injected inputs apply the same tick
    e.push(ent("director", &["director"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "td_director", "props": {} }),
    ]));
    e.push(ent("autoplay", &["autoplay"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "td_autoplay", "props": {} }),
    ]));

    // hero: rolls around and builds towers on pads
    e.push(ent("player", &["player"], [0.0, 0.5, 8.8], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("sphere", json!({ "color": [1.0, 0.40, 0.22], "roughness": 0.30, "metallic": 0.05, "pattern": "stripes", "patternColor": [1.0, 0.70, 0.45], "patternScale": 3.0 })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "td_player", "props": { "speed": 6.2, "jump": 9.4, "accel": 16.0, "cost": 20.0 } }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.045, 0.135, 0.42],
                    "horizon": [0.52, 0.64, 0.80],
                    "bottom": [0.10, 0.14, 0.20],
                    "sunDir": [0.36, 0.72, -0.52],
                    "sunColor": [1.0, 0.86, 0.62],
                    "sunSize": 0.035,
                    "glow": 0.5,
                    "stars": 0.0
                },
                "ambient": { "sky": [0.30, 0.41, 0.66], "ground": [0.20, 0.16, 0.12], "intensity": 0.50 },
                "fog": { "color": [0.44, 0.54, 0.72], "density": 0.0022 },
                "sun": { "color": [1.0, 0.87, 0.66], "intensity": 2.9, "fromSky": true }
            },
            "render": { "exposure": 0.86, "bloom": 0.40, "vignette": 0.40, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const TD_PLAYER: &str = r#"// Tower defense hero: rolls around; pressing jump on an empty build pad raises a tower.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.2);
    let jump_v = ctx.prop_num("jump", 9.4);
    let accel = ctx.prop_num("accel", 16.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        let pads = [[-8.8, -2.0, "tower-0", "pad-0"], [-8.8, 2.2, "tower-1", "pad-1"], [-3.5, -3.0, "tower-2", "pad-2"], [-3.5, 3.2, "tower-3", "pad-3"], [2.2, 3.0, "tower-4", "pad-4"], [7.2, -2.6, "tower-5", "pad-5"]];
        let px = ctx.pos_x();
        let pz = ctx.pos_z();
        let cost = ctx.prop_num("cost", 20.0);
        let built = false;
        for pad in pads {
            let dx = px - pad[0];
            let dz = pz - pad[1];
            let near = dx * dx + dz * dz < 2.4;
            if near && !built {
                let tower = pad[2];
                if !ctx.active(tower) {
                    let gold = ctx.gnum("gold", 0.0);
                    if gold >= cost {
                        ctx.gadd("gold", -cost);
                        ctx.set_active(tower, true);
                        ctx.set_emissive_of(pad[3], 0.10, 0.11, 0.15);
                        ctx.emit("build");
                        ctx.burst(pad[0], 1.0, pad[1], 16, 3.8, 1.0, 0.78, 0.32);
                        ctx.ring(pad[0], 0.7, pad[1], 1.0, 0.78, 0.35, 2.6);
                        built = true;
                    }
                }
            }
        }
        ctx.set_vel_y(jump_v);
    }

    let base = 0.9;
    if ctx.grounded() {
        ctx.set_scale(base, base, base);
    } else {
        ctx.set_scale(base * 0.95, base * 1.05, base * 0.95);
    }
}
"#;

pub const TD_ENEMY: &str = r#"// Pooled enemy: walks the fixed path; dies at hp <= 0 (blackboard "hp:<id>"), leaks a life at the end.
fn start(ctx) {
    let id = ctx.self_id();
    let path = [[-11.8, 0.0], [-6.5, 0.0], [-6.5, -6.0], [-0.5, -6.0], [-0.5, 6.0], [5.0, 6.0], [5.0, -5.5], [9.6, -5.5], [9.6, 0.4], [11.2, 0.4]];
    ctx.set_pos(path[0][0], 0.5, path[0][1]);
    if ctx.gnum("hp:" + id, 0.0) <= 0.0 {
        ctx.gset("hp:" + id, ctx.prop_num("hp", 36.0));
    }
    ctx.st_set("maxhp", ctx.gnum("hp:" + id, 1.0));
    ctx.st_set("last_hp", ctx.gnum("hp:" + id, 1.0));
    ctx.st_set("wp", 1.0);
    ctx.st_set("flash", 0.0);
    ctx.set_scale(0.86, 0.86, 0.86);
}

fn tick(ctx) {
    let id = ctx.self_id();
    let path = [[-11.8, 0.0], [-6.5, 0.0], [-6.5, -6.0], [-0.5, -6.0], [-0.5, 6.0], [5.0, 6.0], [5.0, -5.5], [9.6, -5.5], [9.6, 0.4], [11.2, 0.4]];
    let hp = ctx.gnum("hp:" + id, 0.0);
    if hp <= 0.0 {
        ctx.burst_self(12, 3.8, 1.0, 0.46, 0.26);
        ctx.ring_self(1.0, 0.45, 0.25, 1.5);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("kills", 1.0);
        ctx.gadd("gold", ctx.prop_num("reward", 10.0));
        ctx.emit("kill");
        return;
    }
    let wpi = ctx.to_i(ctx.st_num("wp", 1.0));
    if wpi >= path.len() {
        ctx.burst_self(12, 3.0, 0.45, 0.72, 1.0);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("lives", -1.0);
        ctx.emit("leak");
        return;
    }
    let speed = ctx.prop_num("speed", 1.75) + ctx.gnum("wave", 1.0) * 0.05;
    let tx = path[wpi][0];
    let tz = path[wpi][1];
    let x = ctx.pos_x();
    let z = ctx.pos_z();
    let dx = tx - x;
    let dz = tz - z;
    let d = sqrt(dx * dx + dz * dz);
    if d < 0.2 {
        ctx.st_set("wp", ctx.st_num("wp", 1.0) + 1.0);
    } else {
        let step = speed * ctx.dt();
        ctx.set_pos(x + dx / d * step, 0.5, z + dz / d * step);
    }

    // hit flash + shrink as hp drops
    let last = ctx.st_num("last_hp", hp);
    if hp < last {
        ctx.st_set("flash", 0.1);
        ctx.st_set("last_hp", hp);
    }
    let flash = ctx.st_num("flash", 0.0) - ctx.dt();
    ctx.st_set("flash", flash);
    let frac = hp / ctx.st_num("maxhp", 1.0);
    let s = 0.86 * (0.62 + 0.38 * frac);
    ctx.set_scale(s, s, s);
    if flash > 0.0 {
        ctx.set_emissive(1.0, 0.90, 0.50);
    } else {
        ctx.set_emissive(0.85, 0.10, 0.08);
    }
}
"#;

pub const TD_TOWER: &str = r#"// Auto-firing tower: hits the nearest active enemy in range through the blackboard hp.
fn tick(ctx) {
    let range = ctx.prop_num("range", 5.8);
    let dmg = ctx.prop_num("dmg", 13.0);
    let rate = ctx.prop_num("rate", 1.5);
    let cd = ctx.st_num("cd", 0.0) - ctx.dt();
    let best = range;
    let target = "";
    for id in ctx.find_all("enemy") {
        if ctx.active(id) && ctx.gnum("hp:" + id, 0.0) > 0.0 {
            let d = ctx.dist_to(id);
            if d < best {
                best = d;
                target = id;
            }
        }
    }
    if target != "" && cd <= 0.0 {
        ctx.gadd("hp:" + target, -dmg);
        cd = 1.0 / rate;
        ctx.set_emissive(0.80, 0.96, 1.0);
        ctx.emit("shot");
        ctx.burst_self(3, 2.2, 0.55, 0.86, 1.0);
        ctx.ring_self(0.50, 0.82, 1.0, 0.9);
    } else if cd <= 0.0 {
        ctx.set_emissive(0.12, 0.52, 1.0);
    }
    ctx.st_set("cd", cd);
    ctx.set_rot(0.0, ctx.time() * 1.4 + ctx.pos_x(), 0.0);
}
"#;

pub const TD_DIRECTOR: &str = r#"// Wave director: spawns pooled enemies in 5 waves, tracks lives/gold, decides win/lose.
fn start(ctx) {
    ctx.gset("wave", 0.0);
    ctx.gset("lives", 10.0);
    ctx.gset("gold", 60.0);
    ctx.gset("kills", 0.0);
    ctx.gset("alive", 0.0);
    ctx.gset("spawned_total", 0.0);
    ctx.st_set("timer", 3.0);
    ctx.st_set("spawn_left", 0.0);
    ctx.st_set("spawn_cd", 0.0);
    ctx.st_set("won", 0.0);
    ctx.st_set("lost", 0.0);
}

fn tick(ctx) {
    let dt = ctx.dt();
    if ctx.gnum("lives", 10.0) <= 0.0 {
        if ctx.st_num("lost", 0.0) < 0.5 {
            ctx.st_set("lost", 1.0);
            ctx.emit("lose");
        }
        return;
    }
    let wave = ctx.gnum("wave", 0.0);
    let total = ctx.gnum("spawned_total", 0.0);
    let alive = ctx.gnum("alive", 0.0);
    if wave >= 5.0 && total >= 30.0 && alive <= 0.0 {
        if ctx.st_num("won", 0.0) < 0.5 {
            ctx.st_set("won", 1.0);
            ctx.emit("win");
            ctx.ring(0.0, 1.0, 0.0, 0.5, 0.9, 1.0, 8.0);
            ctx.burst(0.0, 1.2, 0.0, 40, 6.5, 1.0, 0.85, 0.45);
            ctx.flash(1.0, 0.90, 0.65, 0.35);
        }
        return;
    }
    let left = ctx.st_num("spawn_left", 0.0);
    if left > 0.0 {
        let cd = ctx.st_num("spawn_cd", 0.0) - dt;
        if cd <= 0.0 {
            let idx = ctx.to_i(total);
            let id = ctx.id_of("enemy-", idx);
            let hp = 34.0 + wave * 16.0;
            ctx.gset("hp:" + id, hp);
            ctx.gadd("alive", 1.0);
            ctx.set_active(id, true);
            ctx.gset("spawned_total", total + 1.0);
            left = left - 1.0;
            ctx.st_set("spawn_left", left);
            if left <= 0.0 {
                ctx.st_set("timer", 4.5);
            }
            cd = 0.78;
        }
        ctx.st_set("spawn_cd", cd);
        return;
    }
    let timer = ctx.st_num("timer", 0.0) - dt;
    if timer <= 0.0 && wave < 5.0 {
        let next = wave + 1.0;
        let count = if next == 1.0 { 4.0 } else if next == 2.0 { 5.0 } else if next == 3.0 { 6.0 } else if next == 4.0 { 7.0 } else { 8.0 };
        ctx.gset("wave", next);
        ctx.st_set("spawn_left", count);
        ctx.st_set("spawn_cd", 0.0);
        ctx.st_set("timer", 0.0);
        ctx.emit_num("wave", next);
    } else {
        ctx.st_set("timer", timer);
    }
}
"#;

pub const TD_AUTOPLAY: &str = r#"// Project-shipped autoplay (used by `aether bot` / critic_play): walks to each build pad
// and raises a tower as soon as there is enough gold.
fn tick(ctx) {
    let pads = [[-8.8, -2.0], [-8.8, 2.2], [-3.5, -3.0], [-3.5, 3.2], [2.2, 3.0], [7.2, -2.6]];
    let idx = ctx.to_i(ctx.st_num("pad", 0.0));
    if idx >= pads.len() {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("jump", false);
        return;
    }
    let tower = ctx.id_of("tower-", idx);
    if ctx.active(tower) {
        ctx.st_set("pad", ctx.st_num("pad", 0.0) + 1.0);
        return;
    }
    if ctx.gnum("gold", 0.0) < 20.0 {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("jump", false);
        return;
    }
    let p = pads[idx];
    let dx = p[0] - ctx.pos_of_x("player");
    let dz = p[1] - ctx.pos_of_z("player");
    ctx.press("right", dx > 0.22);
    ctx.press("left", dx < -0.22);
    ctx.press("back", dz > 0.22);
    ctx.press("forward", dz < -0.22);
    let near = dx * dx + dz * dz < 0.8;
    ctx.press("jump", near && ctx.grounded_of("player"));
}
"#;

pub const TD_README: &str = r#"# Rune Siege (tower defense)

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
"#;


// ===========================================================================
// BREAKOUT — "Prism Breaker": fixed front camera, paddle + ball + 24 bricks.
// Ball physics and brick collision are script-driven (no rigidbody needed).
// ===========================================================================

pub fn breakout_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "fixed",
        "position": [0.0, 5.3, 15.6], "lookAt": [0.0, 5.2, 0.0], "fov": 44.0
    })]));

    // dark grid backdrop behind the play field
    e.push(ent("backdrop", &[], [0.0, 5.2, -2.6], [0.0, 0.0, 0.0], [14.6, 12.4, 0.4], vec![
        mesh("box", json!({ "color": [0.014, 0.018, 0.050], "roughness": 0.55, "pattern": "grid", "patternColor": [0.10, 0.20, 0.56], "patternScale": 1.0, "emissive": [0.030, 0.045, 0.120], "emissiveIntensity": 1.0 })),
    ]));
    // starfield dots on the backdrop
    for i in 0..20usize {
        let sx = ((i * 53 + 17) % 120) as f32 / 10.0 - 6.0;
        let sy = ((i * 89 + 41) % 104) as f32 / 10.0 + 0.4;
        let ss = 0.05 + ((i * 7) % 5) as f32 * 0.012;
        e.push(ent(&format!("star-{i}"), &[], [sx, sy, -2.25], [0.0, 0.0, 0.0], [ss, ss, ss], vec![
            mesh("sphere", json!({ "color": [0.75, 0.82, 1.0], "roughness": 0.4, "castShadow": false, "emissive": [0.62, 0.72, 1.0], "emissiveIntensity": 1.6 })),
        ]));
    }
    // neon frame
    let frame: [(&str, [f32; 3], [f32; 3], [f32; 3]); 4] = [
        ("frame-l", [-6.62, 5.2, 0.15], [0.15, 11.6, 0.15], [0.10, 0.75, 1.0]),
        ("frame-r", [6.62, 5.2, 0.15], [0.15, 11.6, 0.15], [1.0, 0.18, 0.72]),
        ("frame-t", [0.0, 10.92, 0.15], [13.4, 0.15, 0.15], [0.62, 0.35, 1.0]),
        ("frame-b", [0.0, -1.05, 0.15], [13.4, 0.12, 0.15], [0.10, 0.55, 0.85]),
    ];
    for (id, p, sc, col) in frame {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], sc, vec![
            mesh("box", json!({ "color": col, "roughness": 0.3, "emissive": col, "emissiveIntensity": 2.2 })),
        ]));
    }

    // bricks: 4 rows x 6 columns, one colour per row
    let row_col: [[f32; 3]; 4] = [[1.0, 0.10, 0.52], [0.04, 0.62, 1.0], [1.0, 0.46, 0.08], [0.46, 0.24, 1.0]];
    let row_int: [f32; 4] = [0.95, 0.95, 0.95, 0.95];
    for r in 0..4usize {
        for c in 0..6usize {
            let x = -4.55 + c as f32 * 1.82;
            let y = 9.25 - r as f32 * 0.86;
            let col = row_col[r];
            e.push(ent(&format!("brick-{r}-{c}"), &["brick"], [x, y, 0.0], [0.0, 0.0, 0.0], [1.7, 0.6, 0.55], vec![
                mesh("model:assets/box_textured.glb", json!({ "color": [1.0, 1.0, 1.0], "emissive": col, "emissiveIntensity": row_int[r] * 0.55 })),
            ]));
        }
    }

    // autoplay runs first so its paddle input applies in the same tick
    e.push(ent("autoplay", &["autoplay"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "brk_autoplay", "props": {} }),
    ]));
    // paddle
    e.push(ent("paddle", &["paddle"], [0.0, 0.9, 0.0], [0.0, 0.0, 0.0], [2.84, 0.42, 0.7], vec![
        mesh("box", json!({ "color": [0.20, 0.80, 1.0], "roughness": 0.3, "emissive": [0.12, 0.70, 1.0], "emissiveIntensity": 1.9 })),
        json!({ "type": "script", "module": "brk_paddle", "props": { "speed": 11.5, "half": 4.55 } }),
    ]));
    // ball
    e.push(ent("ball", &["ball", "player"], [0.0, 2.2, 0.0], [0.0, 0.0, 0.0], [0.48, 0.48, 0.48], vec![
        mesh("sphere", json!({ "color": [1.0, 0.92, 0.70], "roughness": 0.25, "emissive": [1.0, 0.84, 0.52], "emissiveIntensity": 2.2 })),
        json!({ "type": "script", "module": "brk_ball", "props": {} }),
        json!({ "type": "light", "color": [1.0, 0.80, 0.45], "intensity": 1.6, "range": 7.0 }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.008, 0.010, 0.030],
                    "horizon": [0.030, 0.020, 0.080],
                    "bottom": [0.010, 0.010, 0.020],
                    "sunDir": [0.20, 0.60, -0.60],
                    "sunColor": [0.30, 0.35, 0.80],
                    "sunSize": 0.02,
                    "glow": 0.15,
                    "stars": 0.4
                },
                "ambient": { "sky": [0.08, 0.10, 0.22], "ground": [0.04, 0.04, 0.08], "intensity": 0.40 },
                "fog": { "color": [0.020, 0.020, 0.050], "density": 0.010 },
                "sun": { "color": [0.40, 0.45, 0.80], "intensity": 0.40, "fromSky": true }
            },
            "render": { "exposure": 1.0, "bloom": 0.55, "vignette": 0.50, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const BREAKOUT_PADDLE: &str = r#"// Paddle: follows left/right input, clamped to the play field.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 11.5);
    let half = ctx.prop_num("half", 4.55);
    let x = ctx.pos_x() + ctx.input_axis("left", "right") * speed * ctx.dt();
    if x > half { x = half; }
    if x < -half { x = -half; }
    ctx.set_pos(x, 0.9, 0.0);
    ctx.set_emissive(0.12, 0.70, 1.0);
}
"#;

pub const BREAKOUT_BALL: &str = r#"// Ball: script-driven physics. Bounces off the walls, the paddle and bricks;
// loses a life when it falls below the paddle; wins when every brick is gone.
fn start(ctx) {
    ctx.st_set("vx", 4.9);
    ctx.st_set("vy", 7.8);
    ctx.st_set("speed", 9.2);
    ctx.st_set("done", 0.0);
    let n = 0.0;
    for id in ctx.find_all("brick") {
        if ctx.active(id) { n = n + 1.0; }
    }
    ctx.gset("bricks_left", n);
    ctx.gset("lives", 3.0);
    ctx.gset("score", 0.0);
}

fn tick(ctx) {
    if ctx.st_num("done", 0.0) > 0.5 { return; }
    let dt = ctx.dt();
    let r = 0.24;
    let x = ctx.pos_x();
    let y = ctx.pos_y();
    let vx = ctx.st_num("vx", 4.9);
    let vy = ctx.st_num("vy", 7.8);
    let speed = ctx.st_num("speed", 9.2);

    x = x + vx * dt;
    y = y + vy * dt;

    // walls
    if x > 5.72 { x = 5.72; vx = -abs(vx); }
    if x < -5.72 { x = -5.72; vx = abs(vx); }
    if y > 10.02 { y = 10.02; vy = -abs(vy); }

    // paddle
    let px = ctx.pos_of_x("paddle");
    let py = 0.9;
    let near = abs(x - px) < 1.42 + r;
    if vy < 0.0 && near && y - r < py + 0.22 && y > py - 0.1 {
        let off = (x - px) / 1.42;
        if off > 1.0 { off = 1.0; }
        if off < -1.0 { off = -1.0; }
        let ang = off * 1.02;
        speed = speed * 1.012;
        if speed > 13.5 { speed = 13.5; }
        vx = speed * sin(ang);
        vy = speed * cos(ang);
        y = py + 0.22 + r;
        ctx.emit("bounce");
        ctx.burst(px, 1.3, 0.3, 6, 2.2, 0.25, 0.80, 1.0);
        ctx.ring(px, 1.05, 0.3, 0.25, 0.80, 1.0, 1.3);
    }

    // bricks: circle vs AABB, resolve along the shallower axis
    let hit = false;
    for id in ctx.find_all("brick") {
        if !hit && ctx.active(id) {
            let bx = ctx.pos_of_x(id);
            let by = ctx.pos_of_y(id);
            let dx = 0.85 + r - abs(x - bx);
            let dy = 0.30 + r - abs(y - by);
            if dx > 0.0 && dy > 0.0 {
                if dx < dy {
                    vx = -vx;
                    if x < bx { x = bx - 0.85 - r; } else { x = bx + 0.85 + r; }
                } else {
                    vy = -vy;
                    if y < by { y = by - 0.30 - r; } else { y = by + 0.30 + r; }
                }
                ctx.set_active(id, false);
                ctx.gadd("bricks_left", -1.0);
                ctx.gadd("score", 10.0);
                ctx.emit("brick");
                ctx.burst(bx, by, 0.35, 12, 4.8, 1.0, 0.86, 0.58);
                ctx.ring(bx, by, 0.35, 1.0, 0.80, 0.45, 1.5);
                ctx.flash(1.0, 0.85, 0.55, 0.10);
                hit = true;
            }
        }
    }

    // fell below the paddle
    if y < -1.6 {
        let lives = ctx.gadd("lives", -1.0);
        ctx.emit("miss");
        ctx.burst(x, -0.5, 0.35, 16, 3.6, 1.0, 0.28, 0.26);
        ctx.flash(1.0, 0.20, 0.18, 0.30);
        if lives <= 0.0 {
            ctx.emit("lose");
            ctx.st_set("done", 1.0);
            return;
        }
        x = 0.0;
        y = 2.2;
        vx = 4.2;
        vy = 7.8;
        speed = 9.2;
    }

    if ctx.gnum("bricks_left", 1.0) <= 0.0 {
        ctx.st_set("done", 1.0);
        ctx.emit("win");
        ctx.burst(0.0, 5.2, 0.4, 48, 7.5, 1.0, 0.82, 0.40);
        ctx.ring(0.0, 5.2, 0.4, 1.0, 0.85, 0.5, 7.0);
        ctx.flash(1.0, 0.90, 0.65, 0.45);
        return;
    }

    ctx.set_pos(x, y, 0.0);
    ctx.burst_self(1, 0.35, 1.0, 0.80, 0.42);
    ctx.set_rot(0.0, 0.0, ctx.time() * 3.0);
    ctx.st_set("vx", vx);
    ctx.st_set("vy", vy);
    ctx.st_set("speed", speed);
}
"#;

pub const BREAKOUT_AUTOPLAY: &str = r#"// Autoplay: keeps the paddle under the ball with a small oscillating aim offset
// so returns fan out and sweep every column of bricks.
fn tick(ctx) {
    let bx = ctx.pos_of_x("ball");
    let px = ctx.pos_of_x("paddle");
    let aim = 0.46 * sin(ctx.time() * 1.15);
    let target = bx - aim;
    ctx.press("right", target > px + 0.12);
    ctx.press("left", target < px - 0.12);
}
"#;

pub const BREAKOUT_README: &str = r#"# Prism Breaker (breakout)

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
"#;

// ===========================================================================
// FLAPPY — "Sky Flap": side view, one-button flap through 10 pipe gaps.
// ===========================================================================

pub fn flappy_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "fixed",
        "position": [0.0, 4.6, 15.0], "lookAt": [0.0, 4.6, 0.0], "fov": 40.0
    })]));

    // ground: grass strip on top of soil
    e.push(ent("ground-soil", &[], [0.0, -0.80, 0.0], [0.0, 0.0, 0.0], [44.0, 1.6, 5.0], vec![
        mesh("box", json!({ "color": [0.24, 0.17, 0.11], "roughness": 0.95 })),
    ]));
    e.push(ent("ground-grass", &[], [0.0, 0.03, 0.0], [0.0, 0.0, 0.0], [44.0, 0.14, 5.0], vec![
        mesh("box", json!({ "color": [0.16, 0.42, 0.20], "roughness": 0.88, "pattern": "checker", "patternColor": [0.125, 0.34, 0.16], "patternScale": 60.0 })),
    ]));
    let hills: [(&str, [f32; 3], [f32; 3], [f32; 3]); 4] = [
        ("hill-0", [-15.0, -1.7, -23.0], [18.0, 5.4, 8.0], [0.34, 0.53, 0.53]),
        ("hill-1", [2.0, -2.0, -24.0], [22.0, 6.2, 9.0], [0.31, 0.50, 0.51]),
        ("hill-2", [17.0, -1.6, -25.0], [16.0, 4.8, 8.0], [0.35, 0.54, 0.54]),
        ("hill-3", [-28.0, -1.8, -24.0], [15.0, 4.6, 8.0], [0.33, 0.52, 0.52]),
    ];
    for (id, p, sc, col) in hills {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], sc, vec![
            mesh("sphere", json!({ "color": col, "roughness": 1.0, "castShadow": false })),
        ]));
    }
    // puffy clouds: 4 clusters of 3 overlapping soft-white puffs
    let cloud_mat = json!({ "color": [0.97, 0.98, 1.0], "roughness": 1.0, "castShadow": false, "emissive": [0.55, 0.58, 0.64], "emissiveIntensity": 1.0 });
    let clouds: [(&str, [f32; 3], [f32; 3], [f32; 3], [f32; 3]); 12] = [
        ("cloud-0a", [-8.4, 8.5, -7.0], [4.4, 1.9, 1.8], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-0b", [-7.0, 9.0, -7.1], [3.2, 2.4, 1.8], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-0c", [-5.6, 8.4, -7.0], [3.4, 1.6, 1.7], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-1a", [1.6, 9.2, -8.0], [5.0, 2.0, 1.9], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-1b", [3.2, 9.8, -8.1], [3.6, 2.6, 1.9], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-1c", [4.8, 9.1, -8.0], [3.8, 1.8, 1.8], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-2a", [9.4, 7.6, -6.5], [3.8, 1.6, 1.6], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-2b", [10.8, 8.1, -6.6], [2.8, 2.1, 1.6], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-2c", [12.0, 7.5, -6.5], [3.0, 1.5, 1.5], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-3a", [-3.4, 6.4, -9.0], [4.2, 1.5, 1.6], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-3b", [-2.0, 6.8, -9.1], [3.0, 2.0, 1.6], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
        ("cloud-3c", [-0.6, 6.3, -9.0], [3.2, 1.4, 1.5], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]),
    ];
    for (id, p, sc, rot, _tint) in clouds {
        e.push(ent(id, &["cloud"], p, rot, sc, vec![
            mesh("sphere", cloud_mat.clone()),
            json!({ "type": "script", "module": "float", "props": { "amp": 0.16, "speed": 0.45, "spin": 0.0 } }),
        ]));
    }

    // director sets the initial gaps; autoplay runs before the bird
    e.push(ent("director", &["director"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "flap_director", "props": {} }),
    ]));
    e.push(ent("autoplay", &["autoplay"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "flap_autoplay", "props": {} }),
    ]));

    // bird
    e.push(ent("bird", &["bird", "player"], [-4.5, 5.2, 0.0], [0.0, 0.0, 0.0], [0.44, 0.44, 0.44], vec![
        mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0], "emissive": [0.5, 0.32, 0.08], "emissiveIntensity": 0.5 })),
        json!({ "type": "script", "module": "flap_bird", "props": { "gravity": 19.0, "flap": 5.4, "goal": 10.0 } }),
        json!({ "type": "light", "color": [1.0, 0.78, 0.35], "intensity": 1.2, "range": 6.0 }),
    ]));

    // pipe pairs: bottom first (it rolls the gap on wrap), then top
    let pipe_mat = json!({ "color": [0.12, 0.58, 0.24], "roughness": 0.5, "pattern": "checker", "patternColor": [0.085, 0.45, 0.17], "patternScale": 5.0, "emissive": [0.03, 0.16, 0.05], "emissiveIntensity": 0.4 });
    let rim_mat = json!({ "color": [0.22, 0.74, 0.34], "roughness": 0.42, "emissive": [0.06, 0.30, 0.10], "emissiveIntensity": 0.9 });
    for k in 0..5usize {
        let x0 = 6.0 + k as f32 * 5.2;
        e.push(ent(&format!("pipe-b-{k}"), &["pipe"], [x0, 0.0, 0.0], [0.0, 0.0, 0.0], [0.95, 4.6, 0.95], vec![
            mesh("box", pipe_mat.clone()),
            json!({ "type": "script", "module": "flap_pipe", "props": { "k": k as f32, "role": "bottom", "speed": 3.3 } }),
        ]));
        e.push(ent(&format!("pipe-t-{k}"), &["pipe"], [x0, 8.0, 0.0], [0.0, 0.0, 0.0], [0.95, 4.6, 0.95], vec![
            mesh("box", pipe_mat.clone()),
            json!({ "type": "script", "module": "flap_pipe", "props": { "k": k as f32, "role": "top", "speed": 3.3 } }),
        ]));
        e.push(ent(&format!("rim-b-{k}"), &["pipe"], [x0, 2.0, 0.0], [0.0, 0.0, 0.0], [1.22, 0.34, 1.22], vec![
            mesh("box", rim_mat.clone()),
            json!({ "type": "script", "module": "flap_pipe", "props": { "k": k as f32, "role": "cap-b", "speed": 3.3 } }),
        ]));
        e.push(ent(&format!("rim-t-{k}"), &["pipe"], [x0, 7.0, 0.0], [0.0, 0.0, 0.0], [1.22, 0.34, 1.22], vec![
            mesh("box", rim_mat.clone()),
            json!({ "type": "script", "module": "flap_pipe", "props": { "k": k as f32, "role": "cap-t", "speed": 3.3 } }),
        ]));
    }

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.040, 0.140, 0.470],
                    "horizon": [0.52, 0.70, 0.90],
                    "bottom": [0.30, 0.45, 0.60],
                    "sunDir": [0.24, 0.27, -0.93],
                    "sunColor": [1.0, 0.90, 0.68],
                    "sunSize": 0.048,
                    "glow": 0.9,
                    "stars": 0.0
                },
                "ambient": { "sky": [0.40, 0.52, 0.75], "ground": [0.25, 0.25, 0.20], "intensity": 0.62 },
                "fog": { "color": [0.56, 0.70, 0.88], "density": 0.0105 },
                "sun": { "color": [1.0, 0.90, 0.72], "intensity": 3.2, "fromSky": true }
            },
            "render": { "exposure": 0.92, "bloom": 0.38, "vignette": 0.35, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const FLAPPY_DIRECTOR: &str = r#"// Sets the initial gap centres for the 5 pipe pairs (each gap is in the "gap:<k>" global).
fn start(ctx) {
    let gaps = [4.3, 5.4, 3.5, 5.9, 4.6];
    for k in 0..5 {
        ctx.gset(ctx.id_of("gap:", k), gaps[k]);
        ctx.gset(ctx.id_of("scored:", k), 0.0);
    }
    ctx.gset("score", 0.0);
}
"#;

pub const FLAPPY_BIRD: &str = r#"// Bird: gravity + flap on jump, collides with pipes, scores when passing them, wins at `goal`.
fn start(ctx) {
    ctx.st_set("vy", 0.0);
    ctx.st_set("done", 0.0);
    ctx.gset("score", 0.0);
    for k in 0..5 {
        ctx.gset(ctx.id_of("scored:", k), 0.0);
    }
}

fn tick(ctx) {
    if ctx.st_num("done", 0.0) > 0.5 { return; }
    let dt = ctx.dt();
    let g = ctx.prop_num("gravity", 19.0);
    let flap_v = ctx.prop_num("flap", 5.4);
    let x = ctx.pos_x();
    let y = ctx.pos_y();
    let vy = ctx.st_num("vy", 0.0) - g * dt;
    if ctx.input("jump") && vy <= 0.6 {
        vy = flap_v;
        ctx.emit("flap");
        ctx.burst_self(4, 1.5, 1.0, 0.95, 0.72);
    }
    let ny = y + vy * dt;
    if ny > 9.2 {
        ny = 9.2;
        if vy > 0.0 { vy = 0.0; }
    }
    if ny < 0.35 {
        ctx.emit("lose");
        ctx.st_set("done", 1.0);
        ctx.burst_self(16, 3.2, 1.0, 0.32, 0.26);
        return;
    }

    let r = 0.32;
    let half_gap = 1.0;
    for k in 0..5 {
        let px = ctx.pos_of_x(ctx.id_of("pipe-b-", k));
        let gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
        if abs(x - px) < 0.45 + r {
            if ny > gap + half_gap - r || ny < gap - half_gap + r {
                ctx.emit("lose");
                ctx.st_set("done", 1.0);
                ctx.burst_self(16, 3.2, 1.0, 0.32, 0.26);
                return;
            }
        }
        let sid = ctx.id_of("scored:", k);
        if px < x && ctx.gnum(sid, 0.0) < 0.5 {
            ctx.gset(sid, 1.0);
            let s = ctx.gadd("score", 1.0);
            ctx.emit("pass");
            ctx.burst_self(8, 2.6, 0.55, 0.95, 0.60);
            ctx.ring_self(0.55, 0.95, 0.62, 1.6);
            if s >= ctx.prop_num("goal", 10.0) {
                ctx.emit("win");
                ctx.st_set("done", 1.0);
                ctx.burst_self(40, 6.5, 1.0, 0.84, 0.38);
                ctx.ring_self(1.0, 0.86, 0.45, 5.0);
                ctx.flash(1.0, 0.92, 0.7, 0.35);
                return;
            }
        }
    }

    ctx.set_pos(x, ny, 0.0);
    ctx.trail(1.0, 0.80, 0.40, 0.26);
    ctx.st_set("vy", vy);
    let tilt = -vy * 0.055;
    if tilt > 0.5 { tilt = 0.5; }
    if tilt < -0.7 { tilt = -0.7; }
    ctx.set_rot(0.0, 0.0, tilt);
}
"#;

pub const FLAPPY_PIPE: &str = r#"// One half of a pipe pair. The bottom half scrolls the pair, rolls a new gap on wrap and
// resets its score flag; the top half mirrors the gap above the bottom pipe.
fn tick(ctx) {
    let dt = ctx.dt();
    let k = ctx.to_i(ctx.prop_num("k", 0.0));
    let speed = ctx.prop_num("speed", 3.3);
    let role = ctx.prop_str("role", "bottom");
    let x = ctx.pos_x() - speed * dt;
    if x < -9.6 {
        x = x + 26.0;
        if role == "bottom" {
            let gap = 2.5 + ctx.rand() * 3.6;
            ctx.gset(ctx.id_of("gap:", k), gap);
            ctx.gset(ctx.id_of("scored:", k), 0.0);
        }
    }
    let gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
    if role == "bottom" {
        ctx.set_pos(x, gap - 1.0 - 2.3, 0.0);
    } else if role == "top" {
        ctx.set_pos(x, gap + 1.0 + 2.3, 0.0);
    } else if role == "cap-b" {
        ctx.set_pos(x, gap - 1.0 - 0.17, 0.0);
    } else {
        ctx.set_pos(x, gap + 1.0 + 0.17, 0.0);
    }
}
"#;

pub const FLAPPY_AUTOPLAY: &str = r#"// Autoplay: flap to hold the bird just below the centre of the next gap.
fn tick(ctx) {
    let bx = ctx.pos_of_x("bird");
    let by = ctx.pos_of_y("bird");
    let best = 999.0;
    let gap = 4.0;
    for k in 0..5 {
        let px = ctx.pos_of_x(ctx.id_of("pipe-b-", k));
        if px > bx - 1.05 {
            let d = px - bx;
            if d < best {
                best = d;
                gap = ctx.gnum(ctx.id_of("gap:", k), 4.0);
            }
        }
    }
    ctx.press("jump", by < gap - 0.30);
}
"#;

pub const FLAPPY_README: &str = r#"# Sky Flap (flappy)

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
"#;


// ===========================================================================
// PHYSICS SANDBOX — "Chain Reaction": crates, bouncy balls, bumpers, shockwave
// landings, explosions, raycast-free but contact-driven VFX. Shows the rigid
// body step: gravity, damping, restitution, friction, momentum exchange.
// ===========================================================================

pub fn physics_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "player",
        "distance": 13.5, "yaw": 0.55, "pitch": 0.46, "fov": 52.0, "sway": 0.08, "smoothing": 4.5
    })]));

    // arena floor: dark lab tiles
    e.push(ent("floor", &["ground", "static"], [0.0, -0.5, 0.0], [0.0, 0.0, 0.0], [17.0, 1.0, 17.0], vec![
        mesh("box", json!({ "color": [0.17, 0.18, 0.24], "roughness": 0.42, "metallic": 0.25, "pattern": "tiles", "patternColor": [0.055, 0.06, 0.09], "patternScale": 0.85 })),
        collider_box(),
        rb("static"),
    ]));
    // walls
    let wall_mat = json!({ "color": [0.23, 0.21, 0.27], "roughness": 0.75, "pattern": "bricks", "patternColor": [0.085, 0.075, 0.11], "patternScale": 1.8 });
    let walls: [(&str, [f32; 3], [f32; 3]); 4] = [
        ("wall-n", [0.0, 0.65, -8.65], [17.8, 1.3, 0.6]),
        ("wall-s", [0.0, 0.65, 8.65], [17.8, 1.3, 0.6]),
        ("wall-w", [-8.65, 0.65, 0.0], [0.6, 1.3, 16.8]),
        ("wall-e", [8.65, 0.65, 0.0], [0.6, 1.3, 16.8]),
    ];
    for (id, p, sc) in walls {
        e.push(ent(id, &["static"], p, [0.0, 0.0, 0.0], sc, vec![mesh("box", wall_mat.clone()), collider_box(), rb("static")]));
    }
    // static sphere bumpers in the corners (elastic, glowing)
    let bumpers: [(&str, [f32; 3], [f32; 3]); 4] = [
        ("bumper-0", [-5.6, 1.0, -5.6], [0.20, 0.72, 1.0]),
        ("bumper-1", [5.6, 1.0, -5.6], [1.0, 0.25, 0.68]),
        ("bumper-2", [-5.6, 1.0, 5.6], [1.0, 0.62, 0.20]),
        ("bumper-3", [5.6, 1.0, 5.6], [0.35, 0.95, 0.55]),
    ];
    for (id, p, col) in bumpers {
        e.push(ent(id, &["bumper", "static"], p, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0], vec![
            mesh("sphere", json!({ "color": col, "roughness": 0.25, "metallic": 0.1, "emissive": col, "emissiveIntensity": 1.3 })),
            json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
            rb("static"),
        ]));
    }

    // crate pyramid (dynamic boxes with friction + damping)
    let crate_mat = json!({ "color": [0.62, 0.42, 0.22], "roughness": 0.72, "pattern": "planks", "patternColor": [0.20, 0.12, 0.055], "patternScale": 2.2 });
    let crates: [(&str, [f32; 3]); 6] = [
        ("crate-0", [-0.86, 0.4, -1.0]), ("crate-1", [0.0, 0.4, -1.0]), ("crate-2", [0.86, 0.4, -1.0]),
        ("crate-3", [-0.43, 1.2, -1.0]), ("crate-4", [0.43, 1.2, -1.0]),
        ("crate-5", [0.0, 2.0, -1.0]),
    ];
    for (id, p) in crates {
        e.push(ent(id, &["crate"], p, [0.0, 0.0, 0.0], [0.8, 0.8, 0.8], vec![
            mesh("box", crate_mat.clone()),
            collider_box(),
            json!({ "type": "rigidbody", "kind": "dynamic", "bounciness": 0.05, "friction": 0.55, "damping": 0.35 }),
            json!({ "type": "script", "module": "phy_crate", "props": {} }),
        ]));
    }
    // loose bouncy balls (very elastic)
    let balls: [(&str, [f32; 3], [f32; 3]); 3] = [
        ("ball-0", [-3.4, 1.2, 2.6], [0.25, 0.85, 1.0]),
        ("ball-1", [3.2, 1.6, 2.9], [1.0, 0.72, 0.25]),
        ("ball-2", [2.9, 1.0, -4.2], [0.72, 0.45, 1.0]),
    ];
    for (id, p, col) in balls {
        e.push(ent(id, &["ball"], p, [0.0, 0.0, 0.0], [0.72, 0.72, 0.72], vec![
            mesh("sphere", json!({ "color": col, "roughness": 0.2, "metallic": 0.1, "emissive": col, "emissiveIntensity": 1.1 })),
            json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
            json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "bounciness": 0.86, "friction": 0.12, "damping": 0.04 }),
            json!({ "type": "script", "module": "phy_bouncy", "props": {} }),
        ]));
    }
    // orbs: three floating over the crate stack, three around the arena
    let orbs: [(f32, f32, f32, bool); 6] = [
        (-0.86, 3.0, -1.0, false), (0.86, 3.0, -1.0, false), (0.0, 3.15, -1.0, true),
        (-4.4, 1.0, 1.6, false), (4.4, 1.0, 1.6, true), (0.0, 1.0, 4.6, false),
    ];
    for (k, (x, y, z, lit)) in orbs.iter().enumerate() {
        e.push(orb_entity(&format!("orb-{k}"), [*x, *y, *z], [1.0, 0.66, 0.24], if *lit { Some([1.0, 0.62, 0.26]) } else { None },
            json!({ "bob": 0.12, "speed": 1.9, "spin": 1.3, "pickup": 1.35 })));
    }
    // goal ring near the south wall
    e.push(goal_entity([0.0, 2.0, 5.9], 2.9, 1.5708, [0.95, 0.55, 0.22], [0.85, 0.36, 0.10],
        json!({ "radius": 2.1, "spin": 0.45, "scale": 2.9, "tilt": 1.5708 })));

    // player: heavy bouncy wrecking ball; hard landings emit a shockwave
    e.push(ent("player", &["player"], [0.0, 0.6, 4.0], [0.0, 0.0, 0.0], [1.1, 1.1, 1.1], vec![
        mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0], "emissive": [0.30, 0.18, 0.06], "emissiveIntensity": 0.4 })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.22, "friction": 0.32, "damping": 0.12 }),
        json!({ "type": "script", "module": "phy_player", "props": { "speed": 6.6, "jump": 9.6, "accel": 14.0 } }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.015, 0.020, 0.075],
                    "horizon": [0.30, 0.14, 0.34],
                    "bottom": [0.020, 0.018, 0.045],
                    "sunDir": [-0.42, 0.34, -0.84],
                    "sunColor": [1.0, 0.56, 0.36],
                    "sunSize": 0.04,
                    "glow": 0.8,
                    "stars": 0.6
                },
                "ambient": { "sky": [0.22, 0.26, 0.48], "ground": [0.14, 0.10, 0.13], "intensity": 0.52 },
                "fog": { "color": [0.16, 0.10, 0.19], "density": 0.0045 },
                "sun": { "color": [1.0, 0.66, 0.46], "intensity": 2.6, "fromSky": true }
            },
            "render": { "exposure": 1.0, "bloom": 0.55, "vignette": 0.45, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const PHYSICS_PLAYER: &str = r#"// Wrecking ball: rolls with WASD, jumps with Space. Every hard landing is a shockwave:
// it pushes nearby rigid bodies (ctx.explode) and spawns ring + sparks + a screen flash.
fn tick(ctx) {
    let speed = ctx.prop_num("speed", 6.6);
    let jump_v = ctx.prop_num("jump", 9.6);
    let accel = ctx.prop_num("accel", 14.0) * ctx.dt();
    let k = if accel > 1.0 { 1.0 } else { accel };

    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);

    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(jump_v);
        ctx.emit("jump");
    }

    // contact info comes straight from the physics step (hit_speed = impact normal speed)
    let hit = ctx.hit_speed();
    if hit > 4.0 && ctx.grounded() {
        let x = ctx.pos_x();
        let y = ctx.pos_y() - 0.45;
        let z = ctx.pos_z();
        ctx.explode(x, y, z, 5.2, 7.0);
        ctx.ring(x, y + 0.12, z, 0.45, 0.85, 1.0, 3.8);
        ctx.burst(x, y + 0.2, z, 24, 5.2, 0.6, 0.86, 1.0);
        ctx.flash(0.50, 0.78, 1.0, 0.26);
        ctx.emit("shockwave");
    }
    ctx.trail(1.0, 0.52, 0.24, 0.30);
}
"#;

pub const PHYSICS_CRATE: &str = r#"// Wooden crate: reports its own impacts from the physics contacts (sparks + ring + thud event).
fn tick(ctx) {
    let hit = ctx.hit_speed();
    if hit > 1.8 {
        let x = ctx.pos_x();
        let y = ctx.pos_y();
        let z = ctx.pos_z();
        ctx.burst(x, y, z, 6, 2.4, 1.0, 0.72, 0.36);
        ctx.ring(x, y, z, 1.0, 0.65, 0.30, 1.15);
        ctx.emit("thud");
    }
}
"#;

pub const PHYSICS_BALL: &str = r#"// Bouncy ball: leaves a glowing trail so its elastic motion reads clearly.
fn tick(ctx) {
    ctx.trail(0.55, 0.88, 1.0, 0.22);
}
"#;

pub const PHYSICS_README: &str = r#"# Chain Reaction (physics sandbox)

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
"#;

// ===========================================================================
// ANIME IDOL — "Hoshino Stage": a chibi anime character built from ~45 procedural
// parts (twin tails, big eyes, sailor dress, ahoge) driven by the native Rust
// `anime_dance` controller: idle sway, wave, spin, jump, blink, tail lag, sparkles.
// (generated by tools/gen_anime.py)
// ===========================================================================

pub fn anime_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("focus", &[], [0.0, 1.75, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![]));
    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "focus",
        "distance": 8.2, "yaw": 0.30, "pitch": 0.12, "fov": 38.0, "sway": 0.05, "smoothing": 3.5
    })]));

    // dance controller (native Rust behaviour)
    e.push(ent("controller", &["controller"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "anime_dance", "props": {} }),
    ]));

    // ---- stage ----
    e.push(ent("stage", &[], [0.0, 0.12, 0.0], [0.0, 0.0, 0.0], [5.6, 0.24, 5.6], vec![
        mesh("cylinder", json!({ "color": [0.20, 0.17, 0.34], "roughness": 0.38, "metallic": 0.15, "pattern": "tiles", "patternColor": [0.085, 0.065, 0.16], "patternScale": 1.2 })),
    ]));
    e.push(ent("stage-rim", &[], [0.0, 0.26, 0.0], [0.0, 0.0, 0.0], [5.6, 0.32, 5.6], vec![
        mesh("torus", json!({ "color": [1.0, 0.45, 0.78], "roughness": 0.3, "emissive": [1.0, 0.32, 0.70], "emissiveIntensity": 1.5 })),
    ]));
    e.push(ent("floor", &[], [0.0, -0.45, 0.0], [0.0, 0.0, 0.0], [34.0, 0.7, 34.0], vec![
        mesh("box", json!({ "color": [0.055, 0.045, 0.11], "roughness": 0.9, "pattern": "tiles", "patternColor": [0.028, 0.022, 0.06], "patternScale": 0.8 })),
    ]));
    // stage lights: warm key, pink fill, cool rim
    let lights: [(&str, [f32; 3], [f32; 3], f32, f32); 3] = [
        ("light-key", [-2.4, 4.4, 3.4], [1.0, 0.88, 0.78], 1.05, 10.0),
        ("light-fill", [3.1, 2.8, 2.3], [1.0, 0.45, 0.82], 0.85, 9.0),
        ("light-rim", [0.0, 3.5, -3.2], [0.42, 0.62, 1.0], 1.25, 9.5),
    ];
    for (id, p, col, inten, rng) in lights {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
            json!({ "type": "light", "color": col, "intensity": inten, "range": rng }),
        ]));
    }
    // floating pastel stars around the stage
    let stars: [(&str, [f32; 3], [f32; 3], [f32; 3]); 6] = [
        ("star-0", [-3.6, 2.2, 1.2], [0.34, 0.46, 0.34], [1.0, 0.62, 0.82]),
        ("star-1", [3.4, 3.0, 0.6], [0.30, 0.42, 0.30], [0.62, 0.86, 1.0]),
        ("star-2", [-2.8, 3.6, -1.6], [0.26, 0.36, 0.26], [1.0, 0.86, 0.5]),
        ("star-3", [2.9, 1.6, 2.2], [0.28, 0.40, 0.28], [1.0, 0.62, 0.82]),
        ("star-4", [0.4, 4.2, -2.4], [0.24, 0.34, 0.24], [0.62, 0.86, 1.0]),
        ("star-5", [-4.4, 1.4, -0.6], [0.22, 0.32, 0.22], [1.0, 0.86, 0.5]),
    ];
    for (id, p, sc, col) in stars {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], sc, vec![
            mesh("octa", json!({ "color": col, "roughness": 0.25, "emissive": col, "emissiveIntensity": 1.9 })),
            json!({ "type": "script", "module": "float", "props": { "amp": 0.24, "speed": 0.9, "spin": 0.55 } }),
        ]));
    }

    // ---- character parts ----
    e.push(ent("shoe-l", &["idol"], [-0.26, 0.33, 0.06], [0.0, 0.0, 0.0], [0.32, 0.18, 0.46], vec![mesh("box", json!({"color": [0.1, 0.12, 0.28], "roughness": 0.35}))]));
    e.push(ent("sock-l", &["idol"], [-0.26, 0.66, 0.0], [0.0, 0.0, 0.0], [0.21, 0.52, 0.21], vec![mesh("cylinder", json!({"color": [0.96, 0.96, 1.0], "roughness": 0.6}))]));
    e.push(ent("leg-l", &["idol"], [-0.26, 0.96, 0.0], [0.0, 0.0, 0.0], [0.2, 0.3, 0.2], vec![mesh("cylinder", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("shoe-r", &["idol"], [0.26, 0.33, 0.06], [0.0, 0.0, 0.0], [0.32, 0.18, 0.46], vec![mesh("box", json!({"color": [0.1, 0.12, 0.28], "roughness": 0.35}))]));
    e.push(ent("sock-r", &["idol"], [0.26, 0.66, 0.0], [0.0, 0.0, 0.0], [0.21, 0.52, 0.21], vec![mesh("cylinder", json!({"color": [0.96, 0.96, 1.0], "roughness": 0.6}))]));
    e.push(ent("leg-r", &["idol"], [0.26, 0.96, 0.0], [0.0, 0.0, 0.0], [0.2, 0.3, 0.2], vec![mesh("cylinder", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("petticoat", &["idol"], [0.0, 1.08, 0.0], [0.0, 0.0, 0.0], [1.34, 0.3, 1.34], vec![mesh("cone", json!({"color": [0.96, 0.96, 1.0], "roughness": 0.6}))]));
    e.push(ent("skirt", &["idol"], [0.0, 1.27, 0.0], [0.0, 0.0, 0.0], [1.48, 0.74, 1.48], vec![mesh("cone", json!({"color": [0.2, 0.42, 0.95], "roughness": 0.5}))]));
    e.push(ent("torso", &["idol"], [0.0, 1.76, 0.0], [0.0, 0.0, 0.0], [0.58, 0.66, 0.46], vec![mesh("cylinder", json!({"color": [0.96, 0.96, 1.0], "roughness": 0.6}))]));
    e.push(ent("collar", &["idol"], [0.0, 2.04, 0.02], [0.0, 0.0, 0.0], [0.76, 0.22, 0.58], vec![mesh("sphere", json!({"color": [0.2, 0.42, 0.95], "roughness": 0.5}))]));
    e.push(ent("ribbon", &["idol"], [0.0, 1.84, 0.27], [0.0, 0.0, 0.0], [0.24, 0.22, 0.12], vec![mesh("octa", json!({"color": [1.0, 0.22, 0.42], "roughness": 0.45, "emissive": [0.4, 0.05, 0.12], "emissiveIntensity": 0.4}))]));
    e.push(ent("ribbon-tail-l", &["idol"], [-0.1, 1.7, 0.27], [0.0, 0.0, 0.35], [0.1, 0.22, 0.06], vec![mesh("box", json!({"color": [1.0, 0.22, 0.42], "roughness": 0.45, "emissive": [0.4, 0.05, 0.12], "emissiveIntensity": 0.4}))]));
    e.push(ent("ribbon-tail-r", &["idol"], [0.1, 1.7, 0.27], [0.0, 0.0, -0.35], [0.1, 0.22, 0.06], vec![mesh("box", json!({"color": [1.0, 0.22, 0.42], "roughness": 0.45, "emissive": [0.4, 0.05, 0.12], "emissiveIntensity": 0.4}))]));
    e.push(ent("neck", &["idol"], [0.0, 2.14, 0.0], [0.0, 0.0, 0.0], [0.16, 0.14, 0.16], vec![mesh("cylinder", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("arm-l", &["idol"], [-0.52, 1.69, 0.02], [0.0, 0.0, 0.0], [0.18, 0.58, 0.18], vec![mesh("cylinder", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("hand-l", &["idol"], [-0.52, 1.37, 0.02], [0.0, 0.0, 0.0], [0.21, 0.21, 0.21], vec![mesh("sphere", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("arm-r", &["idol"], [0.52, 1.69, 0.02], [0.0, 0.0, 0.0], [0.18, 0.58, 0.18], vec![mesh("cylinder", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("hand-r", &["idol"], [0.52, 1.37, 0.02], [0.0, 0.0, 0.0], [0.21, 0.21, 0.21], vec![mesh("sphere", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("head", &["idol"], [0.0, 2.68, 0.0], [0.0, 0.0, 0.0], [1.22, 1.16, 1.12], vec![mesh("sphere", json!({"color": [1.0, 0.87, 0.8], "roughness": 0.55}))]));
    e.push(ent("hair-back", &["idol"], [0.0, 2.76, -0.1], [0.0, 0.0, 0.0], [1.4, 1.32, 1.26], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("bang-c", &["idol"], [0.0, 3.1, 0.4], [0.0, 0.0, 0.0], [0.92, 0.46, 0.46], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("bang-l", &["idol"], [-0.42, 2.98, 0.38], [0.0, 0.0, 0.0], [0.56, 0.6, 0.42], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("bang-r", &["idol"], [0.42, 2.98, 0.38], [0.0, 0.0, 0.0], [0.56, 0.6, 0.42], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("sidelock-l", &["idol"], [-0.66, 2.46, 0.16], [0.0, 0.0, 0.0], [0.3, 0.88, 0.38], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("sidelock-r", &["idol"], [0.66, 2.46, 0.16], [0.0, 0.0, 0.0], [0.3, 0.88, 0.38], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("ahoge", &["idol"], [0.06, 3.42, 0.04], [0.0, 0.0, -0.45], [0.16, 0.44, 0.16], vec![mesh("cone", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("tail-l0", &["idol"], [-0.86, 2.9, -0.12], [0.0, 0.0, 0.0], [0.44, 0.5, 0.44], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("tail-l1", &["idol"], [-1.0, 2.48, -0.14], [0.0, 0.0, 0.0], [0.46, 0.54, 0.44], vec![mesh("sphere", json!({"color": [1.0, 0.62, 0.78], "roughness": 0.45, "emissive": [0.22, 0.1, 0.16], "emissiveIntensity": 0.35}))]));
    e.push(ent("tail-l2", &["idol"], [-0.96, 2.04, -0.1], [0.0, 0.0, 0.0], [0.36, 0.48, 0.36], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("tie-l", &["idol"], [-0.8, 3.1, -0.08], [0.0, 0.0, 0.0], [0.2, 0.2, 0.2], vec![mesh("octa", json!({"color": [1.0, 0.82, 0.3], "roughness": 0.35, "emissive": [0.5, 0.35, 0.08], "emissiveIntensity": 0.5}))]));
    e.push(ent("tail-r0", &["idol"], [0.86, 2.9, -0.12], [0.0, 0.0, 0.0], [0.44, 0.5, 0.44], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("tail-r1", &["idol"], [1.0, 2.48, -0.14], [0.0, 0.0, 0.0], [0.46, 0.54, 0.44], vec![mesh("sphere", json!({"color": [1.0, 0.62, 0.78], "roughness": 0.45, "emissive": [0.22, 0.1, 0.16], "emissiveIntensity": 0.35}))]));
    e.push(ent("tail-r2", &["idol"], [0.96, 2.04, -0.1], [0.0, 0.0, 0.0], [0.36, 0.48, 0.36], vec![mesh("sphere", json!({"color": [1.0, 0.46, 0.66], "roughness": 0.45, "emissive": [0.2, 0.07, 0.12], "emissiveIntensity": 0.35}))]));
    e.push(ent("tie-r", &["idol"], [0.8, 3.1, -0.08], [0.0, 0.0, 0.0], [0.2, 0.2, 0.2], vec![mesh("octa", json!({"color": [1.0, 0.82, 0.3], "roughness": 0.35, "emissive": [0.5, 0.35, 0.08], "emissiveIntensity": 0.5}))]));
    e.push(ent("eye-l", &["idol"], [-0.3, 2.66, 0.5], [0.0, 0.0, 0.0], [0.34, 0.44, 0.16], vec![mesh("sphere", json!({"color": [0.07, 0.09, 0.3], "roughness": 0.3}))]));
    e.push(ent("iris-l", &["idol"], [-0.3, 2.64, 0.535], [0.0, 0.0, 0.0], [0.22, 0.3, 0.12], vec![mesh("sphere", json!({"color": [0.22, 0.58, 1.0], "roughness": 0.25, "emissive": [0.1, 0.38, 0.85], "emissiveIntensity": 0.9}))]));
    e.push(ent("hl-l1", &["idol"], [-0.24, 2.74, 0.575], [0.0, 0.0, 0.0], [0.09, 0.11, 0.06], vec![mesh("sphere", json!({"color": [1.0, 1.0, 1.0], "roughness": 0.2, "emissive": [1.0, 1.0, 1.0], "emissiveIntensity": 1.6}))]));
    e.push(ent("hl-l2", &["idol"], [-0.35, 2.56, 0.575], [0.0, 0.0, 0.0], [0.05, 0.06, 0.04], vec![mesh("sphere", json!({"color": [1.0, 1.0, 1.0], "roughness": 0.2, "emissive": [1.0, 1.0, 1.0], "emissiveIntensity": 1.6}))]));
    e.push(ent("blush-l", &["idol"], [-0.46, 2.5, 0.44], [0.0, 0.0, 0.0], [0.18, 0.085, 0.08], vec![mesh("sphere", json!({"color": [1.0, 0.55, 0.62], "roughness": 0.6, "emissive": [0.5, 0.2, 0.25], "emissiveIntensity": 0.3}))]));
    e.push(ent("eye-r", &["idol"], [0.3, 2.66, 0.5], [0.0, 0.0, 0.0], [0.34, 0.44, 0.16], vec![mesh("sphere", json!({"color": [0.07, 0.09, 0.3], "roughness": 0.3}))]));
    e.push(ent("iris-r", &["idol"], [0.3, 2.64, 0.535], [0.0, 0.0, 0.0], [0.22, 0.3, 0.12], vec![mesh("sphere", json!({"color": [0.22, 0.58, 1.0], "roughness": 0.25, "emissive": [0.1, 0.38, 0.85], "emissiveIntensity": 0.9}))]));
    e.push(ent("hl-r1", &["idol"], [0.24, 2.74, 0.575], [0.0, 0.0, 0.0], [0.09, 0.11, 0.06], vec![mesh("sphere", json!({"color": [1.0, 1.0, 1.0], "roughness": 0.2, "emissive": [1.0, 1.0, 1.0], "emissiveIntensity": 1.6}))]));
    e.push(ent("hl-r2", &["idol"], [0.35, 2.56, 0.575], [0.0, 0.0, 0.0], [0.05, 0.06, 0.04], vec![mesh("sphere", json!({"color": [1.0, 1.0, 1.0], "roughness": 0.2, "emissive": [1.0, 1.0, 1.0], "emissiveIntensity": 1.6}))]));
    e.push(ent("blush-r", &["idol"], [0.46, 2.5, 0.44], [0.0, 0.0, 0.0], [0.18, 0.085, 0.08], vec![mesh("sphere", json!({"color": [1.0, 0.55, 0.62], "roughness": 0.6, "emissive": [0.5, 0.2, 0.25], "emissiveIntensity": 0.3}))]));
    e.push(ent("mouth", &["idol"], [0.0, 2.44, 0.52], [0.0, 0.0, 0.0], [0.15, 0.075, 0.06], vec![mesh("sphere", json!({"color": [0.9, 0.4, 0.5], "roughness": 0.5}))]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.04, 0.03, 0.13],
                    "horizon": [0.78, 0.32, 0.50],
                    "bottom": [0.06, 0.04, 0.10],
                    "sunDir": [-0.35, 0.28, -0.90],
                    "sunColor": [1.0, 0.62, 0.66],
                    "sunSize": 0.05,
                    "glow": 0.9,
                    "stars": 0.75
                },
                "ambient": { "sky": [0.34, 0.30, 0.56], "ground": [0.24, 0.16, 0.24], "intensity": 0.52 },
                "fog": { "color": [0.40, 0.22, 0.36], "density": 0.006 },
                "sun": { "color": [1.0, 0.72, 0.78], "intensity": 1.6, "fromSky": true }
            },
            "render": { "exposure": 0.88, "bloom": 0.46, "vignette": 0.42, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const ANIME_README: &str = r#"# Hoshino Stage (anime idol showcase)

A chibi anime character built entirely from procedural primitives (45 parts: twin tails,
big eyes with highlights and blush, sailor dress, ribbon, ahoge) and animated by the
native Rust `anime_dance` controller (`src/native.rs`).

The 8-second loop: idle sway -> wave -> 360 spin -> jump -> sway, with constant blink,
twin-tail pendulum lag, skirt flare, beat sparkles, shockwave rings and a soft screen flash.

```
aether validate .
aether shot . --out frame.png --seq 0,45,90,150,190,215 --width 1280 --height 720
aether run .
```
"#;


// ===========================================================================
// SHOWCASE — "Model Showcase": Unity/Godot-style demo scene with high-quality
// glTF assets that MOVE: skinned Fox (Survey/Run/Walk clips), CesiumMan walk,
// PBR DamagedHelmet turntable, our robot + duck + trees.
// ===========================================================================

pub fn showcase_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("focus", &[], [0.0, 1.55, 0.2], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![]));
    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "focus",
        "distance": 14.6, "yaw": 0.22, "pitch": 0.21, "fov": 46.0, "sway": 0.10, "smoothing": 3.0
    })]));

    // ---- stage ----
    e.push(ent("ground", &[], [0.0, -0.35, 0.0], [0.0, 0.0, 0.0], [70.0, 0.7, 70.0], vec![
        mesh("box", json!({ "color": [0.045, 0.045, 0.085], "roughness": 0.85, "pattern": "tiles", "patternColor": [0.022, 0.022, 0.045], "patternScale": 0.7 })),
    ]));
    e.push(ent("plaza", &[], [0.0, 0.04, 0.0], [0.0, 0.0, 0.0], [17.5, 0.1, 17.5], vec![
        mesh("cylinder", json!({ "color": [0.115, 0.105, 0.175], "roughness": 0.32, "metallic": 0.25, "pattern": "tiles", "patternColor": [0.045, 0.04, 0.085], "patternScale": 0.55 })),
    ]));
    e.push(ent("plaza-ring", &[], [0.0, 0.015, 0.0], [0.0, 0.0, 0.0], [18.5, 0.1, 18.5], vec![
        mesh("cylinder", json!({ "color": [0.30, 0.62, 0.95], "roughness": 0.3, "emissive": [0.25, 0.62, 1.0], "emissiveIntensity": 1.3 })),
    ]));

    // ---- pedestals ----
    let ped = json!({ "color": [0.34, 0.31, 0.36], "roughness": 0.6, "metallic": 0.15, "pattern": "bricks", "patternColor": [0.16, 0.145, 0.19], "patternScale": 2.4 });
    let peds: [(&str, [f32; 3], [f32; 3]); 3] = [
        ("ped-helmet", [-4.4, 0.45, -1.2], [2.7, 0.9, 2.7]),
        ("ped-robot", [0.0, 0.45, -2.7], [2.5, 0.9, 2.5]),
        ("ped-duck", [4.3, 0.45, -1.5], [2.3, 0.9, 2.3]),
    ];
    for (id, p, sc) in peds {
        e.push(ent(id, &["static"], p, [0.0, 0.0, 0.0], sc, vec![mesh("box", ped.clone())]));
    }

    // ---- hero assets ----
    // PBR DamagedHelmet on a turntable
    e.push(ent("helmet", &["model"], [-4.4, 2.12, -1.2], [0.0, 0.0, 0.0], [1.35, 1.35, 1.35], vec![
        mesh("model:assets/damaged_helmet.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.07, "speed": 1.1, "spin": 0.45 } }),
    ]));
    // our robot + duck
    e.push(ent("robot", &["model"], [0.0, 0.9, -2.7], [0.0, 0.0, 0.0], [1.12, 1.12, 1.12], vec![
        mesh("model:assets/robot.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.05, "speed": 1.3, "spin": 0.35 } }),
        json!({ "type": "light", "color": [1.0, 0.62, 0.25], "intensity": 1.4, "range": 7.0 }),
    ]));
    e.push(ent("duck", &["model"], [4.3, 0.80, -1.5], [0.0, 0.0, 0.0], [1.1, 1.1, 1.1], vec![
        mesh("model:assets/duck.glb", json!({ "color": [1.0, 1.0, 1.0] })),
        json!({ "type": "script", "module": "float", "props": { "amp": 0.04, "speed": 1.0, "spin": 0.4 } }),
    ]));
    // skinned Fox: runs around the plaza, switches clips (Survey / Run / Walk)
    e.push(ent("fox", &["model"], [3.9, 0.0, 0.0], [0.0, 3.14159, 0.0], [0.033, 0.033, 0.033], vec![
        mesh("model:assets/fox.glb", json!({ "color": [1.0, 1.0, 1.0], "animation": "Run", "animSpeed": 1.15 })),
        json!({ "type": "script", "module": "showcase", "props": {} }),
    ]));
    // skinned CesiumMan: walks back and forth in front of the stage
    e.push(ent("walker", &["model"], [0.0, 0.62, 3.6], [0.0, 1.5708, 0.0], [1.55, 1.55, 1.55], vec![
        mesh("model:assets/cesium_man.glb", json!({ "color": [1.0, 1.0, 1.0], "animSpeed": 1.0 })),
        json!({ "type": "script", "module": "walker", "props": {} }),
    ]));
    // trees around the plaza
    let trees: [(&str, [f32; 3], f32); 5] = [
        ("tree-0", [-8.6, 0.0, -6.4], 1.5), ("tree-1", [8.4, 0.0, -6.8], 1.35), ("tree-2", [-9.4, 0.0, 5.6], 1.25),
        ("tree-3", [9.2, 0.0, 5.2], 1.45), ("tree-4", [-2.0, 0.0, -8.8], 1.2),
    ];
    for (id, p, sc) in trees {
        e.push(ent(id, &["model"], p, [0.0, 0.0, 0.0], [sc, sc, sc], vec![
            mesh("model:assets/tree.obj", json!({ "color": [1.0, 1.0, 1.0] })),
        ]));
    }

    // ---- stage lights ----
    let lights: [(&str, [f32; 3], [f32; 3], f32, f32); 3] = [
        ("light-key", [-5.5, 7.5, 6.5], [1.0, 0.86, 0.74], 1.15, 20.0),
        ("light-fill", [6.5, 5.0, 4.5], [1.0, 0.50, 0.82], 0.85, 17.0),
        ("light-rim", [0.0, 6.5, -8.0], [0.45, 0.65, 1.0], 1.3, 17.0),
    ];
    for (id, p, col, inten, rng) in lights {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
            json!({ "type": "light", "color": col, "intensity": inten, "range": rng }),
        ]));
    }

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.030, 0.035, 0.120],
                    "horizon": [0.62, 0.28, 0.42],
                    "bottom": [0.040, 0.030, 0.080],
                    "sunDir": [-0.40, 0.30, -0.86],
                    "sunColor": [1.0, 0.60, 0.55],
                    "sunSize": 0.045,
                    "glow": 0.8,
                    "stars": 0.6
                },
                "ambient": { "sky": [0.30, 0.30, 0.55], "ground": [0.20, 0.14, 0.20], "intensity": 0.55 },
                "fog": { "color": [0.35, 0.20, 0.32], "density": 0.004 },
                "sun": { "color": [1.0, 0.68, 0.66], "intensity": 1.8, "fromSky": true }
            },
            "render": { "exposure": 0.90, "bloom": 0.46, "vignette": 0.42, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const SHOWCASE_FOX: &str = r#"// Fox: circles the plaza, switching glTF animation clips (Survey / Run / Walk) on a 14 s cycle.
fn tick(ctx) {
    let ct = ctx.st_num("ct", 0.0) + ctx.dt();
    if ct >= 14.0 { ct = 0.0; }
    ctx.st_set("ct", ct);
    let mode = if ct < 2.6 { 0.0 } else if ct < 8.8 { 1.0 } else { 2.0 };
    if mode != ctx.st_num("mode", -1.0) {
        ctx.st_set("mode", mode);
        if mode == 0.0 { ctx.play_anim("Survey"); ctx.anim_speed(1.0); }
        if mode == 1.0 { ctx.play_anim("Run"); ctx.anim_speed(1.15); }
        if mode == 2.0 { ctx.play_anim("Walk"); ctx.anim_speed(1.0); }
    }
    let moving = if mode == 0.0 { 0.0 } else if mode == 1.0 { 2.3 } else { 0.9 };
    let a = ctx.st_num("ang", 0.6) + moving * ctx.dt() / 3.9;
    ctx.st_set("ang", a);
    let r = 3.9;
    ctx.set_pos(a.cos() * r, 0.0, a.sin() * r);
    ctx.set_rot(0.0, 3.14159 - a, 0.0);
    if mode == 1.0 {
        ctx.burst(ctx.pos_x() - a.cos() * 0.30, 0.30, ctx.pos_z() - a.sin() * 0.30, 1, 0.5, 1.0, 0.55, 0.25);
    }
    let mname = if mode == 0.0 { "SURVEY" } else if mode == 1.0 { "RUN" } else { "WALK" };
    ctx.hud_rect(18.0, 16.0, 356.0, 76.0, 0.03, 0.04, 0.10, 0.58);
    ctx.hud_text(32.0, 28.0, 24.0, "MODEL SHOWCASE", 1.0, 0.86, 0.92, 1.0);
    ctx.hud_text(32.0, 64.0, 15.0, "FOX CLIP: " + mname, 0.72, 0.90, 1.0, 1.0);
}
"#;

pub const SHOWCASE_WALKER: &str = r#"// CesiumMan: walks back and forth in front of the stage (looping glTF skeletal clip).
fn tick(ctx) {
    let t = ctx.time();
    let x = (t * 0.55).sin() * 3.0;
    let dir = (t * 0.55).cos();
    ctx.set_pos(x, 0.62, 3.6);
    if dir >= 0.0 { ctx.set_rot(0.0, 1.5708, 0.0); } else { ctx.set_rot(0.0, -1.5708, 0.0); }
    ctx.trail(0.55, 0.75, 1.0, 0.16);
}
"#;

pub const SHOWCASE_README: &str = r#"# Model Showcase (assets that move)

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
"#;


// ===========================================================================
// ARENA — "Iron Arena": sword-wielding skinned hero vs shadow drones.
// Exercises: bone attachment (sword in the right hand), smooth camera + shake,
// attack arc + hit detection via in_radius, knockback, waves, HUD, SFX, VFX.
// ===========================================================================

pub fn arena_scene() -> Value {
    let mut e: Vec<Value> = vec![];

    e.push(ent("camera", &["camera"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![json!({
        "type": "camera", "kind": "orbit", "target": "hero",
        "distance": 8.8, "yaw": 0.30, "pitch": 0.36, "fov": 50.0, "sway": 0.03, "smoothing": 5.5
    })]));

    // ---- arena ----
    e.push(ent("ground", &["ground", "static"], [0.0, -0.40, 0.0], [0.0, 0.0, 0.0], [70.0, 0.8, 70.0], vec![
        mesh("box", json!({ "color": [0.035, 0.032, 0.06], "roughness": 0.9, "pattern": "tiles", "patternColor": [0.018, 0.016, 0.032], "patternScale": 0.7 })),
        collider_box(),
        rb("static"),
    ]));
    e.push(ent("arena-floor", &[], [0.0, 0.02, 0.0], [0.0, 0.0, 0.0], [15.6, 0.1, 15.6], vec![
        mesh("cylinder", json!({ "color": [0.135, 0.12, 0.19], "roughness": 0.32, "metallic": 0.25, "pattern": "tiles", "patternColor": [0.045, 0.04, 0.08], "patternScale": 0.5 })),
    ]));
    e.push(ent("arena-rim", &[], [0.0, 0.004, 0.0], [0.0, 0.0, 0.0], [16.9, 0.05, 16.9], vec![
        mesh("cylinder", json!({ "color": [0.85, 0.25, 0.45], "roughness": 0.3, "emissive": [0.95, 0.22, 0.45], "emissiveIntensity": 1.35 })),
    ]));
    // pylons with floating crystals at the four corners
    let pylon = json!({ "color": [0.22, 0.19, 0.26], "roughness": 0.8, "pattern": "bricks", "patternColor": [0.08, 0.07, 0.11], "patternScale": 2.2 });
    let corners: [(f32, f32); 4] = [(-7.0, -7.0), (7.0, -7.0), (-7.0, 7.0), (7.0, 7.0)];
    for (k, (x, z)) in corners.iter().enumerate() {
        e.push(ent(&format!("pylon-{k}"), &[], [*x, 1.6, *z], [0.0, 0.0, 0.0], [1.0, 3.2, 1.0], vec![
            mesh("cylinder", pylon.clone()),
        ]));
        e.push(ent(&format!("pylon-crystal-{k}"), &[], [*x, 3.75, *z], [0.0, 0.0, 0.0], [0.6, 0.9, 0.6], vec![
            mesh("octa", json!({ "color": [1.0, 0.35, 0.5], "roughness": 0.25, "emissive": [1.0, 0.28, 0.45], "emissiveIntensity": 1.8 })),
            json!({ "type": "script", "module": "float", "props": { "amp": 0.12, "speed": 1.2, "spin": 0.9 } }),
        ]));
    }
    // stage lights
    let lights: [(&str, [f32; 3], [f32; 3], f32, f32); 3] = [
        ("light-key", [-4.5, 7.0, 5.5], [1.0, 0.86, 0.76], 1.35, 19.0),
        ("light-fill", [5.5, 5.0, 4.5], [0.72, 0.48, 1.0], 1.0, 17.0),
        ("light-rim", [0.0, 6.2, -6.5], [0.42, 0.78, 1.0], 1.45, 17.0),
    ];
    for (id, p, col, inten, rng) in lights {
        e.push(ent(id, &[], p, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
            json!({ "type": "light", "color": col, "intensity": inten, "range": rng }),
        ]));
    }

    // ---- hero: skinned figure + sword attached to the right-hand bone ----
    e.push(ent("hero", &["player", "hero"], [0.0, 0.85, 0.0], [0.0, 0.0, 0.0], [1.55, 1.55, 1.55], vec![
        mesh("model:assets/hero.glb", json!({ "color": [1.0, 1.0, 1.0], "animation": "anim0", "animSpeed": 1.1 })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "bounciness": 0.0, "friction": 0.25, "damping": 0.1 }),
        json!({ "type": "script", "module": "arena_hero", "props": { "speed": 6.4, "accel": 16.0, "attack_cd": 0.38, "swing": 0.30, "range": 2.8 } }),
        json!({ "type": "light", "color": [0.50, 0.72, 1.0], "intensity": 1.25, "range": 7.5 }),
    ]));
    e.push(ent("sword", &["weapon"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.75, 1.75, 1.75], vec![
        json!({ "type": "mesh", "shape": "model:assets/sword.glb", "material": { "color": [1.0, 1.0, 1.0] }, "attachTo": "hero", "attachBone": "Skeleton_arm_joint_R__3_" }),
    ]));

    // ---- shadow drones (pool of 6, activated in two waves) ----
    for k in 0..6 {
        e.push(json!({
            "id": format!("drone-{k}"),
            "tags": ["enemy"],
            "active": false,
            "transform": { "position": [0.0, 1.0, 0.0], "rotation": [0.0, 0.0, 0.0], "scale": [1.0, 1.35, 1.0] },
            "components": [
                mesh("octa", json!({ "color": [1.0, 0.28, 0.22], "roughness": 0.25, "emissive": [1.0, 0.20, 0.14], "emissiveIntensity": 1.7 })),
                json!({ "type": "script", "module": "arena_drone", "props": { "speed": 1.95 } }),
            ]
        }));
    }

    // ---- director + autoplay ----
    e.push(ent("director", &["director"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "arena_director", "props": {} }),
    ]));
    e.push(ent("autoplay", &["autoplay"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "arena_autoplay", "props": {} }),
    ]));

    json!({
        "meta": {
            "environment": {
                "sky": {
                    "top": [0.020, 0.022, 0.065],
                    "horizon": [0.24, 0.10, 0.22],
                    "bottom": [0.020, 0.018, 0.040],
                    "sunDir": [-0.35, 0.35, -0.86],
                    "sunColor": [1.0, 0.50, 0.55],
                    "sunSize": 0.04,
                    "glow": 0.6,
                    "stars": 0.7
                },
                "ambient": { "sky": [0.24, 0.22, 0.40], "ground": [0.14, 0.10, 0.14], "intensity": 0.50 },
                "fog": { "color": [0.10, 0.06, 0.12], "density": 0.006 },
                "sun": { "color": [1.0, 0.60, 0.62], "intensity": 1.5, "fromSky": true }
            },
            "render": { "exposure": 0.95, "bloom": 0.55, "vignette": 0.45, "fog": 1.0 },
            "gravity": 22.0
        },
        "entities": e
    })
}

pub const ARENA_HERO: &str = r#"// Sword hero: WASD to move (turns smoothly to face travel), Space to jump, J/K/E to slash.
// The sword is a separate model attached to the right-hand bone; the attack drives its local rotation
// with a smoothstep arc, spawns slash VFX and hits drones inside the forward radius.
fn tick(ctx) {
    let dt = ctx.dt();
    let speed = ctx.prop_num("speed", 6.2);
    let accel = ctx.prop_num("accel", 16.0) * dt;
    let k = if accel > 1.0 { 1.0 } else { accel };
    let ix = ctx.input_axis("left", "right");
    let iz = ctx.input_axis("forward", "back");
    ctx.set_vel_x(ctx.vel_x() + (ix * speed - ctx.vel_x()) * k);
    ctx.set_vel_z(ctx.vel_z() + (iz * speed - ctx.vel_z()) * k);
    if ctx.input("jump") && ctx.grounded() {
        ctx.set_vel_y(9.4);
        ctx.emit("jump");
        ctx.sfx("jump");
    }

    let hx = ctx.pos_x();
    let hy = ctx.pos_y();
    let hz = ctx.pos_z();
    let vx = ctx.vel_x();
    let vz = ctx.vel_z();
    let spd = sqrt(vx * vx + vz * vz);
    let pi = 3.14159265;

    // keep the hero inside the arena
    let rr = sqrt(hx * hx + hz * hz);
    if rr > 6.4 {
        ctx.set_pos(hx / rr * 6.4, hy, hz / rr * 6.4);
        ctx.set_vel_x(0.0);
        ctx.set_vel_z(0.0);
    }

    // smooth facing (model forward = +Z)
    let face = ctx.st_num("face", 0.0);
    if spd > 0.4 {
        let target = atan2(vx, vz);
        let d = target - face;
        if d > pi { d = d - 2.0 * pi; }
        if d < -pi { d = d + 2.0 * pi; }
        let tk = if dt * 12.0 > 1.0 { 1.0 } else { dt * 12.0 };
        face = face + d * tk;
        ctx.st_set("face", face);
    }
    ctx.set_rot(0.0, face, 0.0);

    // walk cycle speeds up with movement, settles to a slow idle sway when standing
    if spd > 0.5 { ctx.anim_speed(1.3); } else { ctx.anim_speed(0.25); }

    // ---- attack ----
    let cd = ctx.st_num("cd", 0.0) - dt;
    let atk = ctx.st_num("atk", 0.0);
    let dur = ctx.prop_num("swing", 0.30);
    let swing_id = ctx.st_num("swing_id", 0.0);
    let atk_new = atk;
    if ctx.input("attack") && cd <= 0.0 && atk <= 0.0 {
        atk_new = dur;
        swing_id = swing_id + 1.0;
        ctx.st_set("swing_id", swing_id);
        ctx.gset("swing", swing_id);
        ctx.st_set("hit_done", 0.0);
        ctx.sfx("whoosh");
        // small forward lunge
        ctx.set_vel_x(ctx.vel_x() + sin(face) * 2.2);
        ctx.set_vel_z(ctx.vel_z() + cos(face) * 2.2);
    }
    if atk_new > 0.0 {
        let p = 1.0 - atk_new / dur;
        let e = p * p * (3.0 - 2.0 * p);
        let ang = -1.05 + e * 3.0;
        ctx.set_rot_of("sword", 0.25, 0.0, ang);
        let fx = hx + sin(face) * 1.05;
        let fz = hz + cos(face) * 1.05;
        if p > 0.18 && p < 0.85 {
            // glowing slash trail in front of the hero
            ctx.burst(fx, hy + 0.25, fz, 1, 0.35, 0.45, 0.86, 1.0);
        }
        if p >= 0.42 && ctx.st_num("hit_done", 0.0) < 0.5 {
            ctx.st_set("hit_done", 1.0);
            ctx.ring(fx, hy + 0.1, fz, 0.45, 0.85, 1.0, 2.8);
            ctx.burst(fx, hy + 0.25, fz, 16, 4.8, 0.55, 0.88, 1.0);
            let rng = ctx.prop_num("range", 2.7);
            let hit_any = false;
            for id2 in ctx.in_radius(hx, hy, hz, rng, "enemy") {
                let hp = ctx.gnum("hp:" + id2, 0.0);
                if hp > 0.0 && ctx.gnum("hitmark:" + id2, 0.0) != swing_id {
                    ctx.gset("hitmark:" + id2, swing_id);
                    ctx.gadd("hp:" + id2, -1.0);
                    hit_any = true;
                }
            }
            if hit_any {
                ctx.shake(0.65);
                ctx.sfx("brick");
                ctx.flash(0.55, 0.85, 1.0, 0.16);
                ctx.emit("slash_hit");
            }
        }
        atk_new = atk_new - dt;
        if atk_new <= 0.0 {
            atk_new = 0.0;
        }
    }
    if atk_new <= 0.0 {
        // resting guard pose: sword held up and slightly forward
        ctx.set_rot_of("sword", 0.15, 0.0, 0.55);
    }
    ctx.st_set("cd", cd);
    ctx.st_set("atk", atk_new);

    // ---- contact damage from drones ----
    let inv = ctx.st_num("inv", 0.0) - dt;
    ctx.st_set("inv", inv);
    if inv <= 0.0 {
        let near = ctx.in_radius(hx, hy, hz, 1.15, "enemy");
        if near.len() > 0 {
            let hp = ctx.gadd("hp", -1.0);
            ctx.st_set("inv", 1.15);
            ctx.shake(0.9);
            ctx.flash(1.0, 0.25, 0.20, 0.30);
            ctx.sfx("hit");
            ctx.burst(hx, hy, hz, 14, 3.5, 1.0, 0.35, 0.28);
            let e0 = near[0];
            let dx = hx - ctx.pos_of_x(e0);
            let dz = hz - ctx.pos_of_z(e0);
            let l = sqrt(dx * dx + dz * dz) + 0.001;
            ctx.set_vel_x(ctx.vel_x() + dx / l * 5.5);
            ctx.set_vel_z(ctx.vel_z() + dz / l * 5.5);
            ctx.emit("hurt");
            if hp <= 0.0 { ctx.emit("lose"); }
        }
    }
}
"#;

pub const ARENA_DRONE: &str = r#"// Shadow drone: chases the hero, gets knocked back and flashes when slashed.
fn start(ctx) {
    let id = ctx.self_id();
    let sx = ctx.gnum("sx:" + id, 4.0);
    let sz = ctx.gnum("sz:" + id, 0.0);
    ctx.set_pos(sx, 1.0, sz);
    ctx.st_set("vx", 0.0);
    ctx.st_set("vz", 0.0);
    ctx.st_set("flash", 0.0);
    ctx.st_set("ph", sx * 0.7 + sz * 0.4);
    ctx.st_set("last_hp", ctx.gnum("hp:" + id, 2.0));
}

fn tick(ctx) {
    let id = ctx.self_id();
    let dt = ctx.dt();
    let t = ctx.time();
    let hp = ctx.gnum("hp:" + id, 0.0);
    if hp <= 0.0 {
        ctx.burst_self(18, 4.2, 1.0, 0.42, 0.28);
        ctx.ring_self(1.0, 0.45, 0.30, 2.2);
        ctx.sfx("explode");
        ctx.shake(0.45);
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("kills", 1.0);
        ctx.gadd("score", 10.0);
        ctx.emit("kill");
        return;
    }
    let x = ctx.pos_x();
    let z = ctx.pos_z();
    let vx = ctx.st_num("vx", 0.0);
    let vz = ctx.st_num("vz", 0.0);
    let last = ctx.st_num("last_hp", hp);
    if hp < last {
        ctx.st_set("last_hp", hp);
        ctx.st_set("flash", 0.16);
        let hx = ctx.pos_of_x("hero");
        let hz = ctx.pos_of_z("hero");
        let dx = x - hx;
        let dz = z - hz;
        let l = sqrt(dx * dx + dz * dz) + 0.001;
        vx = vx + dx / l * 9.5;
        vz = vz + dz / l * 9.5;
        ctx.burst_self(8, 3.0, 1.0, 0.75, 0.45);
    }
    // chase the hero
    let hx = ctx.pos_of_x("hero");
    let hz = ctx.pos_of_z("hero");
    let dx = hx - x;
    let dz = hz - z;
    let d = sqrt(dx * dx + dz * dz) + 0.001;
    let sp = ctx.prop_num("speed", 1.95);
    if d > 1.15 {
        let kk = if dt * 3.0 > 1.0 { 1.0 } else { dt * 3.0 };
        vx = vx + (dx / d * sp - vx) * kk;
        vz = vz + (dz / d * sp - vz) * kk;
    } else {
        let kk = if dt * 4.0 > 1.0 { 1.0 } else { dt * 4.0 };
        vx = vx * (1.0 - kk);
        vz = vz * (1.0 - kk);
    }
    let nx = x + vx * dt;
    let nz = z + vz * dt;
    let rr = sqrt(nx * nx + nz * nz);
    if rr > 6.9 {
        nx = nx / rr * 6.9;
        nz = nz / rr * 6.9;
        vx = 0.0;
        vz = 0.0;
    }
    ctx.st_set("vx", vx);
    ctx.st_set("vz", vz);
    let ph = ctx.st_num("ph", 0.0);
    ctx.set_pos(nx, 1.0 + (t * 3.0 + ph).sin() * 0.14, nz);
    ctx.set_rot(0.0, t * 2.4 + ph, 0.0);
    let fl = ctx.st_num("flash", 0.0) - dt;
    ctx.st_set("flash", fl);
    if fl > 0.0 {
        ctx.set_emissive(1.0, 0.92, 0.65);
    } else {
        ctx.set_emissive(1.0, 0.20, 0.14);
    }
    let s = if fl > 0.0 { 1.25 } else { 1.0 };
    ctx.set_scale(s, 1.35 * s, s);
}
"#;

pub const ARENA_DIRECTOR: &str = r#"// Spawns shadow drones in two waves of three, tracks HP/score, decides win/lose, draws the HUD.
fn start(ctx) {
    ctx.gset("hp", 8.0);
    ctx.gset("score", 0.0);
    ctx.gset("kills", 0.0);
    ctx.gset("alive", 0.0);
    ctx.gset("spawned", 0.0);
    ctx.gset("swing", 0.0);
    ctx.st_set("timer", 1.0);
    ctx.st_set("banner", 0.0);
    ctx.st_set("won", 0.0);
    ctx.st_set("lost", 0.0);
}

fn tick(ctx) {
    let dt = ctx.dt();
    let hp = ctx.gnum("hp", 8.0);
    let score = ctx.gnum("score", 0.0);
    let kills = ctx.gnum("kills", 0.0);
    let alive = ctx.gnum("alive", 0.0);
    let spawned = ctx.gnum("spawned", 0.0);
    let won = ctx.st_num("won", 0.0);
    let lost = ctx.st_num("lost", 0.0);

    // HUD
    ctx.hud_rect(16.0, 14.0, 620.0, 46.0, 0.03, 0.03, 0.08, 0.62);
    ctx.hud_text(28.0, 27.0, 18.0, "HP " + ctx.to_i(hp) + "   SCORE " + ctx.to_i(score) + "   ENEMIES " + ctx.to_i(6.0 - kills), 1.0, 0.86, 0.62, 1.0);
    let banner = ctx.st_num("banner", 0.0) - dt;
    ctx.st_set("banner", banner);
    if banner > 0.0 {
        ctx.hud_text_c(640.0, 110.0, 40.0, "WAVE " + ctx.to_i(spawned / 3.0), 1.0, 0.72, 0.55, 1.0);
    }

    if hp <= 0.0 {
        if lost < 0.5 {
            ctx.st_set("lost", 1.0);
            ctx.sfx("lose");
            ctx.emit("lose");
        }
        ctx.hud_text_c(640.0, 300.0, 56.0, "DEFEATED", 1.0, 0.35, 0.32, 1.0);
        return;
    }
    if spawned >= 6.0 && alive <= 0.0 {
        if won < 0.5 {
            ctx.st_set("won", 1.0);
            ctx.sfx("win");
            ctx.emit("win");
            ctx.ring(ctx.pos_of_x("hero"), 1.0, ctx.pos_of_z("hero"), 0.5, 0.9, 1.0, 6.5);
            ctx.burst(ctx.pos_of_x("hero"), 1.2, ctx.pos_of_z("hero"), 40, 6.5, 1.0, 0.85, 0.45);
            ctx.flash(1.0, 0.90, 0.65, 0.35);
        }
        ctx.hud_text_c(640.0, 300.0, 56.0, "VICTORY", 0.55, 1.0, 0.75, 1.0);
        return;
    }
    if won > 0.5 { return; }

    let timer = ctx.st_num("timer", 0.0) - dt;
    if alive <= 0.0 && spawned < 6.0 && timer <= 0.0 {
        let pts = [[5.2, 0.0], [-5.2, 0.0], [0.0, 5.2], [0.0, -5.2], [3.8, 3.8], [-3.8, -3.8]];
        let i = 0;
        while i < 3 && spawned < 6.0 {
            let idx = ctx.to_i(ctx.gnum("spawned", 0.0));
            let p = pts[idx];
            let id = ctx.id_of("drone-", idx);
            ctx.gset("sx:" + id, p[0]);
            ctx.gset("sz:" + id, p[1]);
            ctx.gset("hp:" + id, 2.0);
            ctx.gset("hitmark:" + id, 0.0);
            ctx.gadd("alive", 1.0);
            ctx.set_active(id, true);
            ctx.gadd("spawned", 1.0);
            i = i + 1;
        }
        ctx.st_set("banner", 1.4);
        ctx.st_set("timer", 2.5);
        ctx.sfx("wave");
    } else if timer > 0.0 {
        ctx.st_set("timer", timer);
    }
}
"#;

pub const ARENA_AUTOPLAY: &str = r#"// Autoplay: walk to the nearest drone and slash it when in range.
fn tick(ctx) {
    let hx = ctx.pos_of_x("hero");
    let hz = ctx.pos_of_z("hero");
    let best = 999.0;
    let tx = hx;
    let tz = hz;
    let found = false;
    for id in ctx.find_all("enemy") {
        if ctx.active(id) && ctx.gnum("hp:" + id, 0.0) > 0.0 {
            let dx = ctx.pos_of_x(id) - hx;
            let dz = ctx.pos_of_z(id) - hz;
            let d = sqrt(dx * dx + dz * dz);
            if d < best {
                best = d;
                tx = ctx.pos_of_x(id);
                tz = ctx.pos_of_z(id);
                found = true;
            }
        }
    }
    if !found {
        ctx.press("left", false);
        ctx.press("right", false);
        ctx.press("forward", false);
        ctx.press("back", false);
        ctx.press("attack", false);
        return;
    }
    let dx = tx - hx;
    let dz = tz - hz;
    ctx.press("right", dx > 0.35);
    ctx.press("left", dx < -0.35);
    ctx.press("back", dz > 0.35);
    ctx.press("forward", dz < -0.35);
    ctx.press("attack", best < 2.15);
}
"#;

pub const ARENA_README: &str = r#"# Iron Arena (sword hero action)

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
"#;
