//! Protected export: packs scenes / behaviours / assets into a single AES-256-GCM encrypted blob
//! appended to the player executable (`Game.exe`). Nothing is readable on disk: no plaintext JSON,
//! no script sources, no GLB assets. The runtime reads its own executable tail, decrypts in memory.
//!
//! Note: client-side protection can never be absolute — a determined reverse engineer with the
//! binary can always recover a key. This raises the bar far above engines that ship plain `.pck`
//! archives or loose script/scene files (e.g. Godot), and makes casual unpacking / asset ripping /
//! script editing impractical.
#![allow(dead_code)]

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Key, Nonce};
use anyhow::{anyhow, bail, Context, Result};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const PACK_MAGIC: &[u8; 8] = b"AEPK1\0\0\0";
const FOOTER_MAGIC: &[u8; 8] = b"AEPKEND1";
const FOOTER_LEN: usize = 8 + 4 + 8; // pack_len + footer magic + pack_offset

/// Obfuscated key seed (XOR-ed with a second constant at use). Each build also mixes a per-pack salt.
const SEED_A: [u8; 32] = [
    0x5a, 0xc3, 0x19, 0x8e, 0x77, 0x02, 0xf4, 0x6b, 0xd1, 0x48, 0xa0, 0x35, 0xe9, 0x7c, 0x22, 0xb6,
    0x0f, 0x93, 0x5d, 0xc8, 0x31, 0x6e, 0xaa, 0x14, 0x8b, 0xd7, 0x42, 0xf0, 0x29, 0x65, 0x9e, 0x03,
];
const SEED_B: [u8; 32] = [
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x00,
    0x13, 0x37, 0x42, 0x69, 0x7a, 0x1c, 0x5e, 0x0b, 0x9d, 0x2f, 0x84, 0x6a, 0xc5, 0x30, 0x71, 0xe2,
];

fn derive_key(salt: &[u8; 16]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(b"aether-pack-v1");
    let mut seed = [0u8; 32];
    for i in 0..32 {
        seed[i] = SEED_A[i] ^ SEED_B[i].rotate_left(3);
    }
    h.update(seed);
    h.update(salt);
    let out = h.finalize();
    let mut k = [0u8; 32];
    k.copy_from_slice(&out);
    k
}

fn derive_nonce(salt: &[u8; 16], name: &str) -> [u8; 12] {
    let mut h = Sha256::new();
    h.update(b"aether-nonce");
    h.update(salt);
    h.update(name.as_bytes());
    let out = h.finalize();
    let mut n = [0u8; 12];
    n.copy_from_slice(&out[..12]);
    n
}

/// In-memory decrypted pack (relative path -> bytes).
#[derive(Clone, Debug)]
pub struct Pack {
    entries: BTreeMap<String, Vec<u8>>,
}

impl Pack {
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.entries.get(name).map(|v| v.as_slice())
    }
    pub fn names(&self) -> Vec<String> {
        self.entries.keys().cloned().collect()
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn total_bytes(&self) -> usize {
        self.entries.values().map(|v| v.len()).sum()
    }
}

fn collect_dir(root: &Path, rel_dir: &str, out: &mut Vec<String>) {
    let dir = root.join(rel_dir);
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_file() {
                out.push(format!("{rel_dir}/{}", e.file_name().to_string_lossy()));
            } else if p.is_dir() {
                collect_dir(root, &format!("{rel_dir}/{}", e.file_name().to_string_lossy()), out);
            }
        }
    }
}

