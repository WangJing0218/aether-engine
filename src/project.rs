//! Project manifest, scene schema and typed parsing.
#![allow(dead_code)]

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Initial revision (0.0.1); the first official release will be 0.1.0.
pub const ENGINE_VERSION: &str = "0.0.1";

fn d_one() -> f32 {
    1.0
}
fn d_zero() -> f32 {
    0.0
}
fn d_true() -> bool {
    true
}
fn d_gravity() -> f32 {
    22.0
}
fn d_engine() -> String {
    format!("aether {}", ENGINE_VERSION)
}
fn d_main_scene() -> String {
    "scenes/main.scene.json".into()
}
fn d_tick_rate() -> u32 {
    60
}
fn d_resolution() -> [u32; 2] {
    [1600, 900]
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub name: String,
    #[serde(default = "d_engine")]
    pub engine: String,
    #[serde(default = "d_main_scene")]
    pub main_scene: String,
    #[serde(default = "d_tick_rate")]
    pub tick_rate: u32,
    #[serde(default = "d_resolution")]
    pub resolution: [u32; 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Project {
    pub root: PathBuf,
    pub manifest: Manifest,
    /// When the game runs from an encrypted single-file export, all files come from memory.
    pub pack: Option<std::sync::Arc<crate::pack::Pack>>,
}

impl Project {
    pub fn open(root: &Path) -> Result<Project> {
        let root = root.to_path_buf();
        let mpath = root.join("aether.project.json");
        if !mpath.exists() {
            bail!(
                "not an Aether project: {} has no aether.project.json (run `aether new <dir>` first)",
                root.display()
            );
        }
        let txt = std::fs::read_to_string(&mpath).with_context(|| format!("read {}", mpath.display()))?;
        let manifest: Manifest = serde_json::from_str(&txt).with_context(|| format!("parse {}", mpath.display()))?;
        Ok(Project { root, manifest, pack: None })
    }

    /// Open a project from a decrypted in-memory pack (protected single-file player).
    pub fn from_pack(pack: crate::pack::Pack) -> Result<Project> {
        let txt = pack.get("aether.project.json").ok_or_else(|| anyhow::anyhow!("pack has no aether.project.json"))?;
        let manifest: Manifest = serde_json::from_slice(txt).context("parse manifest in pack")?;
        Ok(Project { root: PathBuf::new(), manifest, pack: Some(std::sync::Arc::new(pack)) })
    }

    pub fn is_packed(&self) -> bool {
        self.pack.is_some()
    }

    /// Read a project-relative file (from the pack or from disk).
    pub fn read_bytes(&self, rel: &str) -> Option<Vec<u8>> {
        if let Some(p) = &self.pack {
            return p.get(rel).map(|b| b.to_vec());
        }
        std::fs::read(self.root.join(rel)).ok()
    }

    pub fn read_text(&self, rel: &str) -> Option<String> {
        self.read_bytes(rel).map(|b| String::from_utf8_lossy(&b).to_string())
    }

    pub fn file_exists(&self, rel: &str) -> bool {
        if let Some(p) = &self.pack {
            p.get(rel).is_some()
        } else {
            self.root.join(rel).is_file()
        }
    }

    /// File names (not paths) directly inside a project-relative directory.
    pub fn list_dir_files(&self, dir: &str) -> Vec<String> {
        let mut out = vec![];
        if let Some(p) = &self.pack {
            let prefix = format!("{dir}/");
            for n in p.names() {
                if let Some(rest) = n.strip_prefix(&prefix) {
                    if !rest.contains('/') {
                        out.push(rest.to_string());
                    }
                }
            }
        } else if let Ok(rd) = std::fs::read_dir(self.root.join(dir)) {
            for e in rd.flatten() {
                if e.path().is_file() {
                    out.push(e.file_name().to_string_lossy().to_string());
                }
            }
        }
        out.sort();
        out
    }

    /// Project-relative path of a scene (defaults to the main scene).
    pub fn scene_rel(&self, scene: Option<&str>) -> String {
        match scene {
            Some(s) if !s.is_empty() => s.to_string(),
            _ => self.manifest.main_scene.clone(),
        }
    }

    pub fn scene_path(&self, scene: Option<&str>) -> PathBuf {
        match scene {
            Some(s) if !s.is_empty() => self.root.join(s),
            _ => self.root.join(&self.manifest.main_scene),
        }
    }

    pub fn behaviours_dir(&self) -> PathBuf {
        self.root.join("behaviours")
    }

    pub fn load_scene_value(&self, scene: Option<&str>) -> Result<Value> {
        let rel = self.scene_rel(scene);
        let txt = self.read_text(&rel).ok_or_else(|| anyhow::anyhow!("read scene {rel}: not found"))?;
        let v: Value = serde_json::from_str(&txt).with_context(|| format!("parse scene {rel}"))?;
        Ok(v)
    }

    pub fn list_scenes(&self) -> Vec<String> {
        self.list_dir_files("scenes")
            .into_iter()
            .filter(|n| n.ends_with(".scene.json"))
            .map(|n| format!("scenes/{n}"))
            .collect()
    }

    pub fn list_behaviours(&self) -> Vec<String> {
        self.list_dir_files("behaviours")
            .into_iter()
            .filter_map(|n| n.strip_suffix(".rhai").map(|s| s.to_string()))
            .collect()
    }
}

// ---------------------------------------------------------------------------
// Typed scene
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Scene {
    pub meta: Meta,
    pub entities: Vec<Entity>,
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Meta {
    pub environment: Environment,
    pub render: RenderSettings,
    pub gravity: f32,
}

impl Default for Meta {
    fn default() -> Self {
        Meta {
            environment: Environment::default(),
            render: RenderSettings::default(),
            gravity: d_gravity(),
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Environment {
    pub sky: Sky,
    pub ambient: Ambient,
    pub fog: Fog,
    pub sun: Sun,
}

impl Default for Environment {
    fn default() -> Self {
        Environment {
            sky: Sky::default(),
            ambient: Ambient::default(),
            fog: Fog::default(),
            sun: Sun::default(),
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Sky {
    pub top: [f32; 3],
    pub horizon: [f32; 3],
    pub bottom: [f32; 3],
    /// Direction the sun sits in (normalised on load).
    pub sun_dir: [f32; 3],
    pub sun_color: [f32; 3],
    /// Angular radius of the sun disc in radians.
    pub sun_size: f32,
    pub glow: f32,
    pub stars: f32,
}

impl Default for Sky {
    fn default() -> Self {
        Sky {
            top: [0.05, 0.12, 0.32],
            horizon: [0.75, 0.55, 0.40],
            bottom: [0.05, 0.07, 0.10],
            sun_dir: [-0.45, 0.22, -0.86],
            sun_color: [1.0, 0.72, 0.42],
            sun_size: 0.035,
            glow: 0.8,
            stars: 0.35,
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Ambient {
    pub sky: [f32; 3],
    pub ground: [f32; 3],
    pub intensity: f32,
}

impl Default for Ambient {
    fn default() -> Self {
        Ambient {
            sky: [0.35, 0.48, 0.72],
            ground: [0.28, 0.20, 0.14],
            intensity: 0.55,
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Fog {
    pub color: [f32; 3],
    pub density: f32,
}

impl Default for Fog {
    fn default() -> Self {
        Fog {
            color: [0.55, 0.45, 0.42],
            density: 0.006,
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Sun {
    pub color: [f32; 3],
    pub intensity: f32,
    /// When true the sun direction follows the sky's sunDir.
    pub from_sky: bool,
    pub dir: [f32; 3],
}

impl Default for Sun {
    fn default() -> Self {
        Sun {
            color: [1.0, 0.80, 0.60],
            intensity: 3.2,
            from_sky: true,
            dir: [-0.45, 0.35, -0.82],
        }
    }
}

impl Environment {
    pub fn sun_dir(&self) -> [f32; 3] {
        let d = if self.sun.from_sky { self.sky.sun_dir } else { self.sun.dir };
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if l < 1e-6 {
            [0.0, 1.0, 0.0]
        } else {
            [d[0] / l, d[1] / l, d[2] / l]
        }
    }
}

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct RenderSettings {
    pub exposure: f32,
    pub bloom: f32,
    pub vignette: f32,
    pub fog: f32,
}

impl Default for RenderSettings {
    fn default() -> Self {
        RenderSettings {
            exposure: 1.0,
            bloom: 0.55,
            vignette: 0.38,
            fog: 1.0,
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Entity {
    pub id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub tags: Vec<String>,
    pub transform: Transform,
    pub components: Vec<Component>,
    /// Entities start active unless this is `false` (object pools, unbuilt towers, ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 3],
    pub scale: [f32; 3],
}

impl Default for Transform {
    fn default() -> Self {
        Transform {
            position: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0],
            scale: [1.0, 1.0, 1.0],
        }
    }
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Component {
    Mesh {
        shape: String,
        #[serde(default)]
        material: Material,
        #[serde(default)]
        cast_shadow: Option<bool>,
        /// glTF animation clip to play on skinned models (defaults to the first clip).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        animation: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        anim_speed: Option<f32>,
        /// Attach this mesh to a bone of another skinned entity (weapons, hats, ...).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attach_to: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        attach_bone: Option<String>,
    },
    Collider {
        shape: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        size: Option<[f32; 3]>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        radius: Option<f32>,
    },
    Rigidbody {
        kind: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        radius: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        gravity_scale: Option<f32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        bounciness: Option<f32>,
        /// Coulomb friction coefficient used on contacts (0 = frictionless).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        friction: Option<f32>,
        /// Linear damping per second (air drag).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        damping: Option<f32>,
    },
    Script {
        module: String,
        #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
        props: std::collections::BTreeMap<String, Value>,
    },
    Light {
        #[serde(default = "default_light_color")]
        color: [f32; 3],
        #[serde(default = "d_one")]
        intensity: f32,
        #[serde(default = "default_light_range")]
        range: f32,
    },
    Camera {
        #[serde(default = "default_cam_kind")]
        kind: String,
        #[serde(default)]
        target: Option<String>,
        #[serde(default)]
        distance: Option<f32>,
        #[serde(default)]
        yaw: Option<f32>,
        #[serde(default)]
        pitch: Option<f32>,
        #[serde(default)]
        fov: Option<f32>,
        #[serde(default)]
        sway: Option<f32>,
        #[serde(default)]
        smoothing: Option<f32>,
        #[serde(default)]
        position: Option<[f32; 3]>,
        #[serde(default)]
        look_at: Option<[f32; 3]>,
    },
}

fn default_light_color() -> [f32; 3] {
    [1.0, 0.85, 0.6]
}
fn default_light_range() -> f32 {
    8.0
}
fn default_cam_kind() -> String {
    "orbit".into()
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct Material {
    pub color: [f32; 3],
    pub roughness: f32,
    pub metallic: f32,
    pub emissive: [f32; 3],
    pub emissive_intensity: f32,
    /// "none" | "checker" | "stripes"
    pub pattern: String,
    pub pattern_color: [f32; 3],
    pub pattern_scale: f32,
    /// Water surface shader (animated waves, sky reflection, sun glint).
    pub water: bool,
}

impl Default for Material {
    fn default() -> Self {
        Material {
            color: [0.8, 0.8, 0.8],
            roughness: 0.75,
            metallic: 0.0,
            emissive: [0.0, 0.0, 0.0],
            emissive_intensity: 1.0,
            pattern: "none".into(),
            pattern_color: [1.0, 1.0, 1.0],
            pattern_scale: 4.0,
            water: false,
        }
    }
}

pub const SHAPES: &[&str] = &["box", "sphere", "plane", "cylinder", "cone", "torus", "pyramid", "octa"];

impl Scene {
    pub fn parse(v: &Value) -> Result<Scene> {
        let s: Scene = serde_json::from_value(v.clone()).context("scene does not match schema")?;
        Ok(s)
    }

    pub fn entity(&self, id: &str) -> Option<&Entity> {
        self.entities.iter().find(|e| e.id == id)
    }

    pub fn has_tag(e: &Entity, tag: &str) -> bool {
        e.id == tag || e.tags.iter().any(|t| t == tag)
    }
}

impl Entity {
    pub fn mesh_attach(&self) -> Option<(String, String)> {
        for c in &self.components {
            if let Component::Mesh { attach_to, attach_bone, .. } = c {
                if let (Some(to), Some(bone)) = (attach_to, attach_bone) {
                    return Some((to.clone(), bone.clone()));
                }
            }
        }
        None
    }
    pub fn mesh(&self) -> Option<(&str, &Material, bool)> {
        for c in &self.components {
            if let Component::Mesh { shape, material, cast_shadow, .. } = c {
                return Some((shape.as_str(), material, cast_shadow.unwrap_or(true)));
            }
        }
        None
    }
    pub fn script(&self) -> Option<(&str, &std::collections::BTreeMap<String, Value>)> {
        for c in &self.components {
            if let Component::Script { module, props } = c {
                return Some((module.as_str(), props));
            }
        }
        None
    }
    pub fn rigidbody(&self) -> Option<(&str, Option<f32>, Option<f32>, Option<f32>)> {
        for c in &self.components {
            if let Component::Rigidbody { kind, radius, gravity_scale, bounciness, .. } = c {
                return Some((kind.as_str(), *radius, *gravity_scale, *bounciness));
            }
        }
        None
    }
    pub fn rigidbody_friction(&self) -> (f32, f32) {
        for c in &self.components {
            if let Component::Rigidbody { friction, damping, .. } = c {
                return (friction.unwrap_or(0.0), damping.unwrap_or(0.0));
            }
        }
        (0.0, 0.0)
    }
    pub fn collider(&self) -> Option<(&str, Option<[f32; 3]>, Option<f32>)> {
        for c in &self.components {
            if let Component::Collider { shape, size, radius } = c {
                return Some((shape.as_str(), *size, *radius));
            }
        }
        None
    }
    pub fn camera(&self) -> Option<&Component> {
        self.components.iter().find(|c| matches!(c, Component::Camera { .. }))
    }
    pub fn light(&self) -> Option<([f32; 3], f32, f32)> {
        for c in &self.components {
            if let Component::Light { color, intensity, range } = c {
                return Some((*color, *intensity, *range));
            }
        }
        None
    }
}
