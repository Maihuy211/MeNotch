use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, PlaySoundW, CALLBACK_NULL, HWAVEOUT, SND_ASYNC, SND_MEMORY, SND_NODEFAULT,
    WAVEFORMATEX, WAVEHDR, WAVE_MAPPER, WHDR_BEGINLOOP, WHDR_ENDLOOP,
};
use windows::Win32::Media::MediaFoundation::{
    IMFSourceReader, MFCreateMFByteStreamOnStream, MFCreateMediaType,
    MFCreateSourceReaderFromByteStream, MFCreateSourceReaderFromURL, MFShutdown, MFStartup,
    MFAudioFormat_PCM, MFMediaType_Audio, MFSTARTUP_NOSOCKET, MF_MT_AUDIO_BITS_PER_SAMPLE,
    MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE, MF_MT_SUBTYPE,
    MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_VERSION,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::UI::Shell::SHCreateMemStream;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientSoundKind {
    Off,
    LofiChords,
    Rain,
    Ocean,
    Fireplace,
    NightForest,
    BrownNoise,
    Cafe,
    ThetaFocus,
    Custom,
}

impl AmbientSoundKind {
    pub fn from_u8(idx: u8) -> Self {
        match idx {
            1 => Self::LofiChords,
            2 => Self::Rain,
            3 => Self::Ocean,
            4 => Self::Fireplace,
            5 => Self::NightForest,
            6 => Self::BrownNoise,
            7 => Self::Cafe,
            8 => Self::ThetaFocus,
            9 => Self::Custom,
            _ => Self::Off,
        }
    }
}

// 8 curated real studio stereo chill tracks (MIT open-source recordings from Moodist & Open Lofi,
// normalized & seamlessly crossfaded at 44.1 kHz stereo MP3 — decoded on demand to RAM, 0 RAM when idle).
const MP3_LOFI: &[u8] = include_bytes!("../../assets/sounds/01_lofi.mp3");
const MP3_RAIN: &[u8] = include_bytes!("../../assets/sounds/02_rain.mp3");
const MP3_OCEAN: &[u8] = include_bytes!("../../assets/sounds/03_ocean.mp3");
const MP3_FIREPLACE: &[u8] = include_bytes!("../../assets/sounds/04_fireplace.mp3");
const MP3_FOREST: &[u8] = include_bytes!("../../assets/sounds/05_forest.mp3");
const MP3_BROWN: &[u8] = include_bytes!("../../assets/sounds/06_brown.mp3");
const MP3_CAFE: &[u8] = include_bytes!("../../assets/sounds/07_cafe.mp3");
const MP3_THETA: &[u8] = include_bytes!("../../assets/sounds/08_theta.mp3");

static CHIME_SOFT: OnceLock<Vec<u8>> = OnceLock::new();
static CHIME_URGENT: OnceLock<Vec<u8>> = OnceLock::new();

struct ActiveWaveOut {
    hwo: isize,
    hdr: Box<WAVEHDR>,
    _pcm: Vec<u8>,
}

// Exclusively owned Win32 waveOut handle + pinned header/PCM buffer, strictly synchronized by Mutex.
unsafe impl Send for ActiveWaveOut {}

impl ActiveWaveOut {
    fn stop_and_close(mut self) {
        unsafe {
            let hwo = HWAVEOUT(self.hwo as *mut _);
            let _ = waveOutReset(hwo);
            let _ = waveOutUnprepareHeader(
                hwo,
                &mut *self.hdr,
                std::mem::size_of::<WAVEHDR>() as u32,
            );
            let _ = waveOutClose(hwo);
        }
    }
}

static PLAYBACK_GEN: AtomicU64 = AtomicU64::new(0);
static ACTIVE_PLAYER: OnceLock<Mutex<Option<ActiveWaveOut>>> = OnceLock::new();

fn player_slot() -> &'static Mutex<Option<ActiveWaveOut>> {
    ACTIVE_PLAYER.get_or_init(|| Mutex::new(None))
}

fn stop_active_player() {
    if let Ok(mut guard) = player_slot().lock() {
        if let Some(old) = guard.take() {
            old.stop_and_close();
        }
    }
}

