//! Deterministic behaviour scripting on Rhai. Scripts are plain files in
//! `behaviours/<module>.rhai` exposing `fn tick(ctx, state)` (and optionally
//! `fn start(ctx, state)`). `ctx` is the engine API, `state` a per-entity map
//! that persists across ticks.
#![allow(dead_code)]

use rhai::{Dynamic, Engine, Map};
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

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
