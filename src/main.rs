#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code)]

mod config;
mod i18n;
mod physics;
mod render;
mod services;
mod settings_window;
mod state;
mod win32;

use config::{
    AppConfig, CustomWebSource, MascotAccessory, MascotEyeStyle, MascotSilhouette, NotchAnchor,
    NotchStyle, NotchSurface, Rgba, COLOR_PRESETS,
};
use physics::NotchSprings;
use render::d2d::D2DRenderer;
use render::layout::{CursorKind, FrameLayout, HitAction, Rect};
use render::notch_ui::render_notch_frame;
use services::agents::{AgentCommand, AgentMonitorService, LiveAgentSession};
use services::ai_chat::{
    save_chat_threads, try_quick_calc, AiChatService, AiRequest, ChatMessage, ChatThread,
};
use services::audio::{AudioCommand, AudioService};
use services::capture::{
    open_folder, open_folder_select, pictures_dir, videos_dir, CaptureCommand, CaptureEvent,
    CaptureService,
};
use services::clipboard::{
    clear_clipboard_if_matches, make_shelf_item, read_clipboard_text, write_clipboard_text,
    ClipboardEntry,
};
use services::lyrics::{LyricLine, LyricsData, LyricsRequest, LyricsService};
use services::notifications::{NotchNotification, NotifCommand, NotificationService};
use services::secrets::OtpEntry;
use services::smtc::{MediaCommand, SmtcService};
use services::snip_studio::{run_snip_studio_overlay, SnipOutcome};
use services::sound::{play_alarm_sound, play_notification_chime, set_ambient_sound, AmbientSoundKind};
use services::system_stats::{StatsCommand, SystemStatsService};
use services::tasks::{TaskItem, TtlScratchItem};
use services::utilities::{inspect_link_redirects, run_eyedropper_overlay, PickedColor};
use services::weather::{WeatherService, WeatherSnapshot};
use settings_window::{SettingsSection, SettingsWindow};
use state::{
    AppState, BarDrag, HudKind, InputFieldId, ResizeDrag, ResizeEdge, SliderDrag, SliderKind,
    StripDrag, WindowDrag,
};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use win32::{
    apply_window_input_shape, focus_notch_for_typing, focus_process_window, is_startup_enabled,
    launch_app_command, lock_workstation, open_external_url, pick_any_file_dialog,
    pick_audio_file_dialog, position_notch_window, position_notch_window_free,
    query_edge_yield_state, register_global_hotkeys, restore_notch_noactivate,
    set_night_light_warm, set_stealth_shield, unregister_global_hotkeys, window_and_cursor_pos,
    TrayIcon,
    WindowInputShape, HK_TOGGLE_MIC, HK_TOGGLE_NOTCH, HK_TOGGLE_STEALTH, MENU_EXIT,
    MENU_OPEN_SETTINGS, MENU_RESET_SIZE, MENU_TOGGLE_EXPAND, MENU_TOGGLE_PIN, MENU_TOGGLE_STYLE,
};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::DataExchange::{
    AddClipboardFormatListener, RemoveClipboardFormatListener,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcess};
use windows::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_ESCAPE, VK_LBUTTON,
    VK_RBUTTON, VK_RETURN,
};
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, PostMessageW, PostQuitMessage,
    RegisterClassW, SetCursor, SetTimer, SetWindowLongPtrW, ShowWindow,
    TranslateMessage, CS_DBLCLKS, GWLP_USERDATA, HTCLIENT, HTTRANSPARENT, IDC_ARROW, IDC_HAND,
    IDC_IBEAM, IDC_SIZENESW, IDC_SIZENS, IDC_SIZENWSE, IDC_SIZEWE, MSG, SM_CXSCREEN, SW_HIDE,
    SW_SHOWNOACTIVATE, WM_APP, WM_CHAR, WM_CLIPBOARDUPDATE, WM_COMMAND, WM_DESTROY, WM_DROPFILES,
    WM_HOTKEY, WM_KEYDOWN, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEHWHEEL,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_NCHITTEST, WM_RBUTTONUP, WM_SETCURSOR, WM_TIMER, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

const CANVAS_W: u32 = 860;
const CANVAS_H: u32 = 560;

const WM_APP_SERVICE_UPDATE: u32 = WM_APP + 10;
const WM_APP_TRAY: u32 = WM_APP + 11;
const WM_APP_SETTINGS_WAKE: u32 = WM_APP + 12;
const TIMER_FRAME: usize = 1;
const TIMER_IDLE_POLL: usize = 2;

enum AsyncTaskResult {
    SnipDone(SnipOutcome),
    LinkInspect(Result<Vec<String>, String>),
    ColorPicked(Option<PickedColor>),
}

struct AppRuntime {
    hwnd: HWND,
    dpi_scale: f32,
    renderer: D2DRenderer,
    state: AppState,
    springs: NotchSprings,
    layout: FrameLayout,
    smtc: Option<SmtcService>,
    lyrics_svc: Option<LyricsService>,
    audio: Option<AudioService>,
    stats: Option<SystemStatsService>,
    notifs: Option<NotificationService>,
    ai_svc: Option<AiChatService>,
    agents_svc: Option<AgentMonitorService>,
    capture_svc: Option<CaptureService>,
    weather_svc: Option<WeatherService>,
    async_rx: Receiver<AsyncTaskResult>,
    async_tx: mpsc::Sender<AsyncTaskResult>,
    tray: Option<TrayIcon>,
    settings_win: Option<Box<SettingsWindow>>,
    last_frame_t: Instant,
    last_edge_check: Instant,
    last_cursor_pos: (f32, f32),
    cursor_active_until: Instant,
    frame_timer_active: bool,
    current_cursor: CursorKind,
    seen_initial_audio: bool,
    last_master_vol: f32,
    last_master_muted: bool,
    last_mic_muted: bool,
    last_input_shape: (bool, Option<WindowInputShape>),
    last_anchor: NotchAnchor,
    dirty: bool,
}

impl AppRuntime {
    fn ensure_frame_timer(&mut self, active: bool) {
        if self.frame_timer_active == active {
            return;
        }
        self.frame_timer_active = active;
        unsafe {
            if active {
                let _ = SetTimer(self.hwnd, TIMER_FRAME, 16, None);
            } else {
                let _ = KillTimer(self.hwnd, TIMER_FRAME);
            }
        }
    }

    fn request_render(&mut self) {
        self.dirty = true;
        self.ensure_frame_timer(true);
    }

    fn logical_from_lparam(&self, lp: LPARAM) -> (f32, f32) {
        let px = (lp.0 as i32 & 0xFFFF) as i16 as f32;
        let py = ((lp.0 as i32 >> 16) & 0xFFFF) as i16 as f32;
        (px / self.dpi_scale, py / self.dpi_scale)
    }

    fn logical_cursor_in_window(&self) -> Option<(f32, f32)> {
        unsafe {
            let mut pt = POINT::default();
            if GetCursorPos(&mut pt).is_err() {
                return None;
            }
            let _ = ScreenToClient(self.hwnd, &mut pt);
            Some((pt.x as f32 / self.dpi_scale, pt.y as f32 / self.dpi_scale))
        }
    }

    fn open_or_focus_settings(&mut self, section: SettingsSection) {
        if !self.state.pinned_open {
            self.state.expanded = false;
        }
        self.state.ai_model_picker_open = false;
        if let Some(ref mut w) = self.settings_win {
            if !w.closed {
                w.section = section;
                w.main_scroll = 0.0;
                w.bring_to_front();
                w.render(&self.state, None);
                return;
            }
        }
        self.settings_win = None;
        if let Ok(mut w) = SettingsWindow::open(
            section,
            self.state.config.settings_light_theme,
            self.state.config.language,
            self.hwnd,
            WM_APP_SETTINGS_WAKE,
        ) {
            w.render(&self.state, None);
            self.settings_win = Some(w);
        }
    }

    fn process_settings_events(&mut self) {
        if self.settings_win.as_ref().is_some_and(|w| w.closed) {
            self.settings_win = None;
        }
        if let Some(mut win) = self.settings_win.take() {
            let (changed, trig_shot, trig_rec) = win.apply_pending(&mut self.state, self.hwnd);
            if changed {
                if let Some(ref st) = self.stats {
                    let _ = st.cmd_tx.send(StatsCommand::SetKeepAwake(self.state.config.keep_awake));
                }
                if self.state.config.notch_anchor != self.last_anchor {
                    self.last_anchor = self.state.config.notch_anchor;
                    if self.state.config.is_free_floating() {
                        let (cx, cy) = position_notch_window_free(
                            self.hwnd,
                            CANVAS_W,
                            CANVAS_H,
                            self.dpi_scale,
                            self.state.config.free_pos_x,
                            self.state.config.free_pos_y,
                        );
                        self.state.config.free_pos_x = cx;
                        self.state.config.free_pos_y = cy;
                        self.state.config.save();
                        self.state.peek_revealed = true;
                    } else {
                        position_notch_window(self.hwnd, CANVAS_W, CANVAS_H, self.dpi_scale, self.last_anchor);
                    }
                }
                win.render(&self.state, None);
                self.dirty = true;
                self.ensure_frame_timer(true);
            }
            if !win.closed {
                self.settings_win = Some(win);
            }
            if trig_shot {
                self.execute_action(HitAction::CaptureScreenshot);
            }
            if trig_rec {
                self.execute_action(HitAction::CaptureToggleRecord);
            }
        }
    }

    fn push_system_alert(&mut self, id: &str, app: &str, title: &str, body: &str, accent: Rgba, urgent: bool) {
        let now_s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let notif = NotchNotification {
            id: id.into(),
            app_name: app.into(),
            title: title.into(),
            body: body.into(),
            accent,
            timestamp_secs: now_s,
            is_urgent: urgent,
            is_read: false,
        };
        self.state.notifications.retain(|n| n.id != id);
        self.state.notifications.insert(0, notif.clone());
        if !self.state.config.do_not_disturb {
            self.state.active_notif_banner = Some((notif, Instant::now() + Duration::from_secs(5)));
            if self.state.config.notification_sound_enabled {
                play_notification_chime(urgent);
            }
        }
        self.dirty = true;
    }

