use crate::config::{AppConfig, NotchSize, NotchStyle, Rgba};
use crate::services::agents::LiveAgentSession;
use crate::services::ai_chat::{load_chat_threads, ChatThread, AI_MODELS};
use crate::services::capture::CaptureResult;
use crate::services::clipboard::{ClipboardEntry, ClipboardGuard, ShelfFileItem};
use crate::services::lan_share::LanShareServer;
use crate::services::lyrics::LyricsData;
use crate::services::notifications::NotchNotification;
use crate::services::secrets::SecretStoreData;
use crate::services::sound::AmbientSoundKind;
use crate::services::tasks::ProductivityStore;
use crate::services::utilities::PickedColor;
use crate::services::weather::WeatherSnapshot;
use chrono::{Datelike, Local};
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone)]
pub struct TabDef {
    pub id: &'static str,
    pub label: &'static str,
    pub desc: &'static str,
}

pub const ALL_TABS: &[TabDef] = &[
    // 6 Core Essential Tabs (pinned by default on fresh install)
    TabDef { id: "music", label: "Nhạc", desc: "Phát nhạc kiểu Nusa, ảnh bìa, lời đồng bộ & thanh tua" },
    TabDef { id: "widgets", label: "Widget", desc: "Thời tiết trực tiếp, CPU/RAM, Pin Laptop & Tốc độ mạng" },
    TabDef { id: "focus", label: "Pomo", desc: "Pomodoro vòng tròn, Uống nước & Hẹn giờ nhanh" },
    TabDef { id: "tasks", label: "Lịch", desc: "Lịch tháng ô vuông & Công việc theo ngày" },
    TabDef { id: "ai", label: "AI", desc: "Chat AI đa model, lịch sử & tính toán tức thì" },
    TabDef { id: "utilities", label: "Tiện ích", desc: "Smart OCR, Hút màu, Khóa máy, Ghi chú & Mở nhanh" },
    // 7 Advanced Tabs (enable anytime in Settings -> Ghim tab)
    TabDef { id: "notifications", label: "Thông báo", desc: "Thông báo đa nguồn (Zalo, Lark, Messenger, Laptop)" },
    TabDef { id: "audio", label: "Âm thanh", desc: "Loa, Micro & trộn âm lượng từng ứng dụng (WASAPI)" },
    TabDef { id: "shelf", label: "Shelf", desc: "Kéo thả tệp tạm, gửi QR LAN & lịch sử Clipboard" },
    TabDef { id: "laptop", label: "Laptop", desc: "Mic nhanh, Giữ sáng, Âm nền tập trung & Cài đặt nhanh" },
    TabDef { id: "vault", label: "Bảo mật", desc: "Kho OTP 2FA, Kiểm dịch Link & Tự hủy TTL" },
    TabDef { id: "studio", label: "Studio", desc: "Quay/Chụp MP4+PNG, Nhắc chữ, QR LAN & Tua 60s" },
    TabDef { id: "agents", label: "AI Agent", desc: "Theo dõi các AI Agent đang chạy (Antigravity, Codex, Claude)" },
];

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InputFieldId {
    AiChat,
    TaskNew,
    TaskTime,
    OtpIssuer,
    OtpSecret,
    LinkInspect,
    TtlNote,
    QuickNotes,
    CustomWebName,
    CustomWebUrl,
    ApiKey(String),
}

#[derive(Debug, Clone, Default)]
pub struct MediaSnapshot {
    pub has_session: bool,
    pub is_playing: bool,
    pub track_key: u64,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub source_app: String,
    pub source_index: u8,
    pub source_count: u8,
    pub position_secs: f64,
    pub duration_secs: f64,
    pub thumbnail_key: u64,
    pub thumbnail_width: u32,
    pub thumbnail_height: u32,
    pub thumbnail_bgra: Vec<u8>,
    pub accent_color: Option<Rgba>,
}

#[derive(Debug, Clone)]
pub struct AudioAppSession {
    pub id: String,
    pub pid: u32,
    pub name: String,
    pub volume: f32,
    pub muted: bool,
    pub peak: f32,
}

