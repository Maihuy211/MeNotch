use crate::config::{
    AppBackground, AppConfig, AppLanguage, CustomWebSource, MascotAccessory, MascotEyeStyle,
    MascotMode, MascotSilhouette, NotchAnchor, NotchSize, NotchStyle, NotchSurface, Rgba,
    COLOR_PRESETS, CORE_TAB_IDS,
};
use crate::render::d2d::D2DRenderer;
use crate::render::icons::{draw_icon, tab_icon_name};
use crate::render::layout::{CursorKind, Rect};
use crate::render::mascot::{draw_me_mascot, MascotSize};
use crate::services::ai_chat::AI_MODELS;
use crate::services::capture::{open_folder, pictures_dir, videos_dir};
use crate::services::clipboard::read_clipboard_text;
use crate::services::sound::{set_ambient_sound, AmbientSoundKind};
use crate::state::{AppState, InputFieldId, ALL_TABS};
use crate::win32::{
    apply_window_app_icon, load_app_icon, open_external_url, pick_audio_file_dialog,
    pick_image_file_dialog, set_dwm_dark_titlebar, set_night_light_warm, set_startup_enabled,
};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL};
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CreateWindowExW, DefWindowProcW, DestroyWindow, GetClientRect,
    GetWindowLongPtrW, LoadCursorW, PostMessageW, RegisterClassW, SetCursor, SetForegroundWindow,
    SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, GWLP_USERDATA, HWND_NOTOPMOST,
    HWND_TOPMOST, IDC_ARROW, IDC_HAND, IDC_IBEAM, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SW_RESTORE, SW_SHOW, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_SETCURSOR, WNDCLASSW,
    WS_CAPTION, WS_EX_NOREDIRECTIONBITMAP, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU,
};

pub const SETTINGS_W: u32 = 980;
pub const SETTINGS_H: u32 = 636;
const SIDEBAR_W: f32 = 244.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Colors,       // 0
    ShapeSize,    // 1
    Mascot,       // 2
    PinnedTabs,   // 3
    Notifications,// 4
    AudioSound,   // 5
    AiHub,        // 6
    Capture,      // 7
    Agents,       // 8
    System,       // 9
    About,        // 10
}

