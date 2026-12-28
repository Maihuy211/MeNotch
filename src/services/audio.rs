use crate::state::{AudioAppSession, AudioMixerSnapshot};
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::Duration;
use windows::core::{Interface, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolume, IAudioMeterInformation};
use windows::Win32::Media::Audio::{
    eCapture, eMultimedia, eRender, AudioSessionStateActive, AudioSessionStateInactive,
    IAudioSessionControl2, IAudioSessionManager2, IMMDeviceEnumerator, ISimpleAudioVolume,
    MMDeviceEnumerator,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone)]
pub enum AudioCommand {
    SetMasterVolume(f32),
    ToggleMasterMute,
    SetMicVolume(f32),
    ToggleMicMute,
    SetAppVolume { id: String, volume: f32 },
    ToggleAppMute(String),
    Shutdown,
}

pub struct AudioService {
    pub cmd_tx: Sender<AudioCommand>,
    pub update_rx: Receiver<AudioMixerSnapshot>,
}

fn friendly_process_name(pid: u32) -> String {
    if pid == 0 {
        return "Hệ thống".to_string();
    }
    unsafe {
        if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buf = [0u16; 512];
            let mut size = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(
                handle,
                PROCESS_NAME_WIN32,
                PWSTR(buf.as_mut_ptr()),
                &mut size,
            )
            .is_ok();
            let _ = CloseHandle(handle);
            if ok && size > 0 {
                let full = String::from_utf16_lossy(&buf[..size as usize]);
                if let Some(stem) = std::path::Path::new(&full)
                    .file_stem()
                    .and_then(|s| s.to_str())
                {
                    let clean = match stem.to_lowercase().as_str() {
                        "chrome" => "Google Chrome".to_string(),
                        "msedge" => "Microsoft Edge".to_string(),
                        "spotify" => "Spotify".to_string(),
                        "discord" => "Discord".to_string(),
                        "firefox" => "Firefox".to_string(),
                        "vlc" => "VLC".to_string(),
                        "lark" | "feishu" => "Lark".to_string(),
                        "zalo" => "Zalo".to_string(),
                        other => {
                            let mut chars = other.chars();
                            match chars.next() {
                                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                                None => "App".to_string(),
                            }
                        }
                    };
                    return clean;
                }
            }
        }
    }
    format!("App #{pid}")
}