/// Decodes any Windows-supported audio stream (MP3, WAV, M4A, AAC, FLAC, WMA) via native
/// Media Foundation into 44.1 kHz 16-bit Stereo PCM bytes.
fn decode_reader_to_pcm(reader: &IMFSourceReader) -> Option<Vec<u8>> {
    unsafe {
        let out_type = MFCreateMediaType().ok()?;
        out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).ok()?;
        out_type.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).ok()?;
        out_type.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 2).ok()?;
        out_type.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, 44_100).ok()?;
        out_type.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16).ok()?;
        reader
            .SetCurrentMediaType(MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32, None, &out_type)
            .ok()?;

        // Cap decoded loop at 120 seconds (~21 MB max even if user picks a huge song file)
        const MAX_PCM_BYTES: usize = 44_100 * 4 * 120;
        let mut pcm: Vec<u8> = Vec::with_capacity(44_100 * 4 * 24);
        loop {
            let mut flags = 0u32;
            let mut sample = None;
            if reader
                .ReadSample(
                    MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32,
                    0,
                    None,
                    Some(&mut flags),
                    None,
                    Some(&mut sample),
                )
                .is_err()
            {
                break;
            }
            if let Some(s) = sample {
                if let Ok(buf) = s.ConvertToContiguousBuffer() {
                    let mut ptr = std::ptr::null_mut();
                    let mut cur_len = 0u32;
                    if buf.Lock(&mut ptr, None, Some(&mut cur_len)).is_ok() {
                        if !ptr.is_null() && cur_len > 0 {
                            let take = (cur_len as usize).min(MAX_PCM_BYTES.saturating_sub(pcm.len()));
                            if take > 0 {
                                pcm.extend_from_slice(std::slice::from_raw_parts(ptr, take));
                            }
                        }
                        let _ = buf.Unlock();
                    }
                }
            }
            // MF_SOURCE_READERF_ENDOFSTREAM = 0x2
            if (flags & 0x2) != 0 || pcm.len() >= MAX_PCM_BYTES {
                break;
            }
        }
        if pcm.len() < 44_100 * 4 {
            return None;
        }
        Some(pcm)
    }
}

/// Removes MP3 encoder priming/padding silence at head/tail and applies a 140ms stereo
/// overlap-crossfade so looping via `waveOut` is 100% sample-accurate and click-free.
fn make_gapless_stereo_pcm(raw: Vec<u8>) -> Vec<u8> {
    let frame_count = raw.len() / 4;
    if frame_count < 8820 {
        return raw;
    }
    let mut samples: Vec<i16> = Vec::with_capacity(frame_count * 2);
    for chunk in raw.chunks_exact(2) {
        samples.push(i16::from_le_bytes([chunk[0], chunk[1]]));
    }

    let max_trim = 2400.min(frame_count / 12);
    let mut start_f = 0usize;
    while start_f < max_trim {
        let l = samples[start_f * 2].abs();
        let r = samples[start_f * 2 + 1].abs();
        if l > 36 || r > 36 {
            break;
        }
        start_f += 1;
    }
    let mut end_f = frame_count;
    while end_f > start_f + 8820 && frame_count - end_f < max_trim {
        let l = samples[(end_f - 1) * 2].abs();
        let r = samples[(end_f - 1) * 2 + 1].abs();
        if l > 36 || r > 36 {
            break;
        }
        end_f -= 1;
    }

    let trimmed_frames = end_f - start_f;
    let fade_frames = 6174.min(trimmed_frames / 8); // ~140ms smooth loop blend
    let out_frames = trimmed_frames - fade_frames;
    let mut out = Vec::with_capacity(out_frames * 4);

    for f in 0..out_frames {
        let base_i = (start_f + f) * 2;
        let (mut l, mut r) = (samples[base_i] as f32, samples[base_i + 1] as f32);
        if f < fade_frames {
            let tail_i = (start_f + out_frames + f) * 2;
            let w = f as f32 / fade_frames as f32;
            l = samples[tail_i] as f32 * (1.0 - w) + l * w;
            r = samples[tail_i + 1] as f32 * (1.0 - w) + r * w;
        }
        let li = (l.clamp(-32767.0, 32767.0)) as i16;
        let ri = (r.clamp(-32767.0, 32767.0)) as i16;
        out.extend_from_slice(&li.to_le_bytes());
        out.extend_from_slice(&ri.to_le_bytes());
    }
    out
}

fn decode_bytes_mp3(bytes: &[u8]) -> Option<Vec<u8>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mf_ok = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).is_ok();
        let res = if mf_ok {
            SHCreateMemStream(Some(bytes)).and_then(|stream| {
                let bs = MFCreateMFByteStreamOnStream(&stream).ok()?;
                let reader = MFCreateSourceReaderFromByteStream(&bs, None).ok()?;
                decode_reader_to_pcm(&reader)
            })
        } else {
            None
        };
        if mf_ok {
            let _ = MFShutdown();
        }
        CoUninitialize();
        res.map(make_gapless_stereo_pcm)
    }
}