impl SettingsSection {
    pub fn from_index(i: u8) -> Self {
        match i {
            0 => Self::Colors,
            1 => Self::ShapeSize,
            2 => Self::Mascot,
            3 => Self::PinnedTabs,
            4 => Self::Notifications,
            5 => Self::AudioSound,
            6 => Self::AiHub,
            7 => Self::Capture,
            8 => Self::Agents,
            9 => Self::System,
            10 => Self::About,
            _ => Self::Colors,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SettingsAction {
    SelectSection(SettingsSection),
    ToggleLightTheme(bool),
    SetLanguage(AppLanguage),
    SetNotchStyle(NotchStyle),
    SetNotchSurface(NotchSurface),
    SetNotchAnchor(NotchAnchor),
    ToggleGlass,
    ToggleClockInPill,
    ToggleDynamicAura,
    SetNotchSize(NotchSize),
    AdjustWidthOffset(i32),
    AdjustHeightOffset(i32),
    AdjustPillWidth(i32),
    ResetSize,
    SelectColor(String),
    AdjustGlow(i8),
    SetGlowPercent(u8),
    SetAppBackground(AppBackground),
    PickCustomWallpaper,
    AdjustBackgroundOpacity(i8),
    SetBackgroundOpacityPercent(u8),
    ApplyMascotPreset(u8),
    SetMascotSilhouette(MascotSilhouette),
    SetMascotEye(MascotEyeStyle),
    SetMascotAccessory(MascotAccessory),
    SetMascotMode(MascotMode),
    SetMascotColor(String),
    AdjustMascotScale(i8),
    AdjustMascotGlow(i8),
    ToggleTab(String),
    SetCoreTabs,
    SetAllTabs,
    ToggleNotifPrivacy,
    ToggleNotifSound,
    ToggleDnd,
    SetNotifFilterOnlySelected(bool),
    ToggleNotifApp(String),
    AddCustomWeb,
    DeleteCustomWeb(String),
    SetAmbientSound(u8),
    PickCustomAmbientSound,
    SetAlarmSoundKind(u8),
    PickCustomAlarmSound,
    PreviewAlarmSound,
    SelectAiModel(String),
    FocusTextField(InputFieldId),
    TextPaste(InputFieldId, String),
    TextChar(InputFieldId, char),
    PasteKeyAndSave(String),
    SaveKeyFromInput(String),
    ToggleCaptureCursor,
    ToggleCaptureHideNotch,
    ToggleCaptureBorder,
    ToggleCaptureSysAudio,
    ToggleCaptureMicAudio,
    ToggleCaptureAutoShelf,
    SetCaptureFps(u32),
    TriggerScreenshot,
    TriggerRecord,
    OpenStudioTab(u8),
    OpenPicturesDir,
    OpenVideosDir,
    ToggleAutoPeek,
    ToggleStealth,
    ToggleEco,
    ToggleKeepAwake,
    ToggleNightLight,
    ToggleStartup,
    OpenUrl(String),
    SideScrollbar,
    ExitApp,
}

pub struct SettingsHit {
    pub rect: Rect,
    pub action: SettingsAction,
    pub cursor: CursorKind,
}

pub struct SettingsWindow {
    pub hwnd: HWND,
    pub main_hwnd: HWND,
    pub wake_msg: u32,
    pub dpi_scale: f32,
    pub client_w: f32,
    pub client_h: f32,
    pub renderer: D2DRenderer,
    pub section: SettingsSection,
    pub hits: Vec<SettingsHit>,
    pub focused_field: Option<InputFieldId>,
    pub cursor: CursorKind,
    pub closed: bool,
    pub pending_actions: Vec<SettingsAction>,
    pub main_scroll: f32,
    pub main_max_scroll: f32,
    pub side_scroll: f32,
    pub side_max_scroll: f32,
    pub mouse_x: f32,
    pub mouse_y: f32,
    pub hovered_hit_idx: Option<usize>,
    pub active_slider_drag: Option<(u8, f32, f32)>,
    pub side_bar_drag: Option<(f32, f32, f32, f32)>, // (grab_offset_y, thumb_h, track_y, track_h)
    pub last_hover_render_t: std::time::Instant,
    pub dirty: bool,
    // Smooth 60-120fps Settings motion state (matching Notch NavBar gliding pill & slide/fade!)
    pub nav_pill_y: f32,
    pub nav_pill_target_y: f32,
    pub nav_pill_init: bool,
    pub page_trans_t: f32,
    pub page_trans_dir: f32,
    pub theme_pill_x: f32,
    pub theme_pill_init: bool,
    pub lang_pill_x: f32,
    pub lang_pill_init: bool,
}

struct Palette {
    light: bool,
    bg: Rgba,
    sidebar: Rgba,
    card: Rgba,
    card_hover: Rgba,
    card_border: Rgba,
    specular: Rgba,
    ink: Rgba,
    muted: Rgba,
    pill_bg: Rgba,
    pill_hover: Rgba,
    divider: Rgba,
    white: Rgba,
    dark_ink: Rgba,
}

fn theme_palette(light: bool) -> Palette {
    if light {
        Palette {
            light: true,
            bg: Rgba::from_hex("#eaeff8").unwrap(),
            sidebar: Rgba::from_hex("#e0e7f3").unwrap(),
            card: Rgba::from_hex("#ffffff").unwrap(),
            card_hover: Rgba::from_hex("#f8faff").unwrap(),
            card_border: Rgba::new(0.06, 0.09, 0.18, 0.14),
            specular: Rgba::new(1.0, 1.0, 1.0, 0.95),
            ink: Rgba::from_hex("#0b1220").unwrap(),
            muted: Rgba::from_hex("#334155").unwrap(),
            pill_bg: Rgba::new(0.06, 0.09, 0.18, 0.075),
            pill_hover: Rgba::new(0.06, 0.09, 0.18, 0.135),
            divider: Rgba::new(0.06, 0.09, 0.18, 0.13),
            white: Rgba::new(1.0, 1.0, 1.0, 1.0),
            dark_ink: Rgba::from_hex("#0b1220").unwrap(),
        }
    } else {
        Palette {
            light: false,
            bg: Rgba::from_hex("#070a12").unwrap(),
            sidebar: Rgba::from_hex("#04060c").unwrap(),
            card: Rgba::new(1.0, 1.0, 1.0, 0.058),
            card_hover: Rgba::new(1.0, 1.0, 1.0, 0.095),
            card_border: Rgba::new(1.0, 1.0, 1.0, 0.118),
            specular: Rgba::new(1.0, 1.0, 1.0, 0.16),
            ink: Rgba::from_hex("#f8fafc").unwrap(),
            muted: Rgba::from_hex("#a8b3c7").unwrap(),
            pill_bg: Rgba::new(1.0, 1.0, 1.0, 0.082),
            pill_hover: Rgba::new(1.0, 1.0, 1.0, 0.145),
            divider: Rgba::new(1.0, 1.0, 1.0, 0.10),
            white: Rgba::new(1.0, 1.0, 1.0, 1.0),
            dark_ink: Rgba::from_hex("#070a12").unwrap(),
        }
    }
}

const NOTIF_APPS: &[(&str, &str)] = &[
    ("Messenger", "#0084ff"),
    ("Lark", "#00d6b9"),
    ("Zalo", "#0068ff"),
    ("Discord", "#5865f2"),
    ("Telegram", "#26a5e4"),
    ("Microsoft Teams", "#6264a7"),
    ("Slack", "#e01e5a"),
    ("WhatsApp", "#25d366"),
    ("Chrome / Web", "#4285f4"),
    ("Gmail & Email", "#ea4335"),
    ("Antigravity", "#818cf8"),
    ("Codex AI", "#10b981"),
    ("Pin & Sạc Laptop", "#34d399"),
    ("Hệ thống Laptop", "#f59e0b"),
];

const BUILTIN_WEBS: &[(&str, &str, &str)] = &[
    ("Zalo Web", "https://chat.zalo.me", "#0068ff"),
    ("Messenger", "https://www.messenger.com", "#0084ff"),
    ("Lark Suite", "https://www.larksuite.com", "#00d6b9"),
    ("Discord Web", "https://discord.com/app", "#5865f2"),
    ("Gmail", "https://mail.google.com", "#ea4335"),
    ("Outlook", "https://outlook.live.com", "#0078d4"),
];

impl SettingsWindow {
    pub fn open(
        initial_section: SettingsSection,
        light_theme: bool,
        language: AppLanguage,
        main_hwnd: HWND,
        wake_msg: u32,
    ) -> windows::core::Result<Box<Self>> {
        unsafe {
            let hinst = GetModuleHandleW(None)?;
            let cls = w!("MeNotchRsSettingsClass");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(settings_wnd_proc),
                hInstance: hinst.into(),
                hIcon: load_app_icon(false).unwrap_or_default(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: cls,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX;
            let ex_style = WS_EX_NOREDIRECTIONBITMAP;
            let title_h = HSTRING::from(
                crate::i18n::translate(language, "MeNotch — Trung tâm Cài đặt").as_ref(),
            );
            let hwnd = CreateWindowExW(
                ex_style,
                cls,
                &title_h,
                style,
                100,
                80,
                SETTINGS_W as i32,
                SETTINGS_H as i32,
                None,
                None,
                hinst,
                None,
            )?;

            set_dwm_dark_titlebar(hwnd, !light_theme);
            apply_window_app_icon(hwnd);

            // Compute exact outer window rect so the INNER CLIENT AREA is guaranteed unclipped at ANY DPI!
            let dpi = GetDpiForWindow(hwnd).max(96);
            let scale = dpi as f32 / 96.0;
            let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(mon, &mut mi);
            let work = mi.rcWork;
            let work_w = (work.right - work.left).max(640);
            let work_h = (work.bottom - work.top).max(480);

            let desired_cli_w = (SETTINGS_W as f32 * scale).round() as i32;
            let desired_cli_h = (SETTINGS_H as f32 * scale).round() as i32;
            let mut outer = RECT {
                left: 0,
                top: 0,
                right: desired_cli_w,
                bottom: desired_cli_h,
            };
            let _ = AdjustWindowRectExForDpi(&mut outer, style, false, ex_style, dpi);
            let frame_extra_w = (outer.right - outer.left) - desired_cli_w;
            let frame_extra_h = (outer.bottom - outer.top) - desired_cli_h;

            let final_outer_w = (desired_cli_w + frame_extra_w).min(work_w - 24);
            let final_outer_h = (desired_cli_h + frame_extra_h).min(work_h - 24);
            let sx = work.left + ((work_w - final_outer_w) / 2).max(8);
            let sy = work.top + ((work_h - final_outer_h) / 2).max(8);
            let _ = SetWindowPos(hwnd, None, sx, sy, final_outer_w, final_outer_h, SWP_NOZORDER);

            // Measure TRUE client rect so D2DRenderer matches 1:1 with ZERO clipping!
            let mut cli = RECT::default();
            let _ = GetClientRect(hwnd, &mut cli);
            let actual_logical_w = ((cli.right - cli.left).max(320) as f32 / scale).round();
            let actual_logical_h = ((cli.bottom - cli.top).max(320) as f32 / scale).round();

            let renderer = D2DRenderer::new(hwnd, actual_logical_w as u32, actual_logical_h as u32, scale)?;
            let mut win = Box::new(Self {
                hwnd,
                main_hwnd,
                wake_msg,
                dpi_scale: scale,
                client_w: actual_logical_w,
                client_h: actual_logical_h,
                renderer,
                section: initial_section,
                hits: Vec::new(),
                focused_field: None,
                cursor: CursorKind::Arrow,
                closed: false,
                pending_actions: Vec::new(),
                main_scroll: 0.0,
                main_max_scroll: 0.0,
                side_scroll: 0.0,
                side_max_scroll: 0.0,
                mouse_x: actual_logical_w * 0.5,
                mouse_y: actual_logical_h * 0.35,
                hovered_hit_idx: None,
                active_slider_drag: None,
                side_bar_drag: None,
                last_hover_render_t: std::time::Instant::now(),
                dirty: true,
                nav_pill_y: 0.0,
                nav_pill_target_y: 0.0,
                nav_pill_init: false,
                page_trans_t: 1.0,
                page_trans_dir: 1.0,
                theme_pill_x: 0.0,
                theme_pill_init: false,
                lang_pill_x: 0.0,
                lang_pill_init: false,
            });

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, &mut *win as *mut SettingsWindow as isize);
            win.bring_to_front();
            Ok(win)
        }
    }

    pub fn open_offscreen(initial_section: SettingsSection) -> windows::core::Result<Box<Self>> {
        unsafe {
            let hinst = GetModuleHandleW(None)?;
            let cls = w!("MeNotchRsSettingsClass");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(settings_wnd_proc),
                hInstance: hinst.into(),
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                lpszClassName: cls,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);

            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU;
            let ex_style = WS_EX_NOREDIRECTIONBITMAP;
            let hwnd = CreateWindowExW(
                ex_style,
                cls,
                w!("MeNotch Settings"),
                style,
                0,
                0,
                SETTINGS_W as i32,
                SETTINGS_H as i32,
                None,
                None,
                hinst,
                None,
            )?;
            let dpi = GetDpiForWindow(hwnd).max(96);
            let scale = dpi as f32 / 96.0;
            let mut outer = RECT {
                left: 0,
                top: 0,
                right: (SETTINGS_W as f32 * scale).round() as i32,
                bottom: (SETTINGS_H as f32 * scale).round() as i32,
            };
            let _ = AdjustWindowRectExForDpi(&mut outer, style, false, ex_style, dpi);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                outer.right - outer.left,
                outer.bottom - outer.top,
                SWP_NOZORDER,
            );

            let renderer = D2DRenderer::new(hwnd, SETTINGS_W, SETTINGS_H, scale)?;
            Ok(Box::new(Self {
                hwnd,
                main_hwnd: HWND::default(),
                wake_msg: 0,
                dpi_scale: scale,
                client_w: SETTINGS_W as f32,
                client_h: SETTINGS_H as f32,
                renderer,
                section: initial_section,
                hits: Vec::new(),
                focused_field: None,
                cursor: CursorKind::Arrow,
                closed: false,
                pending_actions: Vec::new(),
                main_scroll: 0.0,
                main_max_scroll: 0.0,
                side_scroll: 0.0,
                side_max_scroll: 0.0,
                mouse_x: SETTINGS_W as f32 * 0.58,
                mouse_y: 165.0,
                hovered_hit_idx: None,
                active_slider_drag: None,
                side_bar_drag: None,
                last_hover_render_t: std::time::Instant::now(),
                dirty: true,
                nav_pill_y: 0.0,
                nav_pill_target_y: 0.0,
                nav_pill_init: false,
                page_trans_t: 1.0,
                page_trans_dir: 1.0,
                theme_pill_x: 0.0,
                theme_pill_init: false,
                lang_pill_x: 0.0,
                lang_pill_init: false,
            }))
        }
    }

    /// Reliably brings Settings above active apps even when invoked from a WS_EX_NOACTIVATE Notch.
    pub fn step_animation(&mut self, state: &AppState, dt: f32) -> bool {
        let mut active = false;
        let k = 1.0 - (-22.0 * dt).exp();

        if self.nav_pill_init {
            let dy = self.nav_pill_target_y - self.nav_pill_y;
            if dy.abs() > 0.25 {
                self.nav_pill_y += dy * k;
                active = true;
            } else {
                self.nav_pill_y = self.nav_pill_target_y;
            }
        }
        if self.page_trans_t < 1.0 {
            self.page_trans_t = (self.page_trans_t + dt * 5.2).min(1.0);
            active = true;
        }
        let theme_box_w = SIDEBAR_W - 28.0;
        let half = (theme_box_w - 6.0) * 0.5;
        let theme_target_x = if !state.config.settings_light_theme { 17.0 } else { 17.0 + half };
        if self.theme_pill_init {
            let dx = theme_target_x - self.theme_pill_x;
            if dx.abs() > 0.25 {
                self.theme_pill_x += dx * k;
                active = true;
            } else {
                self.theme_pill_x = theme_target_x;
            }
        }
        let seg_w = (theme_box_w - 6.0) / 5.0;
        let lang_idx = AppLanguage::ALL.iter().position(|&l| l == state.config.language).unwrap_or(0);
        let lang_target_x = 17.0 + (lang_idx as f32) * seg_w;
        if self.lang_pill_init {
            let dx = lang_target_x - self.lang_pill_x;
            if dx.abs() > 0.25 {
                self.lang_pill_x += dx * k;
                active = true;
            } else {
                self.lang_pill_x = lang_target_x;
            }
        }
        active
    }

    pub fn bring_to_front(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_RESTORE);
            let _ = ShowWindow(self.hwnd, SW_SHOW);
            let _ = SetWindowPos(self.hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
            let _ = SetWindowPos(self.hwnd, HWND_NOTOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
            let _ = BringWindowToTop(self.hwnd);
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    pub fn focus(&self) {
        self.bring_to_front();
    }

    fn is_hovered(&self, r: Rect) -> bool {
        r.contains(self.mouse_x, self.mouse_y)
    }

    fn draw_card(&self, r: Rect, rad: f32, pal: &Palette, border_override: Option<Rgba>, hoverable: bool) {
        let hov = hoverable && self.is_hovered(r);
        if pal.light {
            // Crisp two-layer Porcelain Studio elevation shadow under cards
            self.renderer.fill_round_rect(
                Rect::new(r.x, r.y + 3.0, r.w, r.h),
                rad,
                Rgba::new(0.05, 0.08, 0.16, 0.032),
            );
            self.renderer.fill_round_rect(
                Rect::new(r.x, r.y + 1.2, r.w, r.h),
                rad,
                Rgba::new(0.05, 0.08, 0.16, 0.052),
            );
        }
        self.renderer.fill_round_rect(r, rad, if hov { pal.card_hover } else { pal.card });
        let bc = border_override.unwrap_or(if hov {
            if pal.light { Rgba::new(0.05, 0.08, 0.18, 0.24) } else { pal.white.with_alpha(0.22) }
        } else {
            pal.card_border
        });
        self.renderer.stroke_round_rect(r, rad, bc, if border_override.is_some() { 1.6 } else { 1.0 });
        if !pal.light && r.w > rad * 2.0 + 16.0 {
            self.renderer.draw_line(r.x + rad, r.y + 0.8, r.right() - rad, r.y + 0.8, pal.specular, 0.9);
        }
    }

    pub fn render(&mut self, state: &AppState, capture_path: Option<&std::path::Path>) {
        self.hits.clear();
        self.dirty = false;
        self.renderer.language = state.config.language;
        let pal = theme_palette(state.config.settings_light_theme);
        let glow = state.config.resolve_glow_palette();
        let accent = glow[0];
        let emerald = Rgba::from_hex("#10b981").unwrap();
        let rose = Rgba::from_hex("#f43f5e").unwrap();
        let sky = Rgba::from_hex("#38bdf8").unwrap();
        let amber = Rgba::from_hex("#f59e0b").unwrap();

        let w = self.client_w;
        let h = self.client_h;

        self.renderer.begin_frame();
        self.renderer.fill_round_rect(Rect::new(0.0, 0.0, w, h), 0.0, pal.bg);

        // App Background seamlessly painted across Settings canvas (Cat Aurora / Starfield / Aurora / Cyber / Custom Image)
        let settings_bg_op = ((state.config.background_opacity as f32) * 0.72).round() as u8;
        self.renderer.draw_app_background(
            Rect::new(SIDEBAR_W, 0.0, w - SIDEBAR_W, h),
            None,
            state.config.app_background,
            &state.config.custom_wallpaper_path,
            settings_bg_op,
            glow,
            0.65,
            pal.light,
        );

        // Subtle atmospheric radial spotlight tying Settings canvas harmoniously to Notch's active color!
        if let Ok(spot) = self.renderer.radial_gradient_brush(
            (w - 110.0, 48.0),
            380.0,
            240.0,
            &[
                (0.0, accent.with_alpha(if pal.light { 0.07 } else { 0.09 })),
                (0.55, glow[1].with_alpha(if pal.light { 0.025 } else { 0.035 })),
                (1.0, Rgba::new(0.0, 0.0, 0.0, 0.0)),
            ],
        ) {
            unsafe {
                self.renderer.ctx.FillRectangle(&crate::render::d2d::to_rect(Rect::new(SIDEBAR_W, 0.0, w - SIDEBAR_W, h)), &spot);
            }
        }

        // Sidebar panel
        self.renderer.fill_round_rect(Rect::new(0.0, 0.0, SIDEBAR_W, h), 0.0, pal.sidebar);
        self.renderer.draw_line(SIDEBAR_W, 0.0, SIDEBAR_W, h, pal.divider, 1.0);

        // =====================================================================
        // BRAND HEADER (Top of Sidebar — MeNotch + Mẻ)
        // =====================================================================
        let badge = Rect::new(16.0, 14.0, 40.0, 40.0);
        self.renderer.fill_round_rect(badge, 12.0, Rgba::from_hex("#090e1c").unwrap());
        self.renderer.stroke_round_rect(badge, 12.0, accent.with_alpha(0.45), 1.0);
        draw_me_mascot(&self.renderer, badge.x + 20.0, badge.y + 20.0, MascotSize::Xs, &state.config, accent, 0.2, 0.0, 0.0, false, false, 0.0);
        self.renderer.draw_text("MeNotch", Rect::new(66.0, 14.0, 150.0, 22.0), 16.5, 700, pal.ink, 0, false);
        self.renderer.draw_text("Linh vật Mẻ · v1.1.0", Rect::new(66.0, 36.0, 150.0, 16.0), 10.5, 500, pal.muted, 0, false);

        // =====================================================================
        // GROUPED SCROLLABLE SIDEBAR (with crisp left accent pill & hover lift)
        // =====================================================================
        let footer_h = 178.0;
        let nav_clip = Rect::new(0.0, 64.0, SIDEBAR_W - 1.0, (h - 64.0 - footer_h).max(120.0));
        let groups: &[(&str, &[(SettingsSection, &str, &str)])] = &[
            (
                "NOTCH & HIỂN THỊ",
                &[
                    (SettingsSection::Colors, "palette", "Màu sắc & Hào quang"),
                    (SettingsSection::ShapeSize, "layout", "Kiểu dáng & Kích thước"),
                    (SettingsSection::Mascot, "cat", "Linh vật Mẻ"),
                    (SettingsSection::PinnedTabs, "grid", "Ghim tab lên Notch"),
                ],
            ),
            (
                "THÔNG BÁO & ÂM THANH",
                &[
                    (SettingsSection::Notifications, "bell", "Thông báo đa nguồn"),
                    (SettingsSection::AudioSound, "headphones", "Loa, Mic & Âm nền"),
                ],
            ),
            (
                "AI & CÔNG CỤ",
                &[
                    (SettingsSection::AiHub, "key", "Chat AI & API Keys"),
                    (SettingsSection::Capture, "video", "Quay / Chụp màn hình"),
                    (SettingsSection::Agents, "bot", "AI Coding Agents"),
                ],
            ),
            (
                "BẢO MẬT & HỆ THỐNG",
                &[
                    (SettingsSection::System, "shield", "Bảo mật & Hiệu năng"),
                    (SettingsSection::About, "info", "Giới thiệu & Phím tắt"),
                ],
            ),
        ];

        self.renderer.push_clip(nav_clip);
        // Compute active item Y first so the shared gliding pill renders cleanly BEHIND text/icons!
        let mut scan_y = nav_clip.y + 4.0 - self.side_scroll;
        for (_, items) in groups {
            scan_y += 18.0;
            for &(sec, _, _) in *items {
                if self.section == sec {
                    self.nav_pill_target_y = scan_y;
                    if !self.nav_pill_init {
                        self.nav_pill_y = scan_y;
                        self.nav_pill_init = true;
                    }
                }
                scan_y += 31.0;
            }
            scan_y += 7.0;
        }
        if self.nav_pill_init {
            let pr = Rect::new(12.0, self.nav_pill_y, SIDEBAR_W - 24.0, 29.0);
            if pr.bottom() >= nav_clip.y && pr.y <= nav_clip.bottom() {
                self.renderer.fill_round_rect(
                    pr,
                    9.0,
                    if pal.light { accent.with_alpha(0.14) } else { pal.white.with_alpha(0.11) },
                );
                self.renderer.stroke_round_rect(
                    pr,
                    9.0,
                    if pal.light { accent.with_alpha(0.38) } else { pal.white.with_alpha(0.15) },
                    1.0,
                );
                // Crisp glowing vertical accent bar gliding along with the active pill!
                self.renderer.fill_round_rect(Rect::new(pr.x + 2.5, pr.y + 6.0, 3.0, pr.h - 12.0), 1.5, accent);
            }
        }

        let mut ny = nav_clip.y + 4.0 - self.side_scroll;
        for (g_title, items) in groups {
            if ny + 15.0 >= nav_clip.y && ny <= nav_clip.bottom() {
                self.renderer.draw_text(g_title, Rect::new(18.0, ny, SIDEBAR_W - 32.0, 15.0), 9.2, 700, pal.muted.with_alpha(0.68), 0, false);
            }
            ny += 18.0;
            for &(sec, ico, label) in *items {
                let r = Rect::new(12.0, ny, SIDEBAR_W - 24.0, 29.0);
                if r.bottom() >= nav_clip.y && r.y <= nav_clip.bottom() {
                    let active = self.section == sec;
                    let hov = self.is_hovered(r);
                    if !active && hov {
                        self.renderer.fill_round_rect(r, 9.0, pal.pill_bg);
                    }
                    draw_icon(&self.renderer, ico, r.x + 17.0, r.y + 14.5, 13.0, if active { accent } else if hov { pal.ink } else { pal.muted });
                    self.renderer.draw_text(label, Rect::new(r.x + 32.0, r.y, r.w - 38.0, r.h), 11.5, if active { 700 } else { 500 }, if active || hov { pal.ink } else { pal.muted }, 0, false);
                    let hit_y = r.y.max(nav_clip.y);
                    let hit_b = r.bottom().min(nav_clip.bottom());
                    if hit_b > hit_y + 2.0 {
                        self.hits.push(SettingsHit {
                            rect: Rect::new(r.x, hit_y, r.w, hit_b - hit_y),
                            action: SettingsAction::SelectSection(sec),
                            cursor: CursorKind::Hand,
                        });
                    }
                }
                ny += 31.0;
            }
            ny += 7.0;
        }
        let total_side_h = (ny + self.side_scroll) - nav_clip.y + 8.0;
        self.side_max_scroll = (total_side_h - nav_clip.h).max(0.0);
        self.side_scroll = self.side_scroll.clamp(0.0, self.side_max_scroll);
        self.renderer.pop_clip();

        // Crisp interactive draggable vertical scrollbar on sidebar when overflowing!
        if self.side_max_scroll > 1.0 {
            let track_y = nav_clip.y + 6.0;
            let track_h = (nav_clip.h - 12.0).max(40.0);
            let track_hit = Rect::new(SIDEBAR_W - 12.0, track_y, 10.0, track_h);
            let is_bar_hov = self.is_hovered(track_hit) || self.side_bar_drag.is_some();
            let bar_w = if is_bar_hov { 5.5 } else { 4.0 };
            let bar_x = SIDEBAR_W - 4.0 - bar_w;
            let track_vis = Rect::new(bar_x, track_y, bar_w, track_h);

            let thumb_ratio = (nav_clip.h / total_side_h).clamp(0.22, 0.85);
            let thumb_h = (track_h * thumb_ratio).max(28.0);
            let travel = (track_h - thumb_h).max(1.0);
            let ratio = (self.side_scroll / self.side_max_scroll).clamp(0.0, 1.0);
            let thumb_y = track_y + ratio * travel;
            let thumb_vis = Rect::new(bar_x, thumb_y, bar_w, thumb_h);

            self.renderer.fill_round_rect(
                track_vis,
                bar_w * 0.5,
                if pal.light {
                    Rgba::new(0.05, 0.08, 0.18, if is_bar_hov { 0.12 } else { 0.07 })
                } else {
                    pal.white.with_alpha(if is_bar_hov { 0.14 } else { 0.08 })
                },
            );
            let thumb_col = if self.side_bar_drag.is_some() {
                accent
            } else if is_bar_hov {
                if pal.light { Rgba::new(0.05, 0.08, 0.18, 0.45) } else { pal.white.with_alpha(0.62) }
            } else {
                if pal.light { Rgba::new(0.05, 0.08, 0.18, 0.28) } else { pal.white.with_alpha(0.34) }
            };
            self.renderer.fill_round_rect(thumb_vis, bar_w * 0.5, thumb_col);

            self.hits.push(SettingsHit {
                rect: track_hit,
                action: SettingsAction::SideScrollbar,
                cursor: CursorKind::Hand,
            });
        }

        // =====================================================================
        // SIDEBAR FOOTER (Guaranteed 100% visible with generous bottom margin!)
        // =====================================================================
        let fy = h - footer_h;
        self.renderer.draw_line(14.0, fy, SIDEBAR_W - 14.0, fy, pal.divider, 1.0);

        let theme_box = Rect::new(14.0, fy + 10.0, SIDEBAR_W - 28.0, 32.0);
        self.renderer.fill_round_rect(theme_box, 10.0, pal.pill_bg);
        let half = (theme_box.w - 6.0) * 0.5;
        let dark_r = Rect::new(theme_box.x + 3.0, theme_box.y + 3.0, half, 26.0);
        let light_r = Rect::new(dark_r.right(), theme_box.y + 3.0, half, 26.0);
        let theme_target_x = if !pal.light { dark_r.x } else { light_r.x };
        if !self.theme_pill_init {
            self.theme_pill_x = theme_target_x;
            self.theme_pill_init = true;
        }
        let th_pill = Rect::new(self.theme_pill_x, theme_box.y + 3.0, half, 26.0);
        if pal.light {
            self.renderer.fill_round_rect(Rect::new(th_pill.x, th_pill.y + 1.2, th_pill.w, th_pill.h), 8.0, Rgba::new(0.05, 0.08, 0.16, 0.08));
            self.renderer.fill_round_rect(th_pill, 8.0, pal.white);
            self.renderer.stroke_round_rect(th_pill, 8.0, Rgba::new(0.05, 0.08, 0.18, 0.14), 0.9);
        } else {
            self.renderer.fill_round_rect(th_pill, 8.0, pal.white);
            self.renderer.stroke_round_rect(th_pill, 8.0, pal.white.with_alpha(0.45), 0.9);
        }
        draw_icon(&self.renderer, "moon", dark_r.x + 28.0, dark_r.y + 13.0, 11.5, if !pal.light { pal.dark_ink } else { pal.muted });
        self.renderer.draw_text("Tối", Rect::new(dark_r.x + 38.0, dark_r.y, 40.0, 26.0), 11.5, if !pal.light { 700 } else { 500 }, if !pal.light { pal.dark_ink } else { pal.muted }, 0, false);
        draw_icon(&self.renderer, "sun", light_r.x + 24.0, light_r.y + 13.0, 11.5, if pal.light { pal.dark_ink } else { pal.muted });
        self.renderer.draw_text("Sáng", Rect::new(light_r.x + 34.0, light_r.y, 44.0, 26.0), 11.5, if pal.light { 700 } else { 500 }, if pal.light { pal.dark_ink } else { pal.muted }, 0, false);
        self.hits.push(SettingsHit { rect: dark_r, action: SettingsAction::ToggleLightTheme(false), cursor: CursorKind::Hand });
        self.hits.push(SettingsHit { rect: light_r, action: SettingsAction::ToggleLightTheme(true), cursor: CursorKind::Hand });

        // Clean cohesive 5-language switcher row matching Tối | Sáng pill design language
        self.renderer.draw_text("Ngôn ngữ", Rect::new(16.0, fy + 48.0, 90.0, 14.0), 9.4, 700, pal.muted.with_alpha(0.76), 0, false);
        let lang_box = Rect::new(14.0, fy + 64.0, SIDEBAR_W - 28.0, 28.0);
        self.renderer.fill_round_rect(lang_box, 9.0, pal.pill_bg);
        let seg_w = (lang_box.w - 6.0) / 5.0;
        let lang_idx = AppLanguage::ALL.iter().position(|&l| l == state.config.language).unwrap_or(0);
        let lang_target_x = lang_box.x + 3.0 + (lang_idx as f32) * seg_w;
        if !self.lang_pill_init {
            self.lang_pill_x = lang_target_x;
            self.lang_pill_init = true;
        }
        let lp_r = Rect::new(self.lang_pill_x, lang_box.y + 3.0, seg_w, 22.0);
        if pal.light {
            self.renderer.fill_round_rect(Rect::new(lp_r.x, lp_r.y + 1.0, lp_r.w, lp_r.h), 7.0, Rgba::new(0.05, 0.08, 0.16, 0.08));
            self.renderer.fill_round_rect(lp_r, 7.0, pal.white);
            self.renderer.stroke_round_rect(lp_r, 7.0, Rgba::new(0.05, 0.08, 0.18, 0.14), 0.9);
        } else {
            self.renderer.fill_round_rect(lp_r, 7.0, pal.white);
        }
        for (i, &lang) in AppLanguage::ALL.iter().enumerate() {
            let sr = Rect::new(lang_box.x + 3.0 + (i as f32) * seg_w, lang_box.y + 3.0, seg_w, 22.0);
            let active = state.config.language == lang;
            let hov = self.is_hovered(sr);
            if !active && hov {
                self.renderer.fill_round_rect(sr, 7.0, pal.pill_hover);
            }
            self.renderer.draw_text(
                lang.code(),
                sr,
                9.8,
                if active { 800 } else { 600 },
                if active { pal.dark_ink } else if hov { pal.ink } else { pal.muted },
                1,
                false,
            );
            self.hits.push(SettingsHit {
                rect: sr,
                action: SettingsAction::SetLanguage(lang),
                cursor: CursorKind::Hand,
            });
        }

        let chip_lbl = if state.stats.cpu_name.is_empty() {
            "Hệ thống".to_string()
        } else {
            state.stats.cpu_name.clone()
        };
        self.renderer.draw_text(&chip_lbl, Rect::new(14.0, fy + 100.0, 96.0, 18.0), 9.8, 600, pal.muted, 0, false);
        let sys_txt = format!("Pin {}% · CPU {}%", state.stats.battery_percent, state.stats.cpu_percent);
        self.renderer.draw_text(&sys_txt, Rect::new(112.0, fy + 100.0, SIDEBAR_W - 126.0, 18.0), 10.5, 700, emerald, 2, false);

        let exit_r = Rect::new(14.0, h - 48.0, SIDEBAR_W - 28.0, 34.0);
        let exit_hov = self.is_hovered(exit_r);
        self.renderer.fill_round_rect(exit_r, 10.0, rose.with_alpha(if exit_hov { 0.24 } else { 0.14 }));
        self.renderer.stroke_round_rect(exit_r, 10.0, rose.with_alpha(if exit_hov { 0.60 } else { 0.38 }), 1.0);
        draw_icon(&self.renderer, "exit", exit_r.x + 48.0, exit_r.y + 17.0, 12.5, rose);
        self.renderer.draw_text("Thoát MeNotch", Rect::new(exit_r.x + 60.0, exit_r.y, 124.0, 34.0), 11.5, 700, rose, 0, false);
        self.hits.push(SettingsHit { rect: exit_r, action: SettingsAction::ExitApp, cursor: CursorKind::Hand });

        // =====================================================================
        // MAIN SCROLLABLE CONTENT PANE (generous padding, zero edge clipping!)
        // =====================================================================
        let main_clip = Rect::new(SIDEBAR_W + 1.0, 0.0, (w - SIDEBAR_W - 1.0).max(200.0), h);
        // Smooth cubic ease-out vertical slide & opacity fade when switching Settings sections!
        let t_raw = self.page_trans_t.clamp(0.0, 1.0);
        let t_ease = 1.0 - (1.0 - t_raw).powi(3);
        let slide_dy = (1.0 - t_ease) * 16.0 * self.page_trans_dir;
        let pane = Rect::new(SIDEBAR_W + 28.0, 22.0 + slide_dy, (w - SIDEBAR_W - 58.0).max(200.0), (h - 44.0).max(200.0));
        self.renderer.push_clip(main_clip);
        let mut page_layer_pushed = false;
        let mut page_layer_params: Option<windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS1> = None;
        if t_raw < 0.99 {
            unsafe {
                let params = windows::Win32::Graphics::Direct2D::D2D1_LAYER_PARAMETERS1 {
                    contentBounds: crate::render::d2d::to_rect(main_clip),
                    geometricMask: std::mem::ManuallyDrop::new(None::<windows::Win32::Graphics::Direct2D::ID2D1Geometry>),
                    maskAntialiasMode: windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
                    maskTransform: windows::Foundation::Numerics::Matrix3x2::identity(),
                    opacity: (0.20 + 0.80 * t_ease).clamp(0.0, 1.0),
                    opacityBrush: std::mem::ManuallyDrop::new(None::<windows::Win32::Graphics::Direct2D::ID2D1Brush>),
                    layerOptions: windows::Win32::Graphics::Direct2D::D2D1_LAYER_OPTIONS1_NONE,
                };
                self.renderer.ctx.PushLayer(&params, None);
                page_layer_params = Some(params);
                page_layer_pushed = true;
            }
        }

        let start_y = pane.y - self.main_scroll;
        let end_y = match self.section {
            SettingsSection::Colors => self.draw_colors(state, pane, start_y, &pal, accent, glow),
            SettingsSection::ShapeSize => self.draw_shape_size(state, pane, start_y, &pal, accent),
            SettingsSection::Mascot => self.draw_mascot_studio(state, pane, start_y, &pal, accent),
            SettingsSection::PinnedTabs => self.draw_pinned_tabs(state, pane, start_y, &pal, accent, emerald),
            SettingsSection::Notifications => self.draw_notifications(state, pane, start_y, &pal, accent, emerald, amber),
            SettingsSection::AudioSound => self.draw_audio_sound(state, pane, start_y, &pal, sky),
            SettingsSection::AiHub => self.draw_ai_hub(state, pane, start_y, &pal, accent, emerald),
            SettingsSection::Capture => self.draw_capture(state, pane, start_y, &pal, accent, emerald, rose, sky),
            SettingsSection::Agents => self.draw_agents_settings(state, pane, start_y, &pal, emerald),
            SettingsSection::System => self.draw_system(state, pane, start_y, &pal, accent, emerald, amber),
            SettingsSection::About => self.draw_about(state, pane, start_y, &pal, accent, emerald, sky),
        };

        if page_layer_pushed {
            unsafe {
                self.renderer.ctx.PopLayer();
            }
            drop(page_layer_params);
        }

        let content_h = (end_y - start_y) + 46.0;
        self.main_max_scroll = (content_h - (h - 24.0)).max(0.0);
        self.main_scroll = self.main_scroll.clamp(0.0, self.main_max_scroll);

        if self.main_max_scroll > 4.0 {
            let track_h = h - 24.0;
            let thumb_h = ((h / content_h) * track_h).clamp(32.0, track_h * 0.72);
            let frac = self.main_scroll / self.main_max_scroll;
            let thumb_y = 12.0 + frac * (track_h - thumb_h);
            self.renderer.fill_round_rect(Rect::new(w - 8.0, thumb_y, 4.0, thumb_h), 2.0, pal.muted.with_alpha(0.36));
        }

        self.renderer.pop_clip();

        if let Some(path) = capture_path {
            let _ = self.renderer.end_frame_and_capture(path, None);
        } else {
            let _ = self.renderer.end_frame();
        }
    }

    fn pill(&mut self, r: Rect, label: &str, active: bool, pal: &Palette, accent: Rgba, action: SettingsAction) {
        let hov = self.is_hovered(r);
        self.renderer.fill_round_rect(
            r,
            9.0,
            if active {
                accent.with_alpha(if pal.light { 0.19 } else { 0.28 })
            } else if hov {
                pal.pill_hover
            } else {
                pal.pill_bg
            },
        );
        self.renderer.stroke_round_rect(
            r,
            9.0,
            if active { accent.with_alpha(0.84) } else if hov { accent.with_alpha(0.38) } else { pal.card_border },
            if active { 1.2 } else { 1.0 },
        );
        self.renderer.draw_text(label, r, 11.0, if active { 700 } else { 500 }, if active || hov { pal.ink } else { pal.muted }, 1, false);
        self.hits.push(SettingsHit { rect: r, action, cursor: CursorKind::Hand });
    }

    fn text_box(&mut self, state: &AppState, r: Rect, field: InputFieldId, placeholder: &str, masked: bool, pal: &Palette, accent: Rgba) {
        let focused = self.focused_field.as_ref() == Some(&field);
        self.renderer.fill_round_rect(r, 9.0, if focused { pal.pill_hover } else { pal.pill_bg });
        self.renderer.stroke_round_rect(r, 9.0, if focused { accent } else { pal.card_border }, if focused { 1.4 } else { 1.0 });
        let buf = state.input_text(&field);
        let shown = if buf.is_empty() {
            placeholder.to_string()
        } else if masked {
            "•".repeat(buf.chars().count().min(38))
        } else {
            buf.to_string()
        };
        let inner = r.inset(10.0, 0.0);
        self.renderer.draw_text(&shown, inner, 10.8, 400, if buf.is_empty() { pal.muted } else { pal.ink }, 0, false);
        if focused {
            let cx = if buf.is_empty() {
                inner.x
            } else {
                inner.x + self.renderer.measure_text_width(&shown, 10.8, 400).min(inner.w - 2.0) + 1.0
            };
            self.renderer.draw_line(cx, r.y + 6.0, cx, r.bottom() - 6.0, accent, 1.5);
        }
        self.hits.push(SettingsHit {
            rect: r,
            action: SettingsAction::FocusTextField(field),
            cursor: CursorKind::IBeam,
        });
    }

    fn icon_toggle_row(
        &mut self,
        y: f32,
        area: Rect,
        icon: &str,
        icon_col: Rgba,
        title: &str,
        desc: &str,
        on: bool,
        pal: &Palette,
        accent: Rgba,
        action: SettingsAction,
    ) -> f32 {
        let card = Rect::new(area.x, y, area.w, 56.0);
        self.draw_card(card, 12.0, pal, None, true);

        let ib = Rect::new(card.x + 12.0, card.y + 13.0, 30.0, 30.0);
        self.renderer.fill_round_rect(ib, 8.0, icon_col.with_alpha(0.16));
        draw_icon(&self.renderer, icon, ib.x + 15.0, ib.y + 15.0, 14.0, icon_col);

        self.renderer.draw_text(title, Rect::new(ib.right() + 12.0, card.y + 9.0, card.w - 120.0, 19.0), 12.5, 600, pal.ink, 0, false);
        self.renderer.draw_text(desc, Rect::new(ib.right() + 12.0, card.y + 29.0, card.w - 120.0, 18.0), 10.5, 400, pal.muted, 0, false);

        let sw = Rect::new(card.right() - 56.0, card.y + 16.0, 42.0, 24.0);
        self.renderer.fill_round_rect(sw, 12.0, if on { accent } else { Rgba::new(0.45, 0.50, 0.58, 0.38) });
        let kx = if on { sw.right() - 12.0 } else { sw.x + 12.0 };
        self.renderer.fill_circle(kx, sw.y + 12.0, 9.0, pal.white);
        self.hits.push(SettingsHit { rect: card, action, cursor: CursorKind::Hand });
        y + 64.0
    }

    // =========================================================================
    // SECTION 0: MÀU SẮC & HÀO QUANG
    // =========================================================================
    fn draw_colors(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, glow: [Rgba; 3]) -> f32 {
        self.renderer.draw_text("Màu sắc & Hào quang đáy dâng", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("Chọn dải sáng nền dâng từ đáy Notch và cường độ hào quang theo phong cách riêng.", Rect::new(area.x, y + 26.0, area.w, 18.0), 11.5, 400, pal.muted, 0, false);
        y += 54.0;

        let stage = Rect::new(area.x, y, area.w, 114.0);
        self.renderer.fill_round_rect(stage, 16.0, Rgba::from_hex("#0d1322").unwrap());
        self.renderer.stroke_round_rect(stage, 16.0, pal.card_border, 1.0);
        let prev_w = 340.0;
        let prev_h = 74.0;
        let prev_r = Rect::new(stage.x + (stage.w - prev_w) * 0.5, stage.y + if state.config.notch_style == NotchStyle::Floating { 16.0 } else { 0.0 }, prev_w, prev_h);
        if state.config.notch_style == NotchStyle::Classic {
            self.renderer.draw_classic_ears(prev_r, 14.0, Rgba::new(0.0, 0.0, 0.0, 1.0));
        }
        if let Ok(geom) = self.renderer.build_notch_body_geometry(prev_r, if state.config.notch_style == NotchStyle::Floating { 20.0 } else { 0.0 }, 20.0) {
            unsafe { self.renderer.ctx.FillGeometry(&geom, self.renderer.brush(Rgba::new(0.01, 0.015, 0.03, 1.0)), None); }
            self.renderer.draw_app_background(
                prev_r,
                Some(&geom),
                state.config.app_background,
                &state.config.custom_wallpaper_path,
                state.config.background_opacity,
                glow,
                0.65,
                false,
            );
            self.renderer.draw_ambient_wave(prev_r, &geom, glow, state.config.glow_intensity as f32 / 100.0, 0.65, true);
            unsafe { self.renderer.ctx.DrawGeometry(&geom, self.renderer.brush(pal.white.with_alpha(0.12)), 1.0, None); }
        }
        draw_me_mascot(&self.renderer, prev_r.x + 34.0, prev_r.y + 24.0, MascotSize::Xs, &state.config, accent, 0.25, 0.0, 0.0, false, false, 0.0);
        self.renderer.draw_text("MeNotch · Xem trước trực tiếp", Rect::new(prev_r.x + 62.0, prev_r.y + 14.0, 210.0, 20.0), 11.5, 700, pal.white, 0, false);
        self.renderer.draw_text(&format!("Hào quang {}%", state.config.glow_intensity), Rect::new(prev_r.x + 62.0, prev_r.y + 38.0, 210.0, 18.0), 10.5, 500, pal.white.with_alpha(0.70), 0, false);
        y += 128.0;

        self.renderer.draw_text("Bộ màu thiết kế sẵn", Rect::new(area.x, y, 220.0, 18.0), 12.5, 700, pal.ink, 0, false);
        y += 24.0;
        let gap = 10.0;
        let cw = (area.w - gap * 3.0) / 4.0;
        let ch = 64.0;
        for (idx, p) in COLOR_PRESETS.iter().enumerate() {
            let r = idx / 4;
            let c = idx % 4;
            let cr = Rect::new(area.x + (c as f32) * (cw + gap), y + (r as f32) * (ch + gap), cw, ch);
            let sel = state.config.color_preset == p.id;
            let c0 = Rgba::from_hex(p.colors[0]).unwrap();
            let c1 = Rgba::from_hex(p.colors[1]).unwrap();
            let c2 = Rgba::from_hex(p.colors[2]).unwrap();
            self.draw_card(cr, 12.0, pal, if sel { Some(c0) } else { None }, true);

            let rib = Rect::new(cr.x + 10.0, cr.y + 10.0, cr.w - 20.0, 20.0);
            unsafe {
                if let Ok(gb) = self.renderer.linear_gradient_brush((rib.x, rib.y), (rib.right(), rib.y), &[(0.0, c0), (0.5, c1), (1.0, c2)]) {
                    let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                        rect: crate::render::d2d::to_rect(rib),
                        radiusX: 7.0,
                        radiusY: 7.0,
                    };
                    self.renderer.ctx.FillRoundedRectangle(&rr, &gb);
                }
            }
            self.renderer.draw_text(p.name_vi, Rect::new(cr.x + 10.0, cr.bottom() - 24.0, cr.w - 20.0, 18.0), 11.0, if sel { 700 } else { 500 }, pal.ink, 0, false);
            self.hits.push(SettingsHit { rect: cr, action: SettingsAction::SelectColor(p.id.into()), cursor: CursorKind::Hand });
        }
        y += ch * 2.0 + gap + 18.0;

        let gc = Rect::new(area.x, y, area.w, 60.0);
        self.draw_card(gc, 12.0, pal, None, false);
        self.renderer.draw_text(&format!("Cường độ ánh sáng đáy: {}%", state.config.glow_intensity), Rect::new(gc.x + 14.0, gc.y + 10.0, 260.0, 18.0), 12.0, 600, pal.ink, 0, false);
        let bar = Rect::new(gc.x + 14.0, gc.y + 36.0, gc.w - 150.0, 6.0);
        let gfrac = (state.config.glow_intensity as f32 / 100.0).clamp(0.0, 1.0);
        self.renderer.fill_round_rect(bar, 3.0, pal.pill_bg);
        self.renderer.fill_round_rect(Rect::new(bar.x, bar.y, (bar.w * gfrac).max(4.0), 6.0), 3.0, accent);
        let gtx = bar.x + bar.w * gfrac;
        let g_drag = self.active_slider_drag.is_some_and(|d| d.0 == 0);
        self.renderer.fill_circle(gtx, bar.y + 3.0, if g_drag { 8.0 } else { 6.5 }, pal.white);
        self.renderer.stroke_ellipse(gtx, bar.y + 3.0, if g_drag { 8.0 } else { 6.5 }, if g_drag { 8.0 } else { 6.5 }, accent, 1.6);
        self.hits.push(SettingsHit {
            rect: Rect::new(bar.x - 6.0, bar.y - 10.0, bar.w + 12.0, 26.0),
            action: SettingsAction::SetGlowPercent(state.config.glow_intensity),
            cursor: CursorKind::Hand,
        });
        self.pill(Rect::new(gc.right() - 118.0, gc.y + 16.0, 48.0, 28.0), "−15%", false, pal, accent, SettingsAction::AdjustGlow(-15));
        self.pill(Rect::new(gc.right() - 62.0, gc.y + 16.0, 48.0, 28.0), "+15%", false, pal, accent, SettingsAction::AdjustGlow(15));
        y += 74.0;

        // App Background / Wallpaper Studio (applies to BOTH expanded Notch & Settings window!)
        self.renderer.draw_text("Giao diện nền cho App (Notch & Cài đặt)", Rect::new(area.x, y, area.w, 20.0), 12.5, 700, pal.ink, 0, false);
        y += 24.0;
        let bg_gap = 10.0;
        let bg_w = (area.w - bg_gap * 2.0) / 3.0;
        let bg_h = 68.0;
        let custom_sub = if state.config.custom_wallpaper_path.is_empty() {
            "PNG / JPG / WEBP từ máy".to_string()
        } else {
            std::path::Path::new(&state.config.custom_wallpaper_path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Ảnh đã chọn")
                .to_string()
        };
        let bg_items: &[(AppBackground, &str, &str, SettingsAction)] = &[
            (AppBackground::Obsidian, "Đen Tối Giản", "Nền đen obsidian chuẩn mực", SettingsAction::SetAppBackground(AppBackground::Obsidian)),
            (AppBackground::CatAurora, "Đêm Mèo Mẻ", "Nền Mẻ & cực quang tích hợp", SettingsAction::SetAppBackground(AppBackground::CatAurora)),
            (AppBackground::Starfield, "Bầu Trời Sao", "Tinh vân & sao lấp lánh GPU", SettingsAction::SetAppBackground(AppBackground::Starfield)),
            (AppBackground::AuroraWaves, "Sóng Cực Quang", "Dải ánh sáng mềm đồng bộ màu", SettingsAction::SetAppBackground(AppBackground::AuroraWaves)),
            (AppBackground::CyberGrid, "Lưới Cyber", "Đường chân trời neon tối giản", SettingsAction::SetAppBackground(AppBackground::CyberGrid)),
            (AppBackground::CustomImage, "Chọn ảnh từ máy...", &custom_sub, SettingsAction::PickCustomWallpaper),
        ];
        for (idx, (bg_kind, title, sub, act)) in bg_items.iter().enumerate() {
            let r = idx / 3;
            let c = idx % 3;
            let cr = Rect::new(area.x + (c as f32) * (bg_w + bg_gap), y + (r as f32) * (bg_h + bg_gap), bg_w, bg_h);
            let sel = state.config.app_background == *bg_kind;
            let thumb = Rect::new(cr.x + 8.0, cr.y + 8.0, 48.0, cr.h - 16.0);

            if *bg_kind == AppBackground::CustomImage {
                // Freestyle Dashed Dropzone Card — unmistakably distinct from built-in presets!
                let hov = self.is_hovered(cr);
                let fill_c = if sel {
                    accent.with_alpha(if pal.light { 0.08 } else { 0.11 })
                } else if hov {
                    pal.card_hover
                } else {
                    if pal.light { Rgba::new(0.06, 0.09, 0.16, 0.025) } else { Rgba::new(1.0, 1.0, 1.0, 0.024) }
                };
                self.renderer.fill_round_rect(cr, 12.0, fill_c);
                let dash_col = if sel {
                    accent
                } else if hov {
                    accent.with_alpha(0.75)
                } else {
                    pal.muted.with_alpha(0.55)
                };
                self.renderer.stroke_dashed_round_rect(cr, 12.0, dash_col, 1.4);

                if !state.config.custom_wallpaper_path.is_empty() {
                    self.renderer.fill_round_rect(thumb, 8.0, Rgba::from_hex("#090d18").unwrap());
                    self.renderer.draw_app_background(
                        thumb,
                        None,
                        AppBackground::CustomImage,
                        &state.config.custom_wallpaper_path,
                        92,
                        glow,
                        0.65,
                        false,
                    );
                    self.renderer.stroke_round_rect(thumb, 8.0, accent.with_alpha(0.60), 1.1);
                } else {
                    // Clean dashed mini upload box with centered glowing "+" icon (never reuses Cat photo!)
                    self.renderer.fill_round_rect(thumb, 9.0, accent.with_alpha(if pal.light { 0.09 } else { 0.10 }));
                    self.renderer.stroke_dashed_round_rect(thumb, 9.0, dash_col, 1.2);
                    draw_icon(&self.renderer, "plus", thumb.x + thumb.w * 0.5, thumb.y + thumb.h * 0.5, 16.0, if sel || hov { accent } else { pal.ink });
                }
            } else {
                self.draw_card(cr, 12.0, pal, if sel { Some(accent) } else { None }, true);
                self.renderer.fill_round_rect(thumb, 8.0, Rgba::from_hex("#090d18").unwrap());
                self.renderer.draw_app_background(
                    thumb,
                    None,
                    *bg_kind,
                    &state.config.custom_wallpaper_path,
                    80,
                    glow,
                    0.65,
                    false,
                );
                self.renderer.stroke_round_rect(thumb, 8.0, pal.white.with_alpha(0.14), 1.0);
            }

            self.renderer.draw_text(title, Rect::new(thumb.right() + 10.0, cr.y + 13.0, cr.w - 72.0, 18.0), 11.5, if sel { 700 } else { 600 }, pal.ink, 0, false);
            self.renderer.draw_text(sub, Rect::new(thumb.right() + 10.0, cr.y + 33.0, cr.w - 72.0, 22.0), 9.8, 400, pal.muted, 0, false);
            self.hits.push(SettingsHit { rect: cr, action: act.clone(), cursor: CursorKind::Hand });
        }
        y += bg_h * 2.0 + bg_gap + 12.0;

        let op_c = Rect::new(area.x, y, area.w, 56.0);
        self.draw_card(op_c, 12.0, pal, None, false);
        self.renderer.draw_text(&format!("Độ rõ hình nền App: {}%", state.config.background_opacity), Rect::new(op_c.x + 14.0, op_c.y + 9.0, 260.0, 18.0), 12.0, 600, pal.ink, 0, false);
        let obar = Rect::new(op_c.x + 14.0, op_c.y + 34.0, op_c.w - 150.0, 6.0);
        let ofrac = ((state.config.background_opacity as f32 - 15.0) / 70.0).clamp(0.0, 1.0);
        self.renderer.fill_round_rect(obar, 3.0, pal.pill_bg);
        self.renderer.fill_round_rect(Rect::new(obar.x, obar.y, (obar.w * ofrac).max(6.0), 6.0), 3.0, accent);
        let otx = obar.x + obar.w * ofrac;
        let o_drag = self.active_slider_drag.is_some_and(|d| d.0 == 1);
        self.renderer.fill_circle(otx, obar.y + 3.0, if o_drag { 8.0 } else { 6.5 }, pal.white);
        self.renderer.stroke_ellipse(otx, obar.y + 3.0, if o_drag { 8.0 } else { 6.5 }, if o_drag { 8.0 } else { 6.5 }, accent, 1.6);
        self.hits.push(SettingsHit {
            rect: Rect::new(obar.x - 6.0, obar.y - 10.0, obar.w + 12.0, 26.0),
            action: SettingsAction::SetBackgroundOpacityPercent(state.config.background_opacity),
            cursor: CursorKind::Hand,
        });
        self.pill(Rect::new(op_c.right() - 118.0, op_c.y + 14.0, 48.0, 28.0), "−10%", false, pal, accent, SettingsAction::AdjustBackgroundOpacity(-10));
        self.pill(Rect::new(op_c.right() - 62.0, op_c.y + 14.0, 48.0, 28.0), "+10%", false, pal, accent, SettingsAction::AdjustBackgroundOpacity(10));
        y += 66.0;

        self.icon_toggle_row(y, area, "music", accent, "Hào quang động theo ảnh bìa nhạc", "Tự động trích xuất màu chủ đạo của bài hát đang phát để nhuộm ánh sáng đáy", state.config.dynamic_album_aura, pal, accent, SettingsAction::ToggleDynamicAura)
    }

    // =========================================================================
    // SECTION 1: KIỂU DÁNG & KÍCH THƯỚC (Notch cổ điển vs Viên thuốc nổi + 5 Chất liệu + Neo vị trí)
    // =========================================================================
    fn draw_shape_size(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba) -> f32 {
        self.renderer.draw_text("Kiểu dáng & Kích thước", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("Phân biệt rõ rệt giữa Notch cổ điển dính cạnh trên có tai lõm và Viên thuốc nổi tách cạnh bo tròn 4 góc.", Rect::new(area.x, y + 26.0, area.w, 18.0), 11.5, 400, pal.muted, 0, false);
        y += 52.0;

        // 1. HÌNH DÁNG & KIỂU DÁNG (2 large clear preview cards matching user reference!)
        self.renderer.draw_text("HÌNH DÁNG & KIỂU DÁNG", Rect::new(area.x, y, area.w, 16.0), 9.6, 700, pal.muted, 0, false);
        y += 20.0;

        let gap = 12.0;
        let dw = (area.w - gap) * 0.5;
        let dh = 96.0;
        for (i, (st, title, sub)) in [
            (NotchStyle::Classic, "Notch cổ điển", "Dính cạnh trên, có tai lõm"),
            (NotchStyle::Floating, "Viên thuốc nổi", "Tách cạnh trên, bo tròn 4 góc"),
        ]
        .into_iter()
        .enumerate()
        {
            let cr = Rect::new(area.x + (i as f32) * (dw + gap), y, dw, dh);
            let sel = state.config.notch_style == st;
            self.draw_card(cr, 14.0, pal, if sel { Some(accent) } else { None }, true);

            let scr = Rect::new(cr.x + 14.0, cr.y + 14.0, 108.0, 68.0);
            self.renderer.fill_round_rect(scr, 10.0, Rgba::from_hex("#111b2e").unwrap());
            self.renderer.stroke_round_rect(scr, 10.0, pal.white.with_alpha(0.16), 1.0);
            if st == NotchStyle::Classic {
                // Draw TRUE glued-top Notch with visible concave ears in preview!
                let nr = Rect::new(scr.x + 26.0, scr.y + 0.5, 56.0, 17.0);
                if let Ok(g) = self.renderer.build_classic_notch_geometry(nr, 7.0, 6.0) {
                    unsafe {
                        self.renderer.ctx.FillGeometry(&g, self.renderer.brush(Rgba::new(0.0, 0.0, 0.0, 1.0)), None);
                    }
                }
                self.renderer.fill_circle(nr.x + 12.0, nr.y + 8.5, 2.5, accent);
                self.renderer.fill_circle(nr.right() - 12.0, nr.y + 8.5, 2.0, pal.white.with_alpha(0.8));
            } else {
                // Draw TRUE detached Floating Pill hovering 9px down with 4 full rounded corners!
                let pr = Rect::new(scr.x + 22.0, scr.y + 9.0, 64.0, 16.0);
                self.renderer.fill_round_rect(pr, 8.0, Rgba::new(0.0, 0.0, 0.0, 1.0));
                self.renderer.stroke_round_rect(pr, 8.0, pal.white.with_alpha(0.24), 0.9);
                self.renderer.fill_circle(pr.x + 12.0, pr.y + 8.0, 2.5, accent);
                self.renderer.fill_circle(pr.right() - 12.0, pr.y + 8.0, 2.0, pal.white.with_alpha(0.8));
            }
            self.renderer.fill_round_rect(Rect::new(scr.x + 32.0, scr.bottom() - 8.0, 44.0, 3.0), 1.5, pal.white.with_alpha(0.32));

            let tx = scr.right() + 14.0;
            self.renderer.draw_text(title, Rect::new(tx, cr.y + 24.0, cr.right() - tx - 14.0, 22.0), 13.5, 700, pal.ink, 0, false);
            self.renderer.draw_text(sub, Rect::new(tx, cr.y + 47.0, cr.right() - tx - 14.0, 22.0), 11.0, 400, pal.muted, 0, false);
            if sel {
                self.renderer.fill_circle(cr.right() - 13.0, cr.bottom() - 13.0, 4.2, accent);
            }
            self.hits.push(SettingsHit { rect: cr, action: SettingsAction::SetNotchStyle(st), cursor: CursorKind::Hand });
        }
        y += dh + 12.0;

        // 2. 5 CHẤT LIỆU BỀ MẶT (Cổ điển · Khói · Kính mờ · Kính lỏng · Sáng — matching reference screenshot!)
        let surf_card = Rect::new(area.x, y, area.w, 108.0);
        self.draw_card(surf_card, 14.0, pal, None, false);
        let s_gap = 10.0;
        let sw5 = (surf_card.w - 28.0 - s_gap * 4.0) / 5.0;
        let surfaces: &[(NotchSurface, &str, Rgba, Rgba, Rgba, bool)] = &[
            (NotchSurface::Classic, "Cổ điển", Rgba::from_hex("#0b1020").unwrap(), Rgba::from_hex("#050812").unwrap(), Rgba::new(0.0, 0.0, 0.0, 1.0), false),
            (NotchSurface::Smoky, "Khói", Rgba::from_hex("#152c3e").unwrap(), Rgba::from_hex("#0d1524").unwrap(), Rgba::new(0.08, 0.12, 0.18, 0.90), false),
            (NotchSurface::Frosted, "Kính mờ", Rgba::from_hex("#233b6e").unwrap(), Rgba::from_hex("#2b2358").unwrap(), Rgba::new(0.32, 0.42, 0.62, 0.56), false),
            (NotchSurface::Liquid, "Kính lỏng", Rgba::from_hex("#148cb8").unwrap(), Rgba::from_hex("#6a3df0").unwrap(), Rgba::new(0.38, 0.72, 0.92, 0.46), false),
            (NotchSurface::Light, "Sáng", Rgba::from_hex("#f4f7fd").unwrap(), Rgba::from_hex("#dbe5f5").unwrap(), Rgba::new(1.0, 1.0, 1.0, 0.95), true),
        ];
        for (i, &(surf, label, bg_top, bg_bot, notch_col, is_lt)) in surfaces.iter().enumerate() {
            let tx = surf_card.x + 14.0 + (i as f32) * (sw5 + s_gap);
            let tile = Rect::new(tx, surf_card.y + 12.0, sw5, 64.0);
            let sel = state.config.notch_surface == surf;
            unsafe {
                if let Ok(gb) = self.renderer.linear_gradient_brush((tile.x, tile.y), (tile.right(), tile.bottom()), &[(0.0, bg_top), (1.0, bg_bot)]) {
                    let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                        rect: crate::render::d2d::to_rect(tile),
                        radiusX: 11.0,
                        radiusY: 11.0,
                    };
                    self.renderer.ctx.FillRoundedRectangle(&rr, &gb);
                }
            }
            let pill_w = (tile.w * 0.56).clamp(44.0, 74.0);
            if state.config.notch_style == NotchStyle::Floating {
                let pill_r = Rect::new(tile.x + (tile.w - pill_w) * 0.5, tile.y + 7.5, pill_w, 13.5);
                self.renderer.fill_round_rect(pill_r, 6.75, notch_col);
                let rim = if is_lt { Rgba::new(0.08, 0.14, 0.25, 0.14) } else { pal.white.with_alpha(0.22) };
                self.renderer.stroke_round_rect(pill_r, 6.75, rim, 0.85);
                self.renderer.fill_circle(pill_r.x + 9.0, pill_r.y + 6.75, 2.0, if is_lt { Rgba::from_hex("#38bdf8").unwrap() } else { accent });
                self.renderer.fill_circle(pill_r.right() - 9.0, pill_r.y + 6.75, 1.6, if is_lt { Rgba::new(0.1, 0.15, 0.25, 0.55) } else { pal.white.with_alpha(0.72) });
            } else {
                let nr = Rect::new(tile.x + (tile.w - pill_w) * 0.5, tile.y + 0.5, pill_w, 14.0);
                if let Ok(g) = self.renderer.build_classic_notch_geometry(nr, 5.5, 4.8) {
                    unsafe {
                        self.renderer.ctx.FillGeometry(&g, self.renderer.brush(notch_col), None);
                        let rim = if is_lt { Rgba::new(0.08, 0.14, 0.25, 0.14) } else { pal.white.with_alpha(0.18) };
                        self.renderer.ctx.DrawGeometry(&g, self.renderer.brush(rim), 0.75, None);
                    }
                } else {
                    self.renderer.fill_round_rect(nr, 4.5, notch_col);
                }
                self.renderer.fill_circle(nr.x + 10.0, nr.y + 7.0, 2.0, if is_lt { Rgba::from_hex("#38bdf8").unwrap() } else { accent });
                self.renderer.fill_circle(nr.right() - 10.0, nr.y + 7.0, 1.6, if is_lt { Rgba::new(0.1, 0.15, 0.25, 0.55) } else { pal.white.with_alpha(0.72) });
            }
            self.renderer.fill_round_rect(Rect::new(tile.x + tile.w * 0.30, tile.bottom() - 6.0, tile.w * 0.40, 2.4), 1.2, if is_lt { Rgba::new(0.1, 0.15, 0.25, 0.22) } else { pal.white.with_alpha(0.32) });

            let bdr_c = if sel { accent } else if is_lt { Rgba::new(0.1, 0.16, 0.28, 0.16) } else { pal.white.with_alpha(0.14) };
            self.renderer.stroke_round_rect(tile, 11.0, bdr_c, if sel { 2.0 } else { 1.0 });
            if sel {
                self.renderer.fill_circle(tile.right() - 8.0, tile.bottom() - 8.0, 3.5, accent);
            }
            self.renderer.draw_text(label, Rect::new(tx, tile.bottom() + 6.0, sw5, 18.0), 11.0, if sel { 700 } else { 500 }, if sel { pal.ink } else { pal.muted }, 1, false);
            self.hits.push(SettingsHit { rect: Rect::new(tx, tile.y, sw5, 86.0), action: SettingsAction::SetNotchSurface(surf), cursor: CursorKind::Hand });
        }
        y += 122.0;

        // 3. MÀN HÌNH & VỊ TRÍ NEO (Monitor preview + Trái / Giữa / Phải + Clock toggle)
        self.renderer.draw_text("MÀN HÌNH & VỊ TRÍ NEO", Rect::new(area.x, y, area.w, 16.0), 9.6, 700, pal.muted, 0, false);
        y += 20.0;

        let is_floating = state.config.notch_style == NotchStyle::Floating;
        let is_free_pill = state.config.is_free_floating();
        let pos_card_h = 114.0;
        let pos_card = Rect::new(area.x, y, area.w, pos_card_h);
        self.draw_card(pos_card, 14.0, pal, None, false);

        // Mini monitor diagram on left showing live Notch Anchor position (NEVER overlaps "1"!)
        let mon = Rect::new(pos_card.x + 16.0, pos_card.y + (pos_card_h - 74.0) * 0.5 - 3.0, 128.0, 74.0);
        self.renderer.fill_round_rect(mon, 10.0, Rgba::from_hex("#0d1526").unwrap());
        self.renderer.stroke_round_rect(mon, 10.0, accent.with_alpha(0.65), 1.5);
        self.renderer.fill_round_rect(Rect::new(mon.x + 48.0, mon.bottom() + 4.0, 32.0, 4.0), 2.0, accent.with_alpha(0.55));
        let mini_w = 34.0;
        let mini_x = match state.config.notch_anchor {
            NotchAnchor::Left => mon.x + 10.0,
            NotchAnchor::Center => mon.x + (mon.w - mini_w) * 0.5,
            NotchAnchor::Right => mon.right() - mini_w - 10.0,
            NotchAnchor::Free => mon.x + (mon.w - mini_w) * 0.72,
        };
        if is_floating {
            let mini_y = if is_free_pill { mon.y + 11.0 } else { mon.y + 6.0 };
            if is_free_pill {
                // Subtle floating glow halo around the movable mini pill
                self.renderer.stroke_round_rect(Rect::new(mini_x - 3.0, mini_y - 3.0, mini_w + 6.0, 13.0), 6.5, accent.with_alpha(0.45), 1.0);
            }
            self.renderer.fill_round_rect(Rect::new(mini_x, mini_y, mini_w, 7.0), 3.5, accent);
        } else {
            let nr = Rect::new(mini_x, mon.y + 0.5, mini_w, 8.5);
            if let Ok(g) = self.renderer.build_classic_notch_geometry(nr, 3.8, 3.2) {
                unsafe {
                    self.renderer.ctx.FillGeometry(&g, self.renderer.brush(accent), None);
                }
            } else {
                self.renderer.fill_round_rect(nr, 3.0, accent);
            }
        }
        self.renderer.draw_text("1", Rect::new(mon.x, mon.y + 24.0, mon.w, 20.0), 15.0, 700, pal.white, 1, false);
        let main_badge = Rect::new(mon.x + 42.0, mon.y + 46.0, 44.0, 16.0);
        self.renderer.fill_round_rect(main_badge, 8.0, pal.white.with_alpha(0.14));
        self.renderer.draw_text("Chính", main_badge, 9.5, 600, pal.white, 1, false);

        let rx = mon.right() + 18.0;
        let rw = (pos_card.right() - rx - 16.0).max(180.0);
        self.renderer.draw_text("Vị trí neo trên cạnh màn hình", Rect::new(rx, pos_card.y + 18.0, rw, 18.0), 12.5, 700, pal.ink, 0, false);
        let pos_desc = "Neo Notch ở bên trái, chính giữa hoặc bên phải màn hình chính.";
        self.renderer.draw_text(pos_desc, Rect::new(rx, pos_card.y + 38.0, rw, 16.0), 10.5, 400, pal.muted, 0, false);
        let ay_anc = pos_card.y + 64.0;
        let aw3 = (rw - 16.0) / 3.0;
        for (i, (anc, lbl)) in [(NotchAnchor::Left, "Trái"), (NotchAnchor::Center, "Giữa"), (NotchAnchor::Right, "Phải")].into_iter().enumerate() {
            self.pill(
                Rect::new(rx + (i as f32) * (aw3 + 8.0), ay_anc, aw3, 30.0),
                lbl,
                state.config.notch_anchor == anc,
                pal,
                accent,
                SettingsAction::SetNotchAnchor(anc),
            );
        }
        y += pos_card_h + 12.0;

        // Dedicated stand-out card for FREE DRAG mode (Floating Pill only!)
        if is_floating {
            let emerald = Rgba::from_hex("#10b981").unwrap();
            let free_card = Rect::new(area.x, y, area.w, 72.0);
            let hov = self.is_hovered(free_card);
            unsafe {
                let stops = if is_free_pill {
                    [
                        (0.0, accent.with_alpha(if pal.light { 0.16 } else { 0.22 })),
                        (0.55, emerald.with_alpha(if pal.light { 0.08 } else { 0.10 })),
                        (1.0, accent.with_alpha(if pal.light { 0.10 } else { 0.14 })),
                    ]
                } else {
                    [
                        (0.0, accent.with_alpha(if hov { 0.14 } else { 0.08 })),
                        (0.55, accent.with_alpha(if hov { 0.07 } else { 0.04 })),
                        (1.0, Rgba::new(0.10, 0.14, 0.24, if pal.light { 0.04 } else { 0.28 })),
                    ]
                };
                if let Ok(gb) = self.renderer.linear_gradient_brush(
                    (free_card.x, free_card.y),
                    (free_card.right(), free_card.bottom()),
                    &stops,
                ) {
                    let rr = windows::Win32::Graphics::Direct2D::D2D1_ROUNDED_RECT {
                        rect: crate::render::d2d::to_rect(free_card),
                        radiusX: 14.0,
                        radiusY: 14.0,
                    };
                    self.renderer.ctx.FillRoundedRectangle(&rr, &gb);
                }
            }
            let bdr = if is_free_pill {
                accent.with_alpha(0.88)
            } else if hov {
                accent.with_alpha(0.62)
            } else {
                accent.with_alpha(0.38)
            };
            self.renderer.stroke_round_rect(free_card, 14.0, bdr, if is_free_pill { 1.7 } else { 1.2 });

            let ic = Rect::new(free_card.x + 14.0, free_card.y + 16.0, 40.0, 40.0);
            self.renderer.fill_round_rect(ic, 12.0, if is_free_pill { accent } else { accent.with_alpha(0.20) });
            draw_icon(
                &self.renderer,
                "sparkle",
                ic.x + 20.0,
                ic.y + 20.0,
                16.0,
                if is_free_pill { pal.dark_ink } else { accent },
            );

            let tx = ic.right() + 14.0;
            let title_str = "Chế độ Tự do · Kéo thả khắp màn hình";
            let title_w = self.renderer.measure_text_width(title_str, 13.0, 700).ceil() + 4.0;
            self.renderer.draw_text(title_str, Rect::new(tx, free_card.y + 15.0, title_w, 20.0), 13.0, 700, pal.ink, 0, false);

            let badge_col = if is_free_pill { emerald } else { accent };
            let badge_lbl = if is_free_pill { "ĐANG BẬT" } else { "ĐẶC BIỆT" };
            let badge_w = self.renderer.measure_text_width(badge_lbl, 8.8, 800).ceil() + 14.0;
            let badge_r = Rect::new(tx + title_w + 6.0, free_card.y + 16.0, badge_w, 17.0);
            self.renderer.fill_round_rect(badge_r, 8.5, badge_col.with_alpha(0.22));
            self.renderer.stroke_round_rect(badge_r, 8.5, badge_col.with_alpha(0.55), 0.9);
            self.renderer.draw_text(badge_lbl, badge_r, 8.8, 800, badge_col, 1, false);

            let btn_w = 108.0;
            let desc_w = (free_card.right() - btn_w - 28.0 - tx).max(120.0);
            self.renderer.draw_text(
                "Bỏ neo cạnh trên · Tắt thu gọn sợi chỉ · Kéo từ viên thuốc hoặc Header khi mở.",
                Rect::new(tx, free_card.y + 37.0, desc_w, 20.0),
                10.5,
                400,
                pal.muted,
                0,
                false,
            );

            let btn_r = Rect::new(free_card.right() - btn_w - 14.0, free_card.y + 20.0, btn_w, 32.0);
            let next_anc = if is_free_pill { NotchAnchor::Center } else { NotchAnchor::Free };
            self.renderer.fill_round_rect(btn_r, 16.0, if is_free_pill { emerald } else { accent });
            let btn_txt = if is_free_pill { "Đang bật" } else { "Bật Tự do" };
            self.renderer.draw_text(btn_txt, btn_r, 11.0, 700, pal.dark_ink, 1, false);
            self.hits.push(SettingsHit {
                rect: free_card,
                action: SettingsAction::SetNotchAnchor(next_anc),
                cursor: CursorKind::Hand,
            });
            y += 84.0;
        }

        y = self.icon_toggle_row(y, area, "timer", Rgba::from_hex("#38bdf8").unwrap(), "Hiện ngày & đồng hồ trên thanh thu gọn", "Hiển thị thứ, ngày tháng và giờ hiện tại ngay cạnh Mẻ khi thu gọn", state.config.show_clock_in_pill, pal, accent, SettingsAction::ToggleClockInPill);

        let szc = Rect::new(area.x, y, area.w, 152.0);
        self.draw_card(szc, 14.0, pal, None, false);
        self.renderer.draw_text("Kích thước mặc định & Tinh chỉnh chiều dài / chiều rộng (px)", Rect::new(szc.x + 14.0, szc.y + 10.0, szc.w - 28.0, 18.0), 12.0, 700, pal.ink, 0, false);

        let sw4 = (szc.w - 52.0) / 4.0;
        let presets = [
            ("Nhỏ gọn", "440 × 246 px", state.config.notch_size == NotchSize::Compact, SettingsAction::SetNotchSize(NotchSize::Compact)),
            ("Tiêu chuẩn", "564 × 292 px", state.config.notch_size == NotchSize::Standard, SettingsAction::SetNotchSize(NotchSize::Standard)),
            ("Rộng rãi", "654 × 324 px", state.config.notch_size == NotchSize::Wide, SettingsAction::SetNotchSize(NotchSize::Wide)),
            ("Đặt lại px", "Về 0px mặc định", false, SettingsAction::ResetSize),
        ];
        for (i, (title, sub, active, act)) in presets.into_iter().enumerate() {
            let pr = Rect::new(szc.x + 14.0 + (i as f32) * (sw4 + 8.0), szc.y + 34.0, sw4, 42.0);
            let hov = self.is_hovered(pr);
            self.renderer.fill_round_rect(
                pr,
                10.0,
                if active {
                    if pal.light { pal.dark_ink } else { pal.white }
                } else if hov {
                    pal.pill_hover
                } else {
                    pal.pill_bg
                },
            );
            self.renderer.stroke_round_rect(
                pr,
                10.0,
                if active { accent } else if hov { pal.ink.with_alpha(0.32) } else { pal.card_border },
                if active { 1.4 } else { 1.0 },
            );
            let fg_title = if active {
                if pal.light { pal.white } else { pal.dark_ink }
            } else {
                pal.ink
            };
            let fg_sub = if active {
                if pal.light { pal.white.with_alpha(0.76) } else { pal.dark_ink.with_alpha(0.68) }
            } else {
                pal.muted
            };
            self.renderer.draw_text(title, Rect::new(pr.x + 4.0, pr.y + 5.0, pr.w - 8.0, 17.0), 11.2, 700, fg_title, 1, false);
            self.renderer.draw_text(sub, Rect::new(pr.x + 4.0, pr.y + 22.0, pr.w - 8.0, 14.0), 9.4, 600, fg_sub, 1, false);
            self.hits.push(SettingsHit { rect: pr, action: act, cursor: CursorKind::Hand });
        }

        let aw = (szc.w - 44.0) / 3.0;
        let ay = szc.y + 90.0;
        let (scale_f, delta_h, pill_delta): (f32, f32, f32) = match state.config.notch_size {
            NotchSize::Compact => (0.78, -46.0, -36.0),
            NotchSize::Standard => (1.0, 0.0, 0.0),
            NotchSize::Wide => (1.16, 32.0, 36.0),
        };
        let eff_w = ((564.0 * scale_f).round() + state.config.notch_width_offset as f32).clamp(404.0, 796.0) as i32;
        let eff_h = (292.0 + delta_h + state.config.notch_height_offset as f32).clamp(196.0, 512.0) as i32;
        let eff_pill = (248.0 + pill_delta + state.config.pill_width_offset as f32).clamp(172.0, 420.0) as i32;
        let adj = [
            (format!("Rộng mở: {eff_w}px ({:+}px)", state.config.notch_width_offset), SettingsAction::AdjustWidthOffset(-20), SettingsAction::AdjustWidthOffset(20)),
            (format!("Cao mở: {eff_h}px ({:+}px)", state.config.notch_height_offset), SettingsAction::AdjustHeightOffset(-15), SettingsAction::AdjustHeightOffset(15)),
            (format!("Rộng Pill: {eff_pill}px ({:+}px)", state.config.pill_width_offset), SettingsAction::AdjustPillWidth(-16), SettingsAction::AdjustPillWidth(16)),
        ];
        for (i, (lbl, dec, inc)) in adj.into_iter().enumerate() {
            let bx = szc.x + 14.0 + (i as f32) * (aw + 8.0);
            self.renderer.draw_text(&lbl, Rect::new(bx, ay, aw, 16.0), 10.5, 600, pal.muted, 0, false);
            self.pill(Rect::new(bx, ay + 20.0, (aw - 6.0) * 0.5, 24.0), "−", false, pal, accent, dec);
            self.pill(Rect::new(bx + (aw - 6.0) * 0.5 + 6.0, ay + 20.0, (aw - 6.0) * 0.5, 24.0), "+", false, pal, accent, inc);
        }
        y + 164.0
    }

    // =========================================================================
    // SECTION 2: STUDIO LINH VẬT MẺ
    // =========================================================================
    fn draw_mascot_studio(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba) -> f32 {
        self.renderer.draw_text("Studio Tùy biến Linh vật Mẻ", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("Di chuyển chuột để thấy Mẻ liếc mắt 60fps. Tùy biến dáng, mắt, phụ kiện, màu sắc và kích cỡ.", Rect::new(area.x, y + 26.0, area.w, 18.0), 11.5, 400, pal.muted, 0, false);
        y += 52.0;

        let stage_h = 152.0;
        let gap = 12.0;
        let left_w = area.w * 0.44;
        let right_w = area.w - left_w - gap;

        let l_stage = Rect::new(area.x, y, left_w, stage_h);
        self.renderer.fill_round_rect(l_stage, 16.0, Rgba::from_hex("#070b14").unwrap());
        self.renderer.stroke_round_rect(l_stage, 16.0, accent.with_alpha(0.45), 1.2);
        let mcx = l_stage.x + l_stage.w * 0.5;
        let mcy = l_stage.y + 66.0;
        let gx = ((self.mouse_x - mcx) / 200.0).clamp(-1.0, 1.0);
        let gy = ((self.mouse_y - mcy) / 160.0).clamp(-1.0, 1.0);
        draw_me_mascot(&self.renderer, mcx, mcy, MascotSize::Md, &state.config, accent, gx, gy, 0.0, false, false, 0.0);
        self.renderer.draw_text("Xem trước trực tiếp · Mắt nhìn theo chuột", Rect::new(l_stage.x, l_stage.bottom() - 26.0, l_stage.w, 18.0), 10.5, 500, Rgba::from_hex("#94a3b8").unwrap(), 1, false);

        let r_top = Rect::new(l_stage.right() + gap, y, right_w, 56.0);
        self.renderer.fill_round_rect(r_top, 14.0, Rgba::from_hex("#0b1020").unwrap());
        self.renderer.stroke_round_rect(r_top, 14.0, pal.card_border, 1.0);
        let pill_r = Rect::new(r_top.x + (r_top.w - 220.0) * 0.5, r_top.y + 12.0, 220.0, 32.0);
        self.renderer.fill_round_rect(pill_r, 16.0, Rgba::new(0.0, 0.0, 0.0, 1.0));
        self.renderer.stroke_round_rect(pill_r, 16.0, pal.white.with_alpha(0.14), 1.0);
        self.renderer.draw_arc_ring(pill_r.x + 20.0, pill_r.y + 16.0, 5.5, 0.94, Rgba::from_hex("#34d399").unwrap(), pal.white.with_alpha(0.16), 2.0);
        draw_me_mascot(&self.renderer, pill_r.x + 48.0, pill_r.y + 16.0, MascotSize::Xs, &state.config, accent, gx, gy, 0.0, false, false, 0.0);
        self.renderer.draw_text("Thứ 2, 28/12   09:30", Rect::new(pill_r.x + 70.0, pill_r.y, 140.0, 32.0), 11.0, 600, pal.white, 0, false);

        let pw = (right_w - 12.0) / 3.0;
        for (i, (id, lbl)) in [(0u8, "Mẻ Chuẩn"), (1, "Cyber DJ"), (2, "Hoàng Gia"), (3, "Học Bài"), (4, "Pixel Retro"), (5, "Tối Giản")].into_iter().enumerate() {
            let r = i / 3;
            let c = i % 3;
            self.pill(Rect::new(r_top.x + (c as f32) * (pw + 6.0), r_top.bottom() + 12.0 + (r as f32) * 42.0, pw, 36.0), lbl, false, pal, accent, SettingsAction::ApplyMascotPreset(id));
        }
        y += stage_h + 16.0;

        let bw5 = (area.w - 32.0) / 5.0;
        self.renderer.draw_text("Dáng linh vật (5 kiểu)", Rect::new(area.x, y, 220.0, 18.0), 12.5, 700, pal.ink, 0, false);
        y += 22.0;
        for (i, (lbl, v)) in [("Cổ điển", MascotSilhouette::Classic), ("Cyber", MascotSilhouette::Cyber), ("Chibi", MascotSilhouette::Chibi), ("Tối giản", MascotSilhouette::Minimal), ("Pixel", MascotSilhouette::Pixel)].into_iter().enumerate() {
            let cr = Rect::new(area.x + (i as f32) * (bw5 + 8.0), y, bw5, 76.0);
            let sel = state.config.mascot_style == v;
            self.draw_card(cr, 12.0, pal, if sel { Some(accent) } else { None }, true);
            let mini = Rect::new(cr.x + 8.0, cr.y + 8.0, cr.w - 16.0, 42.0);
            self.renderer.fill_round_rect(mini, 8.0, Rgba::from_hex("#070b14").unwrap());
            let mut tmp = state.config.clone();
            tmp.mascot_style = v;
            tmp.mascot_mode = MascotMode::Awake;
            tmp.mascot_scale = 100;
            draw_me_mascot(&self.renderer, mini.x + mini.w * 0.5, mini.y + 21.0, MascotSize::Sm, &tmp, accent, 0.0, 0.0, 0.0, false, false, 0.0);
            self.renderer.draw_text(lbl, Rect::new(cr.x, cr.bottom() - 22.0, cr.w, 18.0), 10.5, if sel { 700 } else { 500 }, pal.ink, 1, false);
            self.hits.push(SettingsHit { rect: cr, action: SettingsAction::SetMascotSilhouette(v), cursor: CursorKind::Hand });
        }
        y += 88.0;

        self.renderer.draw_text("Biểu cảm mắt (5 kiểu)", Rect::new(area.x, y, 220.0, 18.0), 12.5, 700, pal.ink, 0, false);
        y += 22.0;
        for (i, (lbl, v)) in [("Tròn", MascotEyeStyle::Round), ("Mắt mèo", MascotEyeStyle::CatSlit), ("Cười", MascotEyeStyle::Happy), ("Sao", MascotEyeStyle::Star), ("Pixel", MascotEyeStyle::Pixel)].into_iter().enumerate() {
            let cr = Rect::new(area.x + (i as f32) * (bw5 + 8.0), y, bw5, 72.0);
            let sel = state.config.mascot_eye_style == v;
            self.draw_card(cr, 12.0, pal, if sel { Some(accent) } else { None }, true);
            let mini = Rect::new(cr.x + 8.0, cr.y + 8.0, cr.w - 16.0, 38.0);
            self.renderer.fill_round_rect(mini, 8.0, Rgba::from_hex("#070b14").unwrap());
            let mut tmp = state.config.clone();
            tmp.mascot_eye_style = v;
            tmp.mascot_mode = MascotMode::Awake;
            tmp.mascot_scale = 100;
            draw_me_mascot(&self.renderer, mini.x + mini.w * 0.5, mini.y + 19.0, MascotSize::Sm, &tmp, accent, 0.0, 0.0, 0.0, false, false, 0.0);
            self.renderer.draw_text(lbl, Rect::new(cr.x, cr.bottom() - 22.0, cr.w, 18.0), 10.5, if sel { 700 } else { 500 }, pal.ink, 1, false);
            self.hits.push(SettingsHit { rect: cr, action: SettingsAction::SetMascotEye(v), cursor: CursorKind::Hand });
        }
        y += 84.0;

        self.renderer.draw_text("Phụ kiện cho Mẻ (6 kiểu)", Rect::new(area.x, y, 220.0, 18.0), 12.5, 700, pal.ink, 0, false);
        y += 22.0;
        let bw6 = (area.w - 40.0) / 6.0;
        for (i, (lbl, v)) in [("Không", MascotAccessory::None), ("Tai nghe", MascotAccessory::Headphones), ("Vương miện", MascotAccessory::Crown), ("Kính", MascotAccessory::Glasses), ("Hào quang", MascotAccessory::Halo), ("Nơ hồng", MascotAccessory::Bow)].into_iter().enumerate() {
            let cr = Rect::new(area.x + (i as f32) * (bw6 + 8.0), y, bw6, 72.0);
            let sel = state.config.mascot_accessory == v;
            self.draw_card(cr, 12.0, pal, if sel { Some(accent) } else { None }, true);
            let mini = Rect::new(cr.x + 6.0, cr.y + 8.0, cr.w - 12.0, 38.0);
            self.renderer.fill_round_rect(mini, 8.0, Rgba::from_hex("#070b14").unwrap());
            let mut tmp = state.config.clone();
            tmp.mascot_accessory = v;
            tmp.mascot_mode = MascotMode::Awake;
            tmp.mascot_scale = 100;
            draw_me_mascot(&self.renderer, mini.x + mini.w * 0.5, mini.y + 20.0, MascotSize::Sm, &tmp, accent, 0.0, 0.0, 0.0, false, false, 0.0);
            self.renderer.draw_text(lbl, Rect::new(cr.x, cr.bottom() - 22.0, cr.w, 18.0), 10.0, if sel { 700 } else { 500 }, pal.ink, 1, false);
            self.hits.push(SettingsHit { rect: cr, action: SettingsAction::SetMascotAccessory(v), cursor: CursorKind::Hand });
        }
        y += 84.0;

        let card = Rect::new(area.x, y, area.w, 146.0);
        self.draw_card(card, 14.0, pal, None, false);
        for (i, (l, m)) in [("Phản ứng", MascotMode::Reactive), ("Luôn thức", MascotMode::Awake), ("Buồn ngủ", MascotMode::Sleepy), ("Ẩn Mẻ", MascotMode::Off)].into_iter().enumerate() {
            self.pill(Rect::new(card.x + 12.0 + (i as f32) * 82.0, card.y + 12.0, 76.0, 28.0), l, state.config.mascot_mode == m, pal, accent, SettingsAction::SetMascotMode(m));
        }

        // Dedicated color row with explicit current-color label + named swatches
        let swatches: [(&str, &str); 7] = [
            ("", "Tự động"),
            ("#38bdf8", "Xanh"),
            ("#fb7185", "Hồng"),
            ("#c084fc", "Tím"),
            ("#fbbf24", "Vàng"),
            ("#34d399", "Lục"),
            ("#f8fafc", "Trắng"),
        ];
        let active_preset_hex = COLOR_PRESETS
            .iter()
            .find(|p| p.id == state.config.color_preset)
            .map(|p| p.colors[0])
            .unwrap_or("#a855f7");
        let (cur_name, cur_hex, cur_col) = if state.config.mascot_color.is_empty() {
            ("Theo chủ đề", active_preset_hex, accent)
        } else {
            let found = swatches
                .iter()
                .find(|(h, _)| !h.is_empty() && h.eq_ignore_ascii_case(&state.config.mascot_color));
            let name = found.map(|(_, n)| *n).unwrap_or("Tùy chỉnh");
            let col = Rgba::from_hex(&state.config.mascot_color).unwrap_or(accent);
            (name, state.config.mascot_color.as_str(), col)
        };

        let col_row_y = card.y + 52.0;
        self.renderer.draw_text("Màu linh vật:", Rect::new(card.x + 14.0, col_row_y + 3.0, 86.0, 20.0), 11.2, 600, pal.muted, 0, false);
        let badge_w = 198.0;
        let badge_r = Rect::new(card.x + 98.0, col_row_y, badge_w, 24.0);
        self.renderer.fill_round_rect(badge_r, 8.0, cur_col.with_alpha(if pal.light { 0.14 } else { 0.18 }));
        self.renderer.stroke_round_rect(badge_r, 8.0, cur_col.with_alpha(0.55), 1.0);
        self.renderer.fill_circle(badge_r.x + 12.0, badge_r.y + 12.0, 5.5, cur_col);
        self.renderer.stroke_ellipse(badge_r.x + 12.0, badge_r.y + 12.0, 5.5, 5.5, pal.ink.with_alpha(0.35), 0.8);
        self.renderer.draw_text(
            &format!("{} ({})", cur_name, cur_hex.to_uppercase()),
            Rect::new(badge_r.x + 23.0, badge_r.y + 2.0, badge_r.w - 28.0, 20.0),
            10.5,
            700,
            pal.ink,
            0,
            false,
        );

        let sw_w = 46.0;
        let mut sx = card.right() - (sw_w * swatches.len() as f32) - 10.0;
        for (hex, label) in swatches {
            let sr = Rect::new(sx, col_row_y - 4.0, sw_w, 44.0);
            let cx = sr.x + sr.w * 0.5;
            let cy = sr.y + 13.0;
            let col = if hex.is_empty() { accent } else { Rgba::from_hex(hex).unwrap() };
            let is_sel = if state.config.mascot_color.is_empty() {
                hex.is_empty()
            } else {
                !hex.is_empty() && state.config.mascot_color.eq_ignore_ascii_case(hex)
            };
            if is_sel {
                self.renderer.stroke_ellipse(cx, cy, 12.2, 12.2, pal.ink, 1.8);
            }
            self.renderer.fill_circle(cx, cy, 9.2, col);
            if hex.is_empty() {
                // Distinguish "Tự động" (follows theme) from solid purple swatch
                self.renderer.draw_text("A", Rect::new(cx - 8.0, cy - 7.5, 16.0, 15.0), 9.5, 800, Rgba::new(0.05, 0.06, 0.09, 0.92), 1, false);
            } else if hex.eq_ignore_ascii_case("#f8fafc") {
                self.renderer.stroke_ellipse(cx, cy, 9.2, 9.2, pal.muted.with_alpha(0.45), 0.9);
            }
            self.renderer.draw_text(
                label,
                Rect::new(sr.x, sr.y + 27.0, sr.w, 15.0),
                9.2,
                if is_sel { 700 } else { 500 },
                if is_sel { pal.ink } else { pal.muted },
                1,
                false,
            );
            self.hits.push(SettingsHit { rect: sr, action: SettingsAction::SetMascotColor(hex.into()), cursor: CursorKind::Hand });
            sx += sw_w;
        }

        let ctrl_y = card.y + 106.0;
        self.renderer.draw_text(&format!("Cỡ linh vật: {}%", state.config.mascot_scale), Rect::new(card.x + 14.0, ctrl_y + 2.0, 130.0, 24.0), 11.5, 600, pal.ink, 0, false);
        self.pill(Rect::new(card.x + 150.0, ctrl_y, 46.0, 26.0), "−10", false, pal, accent, SettingsAction::AdjustMascotScale(-10));
        self.pill(Rect::new(card.x + 202.0, ctrl_y, 46.0, 26.0), "+10", false, pal, accent, SettingsAction::AdjustMascotScale(10));

        self.renderer.draw_text(&format!("Phát sáng Mẻ: {}%", state.config.mascot_glow), Rect::new(card.right() - 246.0, ctrl_y + 2.0, 130.0, 24.0), 11.5, 600, pal.ink, 2, false);
        self.pill(Rect::new(card.right() - 108.0, ctrl_y, 44.0, 26.0), "−20", false, pal, accent, SettingsAction::AdjustMascotGlow(-20));
        self.pill(Rect::new(card.right() - 58.0, ctrl_y, 44.0, 26.0), "+20", false, pal, accent, SettingsAction::AdjustMascotGlow(20));

        y + 158.0
    }

    // =========================================================================
    // SECTION 3: GHIM TAB LÊN NOTCH (Core 6 pinned first + Advanced 7 below)
    // =========================================================================
    fn draw_pinned_tabs(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba) -> f32 {
        self.renderer.draw_text("Ghim tính năng lên thanh Notch", Rect::new(area.x, y, area.w - 220.0, 26.0), 19.0, 700, pal.ink, 0, false);
        let is_core = state.config.enabled_tabs.len() == CORE_TAB_IDS.len()
            && CORE_TAB_IDS.iter().all(|id| state.config.enabled_tabs.iter().any(|x| x == id));
        let is_all = state.config.enabled_tabs.len() >= ALL_TABS.len();
        self.pill(Rect::new(area.right() - 216.0, y, 102.0, 26.0), "Cơ bản (6)", is_core, pal, accent, SettingsAction::SetCoreTabs);
        self.pill(Rect::new(area.right() - 108.0, y, 108.0, 26.0), "Tất cả (13)", is_all, pal, emerald, SettingsAction::SetAllTabs);
        self.renderer.draw_text("Mặc định ghim sẵn 6 chức năng cơ bản nhất; bật thêm các công cụ nâng cao bên dưới khi cần:", Rect::new(area.x, y + 28.0, area.w, 18.0), 11.2, 400, pal.muted, 0, false);
        y += 54.0;

        let gap = 10.0;
        let cw = (area.w - gap) * 0.5;
        let ch = 60.0;

        for (group_title, slice) in [
            ("CHỨC NĂNG CƠ BẢN (GHIM SẴN)", &ALL_TABS[..CORE_TAB_IDS.len()]),
            ("CHỨC NĂNG NÂNG CAO (BẬT THÊM KHI CẦN)", &ALL_TABS[CORE_TAB_IDS.len()..]),
        ] {
            self.renderer.draw_text(group_title, Rect::new(area.x, y, area.w, 16.0), 10.0, 700, pal.muted, 0, false);
            y += 22.0;
            for (idx, tab) in slice.iter().enumerate() {
                let r = idx / 2;
                let c = idx % 2;
                let card = Rect::new(area.x + (c as f32) * (cw + gap), y + (r as f32) * (ch + 8.0), cw, ch);
                let on = state.config.enabled_tabs.iter().any(|x| x == tab.id);
                self.draw_card(card, 12.0, pal, if on { Some(accent.with_alpha(0.45)) } else { None }, true);

                let ib = Rect::new(card.x + 12.0, card.y + 15.0, 30.0, 30.0);
                self.renderer.fill_round_rect(ib, 8.0, if on { accent.with_alpha(0.18) } else { pal.pill_bg });
                draw_icon(&self.renderer, tab_icon_name(tab.id), ib.x + 15.0, ib.y + 15.0, 14.0, if on { accent } else { pal.muted });

                self.renderer.draw_text(tab.label, Rect::new(ib.right() + 10.0, card.y + 10.0, cw - 110.0, 18.0), 12.5, 700, pal.ink, 0, false);
                self.renderer.draw_text(tab.desc, Rect::new(ib.right() + 10.0, card.y + 30.0, cw - 110.0, 20.0), 10.0, 400, pal.muted, 0, false);

                let sw = Rect::new(card.right() - 50.0, card.y + 19.0, 38.0, 22.0);
                self.renderer.fill_round_rect(sw, 11.0, if on { emerald } else { Rgba::new(0.45, 0.50, 0.58, 0.36) });
                self.renderer.fill_circle(if on { sw.right() - 11.0 } else { sw.x + 11.0 }, sw.y + 11.0, 8.0, pal.white);
                self.hits.push(SettingsHit { rect: card, action: SettingsAction::ToggleTab(tab.id.into()), cursor: CursorKind::Hand });
            }
            let rows = (slice.len() + 1) / 2;
            y += (rows as f32) * (ch + 8.0) + 12.0;
        }
        y
    }

    // =========================================================================
    // SECTION 4: THÔNG BÁO ĐA NGUỒN + QUẢN LÝ & THÊM WEB TÙY CHỈNH!
    // =========================================================================
    fn draw_notifications(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba, amber: Rgba) -> f32 {
        self.renderer.draw_text("Thông báo đa nguồn & Web tùy chỉnh", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        y += 40.0;

        y = self.icon_toggle_row(y, area, "eye-off", accent, "Ẩn nội dung tin nhắn riêng tư", "Chỉ hiện 'Bạn vừa nhận được thông báo mới' khi có người đứng cạnh", state.config.notification_privacy_mode, pal, accent, SettingsAction::ToggleNotifPrivacy);
        y = self.icon_toggle_row(y, area, "volume", emerald, "Âm thanh chuông khi có thông báo", "Phát âm báo tổng hợp siêu nhẹ trong bộ nhớ (0 file ngoài)", state.config.notification_sound_enabled, pal, emerald, SettingsAction::ToggleNotifSound);
        y = self.icon_toggle_row(y, area, "bell-off", amber, "Không làm phiền (Do Not Disturb)", "Tạm tắt pop-up banner và âm thanh thông báo đến", state.config.do_not_disturb, pal, amber, SettingsAction::ToggleDnd);

        // Alarm Ringtone Selector Card (moved cleanly from Notch Tasks panel!)
        let alarm_c = Rect::new(area.x, y + 6.0, area.w, 108.0);
        self.draw_card(alarm_c, 14.0, pal, None, false);
        let a_ib = Rect::new(alarm_c.x + 12.0, alarm_c.y + 12.0, 28.0, 28.0);
        self.renderer.fill_round_rect(a_ib, 8.0, amber.with_alpha(0.16));
        draw_icon(&self.renderer, "bell", a_ib.x + 14.0, a_ib.y + 14.0, 14.0, amber);
        self.renderer.draw_text("Chuông báo hẹn giờ (Lịch & Nhắc việc)", Rect::new(a_ib.right() + 10.0, alarm_c.y + 9.0, 320.0, 17.0), 12.5, 700, pal.ink, 0, false);
        let custom_alarm_sub = if state.config.alarm_sound_kind == 4 && !state.config.custom_alarm_path.is_empty() {
            std::path::Path::new(&state.config.custom_alarm_path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Âm thanh tùy chọn")
                .to_string()
        } else {
            "Chọn chuông tích hợp hoặc tải tệp .mp3 / .wav của riêng bạn".to_string()
        };
        self.renderer.draw_text(&custom_alarm_sub, Rect::new(a_ib.right() + 10.0, alarm_c.y + 26.0, alarm_c.w - 220.0, 15.0), 10.0, 400, pal.muted, 0, false);
        self.pill(Rect::new(alarm_c.right() - 186.0, alarm_c.y + 12.0, 74.0, 26.0), "Nghe thử", false, pal, amber, SettingsAction::PreviewAlarmSound);
        self.pill(Rect::new(alarm_c.right() - 106.0, alarm_c.y + 12.0, 92.0, 26.0), "+ Chọn file", false, pal, accent, SettingsAction::PickCustomAlarmSound);

        let has_custom_alarm = !state.config.custom_alarm_path.trim().is_empty()
            && std::path::Path::new(&state.config.custom_alarm_path).is_file();
        let pill_count = if has_custom_alarm { 5 } else { 4 };
        let pw = (alarm_c.w - 28.0 - (pill_count as f32 - 1.0) * 8.0) / pill_count as f32;
        for kind in 0..pill_count {
            let lbl = crate::services::sound::alarm_kind_label(kind as u8);
            self.pill(
                Rect::new(alarm_c.x + 14.0 + (kind as f32) * (pw + 8.0), alarm_c.y + 56.0, pw, 34.0),
                lbl,
                state.config.alarm_sound_kind == kind as u8,
                pal,
                amber,
                SettingsAction::SetAlarmSoundKind(kind as u8),
            );
        }
        y = alarm_c.bottom() + 10.0;

        // App Filter Card
        let card_h = 204.0;
        let card = Rect::new(area.x, y + 6.0, area.w, card_h);
        self.draw_card(card, 14.0, pal, None, false);
        self.renderer.draw_text("Chọn ứng dụng nhận thông báo", Rect::new(card.x + 14.0, card.y + 12.0, 240.0, 20.0), 13.0, 700, pal.ink, 0, false);

        self.pill(Rect::new(card.right() - 292.0, card.y + 10.0, 140.0, 24.0), "Tất cả (trừ app tắt)", !state.config.notif_filter_only_selected, pal, accent, SettingsAction::SetNotifFilterOnlySelected(false));
        self.pill(Rect::new(card.right() - 146.0, card.y + 10.0, 134.0, 24.0), "Chỉ ứng dụng chọn", state.config.notif_filter_only_selected, pal, accent, SettingsAction::SetNotifFilterOnlySelected(true));

        self.renderer.draw_text("Bấm từng ứng dụng (Messenger, Lark, Zalo, Discord, Laptop...) để bật/tắt thông báo:", Rect::new(card.x + 14.0, card.y + 38.0, card.w - 28.0, 16.0), 10.5, 400, pal.muted, 0, false);

        let mut cx = card.x + 14.0;
        let mut cy = card.y + 62.0;
        for &(name, hex) in NOTIF_APPS {
            let dot_col = Rgba::from_hex(hex).unwrap();
            let on = !state.config.notif_disabled_apps.iter().any(|x| x == name);
            let tw = self.renderer.measure_text_width(name, 11.0, 600).ceil() + 44.0;
            if cx + tw > card.right() - 14.0 {
                cx = card.x + 14.0;
                cy += 34.0;
            }
            let r = Rect::new(cx, cy, tw, 26.0);
            let hov = self.is_hovered(r);
            self.renderer.fill_round_rect(r, 13.0, if on { if hov { pal.pill_hover } else { pal.pill_bg } } else { Rgba::new(0.4, 0.4, 0.4, 0.08) });
            self.renderer.stroke_round_rect(r, 13.0, if on { dot_col.with_alpha(0.44) } else { pal.card_border }, 1.0);
            self.renderer.fill_circle(r.x + 12.0, r.y + 13.0, 4.0, if on { dot_col } else { pal.muted.with_alpha(0.4) });
            self.renderer.draw_text(name, Rect::new(r.x + 22.0, r.y, tw - 38.0, 26.0), 11.0, 600, if on { pal.ink } else { pal.muted }, 0, false);
            if on {
                self.renderer.draw_text("✓", Rect::new(r.right() - 18.0, r.y, 14.0, 26.0), 10.5, 700, emerald, 1, false);
            }
            self.hits.push(SettingsHit { rect: r, action: SettingsAction::ToggleNotifApp(name.into()), cursor: CursorKind::Hand });
            cx += tw + 8.0;
        }
        y = card.bottom() + 14.0;

        // Web / Email Hub + Custom Add Web Card!
        let custom_rows = (state.config.custom_web_sources.len() + 2) / 3;
        let web_card_h = 166.0 + (custom_rows as f32) * 38.0;
        let wcard = Rect::new(area.x, y, area.w, web_card_h);
        self.draw_card(wcard, 14.0, pal, None, false);
        self.renderer.draw_text("Đăng nhập Web / Email & Thêm trang Web tùy chỉnh", Rect::new(wcard.x + 14.0, wcard.y + 12.0, wcard.w - 28.0, 20.0), 13.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("Mở nhanh để bật thông báo Windows — các trang bạn thêm cũng hiện ngay ở mục Mở nhanh trên Notch:", Rect::new(wcard.x + 14.0, wcard.y + 33.0, wcard.w - 28.0, 16.0), 10.5, 400, pal.muted, 0, false);

        // Built-in 6 Webs (branded color dot + clean arrow)
        let bw = (wcard.w - 44.0) / 3.0;
        for (i, (lbl, url, hex)) in BUILTIN_WEBS.iter().enumerate() {
            let r = i / 3;
            let c = i % 3;
            let br = Rect::new(wcard.x + 14.0 + (c as f32) * (bw + 8.0), wcard.y + 58.0 + (r as f32) * 36.0, bw, 30.0);
            let hov = self.is_hovered(br);
            let col = Rgba::from_hex(hex).unwrap();
            self.renderer.fill_round_rect(br, 10.0, if hov { pal.pill_hover } else { pal.pill_bg });
            self.renderer.stroke_round_rect(br, 10.0, if hov { col.with_alpha(0.55) } else { pal.card_border }, 1.0);
            self.renderer.fill_circle(br.x + 14.0, br.y + 15.0, 4.0, col);
            self.renderer.draw_text(lbl, Rect::new(br.x + 25.0, br.y, bw - 48.0, 30.0), 11.0, 600, pal.ink, 0, false);
            self.renderer.draw_text("↗", Rect::new(br.right() - 22.0, br.y, 16.0, 30.0), 11.0, 600, pal.muted, 1, false);
            self.hits.push(SettingsHit { rect: br, action: SettingsAction::OpenUrl((*url).into()), cursor: CursorKind::Hand });
        }

        // User-added Custom Webs (removable!)
        let mut add_y = wcard.y + 132.0;
        for (i, web) in state.config.custom_web_sources.iter().enumerate() {
            let r = i / 3;
            let c = i % 3;
            let br = Rect::new(wcard.x + 14.0 + (c as f32) * (bw + 8.0), add_y + (r as f32) * 36.0, bw, 30.0);
            let col = Rgba::from_hex(&web.color_hex).unwrap_or(accent);
            let hov = self.is_hovered(br);
            self.renderer.fill_round_rect(br, 10.0, if hov { pal.pill_hover } else { col.with_alpha(0.11) });
            self.renderer.stroke_round_rect(br, 10.0, col.with_alpha(0.42), 1.0);
            self.renderer.fill_circle(br.x + 13.0, br.y + 15.0, 3.8, col);
            self.renderer.draw_text(&web.name, Rect::new(br.x + 24.0, br.y, bw - 52.0, 30.0), 11.0, 600, pal.ink, 0, false);
            let del = Rect::new(br.right() - 24.0, br.y + 4.0, 20.0, 22.0);
            self.renderer.draw_text("×", del, 13.0, 700, pal.muted, 1, false);
            self.hits.push(SettingsHit { rect: Rect::new(br.x, br.y, br.w - 26.0, br.h), action: SettingsAction::OpenUrl(web.url.clone()), cursor: CursorKind::Hand });
            self.hits.push(SettingsHit { rect: del, action: SettingsAction::DeleteCustomWeb(web.id.clone()), cursor: CursorKind::Hand });
        }
        if custom_rows > 0 {
            add_y += (custom_rows as f32) * 36.0 + 4.0;
        }

        // Inline "+ Thêm Web tùy chỉnh" form!
        let name_w = 170.0;
        let btn_w = 104.0;
        let url_w = (wcard.w - 28.0 - name_w - btn_w - 16.0).max(160.0);
        let r_name = Rect::new(wcard.x + 14.0, add_y, name_w, 30.0);
        let r_url = Rect::new(r_name.right() + 8.0, add_y, url_w, 30.0);
        let r_add = Rect::new(r_url.right() + 8.0, add_y, btn_w, 30.0);
        self.text_box(state, r_name, InputFieldId::CustomWebName, "Tên web (VD: Notion)...", false, pal, accent);
        self.text_box(state, r_url, InputFieldId::CustomWebUrl, "https://notion.so", false, pal, accent);
        self.pill(r_add, "+ Thêm Web", true, pal, emerald, SettingsAction::AddCustomWeb);

        wcard.bottom() + 14.0
    }

    // =========================================================================
    // SECTION 5: LOA, MIC & ÂM NỀN (8 Chill Soundscapes + Custom .WAV Picker)
    // =========================================================================
    fn draw_audio_sound(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, sky: Rgba) -> f32 {
        self.renderer.draw_text("Loa, Micro & Âm nền thư giãn", Rect::new(area.x, y, area.w - 110.0, 26.0), 19.0, 700, pal.ink, 0, false);
        let is_off = state.ambient_sound == AmbientSoundKind::Off;
        self.pill(
            Rect::new(area.right() - 104.0, y + 1.0, 104.0, 26.0),
            if is_off { "Đang tắt" } else { "Tắt âm nền" },
            !is_off,
            pal,
            Rgba::from_hex("#fb7185").unwrap(),
            SettingsAction::SetAmbientSound(0),
        );
        self.renderer.draw_text(
            "8 bản thu âm stereo chill thực tế 44.1 kHz (Moodist & Open Lofi) — hoặc chọn file .mp3 / .wav của bạn.",
            Rect::new(area.x, y + 26.0, area.w, 18.0),
            11.0,
            400,
            pal.muted,
            0,
            false,
        );
        y += 54.0;

        // 4 x 2 sleek chill soundscape card grid (real studio stereo field recordings!)
        let items: &[(u8, AmbientSoundKind, &str, &str, &str, &str)] = &[
            (1, AmbientSoundKind::LofiChords, "music", "Hợp âm Lo-fi", "Empty Mind · Lo-fi study ấm dịu", "#a78bfa"),
            (2, AmbientSoundKind::Rain, "droplet", "Mưa Đêm", "Mưa rơi cửa kính & tán lá thật", "#38bdf8"),
            (3, AmbientSoundKind::Ocean, "cloud-sun", "Sóng Biển", "Sóng đại dương stereo êm đềm", "#2dd4bf"),
            (4, AmbientSoundKind::Fireplace, "flame", "Lò Sưởi Ấm", "Củi lửa tí tách thu âm thực", "#fb923c"),
            (5, AmbientSoundKind::NightForest, "moon", "Rừng Đêm", "Dế đêm yên bình & gió qua lá", "#34d399"),
            (6, AmbientSoundKind::BrownNoise, "headphones", "Brown Noise", "Lọc trầm mượt · Tập trung sâu", "#94a3b8"),
            (7, AmbientSoundKind::Cafe, "coffee", "Quán Cà Phê", "Không gian cafe thật & mưa hiên", "#fbbf24"),
            (8, AmbientSoundKind::ThetaFocus, "sparkle", "Sóng Theta", "Chuông xoay Tây Tạng & sóng Theta", "#c084fc"),
        ];
        let gap = 10.0;
        let cw = (area.w - gap) * 0.5;
        let ch = 58.0;
        for (i, &(idx, kind, ico, title, sub, hex)) in items.iter().enumerate() {
            let r = i / 2;
            let c = i % 2;
            let cr = Rect::new(area.x + (c as f32) * (cw + gap), y + (r as f32) * (ch + gap), cw, ch);
            let active = state.ambient_sound == kind;
            let col = Rgba::from_hex(hex).unwrap_or(sky);
            if active {
                self.renderer.fill_round_rect(cr, 12.0, col.with_alpha(if pal.light { 0.14 } else { 0.16 }));
                self.renderer.stroke_round_rect(cr, 12.0, col.with_alpha(0.68), 1.4);
            } else {
                self.draw_card(cr, 12.0, pal, None, true);
            }
            let ib = Rect::new(cr.x + 12.0, cr.y + 13.0, 32.0, 32.0);
            self.renderer.fill_round_rect(ib, 9.0, col.with_alpha(if active { 0.28 } else { 0.14 }));
            draw_icon(&self.renderer, ico, ib.x + 16.0, ib.y + 16.0, 15.0, col);
            self.renderer.draw_text(title, Rect::new(ib.right() + 10.0, cr.y + 11.0, cw - 86.0, 18.0), 12.0, 700, pal.ink, 0, false);
            self.renderer.draw_text(sub, Rect::new(ib.right() + 10.0, cr.y + 30.0, cw - 72.0, 16.0), 9.8, 400, pal.muted, 0, false);
            if active {
                self.renderer.fill_circle(cr.right() - 16.0, cr.y + 20.0, 4.0, col);
            }
            self.hits.push(SettingsHit {
                rect: cr,
                action: SettingsAction::SetAmbientSound(idx),
                cursor: CursorKind::Hand,
            });
        }
        y += 4.0 * (ch + gap) + 4.0;

        // Custom user audio file (.wav) dashed dropzone card!
        let custom_active = state.ambient_sound == AmbientSoundKind::Custom;
        let has_custom = !state.config.custom_ambient_path.is_empty();
        let custom_name = if has_custom {
            std::path::Path::new(&state.config.custom_ambient_path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("Tệp âm thanh của bạn")
                .to_string()
        } else {
            "Chọn bất kỳ file .mp3 / .wav / .m4a chill yêu thích từ máy tính của bạn".to_string()
        };
        let cc = Rect::new(area.x, y, area.w, 60.0);
        self.renderer.fill_round_rect(cc, 12.0, sky.with_alpha(if custom_active { 0.14 } else { 0.04 }));
        self.renderer.stroke_dashed_round_rect(cc, 12.0, if custom_active { sky } else { pal.muted.with_alpha(0.50) }, 1.3);
        let cib = Rect::new(cc.x + 12.0, cc.y + 14.0, 32.0, 32.0);
        self.renderer.fill_round_rect(cib, 9.0, sky.with_alpha(0.18));
        draw_icon(&self.renderer, "upload", cib.x + 16.0, cib.y + 16.0, 15.0, sky);
        self.renderer.draw_text("Âm thanh riêng của bạn (.mp3 / .wav)", Rect::new(cib.right() + 10.0, cc.y + 11.0, cc.w - 176.0, 18.0), 12.0, 700, pal.ink, 0, false);
        self.renderer.draw_text(&custom_name, Rect::new(cib.right() + 10.0, cc.y + 31.0, cc.w - 176.0, 16.0), 9.9, 400, pal.muted, 0, false);
        if has_custom && !custom_active {
            self.pill(Rect::new(cc.right() - 166.0, cc.y + 17.0, 56.0, 26.0), "Phát", true, pal, sky, SettingsAction::SetAmbientSound(9));
        }
        self.pill(Rect::new(cc.right() - 102.0, cc.y + 17.0, 90.0, 26.0), "Chọn file...", false, pal, sky, SettingsAction::PickCustomAmbientSound);
        y += 72.0;

        let info = Rect::new(area.x, y, area.w, 60.0);
        self.draw_card(info, 12.0, pal, None, false);
        self.renderer.draw_text(
            &format!(
                "Loa hệ thống: {}% ({})   ·   Micro: {}% ({})   ·   WASAPI: {} phiên hoạt động",
                (state.audio.master_volume * 100.0).round() as u32,
                if state.audio.master_muted { "Đang tắt" } else { "Đang bật" },
                (state.audio.mic_volume * 100.0).round() as u32,
                if state.audio.mic_muted { "Đang tắt" } else { "Đang bật" },
                state.audio.sessions.len()
            ),
            Rect::new(info.x + 14.0, info.y + 20.0, info.w - 28.0, 20.0),
            11.0,
            500,
            pal.muted,
            0,
            false,
        );
        y + 72.0
    }

    // =========================================================================
    // SECTION 6: CHAT AI & API KEYS
    // =========================================================================
    fn draw_ai_hub(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba) -> f32 {
        self.renderer.draw_text("Chat AI & Khóa API (Mã hóa DPAPI)", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        y += 38.0;

        self.renderer.draw_text("Model mặc định (chọn nhanh hoặc đổi trực tiếp trên khung chat AI):", Rect::new(area.x, y, area.w, 18.0), 11.5, 600, pal.ink, 0, false);
        y += 22.0;
        let mw = (area.w - 16.0) / 3.0;
        for (i, m) in AI_MODELS.iter().enumerate() {
            let r = i / 3;
            let c = i % 3;
            self.pill(Rect::new(area.x + (c as f32) * (mw + 8.0), y + (r as f32) * 36.0, mw, 28.0), m.label, state.config.ai_model_id == m.id, pal, accent, SettingsAction::SelectAiModel(m.id.into()));
        }
        let m_rows = (AI_MODELS.len() + 2) / 3;
        y += (m_rows as f32) * 36.0 + 10.0;

        for (prov, title, link) in [
            ("gemini", "Google Gemini API Key · aistudio.google.com", "https://aistudio.google.com/apikey"),
            ("openai", "OpenAI API Key (Cần nạp credit · platform.openai.com)", "https://platform.openai.com/api-keys"),
            ("claude", "Anthropic Claude API Key (console.anthropic.com)", "https://console.anthropic.com/settings/keys"),
            ("groq", "Groq API Key miễn phí siêu tốc (console.groq.com)", "https://console.groq.com/keys"),
        ] {
            let has_key = state.secrets.get_key(prov).is_some();
            let is_rec = prov == "gemini";
            let card = Rect::new(area.x, y, area.w, 72.0);
            if has_key {
                self.renderer.fill_round_rect(card, 12.0, emerald.with_alpha(if pal.light { 0.08 } else { 0.055 }));
                self.renderer.stroke_round_rect(card, 12.0, emerald.with_alpha(0.46), 1.15);
            } else if is_rec {
                self.renderer.fill_round_rect(card, 12.0, accent.with_alpha(if pal.light { 0.06 } else { 0.05 }));
                self.renderer.stroke_round_rect(card, 12.0, accent.with_alpha(0.42), 1.1);
            } else {
                self.draw_card(card, 12.0, pal, None, false);
            }

            // Provider title + optional [★ Khuyên dùng] badge + [● Đã lưu] / [Chưa nhập]
            let badge_w = if has_key { 64.0 } else { 68.0 };
            let get_r = Rect::new(card.right() - 102.0, card.y + 6.0, 90.0, 22.0);
            let badge_r = Rect::new(get_r.x - badge_w - 6.0, card.y + 7.0, badge_w, 20.0);
            if has_key {
                self.renderer.fill_round_rect(badge_r, 10.0, emerald.with_alpha(0.18));
                self.renderer.stroke_round_rect(badge_r, 10.0, emerald.with_alpha(0.48), 1.0);
                self.renderer.fill_circle(badge_r.x + 10.0, badge_r.y + 10.0, 3.0, emerald);
                self.renderer.draw_text("Đã lưu", Rect::new(badge_r.x + 16.0, badge_r.y, badge_w - 20.0, 20.0), 9.6, 700, emerald, 1, false);
            } else {
                self.renderer.fill_round_rect(badge_r, 10.0, pal.ink.with_alpha(0.06));
                self.renderer.stroke_round_rect(badge_r, 10.0, pal.card_border, 1.0);
                self.renderer.draw_text("Chưa nhập", badge_r, 9.4, 500, pal.muted, 1, false);
            }

            let title_right = if is_rec {
                let rec_w = 116.0;
                let rec_r = Rect::new(badge_r.x - rec_w - 6.0, card.y + 7.0, rec_w, 20.0);
                let amber = Rgba::from_hex("#fbbf24").unwrap();
                self.renderer.fill_round_rect(rec_r, 10.0, amber.with_alpha(0.18));
                self.renderer.stroke_round_rect(rec_r, 10.0, amber.with_alpha(0.50), 1.0);
                self.renderer.draw_text("★ Khuyên dùng · Free", rec_r, 9.2, 700, amber, 1, false);
                rec_r.x - 8.0
            } else {
                badge_r.x - 8.0
            };

            self.renderer.draw_text(
                title,
                Rect::new(card.x + 12.0, card.y + 7.0, (title_right - card.x - 10.0).max(80.0), 18.0),
                11.5,
                600,
                pal.ink,
                0,
                false,
            );
            self.pill(get_r, "Lấy key ↗", false, pal, accent, SettingsAction::OpenUrl(link.into()));

            let in_r = Rect::new(card.x + 12.0, card.y + 34.0, card.w - 190.0, 28.0);
            let field_id = InputFieldId::ApiKey(prov.into());
            let typing = !state.input_text(&field_id).is_empty();
            if has_key {
                // Highlight saved API key input box with crisp emerald green border & subtle green tint!
                let focused = self.focused_field.as_ref() == Some(&field_id);
                self.renderer.fill_round_rect(in_r, 9.0, emerald.with_alpha(if focused { 0.13 } else { 0.075 }));
                self.renderer.stroke_round_rect(in_r, 9.0, emerald.with_alpha(if focused { 0.92 } else { 0.65 }), if focused { 1.5 } else { 1.25 });
                if typing {
                    let masked: String = "•".repeat(state.input_text(&field_id).chars().count().min(36));
                    self.renderer.draw_text(&masked, in_r.inset(10.0, 2.0), 11.5, 500, pal.ink, 0, false);
                } else {
                    let saved_txt = format!("✓ Đã lưu: {}   (Ctrl+V để thay thế)", state.secrets.masked_key(prov));
                    self.renderer.draw_text(&saved_txt, in_r.inset(10.0, 2.0), 10.8, 600, emerald, 0, false);
                }
                self.hits.push(SettingsHit {
                    rect: in_r,
                    action: SettingsAction::FocusTextField(field_id),
                    cursor: CursorKind::IBeam,
                });
            } else {
                let ph = "Chưa nhập API key (Bấm ô nhập rồi Ctrl+V hoặc bấm 'Dán & Lưu')";
                self.text_box(state, in_r, field_id, ph, true, pal, accent);
            }
            self.pill(Rect::new(in_r.right() + 6.0, card.y + 34.0, 74.0, 28.0), "Dán & Lưu", false, pal, accent, SettingsAction::PasteKeyAndSave(prov.into()));
            self.pill(Rect::new(in_r.right() + 86.0, card.y + 34.0, 80.0, 28.0), "Lưu DPAPI", true, pal, emerald, SettingsAction::SaveKeyFromInput(prov.into()));
            y += 80.0;
        }

        let guide = Rect::new(area.x, y + 4.0, area.w, 88.0);
        self.renderer.fill_round_rect(guide, 12.0, accent.with_alpha(if pal.light { 0.08 } else { 0.10 }));
        self.renderer.stroke_round_rect(guide, 12.0, accent.with_alpha(0.32), 1.0);
        self.renderer.draw_text("Hướng dẫn lấy Gemini API Key miễn phí trong 30 giây:", Rect::new(guide.x + 12.0, guide.y + 8.0, guide.w - 24.0, 18.0), 11.5, 700, pal.ink, 0, false);
        self.renderer.draw_text("1. Bấm 'Lấy key ↗' ở khung Google Gemini để mở Google AI Studio và đăng nhập tài khoản Google.\n2. Bấm 'Create API Key' → sao chép chuỗi bắt đầu bằng AIza...\n3. Quay lại đây, bấm vào ô nhập → Ctrl+V → bấm 'Lưu DPAPI' (khóa mã hóa Windows DPAPI cục bộ, không hết hạn).", Rect::new(guide.x + 12.0, guide.y + 28.0, guide.w - 24.0, 54.0), 10.5, 400, pal.muted, 0, true);
        y + 102.0
    }

    // =========================================================================
    // SECTION 7: QUAY / CHỤP MÀN HÌNH
    // =========================================================================
    fn draw_capture(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba, rose: Rgba, sky: Rgba) -> f32 {
        self.renderer.draw_text("Quay & Chụp màn hình", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("Mỗi tính năng trong Studio đều tách riêng để mở nhanh và tùy chỉnh chi tiết.", Rect::new(area.x, y + 25.0, area.w, 16.0), 11.0, 400, pal.muted, 0, false);
        y += 48.0;

        let gap = 8.0;
        let cw = (area.w - gap * 3.0) / 4.0;
        for (i, (ico, title, sub, col, act)) in [
            ("camera", "Chụp màn hình", "PNG toàn màn", sky, SettingsAction::TriggerScreenshot),
            ("video", if state.is_recording { "Dừng quay" } else { "Quay Video MP4" }, "H.264 Native", rose, SettingsAction::TriggerRecord),
            ("folder", "Thư mục Ảnh", "Pictures\\MeNotch", emerald, SettingsAction::OpenPicturesDir),
            ("folder", "Thư mục Video", "Videos\\MeNotch", accent, SettingsAction::OpenVideosDir),
        ]
        .into_iter()
        .enumerate()
        {
            let cr = Rect::new(area.x + (i as f32) * (cw + gap), y, cw, 64.0);
            self.draw_card(cr, 12.0, pal, None, true);
            draw_icon(&self.renderer, ico, cr.x + cw * 0.5, cr.y + 18.0, 16.0, col);
            self.renderer.draw_text(title, Rect::new(cr.x + 4.0, cr.y + 31.0, cw - 8.0, 15.0), 11.0, 700, pal.ink, 1, false);
            self.renderer.draw_text(sub, Rect::new(cr.x + 4.0, cr.y + 46.0, cw - 8.0, 13.0), 9.5, 400, pal.muted, 1, false);
            self.hits.push(SettingsHit { rect: cr, action: act, cursor: CursorKind::Hand });
        }
        y += 74.0;

        // Clear Studio sub-feature hub cards so users can jump straight to QR Share, Teleprompter, or Audio Lens
        let cw3 = (area.w - gap * 2.0) / 3.0;
        let qr_sub = if state.lan_share.info.is_some() { "Đang phát Wi-Fi ●" } else { "Chọn file ra QR ngay" };
        for (i, (ico, title, sub, col, act)) in [
            ("qr", "Gửi ĐT (QR)", qr_sub, sky, SettingsAction::OpenStudioTab(2)),
            ("file", "Máy nhắc chữ", "Chạy chữ mượt", accent, SettingsAction::OpenStudioTab(1)),
            ("headphones", "Tua 60s Audio", "Lọc âm WASAPI", emerald, SettingsAction::OpenStudioTab(3)),
        ]
        .into_iter()
        .enumerate()
        {
            let cr = Rect::new(area.x + (i as f32) * (cw3 + gap), y, cw3, 52.0);
            self.draw_card(cr, 12.0, pal, None, true);
            let ib = Rect::new(cr.x + 10.0, cr.y + 11.0, 30.0, 30.0);
            self.renderer.fill_round_rect(ib, 8.0, col.with_alpha(0.16));
            draw_icon(&self.renderer, ico, ib.x + 15.0, ib.y + 15.0, 14.0, col);
            self.renderer.draw_text(title, Rect::new(ib.right() + 10.0, cr.y + 9.0, cr.w - 58.0, 17.0), 11.5, 700, pal.ink, 0, false);
            self.renderer.draw_text(sub, Rect::new(ib.right() + 10.0, cr.y + 27.0, cr.w - 58.0, 15.0), 9.6, 400, pal.muted, 0, false);
            self.hits.push(SettingsHit { rect: cr, action: act, cursor: CursorKind::Hand });
        }
        y += 64.0;

        y = self.icon_toggle_row(y, area, "scan", sky, "Quay con trỏ chuột", "Hiển thị con trỏ chuột trong ảnh chụp và video xuất ra", state.config.capture_cursor, pal, accent, SettingsAction::ToggleCaptureCursor);
        y = self.icon_toggle_row(y, area, "layout", rose, "Khung đỏ báo vùng đang quay", "Chỉ hiện trên màn hình để dễ căn chỉnh, không xuất hiện trong video", state.config.capture_rec_border, pal, accent, SettingsAction::ToggleCaptureBorder);
        y = self.icon_toggle_row(y, area, "eye-off", accent, "Ẩn Notch khi quay video", "Kích hoạt WDA_EXCLUDEFROMCAPTURE để ẩn Notch khỏi file MP4", state.config.capture_hide_notch, pal, accent, SettingsAction::ToggleCaptureHideNotch);
        y = self.icon_toggle_row(y, area, "volume", sky, "Ghi âm thanh hệ thống", "Thu âm thanh đang phát trên máy qua WASAPI Loopback", state.config.capture_sys_audio, pal, accent, SettingsAction::ToggleCaptureSysAudio);
        y = self.icon_toggle_row(y, area, "mic", emerald, "Ghi âm Micro", "Thu và trộn giọng nói từ Micro mặc định vào video quay", state.config.capture_mic_audio, pal, accent, SettingsAction::ToggleCaptureMicAudio);

        let fps_c = Rect::new(area.x, y, area.w, 56.0);
        self.draw_card(fps_c, 12.0, pal, None, false);
        let ib = Rect::new(fps_c.x + 12.0, fps_c.y + 13.0, 30.0, 30.0);
        self.renderer.fill_round_rect(ib, 8.0, sky.with_alpha(0.16));
        draw_icon(&self.renderer, "video", ib.x + 15.0, ib.y + 15.0, 14.0, sky);
        self.renderer.draw_text("Chất lượng quay (FPS)", Rect::new(ib.right() + 12.0, fps_c.y + 9.0, 260.0, 18.0), 12.5, 600, pal.ink, 0, false);
        self.renderer.draw_text("60 fps mượt hơn nhưng dung lượng video lớn hơn", Rect::new(ib.right() + 12.0, fps_c.y + 29.0, 320.0, 16.0), 10.5, 400, pal.muted, 0, false);
        self.pill(Rect::new(fps_c.right() - 134.0, fps_c.y + 14.0, 56.0, 28.0), "30 fps", state.config.capture_fps == 30, pal, accent, SettingsAction::SetCaptureFps(30));
        self.pill(Rect::new(fps_c.right() - 72.0, fps_c.y + 14.0, 58.0, 28.0), "60 fps", state.config.capture_fps == 60, pal, accent, SettingsAction::SetCaptureFps(60));
        y += 64.0;

        let dir_c = Rect::new(area.x, y, area.w, 56.0);
        self.draw_card(dir_c, 12.0, pal, None, false);
        let ib2 = Rect::new(dir_c.x + 12.0, dir_c.y + 13.0, 30.0, 30.0);
        self.renderer.fill_round_rect(ib2, 8.0, emerald.with_alpha(0.16));
        draw_icon(&self.renderer, "folder", ib2.x + 15.0, ib2.y + 15.0, 14.0, emerald);
        self.renderer.draw_text("Đường dẫn lưu video", Rect::new(ib2.right() + 12.0, dir_c.y + 9.0, 240.0, 18.0), 12.5, 600, pal.ink, 0, false);
        let vpath = videos_dir().display().to_string();
        self.renderer.draw_text(&vpath, Rect::new(ib2.right() + 12.0, dir_c.y + 29.0, dir_c.w - 160.0, 16.0), 10.5, 400, pal.muted, 0, false);
        self.pill(Rect::new(dir_c.right() - 88.0, dir_c.y + 14.0, 74.0, 28.0), "Mở... ↗", false, pal, accent, SettingsAction::OpenVideosDir);
        y += 64.0;

        self.icon_toggle_row(y, area, "upload", sky, "Tự động đưa video & ảnh lên Shelf", "Tự động thêm tệp sau khi quay/chụp vào Khay tệp để chia sẻ nhanh QR", state.config.capture_auto_shelf, pal, accent, SettingsAction::ToggleCaptureAutoShelf)
    }

    // =========================================================================
    // SECTION 8: AI CODING AGENTS
    // =========================================================================
    fn draw_agents_settings(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, emerald: Rgba) -> f32 {
        self.renderer.draw_text("Theo dõi AI Coding Agents", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        self.renderer.draw_text("MeNotch tự động phát hiện các AI Coding Agent đang chạy trên Windows.", Rect::new(area.x, y + 26.0, area.w, 18.0), 11.5, 400, pal.muted, 0, false);
        y += 54.0;

        if state.live_agents.is_empty() {
            let em = Rect::new(area.x, y, area.w, 72.0);
            self.draw_card(em, 12.0, pal, None, false);
            self.renderer.draw_text("Hiện không có AI Coding Agent nào đang chạy (Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider...).", em.inset(14.0, 20.0), 11.5, 400, pal.muted, 1, true);
            return y + 84.0;
        }
        for ag in &state.live_agents {
            let cr = Rect::new(area.x, y, area.w, 54.0);
            self.draw_card(cr, 12.0, pal, Some(ag.accent.with_alpha(0.38)), false);
            self.renderer.fill_circle(cr.x + 18.0, cr.y + 27.0, 4.5, emerald);
            self.renderer.draw_text(&ag.agent_name, Rect::new(cr.x + 32.0, cr.y + 8.0, 220.0, 18.0), 12.5, 700, pal.ink, 0, false);
            self.renderer.draw_text(&format!("PID {} · {:.0} MB RAM · Chạy {}p · {}", ag.pid, ag.ram_mb, ag.uptime_secs / 60, ag.exe_name), Rect::new(cr.x + 32.0, cr.y + 28.0, cr.w - 48.0, 16.0), 10.5, 400, pal.muted, 0, false);
            y += 62.0;
        }
        y
    }

    // =========================================================================
    // SECTION 9: BẢO MẬT & HIỆU NĂNG (+ Khởi động cùng Windows + Ánh sáng ấm!)
    // =========================================================================
    fn draw_system(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba, amber: Rgba) -> f32 {
        self.renderer.draw_text("Bảo mật & Tối ưu Hiệu năng", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        y += 40.0;

        // Prominent 5-Language Display Switcher Card (VI / EN / JA / KO / ZH — Live Instant Switch)
        let lang_card = Rect::new(area.x, y, area.w, 108.0);
        self.draw_card(lang_card, 14.0, pal, None, false);
        self.renderer.draw_text("Ngôn ngữ hiển thị", Rect::new(lang_card.x + 14.0, lang_card.y + 10.0, lang_card.w - 28.0, 18.0), 12.5, 700, pal.ink, 0, false);
        self.renderer.draw_text("Chuyển đổi tức thì toàn bộ giao diện Notch, Cài đặt, Menu khay hệ thống & Trợ lý AI.", Rect::new(lang_card.x + 14.0, lang_card.y + 29.0, lang_card.w - 28.0, 16.0), 10.5, 400, pal.muted, 0, false);
        let lg_gap = 8.0;
        let lw = (lang_card.w - 28.0 - lg_gap * 4.0) / 5.0;
        for (i, &lang) in AppLanguage::ALL.iter().enumerate() {
            let br = Rect::new(lang_card.x + 14.0 + (i as f32) * (lw + lg_gap), lang_card.y + 52.0, lw, 44.0);
            let sel = state.config.language == lang;
            let hov = self.is_hovered(br);
            self.renderer.fill_round_rect(
                br,
                10.0,
                if sel {
                    accent.with_alpha(if pal.light { 0.18 } else { 0.24 })
                } else if hov {
                    pal.pill_hover
                } else {
                    pal.pill_bg
                },
            );
            self.renderer.stroke_round_rect(
                br,
                10.0,
                if sel { accent } else if hov { accent.with_alpha(0.45) } else { pal.card_border },
                if sel { 1.5 } else { 1.0 },
            );
            let badge = Rect::new(br.x + (br.w - 28.0) * 0.5, br.y + 6.0, 28.0, 16.0);
            self.renderer.fill_round_rect(badge, 5.0, if sel { accent } else { pal.muted.with_alpha(0.22) });
            self.renderer.draw_text(lang.code(), badge, 9.2, 800, if sel { pal.dark_ink } else { pal.ink }, 1, false);
            self.renderer.draw_text(lang.native_name(), Rect::new(br.x + 2.0, br.y + 24.0, br.w - 4.0, 16.0), 10.2, if sel { 700 } else { 500 }, if sel || hov { pal.ink } else { pal.muted }, 1, false);
            self.hits.push(SettingsHit {
                rect: br,
                action: SettingsAction::SetLanguage(lang),
                cursor: CursorKind::Hand,
            });
        }
        y += 120.0;

        y = self.icon_toggle_row(y, area, "bolt", emerald, "Khởi động cùng Windows", "Tự động mở MeNotch ngay khi bật máy tính (đăng ký Registry HKCU\\Run)", state.config.start_with_windows, pal, emerald, SettingsAction::ToggleStartup);
        y = self.icon_toggle_row(y, area, "sun", amber, "Ánh sáng ấm bảo vệ mắt (Night Light)", "Giảm ánh sáng xanh bằng bộ lọc gamma gốc Windows, tự khôi phục khi thoát", state.config.night_light_warm, pal, amber, SettingsAction::ToggleNightLight);
        y = self.icon_toggle_row(y, area, "layout", accent, "Nhường cạnh trên thông minh (Adaptive Edge-Yield)", "Tự thu thành sợi chỉ sáng khi mở trình duyệt/IDE, tự ẩn trong game toàn màn hình", state.config.auto_peek_on_other_app, pal, accent, SettingsAction::ToggleAutoPeek);
        y = self.icon_toggle_row(y, area, "shield", emerald, "Khiên tàng hình (WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S)", "Ẩn hoàn toàn cửa sổ MeNotch khỏi Zoom, Teams, Discord, OBS khi chia sẻ màn hình", state.config.stealth_shield, pal, emerald, SettingsAction::ToggleStealth);
        y = self.icon_toggle_row(y, area, "bolt", amber, "Chế độ tiết kiệm pin Laptop (Eco Mode)", "Tạm dừng sóng ánh sáng động khi dùng pin để giảm CPU nghỉ về ~0%", state.config.eco_laptop_mode, pal, amber, SettingsAction::ToggleEco);
        y = self.icon_toggle_row(y, area, "coffee", accent, "Giữ sáng màn hình (Keep Awake)", "Ngăn Windows tắt màn hình tự động khi đang đọc tài liệu hoặc họp", state.config.keep_awake, pal, accent, SettingsAction::ToggleKeepAwake);
        y
    }

    // =========================================================================
    // SECTION 10: GIỚI THIỆU & PHÍM TẮT
    // =========================================================================
    fn draw_about(&mut self, state: &AppState, area: Rect, mut y: f32, pal: &Palette, accent: Rgba, emerald: Rgba, sky: Rgba) -> f32 {
        self.renderer.draw_text("Giới thiệu & Phím tắt", Rect::new(area.x, y, area.w, 26.0), 19.0, 700, pal.ink, 0, false);
        y += 40.0;

        let hero = Rect::new(area.x, y, area.w, 82.0);
        self.draw_card(hero, 14.0, pal, None, false);
        let b = Rect::new(hero.x + 16.0, hero.y + 18.0, 46.0, 46.0);
        self.renderer.fill_round_rect(b, 12.0, Rgba::from_hex("#0a0f1c").unwrap());
        draw_me_mascot(&self.renderer, b.x + 23.0, b.y + 23.0, MascotSize::Sm, &state.config, accent, 0.18, 0.0, 0.0, false, false, 0.0);
        self.renderer.draw_text("MeNotch", Rect::new(b.right() + 14.0, hero.y + 16.0, 120.0, 24.0), 17.0, 700, pal.ink, 0, false);
        let ver = Rect::new(b.right() + 104.0, hero.y + 19.0, 96.0, 20.0);
        self.renderer.fill_round_rect(ver, 10.0, accent.with_alpha(0.18));
        self.renderer.draw_text("v1.1.0 Rust", ver, 10.0, 700, accent, 1, false);
        self.renderer.draw_text("Notch thông minh thuần Rust + Direct2D 1.1 · ~19–26 MB RAM · 0 MB WebView2 · 0 MB .NET", Rect::new(b.right() + 14.0, hero.y + 44.0, hero.w - 94.0, 20.0), 11.0, 400, pal.muted, 0, false);
        y += 96.0;

        // Clear visual Shortcuts & Gestures cheatsheet with keycap pills!
        self.renderer.draw_text("PHÍM TẮT TOÀN CỤC & THAO TÁC", Rect::new(area.x, y, area.w, 16.0), 9.6, 700, pal.muted, 0, false);
        y += 20.0;

        let rows: &[(&[&str], &str, &str)] = &[
            (&["Ctrl", "Alt", "N"], "Mở rộng / Thu gọn Notch", "Gọi nhanh thanh Notch từ bất kỳ ứng dụng hoặc game nào"),
            (&["Ctrl", "Alt", "M"], "Tắt / Bật Micro toàn cục", "Tắt mic khẩn cấp khi đang họp (hiện chấm đỏ trên Mẻ)"),
            (&["Ctrl", "Alt", "S"], "Khiên tàng hình (Stealth)", "Ẩn Notch khỏi màn hình chia sẻ Zoom, Teams, Discord, OBS"),
            (&["Esc"], "Đóng / Hủy thao tác", "Bỏ chọn ô nhập liệu, tắt hút màu hoặc thu gọn Notch"),
            (&["Ctrl", "V"], "Dán nhanh văn bản / Key", "Dán nội dung Clipboard vào ô chat AI, lịch hoặc API Key"),
            (&["Kéo chuột"], "Di chuyển & đổi kích thước", "Kéo viên thuốc ở chế độ Tự do · Kéo viền để chỉnh dài/rộng"),
            (&["Cuộn chuột"], "Cuộn thanh Tab & danh sách", "Cuộn ngang các tab trên Notch hoặc cuộn tin nhắn / lời nhạc"),
        ];
        let row_h = 40.0;
        let card_h = (rows.len() as f32) * row_h + 12.0;
        let sc_card = Rect::new(area.x, y, area.w, card_h);
        self.draw_card(sc_card, 14.0, pal, None, false);

        for (i, &(keys, title, desc)) in rows.iter().enumerate() {
            let ry = sc_card.y + 6.0 + (i as f32) * row_h;
            if i > 0 {
                self.renderer.draw_line(sc_card.x + 14.0, ry, sc_card.right() - 14.0, ry, pal.card_border, 1.0);
            }
            // Left crisp keycap pills (max width 152px so descriptions align strictly!)
            let mut kx = sc_card.x + 14.0;
            for (ki, k) in keys.iter().enumerate() {
                if ki > 0 {
                    self.renderer.draw_text("+", Rect::new(kx, ry + 9.0, 9.0, 22.0), 9.5, 600, pal.muted, 1, false);
                    kx += 10.0;
                }
                let kw = (self.renderer.measure_text_width(k, 10.0, 700).ceil() + 14.0).max(28.0);
                let kr = Rect::new(kx, ry + 9.0, kw, 22.0);
                self.renderer.fill_round_rect(kr, 6.0, if pal.light { Rgba::new(0.06, 0.09, 0.16, 0.07) } else { pal.white.with_alpha(0.09) });
                self.renderer.stroke_round_rect(kr, 6.0, if pal.light { Rgba::new(0.06, 0.09, 0.16, 0.18) } else { pal.white.with_alpha(0.20) }, 1.0);
                self.renderer.draw_text(k, kr, 9.8, 700, pal.ink, 1, false);
                kx += kw + 3.0;
            }
            // Clear title + subtitle columns
            let tx = sc_card.x + 168.0;
            let tw = (sc_card.right() - tx - 14.0).max(160.0);
            self.renderer.draw_text(title, Rect::new(tx, ry + 4.0, tw, 17.0), 11.4, 700, pal.ink, 0, false);
            self.renderer.draw_text(desc, Rect::new(tx, ry + 20.0, tw, 16.0), 9.9, 400, pal.muted, 0, false);
        }
        y += card_h + 16.0;

        // 3 Equal Quick Links row below
        self.renderer.draw_text("LIÊN KẾT & THƯ MỤC LƯU TRỮ", Rect::new(area.x, y, area.w, 16.0), 9.6, 700, pal.muted, 0, false);
        y += 20.0;
        let gap = 10.0;
        let cw3 = (area.w - gap * 2.0) / 3.0;
        for (i, (title, sub, ico, col, act)) in [
            ("Thư mục ảnh chụp", "Pictures\\MeNotch · PNG", "camera", emerald, SettingsAction::OpenPicturesDir),
            ("Thư mục video quay", "Videos\\MeNotch · MP4", "video", accent, SettingsAction::OpenVideosDir),
            ("Mã nguồn GitHub", "Maihuy211/MeNotch · MIT", "sparkle", sky, SettingsAction::OpenUrl("https://github.com/Maihuy211/MeNotch".into())),
        ]
        .into_iter()
        .enumerate()
        {
            let cr = Rect::new(area.x + (i as f32) * (cw3 + gap), y, cw3, 62.0);
            self.draw_card(cr, 12.0, pal, None, true);
            let ib = Rect::new(cr.x + 12.0, cr.y + 16.0, 30.0, 30.0);
            self.renderer.fill_round_rect(ib, 8.0, col.with_alpha(0.16));
            draw_icon(&self.renderer, ico, ib.x + 15.0, ib.y + 15.0, 14.0, col);
            self.renderer.draw_text(title, Rect::new(ib.right() + 10.0, cr.y + 12.0, cw3 - 58.0, 18.0), 11.4, 700, pal.ink, 0, false);
            self.renderer.draw_text(sub, Rect::new(ib.right() + 10.0, cr.y + 31.0, cw3 - 58.0, 18.0), 9.8, 400, pal.muted, 0, false);
            self.hits.push(SettingsHit { rect: cr, action: act, cursor: CursorKind::Hand });
        }
        y + 78.0
    }

    pub fn audit_hits(&self) -> (usize, Vec<String>) {
        let mut errors = Vec::new();
        for (idx, h) in self.hits.iter().enumerate() {
            if h.rect.w < 12.0 || h.rect.h < 12.0 {
                errors.push(format!("Section {:?} hit #{idx} too small: {:.1}x{:.1}", self.section, h.rect.w, h.rect.h));
            }
            if h.rect.right() > self.client_w + 2.0 || h.rect.x < -2.0 {
                errors.push(format!("Section {:?} hit #{idx} clipped X: [{:.1}..{:.1}] (w={:.1})", self.section, h.rect.x, h.rect.right(), self.client_w));
            }
        }
        if self.section == SettingsSection::AiHub {
            let has_gem_model = self.hits.iter().any(|h| matches!(&h.action, SettingsAction::SelectAiModel(id) if id == "gemini-3.5-flash-lite"));
            let has_paste_save = self.hits.iter().any(|h| matches!(&h.action, SettingsAction::PasteKeyAndSave(p) if p == "gemini"));
            let has_save = self.hits.iter().any(|h| matches!(&h.action, SettingsAction::SaveKeyFromInput(p) if p == "gemini"));
            let has_input = self.hits.iter().any(|h| matches!(&h.action, SettingsAction::FocusTextField(InputFieldId::ApiKey(p)) if p == "gemini"));
            if !has_gem_model { errors.push("AiHub missing Gemini 3.5 Flash-Lite selector".into()); }
            if !has_paste_save { errors.push("AiHub missing Gemini PasteKeyAndSave button".into()); }
            if !has_save { errors.push("AiHub missing Gemini SaveKeyFromInput button".into()); }
            if !has_input { errors.push("AiHub missing Gemini API Key text box".into()); }
        }
        (self.hits.len(), errors)
    }

    pub fn apply_pending(&mut self, state: &mut AppState, main_hwnd: HWND) -> (bool, bool, bool) {
        if self.pending_actions.is_empty() {
            return (self.dirty, false, false);
        }
        let mut trig_shot = false;
        let mut trig_rec = false;
        while !self.pending_actions.is_empty() {
            let actions: Vec<_> = self.pending_actions.drain(..).collect();
            for act in actions {
                match act {
                SettingsAction::SelectSection(s) => {
                    if self.section != s {
                        self.page_trans_dir = if (s as u8) > (self.section as u8) { 1.0 } else { -1.0 };
                        self.page_trans_t = 0.0;
                    }
                    self.section = s;
                    self.main_scroll = 0.0;
                    self.focused_field = None;
                }
                SettingsAction::ToggleLightTheme(l) => {
                    state.config.settings_light_theme = l;
                    set_dwm_dark_titlebar(self.hwnd, !l);
                    state.config.save();
                }
                SettingsAction::SetLanguage(lang) => {
                    state.config.language = lang;
                    state.config.save();
                    let title_h = HSTRING::from(
                        crate::i18n::translate(lang, "MeNotch — Trung tâm Cài đặt").as_ref(),
                    );
                    unsafe {
                        let _ = SetWindowTextW(self.hwnd, &title_h);
                    }
                }
                SettingsAction::SetNotchStyle(st) => {
                    state.config.notch_style = st;
                    if st == NotchStyle::Classic && state.config.notch_anchor == NotchAnchor::Free {
                        state.config.notch_anchor = NotchAnchor::Center;
                    }
                    state.config.save();
                    state.peek_revealed = true;
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::SetNotchSurface(surf) => {
                    state.config.set_surface(surf);
                    state.config.save();
                    state.peek_revealed = true;
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::SetNotchAnchor(anc) => {
                    state.config.notch_anchor = anc;
                    state.config.save();
                    state.peek_revealed = true;
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::ToggleGlass => {
                    let next = if state.config.notch_surface == NotchSurface::Frosted {
                        NotchSurface::Classic
                    } else {
                        NotchSurface::Frosted
                    };
                    state.config.set_surface(next);
                    state.config.save();
                }
                SettingsAction::ToggleClockInPill => { state.config.show_clock_in_pill = !state.config.show_clock_in_pill; state.config.save(); }
                SettingsAction::ToggleDynamicAura => { state.config.dynamic_album_aura = !state.config.dynamic_album_aura; state.config.save(); }
                SettingsAction::SetNotchSize(sz) => {
                    state.config.notch_size = sz;
                    state.config.notch_width_offset = 0;
                    state.config.notch_height_offset = 0;
                    state.config.save();
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::AdjustWidthOffset(d) => {
                    state.config.notch_width_offset = (state.config.notch_width_offset + d).clamp(-120, 160);
                    state.config.save();
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::AdjustHeightOffset(d) => {
                    state.config.notch_height_offset = (state.config.notch_height_offset + d).clamp(-45, 140);
                    state.config.save();
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::AdjustPillWidth(d) => {
                    state.config.pill_width_offset = (state.config.pill_width_offset + d).clamp(-60, 120);
                    state.config.save();
                    if !state.pinned_open {
                        state.expanded = false;
                    }
                    state.peek_revealed = true;
                }
                SettingsAction::ResetSize => {
                    state.config.notch_size = NotchSize::Standard;
                    state.config.notch_width_offset = 0;
                    state.config.notch_height_offset = 0;
                    state.config.pill_width_offset = 0;
                    state.config.pill_height_offset = 0;
                    state.config.save();
                    state.expanded = true;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(4));
                }
                SettingsAction::SelectColor(id) => { state.config.sync_color_from_preset(&id); state.config.save(); }
                SettingsAction::AdjustGlow(d) => { state.config.glow_intensity = (state.config.glow_intensity as i32 + d as i32).clamp(0, 100) as u8; state.config.save(); }
                SettingsAction::SetGlowPercent(v) => { state.config.glow_intensity = v.clamp(0, 100); state.config.save(); }
                SettingsAction::SetAppBackground(bg) => { state.config.app_background = bg; state.config.save(); }
                SettingsAction::PickCustomWallpaper => {
                    if let Some(path) = pick_image_file_dialog(self.hwnd) {
                        state.config.custom_wallpaper_path = path;
                        state.config.app_background = AppBackground::CustomImage;
                        state.config.save();
                        state.push_hud(crate::state::HudKind::Toast, "Đã cập nhật ảnh nền MeNotch", 1.0, false);
                    }
                }
                SettingsAction::AdjustBackgroundOpacity(d) => {
                    state.config.background_opacity = (state.config.background_opacity as i32 + d as i32).clamp(15, 85) as u8;
                    state.config.save();
                }
                SettingsAction::SetBackgroundOpacityPercent(v) => {
                    state.config.background_opacity = v.clamp(15, 85);
                    state.config.save();
                }
                SettingsAction::ApplyMascotPreset(id) => { apply_mascot_preset(&mut state.config, id); state.config.save(); }
                SettingsAction::SetMascotSilhouette(s) => { state.config.mascot_style = s; state.config.save(); }
                SettingsAction::SetMascotEye(e) => { state.config.mascot_eye_style = e; state.config.save(); }
                SettingsAction::SetMascotAccessory(a) => { state.config.mascot_accessory = a; state.config.save(); }
                SettingsAction::SetMascotMode(m) => { state.config.mascot_mode = m; state.config.save(); }
                SettingsAction::SetMascotColor(c) => { state.config.sync_color_from_mascot(&c); state.config.save(); }
                SettingsAction::AdjustMascotScale(d) => { state.config.mascot_scale = (state.config.mascot_scale as i32 + d as i32).clamp(80, 140) as u8; state.config.save(); }
                SettingsAction::AdjustMascotGlow(d) => { state.config.mascot_glow = (state.config.mascot_glow as i32 + d as i32).clamp(0, 100) as u8; state.config.save(); }
                SettingsAction::ToggleTab(id) => {
                    if let Some(pos) = state.config.enabled_tabs.iter().position(|x| x == &id) {
                        if state.config.enabled_tabs.len() > 1 { state.config.enabled_tabs.remove(pos); }
                    } else {
                        state.config.enabled_tabs.push(id);
                    }
                    state.config.save();
                }
                SettingsAction::SetCoreTabs => {
                    state.config.enabled_tabs = CORE_TAB_IDS.iter().map(|s| (*s).to_string()).collect();
                    if !state.config.enabled_tabs.iter().any(|x| x == &state.active_tab) {
                        state.active_tab = "music".into();
                    }
                    state.config.save();
                }
                SettingsAction::SetAllTabs => {
                    state.config.enabled_tabs = ALL_TABS.iter().map(|t| t.id.to_string()).collect();
                    state.config.save();
                }
                SettingsAction::ToggleNotifPrivacy => { state.config.notification_privacy_mode = !state.config.notification_privacy_mode; state.config.save(); }
                SettingsAction::ToggleNotifSound => { state.config.notification_sound_enabled = !state.config.notification_sound_enabled; state.config.save(); }
                SettingsAction::ToggleDnd => { state.config.do_not_disturb = !state.config.do_not_disturb; state.config.save(); }
                SettingsAction::SetNotifFilterOnlySelected(v) => { state.config.notif_filter_only_selected = v; state.config.save(); }
                SettingsAction::ToggleNotifApp(name) => {
                    if let Some(p) = state.config.notif_disabled_apps.iter().position(|x| x == &name) {
                        state.config.notif_disabled_apps.remove(p);
                    } else {
                        state.config.notif_disabled_apps.push(name);
                    }
                    state.config.save();
                }
                SettingsAction::AddCustomWeb => {
                    let raw_name = state.input_buffers.remove(&InputFieldId::CustomWebName).unwrap_or_default();
                    let raw_url = state.input_buffers.remove(&InputFieldId::CustomWebUrl).unwrap_or_default();
                    let url_t = raw_url.trim();
                    if !url_t.is_empty() {
                        let url = if url_t.starts_with("http://") || url_t.starts_with("https://") {
                            url_t.to_string()
                        } else {
                            format!("https://{url_t}")
                        };
                        let name = if raw_name.trim().is_empty() {
                            url.trim_start_matches("https://").trim_start_matches("http://").split('/').next().unwrap_or("Web").to_string()
                        } else {
                            raw_name.trim().to_string()
                        };
                        let colors = ["#38bdf8", "#34d399", "#fb7185", "#c084fc", "#fbbf24"];
                        let col = colors[state.config.custom_web_sources.len() % colors.len()].to_string();
                        state.config.custom_web_sources.push(CustomWebSource {
                            id: format!("web_{}", chrono::Local::now().timestamp_millis()),
                            name,
                            url,
                            color_hex: col,
                        });
                        state.config.save();
                        self.focused_field = None;
                    }
                }
                SettingsAction::DeleteCustomWeb(id) => {
                    state.config.custom_web_sources.retain(|w| w.id != id);
                    state.config.save();
                }
                SettingsAction::SetAmbientSound(idx) => {
                    let kind = AmbientSoundKind::from_u8(idx);
                    state.ambient_sound = kind;
                    set_ambient_sound(kind, &state.config.custom_ambient_path);
                }
                SettingsAction::PickCustomAmbientSound => {
                    if let Some(path) = pick_audio_file_dialog(self.hwnd) {
                        state.config.custom_ambient_path = path.clone();
                        state.config.save();
                        state.ambient_sound = AmbientSoundKind::Custom;
                        set_ambient_sound(AmbientSoundKind::Custom, &path);
                        state.push_hud(crate::state::HudKind::Toast, "Đang phát âm thanh nền riêng", 1.0, false);
                    }
                }
                SettingsAction::SetAlarmSoundKind(k) => {
                    state.config.alarm_sound_kind = k;
                    state.config.save();
                    crate::services::sound::play_alarm_sound(k, &state.config.custom_alarm_path);
                }
                SettingsAction::PickCustomAlarmSound => {
                    if let Some(p) = pick_audio_file_dialog(self.hwnd) {
                        state.config.custom_alarm_path = p.clone();
                        state.config.alarm_sound_kind = 4;
                        state.config.save();
                        crate::services::sound::play_alarm_sound(4, &p);
                    }
                }
                SettingsAction::PreviewAlarmSound => {
                    crate::services::sound::play_alarm_sound(
                        state.config.alarm_sound_kind,
                        &state.config.custom_alarm_path,
                    );
                }
                SettingsAction::SelectAiModel(m) => { state.config.ai_model_id = m; state.config.save(); }
                SettingsAction::FocusTextField(f) => {
                    self.focused_field = Some(f.clone());
                    state.focused_input = Some(f);
                }
                SettingsAction::TextPaste(f, txt) => {
                    state.input_buffers.entry(f).or_default().push_str(txt.trim());
                }
                SettingsAction::TextChar(f, ch) => {
                    if ch == '\x08' {
                        if let Some(buf) = state.input_buffers.get_mut(&f) { buf.pop(); }
                    } else if ch == '\r' || ch == '\n' {
                        match &f {
                            InputFieldId::ApiKey(prov) => {
                                let p = prov.clone();
                                let val = state.input_buffers.remove(&f).unwrap_or_default();
                                if !val.trim().is_empty() { state.secrets.set_key(&p, &val); }
                                self.focused_field = None;
                            }
                            InputFieldId::CustomWebName | InputFieldId::CustomWebUrl => {
                                self.pending_actions.push(SettingsAction::AddCustomWeb);
                            }
                            _ => {}
                        }
                    } else if !ch.is_control() {
                        state.input_buffers.entry(f).or_default().push(ch);
                    }
                }
                SettingsAction::PasteKeyAndSave(p) => {
                    if let Some(txt) = read_clipboard_text(self.hwnd) {
                        let cleaned = txt.trim();
                        if !cleaned.is_empty() {
                            state.secrets.set_key(&p, cleaned);
                            state.input_buffers.remove(&InputFieldId::ApiKey(p.clone()));
                            state.push_hud(crate::state::HudKind::Toast, format!("Đã dán & mã hóa DPAPI khóa {}", p.to_uppercase()), 1.0, false);
                        }
                    }
                    self.focused_field = None;
                }
                SettingsAction::SaveKeyFromInput(p) => {
                    let field = InputFieldId::ApiKey(p.clone());
                    let val = state.input_buffers.remove(&field).unwrap_or_default();
                    if !val.trim().is_empty() {
                        state.secrets.set_key(&p, &val);
                        state.push_hud(crate::state::HudKind::Toast, format!("Đã mã hóa DPAPI khóa {}", p.to_uppercase()), 1.0, false);
                    }
                    self.focused_field = None;
                }
                SettingsAction::ToggleCaptureCursor => { state.config.capture_cursor = !state.config.capture_cursor; state.config.save(); }
                SettingsAction::ToggleCaptureHideNotch => { state.config.capture_hide_notch = !state.config.capture_hide_notch; state.config.save(); }
                SettingsAction::ToggleCaptureBorder => { state.config.capture_rec_border = !state.config.capture_rec_border; state.config.save(); }
                SettingsAction::ToggleCaptureSysAudio => { state.config.capture_sys_audio = !state.config.capture_sys_audio; state.config.save(); }
                SettingsAction::ToggleCaptureMicAudio => { state.config.capture_mic_audio = !state.config.capture_mic_audio; state.config.save(); }
                SettingsAction::ToggleCaptureAutoShelf => { state.config.capture_auto_shelf = !state.config.capture_auto_shelf; state.config.save(); }
                SettingsAction::SetCaptureFps(f) => { state.config.capture_fps = f; state.config.save(); }
                SettingsAction::TriggerScreenshot => trig_shot = true,
                SettingsAction::TriggerRecord => trig_rec = true,
                SettingsAction::OpenStudioTab(sub) => {
                    state.expanded = true;
                    state.active_tab = "studio".into();
                    state.studio_sub_tab = sub;
                    state.leave_deadline = Some(std::time::Instant::now() + std::time::Duration::from_secs(6));
                }
                SettingsAction::OpenPicturesDir => open_folder(&pictures_dir()),
                SettingsAction::OpenVideosDir => open_folder(&videos_dir()),
                SettingsAction::ToggleAutoPeek => { state.config.auto_peek_on_other_app = !state.config.auto_peek_on_other_app; state.config.save(); }
                SettingsAction::ToggleStealth => {
                    state.config.stealth_shield = !state.config.stealth_shield;
                    crate::win32::set_stealth_shield(main_hwnd, state.config.stealth_shield);
                    state.config.save();
                }
                SettingsAction::ToggleEco => { state.config.eco_laptop_mode = !state.config.eco_laptop_mode; state.config.save(); }
                SettingsAction::ToggleKeepAwake => { state.config.keep_awake = !state.config.keep_awake; state.config.save(); }
                SettingsAction::ToggleNightLight => {
                    state.config.night_light_warm = !state.config.night_light_warm;
                    set_night_light_warm(state.config.night_light_warm);
                    state.config.save();
                }
                SettingsAction::ToggleStartup => {
                    let next = !state.config.start_with_windows;
                    if set_startup_enabled(next) {
                        state.config.start_with_windows = next;
                        state.config.save();
                    }
                }
                SettingsAction::OpenUrl(u) => open_external_url(&u),
                SettingsAction::SideScrollbar => {}
                SettingsAction::ExitApp => unsafe { let _ = DestroyWindow(main_hwnd); },
                }
            }
        }
        (true, trig_shot, trig_rec)
    }
}

fn apply_mascot_preset(cfg: &mut AppConfig, id: u8) {
    cfg.mascot_mode = MascotMode::Reactive;
    match id {
        0 => { cfg.mascot_style = MascotSilhouette::Classic; cfg.mascot_eye_style = MascotEyeStyle::Round; cfg.mascot_accessory = MascotAccessory::None; cfg.sync_color_from_preset("midnight-ink"); }
        1 => { cfg.mascot_style = MascotSilhouette::Cyber; cfg.mascot_eye_style = MascotEyeStyle::CatSlit; cfg.mascot_accessory = MascotAccessory::Headphones; cfg.sync_color_from_mascot("#38bdf8"); }
        2 => { cfg.mascot_style = MascotSilhouette::Chibi; cfg.mascot_eye_style = MascotEyeStyle::Star; cfg.mascot_accessory = MascotAccessory::Crown; cfg.sync_color_from_mascot("#fbbf24"); }
        3 => { cfg.mascot_style = MascotSilhouette::Classic; cfg.mascot_eye_style = MascotEyeStyle::Round; cfg.mascot_accessory = MascotAccessory::Glasses; cfg.sync_color_from_mascot("#34d399"); }
        4 => { cfg.mascot_style = MascotSilhouette::Pixel; cfg.mascot_eye_style = MascotEyeStyle::Pixel; cfg.mascot_accessory = MascotAccessory::Halo; cfg.sync_color_from_mascot("#c084fc"); }
        _ => { cfg.mascot_style = MascotSilhouette::Minimal; cfg.mascot_eye_style = MascotEyeStyle::Happy; cfg.mascot_accessory = MascotAccessory::Bow; cfg.sync_color_from_mascot("#fb7185"); }
    }
}

impl Drop for SettingsWindow {
    fn drop(&mut self) {
        unsafe {
            SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
            if !self.closed {
                let _ = DestroyWindow(self.hwnd);
            }
        }
    }
}

unsafe extern "system" fn settings_wnd_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SettingsWindow;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wp, lp);
    }
    let win = &mut *ptr;
    let notify_main = |w: &SettingsWindow| {
        if !w.main_hwnd.0.is_null() && w.wake_msg != 0 {
            let _ = PostMessageW(w.main_hwnd, w.wake_msg, None, None);
        }
    };
    match msg {
        WM_MOUSEMOVE => {
            let lx = ((lp.0 as i32 & 0xFFFF) as i16 as f32) / win.dpi_scale;
            let ly = (((lp.0 as i32 >> 16) & 0xFFFF) as i16 as f32) / win.dpi_scale;
            win.mouse_x = lx;
            win.mouse_y = ly;

            // Smooth real-time dragging for Sidebar vertical scrollbar!
            if let Some((grab_off_y, thumb_h, track_y, track_h)) = win.side_bar_drag {
                let travel = (track_h - thumb_h).max(1.0);
                let next_y = (ly - track_y - grab_off_y).clamp(0.0, travel);
                let old_scroll = win.side_scroll;
                win.side_scroll = (next_y / travel) * win.side_max_scroll;
                win.nav_pill_y -= win.side_scroll - old_scroll;
                win.cursor = CursorKind::Hand;
                win.dirty = true;
                notify_main(win);
                return LRESULT(0);
            }

            // Smooth real-time dragging for Settings sliders (Glow intensity & App background opacity!)
            if let Some((kind, tx, tw)) = win.active_slider_drag {
                let frac = ((lx - tx) / tw.max(1.0)).clamp(0.0, 1.0);
                let act = if kind == 0 {
                    SettingsAction::SetGlowPercent((frac * 100.0).round() as u8)
                } else {
                    SettingsAction::SetBackgroundOpacityPercent((15.0 + frac * 70.0).round() as u8)
                };
                win.pending_actions.push(act);
                win.cursor = CursorKind::Hand;
                win.dirty = true;
                notify_main(win);
                return LRESULT(0);
            }

            let hit_idx = win.hits.iter().rposition(|h| h.rect.contains(lx, ly));
            win.cursor = hit_idx.map(|i| win.hits[i].cursor).unwrap_or(CursorKind::Arrow);

            // Prevent 500-1000Hz WM_MOUSEMOVE storms from spiking CPU!
            // Only redraw on mouse move if the hovered control changed OR (in Mascot Studio) at <= 33fps.
            let now = std::time::Instant::now();
            let hover_changed = hit_idx != win.hovered_hit_idx;
            win.hovered_hit_idx = hit_idx;
            let mascot_live = win.section == SettingsSection::Mascot
                && now.duration_since(win.last_hover_render_t) >= std::time::Duration::from_millis(30);
            if hover_changed || mascot_live {
                win.last_hover_render_t = now;
                win.dirty = true;
                notify_main(win);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wp.0 >> 16) & 0xFFFF) as u16 as i16;
            let step = (delta as f32 / 120.0) * 54.0;
            if win.mouse_x < SIDEBAR_W {
                let old_scroll = win.side_scroll;
                win.side_scroll = (win.side_scroll - step).clamp(0.0, win.side_max_scroll);
                win.nav_pill_y -= win.side_scroll - old_scroll;
            } else {
                win.main_scroll = (win.main_scroll - step).clamp(0.0, win.main_max_scroll);
            }
            win.dirty = true;
            notify_main(win);
            LRESULT(0)
        }
        WM_SETCURSOR => {
            let cid = match win.cursor {
                CursorKind::Hand => IDC_HAND,
                CursorKind::IBeam => IDC_IBEAM,
                _ => IDC_ARROW,
            };
            if let Ok(c) = LoadCursorW(None, cid) {
                SetCursor(c);
            }
            LRESULT(1)
        }
        WM_LBUTTONDOWN => {
            let lx = ((lp.0 as i32 & 0xFFFF) as i16 as f32) / win.dpi_scale;
            let ly = (((lp.0 as i32 >> 16) & 0xFFFF) as i16 as f32) / win.dpi_scale;
            if let Some(hit) = win.hits.iter().rev().find(|h| h.rect.contains(lx, ly)) {
                match hit.action {
                    SettingsAction::SetGlowPercent(_) => {
                        let tx = hit.rect.x + 6.0;
                        let tw = (hit.rect.w - 12.0).max(1.0);
                        let frac = ((lx - tx) / tw).clamp(0.0, 1.0);
                        win.active_slider_drag = Some((0, tx, tw));
                        win.focused_field = None;
                        win.pending_actions.push(SettingsAction::SetGlowPercent((frac * 100.0).round() as u8));
                        SetCapture(hwnd);
                    }
                    SettingsAction::SetBackgroundOpacityPercent(_) => {
                        let tx = hit.rect.x + 6.0;
                        let tw = (hit.rect.w - 12.0).max(1.0);
                        let frac = ((lx - tx) / tw).clamp(0.0, 1.0);
                        win.active_slider_drag = Some((1, tx, tw));
                        win.focused_field = None;
                        win.pending_actions.push(SettingsAction::SetBackgroundOpacityPercent((15.0 + frac * 70.0).round() as u8));
                        SetCapture(hwnd);
                    }
                    SettingsAction::SideScrollbar => {
                        let track_y = hit.rect.y;
                        let track_h = hit.rect.h.max(1.0);
                        let total_h = (track_h + 12.0 + win.side_max_scroll).max(1.0);
                        let thumb_ratio = ((track_h + 12.0) / total_h).clamp(0.22, 0.85);
                        let thumb_h = (track_h * thumb_ratio).max(28.0);
                        let travel = (track_h - thumb_h).max(1.0);
                        let cur_thumb_y = if win.side_max_scroll > 0.0 {
                            (win.side_scroll / win.side_max_scroll).clamp(0.0, 1.0) * travel
                        } else {
                            0.0
                        };
                        let click_y = ly - track_y;
                        let grab_off_y = if click_y >= cur_thumb_y && click_y <= cur_thumb_y + thumb_h {
                            click_y - cur_thumb_y
                        } else {
                            let g = thumb_h * 0.5;
                            let next_y = (click_y - g).clamp(0.0, travel);
                            let old_scroll = win.side_scroll;
                            win.side_scroll = (next_y / travel) * win.side_max_scroll;
                            win.nav_pill_y -= win.side_scroll - old_scroll;
                            g
                        };
                        win.side_bar_drag = Some((grab_off_y, thumb_h, track_y, track_h));
                        win.focused_field = None;
                        SetCapture(hwnd);
                    }
                    SettingsAction::FocusTextField(ref f) => {
                        // Focus immediately so rapid Ctrl+V / typing NEVER drops!
                        win.focused_field = Some(f.clone());
                        win.pending_actions.push(hit.action.clone());
                    }
                    _ => {
                        win.focused_field = None;
                        win.pending_actions.push(hit.action.clone());
                    }
                }
                win.dirty = true;
            } else {
                win.focused_field = None;
                win.dirty = true;
            }
            notify_main(win);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if win.active_slider_drag.take().is_some() || win.side_bar_drag.take().is_some() {
                let _ = ReleaseCapture();
                win.dirty = true;
                notify_main(win);
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wp.0 as u16;
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            if ctrl && vk == b'V' as u16 {
                if let Some(ref f) = win.focused_field {
                    if let Some(txt) = read_clipboard_text(hwnd) {
                        win.pending_actions.push(SettingsAction::TextPaste(f.clone(), txt));
                        win.dirty = true;
                        notify_main(win);
                    }
                }
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some(ch) = char::from_u32(wp.0 as u32) {
                if let Some(ref f) = win.focused_field {
                    win.pending_actions.push(SettingsAction::TextChar(f.clone(), ch));
                    win.dirty = true;
                    notify_main(win);
                }
            }
            LRESULT(0)
        }
        WM_PAINT => DefWindowProcW(hwnd, msg, wp, lp),
        WM_CLOSE => {
            win.closed = true;
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            win.closed = true;
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
