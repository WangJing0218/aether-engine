//! wgpu renderer: shadow map -> HDR MSAA main pass (sky + instanced PBR-lite + water)
//! -> bloom chain -> ACES composite.
#![allow(dead_code)]

use crate::assets::{self, AnimChannel, Clip, Model, TexImage};
use crate::font;
use crate::math::*;
use crate::mesh::{self, Vertex};
use crate::project::{Project, Scene};
use crate::script::HudCmd;
use crate::sim::Sim;
use anyhow::{anyhow, Result};
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

pub const SHADOW_SIZE: u32 = 2048;
const MSAA: u32 = 4;

// ---------------------------------------------------------------------------
// Tiny executor (no external runtime needed)
// ---------------------------------------------------------------------------

pub fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    fn noop(_: *const ()) {}
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

pub fn create_instance() -> wgpu::Instance {
    wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::all(), ..Default::default() })
}

pub fn request_device(
    instance: &wgpu::Instance,
    compatible_surface: Option<&wgpu::Surface<'static>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue, String)> {
    let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface,
        force_fallback_adapter: false,
    }))
    .ok_or_else(|| anyhow!("no suitable GPU adapter found"))?;
    let info = adapter.get_info();
    let desc = format!("{} ({:?}, {:?})", info.name, info.backend, info.device_type);
    let (device, queue) = block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("aether"),
            required_features: wgpu::Features::empty(),
            required_limits: adapter.limits(),
        },
        None,
    ))?;
    Ok((adapter, device, queue, desc))
}

// ---------------------------------------------------------------------------
// GPU data layouts
// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct InstanceRaw {
    pub model: [[f32; 4]; 4],
    pub color: [f32; 4],
    pub params: [f32; 4],
    pub emissive: [f32; 4],
    pub extra: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct FrameUniform {
    pub view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub cam_pos: [f32; 4],
    pub sun_dir: [f32; 4],
    pub sun_color: [f32; 4],
    pub amb_sky: [f32; 4],
    pub amb_ground: [f32; 4],
    pub fog: [f32; 4],
    pub sky_top: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_bottom: [f32; 4],
    pub sky_sun: [f32; 4],
    pub sky_params: [f32; 4],
    pub render_params: [f32; 4],
    pub shadow_texel: [f32; 4],
    pub point_pos: [[f32; 4]; 8],
    pub point_col: [[f32; 4]; 8],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct SkinnedVertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub joints: [f32; 4],
    pub weights: [f32; 4],
}

