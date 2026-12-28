use std::sync::OnceLock;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{
    PlaySoundW, SND_ASYNC, SND_LOOP, SND_MEMORY, SND_NODEFAULT, SND_PURGE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientSoundKind {
    Off,
    Rain,
    Wind,
    Focus,
    Fireplace,
}

static CHIME_SOFT: OnceLock<Vec<u8>> = OnceLock::new();
static CHIME_URGENT: OnceLock<Vec<u8>> = OnceLock::new();
static AMB_RAIN: OnceLock<Vec<u8>> = OnceLock::new();
static AMB_WIND: OnceLock<Vec<u8>> = OnceLock::new();
static AMB_FOCUS: OnceLock<Vec<u8>> = OnceLock::new();
static AMB_FIRE: OnceLock<Vec<u8>> = OnceLock::new();

fn wrap_pcm_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        wav.extend_from_slice(&v.to_le_bytes());
    }
    wav
}

fn build_pcm_wav(notes: &[(f32, f32, f32)], volume: f32) -> Vec<u8> {
    let sample_rate: u32 = 22050;
    let total_secs: f32 = notes.iter().map(|(_, s, d)| s + d).fold(0.0, f32::max);
    let num_samples = ((total_secs * sample_rate as f32) as usize).max(1);
    let mut mix = vec![0.0f32; num_samples];

    for &(freq, start, dur) in notes {
        let s_idx = (start * sample_rate as f32) as usize;
        let len = (dur * sample_rate as f32) as usize;
        for i in 0..len {
            let idx = s_idx + i;
            if idx >= num_samples {
                break;
            }
            let t = i as f32 / sample_rate as f32;
            let env = if t < 0.012 { t / 0.012 } else { (-t * 8.5).exp() };
            let wave = (std::f32::consts::TAU * freq * t).sin()
                + 0.25 * (std::f32::consts::TAU * freq * 2.0 * t).sin();
            mix[idx] += wave * env * volume * 0.45;
        }
    }
    wrap_pcm_wav(&mix, sample_rate)
}

fn build_ambient_loop(kind: AmbientSoundKind) -> Vec<u8> {
    let sr: u32 = 16000;
    let n = (sr * 3) as usize; // seamless 3-second gentle ambient loop
    let mut out = vec![0.0f32; n];
    let mut seed: u32 = 0x1234_5678;
    let mut lpf = 0.0f32;
    let mut lpf2 = 0.0f32;
    let alpha = match kind {
        AmbientSoundKind::Rain => 0.16,
        AmbientSoundKind::Wind => 0.035,
        AmbientSoundKind::Focus => 0.06,
        AmbientSoundKind::Fireplace => 0.09,
        AmbientSoundKind::Off => 0.0,
    };
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let white = ((seed >> 16) as f32 / 32768.0) - 1.0;
        lpf += alpha * (white - lpf);
        lpf2 += (alpha * 0.6) * (lpf - lpf2);
        let t = i as f32 / sr as f32;
        let swell = 0.78 + 0.22 * (std::f32::consts::TAU * t / 3.0).sin();
        let sample = match kind {
            AmbientSoundKind::Rain => lpf * 0.26,
            AmbientSoundKind::Wind => lpf2 * 0.42 * swell,
            AmbientSoundKind::Focus => {
                let drone = (std::f32::consts::TAU * 136.1 * t).sin() * 0.04;
                lpf2 * 0.30 + drone
            }
            AmbientSoundKind::Fireplace => {
                let crackle = if (seed & 0x3FF) == 1 { white * 0.35 } else { 0.0 };
                lpf2 * 0.32 + crackle
            }
            AmbientSoundKind::Off => 0.0,
        };
        out[i] = sample;
    }
    // Cross-fade ends for clickless looping
    let fade = 800;
    for i in 0..fade {
        let w = i as f32 / fade as f32;
        let end_i = n - fade + i;
        out[end_i] = out[end_i] * (1.0 - w) + out[i] * w;
    }
    wrap_pcm_wav(&out, sr)
}

pub fn set_ambient_sound(kind: AmbientSoundKind) {
    unsafe {
        if kind == AmbientSoundKind::Off {
            let _ = PlaySoundW(PCWSTR::null(), None, SND_PURGE);
            return;
        }
        let wav = match kind {
            AmbientSoundKind::Rain => AMB_RAIN.get_or_init(|| build_ambient_loop(AmbientSoundKind::Rain)),
            AmbientSoundKind::Wind => AMB_WIND.get_or_init(|| build_ambient_loop(AmbientSoundKind::Wind)),
            AmbientSoundKind::Focus => AMB_FOCUS.get_or_init(|| build_ambient_loop(AmbientSoundKind::Focus)),
            AmbientSoundKind::Fireplace => AMB_FIRE.get_or_init(|| build_ambient_loop(AmbientSoundKind::Fireplace)),
            AmbientSoundKind::Off => return,
        };
        let _ = PlaySoundW(
            PCWSTR(wav.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_ASYNC | SND_LOOP | SND_NODEFAULT,
        );
    }
}

pub fn play_notification_chime(urgent: bool) {
    let wav = if urgent {
        CHIME_URGENT.get_or_init(|| {
            build_pcm_wav(&[(880.0, 0.0, 0.16), (1174.66, 0.12, 0.22)], 0.72)
        })
    } else {
        CHIME_SOFT.get_or_init(|| {
            build_pcm_wav(&[(587.33, 0.0, 0.16), (880.0, 0.09, 0.24)], 0.55)
        })
    };
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(wav.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}
