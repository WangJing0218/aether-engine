//! Native Rust implementations of the engine's built-in behaviours.
//!
//! These modules run directly on the simulation state (no interpreter, no per-tick snapshot
//! allocations), which is the hot path for every shipped template. Any other module name is
//! executed by the Rhai interpreter instead, so custom gameplay logic still works.
#![allow(dead_code)]

use crate::math::*;
use crate::script::{Particle, SimEvent};
use crate::sim::Sim;
use rhai::{Dynamic, Map};

pub fn is_native(module: &str) -> bool {
    // AETHER_NO_NATIVE=1 forces every behaviour through the Rhai interpreter (benchmarking).
    static FORCE_RHAI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *FORCE_RHAI.get_or_init(|| std::env::var_os("AETHER_NO_NATIVE").is_some()) {
        return false;
    }
    matches!(
        module,
        "player"
            | "runner"
            | "orb"
            | "goal"
            | "float"
            | "flicker"
            | "td_director"
            | "td_enemy"
            | "td_tower"
            | "td_player"
            | "td_autoplay"
            | "brk_paddle"
            | "brk_ball"
            | "brk_autoplay"
            | "flap_director"
            | "flap_bird"
            | "flap_pipe"
            | "flap_autoplay"
            | "phy_player"
            | "phy_crate"
            | "phy_bouncy"
            | "anime_dance"
    )
}

fn st_get(m: &Map, k: &str, d: f64) -> f64 {
    m.get(k).and_then(|v| v.as_float().ok()).unwrap_or(d)
}
fn st_set(m: &mut Map, k: &str, v: f64) {
    m.insert(k.into(), Dynamic::from(v));
}
fn prop_num(props: &Map, k: &str, d: f64) -> f64 {
    props.get(k).and_then(|v| v.as_float().ok()).unwrap_or(d)
}
fn prop_str<'a>(props: &'a Map, k: &str, d: &'a str) -> String {
    props.get(k).and_then(|v| v.clone().into_string().ok()).unwrap_or_else(|| d.to_string())
}

