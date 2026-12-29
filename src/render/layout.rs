use crate::state::{InputFieldId, ResizeEdge, SliderKind};

#[derive(Debug, Clone, Copy, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(self) -> f32 {
        self.y + self.h
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }

    pub fn inset(self, dx: f32, dy: f32) -> Self {
        Self {
            x: self.x + dx,
            y: self.y + dy,
            w: (self.w - dx * 2.0).max(0.0),
            h: (self.h - dy * 2.0).max(0.0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorKind {
    Arrow,
    Hand,
    IBeam,
    Grab,
    Grabbing,
    ResizeEW,
    ResizeNS,
    ResizeNWSE,
    ResizeNESW,
}

#[derive(Debug, Clone)]
pub enum HitAction {
    ExpandNotch,
    SelectTab(String),
    ToggleDnd,
    ToggleMicMute,
    TogglePin,
    OpenSettingsWindow,
    OpenSettingsSection(u8),
    MediaPrev,
    MediaPlayPause,
    MediaNext,
    MediaCycleSource,
    MediaSeekDelta(f64),
    MediaSeekTo(f64),
    ToggleMusicLyrics,
    ToggleKaraokeStage,
    LyricOffsetDelta(f64),
    LyricOffsetReset,
    ToggleMasterMute,
    ToggleAppMute(String),
    ToggleNotchStyle(bool),
    ToggleGlassSurface,
    ToggleStealthShield,
    ToggleKeepAwake,
    ToggleAutoPeek,
    ToggleEcoMode,
    SelectColorPreset(String),
    SelectMascotSilhouette(usize),
    SelectMascotEye(usize),
    SelectMascotAccessory(usize),
    OpenExternalUrl(String),
    ResetSize,
    NavStrip,
    NavScrollbar { track_left: f32, track_w: f32, thumb_left_pct: f32, thumb_w_pct: f32 },
    Slider { kind: SliderKind, track_left: f32, track_w: f32 },
    Resize(ResizeEdge),

    // Text inputs
    FocusInput(InputFieldId),

    // AI Chat
    AiToggleModelPicker,
    AiSelectModel(String),
    AiQuickPrompt(String),
    AiToggleHistory,
    AiNewThread,
    AiSelectThread(String),
    AiDeleteThread(String),
    AiClearThreads,
    AiSend,

    // Notifications
    NotifTogglePrivacy,
    NotifToggleSound,
    NotifRefresh,
    NotifClearAll,
    NotifDismiss(String),
    NotifOpenFromBanner,

    // Calendar & Tasks
    CalPrevMonth,
    CalNextMonth,
    CalJumpToday,
    CalSelectDate(String),
    TaskAdd,
    TaskToggle(String),
    TaskDelete(String),
    TaskTimeTogglePicker,
    TaskTimeFocusPart(u8), // Direct digit typing inside HH/MM/SS
    TaskTimeStep(u8, i32), // part: 0=hour, 1=min, 2=sec; delta: +1/-1
    TaskTimeSetAmPm(bool), // is_pm
    TaskAlarmCycleSound,
    TaskAlarmPickCustomSound,
    TaskTimeAdjust(i32),
    TaskTimePreset(u32, u32),
    TaskTimeClear,
    TaskAlarmDone(String),
    TaskAlarmSnooze(String),
    TaskAlarmDismiss(String),
    TaskAlarmDelete(String),

    // Pomodoro, Water & Quick Timer
    PomoSetMode(u8),
    PomoToggle,
    PomoReset,
    WaterDelta(i8),
    QuickTimerStart(u32),
    QuickTimerCancel,

    // Laptop Tools & Ambient Sound
    SetAmbientSound(u8),
    ToggleNightLight,
    OpenMsSettings(String),
    LockWorkstation,
    LaunchCommand(String),

    // Shelf & Clipboard
    ShelfSubTab(u8),
    ShelfClearAll,
    ShelfOpenFile(String),
    ShelfRevealFile(String),
    ShelfShareFileQr(String),
    ShelfDeleteFile(String),
    ClipCopy(String),
    ClipTogglePin(String),
    ClipDelete(String),

    // Studio (Capture, Teleprompter, LAN QR)
    OpenStudioSubTab(u8),
    StudioSubTab(u8),
    StudioSnipEdit,
    CaptureScreenshot,
    CaptureToggleRecord,
    CaptureToggleCursor,
    CaptureToggleHideNotch,
    CaptureOpenFolder(String),
    CaptureOpenPicturesDir,
    CaptureOpenVideosDir,
    PrompterToggle,
    PrompterReset,
    PrompterSpeedDelta(f32),
    LanPickAndShareFile,
    LanStopShare,

    // Vault (OTP, Link Triage, TTL)
    VaultSubTab(u8),
    OtpToggleAddForm,
    OtpCopy(String),
    OtpAdd,
    OtpDelete(String),
    LinkInspectRun,
    TtlAdd(u64),
    TtlDelete(String),

    // Agents & Utilities
    AgentsRefresh,
    AgentFocusWindow(u32),
    UtilRunOcr,
    UtilShowOcrBar(bool),
    UtilCopyText(String),
    UtilToggleEyedropper,
    UtilSelectSavedColor(String),
    UtilDeleteSavedColor(String),
    HeaderDrag,
}

impl HitAction {
    pub fn hover_key(&self) -> String {
        format!("{self:?}")
    }
}

#[derive(Debug, Clone)]
pub struct HitBox {
    pub rect: Rect,
    pub action: HitAction,
    pub cursor: CursorKind,
    pub z_order: i32,
}

#[derive(Default)]
pub struct FrameLayout {
    pub shell_rect: Rect,
    pub total_hit_rect: Rect,
    pub nav_strip_rect: Rect,
    pub scroll_list_rect: Rect,
    pub hit_boxes: Vec<HitBox>,
}

impl FrameLayout {
    pub fn clear(&mut self) {
        self.hit_boxes.clear();
        self.shell_rect = Rect::default();
        self.total_hit_rect = Rect::default();
        self.nav_strip_rect = Rect::default();
        self.scroll_list_rect = Rect::default();
    }

    pub fn push(&mut self, rect: Rect, action: HitAction, cursor: CursorKind, z_order: i32) {
        self.hit_boxes.push(HitBox {
            rect,
            action,
            cursor,
            z_order,
        });
    }

    pub fn hit_test(&self, x: f32, y: f32) -> Option<&HitBox> {
        let mut best: Option<&HitBox> = None;
        for hb in &self.hit_boxes {
            if hb.rect.contains(x, y) {
                match best {
                    None => best = Some(hb),
                    Some(prev) if hb.z_order >= prev.z_order => best = Some(hb),
                    _ => {}
                }
            }
        }
        best
    }
}
