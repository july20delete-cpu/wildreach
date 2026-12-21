//! Procedural PCM/WAV synthesizer and audio mixer tied directly to AudioSettings.

use crate::save::settings_save::AudioSettings;

pub const SAMPLE_RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SoundEffect {
    Footstep,
    WoodChop,
    StoneMine,
    WaterSplash,
    BuildPlace,
    AttackSwing,
    HarvestPop,
    EatCrunch,
    ThunderCrack,
    UiClick,
    WindLoop,
    RainLoop,
    AmbientMusic,
}

impl SoundEffect {
    pub fn channel(self) -> &'static str {
        match self {
            SoundEffect::AmbientMusic => "music",
            SoundEffect::WindLoop | SoundEffect::RainLoop | SoundEffect::ThunderCrack => "env",
            _ => "sfx",
        }
    }

    pub fn effective_gain(self, settings: &AudioSettings) -> f32 {
        let base = settings.master_volume;
        match self.channel() {
            "music" => base * settings.music_volume,
            "env" => base * settings.environment_volume,
            _ => base * settings.sfx_volume,
        }
        .clamp(0.0, 1.0)
    }
}

/// Generates a mono 16-bit PCM WAV buffer in memory ready for Bevy `AudioSource` (`wav` feature).
pub fn synthesize_wav(effect: SoundEffect) -> Vec<u8> {
    let samples = match effect {
        SoundEffect::Footstep => synth_noise_thump(0.11, 140.0, 0.35, 11),
        SoundEffect::WoodChop => synth_noise_thump(0.18, 195.0, 0.65, 29),
        SoundEffect::StoneMine => synth_metallic_ping(0.16, 860.0, 0.55, 43),
        SoundEffect::WaterSplash => synth_filtered_noise(0.42, 0.25, 0.45, 71),
        SoundEffect::BuildPlace => synth_noise_thump(0.20, 260.0, 0.60, 89),
        SoundEffect::AttackSwing => synth_sweep(0.18, 520.0, 160.0, 0.45),
        SoundEffect::HarvestPop => synth_sweep(0.14, 340.0, 680.0, 0.42),
        SoundEffect::EatCrunch => synth_noise_thump(0.15, 420.0, 0.40, 107),
        SoundEffect::ThunderCrack => synth_thunder(1.6),
        SoundEffect::UiClick => synth_sweep(0.055, 740.0, 520.0, 0.28),
        SoundEffect::WindLoop => synth_filtered_noise(2.4, 0.045, 0.22, 131),
        SoundEffect::RainLoop => synth_filtered_noise(2.0, 0.38, 0.20, 173),
        SoundEffect::AmbientMusic => synth_ambient_chord(4.0),
    };
    encode_wav_mono_i16(&samples, SAMPLE_RATE)
}

fn lcg(state: &mut u64) -> f32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    let u = ((*state >> 33) as u32) as f32 / (u32::MAX as f32);
    u * 2.0 - 1.0
}

fn synth_noise_thump(dur: f32, freq: f32, gain: f32, seed: u64) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (1.0 - t / dur).max(0.0).powi(3);
        let tone = (std::f32::consts::TAU * freq * (1.0 - 0.4 * (t / dur)) * t).sin();
        let noise = lcg(&mut rng) * 0.45;
        let s = (tone * 0.65 + noise) * env * gain;
        out.push(float_to_i16(s));
    }
    out
}

fn synth_metallic_ping(dur: f32, freq: f32, gain: f32, seed: u64) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (1.0 - t / dur).max(0.0).powi(2);
        let a = (std::f32::consts::TAU * freq * t).sin();
        let b = (std::f32::consts::TAU * freq * 1.47 * t).sin() * 0.5;
        let click = if i < 200 { lcg(&mut rng) * 0.55 } else { 0.0 };
        out.push(float_to_i16((a * 0.5 + b + click) * env * gain * 0.6));
    }
    out
}

fn synth_sweep(dur: f32, start_f: f32, end_f: f32, gain: f32) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut phase = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let k = i as f32 / n.max(1) as f32;
        let freq = start_f + (end_f - start_f) * k;
        phase += std::f32::consts::TAU * freq / SAMPLE_RATE as f32;
        let env = (k * std::f32::consts::PI).sin();
        out.push(float_to_i16(phase.sin() * env * gain));
    }
    out
}

fn synth_filtered_noise(dur: f32, alpha: f32, gain: f32, seed: u64) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut rng = seed;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let raw = lcg(&mut rng);
        lp += alpha * (raw - lp);
        let fade = ((i as f32 / 400.0).min(1.0)).min(((n - i) as f32 / 400.0).min(1.0));
        out.push(float_to_i16(lp * gain * fade));
    }
    out
}

fn synth_thunder(dur: f32) -> Vec<i16> {
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut rng = 9973u64;
    let mut lp = 0.0_f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let k = t / dur;
        let crack = if t < 0.08 { (1.0 - t / 0.08) * 0.9 } else { 0.0 };
        let rumble_env = (1.0 - k).max(0.0).powf(1.6) * (0.65 + 0.35 * (t * 9.0).sin());
        let raw = lcg(&mut rng);
        lp += 0.05 * (raw - lp);
        let sub = (std::f32::consts::TAU * 48.0 * t).sin() * 0.35;
        out.push(float_to_i16((raw * crack + (lp * 1.4 + sub) * rumble_env) * 0.65));
    }
    out
}

fn synth_ambient_chord(dur: f32) -> Vec<i16> {
    // Gentle open D-major9 pentatonic pad loop.
    let freqs = [146.83_f32, 220.0, 293.66, 369.99, 440.0];
    let n = (dur * SAMPLE_RATE as f32) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / SAMPLE_RATE as f32;
        let env = (t / dur * std::f32::consts::PI).sin().powf(0.45);
        let mut sum = 0.0_f32;
        for (idx, &f) in freqs.iter().enumerate() {
            let detune = 1.0 + (idx as f32 - 2.0) * 0.0012;
            let swell = 0.65 + 0.35 * (std::f32::consts::TAU * (0.25 + idx as f32 * 0.07) * t).sin();
            sum += (std::f32::consts::TAU * f * detune * t).sin() * swell;
        }
        out.push(float_to_i16(sum / freqs.len() as f32 * 0.38 * env));
    }
    out
}

#[inline]
fn float_to_i16(x: f32) -> i16 {
    (x.clamp(-1.0, 1.0) * 32767.0) as i16
}

/// Encodes mono i16 PCM samples into a standard RIFF/WAVE byte buffer.
pub fn encode_wav_mono_i16(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36 + data_bytes;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&riff_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");
    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    buf.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    buf.extend_from_slice(&1u16.to_le_bytes());  // mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
    buf.extend_from_slice(&2u16.to_le_bytes());  // block align
    buf.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        buf.extend_from_slice(&s.to_le_bytes());
    }
    buf
}