/// One skinned mesh draw: single instance + its bone palette (evaluated on the CPU per frame).
pub struct SkinnedDraw {
    pub key: String,
    pub inst: InstanceRaw,
    pub palette: Vec<[[f32; 4]; 4]>,
    pub cast_shadow: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct ParticleRaw {
    pub pos_size: [f32; 4],
    pub color: [f32; 4],
    pub extra: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct HudInstance {
    pub rect: [f32; 4],
    pub uv: [f32; 4],
    pub color: [f32; 4],
}

pub struct RenderData {
    pub instances: HashMap<String, Vec<InstanceRaw>>,
    pub shadow_instances: HashMap<String, Vec<InstanceRaw>>,
    /// Imported models used this frame, keyed by their `model:<path>` shape string.
    pub models: HashMap<String, Arc<Model>>,
    /// Additive glow particles / shockwave rings.
    pub particles: Vec<ParticleRaw>,
    /// Screen flash rgb + strength.
    pub flash: [f32; 4],
    /// HUD quads (virtual 720p pixels, scaled by the renderer).
    pub hud: Vec<HudInstance>,
    /// Skinned model draws (glTF skeletal animation).
    pub skinned_draws: Vec<SkinnedDraw>,
    pub uniform: FrameUniform,
}

// ---------------------------------------------------------------------------
// glTF skeletal animation sampling (CPU side, deterministic)
// ---------------------------------------------------------------------------

fn sample_channel(ch: &AnimChannel, t: f32, out: &mut [f32; 4], comps: usize) {
    let n = ch.times.len();
    if n == 0 {
        return;
    }
    let (t0, t1, i0, i1) = if t <= ch.times[0] {
        (ch.times[0], ch.times[0], 0usize, 0usize)
    } else if t >= ch.times[n - 1] {
        (ch.times[n - 1], ch.times[n - 1], n - 1, n - 1)
    } else {
        let (mut lo, mut hi) = (0usize, n - 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if ch.times[mid] <= t {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (ch.times[lo], ch.times[hi], lo, hi)
    };
    let w = if t1 > t0 { ((t - t0) / (t1 - t0)).clamp(0.0, 1.0) } else { 0.0 };
    for c in 0..comps {
        let a = ch.values[i0 * comps + c];
        let b = ch.values[i1 * comps + c];
        out[c] = a + (b - a) * w;
    }
}

/// Evaluate all node world matrices at `time` for an optional clip (bind pose when None).
fn pose_trs(model: &Model, clip: Option<&Clip>, time: f32) -> (Vec<V3>, Vec<[f32; 4]>, Vec<V3>) {
    let n = model.nodes.len();
    let mut lt: Vec<V3> = model.nodes.iter().map(|nd| nd.t).collect();
    let mut lr: Vec<[f32; 4]> = model.nodes.iter().map(|nd| nd.r).collect();
    let mut ls: Vec<V3> = model.nodes.iter().map(|nd| nd.s).collect();
    if let Some(c) = clip {
        for ch in &c.channels {
            if ch.node >= n {
                continue;
            }
            match ch.path {
                0 => {
                    let mut v = [0.0f32; 4];
                    sample_channel(ch, time, &mut v, 3);
                    lt[ch.node] = [v[0], v[1], v[2]];
                }
                1 => {
                    let mut v = [0.0f32; 4];
                    sample_channel(ch, time, &mut v, 4);
                    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] + v[3] * v[3]).sqrt().max(1e-6);
                    lr[ch.node] = [v[0] / l, v[1] / l, v[2] / l, v[3] / l];
                }
                _ => {
                    let mut v = [0.0f32; 4];
                    sample_channel(ch, time, &mut v, 3);
                    ls[ch.node] = [v[0], v[1], v[2]];
                }
            }
        }
    }
    (lt, lr, ls)
}

fn build_worlds(model: &Model, lt: &[V3], lr: &[[f32; 4]], ls: &[V3]) -> Vec<Mat4> {
    let mut world = vec![Mat4::IDENTITY; model.nodes.len()];
    for &i in &model.eval_order {
        let local = mat4_from_quat_scale_translation(lr[i], ls[i], lt[i]);
        world[i] = match model.nodes[i].parent {
            Some(p) => world[p].mul(&local),
            None => local,
        };
    }
    world
}

fn pose_worlds(model: &Model, clip: Option<&Clip>, time: f32) -> Vec<Mat4> {
    let (lt, lr, ls) = pose_trs(model, clip, time);
    build_worlds(model, &lt, &lr, &ls)
}

/// Cross-fade between two clips: alpha 0 = clip A, 1 = clip B (local TRS are blended, then worlds built).
fn pose_worlds_blend(model: &Model, ca: Option<&Clip>, ta: f32, cb: Option<&Clip>, tb: f32, alpha: f32) -> Vec<Mat4> {
    let (ta_, ra_, sa_) = pose_trs(model, ca, ta);
    let (tb_, rb_, sb_) = pose_trs(model, cb, tb);
    let n = model.nodes.len();
    let mut lt = Vec::with_capacity(n);
    let mut lr = Vec::with_capacity(n);
    let mut ls = Vec::with_capacity(n);
    for i in 0..n {
        lt.push(lerp3(ta_[i], tb_[i], alpha));
        ls.push(lerp3(sa_[i], sb_[i], alpha));
        let mut q = [0.0f32; 4];
        for c in 0..4 {
            q[c] = ra_[i][c] + (rb_[i][c] - ra_[i][c]) * alpha;
        }
        let l = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt().max(1e-6);
        lr.push([q[0] / l, q[1] / l, q[2] / l, q[3] / l]);
    }
    build_worlds(model, &lt, &lr, &ls)
}

/// Pose worlds for entity `i`, taking an active cross-fade into account.
fn entity_pose_worlds(m: &Model, sim: &Sim, i: usize) -> Vec<Mat4> {
    let cur = m.clips.iter().find(|c| c.name == sim.anim_name[i]).or_else(|| m.clips.first());
    let prev = m.clips.iter().find(|c| c.name == sim.anim_prev[i]);
    match prev {
        Some(pc) if sim.anim_blend[i] > 0.0 && sim.anim_blend_dur[i] > 0.0 && cur.map(|c| c.name.as_str()) != Some(pc.name.as_str()) => {
            let alpha = (1.0 - sim.anim_blend[i] / sim.anim_blend_dur[i]).clamp(0.0, 1.0);
            pose_worlds_blend(m, Some(pc), sim.anim_prev_time[i], cur, sim.anim_time[i], alpha)
        }
        _ => pose_worlds(m, cur, sim.anim_time[i]),
    }
}

/// Load (and cache) a model shape for rendering, disk or encrypted pack.
fn load_shape_model(project: &Project, shape: &str, models: &mut HashMap<String, Arc<Model>>) -> Option<Arc<Model>> {
    if let Some(m) = models.get(shape) {
        return Some(m.clone());
    }
    let rel = shape.strip_prefix("model:")?;
    let loaded = if project.is_packed() {
        match project.read_bytes(rel) {
            Some(bytes) => {
                let ext = rel.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                let stem = rel.rsplit('/').next().unwrap_or(rel).rsplit('.').next().unwrap_or("model").to_string();
                let dir = rel.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
                let side = |n: &str| project.read_bytes(&format!("{dir}/{n}"));
                assets::load_model_cached_bytes(rel, &bytes, &ext, &stem, &side)
            }
            None => Err(anyhow::anyhow!("missing asset {rel}")),
        }
    } else {
        assets::load_model_cached(&project.root.join(rel))
    };
    match loaded {
        Ok(m) => {
            models.insert(shape.to_string(), m.clone());
            Some(m)
        }
        Err(_) => None,
    }
}

/// Build all per-frame render data (instances, lights, camera matrices) from the sim state.
pub fn build_render(project: &crate::project::Project, scene: &Scene, sim: &Sim, width: u32, height: u32) -> RenderData {
    let env = &scene.meta.environment;
    let rd = &scene.meta.render;
    let sun_dir = env.sun_dir();
    let cam = &sim.camera;
    let aspect = width.max(1) as f32 / height.max(1) as f32;
    let view = Mat4::look_at_rh(cam.eye, cam.target, [0.0, 1.0, 0.0]);
    let proj = Mat4::perspective_rh_zo(cam.fov_deg.to_radians(), aspect, 0.1, 900.0);
    let view_proj = proj.mul(&view);
    let inv_view_proj = view_proj.invert();

    // directional light shadow frustum, centred on the camera focus
    let center = cam.target;
    let extent = 26.0f32;
    let up = if sun_dir[1].abs() > 0.97 { [0.0, 0.0, -1.0] } else { [0.0, 1.0, 0.0] };
    let light_eye = add(center, mul(sun_dir, 70.0));
    let light_view = Mat4::look_at_rh(light_eye, center, up);
    let light_proj = Mat4::ortho_rh_zo(-extent, extent, -extent, extent, 1.0, 160.0);
    let light_view_proj = light_proj.mul(&light_view);

    // point lights
    let mut point_pos = [[0.0f32; 4]; 8];
    let mut point_col = [[0.0f32; 4]; 8];
    let mut pc = 0usize;
    for (i, e) in scene.entities.iter().enumerate() {
        if pc >= 8 {
            break;
        }
        if !sim.active[i] {
            continue;
        }
        if let Some((color, intensity, range)) = e.light() {
            let p = sim.pos[i];
            point_pos[pc] = [p[0], p[1], p[2], range];
            point_col[pc] = [color[0], color[1], color[2], intensity];
            pc += 1;
        }
    }

    let uniform = FrameUniform {
        view_proj: *view_proj.cols(),
        inv_view_proj: *inv_view_proj.cols(),
        light_view_proj: *light_view_proj.cols(),
        cam_pos: [cam.eye[0], cam.eye[1], cam.eye[2], sim.time],
        sun_dir: [sun_dir[0], sun_dir[1], sun_dir[2], env.sun.intensity],
        sun_color: [env.sun.color[0], env.sun.color[1], env.sun.color[2], 1.0],
        amb_sky: [env.ambient.sky[0], env.ambient.sky[1], env.ambient.sky[2], env.ambient.intensity],
        amb_ground: [env.ambient.ground[0], env.ambient.ground[1], env.ambient.ground[2], 1.0],
        fog: [env.fog.color[0], env.fog.color[1], env.fog.color[2], env.fog.density * rd.fog],
        sky_top: [env.sky.top[0], env.sky.top[1], env.sky.top[2], 1.0],
        sky_horizon: [env.sky.horizon[0], env.sky.horizon[1], env.sky.horizon[2], 1.0],
        sky_bottom: [env.sky.bottom[0], env.sky.bottom[1], env.sky.bottom[2], 1.0],
        sky_sun: [env.sky.sun_color[0], env.sky.sun_color[1], env.sky.sun_color[2], 1.0],
        sky_params: [env.sky.glow, env.sky.stars, env.sky.sun_size, sim.time],
        render_params: [rd.exposure, rd.bloom, rd.vignette, pc as f32],
        shadow_texel: [1.0 / SHADOW_SIZE as f32, 0.0022, 0.0, 0.0],
        point_pos,
        point_col,
    };

    let mut instances: HashMap<String, Vec<InstanceRaw>> = HashMap::new();
    let mut shadow_instances: HashMap<String, Vec<InstanceRaw>> = HashMap::new();
    let mut models: HashMap<String, Arc<Model>> = HashMap::new();
    let mut skinned_draws: Vec<SkinnedDraw> = Vec::new();
    // entity id -> index (for bone attachment lookups)
    let id_index: HashMap<&str, usize> = scene.entities.iter().enumerate().map(|(i, e)| (e.id.as_str(), i)).collect();
    // parent entity index -> (model, pose worlds) cache for bone-attached children
    let mut attach_cache: HashMap<usize, (Arc<Model>, Vec<Mat4>)> = HashMap::new();
    for (i, e) in scene.entities.iter().enumerate() {
        if !sim.active[i] {
            continue;
        }
        let Some((shape, mat, cast_shadow)) = e.mesh() else { continue };
        // bone attachment: model matrix = parentModel * boneWorld * localTransform
        let attach = e.mesh_attach();
        let model = if let Some((to, bone)) = &attach {
            let mut m = mat4_from_quat_scale_translation(sim.quat[i], sim.scale[i], sim.pos[i]);
            if let Some(&pi) = id_index.get(to.as_str()) {
                let pshape = scene.entities[pi].mesh().map(|x| x.0).unwrap_or("").to_string();
                let p_model_mat = mat4_from_quat_scale_translation(sim.quat[pi], sim.scale[pi], sim.pos[pi]);
                if let Some(pm) = load_shape_model(project, &pshape, &mut models) {
                    let entry = attach_cache.entry(pi).or_insert_with(|| {
                        let w = entity_pose_worlds(&pm, sim, pi);
                        (pm.clone(), w)
                    });
                    let (pm2, worlds) = entry;
                    if let Some(bi) = pm2.nodes.iter().position(|n| n.name == *bone) {
                        if let Some(bw) = worlds.get(bi) {
                            m = p_model_mat.mul(bw).mul(&m);
                        }
                    }
                }
            }
            m
        } else {
            mat4_from_quat_scale_translation(sim.quat[i], sim.scale[i], sim.pos[i])
        };

        // imported model (GLB / OBJ): one instance per primitive, with its own material + texture
        if let Some(rel) = shape.strip_prefix("model:") {
            if let Some(m) = load_shape_model(project, shape, &mut models) {
                let em_override = sim.emissive_override[i];
                // evaluate skeletal pose once per skinned entity (with cross-fade blending)
                let skinned_worlds: Option<Vec<Mat4>> = if m.skinned {
                    Some(entity_pose_worlds(&m, sim, i))
                } else {
                    None
                };
                for (k, prim) in m.primitives.iter().enumerate() {
                    let key = format!("{shape}#{k}");
                    let pm = prim.material;
                    let em = em_override.unwrap_or(pm.emissive);
                    let inst = InstanceRaw {
                        model: *model.cols(),
                        color: [pm.color[0], pm.color[1], pm.color[2], 1.0],
                        params: [
                            pm.roughness,
                            pm.metallic,
                            if em_override.is_some() { 1.0 } else { pm.emissive_strength },
                            if prim.texture.is_some() { 3.0 } else { 0.0 },
                        ],
                        emissive: [em[0], em[1], em[2], 0.0],
                        extra: [0.0, 0.0, 0.0, 0.0],
                    };
                    if let (Some(skin_i), Some(worlds)) = (prim.skin, skinned_worlds.as_ref()) {
                        if let Some(skin) = m.skins.get(skin_i) {
                            // glTF: skinning matrices are globalJoint * inverseBindMatrix; the skinned mesh
                            // node's own transform is ignored.
                            let mut palette: Vec<[[f32; 4]; 4]> = Vec::with_capacity(skin.joints.len().min(64));
                            for (j, &jn) in skin.joints.iter().enumerate().take(64) {
                                let wj = worlds.get(jn).copied().unwrap_or(Mat4::IDENTITY);
                                let ibm = skin.ibm.get(j).copied().unwrap_or(Mat4::IDENTITY);
                                palette.push(*wj.mul(&ibm).cols());
                            }
                            skinned_draws.push(SkinnedDraw { key, inst, palette, cast_shadow });
                        }
                        continue;
                    }
                    instances.entry(key.clone()).or_default().push(inst);
                    if cast_shadow {
                        shadow_instances.entry(key).or_default().push(inst);
                    }
                }
            }
            continue;
        }
        let pat_id = match mat.pattern.as_str() {
            "checker" => 1.0,
            "stripes" => 2.0,
            "bricks" => 4.0,
            "planks" => 5.0,
            "grid" => 6.0,
            "tiles" => 7.0,
            _ => 0.0,
        };
        let em = sim.emissive_override[i].unwrap_or(mat.emissive);
        let inst = InstanceRaw {
            model: *model.cols(),
            color: [mat.color[0], mat.color[1], mat.color[2], 1.0],
            params: [mat.roughness, mat.metallic, mat.emissive_intensity, pat_id],
            emissive: [em[0], em[1], em[2], if mat.water { 1.0 } else { 0.0 }],
            extra: [mat.pattern_color[0], mat.pattern_color[1], mat.pattern_color[2], mat.pattern_scale],
        };
        instances.entry(shape.to_string()).or_default().push(inst);
        if cast_shadow && !mat.water {
            shadow_instances.entry(shape.to_string()).or_default().push(inst);
        }
    }

    let mut particles: Vec<ParticleRaw> = Vec::with_capacity(sim.particles.len());
    for p in &sim.particles {
        let frac = (p.life / p.max_life.max(1e-4)).clamp(0.0, 1.0);
        let alpha = if p.kind == 1 { frac.powf(0.9) } else { frac.powf(1.3) };
        if alpha < 0.01 {
            continue;
        }
        let size = p.size + (p.size_end - p.size) * (1.0 - frac);
        particles.push(ParticleRaw {
            pos_size: [p.pos[0], p.pos[1], p.pos[2], size],
            color: [p.color[0], p.color[1], p.color[2], alpha],
            extra: [p.kind as f32, frac, 0.0, 0.0],
        });
    }

    // HUD: expand text commands into per-glyph quads using the built-in 5x7 pixel font
    let mut hud: Vec<HudInstance> = Vec::new();
    for cmd in &sim.hud {
        match cmd {
            HudCmd::Rect { x, y, w, h, color } => hud.push(HudInstance { rect: [*x, *y, *w, *h], uv: font::white_uv(), color: *color }),
            HudCmd::Text { x, y, px, text, color } => {
                let scale = *px / 7.0;
                let adv = 6.0 * scale;
                for (i, ch) in text.chars().enumerate() {
                    if ch == ' ' {
                        continue;
                    }
                    let slot = font::glyph_slot(ch);
                    if slot == 0 {
                        continue;
                    }
                    hud.push(HudInstance {
                        rect: [x + i as f32 * adv, *y, 8.0 * scale, 8.0 * scale],
                        uv: font::glyph_uv(slot),
                        color: *color,
                    });
                }
            }
        }
    }

    RenderData { instances, shadow_instances, models, particles, flash: sim.flash, hud, skinned_draws, uniform }
}

// ---------------------------------------------------------------------------
// GPU renderer
// ---------------------------------------------------------------------------

struct Targets {
    size: (u32, u32),
    msaa_color: wgpu::TextureView,
    msaa_depth: wgpu::TextureView,
    hdr: wgpu::TextureView,
    bloom_a: wgpu::TextureView,
    bloom_b: wgpu::TextureView,
    bloom_c: wgpu::TextureView,
    bloom_d: wgpu::TextureView,
    bg_bright: wgpu::BindGroup,
    bg_bh: wgpu::BindGroup,
    bg_bv: wgpu::BindGroup,
    bg_qh: wgpu::BindGroup,
    bg_qv: wgpu::BindGroup,
    bg_comp: wgpu::BindGroup,
}

struct PostBufs {
    bright: wgpu::Buffer,
    bh: wgpu::Buffer,
    bv: wgpu::Buffer,
    qh: wgpu::Buffer,
    qv: wgpu::Buffer,
    comp: wgpu::Buffer,
}

pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub info: String,
    target_format: wgpu::TextureFormat,
    frame_layout: wgpu::BindGroupLayout,
    frame_bind: wgpu::BindGroup,
    shadow_bind: wgpu::BindGroup,
    frame_ubo: wgpu::Buffer,
    shadow_view: wgpu::TextureView,
    shadow_pipeline: wgpu::RenderPipeline,
    sky_pipeline: wgpu::RenderPipeline,
    mesh_pipeline: wgpu::RenderPipeline,
    particle_pipeline: wgpu::RenderPipeline,
    hud_pipeline: wgpu::RenderPipeline,
    hud_bind: wgpu::BindGroup,
    hud_ubo: wgpu::Buffer,
    skinned_pipeline: wgpu::RenderPipeline,
    skinned_shadow_pipeline: wgpu::RenderPipeline,
    bone_layout: wgpu::BindGroupLayout,
    skinned_meshes: HashMap<String, (wgpu::Buffer, wgpu::Buffer, u32)>,
    bone_pool: Vec<(wgpu::Buffer, wgpu::BindGroup)>,
    bright_pipeline: wgpu::RenderPipeline,
    blur_pipeline: wgpu::RenderPipeline,
    composite_pipeline: wgpu::RenderPipeline,
    blur_layout: wgpu::BindGroupLayout,
    comp_layout: wgpu::BindGroupLayout,
    tex_layout: wgpu::BindGroupLayout,
    tex_sampler: wgpu::Sampler,
    white_bind: wgpu::BindGroup,
    tex_binds: HashMap<String, wgpu::BindGroup>,
    sampler: wgpu::Sampler,
    meshes: HashMap<String, (wgpu::Buffer, wgpu::Buffer, u32)>,
    inst_bufs: HashMap<String, wgpu::Buffer>,
    inst_cap: HashMap<String, u64>,
    post: PostBufs,
    targets: Option<Targets>,
}

fn tex_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn uniform_entry(binding: u32, visibility: wgpu::ShaderStages) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn sampler_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        count: None,
    }
}