    fn launch_snip_studio(&mut self, default_ocr: bool) {
        if self.state.snip_active || self.state.eyedropper_active {
            return;
        }
        self.state.snip_active = true;
        self.state.ocr_busy = default_ocr;
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
        let tx = self.async_tx.clone();
        let hwnd_raw = self.hwnd.0 as isize;
        let lang = self.state.config.language;
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(55));
            let out = run_snip_studio_overlay(lang, default_ocr);
            let _ = tx.send(AsyncTaskResult::SnipDone(out));
            unsafe {
                let _ = PostMessageW(
                    HWND(hwnd_raw as *mut _),
                    WM_APP_SERVICE_UPDATE,
                    None,
                    None,
                );
            }
        });
    }

    fn poll_services(&mut self) {
        if let Some(ref smtc) = self.smtc {
            while let Ok(mut snap) = smtc.update_rx.try_recv() {
                let track_changed = snap.has_session
                    && snap.track_key != 0
                    && snap.track_key != self.state.lyrics.track_key;
                if !snap.has_session {
                    self.state.lyrics = LyricsData::default();
                    self.state.lyric_offset_secs = 0.0;
                } else if track_changed {
                    self.state.lyric_offset_secs = 0.0;
                    self.state.lyrics = LyricsData {
                        track_key: snap.track_key,
                        loading: true,
                        synced: false,
                        lines: Vec::new(),
                    };
                    if let Some(ref lyr) = self.lyrics_svc {
                        let _ = lyr.req_tx.send(LyricsRequest {
                            track_key: snap.track_key,
                            title: snap.title.clone(),
                            artist: snap.artist.clone(),
                            duration_secs: snap.duration_secs,
                        });
                    }
                } else if snap.is_playing && self.state.media.is_playing {
                    // Authoritative SMTC timeline lock: absorb tiny <0.12s IPC jitter so
                    // the 60fps sweep stays silky, and snap IMMEDIATELY when real clock
                    // drifts >= 0.18s (buffering, seeks, tab switches, dropped frames).
                    let diff = snap.position_secs - self.state.media.position_secs;
                    if diff.abs() < 0.12 {
                        snap.position_secs = self.state.media.position_secs;
                    } else if diff.abs() < 0.25 {
                        snap.position_secs = self.state.media.position_secs + diff * 0.65;
                    }
                    // else: keep authoritative snap.position_secs directly!
                }
                self.state.media = snap;
                self.dirty = true;
            }
        }
        if let Some(ref lyr) = self.lyrics_svc {
            while let Ok(data) = lyr.resp_rx.try_recv() {
                if data.track_key == self.state.media.track_key {
                    self.state.lyrics = data;
                    self.dirty = true;
                }
            }
        }
        if let Some(ref audio) = self.audio {
            while let Ok(snap) = audio.update_rx.try_recv() {
                if self.seen_initial_audio {
                    if (snap.master_volume - self.last_master_vol).abs() > 0.015
                        || snap.master_muted != self.last_master_muted
                    {
                        if self.state.active_slider.is_none() && !self.state.expanded {
                            self.state.push_hud(
                                HudKind::Volume,
                                if snap.master_muted { "Đã tắt tiếng Loa" } else { "Âm lượng Loa" },
                                snap.master_volume,
                                snap.master_muted,
                            );
                        }
                    } else if snap.mic_muted != self.last_mic_muted && !self.state.expanded {
                        self.state.push_hud(
                            HudKind::Mic,
                            if snap.mic_muted { "Đã tắt Micro" } else { "Đã bật Micro" },
                            snap.mic_volume,
                            snap.mic_muted,
                        );
                    }
                }
                self.seen_initial_audio = true;
                self.last_master_vol = snap.master_volume;
                self.last_master_muted = snap.master_muted;
                self.last_mic_muted = snap.mic_muted;
                self.state.audio = snap;
                self.dirty = true;
            }
        }
        let stats_snaps: Vec<_> = self
            .stats
            .as_ref()
            .map(|s| s.update_rx.try_iter().collect())
            .unwrap_or_default();
        for snap in stats_snaps {
            // Proactive Laptop System Alerts (low battery <= 18% / high RAM >= 92%)
            if snap.has_battery && !snap.is_charging && snap.battery_percent <= 18 {
                if !self.state.last_low_bat_alert {
                    self.state.last_low_bat_alert = true;
                    let pct = snap.battery_percent;
                    self.push_system_alert(
                        "sys:low_battery",
                        "Pin & Sạc Laptop",
                        &format!("Pin yếu ({pct}%) — Hãy cắm sạc ngay"),
                        "Bật Eco Mode hoặc cắm sạc để tránh sập nguồn.",
                        Rgba::from_hex("#fb7185").unwrap(),
                        true,
                    );
                }
            } else if snap.is_charging || snap.battery_percent > 24 {
                self.state.last_low_bat_alert = false;
            }

            if snap.ram_percent >= 92 {
                if !self.state.last_high_ram_alert {
                    self.state.last_high_ram_alert = true;
                    let rp = snap.ram_percent;
                    self.push_system_alert(
                        "sys:high_ram",
                        "Bộ nhớ RAM",
                        &format!("RAM gần đầy ({rp}% · {:.1}/{:.1} GB)", snap.ram_used_gb, snap.ram_total_gb),
                        "Đóng bớt tab trình duyệt để tránh giật lag.",
                        Rgba::from_hex("#f59e0b").unwrap(),
                        true,
                    );
                }
            } else if snap.ram_percent < 85 {
                self.state.last_high_ram_alert = false;
            }

            self.state.stats = snap;
            self.dirty = true;
            if let Some(ref mut sw) = self.settings_win {
                if !sw.closed {
                    sw.dirty = true;
                }
            }
        }
        if let Some(ref notifs) = self.notifs {
            while let Ok(list) = notifs.update_rx.try_recv() {
                let newest = list.first().cloned();
                let had_newest = newest
                    .as_ref()
                    .is_some_and(|n| self.state.notifications.iter().any(|old| old.id == n.id));
                let sys_kept: Vec<_> = self
                    .state
                    .notifications
                    .iter()
                    .filter(|n| n.id.starts_with("sys:"))
                    .cloned()
                    .collect();
                let mut merged = list;
                merged.extend(sys_kept);
                merged.sort_by(|a, b| b.timestamp_secs.cmp(&a.timestamp_secs));
                self.state.notifications = merged;

                if let Some(n) = newest {
                    if !had_newest && !self.state.config.do_not_disturb {
                        self.state.active_notif_banner = Some((n.clone(), Instant::now() + Duration::from_secs(4)));
                        if self.state.config.notification_sound_enabled {
                            play_notification_chime(n.is_urgent);
                        }
                    }
                }
                self.dirty = true;
            }
        }
        if let Some(ref ai) = self.ai_svc {
            while let Ok(resp) = ai.resp_rx.try_recv() {
                self.state.ai_loading = false;
                match resp.reply {
                    Ok(text) => {
                        self.state.ai_error = None;
                        if let Some(th) = self.state.chat_threads.iter_mut().find(|t| t.id == resp.thread_id) {
                            th.messages.push(ChatMessage {
                                role: "assistant".into(),
                                content: text,
                                model: resp.model_id,
                                timestamp: chrono::Local::now().timestamp(),
                            });
                            save_chat_threads(&self.state.chat_threads);
                        }
                    }
                    Err(e) => {
                        self.state.ai_error = Some(e);
                    }
                }
                self.dirty = true;
            }
        }
        if let Some(ref ag) = self.agents_svc {
            while let Ok(list) = ag.update_rx.try_recv() {
                self.state.live_agents = list;
                self.dirty = true;
                if let Some(ref mut sw) = self.settings_win {
                    if !sw.closed {
                        sw.dirty = true;
                    }
                }
            }
        }
        if let Some(ref cap) = self.capture_svc {
            while let Ok(ev) = cap.evt_rx.try_recv() {
                match ev {
                    CaptureEvent::RecordingState { active, elapsed_secs } => {
                        self.state.is_recording = active;
                        self.state.rec_elapsed_secs = elapsed_secs;
                        if self.state.config.capture_hide_notch {
                            set_stealth_shield(self.hwnd, active || self.state.config.stealth_shield);
                        }
                    }
                    CaptureEvent::Completed(item) => {
                        self.state.shelf_files.insert(0, make_shelf_item(item.file_path.clone()));
                        self.state.recent_captures.insert(0, item.clone());
                        self.state.recent_captures.truncate(10);
                        self.state.capture_toast = Some((item, Instant::now() + Duration::from_secs(7)));
                        if self.state.config.notification_sound_enabled {
                            play_notification_chime(false);
                        }
                    }
                    CaptureEvent::Error(e) => {
                        self.state.push_hud(HudKind::Toast, format!("Lỗi quay/chụp: {e}"), 0.0, true);
                    }
                }
                self.dirty = true;
            }
        }
        if let Some(ref w) = self.weather_svc {
            while let Ok(snap) = w.update_rx.try_recv() {
                self.state.weather = snap;
                self.dirty = true;
            }
        }
        while let Ok(res) = self.async_rx.try_recv() {
            match res {
                AsyncTaskResult::SnipDone(out) => {
                    self.state.snip_active = false;
                    self.state.ocr_busy = false;
                    unsafe {
                        let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    }
                    match out {
                        SnipOutcome::Cancelled => {}
                        SnipOutcome::OcrResult(res) => {
                            self.state.expanded = true;
                            self.state.active_tab = "utilities".into();
                            self.state.util_show_ocr_bar = true;
                            if let Ok(ref txt) = res {
                                self.state.clipboard_guard.ignore_next_text = Some(txt.clone());
                                write_clipboard_text(self.hwnd, txt);
                                self.state.push_hud(
                                    HudKind::Toast,
                                    "Đã quét & chép chữ OCR",
                                    1.0,
                                    false,
                                );
                            } else if let Err(ref e) = res {
                                self.state.push_hud(HudKind::Toast, e.clone(), 0.0, true);
                            }
                            self.state.ocr_result = Some(res);
                        }
                        SnipOutcome::CopiedImage { width, height } => {
                            self.state.push_hud(
                                HudKind::Toast,
                                format!("Đã chép ảnh {width}×{height} vào Clipboard"),
                                1.0,
                                false,
                            );
                        }
                        SnipOutcome::SavedPng(item) => {
                            self.state
                                .shelf_files
                                .insert(0, make_shelf_item(item.file_path.clone()));
                            self.state.recent_captures.insert(0, item.clone());
                            self.state.recent_captures.truncate(10);
                            self.state.capture_toast =
                                Some((item, Instant::now() + Duration::from_secs(7)));
                            if self.state.config.notification_sound_enabled {
                                play_notification_chime(false);
                            }
                            self.state.push_hud(
                                HudKind::Toast,
                                "Đã lưu ảnh cắt PNG",
                                1.0,
                                false,
                            );
                        }
                        SnipOutcome::Error(e) => {
                            self.state.push_hud(HudKind::Toast, e, 0.0, true);
                        }
                    }
                    self.request_render();
                }
                AsyncTaskResult::LinkInspect(r) => {
                    self.state.link_triage_result = Some(r);
                }
                AsyncTaskResult::ColorPicked(picked) => {
                    self.state.eyedropper_active = false;
                    unsafe {
                        let _ = ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                    }
                    self.state.expanded = true;
                    self.state.active_tab = "utilities".into();
                    if let Some(c) = picked {
                        self.state.util_show_ocr_bar = false;
                        self.state.prod.add_saved_color(&c.hex, c.r, c.g, c.b);
                        self.state.clipboard_guard.ignore_next_text = Some(c.hex.clone());
                        write_clipboard_text(self.hwnd, &c.hex);
                        self.state.push_hud(
                            HudKind::Toast,
                            &format!("Đã lưu & chép {}", c.hex),
                            1.0,
                            false,
                        );
                        self.state.picked_color = Some(c);
                    }
                    self.request_render();
                }
            }
            self.dirty = true;
        }
        if self.dirty {
            self.ensure_frame_timer(true);
        }
        if let Some(ref mut sw) = self.settings_win {
            if !sw.closed && sw.dirty {
                sw.render(&self.state, None);
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_t).as_secs_f32().clamp(0.001, 0.05);
        self.last_frame_t = now;

        // Process SettingsWindow events cleanly (also called immediately via WM_APP_SETTINGS_WAKE!)
        self.process_settings_events();

        // OTP 30-second clipboard auto-wipe check
        if let Some((wipe_at, ref secret_code)) = self.state.clipboard_guard.auto_wipe_at {
            if now >= wipe_at {
                let code = secret_code.clone();
                self.state.clipboard_guard.auto_wipe_at = None;
                clear_clipboard_if_matches(self.hwnd, &code);
            }
        }

        // Clear expired transient banners/HUDs
        if self.state.hud.as_ref().is_some_and(|h| now >= h.expires_at) {
            self.state.hud = None;
            self.dirty = true;
        }
        if self.state.capture_toast.as_ref().is_some_and(|(_, exp)| now >= *exp) {
            self.state.capture_toast = None;
            self.dirty = true;
        }
        if self.state.active_notif_banner.as_ref().is_some_and(|(_, exp)| now >= *exp) {
            self.state.active_notif_banner = None;
            self.dirty = true;
        }

        // Prune expired TTL items
        let now_u = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let prev_ttl = self.state.prod.ttl_items.len();
        self.state.prod.ttl_items.retain(|i| i.expires_unix > now_u);
        if self.state.prod.ttl_items.len() != prev_ttl {
            self.state.prod.save();
            self.dirty = true;
        }

        // Pomodoro & Quick Timer countdowns
        if self.state.pomo_running && now.duration_since(self.state.pomo_last_tick) >= Duration::from_secs(1) {
            self.state.pomo_last_tick = now;
            if self.state.pomo_remaining_secs > 0 {
                self.state.pomo_remaining_secs -= 1;
            } else {
                self.state.pomo_running = false;
                play_notification_chime(false);
                self.state.push_hud(HudKind::Toast, "Hoàn thành phiên Pomodoro!", 1.0, false);
            }
            self.dirty = true;
        }
        // Quick Timer & Task Alarm countdowns
        if self.state.quick_timer_running && now.duration_since(self.state.quick_timer_last_tick) >= Duration::from_secs(1) {
            self.state.quick_timer_last_tick = now;
            if self.state.quick_timer_remaining_secs > 0 {
                self.state.quick_timer_remaining_secs -= 1;
            } else {
                self.state.quick_timer_running = false;
                play_notification_chime(true);
                self.state.push_hud(HudKind::Toast, "Hết giờ hẹn nhanh!", 1.0, false);
            }
            self.dirty = true;
        }

        // Scheduled Task Alarms: check due tasks for today & keep ringing every 4s until user acts!
        if let Some(ref alarm) = self.state.active_task_alarm {
            self.state.eq_phase = (self.state.eq_phase + dt) % (std::f32::consts::TAU * 100.0);
            if now.duration_since(self.state.task_alarm_last_ring) >= Duration::from_secs(4) {
                self.state.task_alarm_last_ring = now;
                play_alarm_sound(self.state.config.alarm_sound_kind, &self.state.config.custom_alarm_path);
                let _ = alarm;
            }
            self.dirty = true;
        } else {
            let now_dt = chrono::Local::now();
            let today_iso = now_dt.format("%Y-%m-%d").to_string();
            let now_secs = (chrono::Timelike::hour(&now_dt) * 3600
                + chrono::Timelike::minute(&now_dt) * 60
                + chrono::Timelike::second(&now_dt)) as i32;
            let due_task = self.state.prod.tasks.iter().find(|t| {
                !t.done
                    && !t.reminded
                    && t.date_iso == today_iso
                    && t.due_time
                        .as_deref()
                        .and_then(crate::services::tasks::parse_hhmmss)
                        .is_some_and(|(hh, mm, ss)| (hh * 3600 + mm * 60 + ss) as i32 <= now_secs)
            }).cloned();
            if let Some(task) = due_task {
                let due_str = task.due_time.clone().unwrap_or_default();
                let title_str = task.title.clone();
                self.state.active_task_alarm = Some(task);
                self.state.task_alarm_last_ring = now;
                if self.state.expanded && !self.state.pinned_open {
                    self.state.expanded = false;
                }
                play_alarm_sound(self.state.config.alarm_sound_kind, &self.state.config.custom_alarm_path);
                self.push_system_alert(
                    &format!("sys:task_{due_str}"),
                    "Nhắc việc đúng giờ",
                    &format!("{due_str} · {title_str}"),
                    "Bấm Xong, +5p, Tắt hoặc Xóa trên Notch để dừng chuông.",
                    Rgba::from_hex("#f59e0b").unwrap(),
                    true,
                );
                self.dirty = true;
            }
        }

        // Teleprompter smooth scroll
        if self.state.expanded && self.state.active_tab == "studio" && self.state.studio_sub_tab == 1 && self.state.prompter_playing {
            self.state.prompter_scroll = (self.state.prompter_scroll + self.state.prompter_speed * dt) % 340.0;
            self.dirty = true;
        }

        // Text caret blink
        if self.state.focused_input.is_some() {
            self.state.caret_blink_t += dt;
            self.dirty = true;
        }

        // Adaptive Edge-Yield every ~250ms
        if now.duration_since(self.last_edge_check) >= Duration::from_millis(250) {
            self.last_edge_check = now;
            let (other_app, full_hide) = query_edge_yield_state(self.hwnd);
            if other_app != self.state.other_app_active || full_hide != self.state.fullscreen_hidden {
                self.state.other_app_active = other_app;
                self.state.fullscreen_hidden = full_hide;
                if full_hide && self.state.expanded && !self.state.pinned_open {
                    self.state.expanded = false;
                }
                self.dirty = true;
            }
        }

        // Full-screen 60fps Mẻ cursor gaze + hover auto-peek + hover leave timer
        let mut cursor_tracking_active = false;
        if let Some((lx, ly)) = self.logical_cursor_in_window() {
            let moved = (lx - self.last_cursor_pos.0).abs() > 0.5
                || (ly - self.last_cursor_pos.1).abs() > 0.5;
            if moved {
                self.last_cursor_pos = (lx, ly);
                self.cursor_active_until = now + Duration::from_millis(450);
            }

            let mascot_visible = !self.state.fullscreen_hidden
                && !self.state.is_peek_sliver()
                && self.state.config.mascot_mode != crate::config::MascotMode::Off;
            if mascot_visible {
                let shell = self.layout.shell_rect;
                // Anchor gaze right at Mẻ's actual eye center inside the pill / expanded header
                let cx = if shell.w > 80.0 {
                    shell.x + 54.0
                } else {
                    CANVAS_W as f32 * 0.5
                };
                let cy = if shell.h > 4.0 { shell.y + 18.0 } else { 18.0 };
                let dx = lx - cx;
                let dy = ly - cy;
                let gx = (dx / (dx.abs() + 95.0) * 1.22).clamp(-1.0, 1.0);
                let gy = (dy / (dy.abs() + 85.0) * 1.22).clamp(-1.0, 1.0);
                self.springs.gaze_x.set_target(gx);
                self.springs.gaze_y.set_target(gy);
                cursor_tracking_active = now < self.cursor_active_until;
            }

            let mouse_btn_down = unsafe {
                ((GetAsyncKeyState(VK_LBUTTON.0 as i32) | GetAsyncKeyState(VK_RBUTTON.0 as i32)) as u16 & 0x8000) != 0
            };
            let shell = self.layout.shell_rect;
            let in_hit = self.layout.total_hit_rect.contains(lx, ly);

            let is_floating = self.state.config.notch_style == NotchStyle::Floating;
            if !self.state.expanded && !self.state.fullscreen_hidden {
                if self.state.is_peek_sliver() {
                    // STRICT exact-sliver hit box ONLY (zero outer halo so nearby browser × / + buttons are NEVER affected!)
                    let exact_sliver = if is_floating {
                        Rect::new(shell.x, (shell.y - 3.0).max(0.0), shell.w, shell.h + 5.0)
                    } else {
                        Rect::new(shell.x, 0.0, shell.w, shell.bottom().max(9.0))
                    };
                    if !mouse_btn_down && exact_sliver.contains(lx, ly) {
                        if let Some(since) = self.state.sliver_dwell_since {
                            if now.duration_since(since) >= Duration::from_millis(90) {
                                self.state.peek_revealed = true;
                                self.state.sliver_dwell_since = None;
                                self.state.peek_hover_since = Some(now);
                                self.dirty = true;
                            }
                        } else {
                            self.state.sliver_dwell_since = Some(now);
                            self.dirty = true;
                        }
                    } else if self.state.sliver_dwell_since.is_some() {
                        self.state.sliver_dwell_since = None;
                        self.dirty = true;
                    }
                } else {
                    // Exact horizontal pill width bridging Sliver -> Pill smoothly so Floating never flickers!
                    let exact_pill_zone = if is_floating {
                        Rect::new(shell.x, (shell.y - 6.0).max(0.0), shell.w, shell.h + 6.0)
                    } else {
                        Rect::new(shell.x, 0.0, shell.w, shell.bottom())
                    };
                    let on_exact_pill = !mouse_btn_down && exact_pill_zone.contains(lx, ly);
                    if self.state.config.is_free_floating() || self.state.active_window_drag.is_some() {
                        // In Free-floating pill mode: NEVER auto-expand on hover or shrink to sliver!
                        // User can smoothly grab & drag the capsule pill anywhere; quick click expands.
                        if self.state.peek_hover_since.is_some() {
                            self.state.peek_hover_since = None;
                            self.dirty = true;
                        }
                    } else if on_exact_pill {
                        if let Some(since) = self.state.peek_hover_since {
                            if !self.state.is_recording
                                && !self.state.has_capture_toast()
                                && !self.state.has_notif_banner()
                                && now.duration_since(since) >= Duration::from_millis(240)
                            {
                                self.state.expanded = true;
                                self.state.peek_hover_since = None;
                                self.state.sliver_dwell_since = None;
                                self.dirty = true;
                            }
                        } else {
                            self.state.peek_hover_since = Some(now);
                            self.dirty = true;
                        }
                    } else {
                        if self.state.peek_hover_since.is_some() {
                            self.state.peek_hover_since = None;
                            self.dirty = true;
                        }
                        if self.state.sliver_dwell_since.is_some() {
                            self.state.sliver_dwell_since = None;
                            self.dirty = true;
                        }
                        if self.state.peek_revealed {
                            self.state.peek_revealed = false;
                            self.dirty = true;
                        }
                    }
                }
            } else if self.state.expanded {
                let expanded_keep_zone = Rect::new(shell.x, 0.0, shell.w, shell.bottom());
                let busy = self.state.pinned_open
                    || self.state.focused_input.is_some()
                    || self.state.active_resize.is_some()
                    || self.state.nav_bar_drag.is_some()
                    || self.state.nav_strip_drag.is_some()
                    || self.state.active_slider.is_some()
                    || self.state.eyedropper_active;
                if in_hit || expanded_keep_zone.contains(lx, ly) || busy {
                    self.state.leave_deadline = None;
                } else if self.state.leave_deadline.is_none() {
                    self.state.leave_deadline = Some(now + Duration::from_millis(200));
                } else if let Some(dl) = self.state.leave_deadline {
                    if now >= dl {
                        self.state.expanded = false;
                        self.state.leave_deadline = None;
                        self.state.peek_hover_since = None;
                        self.state.sliver_dwell_since = None;
                        self.state.hovered_action = None;
                        self.state.hovered_edge = None;
                        self.dirty = true;
                    }
                }
            }
        }

        // NavBar drag inertia
        if self.state.nav_momentum_v.abs() > 0.25 && self.state.nav_strip_drag.is_none() {
            self.state.nav_scroll_x = (self.state.nav_scroll_x + self.state.nav_momentum_v)
                .clamp(0.0, self.state.nav_max_scroll);
            self.state.nav_momentum_v *= 0.88;
            if self.state.nav_momentum_v.abs() <= 0.25 {
                self.state.nav_momentum_v = 0.0;
            }
            self.dirty = true;
        }

        // Update spring targets
        let target = self.state.compute_target_dims();
        let immediate = self.state.active_resize.is_some();
        self.springs.set_targets(
            target.w,
            target.h,
            target.r,
            target.ear,
            target.top_gap,
            self.state.expanded,
            immediate,
        );

        let animate_ambient = !self.state.is_peek_sliver()
            && !self.state.is_eco_paused()
            && (self.state.expanded
                || self.state.is_recording
                || self.state.has_capture_toast()
                || self.state.has_notif_banner()
                || self.state.has_active_hud()
                || (self.state.media.has_session && self.state.media.is_playing));
        if self.state.media.has_session && self.state.media.is_playing {
            self.state.eq_phase = (self.state.eq_phase + dt) % (std::f32::consts::TAU * 100.0);
            if self.state.active_slider.is_none() && self.state.media.duration_secs > 1.0 {
                self.state.media.position_secs =
                    (self.state.media.position_secs + dt as f64).min(self.state.media.duration_secs);
            }
        }

        self.springs.step(dt, animate_ambient);

        // Smooth 60-120fps NavBar gliding pill & page slide/fade transition!
        let mut ui_motion_active = false;
        if self.state.nav_pill_init {
            let k = 1.0 - (-20.0 * dt).exp();
            let dx = self.state.nav_pill_target_x - self.state.nav_pill_x;
            let dw = self.state.nav_pill_target_w - self.state.nav_pill_w;
            if dx.abs() > 0.25 || dw.abs() > 0.25 {
                self.state.nav_pill_x += dx * k;
                self.state.nav_pill_w += dw * k;
                ui_motion_active = true;
            } else {
                self.state.nav_pill_x = self.state.nav_pill_target_x;
                self.state.nav_pill_w = self.state.nav_pill_target_w;
            }
        }
        if self.state.page_trans_t < 1.0 {
            self.state.page_trans_t = (self.state.page_trans_t + dt * 5.2).min(1.0);
            ui_motion_active = true;
        }
        if let Some(ref mut sw) = self.settings_win {
            if !sw.closed && sw.step_animation(&self.state, dt) {
                sw.render(&self.state, None);
                ui_motion_active = true;
            }
        }

        let needs_continuous = animate_ambient
            || ui_motion_active
            || self.state.active_task_alarm.is_some()
            || !self.springs.is_geometry_settled()
            || cursor_tracking_active
            || self.state.nav_momentum_v.abs() > 0.25
            || self.state.leave_deadline.is_some()
            || self.state.sliver_dwell_since.is_some()
            || self.state.peek_hover_since.is_some()
            || self.state.has_active_hud()
            || self.state.prompter_playing
            || self.state.eyedropper_active
            || self.state.focused_input.is_some()
            || self.state.pomo_running
            || self.state.quick_timer_running;

        if self.dirty || needs_continuous {
            self.render();
            self.dirty = false;
        }

        self.ensure_frame_timer(needs_continuous);
    }

    fn sync_input_shape(&mut self) {
        let dragging = self.state.active_resize.is_some()
            || self.state.active_window_drag.is_some()
            || self.state.nav_bar_drag.is_some()
            || self.state.nav_strip_drag.is_some()
            || self.state.active_slider.is_some();

        let click_through = !dragging
            && (self.state.fullscreen_hidden
                || self.state.is_peek_sliver()
                || self.layout.total_hit_rect.w <= 1.0
                || self.layout.total_hit_rect.h <= 1.0);

        let phys_shape = if click_through || dragging {
            None
        } else {
            let hr = self.layout.total_hit_rect;
            let s = self.dpi_scale;
            let x1 = (hr.x * s).floor() as i32;
            let y1 = (hr.y * s).floor() as i32;
            let x2 = (hr.right() * s).ceil() as i32;
            let y2 = (hr.bottom() * s).ceil() as i32;
            if self.state.config.notch_style == NotchStyle::Classic {
                let ear = (self.springs.ear.value.max(0.0) * s).ceil() as i32;
                let bot_r = (self.springs.radius.value.max(4.0) * s).round() as i32;
                Some(WindowInputShape::Classic { x1, y1, x2, y2, ear, bot_r })
            } else {
                let rad = if self.state.expanded {
                    (26.0 * s).round() as i32
                } else {
                    ((hr.h * 0.5).min(24.0) * s).round() as i32
                };
                Some(WindowInputShape::Floating { x1, y1, x2, y2, r: rad })
            }
        };

        let next = (click_through, phys_shape);
        if next != self.last_input_shape {
            self.last_input_shape = next;
            apply_window_input_shape(self.hwnd, click_through, phys_shape);
        }
    }

    fn render(&mut self) {
        self.renderer.begin_frame();
        render_notch_frame(
            &mut self.renderer,
            &mut self.state,
            &self.springs,
            CANVAS_W as f32,
            &mut self.layout,
        );
        let _ = self.renderer.end_frame();
        self.sync_input_shape();
    }

    fn submit_ai_message(&mut self) {
        let prompt = self.state.input_buffers.remove(&InputFieldId::AiChat).unwrap_or_default();
        let trimmed = prompt.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        let now_ts = chrono::Local::now().timestamp();
        let model = self.state.current_model_def();

        // Instant offline quick-calc!
        if let Some(calc) = try_quick_calc(&trimmed) {
            if let Some(th) = self.state.active_chat_thread_mut() {
                if th.messages.is_empty() {
                    th.title = trimmed.chars().take(26).collect();
                }
                th.messages.push(ChatMessage { role: "user".into(), content: trimmed, model: model.id.into(), timestamp: now_ts });
                th.messages.push(ChatMessage { role: "assistant".into(), content: calc, model: "QuickCalc".into(), timestamp: now_ts });
            }
            save_chat_threads(&self.state.chat_threads);
            self.request_render();
            return;
        }

        let thread_id = self.state.active_thread_id.clone();
        if let Some(th) = self.state.active_chat_thread_mut() {
            if th.messages.is_empty() {
                th.title = trimmed.chars().take(26).collect();
            }
            th.messages.push(ChatMessage {
                role: "user".into(),
                content: trimmed,
                model: model.id.into(),
                timestamp: now_ts,
            });
        }
        save_chat_threads(&self.state.chat_threads);

        let history = self
            .state
            .active_chat_thread()
            .map(|t| t.messages.clone())
            .unwrap_or_default();
        let api_key = self.state.secrets.get_key(model.provider).unwrap_or("").to_string();
        self.state.ai_loading = true;
        self.state.ai_error = None;
        if let Some(ref ai) = self.ai_svc {
            let _ = ai.req_tx.send(AiRequest {
                thread_id,
                model_id: model.id.into(),
                provider: model.provider.into(),
                api_key,
                history,
                language: self.state.config.language,
            });
        }
        self.request_render();
    }

    fn apply_slider_value(&mut self, kind: &SliderKind, frac: f32) {
        let v = frac.clamp(0.0, 1.0);
        match kind {
            SliderKind::MasterVolume => {
                self.state.audio.master_volume = v;
                self.state.audio.master_muted = false;
                if let Some(ref audio) = self.audio {
                    let _ = audio.cmd_tx.send(AudioCommand::SetMasterVolume(v));
                }
            }
            SliderKind::MicVolume => {
                self.state.audio.mic_volume = v;
                self.state.audio.mic_muted = false;
                if let Some(ref audio) = self.audio {
                    let _ = audio.cmd_tx.send(AudioCommand::SetMicVolume(v));
                }
            }
            SliderKind::MediaSeek => {
                let sec = self.state.media.duration_secs * (v as f64);
                self.state.media.position_secs = sec;
                if let Some(ref smtc) = self.smtc {
                    let _ = smtc.cmd_tx.send(MediaCommand::SeekSecs(sec));
                }
            }
            SliderKind::AppSession(id) => {
                if let Some(sess) = self.state.audio.sessions.iter_mut().find(|s| &s.id == id) {
                    sess.volume = v;
                    sess.muted = false;
                }
                if let Some(ref audio) = self.audio {
                    let _ = audio.cmd_tx.send(AudioCommand::SetAppVolume { id: id.clone(), volume: v });
                }
            }
            SliderKind::GlowIntensity => {
                self.state.config.glow_intensity = (v * 100.0).round() as u8;
                self.state.config.save();
            }
            SliderKind::MascotScale => {
                self.state.config.mascot_scale = (80.0 + v * 60.0).round() as u8;
                self.state.config.save();
            }
        }
        self.request_render();
    }

    fn execute_action(&mut self, action: HitAction) {
        match action {
            HitAction::ExpandNotch => self.state.expanded = true,
            HitAction::SelectTab(id) => {
                if self.state.suppress_tab_click_until.is_some_and(|t| Instant::now() < t) {
                    return;
                }
                if id != self.state.active_tab {
                    let vis = self.state.visible_tabs();
                    let old_i = vis.iter().position(|t| t.id == self.state.active_tab).unwrap_or(0);
                    let new_i = vis.iter().position(|t| t.id == id).unwrap_or(0);
                    self.state.page_trans_dir = if new_i >= old_i { 1.0 } else { -1.0 };
                    self.state.page_trans_t = 0.0;
                }
                if id == "notifications" {
                    for n in &mut self.state.notifications {
                        n.is_read = true;
                    }
                }
                self.state.active_tab = id;
                self.state.list_scroll = 0.0;
                self.state.focused_input = None;
            }
            HitAction::ToggleDnd => {
                self.state.config.do_not_disturb = !self.state.config.do_not_disturb;
                self.state.config.save();
            }
            HitAction::ToggleMicMute => {
                self.state.audio.mic_muted = !self.state.audio.mic_muted;
                if let Some(ref audio) = self.audio {
                    let _ = audio.cmd_tx.send(AudioCommand::ToggleMicMute);
                }
            }
            HitAction::TogglePin => self.state.pinned_open = !self.state.pinned_open,
            HitAction::OpenSettingsWindow => self.open_or_focus_settings(SettingsSection::Colors),
            HitAction::OpenSettingsSection(idx) => self.open_or_focus_settings(SettingsSection::from_index(idx)),
            HitAction::MediaPrev => {
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::Prev); }
            }
            HitAction::MediaPlayPause => {
                self.state.media.is_playing = !self.state.media.is_playing;
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::PlayPause); }
            }
            HitAction::MediaNext => {
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::Next); }
            }
            HitAction::MediaCycleSource => {
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::CycleSource); }
            }
            HitAction::MediaSeekDelta(delta) => {
                let dur = self.state.media.duration_secs.max(1.0);
                let next = (self.state.media.position_secs + delta).clamp(0.0, dur);
                self.state.media.position_secs = next;
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::SeekSecs(next)); }
            }
            HitAction::MediaSeekTo(sec) => {
                let dur = self.state.media.duration_secs.max(1.0);
                let target = sec.clamp(0.0, dur);
                self.state.media.position_secs = target;
                if let Some(ref s) = self.smtc { let _ = s.cmd_tx.send(MediaCommand::SeekSecs(target)); }
            }
            HitAction::ToggleMusicLyrics => {
                self.state.music_karaoke_stage = false;
                self.state.music_lyrics_open = !self.state.music_lyrics_open;
            }
            HitAction::ToggleKaraokeStage => {
                self.state.music_karaoke_stage = !self.state.music_karaoke_stage;
                if self.state.music_karaoke_stage {
                    self.state.music_lyrics_open = true;
                }
            }
            HitAction::LyricOffsetDelta(d) => {
                self.state.lyric_offset_secs = (self.state.lyric_offset_secs + d).clamp(-5.0, 5.0);
            }
            HitAction::LyricOffsetReset => {
                self.state.lyric_offset_secs = 0.0;
            }
            HitAction::ToggleMasterMute => {
                self.state.audio.master_muted = !self.state.audio.master_muted;
                if let Some(ref a) = self.audio { let _ = a.cmd_tx.send(AudioCommand::ToggleMasterMute); }
            }
            HitAction::ToggleAppMute(id) => {
                if let Some(s) = self.state.audio.sessions.iter_mut().find(|x| x.id == id) { s.muted = !s.muted; }
                if let Some(ref a) = self.audio { let _ = a.cmd_tx.send(AudioCommand::ToggleAppMute(id)); }
            }
            HitAction::ToggleNotchStyle(floating) => {
                self.state.config.notch_style = if floating { NotchStyle::Floating } else { NotchStyle::Classic };
                if !floating && self.state.config.notch_anchor == NotchAnchor::Free {
                    self.state.config.notch_anchor = NotchAnchor::Center;
                    self.last_anchor = NotchAnchor::Center;
                    position_notch_window(self.hwnd, CANVAS_W, CANVAS_H, self.dpi_scale, NotchAnchor::Center);
                }
                self.state.config.save();
            }
            HitAction::ToggleGlassSurface => {
                let next = if self.state.config.notch_surface == NotchSurface::Frosted {
                    NotchSurface::Classic
                } else {
                    NotchSurface::Frosted
                };
                self.state.config.set_surface(next);
                self.state.config.save();
            }
            HitAction::ToggleStealthShield => {
                self.state.config.stealth_shield = !self.state.config.stealth_shield;
                set_stealth_shield(self.hwnd, self.state.config.stealth_shield);
                self.state.config.save();
            }
            HitAction::ToggleKeepAwake => {
                self.state.config.keep_awake = !self.state.config.keep_awake;
                if let Some(ref st) = self.stats {
                    let _ = st.cmd_tx.send(StatsCommand::SetKeepAwake(self.state.config.keep_awake));
                }
                self.state.config.save();
            }
            HitAction::ToggleAutoPeek => {
                self.state.config.auto_peek_on_other_app = !self.state.config.auto_peek_on_other_app;
                self.state.config.save();
            }
            HitAction::ToggleEcoMode => {
                self.state.config.eco_laptop_mode = !self.state.config.eco_laptop_mode;
                self.state.config.save();
            }
            HitAction::SelectColorPreset(id) => {
                self.state.config.sync_color_from_preset(&id);
                self.state.config.save();
            }
            HitAction::SelectMascotSilhouette(idx) => {
                self.state.config.mascot_style = match idx {
                    1 => MascotSilhouette::Cyber,
                    2 => MascotSilhouette::Chibi,
                    3 => MascotSilhouette::Minimal,
                    4 => MascotSilhouette::Pixel,
                    _ => MascotSilhouette::Classic,
                };
                self.state.config.save();
            }
            HitAction::SelectMascotEye(idx) => {
                self.state.config.mascot_eye_style = match idx {
                    1 => MascotEyeStyle::CatSlit,
                    2 => MascotEyeStyle::Happy,
                    3 => MascotEyeStyle::Star,
                    4 => MascotEyeStyle::Pixel,
                    _ => MascotEyeStyle::Round,
                };
                self.state.config.save();
            }
            HitAction::SelectMascotAccessory(idx) => {
                self.state.config.mascot_accessory = match idx {
                    1 => MascotAccessory::Headphones,
                    2 => MascotAccessory::Crown,
                    3 => MascotAccessory::Glasses,
                    4 => MascotAccessory::Halo,
                    5 => MascotAccessory::Bow,
                    _ => MascotAccessory::None,
                };
                self.state.config.save();
            }
            HitAction::OpenExternalUrl(url) => open_external_url(&url),
            HitAction::ResetSize => {
                self.state.config.notch_width_offset = 0;
                self.state.config.notch_height_offset = 0;
                self.state.config.save();
            }
            HitAction::FocusInput(field) => {
                self.state.focused_input = Some(field);
                self.state.caret_blink_t = 0.0;
                focus_notch_for_typing(self.hwnd);
            }
            HitAction::AiToggleModelPicker => {
                self.state.ai_model_picker_open = !self.state.ai_model_picker_open;
            }
            HitAction::AiSelectModel(id) => {
                self.state.config.ai_model_id = id;
                self.state.config.save();
                self.state.ai_model_picker_open = false;
            }
            HitAction::AiQuickPrompt(text) => {
                self.state.input_buffers.insert(InputFieldId::AiChat, text);
                self.state.focused_input = Some(InputFieldId::AiChat);
                focus_notch_for_typing(self.hwnd);
            }
            HitAction::AiToggleHistory => self.state.ai_history_open = !self.state.ai_history_open,
            HitAction::AiNewThread => {
                // Avoid spamming duplicate empty "Trò chuyện mới" threads
                let active_empty = self
                    .state
                    .active_chat_thread()
                    .is_some_and(|t| t.messages.is_empty());
                if !active_empty {
                    let id = format!("th_{}", chrono::Local::now().timestamp_millis());
                    self.state.chat_threads.insert(0, ChatThread {
                        id: id.clone(),
                        title: "Trò chuyện mới".into(),
                        model: self.state.config.ai_model_id.clone(),
                        messages: Vec::new(),
                    });
                    self.state.active_thread_id = id;
                    save_chat_threads(&self.state.chat_threads);
                }
                self.state.ai_error = None;
                self.state.ai_model_picker_open = false;
                self.state.focused_input = Some(InputFieldId::AiChat);
            }
            HitAction::AiSelectThread(id) => {
                self.state.active_thread_id = id;
                self.state.ai_error = None;
                self.state.list_scroll = 0.0;
            }
            HitAction::AiDeleteThread(id) => {
                self.state.chat_threads.retain(|t| t.id != id);
                if self.state.chat_threads.is_empty() {
                    let nid = format!("th_{}", chrono::Local::now().timestamp_millis());
                    self.state.chat_threads.push(ChatThread {
                        id: nid.clone(),
                        title: "Trò chuyện mới".into(),
                        model: self.state.config.ai_model_id.clone(),
                        messages: Vec::new(),
                    });
                    self.state.active_thread_id = nid;
                } else if self.state.active_thread_id == id {
                    self.state.active_thread_id = self.state.chat_threads[0].id.clone();
                }
                self.state.ai_error = None;
                self.state.list_scroll = 0.0;
                save_chat_threads(&self.state.chat_threads);
            }
            HitAction::AiClearThreads => {
                let nid = format!("th_{}", chrono::Local::now().timestamp_millis());
                self.state.chat_threads = vec![ChatThread {
                    id: nid.clone(),
                    title: "Trò chuyện mới".into(),
                    model: self.state.config.ai_model_id.clone(),
                    messages: Vec::new(),
                }];
                self.state.active_thread_id = nid;
                self.state.ai_error = None;
                self.state.list_scroll = 0.0;
                save_chat_threads(&self.state.chat_threads);
            }
            HitAction::AiSend => {
                self.state.ai_model_picker_open = false;
                self.submit_ai_message();
            }
            HitAction::NotifTogglePrivacy => {
                self.state.config.notification_privacy_mode = !self.state.config.notification_privacy_mode;
                self.state.config.save();
            }
            HitAction::NotifToggleSound => {
                self.state.config.notification_sound_enabled = !self.state.config.notification_sound_enabled;
                self.state.config.save();
            }
            HitAction::NotifRefresh => {
                if let Some(ref n) = self.notifs { let _ = n.cmd_tx.send(NotifCommand::Refresh); }
                self.state.push_hud(HudKind::Toast, "Đã làm mới thông báo", 1.0, false);
            }
            HitAction::NotifClearAll => {
                self.state.notifications.clear();
                self.state.active_notif_banner = None;
            }
            HitAction::NotifDismiss(id) => {
                self.state.notifications.retain(|n| n.id != id);
            }
            HitAction::NotifOpenFromBanner => {
                self.state.active_notif_banner = None;
                self.state.expanded = true;
                self.state.active_tab = "notifications".into();
                for n in &mut self.state.notifications { n.is_read = true; }
            }
            HitAction::CalPrevMonth => {
                if self.state.cal_month == 1 { self.state.cal_month = 12; self.state.cal_year -= 1; }
                else { self.state.cal_month -= 1; }
            }
            HitAction::CalNextMonth => {
                if self.state.cal_month == 12 { self.state.cal_month = 1; self.state.cal_year += 1; }
                else { self.state.cal_month += 1; }
            }
            HitAction::CalJumpToday => {
                use chrono::Datelike;
                let now = chrono::Local::now();
                self.state.cal_year = now.year();
                self.state.cal_month = now.month();
                self.state.selected_date_iso = now.format("%Y-%m-%d").to_string();
            }
            HitAction::CalSelectDate(iso) => self.state.selected_date_iso = iso,
            HitAction::TaskAdd => {
                let title = self.state.input_buffers.remove(&InputFieldId::TaskNew).unwrap_or_default();
                if !title.trim().is_empty() {
                    let raw_time = self.state.input_buffers.remove(&InputFieldId::TaskTime).unwrap_or_default();
                    let due_time = crate::services::tasks::parse_hhmmss(&raw_time)
                        .map(|(h, m, s)| crate::services::tasks::format_hhmmss(h, m, s));
                    self.state.prod.tasks.insert(0, TaskItem {
                        id: format!("t_{}", chrono::Local::now().timestamp_millis()),
                        date_iso: self.state.selected_date_iso.clone(),
                        title: title.trim().to_string(),
                        done: false,
                        due_time,
                        reminded: false,
                    });
                    self.state.task_time_picker_open = false;
                    self.state.prod.save();
                }
            }
            HitAction::TaskToggle(id) => {
                if let Some(t) = self.state.prod.tasks.iter_mut().find(|x| x.id == id) {
                    t.done = !t.done;
                    if t.done {
                        t.reminded = true;
                        if self.state.active_task_alarm.as_ref().is_some_and(|a| a.id == id) {
                            self.state.active_task_alarm = None;
                        }
                    }
                    self.state.prod.save();
                }
            }
            HitAction::TaskDelete(id) => {
                self.state.prod.tasks.retain(|x| x.id != id);
                if self.state.active_task_alarm.as_ref().is_some_and(|a| a.id == id) {
                    self.state.active_task_alarm = None;
                }
                self.state.prod.save();
            }
            HitAction::TaskTimeTogglePicker => {
                self.state.task_time_picker_open = !self.state.task_time_picker_open;
                self.state.task_time_active_part = None;
                self.state.task_time_digit_buf.clear();
                if self.state.task_time_picker_open {
                    if self.state.focused_input.as_ref() == Some(&InputFieldId::TaskTime) {
                        self.state.focused_input = None;
                    }
                    // Initialize from current local time when opening with unset `--:--:--`
                    if self.state.input_text(&InputFieldId::TaskTime).trim().is_empty() {
                        let n = chrono::Local::now();
                        let def = crate::services::tasks::format_hhmmss(
                            chrono::Timelike::hour(&n),
                            chrono::Timelike::minute(&n),
                            0,
                        );
                        self.state.input_buffers.insert(InputFieldId::TaskTime, def);
                    }
                } else if self.state.focused_input.as_ref() == Some(&InputFieldId::TaskTime) {
                    self.state.focused_input = None;
                }
            }
            HitAction::TaskTimeFocusPart(part) => {
                self.state.focused_input = None;
                self.state.task_time_active_part = Some(part.min(2));
                self.state.task_time_digit_buf.clear();
                focus_notch_for_typing(self.hwnd);
            }
            HitAction::TaskAlarmCycleSound => {
                let has_custom = !self.state.config.custom_alarm_path.trim().is_empty()
                    && std::path::Path::new(&self.state.config.custom_alarm_path).is_file();
                let max_kinds = if has_custom { 5 } else { 4 };
                self.state.config.alarm_sound_kind = (self.state.config.alarm_sound_kind + 1) % max_kinds;
                self.state.config.save();
                play_alarm_sound(self.state.config.alarm_sound_kind, &self.state.config.custom_alarm_path);
                let lbl = crate::services::sound::alarm_kind_label(self.state.config.alarm_sound_kind);
                self.state.push_hud(HudKind::Toast, format!("Chuông báo: {lbl}"), 1.0, false);
            }
            HitAction::TaskAlarmPickCustomSound => {
                focus_notch_for_typing(self.hwnd);
                let picked = pick_audio_file_dialog(self.hwnd);
                restore_notch_noactivate(self.hwnd);
                self.state.expanded = true;
                self.state.leave_deadline = None;
                if let Some(p) = picked {
                    self.state.config.custom_alarm_path = p.clone();
                    self.state.config.alarm_sound_kind = 4;
                    self.state.config.save();
                    play_alarm_sound(4, &p);
                    let fname = std::path::Path::new(&p)
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("Âm thanh tùy chọn");
                    self.state.push_hud(HudKind::Toast, format!("Đã cài chuông: {fname}"), 1.0, false);
                }
            }
            HitAction::TaskTimeStep(part, delta) => {
                let raw = self.state.input_text(&InputFieldId::TaskTime).to_string();
                let (h24, m, s) = crate::services::tasks::parse_hhmmss(&raw).unwrap_or_else(|| {
                    let n = chrono::Local::now();
                    (
                        chrono::Timelike::hour(&n),
                        chrono::Timelike::minute(&n),
                        0,
                    )
                });
                let (mut h12, is_pm) = crate::services::tasks::to_12h(h24);
                let mut nm = m;
                let mut ns = s;
                match part {
                    0 => {
                        let next_idx = ((h12 as i32 - 1) + delta).rem_euclid(12);
                        h12 = (next_idx + 1) as u32;
                    }
                    1 => {
                        nm = (m as i32 + delta).rem_euclid(60) as u32;
                    }
                    _ => {
                        ns = (s as i32 + delta).rem_euclid(60) as u32;
                    }
                }
                let nh24 = crate::services::tasks::from_12h(h12, is_pm);
                self.state.input_buffers.insert(
                    InputFieldId::TaskTime,
                    crate::services::tasks::format_hhmmss(nh24, nm, ns),
                );
            }
            HitAction::TaskTimeSetAmPm(want_pm) => {
                let raw = self.state.input_text(&InputFieldId::TaskTime).to_string();
                let (h24, m, s) = crate::services::tasks::parse_hhmmss(&raw).unwrap_or_else(|| {
                    let n = chrono::Local::now();
                    (
                        chrono::Timelike::hour(&n),
                        chrono::Timelike::minute(&n),
                        0,
                    )
                });
                let (h12, _) = crate::services::tasks::to_12h(h24);
                let nh24 = crate::services::tasks::from_12h(h12, want_pm);
                self.state.input_buffers.insert(
                    InputFieldId::TaskTime,
                    crate::services::tasks::format_hhmmss(nh24, m, s),
                );
            }
            HitAction::TaskTimeAdjust(_) | HitAction::TaskTimePreset(_, _) => {}
            HitAction::TaskTimeClear => {
                self.state.input_buffers.remove(&InputFieldId::TaskTime);
                self.state.task_time_picker_open = false;
                self.state.task_time_active_part = None;
                self.state.task_time_digit_buf.clear();
                if self.state.focused_input.as_ref() == Some(&InputFieldId::TaskTime) {
                    self.state.focused_input = None;
                }
            }
            HitAction::TaskAlarmDone(id) => {
                if let Some(t) = self.state.prod.tasks.iter_mut().find(|x| x.id == id) {
                    t.done = true;
                    t.reminded = true;
                    self.state.prod.save();
                }
                self.state.active_task_alarm = None;
            }
            HitAction::TaskAlarmSnooze(id) => {
                let n = chrono::Local::now();
                let (hh, mm, ss) = crate::services::tasks::shift_hhmmss(
                    chrono::Timelike::hour(&n),
                    chrono::Timelike::minute(&n),
                    chrono::Timelike::second(&n),
                    300,
                );
                let next_s = crate::services::tasks::format_hhmmss(hh, mm, ss);
                if let Some(t) = self.state.prod.tasks.iter_mut().find(|x| x.id == id) {
                    t.due_time = Some(next_s.clone());
                    t.reminded = false;
                    self.state.prod.save();
                }
                self.state.active_task_alarm = None;
                self.state.push_hud(HudKind::Toast, format!("Nhắc lại lúc {next_s}"), 1.0, false);
            }
            HitAction::TaskAlarmDismiss(id) => {
                if let Some(t) = self.state.prod.tasks.iter_mut().find(|x| x.id == id) {
                    t.reminded = true;
                    self.state.prod.save();
                }
                self.state.active_task_alarm = None;
            }
            HitAction::TaskAlarmDelete(id) => {
                self.state.prod.tasks.retain(|x| x.id != id);
                self.state.prod.save();
                self.state.active_task_alarm = None;
            }
            HitAction::PomoSetMode(m) => {
                self.state.pomo_mode = m;
                self.state.pomo_running = false;
                self.state.pomo_remaining_secs = match m { 1 => 5 * 60, 2 => 15 * 60, _ => 25 * 60 };
            }
            HitAction::PomoToggle => {
                self.state.pomo_running = !self.state.pomo_running;
                self.state.pomo_last_tick = Instant::now();
            }
            HitAction::PomoReset => {
                self.state.pomo_running = false;
                self.state.pomo_remaining_secs = match self.state.pomo_mode { 1 => 5 * 60, 2 => 15 * 60, _ => 25 * 60 };
            }
            HitAction::WaterDelta(delta) => {
                let next = (self.state.prod.water_cups as i16 + delta as i16).clamp(0, 16) as u8;
                self.state.prod.water_cups = next;
                self.state.prod.save();
            }
            HitAction::QuickTimerStart(secs) => {
                self.state.quick_timer_remaining_secs = secs;
                self.state.quick_timer_running = true;
                self.state.quick_timer_last_tick = Instant::now();
            }
            HitAction::QuickTimerCancel => {
                self.state.quick_timer_running = false;
                self.state.quick_timer_remaining_secs = 0;
            }
            HitAction::SetAmbientSound(idx) => {
                let kind = AmbientSoundKind::from_u8(idx);
                self.state.ambient_sound = kind;
                set_ambient_sound(kind, &self.state.config.custom_ambient_path);
            }
            HitAction::ToggleNightLight => {
                self.state.config.night_light_warm = !self.state.config.night_light_warm;
                set_night_light_warm(self.state.config.night_light_warm);
                self.state.config.save();
            }
            HitAction::OpenMsSettings(uri) => open_external_url(&uri),
            HitAction::LockWorkstation => lock_workstation(),
            HitAction::LaunchCommand(cmd) => launch_app_command(&cmd),
            HitAction::ShelfSubTab(t) => { self.state.shelf_sub_tab = t; self.state.list_scroll = 0.0; }
            HitAction::ShelfClearAll => {
                if self.state.shelf_sub_tab == 0 {
                    self.state.shelf_files.clear();
                } else {
                    self.state.clipboard_items.retain(|c| c.pinned);
                }
            }
            HitAction::ShelfOpenFile(p) => open_external_url(&p),
            HitAction::ShelfRevealFile(p) => open_folder_select(&p),
            HitAction::ShelfShareFileQr(p) => {
                if self.state.lan_share.start_for_file(&p).is_ok() {
                    self.state.active_tab = "studio".into();
                    self.state.studio_sub_tab = 2;
                }
            }
            HitAction::ShelfDeleteFile(id) => self.state.shelf_files.retain(|x| x.id != id),
            HitAction::ClipCopy(txt) => {
                self.state.clipboard_guard.ignore_next_text = Some(txt.clone());
                write_clipboard_text(self.hwnd, &txt);
                self.state.push_hud(HudKind::Toast, "Đã chép vào Clipboard", 1.0, false);
            }
            HitAction::ClipTogglePin(id) => {
                if let Some(c) = self.state.clipboard_items.iter_mut().find(|x| x.id == id) { c.pinned = !c.pinned; }
            }
            HitAction::ClipDelete(id) => self.state.clipboard_items.retain(|x| x.id != id),
            HitAction::OpenStudioSubTab(t) => {
                self.state.active_tab = "studio".into();
                self.state.studio_sub_tab = t;
            }
            HitAction::StudioSubTab(t) => self.state.studio_sub_tab = t,
            HitAction::StudioSnipEdit => self.launch_snip_studio(false),
            HitAction::CaptureScreenshot => {
                self.state.expanded = false;
                if let Some(ref c) = self.capture_svc {
                    let _ = c.cmd_tx.send(CaptureCommand::ScreenshotFull { include_cursor: self.state.config.capture_cursor });
                }
            }
            HitAction::CaptureToggleRecord => {
                if self.state.is_recording {
                    if let Some(ref c) = self.capture_svc { c.stop_recording_now(); }
                } else {
                    self.state.expanded = false;
                    if let Some(ref c) = self.capture_svc {
                        let _ = c.cmd_tx.send(CaptureCommand::StartRecording {
                            include_cursor: self.state.config.capture_cursor,
                            fps: self.state.config.capture_fps,
                        });
                    }
                }
            }
            HitAction::CaptureToggleCursor => {
                self.state.config.capture_cursor = !self.state.config.capture_cursor;
                self.state.config.save();
            }
            HitAction::CaptureToggleHideNotch => {
                self.state.config.capture_hide_notch = !self.state.config.capture_hide_notch;
                self.state.config.save();
            }
            HitAction::CaptureOpenFolder(p) => {
                self.state.capture_toast = None;
                open_folder_select(&p);
            }
            HitAction::CaptureOpenPicturesDir => open_folder(&pictures_dir()),
            HitAction::CaptureOpenVideosDir => open_folder(&videos_dir()),
            HitAction::PrompterToggle => self.state.prompter_playing = !self.state.prompter_playing,
            HitAction::PrompterReset => { self.state.prompter_scroll = 0.0; self.state.prompter_playing = false; }
            HitAction::PrompterSpeedDelta(d) => self.state.prompter_speed = (self.state.prompter_speed + d).clamp(8.0, 96.0),
            HitAction::LanPickAndShareFile => {
                focus_notch_for_typing(self.hwnd);
                let picked = pick_any_file_dialog(self.hwnd);
                restore_notch_noactivate(self.hwnd);
                self.state.expanded = true;
                self.state.leave_deadline = None;
                self.state.active_tab = "studio".into();
                self.state.studio_sub_tab = 2;
                if let Some(path) = picked {
                    self.state.shelf_files.insert(0, make_shelf_item(path.clone()));
                    match self.state.lan_share.start_for_file(&path) {
                        Ok(_) => {
                            self.state.push_hud(
                                HudKind::Toast,
                                "Đã tạo mã QR chia sẻ Wi-Fi",
                                1.0,
                                false,
                            );
                        }
                        Err(e) => {
                            self.state.push_hud(HudKind::Toast, e, 0.0, true);
                        }
                    }
                }
            }
            HitAction::LanStopShare => self.state.lan_share.stop(),
            HitAction::VaultSubTab(t) => { self.state.vault_sub_tab = t; self.state.focused_input = None; }
            HitAction::OtpToggleAddForm => {
                self.state.otp_add_open = !self.state.otp_add_open;
            }
            HitAction::OtpCopy(code) => {
                self.state.clipboard_guard.ignore_next_text = Some(code.clone());
                self.state.clipboard_guard.auto_wipe_at = Some((Instant::now() + Duration::from_secs(30), code.clone()));
                write_clipboard_text(self.hwnd, &code);
                self.state.push_hud(HudKind::Toast, "Đã chép OTP (tự xóa sau 30s)", 1.0, false);
            }
            HitAction::OtpAdd => {
                let issuer = self.state.input_buffers.remove(&InputFieldId::OtpIssuer).unwrap_or_default();
                let secret = self.state.input_buffers.remove(&InputFieldId::OtpSecret).unwrap_or_default();
                if issuer.trim().is_empty() || services::secrets::decode_base32(&secret).is_none() {
                    self.state.push_hud(HudKind::Toast, "Cần nhập Tên và mã Base32 hợp lệ", 0.0, true);
                } else {
                    self.state.secrets.otp_entries.push(OtpEntry {
                        id: format!("otp_{}", chrono::Local::now().timestamp_millis()),
                        issuer: issuer.trim().into(),
                        account: String::new(),
                        secret_base32: secret.trim().to_uppercase(),
                        digits: 6,
                        period: 30,
                    });
                    self.state.secrets.save();
                    self.state.otp_add_open = false;
                    self.state.push_hud(HudKind::Toast, "Đã lưu mã 2FA (DPAPI)", 1.0, false);
                }
            }
            HitAction::OtpDelete(id) => {
                self.state.secrets.otp_entries.retain(|e| e.id != id);
                self.state.secrets.save();
            }
            HitAction::LinkInspectRun => {
                let url = self.state.input_text(&InputFieldId::LinkInspect).to_string();
                if !url.trim().is_empty() {
                    let tx = self.async_tx.clone();
                    let hwnd_raw = self.hwnd.0 as isize;
                    thread::spawn(move || {
                        let r = inspect_link_redirects(&url);
                        let _ = tx.send(AsyncTaskResult::LinkInspect(r));
                        unsafe { let _ = PostMessageW(HWND(hwnd_raw as *mut _), WM_APP_SERVICE_UPDATE, None, None); }
                    });
                }
            }
            HitAction::TtlAdd(secs) => {
                let txt = self.state.input_buffers.remove(&InputFieldId::TtlNote).unwrap_or_default();
                if !txt.trim().is_empty() {
                    let now_u = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
                    self.state.prod.ttl_items.insert(0, TtlScratchItem {
                        id: format!("ttl_{now_u}"),
                        text: txt.trim().into(),
                        expires_unix: now_u + secs,
                        label: if secs <= 7200 { "2h".into() } else { "24h".into() },
                    });
                    self.state.prod.save();
                }
            }
            HitAction::TtlDelete(id) => {
                self.state.prod.ttl_items.retain(|x| x.id != id);
                self.state.prod.save();
            }
            HitAction::AgentsRefresh => {
                if let Some(ref a) = self.agents_svc { let _ = a.cmd_tx.send(AgentCommand::Refresh); }
                self.state.push_hud(
                    HudKind::Toast,
                    format!("Đang quét AI Agent ({} đang chạy)", self.state.live_agents.len()),
                    1.0,
                    false,
                );
            }
            HitAction::AgentFocusWindow(pid) => focus_process_window(pid),
            HitAction::UtilRunOcr => self.launch_snip_studio(true),
            HitAction::UtilShowOcrBar(show) => {
                self.state.util_show_ocr_bar = show;
            }
            HitAction::UtilCopyText(txt) => {
                self.state.clipboard_guard.ignore_next_text = Some(txt.clone());
                write_clipboard_text(self.hwnd, &txt);
                self.state.push_hud(HudKind::Toast, "Đã sao chép", 1.0, false);
            }
            HitAction::UtilToggleEyedropper => {
                if !self.state.eyedropper_active {
                    self.state.eyedropper_active = true;
                    // Temporarily hide Notch so the user can sample even pixels behind it!
                    unsafe {
                        let _ = ShowWindow(self.hwnd, SW_HIDE);
                    }
                    let tx = self.async_tx.clone();
                    let hwnd_raw = self.hwnd.0 as isize;
                    let lang = self.state.config.language;
                    thread::spawn(move || {
                        thread::sleep(Duration::from_millis(55));
                        let picked = run_eyedropper_overlay(lang);
                        let _ = tx.send(AsyncTaskResult::ColorPicked(picked));
                        unsafe {
                            let _ = PostMessageW(
                                HWND(hwnd_raw as *mut _),
                                WM_APP_SERVICE_UPDATE,
                                None,
                                None,
                            );
                        }
                    });
                }
            }
            HitAction::UtilSelectSavedColor(hex) => {
                self.state.util_show_ocr_bar = false;
                if let Some(sc) = self
                    .state
                    .prod
                    .saved_colors
                    .iter()
                    .find(|c| c.hex.eq_ignore_ascii_case(&hex))
                    .cloned()
                {
                    self.state.picked_color = Some(PickedColor {
                        hex: sc.hex.clone(),
                        r: sc.r,
                        g: sc.g,
                        b: sc.b,
                    });
                    self.state.clipboard_guard.ignore_next_text = Some(sc.hex.clone());
                    write_clipboard_text(self.hwnd, &sc.hex);
                    self.state.push_hud(
                        HudKind::Toast,
                        &format!("Đã chép {}", sc.hex),
                        1.0,
                        false,
                    );
                }
            }
            HitAction::UtilDeleteSavedColor(hex) => {
                self.state.prod.remove_saved_color(&hex);
                if self
                    .state
                    .picked_color
                    .as_ref()
                    .map(|c| c.hex.eq_ignore_ascii_case(&hex))
                    .unwrap_or(false)
                {
                    self.state.picked_color = self.state.prod.saved_colors.first().map(|c| PickedColor {
                        hex: c.hex.clone(),
                        r: c.r,
                        g: c.g,
                        b: c.b,
                    });
                }
            }
            HitAction::NavStrip | HitAction::NavScrollbar { .. } | HitAction::Slider { .. } | HitAction::Resize(_) | HitAction::HeaderDrag => {}
        }
        self.request_render();
    }

    fn on_char(&mut self, ch: char) {
        // Direct 2-digit typing inside H / M / S spinner boxes!
        if let Some(part) = self.state.task_time_active_part {
            if ch == '\x08' {
                self.state.task_time_digit_buf.pop();
                self.request_render();
                return;
            }
            if ch == '\r' || ch == '\n' {
                self.state.task_time_active_part = None;
                self.state.task_time_digit_buf.clear();
                restore_notch_noactivate(self.hwnd);
                self.request_render();
                return;
            }
            if ch == '\t' || ch == ':' {
                self.state.task_time_active_part = Some((part + 1) % 3);
                self.state.task_time_digit_buf.clear();
                self.request_render();
                return;
            }
            if ch == 'a' || ch == 'A' || ch == 'p' || ch == 'P' {
                let want_pm = ch == 'p' || ch == 'P';
                self.execute_action(HitAction::TaskTimeSetAmPm(want_pm));
                self.state.task_time_digit_buf.clear();
                self.request_render();
                return;
            }
            if ch.is_ascii_digit() {
                if self.state.task_time_digit_buf.len() >= 2 {
                    self.state.task_time_digit_buf.clear();
                }
                self.state.task_time_digit_buf.push(ch);
                let len = self.state.task_time_digit_buf.len();
                // While typing a leading '0' on hour, wait for the 2nd digit before clamping 1..=12
                if !(part == 0 && len == 1 && ch == '0') {
                    if let Ok(num) = self.state.task_time_digit_buf.parse::<u32>() {
                        let raw = self.state.input_text(&InputFieldId::TaskTime).to_string();
                        let (h24, m, s) = crate::services::tasks::parse_hhmmss(&raw).unwrap_or_else(|| {
                            let n = chrono::Local::now();
                            (chrono::Timelike::hour(&n), chrono::Timelike::minute(&n), 0)
                        });
                        let (mut h12, is_pm) = crate::services::tasks::to_12h(h24);
                        let mut nm = m;
                        let mut ns = s;
                        match part {
                            0 => h12 = num.clamp(1, 12),
                            1 => nm = num.min(59),
                            _ => ns = num.min(59),
                        }
                        let nh24 = crate::services::tasks::from_12h(h12, is_pm);
                        self.state.input_buffers.insert(
                            InputFieldId::TaskTime,
                            crate::services::tasks::format_hhmmss(nh24, nm, ns),
                        );
                    }
                }
                // Auto-advance HH -> MM -> SS once 2 digits entered!
                if len >= 2 {
                    self.state.task_time_digit_buf.clear();
                    if part < 2 {
                        self.state.task_time_active_part = Some(part + 1);
                    } else {
                        self.state.task_time_active_part = None;
                        restore_notch_noactivate(self.hwnd);
                    }
                }
                self.request_render();
            }
            return;
        }
        let Some(field) = self.state.focused_input.clone() else { return };
        if ch == '\x08' {
            if let Some(buf) = self.state.input_buffers.get_mut(&field) {
                buf.pop();
            }
            if field == InputFieldId::QuickNotes {
                self.state.prod.quick_notes = self.state.input_text(&field).to_string();
                self.state.prod.save();
            }
            self.request_render();
            return;
        }
        if ch == '\r' || ch == '\n' {
            match field {
                InputFieldId::AiChat => self.submit_ai_message(),
                InputFieldId::TaskNew => self.execute_action(HitAction::TaskAdd),
                InputFieldId::LinkInspect => self.execute_action(HitAction::LinkInspectRun),
                InputFieldId::OtpSecret => self.execute_action(HitAction::OtpAdd),
                InputFieldId::TtlNote => self.execute_action(HitAction::TtlAdd(2 * 3600)),
                InputFieldId::QuickNotes => {
                    self.state.input_buffers.entry(field.clone()).or_default().push('\n');
                    self.state.prod.quick_notes = self.state.input_text(&field).to_string();
                    self.state.prod.save();
                    self.request_render();
                }
                _ => {}
            }
            return;
        }
        if !ch.is_control() {
            self.state.input_buffers.entry(field.clone()).or_default().push(ch);
            if field == InputFieldId::QuickNotes {
                self.state.prod.quick_notes = self.state.input_text(&field).to_string();
                self.state.prod.save();
            }
            self.request_render();
        }
    }

    fn on_keydown(&mut self, vk: u16) {
        if vk == VK_ESCAPE.0 {
            self.state.focused_input = None;
            self.state.task_time_active_part = None;
            self.state.task_time_digit_buf.clear();
            restore_notch_noactivate(self.hwnd);
            self.state.eyedropper_active = false;
            self.request_render();
            return;
        }
        if let Some(part) = self.state.task_time_active_part {
            match vk {
                0x25 => { // VK_LEFT
                    self.state.task_time_active_part = Some((part + 2) % 3);
                    self.state.task_time_digit_buf.clear();
                    self.request_render();
                    return;
                }
                0x27 => { // VK_RIGHT
                    self.state.task_time_active_part = Some((part + 1) % 3);
                    self.state.task_time_digit_buf.clear();
                    self.request_render();
                    return;
                }
                0x26 => { // VK_UP
                    self.state.task_time_digit_buf.clear();
                    self.execute_action(HitAction::TaskTimeStep(part, 1));
                    return;
                }
                0x28 => { // VK_DOWN
                    self.state.task_time_digit_buf.clear();
                    self.execute_action(HitAction::TaskTimeStep(part, -1));
                    return;
                }
                _ => {}
            }
        }
        let ctrl = unsafe { (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0 };
        if ctrl && vk == b'V' as u16 {
            if let Some(field) = self.state.focused_input.clone() {
                if let Some(txt) = read_clipboard_text(self.hwnd) {
                    let sanitized = if field == InputFieldId::QuickNotes {
                        txt.replace("\r\n", "\n").replace('\r', "\n")
                    } else {
                        txt.replace(['\r', '\n'], " ")
                    };
                    self.state.input_buffers.entry(field.clone()).or_default().push_str(&sanitized);
                    if field == InputFieldId::QuickNotes {
                        self.state.prod.quick_notes = self.state.input_text(&field).to_string();
                        self.state.prod.save();
                    }
                    self.request_render();
                }
            }
        } else if vk == VK_RETURN.0 && self.state.focused_input.is_some() {
            // Handled via WM_CHAR '\r'
        }
    }

    fn on_clipboard_update(&mut self) {
        let Some(txt) = read_clipboard_text(self.hwnd) else { return };
        let trimmed = txt.trim();
        if trimmed.is_empty() { return; }
        if self.state.clipboard_guard.ignore_next_text.as_deref() == Some(trimmed) {
            self.state.clipboard_guard.ignore_next_text = None;
            return;
        }
        // Never pollute clipboard history with 6-digit OTP codes
        if trimmed.len() == 6 && trimmed.chars().all(|c| c.is_ascii_digit()) {
            return;
        }
        if self.state.clipboard_items.first().is_some_and(|c| c.text == trimmed) {
            return;
        }
        let now_u = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        self.state.clipboard_items.insert(0, ClipboardEntry {
            id: format!("cl_{now_u}_{}", trimmed.len()),
            text: trimmed.chars().take(400).collect(),
            pinned: false,
            burn_after_paste: false,
            timestamp: now_u,
        });
        if self.state.clipboard_items.len() > 25 {
            if let Some(pos) = self.state.clipboard_items.iter().rposition(|c| !c.pinned) {
                self.state.clipboard_items.remove(pos);
            }
        }
        self.request_render();
    }

    fn on_drop_files(&mut self, hdrop: HDROP) {
        unsafe {
            let count = DragQueryFileW(hdrop, 0xFFFF_FFFF, None);
            let mut added = 0usize;
            for i in 0..count {
                let len = DragQueryFileW(hdrop, i, None) as usize;
                if len > 0 {
                    let mut buf = vec![0u16; len + 1];
                    DragQueryFileW(hdrop, i, Some(&mut buf));
                    let path = String::from_utf16_lossy(&buf[..len]);
                    self.state.shelf_files.insert(0, make_shelf_item(path));
                    added += 1;
                }
            }
            DragFinish(hdrop);
            if added > 0 {
                self.state.expanded = true;
                self.state.active_tab = "shelf".into();
                self.state.shelf_sub_tab = 0;
                self.state.push_hud(HudKind::Toast, format!("Đã thêm {added} tệp vào Shelf"), 1.0, false);
                self.request_render();
            }
        }
    }

    fn on_lbutton_down(&mut self, lx: f32, ly: f32) {
        self.state.suppress_tab_click_until = None;
        self.state.nav_momentum_v = 0.0;

        let Some(hb) = self.layout.hit_test(lx, ly).cloned() else {
            self.state.focused_input = None;
            restore_notch_noactivate(self.hwnd);
            self.state.ai_model_picker_open = false;
            self.request_render();
            return;
        };
        if !matches!(hb.action, HitAction::FocusInput(_)) {
            self.state.focused_input = None;
            if !matches!(hb.action, HitAction::TaskTimeFocusPart(_)) {
                self.state.task_time_active_part = None;
                self.state.task_time_digit_buf.clear();
                restore_notch_noactivate(self.hwnd);
            }
        }
        if !matches!(hb.action, HitAction::AiToggleModelPicker | HitAction::AiSelectModel(_)) {
            self.state.ai_model_picker_open = false;
        }

        // Free-floating pill mode: allow dragging from either the compact pill OR the expanded header!
        // Quick click (without moving >= 4px) falls through to normal action on mouse up.
        if self.state.config.is_free_floating()
            && ((!self.state.expanded && matches!(hb.action, HitAction::ExpandNotch))
                || (self.state.expanded && matches!(hb.action, HitAction::HeaderDrag)))
        {
            if let Some((wx, wy, cx, cy)) = window_and_cursor_pos(self.hwnd) {
                self.state.active_window_drag = Some(WindowDrag {
                    start_cursor_x: cx,
                    start_cursor_y: cy,
                    start_win_x: wx,
                    start_win_y: wy,
                    active: false,
                });
                unsafe { SetCapture(self.hwnd); }
                self.request_render();
                return;
            }
        }

        let in_nav_strip = self.layout.nav_strip_rect.contains(lx, ly);
        match hb.action {
            HitAction::Resize(edge) => {
                self.state.active_resize = Some(ResizeDrag {
                    edge,
                    start_x: lx,
                    start_y: ly,
                    orig_w_offset: self.state.config.notch_width_offset,
                    orig_h_offset: self.state.config.notch_height_offset,
                });
                unsafe { SetCapture(self.hwnd); }
                self.request_render();
            }
            HitAction::NavScrollbar { track_left, track_w, thumb_left_pct, thumb_w_pct } => {
                let thumb_w = (track_w * (thumb_w_pct / 100.0)).max(24.0);
                let cur_left = track_w * (thumb_left_pct / 100.0);
                let click_x = lx - track_left;
                let travel = (track_w - thumb_w).max(1.0);
                let grab_offset_x = if click_x >= cur_left && click_x <= cur_left + thumb_w {
                    click_x - cur_left
                } else {
                    let g = thumb_w * 0.5;
                    let next_l = (click_x - g).clamp(0.0, travel);
                    self.state.nav_scroll_x = (next_l / travel) * self.state.nav_max_scroll;
                    g
                };
                self.state.nav_bar_drag = Some(BarDrag { grab_offset_x, thumb_w, track_left, track_w });
                unsafe { SetCapture(self.hwnd); }
                self.request_render();
            }
            HitAction::Slider { kind, track_left, track_w } => {
                let frac = ((lx - track_left) / track_w.max(1.0)).clamp(0.0, 1.0);
                self.apply_slider_value(&kind, frac);
                self.state.active_slider = Some(SliderDrag { kind, track_left, track_w });
                unsafe { SetCapture(self.hwnd); }
            }
            HitAction::NavStrip | HitAction::SelectTab(_) if in_nav_strip && self.state.nav_max_scroll > 2.0 => {
                self.state.nav_strip_drag = Some(StripDrag {
                    start_x: lx,
                    start_scroll: self.state.nav_scroll_x,
                    last_x: lx,
                    last_t: Instant::now(),
                    velocity: 0.0,
                    active: false,
                });
                unsafe { SetCapture(self.hwnd); }
                self.request_render();
            }
            other => self.execute_action(other),
        }
    }

    fn on_mouse_move(&mut self, lx: f32, ly: f32) {
        if let Some(mut drag) = self.state.active_window_drag {
            if let Some((_, _, cx, cy)) = window_and_cursor_pos(self.hwnd) {
                let dx = cx - drag.start_cursor_x;
                let dy = cy - drag.start_cursor_y;
                if !drag.active && (dx.abs() >= 4 || dy.abs() >= 4) {
                    drag.active = true;
                    // Auto-collapse immediately when dragging from the expanded header so the pill glides freely!
                    if self.state.expanded {
                        self.state.expanded = false;
                        self.state.focused_input = None;
                        self.state.ai_model_picker_open = false;
                        self.state.leave_deadline = None;
                    }
                }
                if drag.active {
                    let (nx, ny) = position_notch_window_free(
                        self.hwnd,
                        CANVAS_W,
                        CANVAS_H,
                        self.dpi_scale,
                        drag.start_win_x + dx,
                        drag.start_win_y + dy,
                    );
                    self.state.config.free_pos_x = nx;
                    self.state.config.free_pos_y = ny;
                    self.current_cursor = CursorKind::Grabbing;
                    self.dirty = true;
                }
                self.state.active_window_drag = Some(drag);
            }
            return;
        }
        if let Some(drag) = self.state.active_resize {
            let dx = lx - drag.start_x;
            let dy = ly - drag.start_y;
            let mut next_w = drag.orig_w_offset;
            let mut next_h = drag.orig_h_offset;
            match drag.edge {
                ResizeEdge::Right | ResizeEdge::BottomRight => {
                    next_w = (drag.orig_w_offset as f32 + dx * 2.0).round().clamp(-120.0, 160.0) as i32;
                }
                ResizeEdge::Left | ResizeEdge::BottomLeft => {
                    next_w = (drag.orig_w_offset as f32 - dx * 2.0).round().clamp(-120.0, 160.0) as i32;
                }
                ResizeEdge::Bottom => {}
            }
            if matches!(drag.edge, ResizeEdge::Bottom | ResizeEdge::BottomLeft | ResizeEdge::BottomRight) {
                next_h = (drag.orig_h_offset as f32 + dy).round().clamp(-45.0, 140.0) as i32;
            }
            self.state.config.notch_width_offset = next_w;
            self.state.config.notch_height_offset = next_h;
            self.request_render();
            return;
        }
        if let Some(bar) = self.state.nav_bar_drag {
            let travel = (bar.track_w - bar.thumb_w).max(1.0);
            let next_l = (lx - bar.track_left - bar.grab_offset_x).clamp(0.0, travel);
            self.state.nav_scroll_x = (next_l / travel) * self.state.nav_max_scroll;
            self.current_cursor = CursorKind::Grabbing;
            self.request_render();
            return;
        }
        if let Some(slider) = self.state.active_slider.clone() {
            let frac = ((lx - slider.track_left) / slider.track_w.max(1.0)).clamp(0.0, 1.0);
            self.apply_slider_value(&slider.kind, frac);
            return;
        }
        if let Some(mut strip) = self.state.nav_strip_drag {
            let dx = lx - strip.start_x;
            if !strip.active && dx.abs() >= 4.0 { strip.active = true; }
            if strip.active {
                let now = Instant::now();
                let dt_ms = now.duration_since(strip.last_t).as_secs_f32() * 1000.0;
                strip.velocity = (lx - strip.last_x) / dt_ms.max(1.0);
                strip.last_x = lx;
                strip.last_t = now;
                self.state.nav_scroll_x = (strip.start_scroll - dx).clamp(0.0, self.state.nav_max_scroll);
                self.current_cursor = CursorKind::Grabbing;
                self.request_render();
            }
            self.state.nav_strip_drag = Some(strip);
            return;
        }

        if let Some(hb) = self.layout.hit_test(lx, ly) {
            let new_key = Some(hb.action.hover_key());
            let new_edge = match hb.action { HitAction::Resize(e) => Some(e), _ => None };
            self.current_cursor = hb.cursor;
            if self.state.hovered_action != new_key || self.state.hovered_edge != new_edge {
                self.state.hovered_action = new_key;
                self.state.hovered_edge = new_edge;
                self.request_render();
            }
        } else {
            self.current_cursor = CursorKind::Arrow;
            if self.state.hovered_action.is_some() || self.state.hovered_edge.is_some() {
                self.state.hovered_action = None;
                self.state.hovered_edge = None;
                self.request_render();
            }
        }
    }

    fn on_lbutton_up(&mut self, lx: f32, ly: f32) {
        if let Some(drag) = self.state.active_window_drag.take() {
            unsafe { let _ = ReleaseCapture(); }
            if drag.active {
                self.state.config.save();
            } else if let Some(hb) = self.layout.hit_test(lx, ly).cloned() {
                self.execute_action(hb.action);
            }
            self.current_cursor = CursorKind::Arrow;
            self.request_render();
            return;
        }
        if self.state.active_resize.take().is_some() {
            unsafe { let _ = ReleaseCapture(); }
            self.state.config.save();
            self.request_render();
            return;
        }
        if self.state.nav_bar_drag.take().is_some() {
            unsafe { let _ = ReleaseCapture(); }
            self.request_render();
            return;
        }
        if self.state.active_slider.take().is_some() {
            unsafe { let _ = ReleaseCapture(); }
            self.request_render();
            return;
        }
        if let Some(strip) = self.state.nav_strip_drag.take() {
            unsafe { let _ = ReleaseCapture(); }
            if strip.active {
                self.state.suppress_tab_click_until = Some(Instant::now() + Duration::from_millis(160));
                if Instant::now().duration_since(strip.last_t) < Duration::from_millis(55) && strip.velocity.abs() > 0.35 {
                    self.state.nav_momentum_v = (-strip.velocity * 14.0).clamp(-22.0, 22.0);
                }
            } else if let Some(hb) = self.layout.hit_test(lx, ly).cloned() {
                if let HitAction::SelectTab(id) = hb.action {
                    self.execute_action(HitAction::SelectTab(id));
                }
            }
            self.request_render();
        }
    }

    fn on_lbutton_dblclk(&mut self, lx: f32, ly: f32) {
        if let Some(hb) = self.layout.hit_test(lx, ly) {
            if matches!(hb.action, HitAction::Resize(_)) {
                self.execute_action(HitAction::ResetSize);
            }
        }
    }

    fn on_mouse_wheel(&mut self, delta: i16, horizontal: bool) {
        let Some((lx, ly)) = self.logical_cursor_in_window() else { return };
        let step = (delta as f32 / 120.0) * 56.0;

        if !self.state.expanded {
            let next_vol = (self.state.audio.master_volume + (delta as f32 / 120.0) * 0.05).clamp(0.0, 1.0);
            self.apply_slider_value(&SliderKind::MasterVolume, next_vol);
            self.state.push_hud(HudKind::Volume, "Âm lượng Loa", next_vol, false);
            return;
        }

        // Scroll directly over H/M/S spinner or AM/PM toggle in Tasks to step smoothly!
        if self.state.task_time_picker_open && !horizontal {
            if let Some(hb) = self.layout.hit_test(lx, ly).cloned() {
                let dir = if delta > 0 { 1 } else { -1 };
                match hb.action {
                    HitAction::TaskTimeStep(part, _) => {
                        self.execute_action(HitAction::TaskTimeStep(part, dir));
                        return;
                    }
                    HitAction::TaskTimeSetAmPm(_) => {
                        self.execute_action(HitAction::TaskTimeSetAmPm(delta < 0));
                        return;
                    }
                    _ => {}
                }
            }
        }

        let nav_zone = Rect::new(
            self.layout.nav_strip_rect.x,
            self.layout.nav_strip_rect.y,
            self.layout.nav_strip_rect.w,
            self.layout.nav_strip_rect.h + 18.0,
        );
        if nav_zone.contains(lx, ly) {
            if self.state.nav_max_scroll > 2.0 {
                let d = if horizontal { step } else { -step };
                self.state.nav_scroll_x = (self.state.nav_scroll_x + d).clamp(0.0, self.state.nav_max_scroll);
                self.request_render();
            } else {
                let tabs = self.state.visible_tabs();
                if let Some(pos) = tabs.iter().position(|t| t.id == self.state.active_tab) {
                    let next_idx = if delta < 0 { (pos + 1) % tabs.len() } else { (pos + tabs.len() - 1) % tabs.len() };
                    self.state.active_tab = tabs[next_idx].id.to_string();
                    self.request_render();
                }
            }
            return;
        }

        if self.layout.scroll_list_rect.contains(lx, ly) {
            self.state.list_scroll = (self.state.list_scroll - step).max(0.0);
            self.request_render();
        }
    }

    fn apply_cursor(&self) {
        let id = match self.current_cursor {
            CursorKind::Arrow => IDC_ARROW,
            CursorKind::Hand | CursorKind::Grab | CursorKind::Grabbing => IDC_HAND,
            CursorKind::IBeam => IDC_IBEAM,
            CursorKind::ResizeEW => IDC_SIZEWE,
            CursorKind::ResizeNS => IDC_SIZENS,
            CursorKind::ResizeNWSE => IDC_SIZENWSE,
            CursorKind::ResizeNESW => IDC_SIZENESW,
        };
        unsafe {
            if let Ok(cur) = LoadCursorW(None, id) { SetCursor(cur); }
        }
    }
}

unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppRuntime;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let app = &mut *ptr;

    match msg {
        WM_NCHITTEST => {
            if app.state.active_resize.is_some()
                || app.state.nav_bar_drag.is_some()
                || app.state.nav_strip_drag.is_some()
                || app.state.active_slider.is_some()
            {
                return LRESULT(HTCLIENT as isize);
            }
            let sx = (lp.0 as i32 & 0xFFFF) as i16 as i32;
            let sy = ((lp.0 as i32 >> 16) & 0xFFFF) as i16 as i32;
            let mut pt = POINT { x: sx, y: sy };
            let _ = ScreenToClient(hwnd, &mut pt);
            let lx = pt.x as f32 / app.dpi_scale;
            let ly = pt.y as f32 / app.dpi_scale;
            if !app.state.fullscreen_hidden && app.layout.total_hit_rect.contains(lx, ly) {
                return LRESULT(HTCLIENT as isize);
            }
            LRESULT(HTTRANSPARENT as isize)
        }
        WM_SETCURSOR => { app.apply_cursor(); LRESULT(1) }
        WM_LBUTTONDOWN => { let (lx, ly) = app.logical_from_lparam(lp); app.on_lbutton_down(lx, ly); LRESULT(0) }
        WM_MOUSEMOVE => { let (lx, ly) = app.logical_from_lparam(lp); app.on_mouse_move(lx, ly); LRESULT(0) }
        WM_LBUTTONUP => { let (lx, ly) = app.logical_from_lparam(lp); app.on_lbutton_up(lx, ly); LRESULT(0) }
        WM_LBUTTONDBLCLK => { let (lx, ly) = app.logical_from_lparam(lp); app.on_lbutton_dblclk(lx, ly); LRESULT(0) }
        WM_MOUSEWHEEL => { let d = ((wp.0 >> 16) & 0xFFFF) as u16 as i16; app.on_mouse_wheel(d, false); LRESULT(0) }
        WM_MOUSEHWHEEL => { let d = ((wp.0 >> 16) & 0xFFFF) as u16 as i16; app.on_mouse_wheel(d, true); LRESULT(0) }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wp.0 as u32) { app.on_char(ch); }
            LRESULT(0)
        }
        WM_KEYDOWN => { app.on_keydown(wp.0 as u16); LRESULT(0) }
        WM_CLIPBOARDUPDATE => { app.on_clipboard_update(); LRESULT(0) }
        WM_DROPFILES => { app.on_drop_files(HDROP(wp.0 as *mut _)); LRESULT(0) }
        WM_TIMER => {
            if wp.0 == TIMER_FRAME || wp.0 == TIMER_IDLE_POLL { app.tick(); }
            LRESULT(0)
        }
        WM_APP_SERVICE_UPDATE => { app.poll_services(); LRESULT(0) }
        WM_APP_SETTINGS_WAKE => { app.process_settings_events(); LRESULT(0) }
        WM_APP_TRAY => {
            let evt = (lp.0 as u32) & 0xFFFF;
            if evt == WM_RBUTTONUP {
                if let Some(ref tray) = app.tray { tray.show_context_menu(app.state.config.language); }
            } else if evt == WM_LBUTTONUP {
                app.state.expanded = !app.state.expanded;
                app.request_render();
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wp.0 & 0xFFFF {
                MENU_TOGGLE_EXPAND => { app.state.expanded = !app.state.expanded; app.request_render(); }
                MENU_OPEN_SETTINGS => app.open_or_focus_settings(SettingsSection::Colors),
                MENU_TOGGLE_PIN => { app.state.pinned_open = !app.state.pinned_open; app.request_render(); }
                MENU_TOGGLE_STYLE => {
                    let f = app.state.config.notch_style == NotchStyle::Floating;
                    app.execute_action(HitAction::ToggleNotchStyle(!f));
                }
                MENU_RESET_SIZE => app.execute_action(HitAction::ResetSize),
                MENU_EXIT => { let _ = DestroyWindow(hwnd); }
                _ => {}
            }
            LRESULT(0)
        }
        WM_HOTKEY => {
            match wp.0 as i32 {
                HK_TOGGLE_NOTCH => { app.state.expanded = !app.state.expanded; app.request_render(); }
                HK_TOGGLE_MIC => app.execute_action(HitAction::ToggleMicMute),
                HK_TOGGLE_STEALTH => app.execute_action(HitAction::ToggleStealthShield),
                _ => {}
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            if app.state.config.night_light_warm {
                set_night_light_warm(false);
            }
            let _ = RemoveClipboardFormatListener(hwnd);
            unregister_global_hotkeys(hwnd);
            app.settings_win = None;
            app.state.lan_share.stop();
            if let Some(ref s) = app.smtc { let _ = s.cmd_tx.send(MediaCommand::Shutdown); }
            if let Some(ref a) = app.audio { let _ = a.cmd_tx.send(AudioCommand::Shutdown); }
            if let Some(ref st) = app.stats { let _ = st.cmd_tx.send(StatsCommand::Shutdown); }
            if let Some(ref n) = app.notifs { let _ = n.cmd_tx.send(NotifCommand::Shutdown); }
            if let Some(ref ag) = app.agents_svc { let _ = ag.cmd_tx.send(AgentCommand::Shutdown); }
            if let Some(ref cp) = app.capture_svc {
                cp.stop_recording_now();
                let _ = cp.cmd_tx.send(CaptureCommand::Shutdown);
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn measure_self_ram_mb() -> (f64, f64) {
    unsafe {
        let mut pmc = PROCESS_MEMORY_COUNTERS_EX {
            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
            ..Default::default()
        };
        if GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut pmc as *mut _ as *mut _,
            std::mem::size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        )
        .is_ok()
        {
            return (
                pmc.PrivateUsage as f64 / (1024.0 * 1024.0),
                pmc.WorkingSetSize as f64 / (1024.0 * 1024.0),
            );
        }
    }
    (0.0, 0.0)
}

fn create_notch_window(visible: bool) -> windows::core::Result<(HWND, f32)> {
    unsafe {
        let hinst = GetModuleHandleW(None)?;
        let cls_name = w!("MeNotchRsWindowClass");
        let wc = WNDCLASSW {
            style: CS_DBLCLKS,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinst.into(),
            hIcon: crate::win32::load_app_icon(false).unwrap_or_default(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: cls_name,
            ..Default::default()
        };
        let _ = RegisterClassW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN).max(860);
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOREDIRECTIONBITMAP | WS_EX_NOACTIVATE,
            cls_name,
            w!("MeNotch"),
            WS_POPUP,
            0,
            0,
            CANVAS_W as i32,
            CANVAS_H as i32,
            None,
            None,
            hinst,
            None,
        )?;

        let dpi = GetDpiForWindow(hwnd).max(96) as f32;
        let scale = dpi / 96.0;
        let phys_w = (CANVAS_W as f32 * scale).round() as i32;
        let phys_h = (CANVAS_H as f32 * scale).round() as i32;
        let pos_x = ((screen_w - phys_w) / 2).max(0);
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowPos(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST,
            pos_x,
            0,
            phys_w,
            phys_h,
            windows::Win32::UI::WindowsAndMessaging::SWP_NOACTIVATE,
        );
        let _ = ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        Ok((hwnd, scale))
    }
}

fn run_offscreen_verification(out_dir: &PathBuf) -> windows::core::Result<()> {
    let (hwnd, scale) = create_notch_window(false)?;
    let mut renderer = D2DRenderer::new(hwnd, CANVAS_W, CANVAS_H, scale)?;
    let mut cfg = AppConfig::default();
    cfg.auto_peek_on_other_app = false;
    let mut state = AppState::new(cfg);

    // Populate clean verification fixtures (including real live agents from this PC!)
    state.stats.battery_percent = 94;
    state.stats.is_charging = true;
    state.stats.cpu_percent = 34;
    state.stats.ram_percent = 58;
    state.stats.ram_used_gb = 9.2;
    state.stats.ram_total_gb = 16.0;
    state.stats.net_down_kbps = 410.0;
    state.stats.net_up_kbps = 62.0;
    state.weather = WeatherSnapshot {
        city: "Hanoi".into(),
        temp_c: 19,
        high_c: 23,
        low_c: 14,
        condition_vi: "Trời quang".into(),
    };
    state.prod.water_cups = 2;
    state.live_agents = services::agents::scan_real_running_agents();
    let real_agent_count = state.live_agents.len();
    state.secrets.otp_entries = vec![OtpEntry {
        id: "demo_rfc".into(),
        issuer: "GitHub 2FA".into(),
        account: "dev".into(),
        secret_base32: "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ".into(),
        digits: 6,
        period: 30,
    }];
    let now_u = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    state.notifications = vec![
        NotchNotification {
            id: "v1".into(),
            app_name: "Zalo".into(),
            title: "Hoàng".into(),
            body: "MeNotch bản Rust giao diện đẹp quá!".into(),
            accent: Rgba::from_hex("#0084ff").unwrap(),
            timestamp_secs: now_u.saturating_sub(120),
            is_urgent: false,
            is_read: false,
        },
        NotchNotification {
            id: "v2".into(),
            app_name: "Lark".into(),
            title: "Team".into(),
            body: "Sprint review lúc 14:00".into(),
            accent: Rgba::from_hex("#00d6b9").unwrap(),
            timestamp_secs: now_u.saturating_sub(300),
            is_urgent: false,
            is_read: false,
        },
        NotchNotification {
            id: "v3".into(),
            app_name: "Bộ nhớ RAM".into(),
            title: "RAM sắp đầy (91% · 14.5/15.8 GB)".into(),
            body: "Đóng bớt tab trình duyệt hoặc ứng dụng không dùng để tránh giật lag.".into(),
            accent: Rgba::from_hex("#fb7185").unwrap(),
            timestamp_secs: now_u.saturating_sub(240),
            is_urgent: true,
            is_read: false,
        },
    ];
    let (qr_sz, qr_mod) = services::lan_share::encode_qr_matrix("http://192.168.1.15:54321/file");
    state.lan_share.info = Some(services::lan_share::LanShareInfo {
        active: true,
        url: "http://192.168.1.15:54321/file".into(),
        file_name: "MeNotch-rs.exe".into(),
        qr_size: qr_sz,
        qr_modules: qr_mod,
    });

    let init_d = state.compute_target_dims();
    let mut springs = NotchSprings::new(init_d.w, init_d.h, init_d.r, init_d.ear, init_d.top_gap);
    let mut layout = FrameLayout::default();

    let mut snap = |name: &str, st: &mut AppState, sp: &mut NotchSprings| -> windows::core::Result<()> {
        let d = st.compute_target_dims();
        sp.set_targets(d.w, d.h, d.r, d.ear, d.top_gap, st.expanded, true);
        sp.ambient_phase = 0.65;
        renderer.begin_frame();
        render_notch_frame(&mut renderer, st, sp, CANVAS_W as f32, &mut layout);
        let crop = Rect::new(
            (layout.shell_rect.x - d.ear - 20.0).max(0.0),
            0.0,
            (layout.shell_rect.w + d.ear * 2.0 + 40.0).min(CANVAS_W as f32),
            (layout.shell_rect.bottom() + 26.0).min(CANVAS_H as f32),
        );
        renderer.end_frame_and_capture(&out_dir.join(name), Some(crop))?;
        Ok(())
    };

    // Capture full C# Parity Visual Suite + v3.0.1 Interaction Audit across ALL 13 tabs & 11 Settings sections!
    state.expanded = true;
    state.active_tab = "music".into();
    snap("p3_01_music_empty.png", &mut state, &mut springs)?;

    // Verify Nusa Music Player (Card + Live Synced Split Lyrics + Dynamic Lyric Compact Pill!)
    state.media.has_session = true;
    state.media.is_playing = true;
    state.media.track_key = 99;
    state.media.title = "Như Một Người Rừng".into();
    state.media.artist = "OSAD Official".into();
    state.media.source_app = "Spotify".into();
    state.media.duration_secs = 179.0;
    state.media.position_secs = 138.8;
    state.media.accent_color = Some(Rgba::from_hex("#fb7185").unwrap());
    state.lyrics = LyricsData {
        track_key: 99,
        loading: false,
        synced: true,
        lines: vec![
            LyricLine { time_secs: 120.0, text: "Tình yêu bao lâu nay có khiến".into(), words: Vec::new() },
            LyricLine { time_secs: 129.0, text: "em thôi ngừng nghĩ suy?".into(), words: Vec::new() },
            LyricLine { time_secs: 136.0, text: "Mỗi đêm mình anh u hoài, nên dừng lại hay yêu chẳng ngần ngại?".into(), words: Vec::new() },
            LyricLine { time_secs: 145.0, text: "Và anh cũng biết đau khi em nhạt phai".into(), words: Vec::new() },
            LyricLine { time_secs: 154.0, text: "Mình đã cố giữ nhau qua bao tháng ngày".into(), words: Vec::new() },
        ],
    };
    state.music_lyrics_open = false;
    snap("v303_01_music_nusa_card.png", &mut state, &mut springs)?;

    state.music_lyrics_open = true;
    snap("v301_02_music_lyrics.png", &mut state, &mut springs)?;

    state.expanded = false;
    snap("v303_02_music_compact_lyric.png", &mut state, &mut springs)?;
    state.expanded = true;
    state.music_lyrics_open = false;

    state.active_tab = "widgets".into();
    snap("p3_02_widgets_grid.png", &mut state, &mut springs)?;

    state.active_tab = "notifications".into();
    snap("p3_03_notifications.png", &mut state, &mut springs)?;

    state.active_tab = "ai".into();
    state.ai_model_picker_open = false;
    state.input_buffers.insert(InputFieldId::AiChat, "= 125 * 48".into());
    snap("p3_04_ai_hub.png", &mut state, &mut springs)?;
    state.input_buffers.remove(&InputFieldId::AiChat);

    // Verify AI History Delete (× on each thread + Xóa hết) & Gemini 3.5 Flash-Lite
    state.chat_threads = vec![
        ChatThread {
            id: "th_a".into(),
            title: "Tóm tắt bài báo".into(),
            model: "gemini-3.5-flash-lite".into(),
            messages: Vec::new(),
        },
        ChatThread {
            id: "th_b".into(),
            title: "Trò chuyện mới".into(),
            model: "gemini-3.5-flash-lite".into(),
            messages: Vec::new(),
        },
        ChatThread {
            id: "th_c".into(),
            title: "Dịch tài liệu Rust".into(),
            model: "gemini-3.5-flash-lite".into(),
            messages: Vec::new(),
        },
    ];
    state.active_thread_id = "th_a".into();
    state.ai_history_open = true;
    snap("v301_01_ai_history_delete.png", &mut state, &mut springs)?;

    state.active_tab = "focus".into();
    snap("p3_05_focus_pomo.png", &mut state, &mut springs)?;

    state.active_tab = "laptop".into();
    snap("p3_06_laptop_tools.png", &mut state, &mut springs)?;

    state.active_tab = "tasks".into();
    snap("p3_07_calendar_tasks.png", &mut state, &mut springs)?;

    state.active_tab = "studio".into();
    state.studio_sub_tab = 0;
    snap("p3_08_studio_capture.png", &mut state, &mut springs)?;

    state.active_tab = "utilities".into();
    snap("p3_09_utilities.png", &mut state, &mut springs)?;

    // Verify Purple synchronized theme + Cat Aurora app background + Mic Muted (Mẻ stays Purple!)
    state.config.sync_color_from_mascot("#c084fc");
    state.config.app_background = crate::config::AppBackground::CatAurora;
    state.audio.mic_muted = true;
    state.active_tab = "audio".into();
    snap("v301_04_bg_cat_aurora_purple.png", &mut state, &mut springs)?;
    state.audio.mic_muted = false;

    // Capture Pomo at Compact + -80px/-30px (exact user screenshot scenario!) & deduplicated Widgets!
    state.config.notch_size = crate::config::NotchSize::Compact;
    state.config.notch_width_offset = -80;
    state.config.notch_height_offset = -30;
    state.active_tab = "focus".into();
    snap("v302_01_pomo_min_px.png", &mut state, &mut springs)?;

    state.config.notch_size = crate::config::NotchSize::Standard;
    state.config.notch_width_offset = 0;
    state.config.notch_height_offset = 0;
    state.active_tab = "widgets".into();
    snap("v302_02_widgets_deduped.png", &mut state, &mut springs)?;

    // Full Programmatic Hit-Test Audit across ALL 13 Notch Tabs at Standard AND Minimum Compact (-120/-45px)!
    drop(snap);
    let mut tab_audit_errors: Vec<String> = Vec::new();
    let mut total_notch_buttons_audited: usize = 0;
    let mut has_lyrics_link = false;
    let mut has_ai_del = false;
    let mut has_ai_clear = false;
    let mut has_ai_paste_cta = false;
    let mut has_ai_web_cta = false;

    let audit_scenarios: &[(&str, u8, bool, i32, i32)] = &[
        ("music", 0, false, 0, 0),
        ("music", 0, false, -120, -45),
        ("music", 1, false, 0, 0), // lyrics open
        ("ai", 0, true, 0, 0),     // history open
        ("ai", 0, true, -120, -45), // minimum width + height + history open
        ("ai", 1, false, 0, 0),    // model picker open
        ("notifications", 0, false, 0, 0),
        ("notifications", 0, false, -120, -45),
        ("audio", 0, false, 0, 0),
        ("audio", 0, false, -120, -45),
        ("widgets", 0, false, 0, 0),
        ("widgets", 0, false, -120, -45),
        ("shelf", 0, false, 0, 0),
        ("shelf", 1, false, -120, -45),
        ("focus", 0, false, 0, 0),
        ("focus", 0, false, -120, -45),
        ("laptop", 0, false, 0, 0),
        ("laptop", 0, false, -120, -45),
        ("tasks", 0, false, 0, 0),
        ("tasks", 0, false, -120, -45),
        ("vault", 0, false, 0, 0),
        ("vault", 0, false, -120, -45),
        ("vault", 1, false, -120, -45),
        ("vault", 2, false, -120, -45),
        ("studio", 0, false, 0, 0),
        ("studio", 0, false, -120, -45),
        ("studio", 1, false, -120, -45),
        ("studio", 2, false, 0, 0),
        ("studio", 3, false, -120, -45),
        ("agents", 0, false, 0, 0),
        ("agents", 0, false, -120, -45),
        ("utilities", 0, false, 0, 0),
        ("utilities", 0, false, -120, -45),
    ];

    for &(tab, sub, hist_open, w_off, h_off) in audit_scenarios {
        state.active_tab = tab.into();
        state.config.notch_size = if w_off < 0 { crate::config::NotchSize::Compact } else { crate::config::NotchSize::Standard };
        state.config.notch_width_offset = w_off;
        state.config.notch_height_offset = h_off;
        state.music_lyrics_open = tab == "music" && sub == 1;
        state.ai_history_open = tab == "ai" && hist_open;
        state.ai_model_picker_open = tab == "ai" && sub == 1;
        state.shelf_sub_tab = if tab == "shelf" { sub } else { 0 };
        state.vault_sub_tab = if tab == "vault" { sub } else { 0 };
        state.studio_sub_tab = if tab == "studio" { sub } else { 0 };

        let d = state.compute_target_dims();
        springs.set_targets(d.w, d.h, d.r, d.ear, d.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        renderer.end_frame()?;

        if tab == "music" && sub == 1 {
            has_lyrics_link |= layout.hit_boxes.iter().any(|h| matches!(&h.action, HitAction::MediaSeekTo(_)));
        }
        if tab == "ai" && hist_open && w_off == 0 {
            has_ai_del |= layout.hit_boxes.iter().any(|h| matches!(h.action, HitAction::AiDeleteThread(_)));
            has_ai_clear |= layout.hit_boxes.iter().any(|h| matches!(h.action, HitAction::AiClearThreads));
            has_ai_paste_cta |= layout.hit_boxes.iter().any(|h| matches!(h.action, HitAction::OpenSettingsSection(6)));
            has_ai_web_cta |= layout.hit_boxes.iter().any(|h| matches!(&h.action, HitAction::OpenExternalUrl(u) if u.contains("gemini.google.com")));
        }

        for hb in &layout.hit_boxes {
            if matches!(hb.action, HitAction::Resize(_) | HitAction::NavStrip | HitAction::NavScrollbar { .. }) {
                continue;
            }
            total_notch_buttons_audited += 1;
            let cx = hb.rect.x + hb.rect.w * 0.5;
            let cy = hb.rect.y + hb.rect.h * 0.5;
            if let Some(top) = layout.hit_test(cx, cy) {
                if matches!(top.action, HitAction::Resize(_)) {
                    tab_audit_errors.push(format!(
                        "tab={tab}(sub={sub},w={w_off},h={h_off}): action {:?} shadowed by Resize handle at ({cx:.1},{cy:.1})",
                        hb.action
                    ));
                }
                if top.z_order == hb.z_order && top.action.hover_key() != hb.action.hover_key() {
                    tab_audit_errors.push(format!(
                        "tab={tab}(sub={sub},w={w_off},h={h_off}): action {:?} overlapped at same z={} by {:?}",
                        hb.action, hb.z_order, top.action
                    ));
                }
            } else {
                tab_audit_errors.push(format!(
                    "tab={tab}(sub={sub},w={w_off},h={h_off}): action {:?} failed hit_test at center ({cx:.1},{cy:.1})",
                    hb.action
                ));
            }
            if matches!(hb.action, HitAction::SelectTab(_)) && hb.rect.y > layout.nav_strip_rect.bottom() {
                if layout.nav_strip_rect.contains(cx, cy) {
                    tab_audit_errors.push(format!(
                        "tab={tab}: in-page SelectTab falsely inside nav_strip_rect"
                    ));
                }
            }
        }
    }
    state.config.notch_size = crate::config::NotchSize::Standard;
    state.config.notch_width_offset = 0;
    state.config.notch_height_offset = 0;
    if !has_lyrics_link { tab_audit_errors.push("music: ToggleMusicLyrics did not render lyrics action link".into()); }
    if !has_ai_del { tab_audit_errors.push("ai: missing AiDeleteThread × button in history sidebar".into()); }
    if !has_ai_clear { tab_audit_errors.push("ai: missing AiClearThreads Xóa hết button in history sidebar".into()); }
    if !has_ai_paste_cta { tab_audit_errors.push("ai: missing Dán API Key ngay button".into()); }
    if !has_ai_web_cta { tab_audit_errors.push("ai: missing Mở Gemini Web button".into()); }

    // Dedicated Settings Control Center — verify ALL 11 sections + ZERO clipping + Gemini 3.5 Flash-Lite!
    let mut settings_audit_errors: Vec<String> = Vec::new();
    let mut total_settings_hits_audited: usize = 0;
    {
        let mut sw = SettingsWindow::open_offscreen(SettingsSection::Mascot)?;
        state.config.mascot_style = MascotSilhouette::Chibi;
        state.config.mascot_accessory = MascotAccessory::Headphones;
        state.config.color_preset = COLOR_PRESETS[0].id.into();
        state.config.settings_light_theme = false;
        state.config.custom_web_sources = vec![
            CustomWebSource {
                id: "w1".into(),
                name: "Notion".into(),
                url: "https://notion.so".into(),
                color_hex: "#38bdf8".into(),
            },
            CustomWebSource {
                id: "w2".into(),
                name: "GitHub".into(),
                url: "https://github.com".into(),
                color_hex: "#34d399".into(),
            },
        ];
        sw.render(&state, Some(&out_dir.join("p4_01_settings_dark_mascot.png")));

        sw.section = SettingsSection::Notifications;
        sw.render(&state, None); // compute scroll bounds
        sw.main_scroll = sw.main_max_scroll;
        sw.render(&state, Some(&out_dir.join("p4_02_settings_notif_custom_web.png")));

        sw.section = SettingsSection::AiHub;
        sw.main_scroll = 0.0;
        sw.render(&state, Some(&out_dir.join("v301_03_settings_ai_hub.png")));

        sw.section = SettingsSection::Colors;
        state.config.sync_color_from_preset("midnight-ink");
        state.config.app_background = crate::config::AppBackground::Obsidian;
        state.config.custom_wallpaper_path.clear();
        sw.main_scroll = 140.0;
        sw.render(&state, Some(&out_dir.join("v304_settings_dashed_black.png")));

        sw.section = SettingsSection::PinnedTabs;
        sw.main_scroll = 0.0;
        sw.render(&state, Some(&out_dir.join("v304_settings_pinned_core.png")));

        state.config.settings_light_theme = true;
        sw.section = SettingsSection::ShapeSize;
        sw.main_scroll = 0.0;
        sw.render(&state, Some(&out_dir.join("p4_03_settings_light_shape.png")));

        // v3.0.5 visual proof: dark ShapeSize (2 shapes + 5 surface tiles + monitor anchor!)
        state.config.settings_light_theme = false;
        state.config.notch_style = NotchStyle::Classic;
        state.config.set_surface(NotchSurface::Classic);
        sw.section = SettingsSection::ShapeSize;
        sw.main_scroll = 0.0;
        sw.render(&state, Some(&out_dir.join("v305_04_settings_shape_5surfaces.png")));

        // Audit EVERY ONE of the 11 Settings sections
        state.config.settings_light_theme = false;
        for idx in 0..=10u8 {
            sw.section = SettingsSection::from_index(idx);
            sw.main_scroll = 0.0;
            sw.render(&state, None);
            let (cnt, errs) = sw.audit_hits();
            total_settings_hits_audited += cnt;
            if cnt == 0 {
                settings_audit_errors.push(format!("Settings section {:?} produced 0 hitboxes", sw.section));
            }
            settings_audit_errors.extend(errs);
        }
    }

    let (priv_mb, ws_mb) = measure_self_ram_mb();
    // v3.0.5 Notch visual proofs: Classic Ears vs Floating Pill vs Nusa Frameless Music + Lyrics + Liquid Glass!
    {
        state.expanded = true;
        state.active_tab = "music".into();
        state.music_lyrics_open = false;
        state.config.notch_anchor = NotchAnchor::Center;
        state.config.notch_size = crate::config::NotchSize::Standard;
        state.config.notch_width_offset = 0;
        state.config.notch_height_offset = 0;
        state.config.sync_color_from_preset("nusa-ocean");

        // 1. Classic Notch (glued Y=0, visible concave ears!) + Frameless Nusa Music
        state.config.notch_style = NotchStyle::Classic;
        state.config.set_surface(NotchSurface::Classic);
        let d = state.compute_target_dims();
        springs.set_targets(d.w, d.h, d.r, d.ear, d.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop1 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v305_01_classic_ears_music.png"), Some(crop1))?;

        // 2. Floating Pill (detached 12px down, 4 rounded corners, full 360 rim, 0 ears!) + Frameless Nusa Music
        state.config.notch_style = NotchStyle::Floating;
        state.config.set_surface(NotchSurface::Classic);
        let d2 = state.compute_target_dims();
        springs.set_targets(d2.w, d2.h, d2.r, d2.ear, d2.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop2 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v305_02_floating_pill_music.png"), Some(crop2))?;

        // 3. Frameless Nusa Music + 1px Hairline + Floating Synced Lyrics at Compact -80px / -30px!
        state.config.notch_style = NotchStyle::Classic;
        state.config.notch_size = crate::config::NotchSize::Compact;
        state.config.notch_width_offset = -80;
        state.config.notch_height_offset = -30;
        state.music_lyrics_open = true;
        let d3 = state.compute_target_dims();
        springs.set_targets(d3.w, d3.h, d3.r, d3.ear, d3.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop3 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v305_03_nusa_music_lyrics_frameless.png"), Some(crop3))?;
        state.config.notch_size = crate::config::NotchSize::Standard;
        state.config.notch_width_offset = 0;
        state.config.notch_height_offset = 0;

        // 3b. Full-Stage Karaoke Cinema Mode (60fps sweeping big centered lyrics!)
        state.config.notch_style = NotchStyle::Classic;
        state.config.notch_size = crate::config::NotchSize::Standard;
        state.config.notch_width_offset = 0;
        state.config.notch_height_offset = 0;
        state.active_tab = "music".into();
        state.music_karaoke_stage = true;
        state.media.position_secs = 138.8; // mid-line sweep ~55% through "Mỗi đêm mình anh u hoài..."!
        let d_k = state.compute_target_dims();
        springs.set_targets(d_k.w, d_k.h, d_k.r, d_k.ear, d_k.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop_k = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v309_karaoke_stage.png"), Some(crop_k))?;
        state.music_karaoke_stage = false;

        // 4. Studio at Compact -80px / -30px (verifies 4 capture cards NEVER clip bottom borders!)
        state.config.notch_style = NotchStyle::Classic;
        state.config.set_surface(NotchSurface::Classic);
        state.config.notch_size = crate::config::NotchSize::Compact;
        state.config.notch_width_offset = -80;
        state.config.notch_height_offset = -30;
        state.active_tab = "studio".into();
        state.studio_sub_tab = 0;
        let d_st = state.compute_target_dims();
        springs.set_targets(d_st.w, d_st.h, d_st.r, d_st.ear, d_st.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop_st = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v308_studio_compact.png"), Some(crop_st))?;

        // 4b. AI Chat with Frameless History Sidebar at Compact -80px / -30px (exact user screenshot scenario!)
        state.config.sync_color_from_preset("midnight-ink");
        state.config.app_background = crate::config::AppBackground::Obsidian;
        state.active_tab = "ai".into();
        state.ai_history_open = true;
        state.ai_model_picker_open = false;
        let d_ai1 = state.compute_target_dims();
        springs.set_targets(d_ai1.w, d_ai1.h, d_ai1.r, d_ai1.ear, d_ai1.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop_ai1 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v311_ai_compact_history.png"), Some(crop_ai1))?;

        // 4c. AI Chat clean minimalist mode (sidebar closed) at Compact -80px / -30px!
        state.ai_history_open = false;
        let d_ai2 = state.compute_target_dims();
        springs.set_targets(d_ai2.w, d_ai2.h, d_ai2.r, d_ai2.ear, d_ai2.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop_ai2 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v311_ai_compact_clean.png"), Some(crop_ai2))?;

        // 4d. AI Chat real conversation proof (tight user pill + frameless AI prose + clean markdown + Copy!)
        if let Some(th) = state.active_chat_thread_mut() {
            th.messages = vec![
                ChatMessage {
                    role: "user".into(),
                    content: "PTIT là trường j thế".into(),
                    model: "gemini-3.5-flash-lite".into(),
                    timestamp: 0,
                },
                ChatMessage {
                    role: "assistant".into(),
                    content: "**PTIT** là **Học viện Công nghệ Bưu chính Viễn thông** (Posts and Telecommunications Institute of Technology).\n\nĐây là trường đại học công lập trực thuộc Bộ Thông tin và Truyền thông, rất nổi tiếng về đào tạo các ngành Công nghệ thông tin, Viễn thông và Kỹ thuật tại Việt Nam. Trường có cơ sở ở cả Hà Nội và TP.HCM.".into(),
                    model: "gemini-3.5-flash-lite".into(),
                    timestamp: 0,
                },
            ];
        }
        let d_ai3 = state.compute_target_dims();
        springs.set_targets(d_ai3.w, d_ai3.h, d_ai3.r, d_ai3.ear, d_ai3.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop_ai3 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v313_ai_chat_conversation.png"), Some(crop_ai3))?;
        if let Some(th) = state.active_chat_thread_mut() {
            th.messages.clear();
        }

        state.config.sync_color_from_preset("nusa-ocean");
        state.config.notch_size = crate::config::NotchSize::Standard;
        state.config.notch_width_offset = 0;
        state.config.notch_height_offset = 0;
        state.active_tab = "music".into();

        // 5. Floating Pill + Liquid Glass surface!
        state.config.notch_style = NotchStyle::Floating;
        state.config.set_surface(NotchSurface::Liquid);
        state.music_lyrics_open = false;
        let d4 = state.compute_target_dims();
        springs.set_targets(d4.w, d4.h, d4.r, d4.ear, d4.top_gap, true, true);
        renderer.begin_frame();
        render_notch_frame(&mut renderer, &mut state, &springs, CANVAS_W as f32, &mut layout);
        let crop4 = Rect::new((layout.shell_rect.x - 36.0).max(0.0), 0.0, layout.shell_rect.w + 72.0, layout.shell_rect.bottom() + 24.0);
        renderer.end_frame_and_capture(&out_dir.join("v305_05_floating_liquid_glass.png"), Some(crop4))?;
    }
    let all_tabs_ok = tab_audit_errors.is_empty();
    let all_settings_ok = settings_audit_errors.is_empty();
    let report = format!(
        "FULL_VERIFY_OK={}\nALL_13_TABS_HITTEST_PASS={all_tabs_ok}\nALL_11_SETTINGS_SECTIONS_PASS={all_settings_ok}\nNOTCH_BUTTONS_AUDITED={total_notch_buttons_audited}\nSETTINGS_HITS_AUDITED={total_settings_hits_audited}\nREAL_AGENTS_DETECTED={real_agent_count}\nPRIVATE_RAM_MB={priv_mb:.1}\nWORKING_SET_MB={ws_mb:.1}\nTAB_ERRORS={}\nSETTINGS_ERRORS={}\n",
        all_tabs_ok && all_settings_ok,
        tab_audit_errors.join(" | "),
        settings_audit_errors.join(" | "),
    );
    let _ = std::fs::write(out_dir.join("verify_full_report.txt"), report);

    unsafe { let _ = DestroyWindow(hwnd); }
    if !all_tabs_ok || !all_settings_ok {
        return Err(windows::core::Error::from_win32());
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let is_smoke = args.iter().any(|a| a == "--smoke-test");
    let verify_dir = args
        .windows(2)
        .find(|w| w[0] == "--verify-screenshots")
        .map(|w| PathBuf::from(&w[1]));

    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }

    if let Some(dir) = verify_dir {
        let res = run_offscreen_verification(&dir);
        unsafe { CoUninitialize(); }
        if let Err(e) = res {
            let _ = std::fs::write(dir.join("verify_error.txt"), format!("{e:?}"));
            std::process::exit(1);
        }
        return;
    }

    if is_smoke {
        let res = create_notch_window(false).and_then(|(hwnd, scale)| {
            let mut r = D2DRenderer::new(hwnd, CANVAS_W, CANVAS_H, scale)?;
            let mut st = AppState::new(AppConfig::default());
            let d = st.compute_target_dims();
            let sp = NotchSprings::new(d.w, d.h, d.r, d.ear, d.top_gap);
            let mut lay = FrameLayout::default();
            r.begin_frame();
            render_notch_frame(&mut r, &mut st, &sp, CANVAS_W as f32, &mut lay);
            r.end_frame()?;
            unsafe { let _ = DestroyWindow(hwnd); }
            Ok(())
        });
        unsafe { CoUninitialize(); }
        if res.is_err() { std::process::exit(1); }
        return;
    }

    let _mutex = unsafe {
        let m = CreateMutexW(None, false, w!("Local\\MeNotch_RS_SingleInstance"));
        if windows::Win32::Foundation::GetLastError()
            == windows::Win32::Foundation::ERROR_ALREADY_EXISTS
        {
            CoUninitialize();
            return;
        }
        m.ok()
    };

    let Ok((hwnd, scale)) = create_notch_window(true) else {
        unsafe { CoUninitialize(); }
        return;
    };

    let Ok(renderer) = D2DRenderer::new(hwnd, CANVAS_W, CANVAS_H, scale) else {
        unsafe {
            let _ = DestroyWindow(hwnd);
            CoUninitialize();
        }
        return;
    };

    let mut cfg = AppConfig::load();
    cfg.start_with_windows = is_startup_enabled();
    let init_anchor = cfg.notch_anchor;
    if cfg.is_free_floating() {
        let (cx, cy) = position_notch_window_free(hwnd, CANVAS_W, CANVAS_H, scale, cfg.free_pos_x, cfg.free_pos_y);
        cfg.free_pos_x = cx;
        cfg.free_pos_y = cy;
    } else {
        position_notch_window(hwnd, CANVAS_W, CANVAS_H, scale, init_anchor);
    }
    if cfg.stealth_shield {
        set_stealth_shield(hwnd, true);
    }
    if cfg.night_light_warm {
        set_night_light_warm(true);
    }
    let keep_awake = cfg.keep_awake;
    let weather_city = cfg.weather_city.clone();
    let state = AppState::new(cfg);
    let init_d = state.compute_target_dims();
    let springs = NotchSprings::new(init_d.w, init_d.h, init_d.r, init_d.ear, init_d.top_gap);

    let hwnd_raw = hwnd.0 as isize;
    let smtc = SmtcService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let lyrics_svc = LyricsService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let audio = AudioService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let stats = SystemStatsService::start(hwnd_raw, WM_APP_SERVICE_UPDATE, keep_awake);
    let notifs = NotificationService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let ai_svc = AiChatService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let agents_svc = AgentMonitorService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let capture_svc = CaptureService::start(hwnd_raw, WM_APP_SERVICE_UPDATE);
    let weather_svc = WeatherService::start(hwnd_raw, WM_APP_SERVICE_UPDATE, weather_city);
    let (async_tx, async_rx) = mpsc::channel();
    let tray = TrayIcon::add(hwnd, WM_APP_TRAY);
    register_global_hotkeys(hwnd);
    unsafe {
        let _ = AddClipboardFormatListener(hwnd);
        DragAcceptFiles(hwnd, true);
    }

    let mut runtime = Box::new(AppRuntime {
        hwnd,
        dpi_scale: scale,
        renderer,
        state,
        springs,
        layout: FrameLayout::default(),
        smtc: Some(smtc),
        lyrics_svc: Some(lyrics_svc),
        audio: Some(audio),
        stats: Some(stats),
        notifs: Some(notifs),
        ai_svc: Some(ai_svc),
        agents_svc: Some(agents_svc),
        capture_svc: Some(capture_svc),
        weather_svc: Some(weather_svc),
        async_rx,
        async_tx,
        tray: Some(tray),
        settings_win: None,
        last_frame_t: Instant::now(),
        last_edge_check: Instant::now() - Duration::from_secs(1),
        last_cursor_pos: (-10000.0, -10000.0),
        cursor_active_until: Instant::now(),
        frame_timer_active: false,
        current_cursor: CursorKind::Arrow,
        seen_initial_audio: false,
        last_master_vol: 0.5,
        last_master_muted: false,
        last_mic_muted: false,
        last_input_shape: (false, None),
        last_anchor: init_anchor,
        dirty: true,
    });

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *runtime as *mut AppRuntime as isize);
        let _ = SetTimer(hwnd, TIMER_IDLE_POLL, 33, None);
    }
    runtime.render();
    runtime.ensure_frame_timer(true);

    unsafe {
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        drop(runtime);
        CoUninitialize();
    }
}

#[allow(dead_code)]
fn _keep_unused(_: (RECT, Vec<LiveAgentSession>)) {}
