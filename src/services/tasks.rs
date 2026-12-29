use chrono::{Datelike, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskItem {
    pub id: String,
    pub date_iso: String, // YYYY-MM-DD
    pub title: String,
    pub done: bool,
    #[serde(default)]
    pub due_time: Option<String>, // Optional "HH:MM" alarm time
    #[serde(default)]
    pub reminded: bool,
}

pub fn parse_hhmmss(s: &str) -> Option<(u32, u32, u32)> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    let parts: Vec<&str> = trimmed.split(':').collect();
    let (hh, mm, ss) = match parts.as_slice() {
        [h, m, sec] => (
            h.trim().parse::<u32>().ok()?,
            m.trim().parse::<u32>().ok()?,
            sec.trim().parse::<u32>().ok()?,
        ),
        [h, m] => (
            h.trim().parse::<u32>().ok()?,
            m.trim().parse::<u32>().ok()?,
            0,
        ),
        [digits] if digits.chars().all(|c| c.is_ascii_digit()) && digits.len() == 6 => (
            digits[0..2].parse::<u32>().ok()?,
            digits[2..4].parse::<u32>().ok()?,
            digits[4..6].parse::<u32>().ok()?,
        ),
        [digits] if digits.chars().all(|c| c.is_ascii_digit()) && digits.len() == 4 => (
            digits[0..2].parse::<u32>().ok()?,
            digits[2..4].parse::<u32>().ok()?,
            0,
        ),
        _ => return None,
    };
    if hh < 24 && mm < 60 && ss < 60 {
        Some((hh, mm, ss))
    } else {
        None
    }
}

pub fn format_hhmmss(h: u32, m: u32, s: u32) -> String {
    format!("{:02}:{:02}:{:02}", h % 24, m % 60, s % 60)
}

pub fn shift_hhmmss(h: u32, m: u32, s: u32, delta_secs: i32) -> (u32, u32, u32) {
    let total = (h as i32) * 3600 + (m as i32) * 60 + (s as i32) + delta_secs;
    let wrapped = total.rem_euclid(24 * 3600);
    let nh = (wrapped / 3600) as u32;
    let nm = ((wrapped % 3600) / 60) as u32;
    let ns = (wrapped % 60) as u32;
    (nh, nm, ns)
}

/// Converts 24-hour `0..=23` to international 12-hour `(1..=12, is_pm)`.
pub fn to_12h(h24: u32) -> (u32, bool) {
    let h = h24 % 24;
    let is_pm = h >= 12;
    let h12 = match h % 12 {
        0 => 12,
        x => x,
    };
    (h12, is_pm)
}

/// Converts international 12-hour `(1..=12, is_pm)` back to 24-hour `0..=23`.
pub fn from_12h(h12: u32, is_pm: bool) -> u32 {
    let h = h12.clamp(1, 12) % 12;
    if is_pm { h + 12 } else { h }
}

/// Formats 24-hour `(h, m, s)` as `"HH:MM:SS AM/PM"` for international display.
pub fn format_12h_hhmmss(h24: u32, m: u32, s: u32) -> String {
    let (h12, is_pm) = to_12h(h24);
    let suffix = if is_pm { "PM" } else { "AM" };
    format!("{:02}:{:02}:{:02} {suffix}", h12, m % 60, s % 60)
}

/// Compact badge display: `"06:15 PM"` when seconds == 0, else `"06:15:30 PM"`.
pub fn format_12h_badge(h24: u32, m: u32, s: u32) -> String {
    let (h12, is_pm) = to_12h(h24);
    let suffix = if is_pm { "PM" } else { "AM" };
    if s % 60 == 0 {
        format!("{:02}:{:02} {suffix}", h12, m % 60)
    } else {
        format!("{:02}:{:02}:{:02} {suffix}", h12, m % 60, s % 60)
    }
}

#[allow(dead_code)]
pub fn parse_hhmm(s: &str) -> Option<(u32, u32)> {
    parse_hhmmss(s).map(|(h, m, _)| (h, m))
}

#[allow(dead_code)]
pub fn format_hhmm(h: u32, m: u32) -> String {
    format!("{:02}:{:02}", h % 24, m % 60)
}

