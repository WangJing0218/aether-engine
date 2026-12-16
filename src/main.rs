mod assets;
mod audio;
mod font;
mod headless;
mod math;
mod mcp;
mod mesh;
mod native;
mod pack;
mod physics;
mod project;
mod render;
mod script;
mod sim;
mod template;
mod templates_more;
mod validate;
mod window;

use clap::{Parser, Subcommand};
use project::Project;
use serde_json::json;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "aether", version, about = "Aether Engine — a tiny, deterministic, AI-native game engine written in Rust")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Create a new project (templates: garden, empty)
    New {
        dir: PathBuf,
        #[arg(long, default_value = "garden")]
        template: String,
    },
    /// Validate a scene against the engine contract (rule codes AE1xx/AE2xx)
    Validate {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long)]
        scene: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Headless deterministic playtest with scripted input (no window, no GPU)
    Play {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value_t = 600)]
        ticks: u32,
        /// e.g. "0+forward, 120+jump, 121-jump"
        #[arg(long)]
        input: Option<String>,
        #[arg(long)]
        scene: Option<String>,
        #[arg(long)]
        full: bool,
        /// Run twice and verify identical state hashes
        #[arg(long)]
        determinism: bool,
    },
    /// Autopilot playtest: a built-in bot tries to finish the game
    Bot {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value_t = 3600)]
        max_ticks: u32,
        #[arg(long)]
        scene: Option<String>,
    },
    /// Render a frame (or a sequence of frames) offscreen to PNG
    Shot {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1600)]
        width: u32,
        #[arg(long, default_value_t = 900)]
        height: u32,
        #[arg(long, default_value_t = 0)]
        ticks: u32,
        #[arg(long)]
        input: Option<String>,
        #[arg(long)]
        scene: Option<String>,
        /// Comma separated ticks to capture, e.g. "0,60,120" (overrides --ticks)
        #[arg(long)]
        seq: Option<String>,
        /// Let the autopilot bot play for --ticks ticks before capturing
        #[arg(long)]
        bot: bool,
    },
    /// Open the interactive window (WASD / arrows / Space, R to restart, Esc to quit)
    Run {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long)]
        scene: Option<String>,
    },
    /// Run the MCP server on stdio so an AI assistant can drive the engine
    Mcp {
        #[arg(default_value = ".")]
        project: PathBuf,
    },
    /// Export a protected single-file player (AES-256-GCM encrypted pack appended to Game.exe)
    Export {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value = "dist")]
        out: PathBuf,
        /// Write the old plain folder (loose JSON / scripts / assets) instead of the encrypted exe
        #[arg(long)]
        plain: bool,
    },
    /// Measure simulation speed: ms per tick, ticks per second, realtime headroom
    Profile {
        #[arg(default_value = ".")]
        project: PathBuf,
        #[arg(long, default_value_t = 600)]
        ticks: u32,
        #[arg(long)]
        scene: Option<String>,
    },
    /// Show GPU adapter and engine info
    Doctor,
    /// Explain a validation rule code, or list every rule
    Rules { code: Option<String> },
    /// Print a project summary
    Info {
        #[arg(default_value = ".")]
        project: PathBuf,
    },
    /// Inspect a .glb/.obj model: bounds, triangles, materials, textures
    InspectModel { path: PathBuf },
    /// Import a .glb/.obj model into a project (copies to assets/, optionally adds an entity with auto collider)
    ImportModel {
        #[arg(default_value = ".")]
        project: PathBuf,
        path: PathBuf,
        /// Asset name inside assets/ (defaults to the file stem)
        #[arg(long)]
        name: Option<String>,
        /// Also add an entity with this id to the scene
        #[arg(long)]
        id: Option<String>,
        /// Entity position x,y,z (defaults to resting on y=0)
        #[arg(long)]
        pos: Option<String>,
        #[arg(long)]
        scale: Option<f32>,
        /// static | dynamic | none
        #[arg(long, default_value = "static")]
        collider: String,
        #[arg(long)]
        scene: Option<String>,
    },
}

fn main() {
    // Protected single-file player: if this executable carries an appended encrypted pack,
    // run the game directly (window by default, or `--shot out.png [--ticks N]` / `--info`).
    if let Some(pack) = pack::load_embedded() {
        if let Err(e) = run_packed(pack) {
            eprintln!("aether player: {e:#}");
            std::process::exit(1);
        }
        return;
    }
    let cli = Cli::parse();
    if let Err(e) = run(cli) {
        eprintln!("aether: {e:#}");
        std::process::exit(1);
    }
}