fn create_tex(device: &wgpu::Device, w: u32, h: u32, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages, label: &str) -> wgpu::TextureView {
    let tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: samples,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    });
    tex.create_view(&wgpu::TextureViewDescriptor::default())
}

fn make_param_buf(device: &wgpu::Device, label: &str) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: 256,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Gpu {
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, info: String, target_format: wgpu::TextureFormat) -> Gpu {
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("linear"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("shadow"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });

        // shadow map
        let shadow_view = create_tex(&device, SHADOW_SIZE, SHADOW_SIZE, wgpu::TextureFormat::Depth32Float, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING, "shadow");

        // frame bind group
        let frame_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
            ],
        });
        let frame_ubo = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame_ubo"),
            size: std::mem::size_of::<FrameUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let frame_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame_bind"),
            layout: &frame_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: frame_ubo.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&shadow_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&shadow_sampler) },
            ],
        });

        // shadow pass only needs the frame uniform (binding the shadow map while rendering into it is illegal)
        let shadow_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("shadow_frame"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
        });
        let shadow_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("shadow_bind"),
            layout: &shadow_layout,
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: frame_ubo.as_entire_binding() }],
        });

        // post layouts
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1), sampler_entry(2)],
        });
        let comp_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("comp"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::FRAGMENT),
                tex_entry(1),
                tex_entry(2),
                tex_entry(3),
                sampler_entry(4),
            ],
        });

        // model texture layout (group 1)
        let tex_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("model_tex"),
            entries: &[tex_entry(0), sampler_entry(1)],
        });
        let tex_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("model_tex_sampler"),
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            address_mode_w: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        let white_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("white1x1"),
            size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        queue.write_texture(
            wgpu::ImageCopyTexture { texture: &white_tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            &[255u8, 255, 255, 255],
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(4), rows_per_image: Some(1) },
            wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        );
        let white_view = white_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let white_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("white_bind"),
            layout: &tex_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&white_view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&tex_sampler) },
            ],
        });

        // shaders
        let mesh_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("mesh"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/mesh.wgsl").into()),
        });
        let sky_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("sky"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/sky.wgsl").into()),
        });
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("shadow"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/shadow.wgsl").into()),
        });
        let blur_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("blur"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/blur.wgsl").into()),
        });
        let comp_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("comp"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/composite.wgsl").into()),
        });

        let vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 24, shader_location: 2 },
            ],
        };
        let instance_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<InstanceRaw>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 3 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 4 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 5 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 6 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 64, shader_location: 7 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 80, shader_location: 8 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 96, shader_location: 9 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 112, shader_location: 10 },
            ],
        };

        let mesh_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("mesh_pl"),
            bind_group_layouts: &[&frame_layout, &tex_layout],
            push_constant_ranges: &[],
        });
        let mesh_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("mesh_pipeline"),
            layout: Some(&mesh_pl),
            vertex: wgpu::VertexState {
                module: &mesh_shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[vertex_layout.clone(), instance_layout.clone()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &mesh_shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false },
            multiview: None,
        });

        // skinned mesh pipelines (glTF skinning): extra group(2) bone palette uniform
        let bone_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bones"),
            entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX)],
        });
        let skinned_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinned_pl"),
            bind_group_layouts: &[&frame_layout, &tex_layout, &bone_layout],
            push_constant_ranges: &[],
        });
        let skinned_shadow_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("skinned_shadow_pl"),
            bind_group_layouts: &[&shadow_layout, &tex_layout, &bone_layout],
            push_constant_ranges: &[],
        });
        let skinned_vertex_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<SkinnedVertex>() as u64,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x3, offset: 12, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x2, offset: 24, shader_location: 2 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 11 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 48, shader_location: 12 },
            ],
        };
        let skinned_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("skinned_pipeline"),
            layout: Some(&skinned_pl),
            vertex: wgpu::VertexState {
                module: &mesh_shader,
                entry_point: "vs_skinned",
                compilation_options: Default::default(),
                buffers: &[skinned_vertex_layout.clone(), instance_layout.clone()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &mesh_shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false },
            multiview: None,
        });
        let skinned_shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("skinned_shadow_pipeline"),
            layout: Some(&skinned_shadow_pl),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: "vs_skinned",
                compilation_options: Default::default(),
                buffers: &[skinned_vertex_layout.clone(), instance_layout.clone()],
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        // additive glow particles: camera-facing quads generated in the vertex shader
        let particle_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("particles"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/particles.wgsl").into()),
        });
        let particle_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("particle_pl"),
            bind_group_layouts: &[&frame_layout],
            push_constant_ranges: &[],
        });
        let particle_instance_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ParticleRaw>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 2 },
            ],
        };
        let particle_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("particle_pipeline"),
            layout: Some(&particle_pl),
            vertex: wgpu::VertexState {
                module: &particle_shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[particle_instance_layout],
            },
            fragment: Some(wgpu::FragmentState {
                module: &particle_shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba16Float,
                    blend: Some(wgpu::BlendState {
                        color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
                        alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false },
            multiview: None,
        });

        // HUD: pixel font atlas (R8) + screen-space quad pipeline
        let hud_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("hud"),
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX),
                tex_entry(1),
                sampler_entry(2),
            ],
        });
        let atlas_data = font::build_atlas();
        let atlas_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("hud_atlas"),
            size: wgpu::Extent3d { width: font::ATLAS_W, height: font::ATLAS_H, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        {
            let row = font::ATLAS_W as usize;
            let padded = row.div_ceil(256) * 256;
            let mut buf = vec![0u8; padded * font::ATLAS_H as usize];
            for y in 0..font::ATLAS_H as usize {
                buf[y * padded..y * padded + row].copy_from_slice(&atlas_data[y * row..y * row + row]);
            }
            queue.write_texture(
                wgpu::ImageCopyTexture { texture: &atlas_tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &buf,
                wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(padded as u32), rows_per_image: Some(font::ATLAS_H) },
                wgpu::Extent3d { width: font::ATLAS_W, height: font::ATLAS_H, depth_or_array_layers: 1 },
            );
        }
        let atlas_view = atlas_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let hud_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("hud_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Nearest,
            min_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        let hud_ubo = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("hud_ubo"),
            size: 256,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let hud_bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("hud_bind"),
            layout: &hud_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: hud_ubo.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&atlas_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&hud_sampler) },
            ],
        });
        let hud_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("hud"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shaders/hud.wgsl").into()),
        });
        let hud_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("hud_pl"),
            bind_group_layouts: &[&hud_layout],
            push_constant_ranges: &[],
        });
        let hud_inst_layout = wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<HudInstance>() as u64,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &[
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 0, shader_location: 0 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 16, shader_location: 1 },
                wgpu::VertexAttribute { format: wgpu::VertexFormat::Float32x4, offset: 32, shader_location: 2 },
            ],
        };
        let hud_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("hud_pipeline"),
            layout: Some(&hud_pl),
            vertex: wgpu::VertexState {
                module: &hud_shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[hud_inst_layout],
            },
            fragment: Some(wgpu::FragmentState {
                module: &hud_shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let sky_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("sky_pl"),
            bind_group_layouts: &[&frame_layout],
            push_constant_ranges: &[],
        });
        let sky_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("sky_pipeline"),
            layout: Some(&sky_pl),
            vertex: wgpu::VertexState {
                module: &sky_shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &sky_shader,
                entry_point: "fs_main",
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: wgpu::TextureFormat::Rgba16Float, blend: None, write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: false,
                depth_compare: wgpu::CompareFunction::Always,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState { count: MSAA, mask: !0, alpha_to_coverage_enabled: false },
            multiview: None,
        });

        let shadow_pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("shadow_pl"),
            bind_group_layouts: &[&shadow_layout, &tex_layout],
            push_constant_ranges: &[],
        });
        let shadow_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow_pipeline"),
            layout: Some(&shadow_pl),
            vertex: wgpu::VertexState {
                module: &shadow_shader,
                entry_point: "vs_main",
                compilation_options: Default::default(),
                buffers: &[vertex_layout.clone(), instance_layout.clone()],
            },
            fragment: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });

        let post_pl = |layout: &wgpu::BindGroupLayout, label: &str| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[layout],
                push_constant_ranges: &[],
            })
        };
        let blur_pl = post_pl(&blur_layout, "blur_pl");
        let comp_pl = post_pl(&comp_layout, "comp_pl");
        let fullscreen_pipeline = |label: &str, module: &wgpu::ShaderModule, fs: &str, layout: &wgpu::PipelineLayout, format: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(layout),
                vertex: wgpu::VertexState { module, entry_point: "vs_quad", compilation_options: Default::default(), buffers: &[] },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: fs,
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL })],
                }),
                primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleList, cull_mode: None, ..Default::default() },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
            })
        };
        let bright_pipeline = fullscreen_pipeline("bright", &blur_shader, "fs_bright", &blur_pl, wgpu::TextureFormat::Rgba16Float);
        let blur_pipeline = fullscreen_pipeline("blur", &blur_shader, "fs_blur", &blur_pl, wgpu::TextureFormat::Rgba16Float);
        let composite_pipeline = fullscreen_pipeline("composite", &comp_shader, "fs_composite", &comp_pl, target_format);

        // procedural meshes
        let mut meshes = HashMap::new();
        for shape in crate::project::SHAPES {
            let md = mesh::generate(shape);
            let vb = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("mesh_vb"),
                size: (md.vertices.len() * std::mem::size_of::<Vertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&vb, 0, bytemuck::cast_slice(&md.vertices));
            let ib = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("mesh_ib"),
                size: (md.indices.len() * 4) as u64,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            queue.write_buffer(&ib, 0, bytemuck::cast_slice(&md.indices));
            meshes.insert(shape.to_string(), (vb, ib, md.indices.len() as u32));
        }

        let post = PostBufs {
            bright: make_param_buf(&device, "p_bright"),
            bh: make_param_buf(&device, "p_bh"),
            bv: make_param_buf(&device, "p_bv"),
            qh: make_param_buf(&device, "p_qh"),
            qv: make_param_buf(&device, "p_qv"),
            comp: make_param_buf(&device, "p_comp"),
        };

        Gpu {
            device,
            queue,
            info,
            target_format,
            frame_layout,
            frame_bind,
            shadow_bind,
            frame_ubo,
            shadow_view,
            shadow_pipeline,
            sky_pipeline,
            mesh_pipeline,
            particle_pipeline,
            hud_pipeline,
            hud_bind,
            hud_ubo,
            skinned_pipeline,
            skinned_shadow_pipeline,
            bone_layout,
            skinned_meshes: HashMap::new(),
            bone_pool: Vec::new(),
            bright_pipeline,
            blur_pipeline,
            composite_pipeline,
            blur_layout,
            comp_layout,
            tex_layout,
            tex_sampler,
            white_bind,
            tex_binds: HashMap::new(),
            sampler,
            meshes,
            inst_bufs: HashMap::new(),
            inst_cap: HashMap::new(),
            post,
            targets: None,
        }
    }

    fn ensure_targets(&mut self, w: u32, h: u32) {
        if let Some(t) = &self.targets {
            if t.size == (w, h) {
                return;
            }
        }
        let d = &self.device;
        let hdr_fmt = wgpu::TextureFormat::Rgba16Float;
        let rt = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let msaa_color = create_tex(d, w, h, hdr_fmt, MSAA, wgpu::TextureUsages::RENDER_ATTACHMENT, "msaa_color");
        let msaa_depth = create_tex(d, w, h, wgpu::TextureFormat::Depth32Float, MSAA, wgpu::TextureUsages::RENDER_ATTACHMENT, "msaa_depth");
        let hdr = create_tex(d, w, h, hdr_fmt, 1, rt, "hdr");
        let (hw, hh) = ((w / 2).max(1), (h / 2).max(1));
        let (qw, qh) = ((w / 4).max(1), (h / 4).max(1));
        let bloom_a = create_tex(d, hw, hh, hdr_fmt, 1, rt, "bloom_a");
        let bloom_b = create_tex(d, hw, hh, hdr_fmt, 1, rt, "bloom_b");
        let bloom_c = create_tex(d, qw, qh, hdr_fmt, 1, rt, "bloom_c");
        let bloom_d = create_tex(d, qw, qh, hdr_fmt, 1, rt, "bloom_d");

        let wf = |buf: &wgpu::Buffer, v: [f32; 4]| {
            self.queue.write_buffer(buf, 0, bytemuck::cast_slice(&v));
        };
        wf(&self.post.bright, [1.15, 0.5, 0.0, 0.0]);
        wf(&self.post.bh, [1.0 / hw as f32, 0.0, 0.0, 0.0]);
        wf(&self.post.bv, [0.0, 1.0 / hh as f32, 0.0, 0.0]);
        wf(&self.post.qh, [1.0 / hw as f32, 0.0, 0.0, 0.0]);
        wf(&self.post.qv, [0.0, 1.0 / hh as f32, 0.0, 0.0]);
        wf(&self.post.comp, [1.0, 0.55, 0.45, 0.38]);

        let mk_blur_bg = |label: &str, buf: &wgpu::Buffer, view: &wgpu::TextureView| {
            d.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some(label),
                layout: &self.blur_layout,
                entries: &[
                    wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() },
                    wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                    wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&self.sampler) },
                ],
            })
        };
        let bg_bright = mk_blur_bg("bg_bright", &self.post.bright, &hdr);
        let bg_bh = mk_blur_bg("bg_bh", &self.post.bh, &bloom_a);
        let bg_bv = mk_blur_bg("bg_bv", &self.post.bv, &bloom_b);
        let bg_qh = mk_blur_bg("bg_qh", &self.post.qh, &bloom_a);
        let bg_qv = mk_blur_bg("bg_qv", &self.post.qv, &bloom_c);
        let bg_comp = d.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bg_comp"),
            layout: &self.comp_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: self.post.comp.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&hdr) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&bloom_a) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&bloom_d) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::Sampler(&self.sampler) },
            ],
        });
        self.targets = Some(Targets {
            size: (w, h),
            msaa_color,
            msaa_depth,
            hdr,
            bloom_a,
            bloom_b,
            bloom_c,
            bloom_d,
            bg_bright,
            bg_bh,
            bg_bv,
            bg_qh,
            bg_qv,
            bg_comp,
        });
    }

    /// Upload an RGBA8 texture with a box-filtered mip chain and build its bind group.
    fn make_texture_bind(&self, tex: &TexImage) -> Option<wgpu::BindGroup> {
        if tex.width == 0 || tex.height == 0 || tex.rgba.len() < (tex.width * tex.height * 4) as usize {
            return None;
        }
        let mut levels: Vec<(u32, u32, Vec<u8>)> = vec![(tex.width, tex.height, tex.rgba.clone())];
        loop {
            let (w, h, ref data) = *levels.last().unwrap();
            if w <= 1 && h <= 1 {
                break;
            }
            let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
            let mut next = vec![0u8; (nw * nh * 4) as usize];
            for y in 0..nh {
                for x in 0..nw {
                    let mut acc = [0u32; 4];
                    let mut n = 0u32;
                    for dy in 0..2 {
                        for dx in 0..2 {
                            let sx = (x * 2 + dx).min(w - 1);
                            let sy = (y * 2 + dy).min(h - 1);
                            let i = ((sy * w + sx) * 4) as usize;
                            for c in 0..4 {
                                acc[c] += data[i + c] as u32;
                            }
                            n += 1;
                        }
                    }
                    let o = ((y * nw + x) * 4) as usize;
                    for c in 0..4 {
                        next[o + c] = (acc[c] / n) as u8;
                    }
                }
            }
            levels.push((nw, nh, next));
        }
        let gpu_tex = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("model_tex"),
            size: wgpu::Extent3d { width: tex.width, height: tex.height, depth_or_array_layers: 1 },
            mip_level_count: levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (mip, (w, h, data)) in levels.iter().enumerate() {
            let unpadded = (*w * 4) as usize;
            let padded = unpadded.div_ceil(256) * 256;
            let mut buf = vec![0u8; padded * (*h as usize)];
            for row in 0..*h as usize {
                buf[row * padded..row * padded + unpadded].copy_from_slice(&data[row * unpadded..row * unpadded + unpadded]);
            }
            self.queue.write_texture(
                wgpu::ImageCopyTexture { texture: &gpu_tex, mip_level: mip as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                &buf,
                wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(padded as u32), rows_per_image: Some(*h) },
                wgpu::Extent3d { width: *w, height: *h, depth_or_array_layers: 1 },
            );
        }
        let view = gpu_tex.create_view(&wgpu::TextureViewDescriptor::default());
        Some(self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("model_tex_bind"),
            layout: &self.tex_layout,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&view) },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.tex_sampler) },
            ],
        }))
    }

    fn upload_instances(&mut self, key: &str, list: &[InstanceRaw]) {
        let bytes: &[u8] = bytemuck::cast_slice(list);
        self.upload_bytes(key, bytes);
    }

    fn upload_bytes(&mut self, key: &str, bytes: &[u8]) {
        let need = bytes.len() as u64;
        let cap = self.inst_cap.get(key).copied().unwrap_or(0);
        if cap < need {
            let new_cap = (need * 2).max(4096);
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("instances"),
                size: new_cap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            self.queue.write_buffer(&buf, 0, bytes);
            self.inst_bufs.insert(key.to_string(), buf);
            self.inst_cap.insert(key.to_string(), new_cap);
        } else {
            self.queue.write_buffer(self.inst_bufs.get(key).unwrap(), 0, bytes);
        }
    }

    pub fn render(&mut self, target: &wgpu::TextureView, width: u32, height: u32, data: &RenderData) {
        let w = width.max(1);
        let h = height.max(1);
        self.ensure_targets(w, h);

        // update composite parameters (exposure / bloom / vignette come from the scene)
        let exposure = data.uniform.render_params[0];
        let bloom = data.uniform.render_params[1];
        let vignette = data.uniform.render_params[2];
        let f = data.flash;
        self.queue.write_buffer(
            &self.post.comp,
            0,
            bytemuck::cast_slice(&[exposure, bloom * 0.5, bloom * 0.42, vignette, f[0], f[1], f[2], f[3]]),
        );
        self.queue.write_buffer(&self.frame_ubo, 0, bytemuck::bytes_of(&data.uniform));

        // upload imported model geometry + textures (lazy, cached by shape key)
        let mut model_keys: Vec<String> = data.models.keys().cloned().collect();
        model_keys.sort();
        for shape in &model_keys {
            let model = &data.models[shape];
            for (k, prim) in model.primitives.iter().enumerate() {
                let key = format!("{shape}#{k}");
                if !self.meshes.contains_key(&key) {
                    let vb = self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("model_vb"),
                        size: (prim.mesh.vertices.len() * std::mem::size_of::<Vertex>()) as u64,
                        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    self.queue.write_buffer(&vb, 0, bytemuck::cast_slice(&prim.mesh.vertices));
                    let ib = self.device.create_buffer(&wgpu::BufferDescriptor {
                        label: Some("model_ib"),
                        size: (prim.mesh.indices.len() * 4) as u64,
                        usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });
                    self.queue.write_buffer(&ib, 0, bytemuck::cast_slice(&prim.mesh.indices));
                    self.meshes.insert(key.clone(), (vb, ib, prim.mesh.indices.len() as u32));
                }
                if let Some(tex) = &prim.texture {
                    if !self.tex_binds.contains_key(&key) {
                        if let Some(bg) = self.make_texture_bind(tex) {
                            self.tex_binds.insert(key, bg);
                        }
                    }
                }
            }
        }

        // upload instance buffers
        let mut keys: Vec<String> = data.instances.keys().cloned().collect();
        keys.sort();
        for k in &keys {
            self.upload_instances(k, &data.instances[k]);
        }
        let mut skeys: Vec<String> = data.shadow_instances.keys().cloned().collect();
        skeys.sort();
        for k in &skeys {
            self.upload_instances(&format!("shadow:{k}"), &data.shadow_instances[k]);
        }
        if !data.particles.is_empty() {
            let bytes: Vec<u8> = bytemuck::cast_slice(&data.particles).to_vec();
            self.upload_bytes("particles", &bytes);
        }
        if !data.hud.is_empty() {
            let scale = h as f32 / 720.0;
            self.queue.write_buffer(&self.hud_ubo, 0, bytemuck::cast_slice(&[w as f32, h as f32, scale, 0.0f32]));
            let bytes: Vec<u8> = bytemuck::cast_slice(&data.hud).to_vec();
            self.upload_bytes("hud", &bytes);
        }
        // skinned draws: mesh buffers (lazy), bone palettes (pool), per-draw instance buffers
        for (di, draw) in data.skinned_draws.iter().enumerate() {
            if !self.skinned_meshes.contains_key(&draw.key) {
                if let Some((shape, kidx)) = draw.key.rsplit_once('#') {
                    if let (Some(model), Ok(k)) = (data.models.get(shape), kidx.parse::<usize>()) {
                        if let Some(prim) = model.primitives.get(k) {
                            if let (Some(joints), Some(weights)) = (&prim.joints, &prim.weights) {
                                let sv: Vec<SkinnedVertex> = prim
                                    .mesh
                                    .vertices
                                    .iter()
                                    .enumerate()
                                    .map(|(vi, v)| {
                                        let j = joints.get(vi).copied().unwrap_or([0, 0, 0, 0]);
                                        let w = weights.get(vi).copied().unwrap_or([1.0, 0.0, 0.0, 0.0]);
                                        SkinnedVertex {
                                            pos: v.pos,
                                            normal: v.normal,
                                            uv: v.uv,
                                            joints: [j[0] as f32, j[1] as f32, j[2] as f32, j[3] as f32],
                                            weights: w,
                                        }
                                    })
                                    .collect();
                                let vb = self.device.create_buffer(&wgpu::BufferDescriptor {
                                    label: Some("skin_vb"),
                                    size: (sv.len() * std::mem::size_of::<SkinnedVertex>()).max(4) as u64,
                                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                                    mapped_at_creation: false,
                                });
                                self.queue.write_buffer(&vb, 0, bytemuck::cast_slice(&sv));
                                let ib = self.device.create_buffer(&wgpu::BufferDescriptor {
                                    label: Some("skin_ib"),
                                    size: (prim.mesh.indices.len() * 4).max(4) as u64,
                                    usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                                    mapped_at_creation: false,
                                });
                                self.queue.write_buffer(&ib, 0, bytemuck::cast_slice(&prim.mesh.indices));
                                self.skinned_meshes.insert(draw.key.clone(), (vb, ib, prim.mesh.indices.len() as u32));
                            }
                        }
                    }
                }
            }
            while self.bone_pool.len() <= di {
                let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("bones_ubo"),
                    size: 64 * 64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                let bg = self.device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("bones_bind"),
                    layout: &self.bone_layout,
                    entries: &[wgpu::BindGroupEntry { binding: 0, resource: buf.as_entire_binding() }],
                });
                self.bone_pool.push((buf, bg));
            }
            let mut flat: Vec<f32> = Vec::with_capacity(64 * 16);
            for m in draw.palette.iter().take(64) {
                for col in m.iter() {
                    flat.extend_from_slice(col);
                }
            }
            flat.resize(64 * 16, 0.0);
            self.queue.write_buffer(&self.bone_pool[di].0, 0, bytemuck::cast_slice(&flat));
            let bytes: Vec<u8> = bytemuck::cast_slice(&[draw.inst]).to_vec();
            self.upload_bytes(&format!("skinst:{di}"), &bytes);
        }

        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("frame") });
        let t = self.targets.as_ref().unwrap();

        // ---- 1. shadow pass ----
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.shadow_pipeline);
            pass.set_bind_group(0, &self.shadow_bind, &[]);
            pass.set_bind_group(1, &self.white_bind, &[]);
            for k in &skeys {
                let Some((vb, ib, count)) = self.meshes.get(k) else { continue };
                let list = &data.shadow_instances[k];
                if list.is_empty() {
                    continue;
                }
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, self.inst_bufs[&format!("shadow:{k}")].slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*count, 0, 0..list.len() as u32);
            }
            for (di, draw) in data.skinned_draws.iter().enumerate() {
                if !draw.cast_shadow || di >= self.bone_pool.len() {
                    continue;
                }
                let Some((vb, ib, count)) = self.skinned_meshes.get(&draw.key) else { continue };
                let Some(inst) = self.inst_bufs.get(&format!("skinst:{di}")) else { continue };
                pass.set_pipeline(&self.skinned_shadow_pipeline);
                pass.set_bind_group(0, &self.shadow_bind, &[]);
                pass.set_bind_group(1, &self.white_bind, &[]);
                pass.set_bind_group(2, &self.bone_pool[di].1, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, inst.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*count, 0, 0..1);
            }
        }

        // ---- 2. main HDR pass (sky + meshes) ----
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("main"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &t.msaa_color,
                    resolve_target: Some(&t.hdr),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &t.msaa_depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.frame_bind, &[]);
            pass.set_pipeline(&self.sky_pipeline);
            pass.draw(0..3, 0..1);
            pass.set_pipeline(&self.mesh_pipeline);
            for k in &keys {
                let Some((vb, ib, count)) = self.meshes.get(k) else { continue };
                let list = &data.instances[k];
                if list.is_empty() {
                    continue;
                }
                pass.set_bind_group(1, self.tex_binds.get(k).unwrap_or(&self.white_bind), &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, self.inst_bufs[k].slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*count, 0, 0..list.len() as u32);
            }
            for (di, draw) in data.skinned_draws.iter().enumerate() {
                if di >= self.bone_pool.len() {
                    continue;
                }
                let Some((vb, ib, count)) = self.skinned_meshes.get(&draw.key) else { continue };
                let Some(inst) = self.inst_bufs.get(&format!("skinst:{di}")) else { continue };
                pass.set_pipeline(&self.skinned_pipeline);
                pass.set_bind_group(0, &self.frame_bind, &[]);
                pass.set_bind_group(1, self.tex_binds.get(&draw.key).unwrap_or(&self.white_bind), &[]);
                pass.set_bind_group(2, &self.bone_pool[di].1, &[]);
                pass.set_vertex_buffer(0, vb.slice(..));
                pass.set_vertex_buffer(1, inst.slice(..));
                pass.set_index_buffer(ib.slice(..), wgpu::IndexFormat::Uint32);
                pass.draw_indexed(0..*count, 0, 0..1);
            }
            if !data.particles.is_empty() {
                if let Some(pb) = self.inst_bufs.get("particles") {
                    pass.set_pipeline(&self.particle_pipeline);
                    pass.set_bind_group(0, &self.frame_bind, &[]);
                    pass.set_vertex_buffer(0, pb.slice(..));
                    pass.draw(0..6, 0..data.particles.len() as u32);
                }
            }
        }

        // ---- 3. bloom chain ----
        let fullscreen = |enc: &mut wgpu::CommandEncoder, label: &str, pipeline: &wgpu::RenderPipeline, bg: &wgpu::BindGroup, view: &wgpu::TextureView| {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(label),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, bg, &[]);
            pass.draw(0..3, 0..1);
        };
        fullscreen(&mut enc, "bright", &self.bright_pipeline, &t.bg_bright, &t.bloom_a);
        fullscreen(&mut enc, "blur_h_half", &self.blur_pipeline, &t.bg_bh, &t.bloom_b);
        fullscreen(&mut enc, "blur_v_half", &self.blur_pipeline, &t.bg_bv, &t.bloom_a);
        fullscreen(&mut enc, "blur_h_quarter", &self.blur_pipeline, &t.bg_qh, &t.bloom_c);
        fullscreen(&mut enc, "blur_v_quarter", &self.blur_pipeline, &t.bg_qv, &t.bloom_d);

        // ---- 4. composite ----
        fullscreen(&mut enc, "composite", &self.composite_pipeline, &t.bg_comp, target);

        // ---- 5. HUD overlay (loads the composited frame) ----
        if !data.hud.is_empty() {
            if let Some(hb) = self.inst_bufs.get("hud") {
                let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("hud"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: target,
                        resolve_target: None,
                        ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                });
                pass.set_pipeline(&self.hud_pipeline);
                pass.set_bind_group(0, &self.hud_bind, &[]);
                pass.set_vertex_buffer(0, hb.slice(..));
                pass.draw(0..6, 0..data.hud.len() as u32);
            }
        }

        self.queue.submit(Some(enc.finish()));
    }
}