impl Sim {
    fn gnum_n(&self, k: &str, d: f64) -> f64 {
        *self.globals.get(k).unwrap_or(&d)
    }
    fn gset_n(&mut self, k: &str, v: f64) {
        self.globals.insert(k.to_string(), v);
    }
    fn gadd_n(&mut self, k: &str, d: f64) -> f64 {
        let e = self.globals.entry(k.to_string()).or_insert(0.0);
        *e += d;
        *e
    }
    fn emit_n(&mut self, name: &str) {
        self.events.push(SimEvent { tick: self.tick, name: name.to_string(), value: None });
    }
    fn emit_num_n(&mut self, name: &str, v: f64) {
        self.events.push(SimEvent { tick: self.tick, name: name.to_string(), value: Some(format!("{v}")) });
    }
    fn rnd_n(&mut self) -> f64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        let v = x.wrapping_mul(0x2545F4914F6CDD1D);
        ((v >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn burst_n(&mut self, c: V3, count: i64, speed: f32, color: V3) {
        let n = count.clamp(0, 64);
        for _ in 0..n {
            let a = (self.rnd_n() * std::f64::consts::TAU) as f32;
            let z = (self.rnd_n() * 2.0 - 1.0) as f32;
            let rr = (1.0 - z * z).max(0.0).sqrt();
            let s = speed * (0.35 + 0.65 * self.rnd_n() as f32);
            let v = [rr * a.cos() * s, z * s * 0.85 + speed * 0.25, rr * a.sin() * s];
            let life = 0.38 + 0.34 * self.rnd_n() as f32;
            let size = 0.085 + 0.10 * self.rnd_n() as f32;
            self.particles.push(Particle {
                pos: c,
                vel: v,
                life,
                max_life: life,
                size,
                size_end: size * 0.25,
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
    fn ring_n(&mut self, c: V3, radius: f32, color: V3) {
        self.particles.push(Particle {
            pos: c,
            vel: [0.0; 3],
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
    fn trail_n(&mut self, c: V3, color: V3, size: f32) {
        let j = |s: &mut Sim| ((s.rnd_n() - 0.5) as f32) * 0.3;
        let vx = j(self);
        let vy = j(self);
        let vz = j(self);
        let size = size.max(0.02);
        self.particles.push(Particle {
            pos: c,
            vel: [vx, vy, vz],
            life: 0.34,
            max_life: 0.34,
            size,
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
    fn flash_n(&mut self, r: f32, g: f32, b: f32, s: f32) {
        self.flash[0] = r;
        self.flash[1] = g;
        self.flash[2] = b;
        self.flash[3] = self.flash[3].max(s).min(1.0);
    }
    fn explode_n(&mut self, c: V3, radius: f32, force: f32, exclude: usize) {
        for i in 0..self.ids.len() {
            let m = self.inv_mass[i];
            if m <= 0.0 || !self.active[i] || i == exclude {
                continue;
            }
            let d = sub(self.pos[i], c);
            let dist = length(d);
            if dist < radius {
                let fall = (1.0 - dist / radius).powf(1.5);
                let dir = normalize(add(d, [0.0, 0.25, 0.0]));
                let k = force * fall * m;
                self.vel[i] = add(self.vel[i], mul(dir, k));
            }
        }
    }
    /// (hit count, max impact speed, normal, other entity) from the last physics step.
    fn hit_info(&self, me: usize) -> (i64, f32, V3, Option<usize>) {
        let mut count = 0;
        let mut speed = 0.0f32;
        let mut normal = [0.0; 3];
        let mut other = None;
        for c in &self.contacts {
            if c.entity == me {
                count += 1;
                if c.speed > speed {
                    speed = c.speed;
                    normal = c.normal;
                    other = c.other;
                }
            }
        }
        (count, speed, normal, other)
    }
    fn idx_of(&self, key: &str) -> Option<usize> {
        (0..self.ids.len()).find(|&i| self.ids[i] == key || self.tags[i].iter().any(|t| t == key))
    }
    fn dist_n(&self, a: usize, b: usize) -> f32 {
        length(sub(self.pos[a], self.pos[b]))
    }
    fn set_rot_n(&mut self, me: usize, r: V3) {
        self.rot[me] = r;
        self.quat[me] = quat_from_euler(r);
    }
    fn set_emissive_n(&mut self, i: usize, c: V3) {
        self.emissive_override[i] = Some(c);
    }
    fn count_active_tag(&self, tag: &str) -> i32 {
        let mut n = 0;
        for i in 0..self.ids.len() {
            if self.active[i] && self.tags[i].iter().any(|t| t == tag) {
                n += 1;
            }
        }
        n
    }
    fn input_n(&self, a: &str) -> bool {
        *self.input.get(a).unwrap_or(&false)
    }
    fn axis_n(&self, neg: &str, pos: &str) -> f32 {
        (self.input_n(pos) as i32 - self.input_n(neg) as i32) as f32
    }
    fn press_n(&mut self, a: &str, down: bool) {
        self.input.insert(a.to_string(), down);
    }
    fn find_all_active(&self, tag: &str) -> Vec<usize> {
        (0..self.ids.len()).filter(|&i| self.active[i] && self.tags[i].iter().any(|t| t == tag)).collect()
    }
    fn player_idx(&self) -> usize {
        self.player.unwrap_or(0)
    }
}

/// Run a native behaviour for one tick. Returns Err on logical errors (none currently).
pub fn run(sim: &mut Sim, me: usize, module: &str, props: &Map, state: &mut Map, started: &mut bool) -> Result<(), String> {
    if !*started {
        native_start(sim, me, module, state);
        *started = true;
    }
    native_tick(sim, me, module, props, state);
    Ok(())
}

fn native_start(sim: &mut Sim, me: usize, module: &str, st: &mut Map) {
    match module {
        "orb" | "float" => {
            st_set(st, "bx", sim.pos[me][0] as f64);
            st_set(st, "by", sim.pos[me][1] as f64);
            st_set(st, "bz", sim.pos[me][2] as f64);
        }
        "flicker" => {
            st_set(st, "by", sim.pos[me][1] as f64);
            st_set(st, "seed", (sim.pos[me][0] * 3.1 + sim.pos[me][2] * 1.7) as f64);
        }
        "td_director" => {
            sim.gset_n("wave", 0.0);
            sim.gset_n("lives", 10.0);
            sim.gset_n("gold", 60.0);
            sim.gset_n("kills", 0.0);
            sim.gset_n("alive", 0.0);
            sim.gset_n("spawned_total", 0.0);
            st_set(st, "timer", 3.0);
            st_set(st, "spawn_left", 0.0);
            st_set(st, "spawn_cd", 0.0);
            st_set(st, "won", 0.0);
            st_set(st, "lost", 0.0);
        }
        "td_enemy" => {
            const PATH: [(f32, f32); 10] = [
                (-11.8, 0.0), (-6.5, 0.0), (-6.5, -6.0), (-0.5, -6.0), (-0.5, 6.0), (5.0, 6.0), (5.0, -5.5), (9.6, -5.5), (9.6, 0.4), (11.2, 0.4),
            ];
            sim.pos[me] = [PATH[0].0, 0.5, PATH[0].1];
            let key = format!("hp:{}", sim.ids[me]);
            let hp = if sim.gnum_n(&key, 0.0) <= 0.0 {
                let h = 36.0;
                sim.gset_n(&key, h);
                h
            } else {
                sim.gnum_n(&key, 1.0)
            };
            st_set(st, "maxhp", hp);
            st_set(st, "last_hp", hp);
            st_set(st, "wp", 1.0);
            st_set(st, "flash", 0.0);
            sim.scale[me] = [0.86, 0.86, 0.86];
        }
        "brk_ball" => {
            st_set(st, "vx", 4.9);
            st_set(st, "vy", 7.8);
            st_set(st, "speed", 9.2);
            st_set(st, "done", 0.0);
            let mut n = 0.0;
            for i in 0..sim.ids.len() {
                if sim.active[i] && sim.tags[i].iter().any(|t| t == "brick") {
                    n += 1.0;
                }
            }
            sim.gset_n("bricks_left", n);
            sim.gset_n("lives", 3.0);
            sim.gset_n("score", 0.0);
        }
        "flap_director" => {
            let gaps = [4.3, 5.4, 3.5, 5.9, 4.6];
            for k in 0..5 {
                sim.gset_n(&format!("gap:{k}"), gaps[k]);
                sim.gset_n(&format!("scored:{k}"), 0.0);
            }
            sim.gset_n("score", 0.0);
        }
        "flap_bird" => {
            st_set(st, "vy", 0.0);
            st_set(st, "done", 0.0);
            sim.gset_n("score", 0.0);
            for k in 0..5 {
                sim.gset_n(&format!("scored:{k}"), 0.0);
            }
        }
        "anime_dance" => {
            for (k, (id, _, _, _)) in ANIME.iter().enumerate() {
                if let Some(i) = sim.idx_of(id) {
                    st_set(st, &format!("p{k}"), i as f64);
                }
            }
        }
        _ => {}
    }
}

fn squash(me: usize, sim: &mut Sim, base: f32, grounded: bool, vy: f32, jump_style: bool) {
    if jump_style {
        if grounded {
            sim.scale[me] = [base, base, base];
        } else if vy > 0.0 {
            sim.scale[me] = [base * 0.93, base * 1.07, base * 0.93];
        } else {
            sim.scale[me] = [base * 1.05, base * 0.95, base * 1.05];
        }
    } else if grounded {
        sim.scale[me] = [base, base, base];
    } else if vy > 0.0 {
        sim.scale[me] = [base * 0.85, base * 0.96, base * 0.85];
    } else {
        sim.scale[me] = [base * 0.94, base * 0.86, base * 0.94];
    }
}

fn native_tick(sim: &mut Sim, me: usize, module: &str, props: &Map, st: &mut Map) {
    let dt = sim.dt();
    let t = sim.time;
    match module {
        // ---------------- generic platformer player ----------------
        "player" | "td_player" | "phy_player" => {
            let (def_speed, def_jump, def_accel) = match module {
                "td_player" => (6.2, 9.4, 16.0),
                "phy_player" => (6.6, 9.6, 14.0),
                _ => (6.2, 9.2, 15.0),
            };
            let speed = prop_num(props, "speed", def_speed) as f32;
            let jump_v = prop_num(props, "jump", def_jump) as f32;
            let accel = (prop_num(props, "accel", def_accel) as f32) * dt;
            let k = accel.min(1.0);
            let ix = sim.axis_n("left", "right");
            let iz = sim.axis_n("forward", "back");
            sim.vel[me][0] += (ix * speed - sim.vel[me][0]) * k;
            sim.vel[me][2] += (iz * speed - sim.vel[me][2]) * k;

            if sim.input_n("jump") && sim.grounded[me] {
                if module == "td_player" {
                    // build a tower on a nearby empty pad
                    const PADS: [(f32, f32); 6] = [(-8.8, -2.0), (-8.8, 2.2), (-3.5, -3.0), (-3.5, 3.2), (2.2, 3.0), (7.2, -2.6)];
                    let px = sim.pos[me][0];
                    let pz = sim.pos[me][2];
                    let cost = prop_num(props, "cost", 20.0) as f32;
                    let mut built = false;
                    for (pi, (padx, padz)) in PADS.iter().enumerate() {
                        if built {
                            break;
                        }
                        let dx = px - padx;
                        let dz = pz - padz;
                        if dx * dx + dz * dz < 2.4 {
                            let tower = format!("tower-{pi}");
                            if let Some(ti) = sim.idx_of(&tower) {
                                if !sim.active[ti] && sim.gnum_n("gold", 0.0) >= cost as f64 {
                                    sim.gadd_n("gold", -(cost as f64));
                                    sim.active[ti] = true;
                                    if let Some(padi) = sim.idx_of(&format!("pad-{pi}")) {
                                        sim.set_emissive_n(padi, [0.10, 0.11, 0.15]);
                                    }
                                    sim.emit_n("build");
                                    sim.sfx("build");
                                    sim.burst_n([*padx, 1.0, *padz], 16, 3.8, [1.0, 0.78, 0.32]);
                                    sim.ring_n([*padx, 0.7, *padz], 2.6, [1.0, 0.78, 0.35]);
                                    built = true;
                                }
                            }
                        }
                    }
                }
                sim.vel[me][1] = jump_v;
                sim.emit_n("jump");
                sim.sfx("jump");
            }

            if module == "phy_player" {
                let (_, hit, _, _) = sim.hit_info(me);
                if hit > 4.0 && sim.grounded[me] {
                    let x = sim.pos[me][0];
                    let y = sim.pos[me][1] - 0.45;
                    let z = sim.pos[me][2];
                    sim.explode_n([x, y, z], 5.2, 7.0, me);
                    sim.ring_n([x, y + 0.12, z], 3.8, [0.45, 0.85, 1.0]);
                    sim.burst_n([x, y + 0.2, z], 24, 5.2, [0.6, 0.86, 1.0]);
                    sim.flash_n(0.50, 0.78, 1.0, 0.26);
                    sim.emit_n("shockwave");
                    sim.sfx("explode");
                }
                sim.trail_n(sim.pos[me], [1.0, 0.52, 0.24], 0.30);
                sim.hud_rect(18.0, 664.0, 356.0, 40.0, [0.03, 0.04, 0.09, 0.55]);
                sim.hud_text(30.0, 676.0, 15.0, "JUMP + LAND HARD = SHOCKWAVE", [0.72, 0.90, 1.0, 1.0]);
            } else if module == "td_player" {
                squash(me, sim, 0.9, sim.grounded[me], sim.vel[me][1], true);
            } else {
                let base = prop_num(props, "scale", 0.9) as f32;
                squash(me, sim, base, sim.grounded[me], sim.vel[me][1], true);
            }
        }

        // ---------------- auto runner ----------------
        "runner" => {
            let run = prop_num(props, "runSpeed", 9.5) as f32;
            let steer = prop_num(props, "steerSpeed", 8.5) as f32;
            let accel = (prop_num(props, "accel", 13.0) as f32) * dt;
            let k = accel.min(1.0);
            let ix = sim.axis_n("left", "right");
            sim.vel[me][2] = -run;
            sim.vel[me][0] += (ix * steer - sim.vel[me][0]) * k;
            if sim.input_n("jump") && sim.grounded[me] {
                sim.vel[me][1] = prop_num(props, "jump", 8.6) as f32;
                sim.emit_n("jump");
            }
            let x = sim.pos[me][0];
            if x > 4.35 {
                sim.pos[me][0] = 4.35;
                sim.vel[me][0] = 0.0;
            }
            if x < -4.35 {
                sim.pos[me][0] = -4.35;
                sim.vel[me][0] = 0.0;
            }
            squash(me, sim, 0.9, sim.grounded[me], sim.vel[me][1], false);
        }

        // ---------------- collectible orb ----------------
        "orb" => {
            let bx = st_get(st, "bx", 0.0) as f32;
            let by = st_get(st, "by", 0.0) as f32;
            let bz = st_get(st, "bz", 0.0) as f32;
            let ph = bx * 0.7 + bz * 0.3;
            let bob = prop_num(props, "bob", 0.15) as f32;
            let sp = prop_num(props, "speed", 2.0) as f32;
            sim.pos[me] = [bx, by + (t * sp + ph).sin() * bob, bz];
            sim.set_rot_n(me, [0.0, t * prop_num(props, "spin", 1.2) as f32 + ph, 0.0]);
            let pickup = prop_num(props, "pickup", 1.25) as f32;
            let pi = sim.player_idx();
            if sim.dist_n(me, pi) < pickup {
                let p = sim.pos[me];
                sim.burst_n(p, 14, 3.2, [1.0, 0.80, 0.38]);
                sim.ring_n(p, 1.6, [1.0, 0.80, 0.40]);
                sim.active[me] = false;
                sim.emit_n("orb");
                sim.sfx("coin");
            }
        }

        // ---------------- goal ring ----------------
        "goal" => {
            let spin = prop_num(props, "spin", 0.35) as f32;
            let radius = prop_num(props, "radius", 1.9) as f32;
            let base = prop_num(props, "scale", 3.1) as f32;
            let tilt = prop_num(props, "tilt", 1.5708) as f32;
            let remaining = sim.count_active_tag("orb");
            sim.hud_rect(18.0, 16.0, 304.0, 48.0, [0.03, 0.04, 0.09, 0.55]);
            if remaining > 0 {
                sim.hud_text(32.0, 29.0, 21.0, format!("ORBS LEFT  {remaining}"), [1.0, 0.86, 0.55, 1.0]);
            } else {
                sim.hud_text(32.0, 29.0, 21.0, "GATE OPEN - GO!", [0.55, 0.92, 1.0, 1.0]);
            }
            if remaining > 0 {
                sim.set_rot_n(me, [tilt, t * spin, 0.0]);
                return;
            }
            if st_get(st, "unlocked", 0.0) < 0.5 {
                st_set(st, "unlocked", 1.0);
                sim.set_emissive_n(me, [0.10, 0.68, 0.95]);
                sim.emit_n("gate-open");
                sim.sfx("gate");
                sim.burst_n(sim.pos[me], 24, 4.5, [0.30, 0.80, 1.0]);
                sim.ring_n(sim.pos[me], 3.2, [0.35, 0.82, 1.0]);
                sim.flash_n(0.35, 0.75, 1.0, 0.18);
            }
            let pulse = 1.0 + 0.07 * (t * 3.2).sin();
            sim.scale[me] = [base * pulse, base * pulse, base * pulse];
            sim.set_rot_n(me, [tilt, t * 1.1, 0.0]);
            let pi = sim.player_idx();
            if sim.dist_n(me, pi) < radius {
                sim.set_emissive_n(me, [0.30, 1.0, 0.62]);
                sim.emit_n("win");
                sim.sfx("win");
                sim.burst_n(sim.pos[me], 36, 6.0, [0.40, 1.0, 0.70]);
                sim.ring_n(sim.pos[me], 4.2, [0.45, 1.0, 0.72]);
                sim.flash_n(0.55, 1.0, 0.72, 0.32);
            }
        }

        // ---------------- decorative float / torch flicker ----------------
        "float" => {
            let bx = st_get(st, "bx", 0.0) as f32;
            let by = st_get(st, "by", 0.0) as f32;
            let bz = st_get(st, "bz", 0.0) as f32;
            let ph = bx * 0.5 + bz * 0.4;
            let amp = prop_num(props, "amp", 0.25) as f32;
            let sp = prop_num(props, "speed", 0.8) as f32;
            sim.pos[me] = [bx, by + (t * sp + ph).sin() * amp, bz];
            sim.set_rot_n(me, [0.0, t * prop_num(props, "spin", 0.5) as f32 + ph, 0.0]);
        }
        "flicker" => {
            let s = st_get(st, "seed", 0.0) as f32;
            let amp = prop_num(props, "amp", 0.16) as f32;
            let sp = prop_num(props, "speed", 8.0) as f32;
            let wob = (t * sp + s).sin() * 0.6 + (t * sp * 1.7 + s * 2.3).sin() * 0.4;
            sim.pos[me][1] = st_get(st, "by", 0.0) as f32 + wob * amp * 0.35;
            let k = 1.0 + wob * 0.25;
            sim.set_emissive_n(me, [1.0, 0.52 * k.min(1.0), 0.16 * k]);
            let sc = 0.7 * (0.9 + 0.12 * k);
            sim.scale[me] = [sc, sc, sc];
            let mut em = st_get(st, "emb", 0.0) - dt as f64;
            if em <= 0.0 {
                sim.burst_n(sim.pos[me], 1, 0.9, [1.0, 0.55, 0.22]);
                em = 0.24;
            }
            st_set(st, "emb", em);
        }

        // ---------------- tower defense ----------------
        "td_director" => {
            let dtf = dt as f64;
            // HUD top bar
            let hgold = sim.gnum_n("gold", 0.0);
            let hwave = sim.gnum_n("wave", 0.0);
            let hlives = sim.gnum_n("lives", 10.0);
            let hkills = sim.gnum_n("kills", 0.0);
            sim.hud_rect(16.0, 14.0, 700.0, 46.0, [0.03, 0.05, 0.10, 0.62]);
            sim.hud_text(28.0, 27.0, 18.0, format!("GOLD {hgold:.0}   WAVE {hwave:.0}/5   LIVES {hlives:.0}   KILLS {hkills:.0}"), [1.0, 0.86, 0.55, 1.0]);
            let mut banner = st_get(st, "banner", 0.0) - dtf;
            if banner > 0.0 {
                st_set(st, "banner", banner);
                sim.hud_text_c(640.0, 118.0, 44.0, &format!("WAVE {hwave:.0}"), [1.0, 0.82, 0.42, 1.0]);
            }
            if sim.gnum_n("lives", 10.0) <= 0.0 {
                if st_get(st, "lost", 0.0) < 0.5 {
                    st_set(st, "lost", 1.0);
                    sim.emit_n("lose");
                    sim.sfx("lose");
                    sim.hud_text_c(640.0, 320.0, 56.0, "DEFEAT", [1.0, 0.35, 0.32, 1.0]);
                }
                return;
            }
            let wave = sim.gnum_n("wave", 0.0);
            let total = sim.gnum_n("spawned_total", 0.0);
            let alive = sim.gnum_n("alive", 0.0);
            if wave >= 5.0 && total >= 30.0 && alive <= 0.0 {
                if st_get(st, "won", 0.0) < 0.5 {
                    st_set(st, "won", 1.0);
                    sim.emit_n("win");
                    sim.sfx("win");
                    sim.hud_text_c(640.0, 320.0, 56.0, "VICTORY", [0.55, 1.0, 0.75, 1.0]);
                    sim.ring_n([0.0, 1.0, 0.0], 8.0, [0.5, 0.9, 1.0]);
                    sim.burst_n([0.0, 1.2, 0.0], 40, 6.5, [1.0, 0.85, 0.45]);
                    sim.flash_n(1.0, 0.90, 0.65, 0.35);
                }
                return;
            }
            let mut left = st_get(st, "spawn_left", 0.0);
            if left > 0.0 {
                let mut cd = st_get(st, "spawn_cd", 0.0) - dtf;
                if cd <= 0.0 {
                    let idx = total as usize;
                    let id = format!("enemy-{idx}");
                    let hp = 34.0 + wave * 16.0;
                    sim.gset_n(&format!("hp:{id}"), hp);
                    sim.gadd_n("alive", 1.0);
                    if let Some(ei) = sim.idx_of(&id) {
                        sim.active[ei] = true;
                    }
                    sim.gset_n("spawned_total", total + 1.0);
                    left -= 1.0;
                    st_set(st, "spawn_left", left);
                    if left <= 0.0 {
                        st_set(st, "timer", 4.5);
                    }
                    cd = 0.78;
                }
                st_set(st, "spawn_cd", cd);
                return;
            }
            let timer = st_get(st, "timer", 0.0) - dtf;
            if timer <= 0.0 && wave < 5.0 {
                let next = wave + 1.0;
                let count = match next as i32 {
                    1 => 4.0,
                    2 => 5.0,
                    3 => 6.0,
                    4 => 7.0,
                    _ => 8.0,
                };
                sim.gset_n("wave", next);
                st_set(st, "spawn_left", count);
                st_set(st, "spawn_cd", 0.0);
                st_set(st, "timer", 0.0);
                st_set(st, "banner", 1.5);
                sim.emit_num_n("wave", next);
                sim.sfx("wave");
            } else {
                st_set(st, "timer", timer);
            }
        }
        "td_enemy" => {
            const PATH: [(f32, f32); 10] = [
                (-11.8, 0.0), (-6.5, 0.0), (-6.5, -6.0), (-0.5, -6.0), (-0.5, 6.0), (5.0, 6.0), (5.0, -5.5), (9.6, -5.5), (9.6, 0.4), (11.2, 0.4),
            ];
            let key = format!("hp:{}", sim.ids[me]);
            let hp = sim.gnum_n(&key, 0.0);
            if hp <= 0.0 {
                sim.burst_n(sim.pos[me], 12, 3.8, [1.0, 0.46, 0.26]);
                sim.ring_n(sim.pos[me], 1.5, [1.0, 0.45, 0.25]);
                sim.active[me] = false;
                sim.gadd_n("alive", -1.0);
                sim.gadd_n("kills", 1.0);
                sim.gadd_n("gold", prop_num(props, "reward", 10.0));
                sim.emit_n("kill");
                sim.sfx("hit");
                return;
            }
            let wpi = st_get(st, "wp", 1.0) as usize;
            if wpi >= PATH.len() {
                sim.burst_n(sim.pos[me], 12, 3.0, [0.45, 0.72, 1.0]);
                sim.active[me] = false;
                sim.gadd_n("alive", -1.0);
                sim.gadd_n("lives", -1.0);
                sim.emit_n("leak");
                return;
            }
            let speed = prop_num(props, "speed", 1.75) as f32 + sim.gnum_n("wave", 1.0) as f32 * 0.05;
            let tx = PATH[wpi].0;
            let tz = PATH[wpi].1;
            let x = sim.pos[me][0];
            let z = sim.pos[me][2];
            let dx = tx - x;
            let dz = tz - z;
            let d = (dx * dx + dz * dz).sqrt();
            if d < 0.2 {
                st_set(st, "wp", wpi as f64 + 1.0);
            } else {
                let step = speed * dt;
                sim.pos[me][0] = x + dx / d * step;
                sim.pos[me][2] = z + dz / d * step;
            }
            let last = st_get(st, "last_hp", hp);
            if hp < last {
                st_set(st, "flash", 0.1);
                st_set(st, "last_hp", hp);
            }
            let flash = st_get(st, "flash", 0.0) - dt as f64;
            st_set(st, "flash", flash);
            let frac = hp / st_get(st, "maxhp", 1.0).max(1e-3);
            let sc = (0.86 * (0.62 + 0.38 * frac as f32)).max(0.1);
            sim.scale[me] = [sc, sc, sc];
            if flash > 0.0 {
                sim.set_emissive_n(me, [1.0, 0.90, 0.50]);
            } else {
                sim.set_emissive_n(me, [0.85, 0.10, 0.08]);
            }
        }
        "td_tower" => {
            let range = prop_num(props, "range", 5.8) as f32;
            let dmg = prop_num(props, "dmg", 13.0);
            let rate = prop_num(props, "rate", 1.5) as f32;
            let mut cd = st_get(st, "cd", 0.0) - dt as f64;
            let mut best = range;
            let mut target: Option<usize> = None;
            for i in 0..sim.ids.len() {
                if !sim.active[i] || !sim.tags[i].iter().any(|t| t == "enemy") {
                    continue;
                }
                if sim.gnum_n(&format!("hp:{}", sim.ids[i]), 0.0) <= 0.0 {
                    continue;
                }
                let d = sim.dist_n(me, i);
                if d < best {
                    best = d;
                    target = Some(i);
                }
            }
            if let Some(ti) = target {
                if cd <= 0.0 {
                    let key = format!("hp:{}", sim.ids[ti]);
                    sim.gadd_n(&key, -dmg);
                    cd = 1.0 / rate as f64;
                    sim.set_emissive_n(me, [0.80, 0.96, 1.0]);
                    sim.emit_n("shot");
                    sim.sfx("shoot");
                    sim.burst_n(sim.pos[me], 3, 2.2, [0.55, 0.86, 1.0]);
                    sim.ring_n(sim.pos[me], 0.9, [0.50, 0.82, 1.0]);
                }
            } else if cd <= 0.0 {
                sim.set_emissive_n(me, [0.12, 0.52, 1.0]);
            }
            st_set(st, "cd", cd);
            sim.set_rot_n(me, [0.0, t * 1.4 + sim.pos[me][0], 0.0]);
        }
        "td_autoplay" => {
            const PADS: [(f32, f32); 6] = [(-8.8, -2.0), (-8.8, 2.2), (-3.5, -3.0), (-3.5, 3.2), (2.2, 3.0), (7.2, -2.6)];
            let idx = st_get(st, "pad", 0.0) as usize;
            let release = |s: &mut Sim| {
                s.press_n("left", false);
                s.press_n("right", false);
                s.press_n("forward", false);
                s.press_n("back", false);
                s.press_n("jump", false);
            };
            if idx >= PADS.len() {
                release(sim);
                return;
            }
            if let Some(ti) = sim.idx_of(&format!("tower-{idx}")) {
                if sim.active[ti] {
                    st_set(st, "pad", idx as f64 + 1.0);
                    return;
                }
            }
            if sim.gnum_n("gold", 0.0) < 20.0 {
                release(sim);
                return;
            }
            let pi = sim.player_idx();
            let dx = PADS[idx].0 - sim.pos[pi][0];
            let dz = PADS[idx].1 - sim.pos[pi][2];
            sim.press_n("right", dx > 0.22);
            sim.press_n("left", dx < -0.22);
            sim.press_n("back", dz > 0.22);
            sim.press_n("forward", dz < -0.22);
            let near = dx * dx + dz * dz < 0.8;
            sim.press_n("jump", near && sim.grounded[pi]);
        }

        // ---------------- breakout ----------------
        "brk_paddle" => {
            let speed = prop_num(props, "speed", 11.5) as f32;
            let half = prop_num(props, "half", 4.55) as f32;
            let mut x = sim.pos[me][0] + sim.axis_n("left", "right") * speed * dt;
            if x > half {
                x = half;
            }
            if x < -half {
                x = -half;
            }
            sim.pos[me] = [x, 0.9, 0.0];
            sim.set_emissive_n(me, [0.12, 0.70, 1.0]);
        }
        "brk_ball" => {
            let hscore = sim.gnum_n("score", 0.0);
            let hlives = sim.gnum_n("lives", 3.0);
            let hleft = sim.gnum_n("bricks_left", 0.0);
            sim.hud_rect(18.0, 16.0, 336.0, 42.0, [0.03, 0.04, 0.10, 0.58]);
            sim.hud_text(30.0, 28.0, 17.0, format!("SCORE {hscore:.0}  LIVES {hlives:.0}  LEFT {hleft:.0}"), [0.76, 0.92, 1.0, 1.0]);
            if st_get(st, "done", 0.0) > 0.5 {
                return;
            }
            let r = 0.24f32;
            let mut x = sim.pos[me][0];
            let mut y = sim.pos[me][1];
            let mut vx = st_get(st, "vx", 4.9) as f32;
            let mut vy = st_get(st, "vy", 7.8) as f32;
            let mut speed = st_get(st, "speed", 9.2) as f32;
            x += vx * dt;
            y += vy * dt;
            if x > 5.72 {
                x = 5.72;
                vx = -vx.abs();
            }
            if x < -5.72 {
                x = -5.72;
                vx = vx.abs();
            }
            if y > 10.02 {
                y = 10.02;
                vy = -vy.abs();
            }
            // paddle
            if let Some(pi) = sim.idx_of("paddle") {
                let px = sim.pos[pi][0];
                let py = 0.9f32;
                if vy < 0.0 && (x - px).abs() < 1.42 + r && y - r < py + 0.22 && y > py - 0.1 {
                    let mut off = (x - px) / 1.42;
                    off = off.clamp(-1.0, 1.0);
                    let ang = off * 1.02;
                    speed = (speed * 1.012).min(13.5);
                    vx = speed * ang.sin();
                    vy = speed * ang.cos();
                    y = py + 0.22 + r;
                    sim.emit_n("bounce");
                    sim.sfx("blip");
                    sim.burst_n([px, 1.3, 0.3], 6, 2.2, [0.25, 0.80, 1.0]);
                    sim.ring_n([px, 1.05, 0.3], 1.3, [0.25, 0.80, 1.0]);
                }
            }
            // bricks
            let mut hit = false;
            for bi in 0..sim.ids.len() {
                if hit || !sim.active[bi] || !sim.tags[bi].iter().any(|t| t == "brick") {
                    continue;
                }
                let bx = sim.pos[bi][0];
                let by = sim.pos[bi][1];
                let dx = 0.85 + r - (x - bx).abs();
                let dy = 0.30 + r - (y - by).abs();
                if dx > 0.0 && dy > 0.0 {
                    if dx < dy {
                        vx = -vx;
                        if x < bx {
                            x = bx - 0.85 - r;
                        } else {
                            x = bx + 0.85 + r;
                        }
                    } else {
                        vy = -vy;
                        if y < by {
                            y = by - 0.30 - r;
                        } else {
                            y = by + 0.30 + r;
                        }
                    }
                    sim.active[bi] = false;
                    sim.gadd_n("bricks_left", -1.0);
                    sim.gadd_n("score", 10.0);
                    sim.emit_n("brick");
                    sim.sfx("brick");
                    sim.burst_n([bx, by, 0.35], 12, 4.8, [1.0, 0.86, 0.58]);
                    sim.ring_n([bx, by, 0.35], 1.5, [1.0, 0.80, 0.45]);
                    sim.flash_n(1.0, 0.85, 0.55, 0.10);
                    hit = true;
                }
            }
            if y < -1.6 {
                let lives = sim.gadd_n("lives", -1.0);
                sim.emit_n("miss");
                sim.sfx("hit");
                sim.burst_n([x, -0.5, 0.35], 16, 3.6, [1.0, 0.28, 0.26]);
                sim.flash_n(1.0, 0.20, 0.18, 0.30);
                if lives <= 0.0 {
                    sim.emit_n("lose");
                    sim.sfx("lose");
                    sim.hud_text_c(640.0, 300.0, 56.0, "GAME OVER", [1.0, 0.38, 0.34, 1.0]);
                    st_set(st, "done", 1.0);
                    return;
                }
                x = 0.0;
                y = 2.2;
                vx = 4.2;
                vy = 7.8;
                speed = 9.2;
            }
            if sim.gnum_n("bricks_left", 1.0) <= 0.0 {
                st_set(st, "done", 1.0);
                sim.emit_n("win");
                sim.sfx("win");
                sim.hud_text_c(640.0, 300.0, 56.0, "CLEARED!", [1.0, 0.9, 0.55, 1.0]);
                sim.burst_n([0.0, 5.2, 0.4], 48, 7.5, [1.0, 0.82, 0.40]);
                sim.ring_n([0.0, 5.2, 0.4], 7.0, [1.0, 0.85, 0.5]);
                sim.flash_n(1.0, 0.90, 0.65, 0.45);
                return;
            }
            sim.pos[me] = [x, y, 0.0];
            sim.trail_n([x, y, 0.0], [1.0, 0.80, 0.42], 0.30);
            sim.set_rot_n(me, [0.0, 0.0, t * 3.0]);
            st_set(st, "vx", vx as f64);
            st_set(st, "vy", vy as f64);
            st_set(st, "speed", speed as f64);
        }
        "brk_autoplay" => {
            let bx = sim.idx_of("ball").map(|i| sim.pos[i][0]).unwrap_or(0.0);
            let px = sim.idx_of("paddle").map(|i| sim.pos[i][0]).unwrap_or(0.0);
            let aim = 0.46 * (t * 1.15).sin();
            let target = bx - aim;
            sim.press_n("right", target > px + 0.12);
            sim.press_n("left", target < px - 0.12);
        }

        // ---------------- flappy ----------------
        "flap_bird" => {
            let hscore = sim.gnum_n("score", 0.0);
            sim.hud_text_c(640.0, 30.0, 36.0, &format!("SCORE {hscore:.0} / 10"), [1.0, 0.96, 0.78, 1.0]);
            if st_get(st, "done", 0.0) > 0.5 {
                return;
            }
            let g = prop_num(props, "gravity", 19.0) as f32;
            let flap_v = prop_num(props, "flap", 5.4) as f32;
            let x = sim.pos[me][0];
            let y = sim.pos[me][1];
            let mut vy = st_get(st, "vy", 0.0) as f32 - g * dt;
            if sim.input_n("jump") && vy <= 0.6 {
                vy = flap_v;
                sim.emit_n("flap");
                sim.sfx("flap");
                sim.burst_n(sim.pos[me], 4, 1.5, [1.0, 0.95, 0.72]);
            }
            let mut ny = y + vy * dt;
            if ny > 9.2 {
                ny = 9.2;
                if vy > 0.0 {
                    vy = 0.0;
                }
            }
            if ny < 0.35 {
                sim.emit_n("lose");
                sim.sfx("hit");
                st_set(st, "done", 1.0);
                sim.burst_n(sim.pos[me], 16, 3.2, [1.0, 0.32, 0.26]);
                return;
            }
            let r = 0.32f32;
            let half_gap = 1.0f32;
            for k in 0..5 {
                let px = sim.idx_of(&format!("pipe-b-{k}")).map(|i| sim.pos[i][0]).unwrap_or(999.0);
                let gap = sim.gnum_n(&format!("gap:{k}"), 4.0) as f32;
                if (x - px).abs() < 0.45 + r && (ny > gap + half_gap - r || ny < gap - half_gap + r) {
                    sim.emit_n("lose");
                    sim.sfx("hit");
                    sim.hud_text_c(640.0, 320.0, 52.0, "CRASHED", [1.0, 0.40, 0.34, 1.0]);
                    st_set(st, "done", 1.0);
                    sim.burst_n(sim.pos[me], 16, 3.2, [1.0, 0.32, 0.26]);
                    return;
                }
                let skey = format!("scored:{k}");
                if px < x && sim.gnum_n(&skey, 0.0) < 0.5 {
                    sim.gset_n(&skey, 1.0);
                    let s = sim.gadd_n("score", 1.0);
                    sim.emit_n("pass");
                    sim.sfx("coin");
                    sim.burst_n(sim.pos[me], 8, 2.6, [0.55, 0.95, 0.60]);
                    sim.ring_n(sim.pos[me], 1.6, [0.55, 0.95, 0.62]);
                    if s >= prop_num(props, "goal", 10.0) {
                        sim.emit_n("win");
                        sim.sfx("win");
                        sim.hud_text_c(640.0, 320.0, 52.0, "YOU MADE IT!", [1.0, 0.9, 0.55, 1.0]);
                        st_set(st, "done", 1.0);
                        sim.burst_n(sim.pos[me], 40, 6.5, [1.0, 0.84, 0.38]);
                        sim.ring_n(sim.pos[me], 5.0, [1.0, 0.86, 0.45]);
                        sim.flash_n(1.0, 0.92, 0.7, 0.35);
                        return;
                    }
                }
            }
            sim.pos[me] = [x, ny, 0.0];
            sim.trail_n([x, ny, 0.0], [1.0, 0.80, 0.40], 0.26);
            st_set(st, "vy", vy as f64);
            let tilt = (-vy * 0.055).clamp(-0.7, 0.5);
            sim.set_rot_n(me, [0.0, 0.0, tilt]);
        }
        "flap_pipe" => {
            let k = prop_num(props, "k", 0.0) as i32;
            let speed = prop_num(props, "speed", 3.3) as f32;
            let role = prop_str(props, "role", "bottom");
            let mut x = sim.pos[me][0] - speed * dt;
            if x < -9.6 {
                x += 26.0;
                if role == "bottom" {
                    let gap = 2.5 + sim.rnd_n() as f32 * 3.6;
                    sim.gset_n(&format!("gap:{k}"), gap as f64);
                    sim.gset_n(&format!("scored:{k}"), 0.0);
                }
            }
            let gap = sim.gnum_n(&format!("gap:{k}"), 4.0) as f32;
            let y = match role.as_str() {
                "bottom" => gap - 1.0 - 2.3,
                "top" => gap + 1.0 + 2.3,
                "cap-b" => gap - 1.0 - 0.17,
                _ => gap + 1.0 + 0.17,
            };
            sim.pos[me] = [x, y, 0.0];
        }
        "flap_autoplay" => {
            let pi = sim.player_idx();
            let bx = sim.pos[pi][0];
            let by = sim.pos[pi][1];
            let mut best = 999.0f32;
            let mut gap = 4.0f32;
            for k in 0..5 {
                if let Some(id) = sim.idx_of(&format!("pipe-b-{k}")) {
                    let px = sim.pos[id][0];
                    if px > bx - 1.05 {
                        let d = px - bx;
                        if d < best {
                            best = d;
                            gap = sim.gnum_n(&format!("gap:{k}"), 4.0) as f32;
                        }
                    }
                }
            }
            sim.press_n("jump", by < gap - 0.30);
        }

        // ---------------- physics sandbox ----------------
        "phy_crate" => {
            let (_, hit, _, _) = sim.hit_info(me);
            if hit > 1.8 {
                let p = sim.pos[me];
                sim.burst_n(p, 6, 2.4, [1.0, 0.72, 0.36]);
                sim.ring_n(p, 1.15, [1.0, 0.65, 0.30]);
                sim.emit_n("thud");
                sim.sfx("thud");
            }
        }
        "phy_bouncy" => {
            sim.trail_n(sim.pos[me], [0.55, 0.88, 1.0], 0.22);
        }
        "anime_dance" => {
            anime_tick(sim, me, props, st);
        }
        _ => {}
    }
}

// ---- anime idol part table: (id, base position, base rotation, base scale) ----
const ANIME: &[(&str, [f32; 3], [f32; 3], [f32; 3])] = &[
    ("shoe-l", [-0.26, 0.33, 0.06], [0.0, 0.0, 0.0], [0.32, 0.18, 0.46]),
    ("sock-l", [-0.26, 0.66, 0.0], [0.0, 0.0, 0.0], [0.21, 0.52, 0.21]),
    ("leg-l", [-0.26, 0.96, 0.0], [0.0, 0.0, 0.0], [0.2, 0.3, 0.2]),
    ("shoe-r", [0.26, 0.33, 0.06], [0.0, 0.0, 0.0], [0.32, 0.18, 0.46]),
    ("sock-r", [0.26, 0.66, 0.0], [0.0, 0.0, 0.0], [0.21, 0.52, 0.21]),
    ("leg-r", [0.26, 0.96, 0.0], [0.0, 0.0, 0.0], [0.2, 0.3, 0.2]),
    ("petticoat", [0.0, 1.08, 0.0], [0.0, 0.0, 0.0], [1.34, 0.3, 1.34]),
    ("skirt", [0.0, 1.27, 0.0], [0.0, 0.0, 0.0], [1.48, 0.74, 1.48]),
    ("torso", [0.0, 1.76, 0.0], [0.0, 0.0, 0.0], [0.58, 0.66, 0.46]),
    ("collar", [0.0, 2.04, 0.02], [0.0, 0.0, 0.0], [0.76, 0.22, 0.58]),
    ("ribbon", [0.0, 1.84, 0.27], [0.0, 0.0, 0.0], [0.24, 0.22, 0.12]),
    ("ribbon-tail-l", [-0.1, 1.7, 0.27], [0.0, 0.0, 0.35], [0.1, 0.22, 0.06]),
    ("ribbon-tail-r", [0.1, 1.7, 0.27], [0.0, 0.0, -0.35], [0.1, 0.22, 0.06]),
    ("neck", [0.0, 2.14, 0.0], [0.0, 0.0, 0.0], [0.16, 0.14, 0.16]),
    ("arm-l", [-0.52, 1.69, 0.02], [0.0, 0.0, 0.0], [0.18, 0.58, 0.18]),
    ("hand-l", [-0.52, 1.37, 0.02], [0.0, 0.0, 0.0], [0.21, 0.21, 0.21]),
    ("arm-r", [0.52, 1.69, 0.02], [0.0, 0.0, 0.0], [0.18, 0.58, 0.18]),
    ("hand-r", [0.52, 1.37, 0.02], [0.0, 0.0, 0.0], [0.21, 0.21, 0.21]),
    ("head", [0.0, 2.68, 0.0], [0.0, 0.0, 0.0], [1.22, 1.16, 1.12]),
    ("hair-back", [0.0, 2.76, -0.1], [0.0, 0.0, 0.0], [1.4, 1.32, 1.26]),
    ("bang-c", [0.0, 3.1, 0.4], [0.0, 0.0, 0.0], [0.92, 0.46, 0.46]),
    ("bang-l", [-0.42, 2.98, 0.38], [0.0, 0.0, 0.0], [0.56, 0.6, 0.42]),
    ("bang-r", [0.42, 2.98, 0.38], [0.0, 0.0, 0.0], [0.56, 0.6, 0.42]),
    ("sidelock-l", [-0.66, 2.46, 0.16], [0.0, 0.0, 0.0], [0.3, 0.88, 0.38]),
    ("sidelock-r", [0.66, 2.46, 0.16], [0.0, 0.0, 0.0], [0.3, 0.88, 0.38]),
    ("ahoge", [0.06, 3.42, 0.04], [0.0, 0.0, -0.45], [0.16, 0.44, 0.16]),
    ("tail-l0", [-0.86, 2.9, -0.12], [0.0, 0.0, 0.0], [0.44, 0.5, 0.44]),
    ("tail-l1", [-1.0, 2.48, -0.14], [0.0, 0.0, 0.0], [0.46, 0.54, 0.44]),
    ("tail-l2", [-0.96, 2.04, -0.1], [0.0, 0.0, 0.0], [0.36, 0.48, 0.36]),
    ("tie-l", [-0.8, 3.1, -0.08], [0.0, 0.0, 0.0], [0.2, 0.2, 0.2]),
    ("tail-r0", [0.86, 2.9, -0.12], [0.0, 0.0, 0.0], [0.44, 0.5, 0.44]),
    ("tail-r1", [1.0, 2.48, -0.14], [0.0, 0.0, 0.0], [0.46, 0.54, 0.44]),
    ("tail-r2", [0.96, 2.04, -0.1], [0.0, 0.0, 0.0], [0.36, 0.48, 0.36]),
    ("tie-r", [0.8, 3.1, -0.08], [0.0, 0.0, 0.0], [0.2, 0.2, 0.2]),
    ("eye-l", [-0.3, 2.66, 0.5], [0.0, 0.0, 0.0], [0.34, 0.44, 0.16]),
    ("iris-l", [-0.3, 2.64, 0.535], [0.0, 0.0, 0.0], [0.22, 0.3, 0.12]),
    ("hl-l1", [-0.24, 2.74, 0.575], [0.0, 0.0, 0.0], [0.09, 0.11, 0.06]),
    ("hl-l2", [-0.35, 2.56, 0.575], [0.0, 0.0, 0.0], [0.05, 0.06, 0.04]),
    ("blush-l", [-0.46, 2.5, 0.44], [0.0, 0.0, 0.0], [0.18, 0.085, 0.08]),
    ("eye-r", [0.3, 2.66, 0.5], [0.0, 0.0, 0.0], [0.34, 0.44, 0.16]),
    ("iris-r", [0.3, 2.64, 0.535], [0.0, 0.0, 0.0], [0.22, 0.3, 0.12]),
    ("hl-r1", [0.24, 2.74, 0.575], [0.0, 0.0, 0.0], [0.09, 0.11, 0.06]),
    ("hl-r2", [0.35, 2.56, 0.575], [0.0, 0.0, 0.0], [0.05, 0.06, 0.04]),
    ("blush-r", [0.46, 2.5, 0.44], [0.0, 0.0, 0.0], [0.18, 0.085, 0.08]),
    ("mouth", [0.0, 2.44, 0.52], [0.0, 0.0, 0.0], [0.15, 0.075, 0.06]),
];

fn n_rot_z(p: V3, ang: f32) -> V3 {
    let (s, c) = ang.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}
fn n_rot_y(p: V3, ang: f32) -> V3 {
    let (s, c) = ang.sin_cos();
    [p[0] * c + p[2] * s, p[1], -p[0] * s + p[2] * c]
}

/// Procedural dance controller for the anime idol: idle sway -> wave -> spin -> jump -> sway.
fn anime_tick(sim: &mut Sim, _me: usize, _props: &Map, st: &mut Map) {
    let t = sim.time;
    let dt = sim.dt();
    let phase = t % 8.0;
    let tau = std::f32::consts::TAU;

    let mut root_yaw = 0.0f32;
    let mut root_y = 0.0f32;
    let mut root_sx = 1.0f32;
    let mut root_sy = 1.0f32;
    let mut body_lean = (t * 1.6).sin() * 0.05;
    let mut head_tilt = (t * 1.6 + 0.5).sin() * 0.07;
    let mut head_nod = (t * 3.2).sin() * 0.02;
    let mut arm_r = 0.12 + (t * 1.6).sin() * 0.05;
    let mut arm_l = 0.12 + (t * 1.6 + 0.8).sin() * 0.05;
    let mut tail_sway = (t * 2.4).sin() * 0.16;
    let mut tail_out = 0.05;
    let mut skirt_pulse = 1.0 + (t * 3.2).sin() * 0.02;
    let mut blink = 1.0f32;
    if t % 1.7 > 1.56 {
        blink = 0.12;
    }
    let mut do_burst = false;
    let mut do_ring = false;

    if phase < 2.0 {
        root_y = (t * 2.0).sin() * 0.035;
    } else if phase < 3.3 {
        let mut w = ((phase - 2.0) / 0.35).min(1.0);
        w = w * w * (3.0 - 2.0 * w);
        arm_r = 0.12 + (2.35 - 0.12) * w + (t * 11.0).sin() * 0.32 * w;
        head_tilt = -0.12 * w + (t * 3.0).sin() * 0.04;
        body_lean = 0.07 * w;
        tail_sway = (t * 3.0).sin() * 0.2;
    } else if phase < 4.6 {
        let u = ((phase - 3.3) / 1.3).clamp(0.0, 1.0);
        let e = u * u * (3.0 - 2.0 * u);
        root_yaw = e * tau;
        root_y = (u * std::f32::consts::PI).sin() * 0.18;
        arm_r = 0.9;
        arm_l = 0.9;
        tail_out = 0.25 + (u * std::f32::consts::PI).sin() * 0.35;
        skirt_pulse = 1.0 + (u * std::f32::consts::PI).sin() * 0.10;
        body_lean = 0.0;
        if u > 0.02 && st_get(st, "spin_s", 0.0) < 0.5 {
            st_set(st, "spin_s", 1.0);
            do_ring = true;
            do_burst = true;
            sim.sfx("whoosh");
        }
        if u >= 1.0 {
            st_set(st, "spin_s", 0.0);
        }
    } else if phase < 5.9 {
        let u = ((phase - 4.6) / 1.3).clamp(0.0, 1.0);
        let arc = 4.0 * u * (1.0 - u);
        root_y = arc * 1.05;
        let squash = if u < 0.08 || u > 0.92 { 0.08 } else { 0.0 };
        root_sx = 1.0 - 0.10 * arc + squash;
        root_sy = 1.0 + 0.10 * arc - squash;
        arm_r = 0.4 + arc * 1.6;
        arm_l = 0.4 + arc * 1.6;
        tail_out = 0.2 + arc * 0.6;
        tail_sway = 0.0;
        head_tilt = 0.0;
        if u < 0.1 && st_get(st, "take_s", 0.0) < 0.5 {
            st_set(st, "take_s", 1.0);
            sim.sfx("jump");
        }
        if u > 0.9 && st_get(st, "land_s", 0.0) < 0.5 {
            st_set(st, "land_s", 1.0);
            do_ring = true;
            do_burst = true;
            sim.sfx("thud");
        }
        if u > 0.1 {
            st_set(st, "take_s", 0.0);
        }
        if u < 0.1 {
            st_set(st, "land_s", 0.0);
        }
    } else {
        root_y = (t * 2.0).sin() * 0.03;
        head_tilt = (t * 1.4).sin() * 0.10;
        body_lean = (t * 1.2 + 1.0).sin() * 0.08;
    }

    // beat sparkles
    let mut beat = st_get(st, "beat", 0.0) - dt as f64;
    if beat <= 0.0 {
        beat = 0.40;
        let a = sim.rnd_n() as f32 * tau;
        let rr = 1.2 + sim.rnd_n() as f32 * 1.3;
        let pick = sim.rnd_n();
        let c = if pick < 0.34 {
            [1.0, 0.62, 0.82]
        } else if pick < 0.67 {
            [0.62, 0.86, 1.0]
        } else {
            [1.0, 0.86, 0.5]
        };
        let bx = a.cos() * rr;
        let bz = a.sin() * rr * 0.6 + 0.3;
        let by = 1.4 + sim.rnd_n() as f32 * 1.8;
        sim.burst_n([bx, by, bz], 2, 1.1, c);
    }
    st_set(st, "beat", beat);

    // apply transforms
    for (k, (id, base_pos, base_rot, base_scale)) in ANIME.iter().enumerate() {
        let i = st_get(st, &format!("p{k}"), -1.0) as i32;
        if i < 0 {
            continue;
        }
        let i = i as usize;
        let mut p = *base_pos;
        let mut r = *base_rot;
        let mut sc = *base_scale;
        let head_part = id.starts_with("head")
            || id.starts_with("hair")
            || id.starts_with("bang")
            || id.starts_with("side")
            || id.starts_with("eye")
            || id.starts_with("iris")
            || id.starts_with("hl")
            || id.starts_with("blush")
            || id.starts_with("mouth")
            || id.starts_with("ahoge");
        if head_part {
            let pivot = [0.0, 1.92, 0.0];
            p = add(pivot, n_rot_z(sub(p, pivot), head_tilt));
            p[1] += head_nod;
            r[2] += head_tilt * 0.9;
            if id.starts_with("eye") || id.starts_with("iris") || id.starts_with("hl") {
                sc[1] *= blink;
            }
        } else if id.starts_with("arm") || id.starts_with("hand") {
            let dir = if id.ends_with("-l") { -1.0f32 } else { 1.0f32 };
            let ang = (if dir < 0.0 { arm_l } else { arm_r }) * dir;
            let pivot = [0.42 * dir, 1.72, 0.02];
            p = add(pivot, n_rot_z(sub(p, pivot), ang));
            r[2] += ang;
        } else if id.starts_with("tail") || id.starts_with("tie") {
            let dir = if id.contains("-l") { -1.0f32 } else { 1.0f32 };
            let seg = if id.starts_with("tail") {
                id.chars().last().and_then(|c| c.to_digit(10)).unwrap_or(0) as f32
            } else {
                0.0
            };
            let pivot = [0.80 * dir, 2.80, -0.08];
            let ang = dir * (tail_sway * (0.55 + 0.22 * seg) + tail_out * (0.8 + 0.35 * seg));
            p = add(pivot, n_rot_z(sub(p, pivot), ang));
            r[2] += ang;
        } else if id.starts_with("skirt") || id.starts_with("petticoat") {
            sc[0] *= skirt_pulse;
            sc[2] *= skirt_pulse;
        } else if id.starts_with("torso")
            || id.starts_with("collar")
            || id.starts_with("ribbon")
            || id.starts_with("neck")
            || id.starts_with("leg")
            || id.starts_with("sock")
            || id.starts_with("shoe")
        {
            p = n_rot_z(p, body_lean);
            r[2] += body_lean * 0.8;
        }
        let mut wp = n_rot_y(p, root_yaw);
        wp[1] += root_y;
        let wr = [r[0], r[1] + root_yaw, r[2]];
        sim.pos[i] = wp;
        sim.rot[i] = wr;
        sim.quat[i] = quat_from_euler(wr);
        sim.scale[i] = [sc[0] * root_sx, sc[1] * root_sy, sc[2] * root_sx];
    }

    if do_burst {
        sim.burst_n([0.0, 1.2 + root_y, 0.0], 26, 4.5, [1.0, 0.66, 0.84]);
    }
    if do_ring {
        sim.ring_n([0.0, 0.5 + root_y, 0.0], 3.2, [1.0, 0.62, 0.82]);
        sim.flash_n(1.0, 0.70, 0.88, 0.14);
    }
    // HUD: title + current move
    let move_name = if phase < 2.0 {
        "IDLE"
    } else if phase < 3.3 {
        "WAVE"
    } else if phase < 4.6 {
        "SPIN"
    } else if phase < 5.9 {
        "JUMP"
    } else {
        "POSE"
    };
    sim.hud_rect(474.0, 632.0, 332.0, 72.0, [0.05, 0.03, 0.10, 0.50]);
    sim.hud_text_c(640.0, 644.0, 26.0, "HOSHINO STAGE", [1.0, 0.80, 0.92, 1.0]);
    sim.hud_text_c(640.0, 680.0, 17.0, &format!("MOVE  {move_name}"), [0.85, 0.88, 1.0, 0.92]);
}