fn decode_file_audio(path: &str) -> Option<Vec<u8>> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mf_ok = MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).is_ok();
        let res = if mf_ok {
            let h = HSTRING::from(path);
            MFCreateSourceReaderFromURL(&h, None)
                .ok()
                .and_then(|reader| decode_reader_to_pcm(&reader))
        } else {
            None
        };
        if mf_ok {
            let _ = MFShutdown();
        }
        CoUninitialize();
        res.map(make_gapless_stereo_pcm)
    }
}

fn start_waveout_loop(mut pcm: Vec<u8>) -> Option<ActiveWaveOut> {
    if pcm.is_empty() {
        return None;
    }
    unsafe {
        let wfx = WAVEFORMATEX {
            wFormatTag: 1, // WAVE_FORMAT_PCM
            nChannels: 2,
            nSamplesPerSec: 44_100,
            nAvgBytesPerSec: 44_100 * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut hwo = HWAVEOUT::default();
        if waveOutOpen(Some(&mut hwo), WAVE_MAPPER, &wfx, 0, 0, CALLBACK_NULL) != 0 {
            return None;
        }
        let mut hdr = Box::new(WAVEHDR {
            lpData: windows::core::PSTR(pcm.as_mut_ptr()),
            dwBufferLength: pcm.len() as u32,
            dwFlags: WHDR_BEGINLOOP | WHDR_ENDLOOP,
            dwLoops: u32::MAX,
            ..Default::default()
        });
        if waveOutPrepareHeader(hwo, &mut *hdr, std::mem::size_of::<WAVEHDR>() as u32) != 0 {
            let _ = waveOutClose(hwo);
            return None;
        }
        if waveOutWrite(hwo, &mut *hdr, std::mem::size_of::<WAVEHDR>() as u32) != 0 {
            let _ = waveOutUnprepareHeader(hwo, &mut *hdr, std::mem::size_of::<WAVEHDR>() as u32);
            let _ = waveOutClose(hwo);
            return None;
        }
        Some(ActiveWaveOut {
            hwo: hwo.0 as isize,
            hdr,
            _pcm: pcm,
        })
    }
}

pub fn set_ambient_sound(kind: AmbientSoundKind, custom_path: &str) {
    let gen = PLAYBACK_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    stop_active_player();
    if kind == AmbientSoundKind::Off {
        return;
    }

    let custom_owned = custom_path.trim().to_string();
    std::thread::spawn(move || {
        let pcm = match kind {
            AmbientSoundKind::LofiChords => decode_bytes_mp3(MP3_LOFI),
            AmbientSoundKind::Rain => decode_bytes_mp3(MP3_RAIN),
            AmbientSoundKind::Ocean => decode_bytes_mp3(MP3_OCEAN),
            AmbientSoundKind::Fireplace => decode_bytes_mp3(MP3_FIREPLACE),
            AmbientSoundKind::NightForest => decode_bytes_mp3(MP3_FOREST),
            AmbientSoundKind::BrownNoise => decode_bytes_mp3(MP3_BROWN),
            AmbientSoundKind::Cafe => decode_bytes_mp3(MP3_CAFE),
            AmbientSoundKind::ThetaFocus => decode_bytes_mp3(MP3_THETA),
            AmbientSoundKind::Custom => {
                if custom_owned.is_empty() || !std::path::Path::new(&custom_owned).exists() {
                    None
                } else {
                    decode_file_audio(&custom_owned)
                }
            }
            AmbientSoundKind::Off => None,
        };

        if PLAYBACK_GEN.load(Ordering::SeqCst) != gen {
            return;
        }
        let Some(pcm_data) = pcm else { return };
        if let Ok(mut guard) = player_slot().lock() {
            if PLAYBACK_GEN.load(Ordering::SeqCst) != gen {
                return;
            }
            if let Some(old) = guard.take() {
                old.stop_and_close();
            }
            *guard = start_waveout_loop(pcm_data);
        }
    });
}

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

pub const ALARM_KIND_LABELS: [&str; 5] = [
    "Dịu nhẹ",
    "Sáng trong",
    "Báo thức",
    "Đồng hồ",
    "Tùy chọn",
];

pub fn alarm_kind_label(kind: u8) -> &'static str {
    ALARM_KIND_LABELS
        .get(kind as usize)
        .copied()
        .unwrap_or("Dịu nhẹ")
}

