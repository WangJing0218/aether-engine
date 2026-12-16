//! Deterministic behaviour scripting on Rhai. Scripts are plain files in
//! `behaviours/<module>.rhai` exposing `fn tick(ctx, state)` (and optionally
//! `fn start(ctx, state)`). `ctx` is the engine API, `state` a per-entity map
//! that persists across ticks.
#![allow(dead_code)]

use rhai::{Dynamic, Engine, Map};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Immediate-mode HUD command (virtual 720p pixel coordinates, origin top-left).
#[derive(Clone, Debug)]
pub enum HudCmd {
    Rect { x: f32, y: f32, w: f32, h: f32, color: [f32; 4] },
    Text { x: f32, y: f32, px: f32, text: String, color: [f32; 4] },
}

/// Deterministic GPU particle spawned by scripts through `ctx.burst* / ctx.ring* / ctx.trail`.
/// `kind`: 0 = soft glow dot, 1 = expanding shockwave ring.
#[derive(Clone, Debug)]
pub struct Particle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub size_end: f32,
    pub color: [f32; 3],
    pub gravity: f32,
    pub drag: f32,
    pub kind: u8,
}

/// Static collision world snapshot shared with scripts for raycasts.
#[derive(Clone, Default)]
pub struct RayWorld {
    /// Static boxes: (center, half extents).
    pub boxes: Vec<([f32; 3], [f32; 3])>,
    /// Static spheres: (center, radius).
    pub spheres: Vec<([f32; 3], f32)>,
    /// Dynamic bodies: (entity index, shape).
    pub bodies: Vec<(usize, crate::physics::Shape)>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SimEvent {
    pub tick: i64,
    pub name: String,
    pub value: Option<String>,
}

/// Mutable snapshot of the world handed to a script for one call.
pub struct WorldBuf {
    pub ids: Vec<String>,
    pub tags: Vec<Vec<String>>,
    pub pos: Vec<[f32; 3]>,
    pub vel: Vec<[f32; 3]>,
    pub rot: Vec<[f32; 3]>,
    pub scale: Vec<[f32; 3]>,
    pub active: Vec<bool>,
    pub grounded: Vec<bool>,
    pub emissive: Vec<Option<[f32; 3]>>,
    pub tick: i64,
    pub dt: f32,
    pub time: f32,
    pub input: HashMap<String, bool>,
    pub props: Map,
    pub state: Map,
    /// Shared game blackboard: every script reads/writes the same key-value store
    /// (gold, lives, "hp:enemy-3", ...). Persisted in the simulation, so deterministic.
    pub globals: BTreeMap<String, f64>,
    pub me: usize,
    pub events: Vec<SimEvent>,
    pub particles: Vec<Particle>,
    /// Contact info from the previous physics step (for hit_speed / hit_normal / hit_other).
    pub hit_count: i64,
    pub hit_speed: f64,
    pub hit_normal: [f64; 3],
    pub hit_other: String,
    /// Result of the last ctx.raycast call.
    pub ray_id: String,
    pub ray_t: f64,
    pub ray_normal: [f64; 3],
    /// Screen flash request: rgb + strength.
    pub flash: [f32; 4],
    /// Per-entity inverse mass (0 = not a dynamic body).
    pub inv_mass: Vec<f32>,
    pub ray_world: Arc<RayWorld>,
    /// HUD commands queued this tick.
    pub hud: Vec<HudCmd>,
    /// Sound effect names triggered this tick.
    pub audio: Vec<String>,
    /// Animation control for this script's own entity.
    pub anim_name: String,
    pub anim_reset: bool,
    pub anim_speed: f32,
    pub anim_blend_dur: f32,
    /// Camera shake request (0..2).
    pub shake: f32,
    pub rng: u64,
    pub logs: Vec<String>,
}

impl WorldBuf {
    fn find(&self, key: &str) -> Option<usize> {
        (0..self.ids.len()).find(|&i| self.ids[i] == key || self.tags[i].iter().any(|t| t == key))
    }
    fn find_all(&self, key: &str) -> Vec<usize> {
        (0..self.ids.len()).filter(|&i| self.ids[i] == key || self.tags[i].iter().any(|t| t == key)).collect()
    }
    fn spawn_burst(&mut self, center: [f32; 3], count: i64, speed: f64, color: [f32; 3]) {
        let n = count.clamp(0, 64);
        for _ in 0..n {
            let a = self.next_rand() * std::f64::consts::TAU;
            let z = self.next_rand() * 2.0 - 1.0;
            let rr = (1.0 - z * z).max(0.0).sqrt();
            let s = speed * (0.35 + 0.65 * self.next_rand());
            let v = [rr * a.cos() * s, z * s * 0.85 + speed * 0.25, rr * a.sin() * s];
            let life = 0.38 + 0.34 * self.next_rand();
            let size = 0.085 + 0.10 * self.next_rand();
            self.particles.push(Particle {
                pos: center,
                vel: [v[0] as f32, v[1] as f32, v[2] as f32],
                life: life as f32,
                max_life: life as f32,
                size: size as f32,
                size_end: size as f32 * 0.25,
                color,
                gravity: 5.0,
                drag: 1.6,
                kind: 0,
            });
        }
        if self.particles.len() > 700 {
            let drop = self.particles.len() - 700;
            self.particles.drain(0..drop);
        }
    }

