//! Headless tooling: deterministic simulation, scripted input, autopilot playtests
//! and offscreen PNG rendering (used by the CLI and the MCP server).
#![allow(dead_code)]

use crate::assets;
use crate::project::{Project, Scene};
use crate::render::{self, Gpu, RenderData};
use crate::sim::Sim;
use crate::validate;
use anyhow::{anyhow, bail, Context, Result};
use serde::Serialize;
use serde_json::Value;
use std::path::Path;

pub const ACTIONS: &[&str] = &["forward", "back", "left", "right", "jump"];

/// Parse `"0+forward, 60+jump, 61-jump, 120-forward"` into scheduled input events.
pub fn parse_input_spec(spec: &str) -> Result<Vec<(i64, String, bool)>> {
    let mut out = vec![];
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (tick, rest, down) = if let Some((a, b)) = part.split_once('+') {
            (a, b, true)
        } else if let Some((a, b)) = part.split_once('-') {
            (a, b, false)
        } else {
            bail!("bad input spec `{part}` (expected TICK+action or TICK-action)")
        };
        let t: i64 = tick.trim().parse().map_err(|_| anyhow!("bad tick in `{part}`"))?;
        let act = rest.trim().to_string();
        if !ACTIONS.contains(&act.as_str()) {
            bail!("unknown action `{act}` (known: {})", ACTIONS.join(", "));
        }
        out.push((t, act, down));
    }
    out.sort_by_key(|(t, _, _)| *t);
    Ok(out)
}

pub fn load_sim(project: &Project, scene_name: Option<&str>) -> Result<(Sim, Value)> {
    let v = project.load_scene_value(scene_name)?;
    let findings = validate::validate_value(project, &v);
    if validate::has_errors(&findings) {
        let errs: Vec<String> = findings
            .iter()
            .filter(|f| f.severity == "error")
            .map(|f| format!("{}: {}", f.code, f.message))
            .collect();
        bail!("scene validation failed:\n  {}", errs.join("\n  "));
    }
    let sim = Sim::from_project(project, &v)?;
    Ok((sim, v))
}

/// Run `ticks` fixed steps, applying scheduled inputs. Returns the final sim.
pub fn simulate(sim: &mut Sim, ticks: u32, inputs: &[(i64, String, bool)]) {
    let start = sim.tick;
    for t in start..start + ticks as i64 {
        for (it, act, down) in inputs {
            if *it == t {
                sim.set_input(act, *down);
            }
        }
        sim.step();
    }
}

// ---------------------------------------------------------------------------
// Autopilot playtester ("critic.play")
// ---------------------------------------------------------------------------

#[derive(Serialize, Clone, Debug)]
pub struct BotReport {
    pub ticks: u32,
    pub outcome: Option<String>,
    pub collected: u32,
    pub remaining_targets: u32,
    pub events: Vec<String>,
    pub errors: Vec<String>,
    pub stuck_ticks: u32,
    pub player_pos: [f32; 3],
    pub hash: String,
    pub passed: bool,
    pub notes: Vec<String>,
}