static ALARM_0: OnceLock<Vec<u8>> = OnceLock::new();
static ALARM_1: OnceLock<Vec<u8>> = OnceLock::new();
static ALARM_2: OnceLock<Vec<u8>> = OnceLock::new();
static ALARM_3: OnceLock<Vec<u8>> = OnceLock::new();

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

/// Plays the user's selected task alarm ringtone (0..3 built-in synthesized chimes, 4 custom MP3/WAV).
pub fn play_alarm_sound(kind: u8, custom_path: &str) {
    if kind == 4 && !custom_path.trim().is_empty() && std::path::Path::new(custom_path).is_file() {
        let path_owned = custom_path.trim().to_string();
        std::thread::spawn(move || {
            let Some(pcm) = decode_file_audio(&path_owned) else {
                play_alarm_sound(0, "");
                return;
            };
            // Play up to ~4 seconds of the custom ringtone without looping forever
            let max_bytes = 44_100 * 4 * 4;
            let trimmed = if pcm.len() > max_bytes {
                pcm[..max_bytes].to_vec()
            } else {
                pcm
            };
            let mut wav = Vec::with_capacity(44 + trimmed.len());
            let data_len = trimmed.len() as u32;
            wav.extend_from_slice(b"RIFF");
            wav.extend_from_slice(&(36 + data_len).to_le_bytes());
            wav.extend_from_slice(b"WAVE");
            wav.extend_from_slice(b"fmt ");
            wav.extend_from_slice(&16u32.to_le_bytes());
            wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
            wav.extend_from_slice(&2u16.to_le_bytes()); // stereo
            wav.extend_from_slice(&44_100u32.to_le_bytes());
            wav.extend_from_slice(&(44_100u32 * 4).to_le_bytes());
            wav.extend_from_slice(&4u16.to_le_bytes());
            wav.extend_from_slice(&16u16.to_le_bytes());
            wav.extend_from_slice(b"data");
            wav.extend_from_slice(&data_len.to_le_bytes());
            wav.extend_from_slice(&trimmed);
            unsafe {
                let _ = PlaySoundW(
                    PCWSTR(wav.as_ptr() as *const u16),
                    None,
                    SND_MEMORY | SND_NODEFAULT, // SND_SYNC (0) keeps WAV alive on this thread until done
                );
            }
        });
        return;
    }

    let wav = match kind {
        1 => ALARM_1.get_or_init(|| {
            build_pcm_wav(
                &[
                    (523.25, 0.00, 0.16),
                    (659.25, 0.11, 0.16),
                    (783.99, 0.22, 0.18),
                    (1046.50, 0.34, 0.38),
                ],
                0.78,
            )
        }),
        2 => ALARM_2.get_or_init(|| {
            build_pcm_wav(
                &[
                    (880.0, 0.00, 0.14),
                    (1174.66, 0.12, 0.20),
                    (880.0, 0.42, 0.14),
                    (1174.66, 0.54, 0.24),
                ],
                0.85,
            )
        }),
        3 => ALARM_3.get_or_init(|| {
            build_pcm_wav(
                &[
                    (1318.5, 0.00, 0.09),
                    (1318.5, 0.14, 0.09),
                    (1318.5, 0.28, 0.09),
                    (1568.0, 0.44, 0.18),
                ],
                0.78,
            )
        }),
        _ => ALARM_0.get_or_init(|| {
            build_pcm_wav(&[(587.33, 0.0, 0.22), (880.0, 0.14, 0.34), (1174.66, 0.28, 0.42)], 0.72)
        }),
    };
    unsafe {
        let _ = PlaySoundW(
            PCWSTR(wav.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_chill_mp3_tracks_decode_cleanly_via_media_foundation() {
        for (name, bytes) in [
            ("lofi", MP3_LOFI),
            ("rain", MP3_RAIN),
            ("ocean", MP3_OCEAN),
            ("fireplace", MP3_FIREPLACE),
            ("forest", MP3_FOREST),
            ("brown", MP3_BROWN),
            ("cafe", MP3_CAFE),
            ("theta", MP3_THETA),
        ] {
            let pcm = decode_bytes_mp3(bytes)
                .unwrap_or_else(|| panic!("Failed to decode embedded {name} MP3 via Media Foundation"));
            assert!(
                pcm.len() >= 44_100 * 4 * 10,
                "{name} decoded PCM unexpectedly short: {} bytes",
                pcm.len()
            );
        }
    }
}