    fn spawn_ring(&mut self, center: [f32; 3], radius: f32, color: [f32; 3]) {
        self.particles.push(Particle {
            pos: center,
            vel: [0.0, 0.0, 0.0],
            life: 0.42,
            max_life: 0.42,
            size: 0.25,
            size_end: radius.max(0.3),
            color,
            gravity: 0.0,
            drag: 0.0,
            kind: 1,
        });
        if self.particles.len() > 700 {
            let drop = self.particles.len() - 700;
            self.particles.drain(0..drop);
        }
    }

    fn spawn_trail(&mut self, center: [f32; 3], color: [f32; 3], size: f32) {
        let jx = (self.next_rand() - 0.5) as f32 * 0.3;
        let jy = (self.next_rand() - 0.5) as f32 * 0.3;
        let jz = (self.next_rand() - 0.5) as f32 * 0.3;
        self.particles.push(Particle {
            pos: center,
            vel: [jx, jy, jz],
            life: 0.34,
            max_life: 0.34,
            size: size.max(0.02),
            size_end: size * 0.15,
            color,
            gravity: 0.0,
            drag: 2.5,
            kind: 0,
        });
        if self.particles.len() > 700 {
            let drop = self.particles.len() - 700;
            self.particles.drain(0..drop);
        }
    }