/// Entry point of an exported, encrypted single-file game.
fn run_packed(pack: pack::Pack) -> anyhow::Result<()> {
    let project = Project::from_pack(pack)?;
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut shot: Option<String> = None;
    let mut ticks: u32 = 0;
    let mut width: u32 = 1600;
    let mut height: u32 = 900;
    let mut info = false;
    let mut validate_only = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--info" => info = true,
            "--validate" => validate_only = true,
            "--shot" => {
                i += 1;
                shot = args.get(i).cloned();
            }
            "--ticks" => {
                i += 1;
                ticks = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(0);
            }
            "--width" => {
                i += 1;
                width = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(1600);
            }
            "--height" => {
                i += 1;
                height = args.get(i).and_then(|v| v.parse().ok()).unwrap_or(900);
            }
            _ => {}
        }
        i += 1;
    }
    if info {
        let entries = project.pack.as_ref().map(|p| p.names()).unwrap_or_default();
        println!("{}", serde_json::to_string_pretty(&json!({
            "name": project.manifest.name,
            "engine": project.manifest.engine,
            "protected": true,
            "pack_entries": entries.len(),
            "entries": entries,
        }))?);
        return Ok(());
    }
    if validate_only {
        let v = project.load_scene_value(None)?;
        let f = validate::validate_value(&project, &v);
        println!("{}", serde_json::to_string_pretty(&json!({"ok": !validate::has_errors(&f), "findings": f}))?);
        return Ok(());
    }
    if let Some(out) = shot {
        let (mut sim, v) = headless::load_sim(&project, None)?;
        let parsed = project::Scene::parse(&v)?;
        headless::simulate(&mut sim, ticks, &[]);
        let instance = render::create_instance();
        let (_a, device, queue, ginfo) = render::request_device(&instance, None)?;
        let mut gpu = render::Gpu::new(device, queue, ginfo, wgpu::TextureFormat::Rgba8UnormSrgb);
        headless::shot_to_png(&project, &mut gpu, &parsed, &sim, width, height, std::path::Path::new(&out))?;
        println!("{}", json!({"out": out, "tick": sim.tick, "hash": format!("{:016x}", sim.state_hash()), "errors": sim.errors}));
        return Ok(());
    }
    window::run_window_project(project, None)
}

fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.cmd {
        Cmd::New { dir, template } => {
            let written = template::create_project(&dir, &template)?;
            println!("Created project `{}` in {}", dir.file_name().and_then(|s| s.to_str()).unwrap_or("project"), dir.display());
            for w in &written {
                println!("  + {w}");
            }
            println!("\nNext: aether validate {} && aether shot {} --out shot.png && aether run {}", dir.display(), dir.display(), dir.display());
            Ok(())
        }
        Cmd::Validate { project, scene, json } => {
            let p = Project::open(&project)?;
            let v = p.load_scene_value(scene.as_deref())?;
            let findings = validate::validate_value(&p, &v);
            let errs = findings.iter().filter(|f| f.severity == "error").count();
            let warns = findings.iter().filter(|f| f.severity == "warning").count();
            if json {
                println!("{}", serde_json::to_string_pretty(&json!({"ok": errs == 0, "errors": errs, "warnings": warns, "findings": findings}))?);
            } else if findings.is_empty() {
                println!("OK  {} — scene is valid (0 errors, 0 warnings)", p.manifest.name);
            } else {
                for f in &findings {
                    let ent = f.entity.as_deref().map(|e| format!(" [{e}]")).unwrap_or_default();
                    println!("{:<7} {}{}  {}", f.severity, f.code, ent, f.message);
                    if let Some(h) = &f.hint {
                        println!("        hint: {h}");
                    }
                }
                println!("{} error(s), {} warning(s)", errs, warns);
            }
            if errs > 0 {
                std::process::exit(2);
            }
            Ok(())
        }
        Cmd::Play { project, ticks, input, scene, full, determinism } => {
            let p = Project::open(&project)?;
            let inputs = match &input {
                Some(s) => headless::parse_input_spec(s)?,
                None => vec![],
            };
            let (mut sim, _) = headless::load_sim(&p, scene.as_deref())?;
            headless::simulate(&mut sim, ticks, &inputs);
            let mut report = sim.state_json(full);
            if determinism {
                let (mut sim2, _) = headless::load_sim(&p, scene.as_deref())?;
                headless::simulate(&mut sim2, ticks, &inputs);
                let same = sim2.state_hash() == sim.state_hash();
                report["deterministic"] = json!(same);
                report["hash2"] = json!(format!("{:016x}", sim2.state_hash()));
            }
            println!("{}", serde_json::to_string_pretty(&report)?);
            Ok(())
        }
        Cmd::Bot { project, max_ticks, scene } => {
            let p = Project::open(&project)?;
            let (mut sim, _) = headless::load_sim(&p, scene.as_deref())?;
            let t0 = std::time::Instant::now();
            let report = headless::autopilot(&mut sim, max_ticks);
            let mut v = serde_json::to_value(&report)?;
            v["elapsed_ms"] = json!(t0.elapsed().as_millis() as u64);
            println!("{}", serde_json::to_string_pretty(&v)?);
            if !report.passed {
                std::process::exit(3);
            }
            Ok(())
        }
        Cmd::Shot { project, out, width, height, ticks, input, scene, seq, bot } => {
            let p = Project::open(&project)?;
            let inputs = match &input {
                Some(s) => headless::parse_input_spec(s)?,
                None => vec![],
            };
            let (mut sim, v) = headless::load_sim(&p, scene.as_deref())?;
            let parsed = project::Scene::parse(&v)?;
            let instance = render::create_instance();
            let (_adapter, device, queue, info) = render::request_device(&instance, None)?;
            let mut gpu = render::Gpu::new(device, queue, info, wgpu::TextureFormat::Rgba8UnormSrgb);
            if bot {
                let _ = headless::autopilot(&mut sim, ticks.max(1));
            }
            let targets: Vec<u32> = match seq {
                Some(s) => s.split(',').map(|x| x.trim().parse::<u32>().map_err(|_| anyhow::anyhow!("bad tick in --seq"))).collect::<Result<Vec<_>, _>>()?,
                None => vec![ticks],
            };
            for (k, &target_tick) in targets.iter().enumerate() {
                let advance = target_tick.saturating_sub(sim.tick as u32);
                headless::simulate(&mut sim, advance, &inputs);
                let path = if targets.len() > 1 {
                    let stem = out.file_stem().and_then(|s| s.to_str()).unwrap_or("shot");
                    let ext = out.extension().and_then(|s| s.to_str()).unwrap_or("png");
                    out.with_file_name(format!("{stem}_{k:03}.{ext}"))
                } else {
                    out.clone()
                };
                headless::shot_to_png(&p, &mut gpu, &parsed, &sim, width, height, &path)?;
                println!("{}", json!({"out": path.display().to_string(), "tick": sim.tick, "width": width, "height": height, "hash": format!("{:016x}", sim.state_hash())}));
            }
            Ok(())
        }
        Cmd::Run { project, scene } => window::run_window(&project, scene.as_deref()),
        Cmd::Mcp { project } => mcp::serve(&project),
        Cmd::Export { project, out, plain } => {
            let p = Project::open(&project)?;
            // sanity check: the project must load and validate before export
            let (sim, _v) = headless::load_sim(&p, None)?;
            let _ = sim;
            std::fs::create_dir_all(&out)?;
            if plain {
                let exe = std::env::current_exe()?;
                let game = out.join("Game.exe");
                std::fs::copy(&exe, &game)?;
                for f in ["aether.project.json"] {
                    std::fs::copy(p.root.join(f), out.join(f))?;
                }
                copy_dir(&p.root.join("scenes"), &out.join("scenes"))?;
                copy_dir(&p.root.join("behaviours"), &out.join("behaviours"))?;
                if p.root.join("assets").is_dir() {
                    copy_dir(&p.root.join("assets"), &out.join("assets"))?;
                }
                std::fs::write(out.join("Play.bat"), "@echo off\r\ncd /d \"%~dp0\"\r\n\"%~dp0Game.exe\" run \"%~dp0.\"\r\n")?;
                let size = std::fs::metadata(&game)?.len();
                println!("{}", serde_json::to_string_pretty(&json!({
                    "exported": out.display().to_string(),
                    "exe": game.display().to_string(),
                    "exe_bytes": size,
                    "protected": false,
                    "note": "Plain export: project files are readable next to Game.exe (dev / debugging only)."
                }))?);
                return Ok(());
            }
            // protected export: encrypt everything into the executable itself
            let salt = pack::salt_from_project(&p.root);
            let pack_bytes = pack::build_pack(&p.root, salt)?;
            let mut files = vec!["aether.project.json".to_string()];
            for d in ["scenes", "behaviours", "assets"] {
                collect_rel(&p.root, d, &mut files);
            }
            let n_files = files.len();
            let mut exe = std::fs::read(std::env::current_exe()?)?;
            let base_len = exe.len();
            pack::append_to_exe(&mut exe, &pack_bytes);
            let game = out.join("Game.exe");
            std::fs::write(&game, &exe)?;
            println!("{}", serde_json::to_string_pretty(&json!({
                "exported": out.display().to_string(),
                "exe": game.display().to_string(),
                "exe_bytes": exe.len(),
                "engine_bytes": base_len,
                "pack_bytes": pack_bytes.len(),
                "protected": true,
                "crypto": "AES-256-GCM (per-build salt, per-file nonce)",
                "files": n_files,
                "note": "Single encrypted executable. Scenes, scripts and assets live inside Game.exe and are decrypted in memory at runtime — nothing readable on disk. Double-click Game.exe to play."
            }))?);
            Ok(())
        }
        Cmd::Profile { project, ticks, scene } => {
            let p = Project::open(&project)?;
            let v = headless::profile(&p, scene.as_deref(), ticks)?;
            println!("{}", serde_json::to_string_pretty(&v)?);
            Ok(())
        }
        Cmd::Doctor => {
            let instance = render::create_instance();
            let (_a, _d, _q, info) = render::request_device(&instance, None)?;
            let exe = std::env::current_exe()?;
            let size = std::fs::metadata(&exe)?.len();
            println!("{}", serde_json::to_string_pretty(&json!({
                "engine": format!("aether {}", project::ENGINE_VERSION),
                "gpu": info,
                "binary": exe.display().to_string(),
                "binary_bytes": size,
                "binary_mb": (size as f64 / 1048576.0 * 10.0).round() / 10.0,
                "platform": std::env::consts::OS,
                "tick_rate": 60
            }))?);
            Ok(())
        }
        Cmd::Rules { code } => {
            match code {
                Some(c) => match validate::explain(&c) {
                    Some(v) => println!("{}", serde_json::to_string_pretty(&v)?),
                    None => {
                        eprintln!("aether: unknown rule code `{c}`");
                        std::process::exit(1);
                    }
                },
                None => {
                    for (c, sev, title, desc) in validate::rule_table() {
                        println!("{c}  {sev:<7} {title}\n         {desc}");
                    }
                }
            }
            Ok(())
        }
        Cmd::InspectModel { path } => {
            let m = assets::load_model(&path)?;
            println!("{}", serde_json::to_string_pretty(&assets::summarize(&m))?);
            Ok(())
        }
        Cmd::ImportModel { project, path, name, id, pos, scale, collider, scene } => {
            let p = Project::open(&project)?;
            let position = match pos {
                Some(s) => {
                    let v: Vec<f32> = s.split(',').map(|x| x.trim().parse::<f32>()).collect::<Result<Vec<_>, _>>().map_err(|_| anyhow::anyhow!("--pos expects x,y,z numbers"))?;
                    if v.len() != 3 {
                        anyhow::bail!("--pos expects x,y,z");
                    }
                    Some([v[0], v[1], v[2]])
                }
                None => None,
            };
            let opts = headless::ImportOpts { name, id, position, scale, collider: Some(collider), scene };
            let out = headless::import_model(&p, &path, &opts)?;
            println!("{}", serde_json::to_string_pretty(&out)?);
            Ok(())
        }
        Cmd::Info { project } => {
            let p = Project::open(&project)?;
            println!("{}", serde_json::to_string_pretty(&json!({
                "name": p.manifest.name,
                "root": p.root.display().to_string(),
                "engine": p.manifest.engine,
                "main_scene": p.manifest.main_scene,
                "tick_rate": p.manifest.tick_rate,
                "resolution": p.manifest.resolution,
                "scenes": p.list_scenes(),
                "behaviours": p.list_behaviours(),
            }))?);
            Ok(())
        }
    }
}

fn collect_rel(root: &std::path::Path, rel: &str, out: &mut Vec<String>) {
    let dir = root.join(rel);
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_file() {
                out.push(format!("{rel}/{name}"));
            } else if p.is_dir() {
                collect_rel(root, &format!("{rel}/{name}"), out);
            }
        }
    }
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) -> anyhow::Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &to)?;
        } else {
            std::fs::copy(e.path(), to)?;
        }
    }
    Ok(())
}
