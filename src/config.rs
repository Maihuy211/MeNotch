use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AppLanguage {
    #[default]
    Vi,
    En,
    Ja,
    Ko,
    Zh,
}

impl AppLanguage {
    pub const ALL: [Self; 5] = [Self::Vi, Self::En, Self::Ja, Self::Ko, Self::Zh];

    pub const fn code(self) -> &'static str {
        match self {
            Self::Vi => "VI",
            Self::En => "EN",
            Self::Ja => "JA",
            Self::Ko => "KO",
            Self::Zh => "ZH",
        }
    }

    pub const fn native_name(self) -> &'static str {
        match self {
            Self::Vi => "Tiếng Việt",
            Self::En => "English",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::Zh => "简体中文",
        }
    }

    pub const fn idx(self) -> Option<usize> {
        match self {
            Self::Vi => None,
            Self::En => Some(0),
            Self::Ja => Some(1),
            Self::Ko => Some(2),
            Self::Zh => Some(3),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotchStyle {
    Classic,
    Floating,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotchSurface {
    Classic,
    Smoky,
    Frosted,
    Liquid,
    Light,
}

impl Default for NotchSurface {
    fn default() -> Self {
        Self::Classic
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotchAnchor {
    Left,
    Center,
    Right,
    Free,
}

impl Default for NotchAnchor {
    fn default() -> Self {
        Self::Center
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NotchSize {
    Compact,
    Standard,
    Wide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MascotMode {
    Awake,
    Sleepy,
    Reactive,
    Off,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MascotSilhouette {
    Classic,
    Cyber,
    Chibi,
    Minimal,
    Pixel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MascotEyeStyle {
    Round,
    CatSlit,
    Happy,
    Star,
    Pixel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MascotAccessory {
    None,
    Headphones,
    Crown,
    Glasses,
    Halo,
    Bow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppBackground {
    CatAurora,
    Obsidian,
    Starfield,
    AuroraWaves,
    CyberGrid,
    CustomImage,
}

fn default_app_background() -> AppBackground {
    AppBackground::Obsidian
}

fn default_background_opacity() -> u8 {
    48
}

fn default_free_pos() -> i32 {
    -1
}

pub const CORE_TAB_IDS: &[&str] = &[
    "music",
    "widgets",
    "focus",
    "tasks",
    "ai",
    "utilities",
];

#[derive(Debug, Clone, Copy)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn with_alpha(self, a: f32) -> Self {
        Self { a, ..self }
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let s = hex.trim().strip_prefix('#')?;
        if s.len() != 6 {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&s[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&s[4..6], 16).ok()? as f32 / 255.0;
        Some(Self::new(r, g, b, 1.0))
    }

    pub fn from_hex_or(hex: &str, fallback: Self) -> Self {
        Self::from_hex(hex).unwrap_or(fallback)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ColorPresetDef {
    pub id: &'static str,
    pub name_vi: &'static str,
    pub colors: [&'static str; 3],
}

pub const COLOR_PRESETS: &[ColorPresetDef] = &[
    ColorPresetDef { id: "midnight-ink", name_vi: "Đen Tối Giản", colors: ["#94a3b8", "#475569", "#1e293b"] },
    ColorPresetDef { id: "nusa-ocean", name_vi: "Đại Dương", colors: ["#19b8ff", "#2d5bff", "#7b4bff"] },
    ColorPresetDef { id: "cyber-cat", name_vi: "Cực Quang Tím", colors: ["#c084fc", "#8b5cf6", "#38bdf8"] },
    ColorPresetDef { id: "sakura-cat", name_vi: "Hoa Anh Đào", colors: ["#fb7185", "#ec4899", "#f472b6"] },
    ColorPresetDef { id: "mint-leaf", name_vi: "Lá Bạc Hà", colors: ["#34d399", "#10b981", "#06b6d4"] },
    ColorPresetDef { id: "solar-amber", name_vi: "Hổ Phách", colors: ["#fbbf24", "#f59e0b", "#f97316"] },
    ColorPresetDef { id: "crimson-neon", name_vi: "Đỏ Neon", colors: ["#ff4d5a", "#f43f5e", "#fb7185"] },
    ColorPresetDef { id: "arctic-frost", name_vi: "Băng Bạc", colors: ["#f8fafc", "#94a3b8", "#60a5fa"] },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomWebSource {
    pub id: String,
    pub name: String,
    pub url: String,
    pub color_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub notch_style: NotchStyle,
    #[serde(default)]
    pub notch_surface: NotchSurface,
    #[serde(default)]
    pub notch_anchor: NotchAnchor,
    #[serde(default = "default_free_pos")]
    pub free_pos_x: i32,
    #[serde(default = "default_free_pos")]
    pub free_pos_y: i32,
    pub notch_glass_surface: bool,
    pub notch_size: NotchSize,
    pub notch_width_offset: i32,
    pub notch_height_offset: i32,
    pub pill_width_offset: i32,
    pub pill_height_offset: i32,
    pub color_preset: String,
    pub custom_glow_primary: String,
    pub custom_glow_secondary: String,
    pub glow_intensity: u8,
    pub dynamic_album_aura: bool,
    pub show_clock_in_pill: bool,
    pub auto_peek_on_other_app: bool,
    pub eco_laptop_mode: bool,
    pub do_not_disturb: bool,
    pub stealth_shield: bool,
    pub keep_awake: bool,
    pub mascot_mode: MascotMode,
    pub mascot_style: MascotSilhouette,
    pub mascot_eye_style: MascotEyeStyle,
    pub mascot_accessory: MascotAccessory,
    pub mascot_color: String,
    pub mascot_scale: u8,
    pub mascot_glow: u8,
    pub notification_privacy_mode: bool,
    pub notification_sound_enabled: bool,
    pub ai_model_id: String,
    pub capture_cursor: bool,
    pub capture_hide_notch: bool,
    pub capture_rec_border: bool,
    pub capture_sys_audio: bool,
    pub capture_mic_audio: bool,
    pub capture_auto_shelf: bool,
    pub capture_fps: u32,
    pub weather_city: String,
    pub water_goal_ml: u32,
    pub notif_filter_only_selected: bool,
    pub notif_disabled_apps: Vec<String>,
    pub custom_web_sources: Vec<CustomWebSource>,
    pub night_light_warm: bool,
    pub start_with_windows: bool,
    pub settings_light_theme: bool,
    #[serde(default)]
    pub language: AppLanguage,
    #[serde(default = "default_app_background")]
    pub app_background: AppBackground,
    #[serde(default)]
    pub custom_wallpaper_path: String,
    #[serde(default)]
    pub custom_ambient_path: String,
    #[serde(default)]
    pub alarm_sound_kind: u8,
    #[serde(default)]
    pub custom_alarm_path: String,
    #[serde(default = "default_background_opacity")]
    pub background_opacity: u8,
    pub enabled_tabs: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            notch_style: NotchStyle::Classic,
            notch_surface: NotchSurface::Classic,
            notch_anchor: NotchAnchor::Center,
            free_pos_x: -1,
            free_pos_y: -1,
            notch_glass_surface: false,
            notch_size: NotchSize::Standard,
            notch_width_offset: 0,
            notch_height_offset: 0,
            pill_width_offset: 0,
            pill_height_offset: 0,
            color_preset: "midnight-ink".to_string(),
            custom_glow_primary: "#94a3b8".to_string(),
            custom_glow_secondary: "#1e293b".to_string(),
            glow_intensity: 50,
            dynamic_album_aura: true,
            show_clock_in_pill: true,
            auto_peek_on_other_app: true,
            eco_laptop_mode: false,
            do_not_disturb: false,
            stealth_shield: false,
            keep_awake: false,
            mascot_mode: MascotMode::Reactive,
            mascot_style: MascotSilhouette::Classic,
            mascot_eye_style: MascotEyeStyle::Round,
            mascot_accessory: MascotAccessory::None,
            mascot_color: String::new(),
            mascot_scale: 100,
            mascot_glow: 80,
            notification_privacy_mode: false,
            notification_sound_enabled: true,
            ai_model_id: "gemini-3.5-flash-lite".to_string(),
            capture_cursor: true,
            capture_hide_notch: false,
            capture_rec_border: true,
            capture_sys_audio: true,
            capture_mic_audio: false,
            capture_auto_shelf: true,
            capture_fps: 60,
            weather_city: "Hanoi".to_string(),
            water_goal_ml: 2000,
            notif_filter_only_selected: false,
            notif_disabled_apps: Vec::new(),
            custom_web_sources: Vec::new(),
            night_light_warm: false,
            start_with_windows: false,
            settings_light_theme: false,
            language: AppLanguage::Vi,
            app_background: AppBackground::Obsidian,
            custom_wallpaper_path: String::new(),
            custom_ambient_path: String::new(),
            alarm_sound_kind: 0,
            custom_alarm_path: String::new(),
            background_opacity: 48,
            enabled_tabs: CORE_TAB_IDS.iter().map(|s| (*s).to_string()).collect(),
        }
    }
}

impl AppConfig {
    pub fn is_free_floating(&self) -> bool {
        self.notch_style == NotchStyle::Floating && self.notch_anchor == NotchAnchor::Free
    }

    pub fn set_surface(&mut self, surf: NotchSurface) {
        self.notch_surface = surf;
        self.notch_glass_surface = matches!(surf, NotchSurface::Frosted | NotchSurface::Liquid);
    }

    pub fn resolve_glow_palette(&self) -> [Rgba; 3] {
        let fallback = [
            Rgba::from_hex("#19b8ff").unwrap(),
            Rgba::from_hex("#2d5bff").unwrap(),
            Rgba::from_hex("#7b4bff").unwrap(),
        ];
        if self.color_preset == "custom" {
            let p = Rgba::from_hex_or(&self.custom_glow_primary, fallback[0]);
            let s = Rgba::from_hex_or(&self.custom_glow_secondary, fallback[2]);
            return [p, p, s];
        }
        if let Some(hit) = COLOR_PRESETS.iter().find(|c| c.id == self.color_preset) {
            return [
                Rgba::from_hex_or(hit.colors[0], fallback[0]),
                Rgba::from_hex_or(hit.colors[1], fallback[1]),
                Rgba::from_hex_or(hit.colors[2], fallback[2]),
            ];
        }
        fallback
    }

    pub fn config_path() -> PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("MeNotch-rs").join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = serde_json::from_str::<AppConfig>(&raw) {
                cfg.clamp_values();
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn clamp_values(&mut self) {
        self.notch_width_offset = self.notch_width_offset.clamp(-120, 160);
        self.notch_height_offset = self.notch_height_offset.clamp(-45, 140);
        self.pill_width_offset = self.pill_width_offset.clamp(-60, 120);
        self.pill_height_offset = self.pill_height_offset.clamp(-4, 16);
        self.glow_intensity = self.glow_intensity.min(100);
        self.mascot_scale = self.mascot_scale.clamp(80, 140);
        self.mascot_glow = self.mascot_glow.min(100);
        self.background_opacity = self.background_opacity.clamp(15, 85);
        if self.ai_model_id.starts_with("gemini-") && self.ai_model_id != "gemini-3.5-flash-lite" {
            self.ai_model_id = "gemini-3.5-flash-lite".to_string();
        }
        if self.enabled_tabs.is_empty() {
            self.enabled_tabs = Self::default().enabled_tabs;
        }
        if self.notch_style == NotchStyle::Classic && self.notch_anchor == NotchAnchor::Free {
            self.notch_anchor = NotchAnchor::Center;
        }
    }

    /// Syncs BOTH Mẻ's accent and the main Notch/Settings color theme when picking a color in Mascot Studio.
    pub fn sync_color_from_mascot(&mut self, hex: &str) {
        let cleaned = hex.trim();
        self.mascot_color = cleaned.to_string();
        if cleaned.is_empty() {
            return;
        }
        match cleaned.to_ascii_lowercase().as_str() {
            "#38bdf8" | "#19b8ff" => {
                self.color_preset = "nusa-ocean".into();
            }
            "#fb7185" => {
                self.color_preset = "sakura-cat".into();
            }
            "#c084fc" => {
                self.color_preset = "cyber-cat".into();
            }
            "#fbbf24" => {
                self.color_preset = "solar-amber".into();
            }
            "#34d399" => {
                self.color_preset = "mint-leaf".into();
            }
            "#f8fafc" | "#ffffff" | "#e2e8f0" => {
                self.color_preset = "arctic-frost".into();
            }
            _ => {
                self.color_preset = "custom".into();
                self.custom_glow_primary = cleaned.to_string();
                self.custom_glow_secondary = cleaned.to_string();
            }
        }
    }

    /// Syncs the main Notch preset AND clears any stale mascot color override so Mẻ always matches.
    pub fn sync_color_from_preset(&mut self, preset_id: &str) {
        self.color_preset = preset_id.to_string();
        self.mascot_color.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_all_color_presets() {
        for preset in COLOR_PRESETS {
            let mut cfg = AppConfig::default();
            cfg.color_preset = preset.id.to_string();
            let [a, b, c] = cfg.resolve_glow_palette();
            assert!(a.a == 1.0 && b.a == 1.0 && c.a == 1.0);
        }
    }

    #[test]
    fn clamps_offsets_to_safe_bounds() {
        let mut cfg = AppConfig::default();
        cfg.notch_width_offset = -999;
        cfg.notch_height_offset = 999;
        cfg.mascot_scale = 200;
        cfg.clamp_values();
        assert_eq!(cfg.notch_width_offset, -120);
        assert_eq!(cfg.notch_height_offset, 140);
        assert_eq!(cfg.mascot_scale, 140);
    }

    #[test]
    fn default_and_migrated_gemini_model_is_3_5_flash_lite() {
        let def = AppConfig::default();
        assert_eq!(def.ai_model_id, "gemini-3.5-flash-lite");

        for legacy in ["gemini-2.5-flash", "gemini-2.5-flash-lite", "gemini-2.0-flash", "gemini-3.1-flash-lite-preview"] {
            let mut cfg = AppConfig::default();
            cfg.ai_model_id = legacy.to_string();
            cfg.clamp_values();
            assert_eq!(cfg.ai_model_id, "gemini-3.5-flash-lite");
        }

        let mut openai = AppConfig::default();
        openai.ai_model_id = "gpt-4o-mini".to_string();
        openai.clamp_values();
        assert_eq!(openai.ai_model_id, "gpt-4o-mini");
    }

    #[test]
    fn mascot_and_main_colors_stay_in_sync() {
        let mut cfg = AppConfig::default();
        cfg.sync_color_from_mascot("#c084fc");
        assert_eq!(cfg.mascot_color, "#c084fc");
        assert_eq!(cfg.color_preset, "cyber-cat");
        let [p0, _, _] = cfg.resolve_glow_palette();
        let expected = Rgba::from_hex("#c084fc").unwrap();
        assert!((p0.r - expected.r).abs() < 0.01 && (p0.b - expected.b).abs() < 0.01);

        cfg.sync_color_from_preset("sakura-cat");
        assert_eq!(cfg.color_preset, "sakura-cat");
        assert!(cfg.mascot_color.is_empty());
    }

    #[test]
    fn notch_surface_and_anchor_defaults_and_sync() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.notch_surface, NotchSurface::Classic);
        assert_eq!(cfg.notch_anchor, NotchAnchor::Center);
        assert!(!cfg.notch_glass_surface);

        cfg.set_surface(NotchSurface::Liquid);
        assert_eq!(cfg.notch_surface, NotchSurface::Liquid);
        assert!(cfg.notch_glass_surface);

        cfg.set_surface(NotchSurface::Light);
        assert_eq!(cfg.notch_surface, NotchSurface::Light);
        assert!(!cfg.notch_glass_surface);
    }
}
