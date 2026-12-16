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
        mesh("sphere", json!({ "color": [1.0, 0.46, 0.14], "roughness": 0.28, "metallic": 0.1, "emissive": [0.9, 0.32, 0.08], "emissiveIntensity": 1.1, "pattern": "stripes", "patternColor": [1.0, 0.72, 0.35], "patternScale": 3.0 })),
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
        mesh("box", json!({ "color": [0.085, 0.080, 0.110], "roughness": 0.78, "metallic": 0.05, "pattern": "checker", "patternColor": [0.060, 0.056, 0.080], "patternScale": 13.0 })),
        collider_box(),
        rb("static"),
    ]));
    // outer walls
    let stone = json!({ "color": [0.16, 0.145, 0.18], "roughness": 0.86, "pattern": "checker", "patternColor": [0.105, 0.095, 0.125], "patternScale": 7.0 });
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
            mesh("box", json!({ "color": [0.20, 0.17, 0.20], "roughness": 0.88, "pattern": "stripes", "patternColor": [0.13, 0.11, 0.14], "patternScale": 4.0 })),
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
        mesh("sphere", json!({ "color": [0.34, 0.46, 0.82], "roughness": 0.28, "metallic": 0.45, "pattern": "stripes", "patternColor": [0.72, 0.80, 1.0], "patternScale": 3.0 })),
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
                "fog": { "color": [0.014, 0.012, 0.030], "density": 0.026 },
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
        mesh("cylinder", json!({ "color": [0.37, 0.34, 0.31], "roughness": 0.8, "pattern": "checker", "patternColor": [0.30, 0.275, 0.25], "patternScale": 5.0 })),
    ]));
    // pedestals + imported models
    let stone = json!({ "color": [0.46, 0.42, 0.38], "roughness": 0.8, "pattern": "checker", "patternColor": [0.36, 0.33, 0.30], "patternScale": 3.0 });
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
    let curb = json!({ "color": [0.33, 0.30, 0.275], "roughness": 0.82, "pattern": "checker", "patternColor": [0.25, 0.23, 0.21], "patternScale": 7.0 });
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
            mesh("box", json!({ "color": [0.40, 0.335, 0.235], "roughness": 0.86, "pattern": "checker", "patternColor": [0.345, 0.285, 0.20], "patternScale": 6.0 })),
        ]));
    }
    // spawn rune at the road start
    e.push(ent("spawn-rune", &[], [-12.4, 0.08, 0.0], [0.0, 0.0, 0.0], [1.9, 0.16, 1.9], vec![
        mesh("cylinder", json!({ "color": [0.85, 0.30, 0.25], "roughness": 0.5, "emissive": [0.85, 0.16, 0.12], "emissiveIntensity": 1.6 })),
    ]));
    // base crystal at the road end
    e.push(ent("base-pad", &[], [11.7, 0.1, 0.4], [0.0, 0.0, 0.0], [2.6, 0.2, 2.6], vec![
        mesh("cylinder", json!({ "color": [0.27, 0.25, 0.24], "roughness": 0.8, "pattern": "checker", "patternColor": [0.21, 0.195, 0.19], "patternScale": 3.0 })),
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
                json!({ "type": "script", "module": "tower", "props": { "range": 5.8, "dmg": 13.0, "rate": 1.5 } }),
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
                mesh("sphere", json!({ "color": [0.95, 0.22, 0.18], "roughness": 0.4, "emissive": [0.85, 0.10, 0.08], "emissiveIntensity": 1.2 })),
                json!({ "type": "script", "module": "enemy", "props": { "speed": 1.75, "reward": 10.0 } }),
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
        json!({ "type": "script", "module": "director", "props": {} }),
    ]));
    e.push(ent("autoplay", &["autoplay"], [0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 1.0, 1.0], vec![
        json!({ "type": "script", "module": "autoplay", "props": {} }),
    ]));

    // hero: rolls around and builds towers on pads
    e.push(ent("player", &["player"], [0.0, 0.5, 8.8], [0.0, 0.0, 0.0], [0.9, 0.9, 0.9], vec![
        mesh("sphere", json!({ "color": [1.0, 0.40, 0.22], "roughness": 0.30, "metallic": 0.05, "pattern": "stripes", "patternColor": [1.0, 0.70, 0.45], "patternScale": 3.0 })),
        json!({ "type": "collider", "shape": "sphere", "radius": 0.5 }),
        json!({ "type": "rigidbody", "kind": "dynamic", "radius": 0.5, "gravityScale": 1.0, "bounciness": 0.0 }),
        json!({ "type": "script", "module": "player", "props": { "speed": 6.2, "jump": 9.4, "accel": 16.0, "cost": 20.0 } }),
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
        ctx.set_active(id, false);
        ctx.gadd("alive", -1.0);
        ctx.gadd("kills", 1.0);
        ctx.gadd("gold", ctx.prop_num("reward", 10.0));
        ctx.emit("kill");
        return;
    }
    let wpi = ctx.to_i(ctx.st_num("wp", 1.0));
    if wpi >= path.len() {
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
- `behaviours/director.rhai` runs the waves through the shared blackboard (`ctx.gset/gnum/gadd`).
- `behaviours/enemy.rhai` walks pooled enemies along the waypoints; `behaviours/tower.rhai` auto-fires.
- `behaviours/autoplay.rhai` is a built-in bot: `aether bot .` or MCP `critic_play` uses it to verify the game.

```
aether validate .
aether bot .
aether shot . --out shot.png --ticks 0
aether run .
```
"#;