#[derive(Debug, Clone)]
pub struct AudioMixerSnapshot {
    pub master_volume: f32,
    pub master_muted: bool,
    pub mic_volume: f32,
    pub mic_muted: bool,
    pub mic_in_use_app: Option<String>,
    pub sessions: Vec<AudioAppSession>,
}

impl Default for AudioMixerSnapshot {
    fn default() -> Self {
        Self {
            master_volume: 0.5,
            master_muted: false,
            mic_volume: 0.85,
            mic_muted: false,
            mic_in_use_app: None,
            sessions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SystemStatsSnapshot {
    pub has_battery: bool,
    pub battery_percent: u8,
    pub is_charging: bool,
    pub battery_saver_on: bool,
    pub cpu_percent: u8,
    pub cpu_name: String,
    pub ram_percent: u8,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub net_down_kbps: f32,
    pub net_up_kbps: f32,
}

impl Default for SystemStatsSnapshot {
    fn default() -> Self {
        Self {
            has_battery: true,
            battery_percent: 100,
            is_charging: true,
            battery_saver_on: false,
            cpu_percent: 0,
            cpu_name: String::new(),
            ram_percent: 0,
            ram_used_gb: 0.0,
            ram_total_gb: 16.0,
            net_down_kbps: 0.0,
            net_up_kbps: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct HudEvent {
    pub kind: HudKind,
    pub label: String,
    pub value: f32,
    pub muted: bool,
    pub expires_at: Instant,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HudKind {
    Volume,
    Mic,
    Battery,
    Stealth,
    Toast,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeEdge {
    Left,
    Right,
    Bottom,
    BottomLeft,
    BottomRight,
}

#[derive(Debug, Clone, Copy)]
pub struct TargetDims {
    pub w: f32,
    pub h: f32,
    pub r: f32,
    pub ear: f32,
    pub top_gap: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ResizeDrag {
    pub edge: ResizeEdge,
    pub start_x: f32,
    pub start_y: f32,
    pub orig_w_offset: i32,
    pub orig_h_offset: i32,
}

#[derive(Debug, Clone, Copy)]
pub struct WindowDrag {
    pub start_cursor_x: i32,
    pub start_cursor_y: i32,
    pub start_win_x: i32,
    pub start_win_y: i32,
    pub active: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct StripDrag {
    pub start_x: f32,
    pub start_scroll: f32,
    pub last_x: f32,
    pub last_t: Instant,
    pub velocity: f32,
    pub active: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct BarDrag {
    pub grab_offset_x: f32,
    pub thumb_w: f32,
    pub track_left: f32,
    pub track_w: f32,
}

#[derive(Debug, Clone)]
pub struct SliderDrag {
    pub kind: SliderKind,
    pub track_left: f32,
    pub track_w: f32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliderKind {
    MasterVolume,
    MicVolume,
    MediaSeek,
    AppSession(String),
    GlowIntensity,
    MascotScale,
}

pub struct AppState {
    pub config: AppConfig,
    pub expanded: bool,
    pub pinned_open: bool,
    pub other_app_active: bool,
    pub fullscreen_hidden: bool,
    pub peek_revealed: bool,
    pub sliver_dwell_since: Option<Instant>,
    pub peek_hover_since: Option<Instant>,
    pub leave_deadline: Option<Instant>,
    pub active_tab: String,

    // Interactive resize state
    pub active_resize: Option<ResizeDrag>,
    pub hovered_edge: Option<ResizeEdge>,

    // Free-floating pill window drag state
    pub active_window_drag: Option<WindowDrag>,

    // Interactive NavBar scroll & smooth motion state (gliding active pill + page slide!)
    pub nav_scroll_x: f32,
    pub nav_max_scroll: f32,
    pub nav_client_w: f32,
    pub nav_scroll_w: f32,
    pub nav_pill_x: f32,
    pub nav_pill_w: f32,
    pub nav_pill_target_x: f32,
    pub nav_pill_target_w: f32,
    pub nav_pill_init: bool,
    pub page_trans_t: f32,
    pub page_trans_dir: f32,
    pub nav_strip_drag: Option<StripDrag>,
    pub nav_bar_drag: Option<BarDrag>,
    pub nav_momentum_v: f32,
    pub suppress_tab_click_until: Option<Instant>,

    // Active slider drag
    pub active_slider: Option<SliderDrag>,

    // Per-page vertical scroll offsets
    pub list_scroll: f32,

    // Hovered hit action id
    pub hovered_action: Option<String>,

    // Native Direct2D text input focus & buffers
    pub focused_input: Option<InputFieldId>,
    pub input_buffers: HashMap<InputFieldId, String>,
    pub caret_blink_t: f32,

    // Live hardware/OS snapshots
    pub media: MediaSnapshot,
    pub audio: AudioMixerSnapshot,
    pub stats: SystemStatsSnapshot,
    pub hud: Option<HudEvent>,
    pub eq_phase: f32,

    // Milestone 2: Secrets, AI Chat, Notifications, Tasks/Calendar, Pomodoro, Shelf/Clipboard
    pub secrets: SecretStoreData,
    pub chat_threads: Vec<ChatThread>,
    pub active_thread_id: String,
    pub ai_loading: bool,
    pub ai_history_open: bool,
    pub ai_model_picker_open: bool,
    pub ai_error: Option<String>,
    pub music_lyrics_open: bool,
    pub music_karaoke_stage: bool,
    pub lyric_offset_secs: f64,
    pub lyrics: LyricsData,
    pub weather: WeatherSnapshot,
    pub ambient_sound: AmbientSoundKind,
    pub quick_timer_remaining_secs: u32,
    pub quick_timer_running: bool,
    pub quick_timer_last_tick: Instant,
    pub otp_add_open: bool,

    pub notifications: Vec<NotchNotification>,
    pub active_notif_banner: Option<(NotchNotification, Instant)>,
    pub last_low_bat_alert: bool,
    pub last_high_ram_alert: bool,

    pub prod: ProductivityStore,
    pub cal_year: i32,
    pub cal_month: u32,
    pub selected_date_iso: String,
    pub task_time_picker_open: bool,
    pub task_draft_time: Option<(u32, u32)>,
    pub task_time_active_part: Option<u8>, // Some(0)=HH, Some(1)=MM, Some(2)=SS for direct digit typing
    pub task_time_digit_buf: String,
    pub active_task_alarm: Option<crate::services::tasks::TaskItem>,
    pub task_alarm_last_ring: Instant,

    pub pomo_mode: u8, // 0=25m, 1=5m, 2=15m
    pub pomo_remaining_secs: u32,
    pub pomo_running: bool,
    pub pomo_last_tick: Instant,

    pub shelf_files: Vec<ShelfFileItem>,
    pub clipboard_items: Vec<ClipboardEntry>,
    pub shelf_sub_tab: u8, // 0=Files, 1=Clipboard
    pub clipboard_guard: ClipboardGuard,

    // Milestone 3: Agents, Capture/Recorder, Studio, Vault, Utilities
    pub live_agents: Vec<LiveAgentSession>,
    pub is_recording: bool,
    pub rec_elapsed_secs: u64,
    pub recent_captures: Vec<CaptureResult>,
    pub capture_toast: Option<(CaptureResult, Instant)>,

    pub studio_sub_tab: u8, // 0=Quay/Chụp, 1=Máy nhắc chữ, 2=QR LAN
    pub prompter_playing: bool,
    pub prompter_speed: f32,
    pub prompter_scroll: f32,
    pub lan_share: LanShareServer,

    pub vault_sub_tab: u8, // 0=OTP, 1=Kiểm dịch Link, 2=TTL
    pub link_triage_result: Option<Result<Vec<String>, String>>,

    pub eyedropper_active: bool,
    pub snip_active: bool,
    pub picked_color: Option<PickedColor>,
    pub ocr_result: Option<Result<String, String>>,
    pub ocr_busy: bool,
    pub util_show_ocr_bar: bool,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        let initial_tab = config
            .enabled_tabs
            .first()
            .cloned()
            .unwrap_or_else(|| "music".to_string());
        let now = Local::now();
        let prod = ProductivityStore::load();
        let notes_init = prod.quick_notes.clone();
        let initial_picked_color = prod.saved_colors.first().map(|c| PickedColor {
            hex: c.hex.clone(),
            r: c.r,
            g: c.g,
            b: c.b,
        });
        let mut threads = load_chat_threads();
        let active_thread_id = if let Some(t) = threads.first() {
            t.id.clone()
        } else {
            let id = format!("th_{}", now.timestamp());
            threads.push(ChatThread {
                id: id.clone(),
                title: "Trò chuyện mới".into(),
                model: config.ai_model_id.clone(),
                messages: Vec::new(),
            });
            id
        };

        let mut input_buffers = HashMap::new();
        input_buffers.insert(InputFieldId::QuickNotes, notes_init);

        Self {
            config,
            expanded: false,
            pinned_open: false,
            other_app_active: false,
            fullscreen_hidden: false,
            peek_revealed: false,
            sliver_dwell_since: None,
            peek_hover_since: None,
            leave_deadline: None,
            active_tab: initial_tab,
            active_resize: None,
            hovered_edge: None,
            active_window_drag: None,
            nav_scroll_x: 0.0,
            nav_max_scroll: 0.0,
            nav_client_w: 0.0,
            nav_scroll_w: 0.0,
            nav_pill_x: 0.0,
            nav_pill_w: 68.0,
            nav_pill_target_x: 0.0,
            nav_pill_target_w: 68.0,
            nav_pill_init: false,
            page_trans_t: 1.0,
            page_trans_dir: 1.0,
            nav_strip_drag: None,
            nav_bar_drag: None,
            nav_momentum_v: 0.0,
            suppress_tab_click_until: None,
            active_slider: None,
            list_scroll: 0.0,
            hovered_action: None,
            focused_input: None,
            input_buffers,
            caret_blink_t: 0.0,
            media: MediaSnapshot::default(),
            audio: AudioMixerSnapshot::default(),
            stats: SystemStatsSnapshot::default(),
            hud: None,
            eq_phase: 0.0,
            secrets: SecretStoreData::load(),
            chat_threads: threads,
            active_thread_id,
            ai_loading: false,
            ai_history_open: false,
            ai_model_picker_open: false,
            ai_error: None,
            music_lyrics_open: false,
            music_karaoke_stage: false,
            lyric_offset_secs: 0.0,
            lyrics: LyricsData::default(),
            weather: WeatherSnapshot::default(),
            ambient_sound: AmbientSoundKind::Off,
            quick_timer_remaining_secs: 0,
            quick_timer_running: false,
            quick_timer_last_tick: Instant::now(),
            otp_add_open: false,
            notifications: Vec::new(),
            active_notif_banner: None,
            last_low_bat_alert: false,
            last_high_ram_alert: false,
            prod,
            cal_year: now.year(),
            cal_month: now.month(),
            selected_date_iso: now.format("%Y-%m-%d").to_string(),
            task_time_picker_open: false,
            task_draft_time: None,
            task_time_active_part: None,
            task_time_digit_buf: String::new(),
            active_task_alarm: None,
            task_alarm_last_ring: Instant::now(),
            pomo_mode: 0,
            pomo_remaining_secs: 25 * 60,
            pomo_running: false,
            pomo_last_tick: Instant::now(),
            shelf_files: Vec::new(),
            clipboard_items: Vec::new(),
            shelf_sub_tab: 0,
            clipboard_guard: ClipboardGuard::default(),
            live_agents: Vec::new(),
            is_recording: false,
            rec_elapsed_secs: 0,
            recent_captures: Vec::new(),
            capture_toast: None,
            studio_sub_tab: 0,
            prompter_playing: false,
            prompter_speed: 28.0,
            prompter_scroll: 0.0,
            lan_share: LanShareServer::default(),
            vault_sub_tab: 0,
            link_triage_result: None,
            eyedropper_active: false,
            snip_active: false,
            picked_color: initial_picked_color,
            ocr_result: None,
            ocr_busy: false,
            util_show_ocr_bar: false,
        }
    }

    pub fn unread_notif_count(&self) -> usize {
        self.notifications.iter().filter(|n| !n.is_read).count()
    }

    pub fn input_text(&self, id: &InputFieldId) -> &str {
        self.input_buffers.get(id).map(|s| s.as_str()).unwrap_or("")
    }

    pub fn current_model_def(&self) -> &'static crate::services::ai_chat::AiModelDef {
        AI_MODELS
            .iter()
            .find(|m| m.id == self.config.ai_model_id)
            .unwrap_or(&AI_MODELS[0])
    }

    pub fn active_chat_thread(&self) -> Option<&ChatThread> {
        self.chat_threads.iter().find(|t| t.id == self.active_thread_id)
    }

    pub fn active_chat_thread_mut(&mut self) -> Option<&mut ChatThread> {
        let id = self.active_thread_id.clone();
        self.chat_threads.iter_mut().find(|t| t.id == id)
    }

    pub fn is_eco_paused(&self) -> bool {
        self.stats.battery_saver_on
            || (self.config.eco_laptop_mode && self.stats.has_battery && !self.stats.is_charging)
    }

    pub fn has_active_hud(&self) -> bool {
        self.hud.as_ref().is_some_and(|h| Instant::now() < h.expires_at)
    }

    pub fn has_capture_toast(&self) -> bool {
        self.capture_toast.as_ref().is_some_and(|(_, exp)| Instant::now() < *exp)
    }

    pub fn has_notif_banner(&self) -> bool {
        self.active_notif_banner.as_ref().is_some_and(|(_, exp)| Instant::now() < *exp)
    }

    pub fn is_peek_sliver(&self) -> bool {
        if self.config.is_free_floating() {
            return false;
        }
        !self.expanded
            && !self.is_recording
            && self.active_task_alarm.is_none()
            && !self.has_capture_toast()
            && !self.has_notif_banner()
            && !self.has_active_hud()
            && !self.eyedropper_active
            && self.config.auto_peek_on_other_app
            && self.other_app_active
            && !self.peek_revealed
    }

    pub fn visible_tabs(&self) -> Vec<&'static TabDef> {
        let mut out = Vec::new();
        for id in &self.config.enabled_tabs {
            if let Some(def) = ALL_TABS.iter().find(|t| t.id == id.as_str()) {
                out.push(def);
            }
        }
        if out.is_empty() {
            out.extend(ALL_TABS.iter().take(6));
        }
        out
    }

    pub fn glow_palette(&self) -> [Rgba; 3] {
        if self.active_task_alarm.is_some() {
            return [
                Rgba::from_hex("#f59e0b").unwrap(),
                Rgba::from_hex("#ef4444").unwrap(),
                Rgba::from_hex("#f59e0b").unwrap(),
            ];
        }
        if self.is_recording && !self.expanded {
            return [
                Rgba::from_hex("#ef4444").unwrap(),
                Rgba::from_hex("#f97316").unwrap(),
                Rgba::from_hex("#ef4444").unwrap(),
            ];
        }
        if self.has_capture_toast() && !self.expanded {
            return [
                Rgba::from_hex("#34d399").unwrap(),
                Rgba::from_hex("#38bdf8").unwrap(),
                Rgba::from_hex("#34d399").unwrap(),
            ];
        }
        if let Some((ref n, exp)) = self.active_notif_banner {
            if !self.expanded && Instant::now() < exp {
                return if n.is_urgent {
                    [n.accent, Rgba::from_hex("#ef4444").unwrap(), n.accent]
                } else {
                    [n.accent, n.accent, Rgba::from_hex("#2d5bff").unwrap()]
                };
            }
        }
        if !self.expanded && self.audio.mic_in_use_app.is_some() {
            return [
                Rgba::from_hex("#fbbf24").unwrap(),
                Rgba::from_hex("#f59e0b").unwrap(),
                Rgba::from_hex("#fbbf24").unwrap(),
            ];
        }
        if self.config.dynamic_album_aura && self.media.has_session && (self.expanded && self.active_tab == "music" || (!self.expanded && self.media.is_playing)) {
            if let Some(accent) = self.media.accent_color {
                return [accent, Rgba::from_hex("#2d5bff").unwrap(), accent];
            }
            // When music is playing on default monochrome preset before cover art arrives,
            // keep the signature soft Nusa / v2.5 bottom-rising sky-blue ambient glow alive!
            if self.config.color_preset == "midnight-ink" {
                return [
                    Rgba::from_hex("#19b8ff").unwrap(),
                    Rgba::from_hex("#2d5bff").unwrap(),
                    Rgba::from_hex("#7b4bff").unwrap(),
                ];
            }
        }
        self.config.resolve_glow_palette()
    }

    pub fn compute_target_dims(&self) -> TargetDims {
        let is_floating = self.config.notch_style == NotchStyle::Floating;
        let is_peek = self.is_peek_sliver();
        // Unmistakable Classic vs Floating geometry in EVERY state:
        // - Classic: glued flush to Y = 0 with sweeping MacBook concave ears
        // - Floating: hovering cleanly down from top edge (6px peek / 12px pill & expanded) with 4 rounded corners & 0 ears
        let top_gap = if is_floating {
            if is_peek { 6.0 } else { 12.0 }
        } else {
            0.0
        };

        let pill_size_delta: f32 = match self.config.notch_size {
            NotchSize::Compact => -36.0,
            NotchSize::Standard => 0.0,
            NotchSize::Wide => 36.0,
        };
        let pill_off_w = (self.config.pill_width_offset.clamp(-60, 120) as f32) + pill_size_delta;
        let pill_off_h = self.config.pill_height_offset.clamp(-4, 16) as f32;

        if !self.expanded {
            if self.active_task_alarm.is_some() {
                return TargetDims {
                    w: (442.0 + pill_off_w * 0.4).clamp(396.0, 520.0),
                    h: 74.0,
                    r: 22.0,
                    ear: if is_floating { 0.0 } else { 16.0 },
                    top_gap,
                };
            }
            if self.is_recording {
                return TargetDims {
                    w: (316.0 + pill_off_w * 0.4).clamp(270.0, 400.0),
                    h: 40.0,
                    r: if is_floating { 20.0 } else { 18.0 },
                    ear: if is_floating { 0.0 } else { 14.0 },
                    top_gap,
                };
            }
            if self.has_capture_toast() {
                return TargetDims {
                    w: (424.0 + pill_off_w * 0.4).clamp(360.0, 500.0),
                    h: 64.0,
                    r: 22.0,
                    ear: if is_floating { 0.0 } else { 16.0 },
                    top_gap,
                };
            }
            if self.has_notif_banner() {
                return TargetDims {
                    w: (376.0 + pill_off_w * 0.4).clamp(330.0, 470.0),
                    h: 66.0,
                    r: 22.0,
                    ear: if is_floating { 0.0 } else { 16.0 },
                    top_gap,
                };
            }
            if self.has_active_hud() {
                return TargetDims {
                    w: (328.0 + (pill_off_w * 0.4).round()).clamp(280.0, 440.0),
                    h: 58.0,
                    r: 20.0,
                    ear: if is_floating { 0.0 } else { 15.0 },
                    top_gap,
                };
            }
            if is_peek {
                let has_signal = (self.media.has_session && self.media.is_playing)
                    || self.audio.mic_muted
                    || self.unread_notif_count() > 0
                    || self.pomo_running;
                let sl_w = ((if has_signal { 104.0 } else { 82.0 }) + (pill_off_w * 0.35).round())
                    .clamp(70.0, 150.0);
                let sl_h = (8.0 + (pill_off_h.max(0.0) * 0.25).round()).clamp(8.0, 11.0);
                return TargetDims {
                    w: sl_w,
                    h: sl_h,
                    r: if is_floating { sl_h * 0.5 } else { 6.0 },
                    ear: if is_floating { 0.0 } else { 6.0 },
                    top_gap,
                };
            }
            if self.media.has_session && self.media.is_playing {
                // Keep the compact pill at the user's configured fixed width (never auto-stretch
                // to hug long song titles or lyrics — long text trims/clips cleanly inside).
                let h = (34.0 + pill_off_h).clamp(28.0, 50.0);
                return TargetDims {
                    w: (248.0 + pill_off_w).clamp(172.0, 420.0),
                    h,
                    r: if is_floating { h * 0.5 } else { 17.0 },
                    ear: if is_floating { 0.0 } else { 14.0 },
                    top_gap,
                };
            }
            if !self.config.show_clock_in_pill {
                let h = (30.0 + pill_off_h).clamp(26.0, 46.0);
                return TargetDims {
                    w: (148.0 + (pill_off_w * 0.6).round()).clamp(108.0, 280.0),
                    h,
                    r: if is_floating { h * 0.5 } else { 15.0 },
                    ear: if is_floating { 0.0 } else { 12.0 },
                    top_gap,
                };
            }
            let h = (32.0 + pill_off_h).clamp(26.0, 48.0);
            return TargetDims {
                w: (248.0 + pill_off_w).clamp(172.0, 420.0),
                h,
                r: if is_floating { h * 0.5 } else { 16.0 },
                ear: if is_floating { 0.0 } else { 13.0 },
                top_gap,
            };
        }

        let (size_scale_w, size_delta_h): (f32, f32) = match self.config.notch_size {
            NotchSize::Compact => (0.78, -46.0),
            NotchSize::Standard => (1.0, 0.0),
            NotchSize::Wide => (1.16, 32.0),
        };

        let util_has_bar = self.picked_color.is_some()
            || !self.prod.saved_colors.is_empty()
            || self.ocr_result.is_some();

        let (base_w, base_h): (f32, f32) = match self.active_tab.as_str() {
            "music" => {
                if self.media.has_session && self.music_karaoke_stage {
                    (648.0, 276.0)
                } else if self.media.has_session && self.music_lyrics_open {
                    (640.0, 260.0)
                } else if self.media.has_session {
                    (564.0, 238.0)
                } else {
                    (556.0, 218.0)
                }
            }
            "ai" => {
                let has_msgs = self.active_chat_thread().is_some_and(|t| !t.messages.is_empty());
                if self.ai_history_open { (624.0, 352.0) } else if has_msgs { (576.0, 344.0) } else { (564.0, 312.0) }
            }
            "notifications" => (560.0, 300.0),
            "audio" => (560.0, 286.0),
            "widgets" => (564.0, 298.0),
            "shelf" => (560.0, 286.0),
            "focus" => (564.0, 286.0),
            "laptop" => (564.0, 298.0),
            "tasks" => (608.0, 316.0),
            "studio" => (588.0, 312.0),
            "agents" => (564.0, 284.0),
            "vault" => (576.0, 304.0),
            "utilities" => (568.0, if util_has_bar { 320.0 } else { 296.0 }),
            _ => (560.0, 268.0),
        };

        let mut w = ((base_w * size_scale_w).round() + self.config.notch_width_offset as f32)
            .clamp(404.0, 796.0);
        // When user explicitly toggles `Lời` or `Karaoke` ON, always guarantee comfortable width!
        if self.active_tab == "music" && self.media.has_session && (self.music_lyrics_open || self.music_karaoke_stage) {
            w = w.max(540.0);
        }
        // When user explicitly opens AI History sidebar, guarantee comfortable split width even at Compact -80/-120px!
        if self.active_tab == "ai" && self.ai_history_open {
            w = w.max(544.0);
        }
        let mut h = (base_h + size_delta_h + self.config.notch_height_offset as f32).clamp(196.0, 512.0);
        if self.active_tab == "ai" {
            h = h.max(if self.ai_history_open { 286.0 } else { 256.0 });
        } else if self.active_tab == "utilities" {
            h = h.max(if util_has_bar { 252.0 } else { 228.0 });
        }
        TargetDims {
            w,
            h,
            r: 26.0,
            ear: if is_floating { 0.0 } else { 20.0 },
            top_gap,
        }
    }

    pub fn push_hud(&mut self, kind: HudKind, label: impl Into<String>, value: f32, muted: bool) {
        self.hud = Some(HudEvent {
            kind,
            label: label.into(),
            value: value.clamp(0.0, 1.0),
            muted,
            expires_at: Instant::now() + std::time::Duration::from_millis(1900),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classic_and_floating_geometry_differ_across_all_states() {
        let mut classic = AppState::new(AppConfig::default());
        classic.config.notch_style = NotchStyle::Classic;
        let mut floating = AppState::new(AppConfig::default());
        floating.config.notch_style = NotchStyle::Floating;

        // 1. Peek Sliver
        classic.other_app_active = true;
        floating.other_app_active = true;
        let cp = classic.compute_target_dims();
        let fp = floating.compute_target_dims();
        assert_eq!(cp.top_gap, 0.0);
        assert!(cp.ear >= 6.0);
        assert!(fp.top_gap >= 6.0);
        assert_eq!(fp.ear, 0.0);

        // 2. Compact Pill
        classic.other_app_active = false;
        floating.other_app_active = false;
        let cm = classic.compute_target_dims();
        let fm = floating.compute_target_dims();
        assert_eq!(cm.top_gap, 0.0);
        assert!(cm.ear >= 12.0);
        assert!(fm.top_gap >= 12.0);
        assert_eq!(fm.ear, 0.0);

        // 3. Expanded
        classic.expanded = true;
        floating.expanded = true;
        let ce = classic.compute_target_dims();
        let fe = floating.compute_target_dims();
        assert_eq!(ce.top_gap, 0.0);
        assert!(ce.ear >= 18.0);
        assert!(fe.top_gap >= 12.0);
        assert_eq!(fe.ear, 0.0);
    }

    #[test]
    fn music_lyrics_open_guarantees_split_width_even_at_min_compact_offset() {
        let mut st = AppState::new(AppConfig::default());
        st.expanded = true;
        st.active_tab = "music".into();
        st.media.has_session = true;
        st.music_lyrics_open = true;
        st.config.notch_size = NotchSize::Compact;
        st.config.notch_width_offset = -120;
        let d = st.compute_target_dims();
        assert!(d.w >= 520.0, "Lyrics split must expand to >= 520px even at -120px offset, got {}", d.w);
    }

    #[test]
    fn ai_history_open_guarantees_split_width_even_at_min_compact_offset() {
        let mut st = AppState::new(AppConfig::default());
        st.expanded = true;
        st.active_tab = "ai".into();
        st.ai_history_open = true;
        st.config.notch_size = NotchSize::Compact;
        st.config.notch_width_offset = -120;
        st.config.notch_height_offset = -45;
        let d = st.compute_target_dims();
        assert!(d.w >= 530.0, "AI history split must expand to >= 530px even at -120px offset, got {}", d.w);
        assert!(d.h >= 280.0, "AI history split must stay >= 280px tall even at -45px offset, got {}", d.h);
    }

    #[test]
    fn utilities_tab_maintains_balanced_dimensions_even_at_min_compact_offset() {
        let mut st = AppState::new(AppConfig::default());
        st.expanded = true;
        st.active_tab = "utilities".into();
        st.picked_color = Some(PickedColor { hex: "#38BDF8".into(), r: 56, g: 189, b: 248 });
        st.config.notch_size = NotchSize::Compact;
        st.config.notch_width_offset = 0;
        st.config.notch_height_offset = 0;
        let compact = st.compute_target_dims();

        st.config.notch_size = NotchSize::Standard;
        let std_d = st.compute_target_dims();
        assert!(std_d.w - compact.w >= 100.0, "Compact ({}) must be clearly narrower than Standard ({})", compact.w, std_d.w);
        assert!(std_d.h - compact.h >= 36.0, "Compact ({}) must be clearly shorter than Standard ({})", compact.h, std_d.h);
        assert!(compact.w >= 404.0 && compact.h >= 252.0);
    }

    #[test]
    fn compact_pill_width_stays_fixed_for_long_song_titles() {
        let mut st = AppState::new(AppConfig::default());
        st.expanded = false;
        st.other_app_active = false;
        st.config.pill_width_offset = 0;
        let idle = st.compute_target_dims();

        st.media.has_session = true;
        st.media.is_playing = true;
        st.media.title = "MOMENT 2 : “ Khi cơn mơ dần phai ” - Tez ( không suy ) OFFICIAL MV".into();
        let playing = st.compute_target_dims();
        assert_eq!(playing.w, idle.w, "Playing pill must keep the configured fixed width");
    }
}
