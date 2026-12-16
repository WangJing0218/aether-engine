//! Interactive window player (winit 0.29 + wgpu surface). WASD/arrows move, Space jumps,
//! R restarts, Esc quits. The simulation always runs at the fixed tick rate.
#![allow(dead_code)]

use crate::headless;
use crate::project::{Project, Scene};
use crate::render::{self, Gpu};
use crate::sim::Sim;
use anyhow::Result;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use winit::event::{ElementState, Event, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::WindowBuilder;

struct State {
    window: Arc<winit::window::Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    project: Project,
    scene_name: Option<String>,
    scene: Scene,
    sim: Sim,
    last: Instant,
    acc: f32,
    fps_t: f32,
    frames: u32,
    fps: f32,
    title_t: f32,
    sig: u64,
    watch_t: Instant,
    reload_flash: f32,
}

/// Signature of scenes / behaviours / assets so `aether run` can hot-reload on file changes.
fn project_sig(root: &std::path::Path) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut add = |p: &std::path::Path| {
        if let Ok(md) = std::fs::metadata(p) {
            let t = md.modified().ok().and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_nanos() as u64).unwrap_or(0);
            h ^= t ^ md.len().wrapping_mul(0x9E37_79B9_7F4A_7C15);
            h = h.wrapping_mul(0x100_0000_01b3);
        }
    };
    add(&root.join("aether.project.json"));
    for dir in ["scenes", "behaviours", "assets"] {
        if let Ok(rd) = std::fs::read_dir(root.join(dir)) {
            let mut paths: Vec<_> = rd.flatten().map(|e| e.path()).collect();
            paths.sort();
            for p in paths {
                add(&p);
            }
        }
    }
    h
}

pub fn run_window(root: &PathBuf, scene: Option<&str>) -> Result<()> {
    let project = Project::open(root)?;
    run_window_project(project, scene)
}