/// A tiny deterministic bot: walks toward the nearest active entity tagged `orb`
/// (or `goal`), jumps when the target is higher or when it stops making progress.
pub fn autopilot(sim: &mut Sim, max_ticks: u32) -> BotReport {
    use std::collections::HashSet;
    let mut stuck = 0u32;
    let mut stuck_ticks_total = 0u32;
    let mut last_pos = [0.0f32; 3];
    let mut notes: Vec<String> = vec![];
    let mut ticks_run = 0u32;
    let mut skip: HashSet<usize> = HashSet::new();
    let mut target: Option<usize> = None;
    let mut best_d = f32::MAX;
    let mut no_progress = 0u32;

    // A project may ship its own autoplay behaviour (behaviours/autoplay.rhai) that drives
    // the game through ctx.press(...). When present, the bot simply steps the simulation and
    // judges the outcome (used by tower defense and other non-collect games).
    let scripted = sim.scripts.iter().any(|s| s.module.ends_with("autoplay"));
    if scripted {
        for _ in 0..max_ticks {
            if sim.outcome.is_some() {
                break;
            }
            sim.step();
            ticks_run += 1;
        }
        sim.clear_input();
        let events: Vec<String> = sim
            .events
            .iter()
            .map(|e| match &e.value {
                Some(v) => format!("{}:{}", e.name, v),
                None => e.name.clone(),
            })
            .collect();
        let kills = sim.events.iter().filter(|e| e.name == "kill").count() as u32;
        let leaks = sim.events.iter().filter(|e| e.name == "leak").count() as u32;
        let passed = sim.errors.is_empty() && sim.outcome.as_deref() == Some("win");
        if sim.outcome.is_none() {
            notes.push(format!("outcome not reached within {ticks_run} ticks"));
        }
        if !sim.errors.is_empty() {
            notes.push("script errors were reported".into());
        }
        return BotReport {
            ticks: ticks_run,
            outcome: sim.outcome.clone(),
            collected: kills,
            remaining_targets: leaks,
            events,
            errors: sim.errors.clone(),
            stuck_ticks: 0,
            player_pos: sim.pos[sim.player.unwrap_or(0)],
            hash: format!("{:016x}", sim.state_hash()),
            passed,
            notes,
        };
    }

    let pick = |sim: &Sim, skip: &HashSet<usize>, tag: &str| -> Option<usize> {
        let me = sim.player.unwrap_or(0);
        let pp = sim.pos[me];
        let mut best: Option<(usize, f32)> = None;
        for i in 0..sim.ids.len() {
            if !sim.active[i] || skip.contains(&i) || !sim.tags[i].iter().any(|t| t == tag) {
                continue;
            }
            let d = dist2(pp, sim.pos[i]);
            if best.map(|(_, bd)| d < bd).unwrap_or(true) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    };
    // nearest "stone" platform whose top is within one jump above the player's feet
    let pick_step = |sim: &Sim, feet: f32, target_y: f32| -> Option<(usize, f32)> {
        let me = sim.player.unwrap_or(0);
        let pp = sim.pos[me];
        let mut best: Option<(usize, f32, f32)> = None; // (idx, top, horizontal dist)
        for i in 0..sim.ids.len() {
            if !sim.active[i] || !sim.tags[i].iter().any(|t| t == "stone") {
                continue;
            }
            let top = sim.pos[i][1] + 0.5 * sim.scale[i][1];
            if top <= feet + 0.08 || top > feet + 1.35 || top > target_y + 0.4 {
                continue;
            }
            let dx = sim.pos[i][0] - pp[0];
            let dz = sim.pos[i][2] - pp[2];
            let hd = (dx * dx + dz * dz).sqrt();
            if best.map(|(_, _, bd)| hd < bd).unwrap_or(true) {
                best = Some((i, top, hd));
            }
        }
        best.map(|(i, top, _)| (i, top))
    };

    for _ in 0..max_ticks {
        if sim.outcome.is_some() {
            break;
        }
        let need_new = match target {
            Some(t) => !sim.active[t] || skip.contains(&t),
            None => true,
        };
        if need_new {
            target = pick(sim, &skip, "orb").or_else(|| pick(sim, &skip, "goal"));
            best_d = f32::MAX;
            no_progress = 0;
        }
        let Some(ti) = target else { break };
        let me = sim.player.unwrap_or(0);
        let p = sim.pos[me];
        let t = sim.pos[ti];
        let feet = p[1] - 0.45;
        let mut goal = ti;
        let mut goal_pos = t;
        if t[1] - p[1] > 0.6 {
            if let Some((si, top)) = pick_step(sim, feet, t[1]) {
                goal = si;
                goal_pos = [sim.pos[si][0], top + 0.45, sim.pos[si][2]];
            }
        }
        let _ = goal;
        let dx = goal_pos[0] - p[0];
        let dz = goal_pos[2] - p[2];
        let dy = goal_pos[1] - p[1];
        let dead = 0.3f32;
        sim.set_input("right", dx > dead);
        sim.set_input("left", dx < -dead);
        sim.set_input("back", dz > dead);
        sim.set_input("forward", dz < -dead);
        let near = (dx * dx + dz * dz).sqrt() < 0.7;
        let want_jump = sim.grounded[me] && (dy > 0.35 || (stuck > 18 && !near));
        sim.set_input("jump", want_jump);

        // horizontal progress watchdog
        let moved = ((p[0] - last_pos[0]).powi(2) + (p[2] - last_pos[2]).powi(2)).sqrt();
        if moved < 0.012 && sim.grounded[me] && !near {
            stuck += 1;
            stuck_ticks_total += 1;
        } else {
            stuck = 0;
        }
        // target-level progress watchdog: if we are not getting closer to the real target for a
        // long time, give up on it and try the next one
        let d = dist2(p, t).sqrt();
        if d < best_d - 0.05 {
            best_d = d;
            no_progress = 0;
        } else {
            no_progress += 1;
        }
        if no_progress > 420 || stuck > 200 {
            notes.push(format!(
                "gave up on `{}` at {:?} (no progress for {} ticks)",
                sim.ids[ti],
                [p[0].round(), p[1].round(), p[2].round()],
                no_progress
            ));
            skip.insert(ti);
            stuck = 0;
            target = None;
            no_progress = 0;
            best_d = f32::MAX;
        }
        last_pos = p;
        sim.step();
        ticks_run += 1;
    }
    sim.clear_input();

    let events: Vec<String> = sim
        .events
        .iter()
        .map(|e| match &e.value {
            Some(v) => format!("{}:{}", e.name, v),
            None => e.name.clone(),
        })
        .collect();
    let collected = sim.events.iter().filter(|e| e.name == "orb" || e.name == "orb-collected").count() as u32;
    let remaining = (0..sim.ids.len())
        .filter(|&i| sim.active[i] && sim.tags[i].iter().any(|t| t == "orb" || t == "goal"))
        .count() as u32;
    if sim.outcome.is_none() && remaining > 0 {
        notes.push(format!("{remaining} target(s) still active after {ticks_run} ticks"));
    }
    if !sim.errors.is_empty() {
        notes.push("script errors were reported".into());
    }
    let passed = sim.errors.is_empty() && (sim.outcome.as_deref() == Some("win") || remaining == 0);
    BotReport {
        ticks: ticks_run,
        outcome: sim.outcome.clone(),
        collected,
        remaining_targets: remaining,
        events,
        errors: sim.errors.clone(),
        stuck_ticks: stuck_ticks_total,
        player_pos: sim.pos[sim.player.unwrap_or(0)],
        hash: format!("{:016x}", sim.state_hash()),
        passed,
        notes,
    }
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

// ---------------------------------------------------------------------------
// Headless GPU rendering
// ---------------------------------------------------------------------------

/// Measure raw simulation throughput (no rendering) for a project.
pub fn profile(project: &Project, scene: Option<&str>, ticks: u32) -> Result<Value> {
    let (mut sim, _) = load_sim(project, scene)?;
    let ticks = ticks.max(1);
    let t0 = std::time::Instant::now();
    sim.step_n(ticks);
    let elapsed = t0.elapsed().as_secs_f64().max(1e-9);
    let per_tick = elapsed / ticks as f64;
    let headroom = (1.0 / 60.0) / per_tick;
    Ok(serde_json::json!({
        "ticks": ticks,
        "elapsed_ms": (elapsed * 1000.0 * 100.0).round() / 100.0,
        "ms_per_tick": (per_tick * 1000.0 * 1000.0).round() / 1000.0,
        "ticks_per_second": (ticks as f64 / elapsed).round(),
        "realtime_headroom_x": (headroom * 10.0).round() / 10.0,
        "entities": sim.ids.len(),
        "scripts": sim.scripts.len(),
        "native_scripts": sim.scripts.iter().filter(|s| crate::native::is_native(&s.module)).count(),
        "particles": sim.particles.len(),
        "contacts": sim.contacts.len(),
        "hash": format!("{:016x}", sim.state_hash()),
        "errors": sim.errors,
    }))
}

/// Render the current sim state of a project/scene to a PNG.
pub fn shot_to_png(project: &Project, gpu: &mut Gpu, scene: &Scene, sim: &Sim, width: u32, height: u32, path: &Path) -> Result<()> {
    let data: RenderData = render::build_render(project, scene, sim, width, height);
    render::render_to_png(gpu, &data, width, height, path)
}

// ---------------------------------------------------------------------------
// Asset import (AI-generated models -> project asset + optional entity)
// ---------------------------------------------------------------------------

#[derive(Default, Clone, Debug)]
pub struct ImportOpts {
    pub name: Option<String>,
    pub id: Option<String>,
    pub position: Option<[f32; 3]>,
    pub scale: Option<f32>,
    /// "static" (default) | "dynamic" | "none"
    pub collider: Option<String>,
    pub scene: Option<String>,
}

/// Copy a .glb/.obj model into `<project>/assets/`, inspect it, and optionally append
/// an entity (mesh + auto-sized box collider) to a scene. Validated before writing.
pub fn import_model(project: &Project, src: &Path, opts: &ImportOpts) -> Result<serde_json::Value> {
    let model = assets::load_model(src)?;
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("glb").to_ascii_lowercase();
    let raw_name = opts.name.clone().unwrap_or_else(|| src.file_stem().and_then(|s| s.to_str()).unwrap_or("model").to_string());
    let clean: String = raw_name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' }).collect();
    let clean = if clean.is_empty() { "model".to_string() } else { clean };
    let fname = format!("{clean}.{ext}");
    let assets_dir = project.root.join("assets");
    std::fs::create_dir_all(&assets_dir)?;
    let dst = assets_dir.join(&fname);
    let same = std::fs::canonicalize(src).ok() == std::fs::canonicalize(&dst).ok();
    if !same {
        std::fs::copy(src, &dst).with_context(|| format!("copy {} -> {}", src.display(), dst.display()))?;
    }
    // OBJ companion files: copy the referenced .mtl and its map_Kd textures next to the model
    if ext == "obj" {
        let src_dir = src.parent().unwrap_or_else(|| Path::new("."));
        if let Ok(txt) = std::fs::read_to_string(src) {
            for line in txt.lines() {
                if let Some(rest) = line.trim().strip_prefix("mtllib ") {
                    let mname = rest.trim();
                    let from = src_dir.join(mname);
                    let to = assets_dir.join(mname);
                    if from.is_file() && from != to {
                        let _ = std::fs::copy(&from, &to);
                    }
                    if let Ok(mtl) = std::fs::read_to_string(&from) {
                        for ml in mtl.lines() {
                            if let Some(rest) = ml.trim().strip_prefix("map_Kd ") {
                                if let Some(fname_t) = rest.split_whitespace().last() {
                                    let tf = src_dir.join(fname_t);
                                    let tt = assets_dir.join(fname_t);
                                    if tf.is_file() && tf != tt {
                                        let _ = std::fs::copy(&tf, &tt);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let rel = format!("assets/{fname}");
    let size = model.bounds_size();
    let mut out = serde_json::json!({
        "asset": rel,
        "file": dst.display().to_string(),
        "model": assets::summarize(&model),
    });

    if let Some(id) = &opts.id {
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            bail!("invalid entity id `{id}`");
        }
        let scene = opts.scene.as_deref();
        let mut v = project.load_scene_value(scene)?;
        {
            let ents = v.get_mut("entities").and_then(|e| e.as_array_mut()).ok_or_else(|| anyhow!("scene has no entities array"))?;
            if ents.iter().any(|e| e.get("id").and_then(|x| x.as_str()) == Some(id.as_str())) {
                bail!("entity id `{id}` already exists in the scene");
            }
            let scale = opts.scale.unwrap_or(1.0);
            let collider = opts.collider.clone().unwrap_or_else(|| "static".into());
            let pos = opts.position.unwrap_or([0.0, -model.bounds_min[1] * scale, 0.0]);
            let mut comps = vec![serde_json::json!({
                "type": "mesh",
                "shape": format!("model:{rel}"),
                "material": { "color": [1.0, 1.0, 1.0] }
            })];
            if collider != "none" {
                comps.push(serde_json::json!({
                    "type": "collider", "shape": "box",
                    "size": [size[0].max(0.05), size[1].max(0.05), size[2].max(0.05)]
                }));
                comps.push(serde_json::json!({
                    "type": "rigidbody",
                    "kind": if collider == "dynamic" { "dynamic" } else { "static" },
                    "radius": (size[0].max(size[2]) * 0.5).max(0.05)
                }));
            }
            ents.push(serde_json::json!({
                "id": id,
                "tags": ["model"],
                "transform": { "position": pos, "rotation": [0.0, 0.0, 0.0], "scale": [scale, scale, scale] },
                "components": comps
            }));
        }
        let findings = validate::validate_value(project, &v);
        let errs: Vec<String> = findings.iter().filter(|f| f.severity == "error").map(|f| format!("{}: {}", f.code, f.message)).collect();
        if !errs.is_empty() {
            bail!("scene validation failed (nothing written): {}", errs.join("; "));
        }
        let path = project.scene_path(scene);
        std::fs::write(&path, serde_json::to_string_pretty(&v)?)?;
        out["entity"] = serde_json::json!(id);
        out["position"] = serde_json::json!(opts.position.unwrap_or([0.0, -model.bounds_min[1] * opts.scale.unwrap_or(1.0), 0.0]));
        out["colliderSize"] = serde_json::json!(size);
    }
    Ok(out)
}