fn read_audio_snapshot(enumerator: &IMMDeviceEnumerator) -> AudioMixerSnapshot {
    let mut snap = AudioMixerSnapshot::default();
    unsafe {
        if let Ok(render_dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
            if let Ok(ep_vol) = render_dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                snap.master_volume = ep_vol.GetMasterVolumeLevelScalar().unwrap_or(0.5);
                snap.master_muted = ep_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            }

            if let Ok(mgr) = render_dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                if let Ok(list) = mgr.GetSessionEnumerator() {
                    let count = list.GetCount().unwrap_or(0);
                    let mut seen: HashMap<String, usize> = HashMap::new();
                    for i in 0..count {
                        let Ok(ctrl) = list.GetSession(i) else { continue };
                        let state = ctrl.GetState().unwrap_or(AudioSessionStateInactive);
                        if state != AudioSessionStateActive && state != AudioSessionStateInactive {
                            continue;
                        }
                        let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() else { continue };
                        if ctrl2.IsSystemSoundsSession().is_ok() {
                            continue;
                        }
                        let pid = ctrl2.GetProcessId().unwrap_or(0);
                        if pid == 0 {
                            continue;
                        }
                        let id = ctrl2
                            .GetSessionInstanceIdentifier()
                            .ok()
                            .and_then(|p| p.to_string().ok())
                            .unwrap_or_else(|| format!("pid:{pid}"));
                        let Ok(svol) = ctrl.cast::<ISimpleAudioVolume>() else { continue };
                        let vol = svol.GetMasterVolume().unwrap_or(1.0);
                        let muted = svol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                        let peak = ctrl
                            .cast::<IAudioMeterInformation>()
                            .ok()
                            .and_then(|m| m.GetPeakValue().ok())
                            .unwrap_or(0.0);

                        let name = friendly_process_name(pid);
                        if let Some(&idx) = seen.get(&name) {
                            if peak > snap.sessions[idx].peak {
                                snap.sessions[idx].peak = peak;
                            }
                            continue;
                        }
                        seen.insert(name.clone(), snap.sessions.len());
                        snap.sessions.push(AudioAppSession {
                            id,
                            pid,
                            name,
                            volume: vol,
                            muted,
                            peak,
                        });
                    }
                }
            }
        }

        if let Ok(cap_dev) = enumerator.GetDefaultAudioEndpoint(eCapture, eMultimedia) {
            if let Ok(mic_vol) = cap_dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                snap.mic_volume = mic_vol.GetMasterVolumeLevelScalar().unwrap_or(0.85);
                snap.mic_muted = mic_vol.GetMute().map(|b| b.as_bool()).unwrap_or(false);
            }
            if let Ok(mgr) = cap_dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                if let Ok(list) = mgr.GetSessionEnumerator() {
                    let count = list.GetCount().unwrap_or(0);
                    for i in 0..count {
                        if let Ok(ctrl) = list.GetSession(i) {
                            if ctrl.GetState().ok() == Some(AudioSessionStateActive) {
                                if let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() {
                                    let pid = ctrl2.GetProcessId().unwrap_or(0);
                                    if pid != 0 {
                                        snap.mic_in_use_app = Some(friendly_process_name(pid));
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    snap
}

fn apply_audio_command(enumerator: &IMMDeviceEnumerator, cmd: AudioCommand) {
    unsafe {
        match cmd {
            AudioCommand::SetMasterVolume(v) => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                        let _ = ep.SetMute(false, std::ptr::null());
                        let _ = ep.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null());
                    }
                }
            }
            AudioCommand::ToggleMasterMute => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                        let cur = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                        let _ = ep.SetMute(!cur, std::ptr::null());
                    }
                }
            }
            AudioCommand::SetMicVolume(v) => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eCapture, eMultimedia) {
                    if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                        let _ = ep.SetMute(false, std::ptr::null());
                        let _ = ep.SetMasterVolumeLevelScalar(v.clamp(0.0, 1.0), std::ptr::null());
                    }
                }
            }
            AudioCommand::ToggleMicMute => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eCapture, eMultimedia) {
                    if let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) {
                        let cur = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                        let _ = ep.SetMute(!cur, std::ptr::null());
                    }
                }
            }
            AudioCommand::SetAppVolume { id, volume } => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    if let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                        if let Ok(list) = mgr.GetSessionEnumerator() {
                            for i in 0..list.GetCount().unwrap_or(0) {
                                if let Ok(ctrl) = list.GetSession(i) {
                                    if let Ok(c2) = ctrl.cast::<IAudioSessionControl2>() {
                                        let sid = c2
                                            .GetSessionInstanceIdentifier()
                                            .ok()
                                            .and_then(|p| p.to_string().ok())
                                            .unwrap_or_default();
                                        if sid == id {
                                            if let Ok(sv) = ctrl.cast::<ISimpleAudioVolume>() {
                                                let _ = sv.SetMute(false, std::ptr::null());
                                                let _ = sv.SetMasterVolume(volume.clamp(0.0, 1.0), std::ptr::null());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            AudioCommand::ToggleAppMute(id) => {
                if let Ok(dev) = enumerator.GetDefaultAudioEndpoint(eRender, eMultimedia) {
                    if let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                        if let Ok(list) = mgr.GetSessionEnumerator() {
                            for i in 0..list.GetCount().unwrap_or(0) {
                                if let Ok(ctrl) = list.GetSession(i) {
                                    if let Ok(c2) = ctrl.cast::<IAudioSessionControl2>() {
                                        let sid = c2
                                            .GetSessionInstanceIdentifier()
                                            .ok()
                                            .and_then(|p| p.to_string().ok())
                                            .unwrap_or_default();
                                        if sid == id {
                                            if let Ok(sv) = ctrl.cast::<ISimpleAudioVolume>() {
                                                let cur = sv.GetMute().map(|b| b.as_bool()).unwrap_or(false);
                                                let _ = sv.SetMute(!cur, std::ptr::null());
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            AudioCommand::Shutdown => {}
        }
    }
}

impl AudioService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<AudioCommand>();
        let (update_tx, update_rx) = mpsc::channel::<AudioMixerSnapshot>();

        thread::Builder::new()
            .name("menotch-audio".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                let enumerator: Option<IMMDeviceEnumerator> = unsafe {
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()
                };

                loop {
                    let mut handled = false;
                    match cmd_rx.recv_timeout(Duration::from_millis(600)) {
                        Ok(AudioCommand::Shutdown) => break,
                        Ok(cmd) => {
                            if let Some(ref en) = enumerator {
                                apply_audio_command(en, cmd);
                                // Drain burst slider commands so volume tracking stays instant
                                while let Ok(next_cmd) = cmd_rx.try_recv() {
                                    if matches!(next_cmd, AudioCommand::Shutdown) {
                                        unsafe { CoUninitialize(); }
                                        return;
                                    }
                                    apply_audio_command(en, next_cmd);
                                }
                            }
                            handled = true;
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }

                    if let Some(ref en) = enumerator {
                        let snap = read_audio_snapshot(en);
                        let _ = update_tx.send(snap);
                        let _ = handled;
                        unsafe {
                            let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                        }
                    }
                }

                unsafe {
                    CoUninitialize();
                }
            })
            .ok();

        Self { cmd_tx, update_rx }
    }
}
