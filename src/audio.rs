//! Procedural sound effects: synthesize small 16-bit mono WAVs in memory and play them through
//! winmm `PlaySoundW` (no audio crates, no asset files). Rate-limited per effect; silent on
//! non-Windows targets and when `AETHER_MUTE=1`.
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const SR: u32 = 22050;

fn wav_from(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SR.to_le_bytes());
    out.extend_from_slice(&(SR * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

struct Synth {
    out: Vec<i16>,
    phase: f32,
    noise: u32,
}

impl Synth {
    fn new() -> Self {
        Synth { out: Vec::new(), phase: 0.0, noise: 0x1234_5678 }
    }
    /// wave: 0 sine, 1 square, 2 triangle, 3 noise
    fn tone(&mut self, f0: f32, f1: f32, ms: u32, wave: u8, vol: f32) {
        let n = (SR as f32 * ms as f32 / 1000.0) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let f = f0 + (f1 - f0) * t;
            self.phase += f / SR as f32;
            if self.phase >= 1.0 {
                self.phase -= self.phase.floor();
            }
            let v = match wave {
                0 => (self.phase * std::f32::consts::TAU).sin(),
                1 => {
                    if self.phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                2 => 4.0 * (self.phase - 0.5).abs() - 1.0,
                _ => {
                    self.noise ^= self.noise << 13;
                    self.noise ^= self.noise >> 17;
                    self.noise ^= self.noise << 5;
                    ((self.noise & 0xffff) as f32 / 32768.0) - 1.0
                }
            };
            let env = (t * 30.0).min(1.0) * (1.0 - t).powf(1.25);
            self.out.push((v * env * vol * 32767.0 * 0.6) as i16);
        }
    }
    fn noise_burst(&mut self, ms: u32, vol: f32) {
        self.tone(0.0, 0.0, ms, 3, vol);
    }
}

fn synth(name: &str) -> Vec<i16> {
    let mut s = Synth::new();
    match name {
        "jump" => s.tone(380.0, 780.0, 110, 1, 0.30),
        "coin" => {
            s.tone(988.0, 988.0, 55, 0, 0.38);
            s.tone(1319.0, 1319.0, 110, 0, 0.38);
        }
        "blip" => s.tone(720.0, 720.0, 45, 0, 0.32),
        "brick" => {
            s.tone(520.0, 240.0, 75, 1, 0.28);
            s.noise_burst(40, 0.22);
        }
        "flap" => {
            s.noise_burst(35, 0.28);
            s.tone(520.0, 720.0, 50, 0, 0.22);
        }
        "shoot" => s.tone(980.0, 340.0, 70, 1, 0.13),
        "hit" => {
            s.noise_burst(90, 0.28);
            s.tone(170.0, 70.0, 90, 2, 0.30);
        }
        "thud" => {
            s.tone(115.0, 58.0, 120, 2, 0.42);
            s.noise_burst(70, 0.20);
        }
        "build" => {
            s.tone(523.0, 523.0, 70, 0, 0.30);
            s.tone(659.0, 659.0, 70, 0, 0.30);
            s.tone(784.0, 784.0, 120, 0, 0.30);
        }
        "gate" => {
            s.tone(587.0, 880.0, 180, 2, 0.28);
            s.tone(880.0, 1175.0, 220, 0, 0.24);
        }
        "explode" => {
            s.noise_burst(320, 0.46);
            s.tone(85.0, 38.0, 300, 0, 0.46);
        }
        "whoosh" => s.noise_burst(190, 0.20),
        "win" => {
            for f in [523.0f32, 659.0, 784.0, 1047.0] {
                s.tone(f, f, 95, 0, 0.30);
            }
        }
        "lose" => {
            for f in [392.0f32, 311.0, 233.0] {
                s.tone(f, f, 140, 2, 0.30);
            }
        }
        "wave" => {
            s.tone(660.0, 660.0, 80, 1, 0.18);
            s.tone(880.0, 880.0, 150, 1, 0.18);
        }
        _ => s.tone(720.0, 720.0, 45, 0, 0.30),
    }
    s.out
}

#[cfg(windows)]
mod plat {
    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(psz_sound: *const u16, hmod: *mut core::ffi::c_void, fdw_sound: u32) -> i32;
    }
    use std::sync::{Mutex, OnceLock};

    pub fn play(wav: &[u8]) -> bool {
        static KEEP: OnceLock<Mutex<Vec<Vec<u8>>>> = OnceLock::new();
        let store = KEEP.get_or_init(|| Mutex::new(Vec::new()));
        let mut g = store.lock().unwrap();
        g.push(wav.to_vec());
        if g.len() > 6 {
            g.remove(0);
        }
        let ptr = g.last().unwrap().as_ptr() as *const u16;
        // SND_MEMORY (0x0004) | SND_ASYNC (0x0001) | SND_NODEFAULT (0x0002)
        unsafe { PlaySoundW(ptr, std::ptr::null_mut(), 0x0007) != 0 }
    }
}

#[cfg(not(windows))]
mod plat {
    pub fn play(_wav: &[u8]) -> bool {
        false
    }
}

/// Play a named effect (rate-limited per name so overlapping events do not spam the mixer).
pub fn sfx(name: &str) {
    if std::env::var_os("AETHER_MUTE").is_some() {
        return;
    }
    static LAST: OnceLock<Mutex<HashMap<String, Instant>>> = OnceLock::new();
    let map = LAST.get_or_init(|| Mutex::new(HashMap::new()));
    {
        let mut g = map.lock().unwrap();
        let now = Instant::now();
        let min_gap = match name {
            "shoot" => Duration::from_millis(75),
            "hit" | "thud" | "blip" | "brick" => Duration::from_millis(45),
            _ => Duration::from_millis(25),
        };
        if let Some(prev) = g.get(name) {
            if now.duration_since(*prev) < min_gap {
                return;
            }
        }
        g.insert(name.to_string(), now);
    }
    let wav = wav_from(&synth(name));
    let _ = plat::play(&wav);
}