/// Encrypt every project file into a pack blob.
pub fn build_pack(project_root: &Path, salt: [u8; 16]) -> Result<Vec<u8>> {
    let mut files: Vec<String> = vec!["aether.project.json".to_string()];
    for d in ["scenes", "behaviours", "assets"] {
        collect_dir(project_root, d, &mut files);
    }
    files.sort();
    files.dedup();
    let key = derive_key(&salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let mut out: Vec<u8> = Vec::new();
    out.extend_from_slice(PACK_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&(files.len() as u32).to_le_bytes());
    for name in &files {
        let data = std::fs::read(project_root.join(name)).with_context(|| format!("read {name}"))?;
        let nonce = derive_nonce(&salt, name);
        let ct = cipher
            .encrypt(Nonce::from_slice(&nonce), data.as_slice())
            .map_err(|_| anyhow!("encrypt failed for {name}"))?;
        let nb = name.as_bytes();
        out.extend_from_slice(&(nb.len() as u32).to_le_bytes());
        out.extend_from_slice(nb);
        out.extend_from_slice(&(ct.len() as u32).to_le_bytes());
        out.extend_from_slice(&ct);
    }
    Ok(out)
}

/// Decrypt a pack blob produced by `build_pack`.
pub fn load_pack(bytes: &[u8]) -> Result<Pack> {
    if bytes.len() < 8 + 16 + 4 || &bytes[0..8] != PACK_MAGIC {
        bail!("bad pack magic");
    }
    let mut salt = [0u8; 16];
    salt.copy_from_slice(&bytes[8..24]);
    let key = derive_key(&salt);
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&key));
    let count = u32::from_le_bytes(bytes[24..28].try_into().unwrap()) as usize;
    let mut off = 28usize;
    let mut entries = BTreeMap::new();
    for _ in 0..count {
        if off + 4 > bytes.len() {
            bail!("truncated pack");
        }
        let nlen = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize;
        off += 4;
        let name = String::from_utf8_lossy(&bytes[off..off + nlen]).to_string();
        off += nlen;
        let dlen = u32::from_le_bytes(bytes[off..off + 4].try_into().unwrap()) as usize;
        off += 4;
        let ct = &bytes[off..off + dlen];
        off += dlen;
        let nonce = derive_nonce(&salt, &name);
        let pt = cipher.decrypt(Nonce::from_slice(&nonce), ct).map_err(|_| anyhow!("decrypt failed (tampered pack?)"))?;
        entries.insert(name, pt);
    }
    Ok(Pack { entries })
}

/// Append `pack` to `exe_bytes` and write the locator footer.
pub fn append_to_exe(exe_bytes: &mut Vec<u8>, pack: &[u8]) {
    let offset = exe_bytes.len() as u64;
    exe_bytes.extend_from_slice(pack);
    exe_bytes.extend_from_slice(&(pack.len() as u32).to_le_bytes());
    exe_bytes.extend_from_slice(FOOTER_MAGIC);
    exe_bytes.extend_from_slice(&offset.to_le_bytes());
}

/// If the current executable carries an appended pack, locate and decrypt it.
pub fn load_embedded() -> Option<Pack> {
    let exe = std::env::current_exe().ok()?;
    load_from_exe(&exe)
}

pub fn load_from_exe(exe: &Path) -> Option<Pack> {
    let bytes = std::fs::read(exe).ok()?;
    if bytes.len() < FOOTER_LEN {
        return None;
    }
    let tail = &bytes[bytes.len() - FOOTER_LEN..];
    if &tail[4..12] != FOOTER_MAGIC {
        return None;
    }
    let plen = u32::from_le_bytes(tail[0..4].try_into().ok()?) as usize;
    let off = u64::from_le_bytes(tail[12..20].try_into().ok()?) as usize;
    if off + plen > bytes.len() {
        return None;
    }
    match load_pack(&bytes[off..off + plen]) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("aether: embedded pack could not be decrypted: {e:#}");
            None
        }
    }
}

/// Small deterministic salt helper (per-build salt from project content hash).
pub fn salt_from_project(root: &Path) -> [u8; 16] {
    let mut h = Sha256::new();
    h.update(b"aether-salt");
    let mut files = vec!["aether.project.json".to_string()];
    for d in ["scenes", "behaviours", "assets"] {
        collect_dir(root, d, &mut files);
    }
    files.sort();
    for f in files {
        h.update(f.as_bytes());
        if let Ok(b) = std::fs::read(root.join(&f)) {
            h.update(&b);
        }
    }
    let out = h.finalize();
    let mut s = [0u8; 16];
    s.copy_from_slice(&out[..16]);
    s
}

pub fn exe_path() -> Result<PathBuf> {
    Ok(std::env::current_exe()?)
}