/// Open the interactive window for an already-loaded project (disk or encrypted pack).
pub fn run_window_project(project: Project, scene: Option<&str>) -> Result<()> {
    let (sim, value) = headless::load_sim(&project, scene)?;
    let parsed = Scene::parse(&value)?;
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let res = project.manifest.resolution;
    let window = Arc::new(
        WindowBuilder::new()
            .with_title(format!("{} — Aether Engine", project.manifest.name))
            .with_inner_size(winit::dpi::LogicalSize::new(res[0] as f64, res[1] as f64))
            .build(&event_loop)?,
    );
    let instance = render::create_instance();
    let surface = instance.create_surface(window.clone())?;
    let (adapter, device, queue, info) = render::request_device(&instance, Some(&surface))?;
    let size = window.inner_size();
    let caps = surface.get_capabilities(&adapter);
    let format = caps.formats.iter().find(|f| f.is_srgb()).copied().unwrap_or(caps.formats[0]);
    let config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format,
        width: size.width.max(1),
        height: size.height.max(1),
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: 2,
        alpha_mode: caps.alpha_modes[0],
        view_formats: vec![],
    };
    surface.configure(&device, &config);
    let gpu = Gpu::new(device, queue, info, format);
    let project_root_sig = project.root.clone();
    let project_packed = project.pack.is_some();

    let mut st = State {
        window,
        surface,
        config,
        gpu,
        project,
        scene_name: scene.map(|s| s.to_string()),
        scene: parsed,
        sim,
        last: Instant::now(),
        acc: 0.0,
        fps_t: 0.0,
        frames: 0,
        fps: 0.0,
        title_t: 0.0,
        sig: if project_packed { 0 } else { project_sig(&project_root_sig) },
        watch_t: Instant::now(),
        reload_flash: 0.0,
    };

    event_loop.run(move |event, elwt| match event {
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::CloseRequested => elwt.exit(),
            WindowEvent::Resized(size) => {
                if size.width > 0 && size.height > 0 {
                    st.config.width = size.width;
                    st.config.height = size.height;
                    st.surface.configure(&st.gpu.device, &st.config);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if event.repeat {
                    return;
                }
                let down = event.state == ElementState::Pressed;
                let PhysicalKey::Code(code) = event.physical_key else { return };
                match code {
                    KeyCode::Escape if down => elwt.exit(),
                    KeyCode::KeyR if down => {
                        if let Ok((sim, v)) = headless::load_sim(&st.project, st.scene_name.as_deref()) {
                            st.sim = sim;
                            if let Ok(sc) = Scene::parse(&v) {
                                st.scene = sc;
                            }
                        }
                    }
                    KeyCode::KeyW | KeyCode::ArrowUp => st.sim.set_input("forward", down),
                    KeyCode::KeyS | KeyCode::ArrowDown => st.sim.set_input("back", down),
                    KeyCode::KeyA | KeyCode::ArrowLeft => st.sim.set_input("left", down),
                    KeyCode::KeyD | KeyCode::ArrowRight => st.sim.set_input("right", down),
                    KeyCode::Space => st.sim.set_input("jump", down),
                    KeyCode::KeyJ | KeyCode::KeyK | KeyCode::KeyE => st.sim.set_input("attack", down),
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - st.last).as_secs_f32().min(0.1);
                st.last = now;
                let step = st.sim.dt();
                st.acc = (st.acc + dt).min(0.25);
                let mut n = 0;
                while st.acc >= step && n < 8 {
                    st.sim.step();
                    st.acc -= step;
                    n += 1;
                }
                // play queued sound effects
                for name in st.sim.audio.drain(..) {
                    crate::audio::sfx(&name);
                }
                // hot reload: watch scenes / behaviours / assets and rebuild the sim on change
                if st.reload_flash > 0.0 {
                    st.reload_flash = (st.reload_flash - dt).max(0.0);
                }
                if st.project.pack.is_none() && st.watch_t.elapsed().as_secs_f32() > 0.6 {
                    st.watch_t = now;
                    let sig = project_sig(&st.project.root);
                    if sig != st.sig {
                        st.sig = sig;
                        if let Ok((sim, v)) = headless::load_sim(&st.project, st.scene_name.as_deref()) {
                            st.sim = sim;
                            if let Ok(sc) = Scene::parse(&v) {
                                st.scene = sc;
                            }
                            st.reload_flash = 2.0;
                        }
                    }
                }
                let frame = match st.surface.get_current_texture() {
                    Ok(f) => f,
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        st.surface.configure(&st.gpu.device, &st.config);
                        return;
                    }
                    Err(_) => return,
                };
                let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
                let data = render::build_render(&st.project, &st.scene, &st.sim, st.config.width, st.config.height);
                st.gpu.render(&view, st.config.width, st.config.height, &data);
                frame.present();

                st.frames += 1;
                st.fps_t += dt;
                if st.fps_t >= 0.5 {
                    st.fps = st.frames as f32 / st.fps_t;
                    st.frames = 0;
                    st.fps_t = 0.0;
                }
                st.title_t += dt;
                if st.title_t > 0.2 {
                    st.title_t = 0.0;
                    let remaining = (0..st.sim.ids.len())
                        .filter(|&i| st.sim.active[i] && st.sim.tags[i].iter().any(|t| t == "orb"))
                        .count();
                    let status = match st.sim.outcome.as_deref() {
                        Some("win") => "YOU WIN — press R to play again".to_string(),
                        _ => format!("Orbs left: {remaining}"),
                    };
                    let reload = if st.reload_flash > 0.0 { "RELOADED — " } else { "" };
                    st.window.set_title(&format!("{}{} — {} — {:.0} fps", reload, st.project.manifest.name, status, st.fps));
                }
            }
            _ => {}
        },
        Event::AboutToWait => st.window.request_redraw(),
        _ => {}
    })?;
    Ok(())
}