    fn next_rand(&mut self) -> f64 {
        // xorshift64* — deterministic across platforms
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        let v = x.wrapping_mul(0x2545F4914F6CDD1D);
        ((v >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

#[derive(Clone)]
pub struct Ctx(pub Arc<Mutex<WorldBuf>>);

impl Ctx {
    fn with<R>(&self, f: impl FnOnce(&mut WorldBuf) -> R) -> R {
        let mut g = self.0.lock().unwrap();
        f(&mut g)
    }
}

fn as_f64(d: &Dynamic) -> Option<f64> {
    if let Ok(v) = d.as_float() {
        Some(v)
    } else if let Ok(v) = d.as_int() {
        Some(v as f64)
    } else {
        None
    }
}

fn dyn_to_json(d: &Dynamic) -> serde_json::Value {
    if let Ok(b) = d.as_bool() {
        return serde_json::Value::Bool(b);
    }
    if let Some(v) = as_f64(d) {
        return serde_json::json!(v);
    }
    if let Ok(s) = d.clone().into_string() {
        return serde_json::Value::String(s);
    }
    if let Some(arr) = d.clone().try_cast::<rhai::Array>() {
        return serde_json::Value::Array(arr.iter().map(dyn_to_json).collect());
    }
    if let Some(m) = d.clone().try_cast::<Map>() {
        let mut o = serde_json::Map::new();
        for (k, v) in m.iter() {
            o.insert(k.to_string(), dyn_to_json(v));
        }
        return serde_json::Value::Object(o);
    }
    serde_json::Value::Null
}

pub fn json_to_dyn(v: &serde_json::Value) -> Dynamic {
    match v {
        serde_json::Value::Null => Dynamic::UNIT,
        serde_json::Value::Bool(b) => Dynamic::from(*b),
        serde_json::Value::Number(n) => Dynamic::from(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::String(s) => Dynamic::from(s.clone()),
        serde_json::Value::Array(a) => {
            let arr: rhai::Array = a.iter().map(json_to_dyn).collect();
            Dynamic::from(arr)
        }
        serde_json::Value::Object(o) => {
            let mut m = Map::new();
            for (k, val) in o {
                m.insert(k.as_str().into(), json_to_dyn(val));
            }
            Dynamic::from(m)
        }
    }
}

pub fn dyn_to_json_pub(d: &Dynamic) -> serde_json::Value {
    dyn_to_json(d)
}

pub fn build_engine() -> Engine {
    let mut engine = Engine::new();
    apply_limits(&mut engine);
    engine.set_max_string_size(100_000);
    engine.set_max_array_size(10_000);
    engine.set_max_map_size(2_000);
    engine.on_print(|_| {});
    engine.register_type_with_name::<Ctx>("Ctx");

    // --- self ---
    engine.register_fn("self_id", |ctx: &mut Ctx| -> String { ctx.with(|w| w.ids[w.me].clone()) });
    engine.register_fn("tick", |ctx: &mut Ctx| -> i64 { ctx.with(|w| w.tick) });
    engine.register_fn("time", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.time as f64) });
    engine.register_fn("dt", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.dt as f64) });
    engine.register_fn("pos_x", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.pos[w.me][0] as f64) });
    engine.register_fn("pos_y", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.pos[w.me][1] as f64) });
    engine.register_fn("pos_z", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.pos[w.me][2] as f64) });
    engine.register_fn("vel_x", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.vel[w.me][0] as f64) });
    engine.register_fn("vel_y", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.vel[w.me][1] as f64) });
    engine.register_fn("vel_z", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.vel[w.me][2] as f64) });
    engine.register_fn("grounded", |ctx: &mut Ctx| -> bool { ctx.with(|w| w.grounded[w.me]) });
    engine.register_fn("grounded_of", |ctx: &mut Ctx, key: &str| -> bool {
        ctx.with(|w| w.find(key).map(|i| w.grounded[i]).unwrap_or(false))
    });
    engine.register_fn("set_pos", |ctx: &mut Ctx, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.pos[me] = [x as f32, y as f32, z as f32];
        })
    });
    engine.register_fn("set_vel", |ctx: &mut Ctx, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.vel[me] = [x as f32, y as f32, z as f32];
        })
    });
    engine.register_fn("set_vel_x", |ctx: &mut Ctx, x: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.vel[me][0] = x as f32;
        })
    });
    engine.register_fn("set_vel_z", |ctx: &mut Ctx, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.vel[me][2] = z as f32;
        })
    });
    engine.register_fn("set_vel_y", |ctx: &mut Ctx, y: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.vel[me][1] = y as f32;
        })
    });
    engine.register_fn("add_vel", |ctx: &mut Ctx, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.vel[me][0] += x as f32;
            w.vel[me][1] += y as f32;
            w.vel[me][2] += z as f32;
        })
    });
    engine.register_fn("set_rot", |ctx: &mut Ctx, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.rot[me] = [x as f32, y as f32, z as f32];
        })
    });
    engine.register_fn("set_scale", |ctx: &mut Ctx, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.scale[me] = [x as f32, y as f32, z as f32];
        })
    });
    engine.register_fn("set_emissive", |ctx: &mut Ctx, r: f64, g: f64, b: f64| {
        ctx.with(|w| {
            let me = w.me;
            w.emissive[me] = Some([r as f32, g as f32, b as f32]);
        })
    });

    // --- input ---
    engine.register_fn("input", |ctx: &mut Ctx, name: &str| -> bool {
        ctx.with(|w| *w.input.get(name).unwrap_or(&false))
    });
    engine.register_fn("input_axis", |ctx: &mut Ctx, neg: &str, pos: &str| -> f64 {
        ctx.with(|w| {
            let a = *w.input.get(neg).unwrap_or(&false);
            let b = *w.input.get(pos).unwrap_or(&false);
            (b as i32 - a as i32) as f64
        })
    });

    // --- world queries ---
    engine.register_fn("find", |ctx: &mut Ctx, key: &str| -> String {
        ctx.with(|w| w.find(key).map(|i| w.ids[i].clone()).unwrap_or_default())
    });
    engine.register_fn("find_all", |ctx: &mut Ctx, key: &str| -> rhai::Array {
        ctx.with(|w| w.find_all(key).iter().map(|&i| Dynamic::from(w.ids[i].clone())).collect())
    });
    engine.register_fn("active", |ctx: &mut Ctx, key: &str| -> bool {
        ctx.with(|w| w.find(key).map(|i| w.active[i]).unwrap_or(false))
    });
    engine.register_fn("set_active", |ctx: &mut Ctx, key: &str, on: bool| {
        ctx.with(|w| {
            if let Some(i) = w.find(key) {
                w.active[i] = on;
            }
        })
    });
    engine.register_fn("set_emissive_of", |ctx: &mut Ctx, key: &str, r: f64, g: f64, b: f64| {
        ctx.with(|w| {
            if let Some(i) = w.find(key) {
                w.emissive[i] = Some([r as f32, g as f32, b as f32]);
            }
        })
    });
    engine.register_fn("set_rot_of", |ctx: &mut Ctx, key: &str, x: f64, y: f64, z: f64| {
        ctx.with(|w| {
            if let Some(i) = w.find(key) {
                w.rot[i] = [x as f32, y as f32, z as f32];
            }
        })
    });
    engine.register_fn("pos_of_x", |ctx: &mut Ctx, key: &str| -> f64 {
        ctx.with(|w| w.find(key).map(|i| w.pos[i][0] as f64).unwrap_or(0.0))
    });
    engine.register_fn("pos_of_y", |ctx: &mut Ctx, key: &str| -> f64 {
        ctx.with(|w| w.find(key).map(|i| w.pos[i][1] as f64).unwrap_or(0.0))
    });
    engine.register_fn("pos_of_z", |ctx: &mut Ctx, key: &str| -> f64 {
        ctx.with(|w| w.find(key).map(|i| w.pos[i][2] as f64).unwrap_or(0.0))
    });
    engine.register_fn("dist_to", |ctx: &mut Ctx, key: &str| -> f64 {
        ctx.with(|w| {
            w.find(key).map(|i| {
                let a = w.pos[w.me];
                let b = w.pos[i];
                let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) as f64).sqrt()
            }).unwrap_or(f64::INFINITY)
        })
    });
    engine.register_fn("dist", |ctx: &mut Ctx, a: &str, b: &str| -> f64 {
        ctx.with(|w| match (w.find(a), w.find(b)) {
            (Some(i), Some(j)) => {
                let p = w.pos[i];
                let q = w.pos[j];
                let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
                ((d[0] * d[0] + d[1] * d[1] + d[2] * d[2]) as f64).sqrt()
            }
            _ => f64::INFINITY,
        })
    });
    engine.register_fn("count_active", |ctx: &mut Ctx, key: &str| -> i64 {
        ctx.with(|w| w.find_all(key).iter().filter(|&&i| w.active[i]).count() as i64)
    });
    engine.register_fn("count_total", |ctx: &mut Ctx, key: &str| -> i64 {
        ctx.with(|w| w.find_all(key).len() as i64)
    });
    engine.register_fn("rand", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.next_rand()) });

    // --- persistent per-entity state ---
    engine.register_fn("st_num", |ctx: &mut Ctx, key: &str, default: f64| -> f64 {
        ctx.with(|w| w.state.get(key).and_then(as_f64).unwrap_or(default))
    });
    engine.register_fn("st_set", |ctx: &mut Ctx, key: &str, v: f64| {
        ctx.with(|w| {
            w.state.insert(key.into(), Dynamic::from(v));
        })
    });
    engine.register_fn("st_add", |ctx: &mut Ctx, key: &str, delta: f64| -> f64 {
        ctx.with(|w| {
            let cur = w.state.get(key).and_then(as_f64).unwrap_or(0.0);
            let next = cur + delta;
            w.state.insert(key.into(), Dynamic::from(next));
            next
        })
    });
    engine.register_fn("st_has", |ctx: &mut Ctx, key: &str| -> bool { ctx.with(|w| w.state.contains_key(key)) });

    // --- shared blackboard (cross-entity game state) ---
    engine.register_fn("gnum", |ctx: &mut Ctx, key: &str, default: f64| -> f64 {
        ctx.with(|w| *w.globals.get(key).unwrap_or(&default))
    });
    engine.register_fn("gset", |ctx: &mut Ctx, key: &str, v: f64| {
        ctx.with(|w| {
            w.globals.insert(key.to_string(), v);
        })
    });
    engine.register_fn("gadd", |ctx: &mut Ctx, key: &str, delta: f64| -> f64 {
        ctx.with(|w| {
            let e = w.globals.entry(key.to_string()).or_insert(0.0);
            *e += delta;
            *e
        })
    });
    engine.register_fn("ghas", |ctx: &mut Ctx, key: &str| -> bool { ctx.with(|w| w.globals.contains_key(key)) });

    // --- input injection (used by project autoplay scripts) ---
    engine.register_fn("press", |ctx: &mut Ctx, action: &str, down: bool| {
        ctx.with(|w| {
            w.input.insert(action.to_string(), down);
        })
    });

    // --- particles ---
    engine.register_fn("burst", |ctx: &mut Ctx, x: f64, y: f64, z: f64, count: i64, speed: f64, r: f64, g: f64, b: f64| {
        ctx.with(|w| w.spawn_burst([x as f32, y as f32, z as f32], count, speed, [r as f32, g as f32, b as f32]))
    });
    engine.register_fn("burst_self", |ctx: &mut Ctx, count: i64, speed: f64, r: f64, g: f64, b: f64| {
        ctx.with(|w| {
            let p = w.pos[w.me];
            w.spawn_burst(p, count, speed, [r as f32, g as f32, b as f32])
        })
    });
    engine.register_fn("ring", |ctx: &mut Ctx, x: f64, y: f64, z: f64, r: f64, g: f64, b: f64, radius: f64| {
        ctx.with(|w| w.spawn_ring([x as f32, y as f32, z as f32], radius as f32, [r as f32, g as f32, b as f32]))
    });
    engine.register_fn("ring_self", |ctx: &mut Ctx, r: f64, g: f64, b: f64, radius: f64| {
        ctx.with(|w| {
            let p = w.pos[w.me];
            w.spawn_ring(p, radius as f32, [r as f32, g as f32, b as f32])
        })
    });
    engine.register_fn("trail", |ctx: &mut Ctx, r: f64, g: f64, b: f64, size: f64| {
        ctx.with(|w| {
            let p = w.pos[w.me];
            w.spawn_trail(p, [r as f32, g as f32, b as f32], size as f32)
        })
    });
    engine.register_fn("flash", |ctx: &mut Ctx, r: f64, g: f64, b: f64, strength: f64| {
        ctx.with(|w| {
            w.flash[0] = r as f32;
            w.flash[1] = g as f32;
            w.flash[2] = b as f32;
            w.flash[3] = (w.flash[3]).max(strength as f32).min(1.0);
        })
    });

    // --- HUD (immediate mode, virtual 720p canvas, origin top-left) ---
    engine.register_fn("hud_rect", |ctx: &mut Ctx, x: f64, y: f64, w: f64, h: f64, r: f64, g: f64, b: f64, a: f64| {
        ctx.with(|wb| wb.hud.push(HudCmd::Rect { x: x as f32, y: y as f32, w: w as f32, h: h as f32, color: [r as f32, g as f32, b as f32, a as f32] }))
    });
    engine.register_fn("hud_text", |ctx: &mut Ctx, x: f64, y: f64, px: f64, text: &str, r: f64, g: f64, b: f64, a: f64| {
        ctx.with(|wb| wb.hud.push(HudCmd::Text { x: x as f32, y: y as f32, px: px as f32, text: text.to_string(), color: [r as f32, g as f32, b as f32, a as f32] }))
    });
    engine.register_fn("hud_text_c", |ctx: &mut Ctx, cx: f64, y: f64, px: f64, text: &str, r: f64, g: f64, b: f64, a: f64| {
        ctx.with(|wb| {
            let width = text.chars().count() as f32 * 6.0 * (px as f32 / 7.0);
            wb.hud.push(HudCmd::Text { x: cx as f32 - width * 0.5, y: y as f32, px: px as f32, text: text.to_string(), color: [r as f32, g as f32, b as f32, a as f32] })
        })
    });
    engine.register_fn("hud_bar", |ctx: &mut Ctx, x: f64, y: f64, w: f64, h: f64, frac: f64, r: f64, g: f64, b: f64| {
        ctx.with(|wb| {
            wb.hud.push(HudCmd::Rect { x: x as f32, y: y as f32, w: w as f32, h: h as f32, color: [0.04, 0.05, 0.10, 0.65] });
            let f = (frac as f32).clamp(0.0, 1.0);
            wb.hud.push(HudCmd::Rect { x: x as f32, y: y as f32, w: w as f32 * f, h: h as f32, color: [r as f32, g as f32, b as f32, 1.0] });
        })
    });

    // --- audio ---
    engine.register_fn("sfx", |ctx: &mut Ctx, name: &str| {
        ctx.with(|w| w.audio.push(name.to_string()))
    });

    // --- skeletal animation ---
    engine.register_fn("play_anim", |ctx: &mut Ctx, name: &str| {
        ctx.with(|w| {
            w.anim_name = name.to_string();
            w.anim_reset = true;
        })
    });
    engine.register_fn("anim_speed", |ctx: &mut Ctx, x: f64| {
        ctx.with(|w| w.anim_speed = x as f32)
    });
    engine.register_fn("anim_blend", |ctx: &mut Ctx, sec: f64| {
        ctx.with(|w| w.anim_blend_dur = (sec as f32).clamp(0.0, 2.0))
    });
    engine.register_fn("shake", |ctx: &mut Ctx, amount: f64| {
        ctx.with(|w| {
            let a = amount as f32;
            if a > w.shake {
                w.shake = a.min(2.0);
            }
        })
    });

    // --- physics queries & impulses ---
    engine.register_fn("hit_count", |ctx: &mut Ctx| -> i64 { ctx.with(|w| w.hit_count) });
    engine.register_fn("hit_speed", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.hit_speed) });
    engine.register_fn("hit_normal_x", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.hit_normal[0]) });
    engine.register_fn("hit_normal_y", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.hit_normal[1]) });
    engine.register_fn("hit_normal_z", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.hit_normal[2]) });
    engine.register_fn("hit_other", |ctx: &mut Ctx| -> String { ctx.with(|w| w.hit_other.clone()) });
    engine.register_fn("raycast", |ctx: &mut Ctx, ox: f64, oy: f64, oz: f64, dx: f64, dy: f64, dz: f64, maxd: f64| -> f64 {
        ctx.with(|w| {
            let o = [ox as f32, oy as f32, oz as f32];
            let d = crate::math::normalize([dx as f32, dy as f32, dz as f32]);
            let maxd = maxd as f32;
            let mut best = maxd;
            let mut hit_id: Option<usize> = None;
            let mut hit_n = [0.0f32; 3];
            for (c, h) in &w.ray_world.boxes {
                let mn = [c[0] - h[0], c[1] - h[1], c[2] - h[2]];
                let mx = [c[0] + h[0], c[1] + h[1], c[2] + h[2]];
                if let Some(t) = crate::physics::ray_aabb(o, d, mn, mx) {
                    if t < best {
                        best = t;
                        hit_id = None;
                        let p = crate::math::add(o, crate::math::mul(d, t));
                        // approximate normal from which face was hit
                        let mut n = [0.0f32; 3];
                        let mut m = f32::MAX;
                        for k in 0..3 {
                            let dl = (p[k] - mn[k]).abs();
                            let dr = (p[k] - mx[k]).abs();
                            let dd = dl.min(dr);
                            if dd < m {
                                m = dd;
                                n = [0.0; 3];
                                n[k] = if dl < dr { -1.0 } else { 1.0 };
                            }
                        }
                        hit_n = n;
                    }
                }
            }
            for (c, r) in &w.ray_world.spheres {
                if let Some(t) = crate::physics::ray_sphere(o, d, *c, *r) {
                    if t < best {
                        best = t;
                        hit_id = None;
                        let p = crate::math::add(o, crate::math::mul(d, t));
                        hit_n = crate::math::normalize(crate::math::sub(p, *c));
                    }
                }
            }
            for (ei, shape) in &w.ray_world.bodies {
                if !w.active[*ei] {
                    continue;
                }
                if let Some(t) = crate::physics::ray_shape(o, d, shape, w.pos[*ei]) {
                    if t < best {
                        best = t;
                        hit_id = Some(*ei);
                        let p = crate::math::add(o, crate::math::mul(d, t));
                        hit_n = crate::math::normalize(crate::math::sub(p, w.pos[*ei]));
                    }
                }
            }
            w.ray_t = best as f64;
            w.ray_id = hit_id.map(|i| w.ids[i].clone()).unwrap_or_default();
            w.ray_normal = [hit_n[0] as f64, hit_n[1] as f64, hit_n[2] as f64];
            w.ray_t
        })
    });
    engine.register_fn("ray_id", |ctx: &mut Ctx| -> String { ctx.with(|w| w.ray_id.clone()) });
    engine.register_fn("ray_normal_x", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.ray_normal[0]) });
    engine.register_fn("ray_normal_y", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.ray_normal[1]) });
    engine.register_fn("ray_normal_z", |ctx: &mut Ctx| -> f64 { ctx.with(|w| w.ray_normal[2]) });
    engine.register_fn("in_radius", |ctx: &mut Ctx, x: f64, y: f64, z: f64, radius: f64, tag: &str| -> rhai::Array {
        ctx.with(|w| {
            let c = [x as f32, y as f32, z as f32];
            let r2 = (radius as f32) * (radius as f32);
            let mut out: rhai::Array = vec![];
            for i in 0..w.ids.len() {
                if !w.active[i] {
                    continue;
                }
                if !tag.is_empty() && !w.tags[i].iter().any(|t| t == tag) {
                    continue;
                }
                let d = crate::math::sub(w.pos[i], c);
                if crate::math::dot(d, d) <= r2 {
                    out.push(Dynamic::from(w.ids[i].clone()));
                }
            }
            out
        })
    });
    engine.register_fn("apply_impulse", |ctx: &mut Ctx, key: &str, ix: f64, iy: f64, iz: f64| {
        ctx.with(|w| {
            if let Some(i) = w.find(key) {
                let m = w.inv_mass[i];
                w.vel[i][0] += ix as f32 * m;
                w.vel[i][1] += iy as f32 * m;
                w.vel[i][2] += iz as f32 * m;
            }
        })
    });
    engine.register_fn("explode", |ctx: &mut Ctx, x: f64, y: f64, z: f64, radius: f64, force: f64| {
        ctx.with(|w| {
            let c = [x as f32, y as f32, z as f32];
            let r = radius as f32;
            for i in 0..w.ids.len() {
                let m = w.inv_mass[i];
                if m <= 0.0 || !w.active[i] || i == w.me {
                    continue;
                }
                let d = crate::math::sub(w.pos[i], c);
                let dist = crate::math::length(d);
                if dist < r {
                    let fall = (1.0 - dist / r).powf(1.5);
                    let dir = crate::math::normalize(crate::math::add(d, [0.0, 0.25, 0.0]));
                    let k = (force as f32) * fall * m;
                    w.vel[i][0] += dir[0] * k;
                    w.vel[i][1] += dir[1] * k;
                    w.vel[i][2] += dir[2] * k;
                }
            }
        })
    });

    // --- math helpers not covered by Rhai's default set ---
    engine.register_fn("atan2", |y: f64, x: f64| -> f64 { y.atan2(x) });

    // --- small helpers ---
    engine.register_fn("to_i", |ctx: &mut Ctx, x: f64| -> i64 {
        let _ = ctx;
        x as i64
    });
    engine.register_fn("id_of", |ctx: &mut Ctx, prefix: &str, i: i64| -> String {
        let _ = ctx;
        format!("{prefix}{i}")
    });

    // --- props ---
    engine.register_fn("prop_num", |ctx: &mut Ctx, key: &str, default: f64| -> f64 {
        ctx.with(|w| w.props.get(key).and_then(as_f64).unwrap_or(default))
    });
    engine.register_fn("prop_str", |ctx: &mut Ctx, key: &str, default: &str| -> String {
        ctx.with(|w| {
            w.props
                .get(key)
                .and_then(|d| d.clone().into_string().ok())
                .unwrap_or_else(|| default.to_string())
        })
    });
    engine.register_fn("prop_bool", |ctx: &mut Ctx, key: &str, default: bool| -> bool {
        ctx.with(|w| w.props.get(key).and_then(|d| d.as_bool().ok()).unwrap_or(default))
    });

    // --- events & logs ---
    engine.register_fn("emit", |ctx: &mut Ctx, name: &str| {
        ctx.with(|w| w.events.push(SimEvent { tick: w.tick, name: name.to_string(), value: None }))
    });
    engine.register_fn("emit_str", |ctx: &mut Ctx, name: &str, value: &str| {
        ctx.with(|w| {
            w.events.push(SimEvent { tick: w.tick, name: name.to_string(), value: Some(value.to_string()) })
        })
    });
    engine.register_fn("emit_num", |ctx: &mut Ctx, name: &str, value: f64| {
        ctx.with(|w| {
            w.events.push(SimEvent { tick: w.tick, name: name.to_string(), value: Some(format!("{value}")) })
        })
    });
    engine.register_fn("log", |ctx: &mut Ctx, msg: &str| {
        ctx.with(|w| w.logs.push(format!("[t{}] {}", w.tick, msg)))
    });

    engine
}

/// Shared parser/evaluator limits so `compile_check` and the runtime agree.
fn apply_limits(engine: &mut Engine) {
    engine.set_max_operations(2_000_000);
    // Rhai counts a block's statements as nested expression depth, so generous limits
    // keep ordinary gameplay scripts (loops + nested conditions) compiling.
    engine.set_max_expr_depths(512, 256);
}

pub fn compile_check(src: &str) -> Result<(), String> {
    let mut engine = Engine::new();
    apply_limits(&mut engine);
    match engine.compile(src) {
        Ok(_) => Ok(()),
        Err(e) => Err(format!("{}", e)),
    }
}
