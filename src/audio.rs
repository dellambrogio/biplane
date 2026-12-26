use std::f32::consts::TAU;

use macroquad::audio::{PlaySoundParams, Sound, load_sound_from_bytes, play_sound, stop_sound};

use crate::game::SoundEvent;

const SAMPLE_RATE: u32 = 22_050;

pub struct RetroAudio {
    pub muted: bool,
    drone_playing: bool,
    drone: Option<Sound>,
    shoot: Option<Sound>,
    explosion: Option<Sound>,
    menu: Option<Sound>,
}

async fn load_wav(name: &str, bytes: &[u8]) -> Option<Sound> {
    match load_sound_from_bytes(bytes).await {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("[audio] failed to load '{name}': {e}");
            None
        }
    }
}

impl RetroAudio {
    pub async fn new() -> Self {
        let drone = load_wav("drone", &gen_propeller_drone_wav()).await;
        let shoot = load_wav("shoot", &gen_shoot_wav()).await;
        let explosion = load_wav("explosion", &gen_explosion_wav()).await;
        let menu = load_wav("menu", &gen_menu_wav()).await;

        Self {
            muted: false,
            drone_playing: false,
            drone,
            shoot,
            explosion,
            menu,
        }
    }

    pub fn set_drone(&mut self, active: bool) {
        let want = active && !self.muted;
        if want && !self.drone_playing {
            if let Some(s) = &self.drone {
                play_sound(
                    s,
                    PlaySoundParams {
                        looped: true,
                        volume: 0.08,
                    },
                );
                self.drone_playing = true;
            }
        } else if !want && self.drone_playing {
            if let Some(s) = &self.drone {
                stop_sound(s);
            }
            self.drone_playing = false;
        }
    }

    pub fn play(&self, event: SoundEvent) {
        if self.muted {
            return;
        }
        let (sound, volume) = match event {
            SoundEvent::Shoot => (&self.shoot, 0.28),
            SoundEvent::Explosion | SoundEvent::BalloonPop => (&self.explosion, 0.36),
            SoundEvent::MenuMove => (&self.menu, 0.16),
        };
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume,
                },
            );
        }
    }
}

fn encode_wav_mono_i16(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);

    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");

    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());

    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn lcg(state: &mut u32) -> f32 {
    *state = state.wrapping_mul(1664525).wrapping_add(1013904223);
    ((*state >> 16) as f32 / 32768.0) - 1.0
}

/// Authentic low buzzing Intellivision biplane engine drone
fn gen_propeller_drone_wav() -> Vec<u8> {
    let dur = 0.5;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        // Exact integer cycles over 0.5s for seamless looping!
        let f1 = 76.0;
        let mod_lfo = 0.72 + 0.28 * (TAU * 18.0 * t).sin();
        let saw = 2.0 * ((f1 * t) % 1.0) - 1.0;
        let sub = (TAU * (f1 * 0.5) * t).sin();
        samples.push((saw * 0.45 + sub * 0.35) * mod_lfo * 0.55);
    }
    encode_wav_mono_i16(&samples)
}

/// Crisp short white-noise pop for machine gun shots
fn gen_shoot_wav() -> Vec<u8> {
    let dur = 0.055;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut rng = 0x1234_5678u32;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let p = t / dur;
        let env = (1.0 - p).powf(1.8);
        let noise = lcg(&mut rng);
        samples.push(noise * env * 0.85);
    }
    encode_wav_mono_i16(&samples)
}

/// Authentic long static white-noise "PSHHHHHT!" explosion from the original game
fn gen_explosion_wav() -> Vec<u8> {
    let dur = 0.85;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut rng = 0xDEAD_BEEFu32;
    let mut lp = 0.0f32;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let p = t / dur;
        let env = if p < 0.04 {
            p / 0.04
        } else {
            (1.0 - (p - 0.04) / 0.96).powf(1.35)
        };
        let white = lcg(&mut rng);
        // Bright hiss that slightly darkens at the tail
        let cutoff = 0.65 * (1.0 - p * 0.55);
        lp += cutoff * (white - lp);
        samples.push(lp * env * 1.1);
    }
    encode_wav_mono_i16(&samples)
}

fn gen_menu_wav() -> Vec<u8> {
    let dur = 0.04;
    let n = (SAMPLE_RATE as f32 * dur) as usize;
    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let p = t / dur;
        let env = (1.0 - p).max(0.0);
        let sq = if (TAU * 620.0 * t).sin() >= 0.0 { 0.4 } else { -0.4 };
        samples.push(sq * env);
    }
    encode_wav_mono_i16(&samples)
}