/// Render one frame offscreen and save it as a PNG. Returns the path.
pub fn render_to_png(gpu: &mut Gpu, data: &RenderData, width: u32, height: u32, path: &Path) -> Result<()> {
    let w = width.max(1);
    let h = height.max(1);
    let tex = gpu.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("headless_target"),
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&wgpu::TextureViewDescriptor::default());
    gpu.render(&view, w, h, data);

    let unpadded = w * 4;
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let padded = unpadded.div_ceil(align) * align;
    let buf = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: (padded * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut enc = gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("readback") });
    enc.copy_texture_to_buffer(
        wgpu::ImageCopyTexture { texture: &tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::ImageCopyBuffer {
            buffer: &buf,
            layout: wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    gpu.queue.submit(Some(enc.finish()));

    let slice = buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    let _ = gpu.device.poll(wgpu::Maintain::Wait);
    rx.recv().map_err(|e| anyhow!("map failed: {e}"))?.map_err(|e| anyhow!("map error: {e}"))?;
    let mapped = slice.get_mapped_range();
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for row in 0..h {
        let start = (row * padded) as usize;
        rgba.extend_from_slice(&mapped[start..start + unpadded as usize]);
    }
    drop(mapped);
    buf.unmap();

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }
    image::save_buffer(path, &rgba, w, h, image::ColorType::Rgba8)?;
    Ok(())
}