#[allow(dead_code)]
pub fn shift_hhmm(h: u32, m: u32, delta_mins: i32) -> (u32, u32) {
    let (nh, nm, _) = shift_hhmmss(h, m, 0, delta_mins * 60);
    (nh, nm)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtlScratchItem {
    pub id: String,
    pub text: String,
    pub expires_unix: u64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SavedColor {
    pub hex: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ProductivityStore {
    pub tasks: Vec<TaskItem>,
    pub quick_notes: String,
    pub water_cups: u8,
    pub water_date_iso: String,
    pub teleprompter_script: String,
    pub ttl_items: Vec<TtlScratchItem>,
    pub saved_colors: Vec<SavedColor>,
}

impl Default for ProductivityStore {
    fn default() -> Self {
        let today = Local::now().format("%Y-%m-%d").to_string();
        Self {
            tasks: vec![TaskItem {
                id: "welcome_task".into(),
                date_iso: today.clone(),
                title: "Khám phá MeNotch Rust cùng Mẻ".into(),
                done: false,
                due_time: None,
                reminded: false,
            }],
            quick_notes: String::new(),
            water_cups: 0,
            water_date_iso: today,
            teleprompter_script: "Xin chào mọi người!\nHôm nay mình giới thiệu MeNotch phiên bản Rust thuần siêu nhẹ.\nChỉ tốn ~22 MB RAM, chạy mượt 60-120fps ngay trên cạnh trên màn hình.\nCảm ơn bạn đã theo dõi!".into(),
            ttl_items: Vec::new(),
            saved_colors: Vec::new(),
        }
    }
}

fn prod_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MeNotch-rs").join("productivity.json")
}

impl ProductivityStore {
    pub fn load() -> Self {
        if let Ok(raw) = fs::read_to_string(prod_path()) {
            if let Ok(mut s) = serde_json::from_str::<Self>(&raw) {
                let today = Local::now().format("%Y-%m-%d").to_string();
                if s.water_date_iso != today {
                    s.water_date_iso = today;
                    s.water_cups = 0;
                }
                return s;
            }
        }
        Self::default()
    }

    pub fn save(&self) {
        let p = prod_path();
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(p, json);
        }
    }

    pub fn insert_saved_color_mem(&mut self, hex: &str, r: u8, g: u8, b: u8) {
        let norm = hex.to_uppercase();
        self.saved_colors.retain(|c| !c.hex.eq_ignore_ascii_case(&norm));
        self.saved_colors.insert(0, SavedColor { hex: norm, r, g, b });
        if self.saved_colors.len() > 12 {
            self.saved_colors.truncate(12);
        }
    }

    pub fn add_saved_color(&mut self, hex: &str, r: u8, g: u8, b: u8) {
        self.insert_saved_color_mem(hex, r, g, b);
        self.save();
    }

    pub fn remove_saved_color_mem(&mut self, hex: &str) -> bool {
        let before = self.saved_colors.len();
        self.saved_colors.retain(|c| !c.hex.eq_ignore_ascii_case(hex));
        self.saved_colors.len() != before
    }

    pub fn remove_saved_color(&mut self, hex: &str) {
        if self.remove_saved_color_mem(hex) {
            self.save();
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct CalendarCell {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub in_month: bool,
}

impl CalendarCell {
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Builds 35 or 42 Monday-first calendar cells for a given (year, month)
pub fn build_month_grid(year: i32, month: u32) -> Vec<CalendarCell> {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap_or_else(|| Local::now().date_naive());
    let start_offset = first.weekday().num_days_from_monday() as i64;
    let grid_start = first - chrono::Duration::days(start_offset);
    let mut cells = Vec::with_capacity(42);
    for i in 0..42 {
        let d = grid_start + chrono::Duration::days(i);
        cells.push(CalendarCell {
            year: d.year(),
            month: d.month(),
            day: d.day(),
            in_month: d.month() == month && d.year() == year,
        });
    }
    // Trim 6th row if completely outside current month
    if cells[35..].iter().all(|c| !c.in_month) {
        cells.truncate(35);
    }
    cells
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn december_2026_calendar_starts_on_monday_t2() {
        let cells = build_month_grid(2026, 12);
        assert!(cells.len() == 35 || cells.len() == 42);
        // Dec 1, 2026 is Tuesday -> index 0 should be Nov 30, 2026 (Monday)
        assert_eq!(cells[0].iso(), "2026-11-30");
        assert!(!cells[0].in_month);
        assert_eq!(cells[1].iso(), "2026-12-01");
        assert!(cells[1].in_month);
    }

    #[test]
    fn task_hhmmss_parse_format_and_snooze_wrap_cleanly() {
        assert_eq!(parse_hhmmss("09:05:30"), Some((9, 5, 30)));
        assert_eq!(parse_hhmmss("14:20"), Some((14, 20, 0)));
        assert_eq!(parse_hhmmss("081545"), Some((8, 15, 45)));
        assert_eq!(parse_hhmmss("24:00:00"), None);
        assert_eq!(parse_hhmmss("12:60:00"), None);
        assert_eq!(shift_hhmmss(23, 58, 10, 300), (0, 3, 10));
        assert_eq!(format_hhmmss(8, 30, 5), "08:30:05");
        assert_eq!(to_12h(0), (12, false));
        assert_eq!(to_12h(11), (11, false));
        assert_eq!(to_12h(12), (12, true));
        assert_eq!(to_12h(18), (6, true));
        assert_eq!(from_12h(12, false), 0);
        assert_eq!(from_12h(12, true), 12);
        assert_eq!(from_12h(6, true), 18);
        assert_eq!(format_12h_hhmmss(18, 14, 19), "06:14:19 PM");
        assert_eq!(format_12h_badge(9, 5, 0), "09:05 AM");
        assert_eq!(format_12h_badge(18, 14, 19), "06:14:19 PM");
    }

    #[test]
    fn saved_colors_dedup_move_to_front_and_cap_at_12() {
        let mut store = ProductivityStore::default();
        for i in 0..15u8 {
            store.insert_saved_color_mem(&format!("#{:02x}1020", i), i, 16, 32);
        }
        assert_eq!(store.saved_colors.len(), 12);
        assert_eq!(store.saved_colors[0].hex, "#0E1020");
        // Re-inserting an older color promotes it to index 0 without duplicating
        store.insert_saved_color_mem("#051020", 5, 16, 32);
        assert_eq!(store.saved_colors.len(), 12);
        assert_eq!(store.saved_colors[0].hex, "#051020");
        assert!(store.remove_saved_color_mem("#051020"));
        assert_eq!(store.saved_colors.len(), 11);
        assert!(!store.remove_saved_color_mem("#FFFFFF"));
    }
}
