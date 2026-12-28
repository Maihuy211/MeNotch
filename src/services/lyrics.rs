use serde_json::Value;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone)]
pub struct LyricWord {
    pub time_secs: f64,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct LyricLine {
    pub time_secs: f64,
    pub text: String,
    pub words: Vec<LyricWord>,
}

#[derive(Debug, Clone, Default)]
pub struct LyricsData {
    pub track_key: u64,
    pub loading: bool,
    pub synced: bool,
    pub lines: Vec<LyricLine>,
}

impl LyricsData {
    /// Returns the active lyric index for the current playback position (seconds).
    pub fn active_index(&self, pos_secs: f64) -> Option<usize> {
        if self.lines.is_empty() {
            return None;
        }
        if !self.synced {
            return Some(0);
        }
        // Match exact SMTC playback timestamp (no premature look-ahead!)
        let idx = self.lines.partition_point(|l| l.time_secs <= pos_secs);
        if idx == 0 {
            Some(0)
        } else {
            Some(idx - 1)
        }
    }

    pub fn active_line_text(&self, pos_secs: f64) -> Option<&str> {
        let i = self.active_index(pos_secs)?;
        let line = self.lines.get(i)?;
        if self.synced && pos_secs + 0.5 < self.lines[0].time_secs {
            return None;
        }
        Some(line.text.as_str())
    }

    /// Computes smooth 0.0..=1.0 karaoke sweep progress for line `index` at `pos_secs`.
    /// Uses exact Enhanced LRC `<mm:ss.xx>` word timestamps when present, or natural vocal
    /// cadence bounded by the next line's timestamp for standard LRC lines.
    pub fn line_progress(&self, pos_secs: f64, index: usize) -> f32 {
        let Some(line) = self.lines.get(index) else {
            return 0.0;
        };
        if !self.synced {
            return 1.0;
        }
        let t = pos_secs;
        if t <= line.time_secs {
            return 0.0;
        }

        let next_t = self
            .lines
            .get(index + 1)
            .map(|n| n.time_secs)
            .unwrap_or(line.time_secs + 5.0);

        // 1. Enhanced LRC word-by-word timestamps (<mm:ss.xx>) if present
        if line.words.len() >= 2 {
            let total_chars: usize = line.words.iter().map(|w| w.text.chars().count()).sum();
            if total_chars > 0 {
                let mut acc_chars = 0usize;
                for (wi, w) in line.words.iter().enumerate() {
                    let w_end = line
                        .words
                        .get(wi + 1)
                        .map(|nw| nw.time_secs)
                        .unwrap_or(next_t.min(w.time_secs + 0.9));
                    let w_chars = w.text.chars().count();
                    if t < w_end {
                        let local = ((t - w.time_secs) / (w_end - w.time_secs).max(0.08))
                            .clamp(0.0, 1.0);
                        let prog = (acc_chars as f64 + (w_chars as f64) * local)
                            / (total_chars as f64);
                        return prog.clamp(0.0, 1.0) as f32;
                    }
                    acc_chars += w_chars;
                }
                return 1.0;
            }
        }

        // 2. Smooth beat-matched sweep for standard LRC lines:
        // Pace across the actual line window (time until next line) so the highlight
        // flows continuously and never races ahead and freezes early!
        let gap = (next_t - line.time_secs).max(0.6);
        let sing_dur = (gap - 0.10).clamp(0.55, 8.0);
        ((t - line.time_secs) / sing_dur).clamp(0.0, 1.0) as f32
    }

    /// Returns 3 -> 2 -> 1 karaoke beat-in countdown dots during instrumental intros
    /// (before first line) or long >4s breaks before the next verse.
    pub fn intro_countdown(&self, pos_secs: f64) -> Option<u8> {
        if !self.synced || self.lines.is_empty() {
            return None;
        }
        let first_t = self.lines[0].time_secs;
        if pos_secs < first_t {
            let rem = first_t - pos_secs;
            if rem > 0.1 && rem <= 3.6 {
                return Some((rem / 1.1).ceil().clamp(1.0, 3.0) as u8);
            }
            return None;
        }
        let idx = self.active_index(pos_secs)?;
        if let Some(next) = self.lines.get(idx + 1) {
            let gap = next.time_secs - self.lines[idx].time_secs;
            let rem = next.time_secs - pos_secs;
            if gap >= 5.5 && rem > 0.1 && rem <= 3.3 {
                return Some((rem / 1.1).ceil().clamp(1.0, 3.0) as u8);
            }
        }
        None
    }
}

pub struct LyricsRequest {
    pub track_key: u64,
    pub title: String,
    pub artist: String,
    pub duration_secs: f64,
}

pub struct LyricsService {
    pub req_tx: Sender<LyricsRequest>,
    pub resp_rx: Receiver<LyricsData>,
}

/// Cleans YouTube/Spotify decorations like "(Official Music Video)", "[Lyrics]", "ft. ..."
/// and splits "Artist - Song Title" when artist metadata is empty or a channel name.
pub fn normalize_track_query(raw_title: &str, raw_artist: &str) -> (String, String) {
    let strip_brackets = |s: &str| -> String {
        let mut out = String::with_capacity(s.len());
        let mut depth_p = 0i32;
        let mut depth_b = 0i32;
        for ch in s.chars() {
            match ch {
                '(' => depth_p += 1,
                ')' => depth_p = (depth_p - 1).max(0),
                '[' | '【' => depth_b += 1,
                ']' | '】' => depth_b = (depth_b - 1).max(0),
                _ if depth_p == 0 && depth_b == 0 => out.push(ch),
                _ => {}
            }
        }
        out.split('|').next().unwrap_or(&out).trim().to_string()
    };

    let clean_t = strip_brackets(raw_title);
    let mut clean_a = strip_brackets(raw_artist);
    for suffix in [" - Topic", " Official", " VEVO", "VEVO"] {
        if let Some(stripped) = clean_a.strip_suffix(suffix) {
            clean_a = stripped.trim().to_string();
        }
    }

    // YouTube titles often embed "Artist - Track Title" inside the title
    if let Some((lhs, rhs)) = clean_t.split_once(" - ") {
        let l = lhs.trim();
        let r = rhs.trim();
        if !l.is_empty() && !r.is_empty() {
            if clean_a.is_empty()
                || clean_a.eq_ignore_ascii_case("YouTube")
                || clean_a.to_lowercase().contains("music")
                || clean_a.to_lowercase().contains("channel")
            {
                return (r.to_string(), l.to_string());
            }
            // If artist matches left side, keep clean right side as track name
            if clean_a.to_lowercase().contains(&l.to_lowercase())
                || l.to_lowercase().contains(&clean_a.to_lowercase())
            {
                return (r.to_string(), clean_a);
            }
        }
    }

    (clean_t, clean_a)
}

fn parse_time_tag(tag: &str) -> Option<f64> {
    let (m_str, s_str) = tag.split_once(':')?;
    let m = m_str.trim().parse::<f64>().ok()?;
    let s = s_str.trim().parse::<f64>().ok()?;
    Some(m * 60.0 + s)
}

/// Parses inline Enhanced LRC word tags (`<mm:ss.xx>word`) into word list + clean plain text.
fn parse_enhanced_words(raw: &str, line_start: f64) -> (String, Vec<LyricWord>) {
    if !raw.contains('<') {
        return (raw.trim().to_string(), Vec::new());
    }
    let mut words = Vec::new();
    let mut clean = String::with_capacity(raw.len());
    let mut rest = raw;
    let mut cur_ts = line_start;

    while let Some(lt) = rest.find('<') {
        let before = &rest[..lt];
        if !before.is_empty() {
            clean.push_str(before);
            words.push(LyricWord {
                time_secs: cur_ts,
                text: before.to_string(),
            });
        }
        let after_lt = &rest[lt + 1..];
        if let Some(gt) = after_lt.find('>') {
            let tag = &after_lt[..gt];
            if let Some(ts) = parse_time_tag(tag) {
                cur_ts = ts;
            }
            rest = &after_lt[gt + 1..];
        } else {
            clean.push_str(&rest[lt..]);
            rest = "";
            break;
        }
    }
    if !rest.is_empty() {
        clean.push_str(rest);
        words.push(LyricWord {
            time_secs: cur_ts,
            text: rest.to_string(),
        });
    }
    (clean.trim().to_string(), words)
}

/// Parses standard LRC (`[mm:ss.xx] text`) & Enhanced LRC (`[mm:ss.xx]<mm:ss.xx>word ...`).
pub fn parse_lrc(lrc: &str) -> Vec<LyricLine> {
    let mut out = Vec::new();
    for raw_line in lrc.lines() {
        let mut rest = raw_line.trim();
        if rest.is_empty() {
            continue;
        }
        let mut timestamps = Vec::new();
        while rest.starts_with('[') {
            if let Some(end) = rest.find(']') {
                let tag = &rest[1..end];
                if let Some(ts) = parse_time_tag(tag) {
                    timestamps.push(ts);
                }
                rest = rest[end + 1..].trim_start();
            } else {
                break;
            }
        }
        let raw_text = rest.trim();
        if !raw_text.is_empty() && !timestamps.is_empty() {
            for ts in timestamps {
                let (text, words) = parse_enhanced_words(raw_text, ts);
                if !text.is_empty() {
                    out.push(LyricLine {
                        time_secs: ts,
                        text,
                        words,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.time_secs.partial_cmp(&b.time_secs).unwrap_or(std::cmp::Ordering::Equal));
    out
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn winhttp_get_https(host: &str, path: &str) -> Option<(u32, String)> {
    unsafe {
        let session = WinHttpOpen(
            w!("MeNotch/3.0 (https://github.com/Maihuy211/MeNotch)"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return None;
        }
        let h_host = HSTRING::from(host);
        let conn = WinHttpConnect(session, &h_host, 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return None;
        }
        let h_path = HSTRING::from(path);
        let req = WinHttpOpenRequest(
            conn,
            w!("GET"),
            &h_path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let sent = WinHttpSendRequest(req, None, None, 0, 0, 0);
        if sent.is_err() || WinHttpReceiveResponse(req, std::ptr::null_mut()).is_err() {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return None;
        }

        let mut status: u32 = 0;
        let mut slen = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut _),
            &mut slen,
            std::ptr::null_mut(),
        );

        let mut bytes = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            let chunk = avail.min(32768) as usize;
            let mut buf = vec![0u8; chunk];
            let mut read = 0u32;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, chunk as u32, &mut read).is_err()
                || read == 0
            {
                break;
            }
            bytes.extend_from_slice(&buf[..read as usize]);
            if bytes.len() > 512 * 1024 {
                break;
            }
        }

        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
        Some((status, String::from_utf8_lossy(&bytes).to_string()))
    }
}

fn extract_lyrics_from_item(v: &Value, track_key: u64) -> Option<LyricsData> {
    if let Some(synced) = v["syncedLyrics"].as_str() {
        let lines = parse_lrc(synced);
        if !lines.is_empty() {
            return Some(LyricsData {
                track_key,
                loading: false,
                synced: true,
                lines,
            });
        }
    }
    if let Some(plain) = v["plainLyrics"].as_str() {
        let lines: Vec<LyricLine> = plain
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .enumerate()
            .map(|(i, l)| LyricLine {
                time_secs: i as f64,
                text: l.to_string(),
                words: Vec::new(),
            })
            .collect();
        if !lines.is_empty() {
            return Some(LyricsData {
                track_key,
                loading: false,
                synced: false,
                lines,
            });
        }
    }
    None
}

fn fetch_lrclib_lyrics(req: &LyricsRequest) -> LyricsData {
    let (track, artist) = normalize_track_query(&req.title, &req.artist);
    if track.is_empty() {
        return LyricsData {
            track_key: req.track_key,
            ..Default::default()
        };
    }

    // 1. Exact LRCLIB match first (fastest & most accurate synced timestamps)
    if !artist.is_empty() {
        let mut path = format!(
            "/api/get?track_name={}&artist_name={}",
            percent_encode(&track),
            percent_encode(&artist)
        );
        if req.duration_secs > 15.0 {
            path.push_str(&format!("&duration={}", req.duration_secs.round() as u32));
        }
        if let Some((200, body)) = winhttp_get_https("lrclib.net", &path) {
            if let Ok(v) = serde_json::from_str::<Value>(&body) {
                if let Some(data) = extract_lyrics_from_item(&v, req.track_key) {
                    return data;
                }
            }
        }
    }

    // 2. Fuzzy search fallback (handles YouTube covers, Vietnamese titles, featured artists!)
    let q = if artist.is_empty() {
        track.clone()
    } else {
        format!("{track} {artist}")
    };
    let search_path = format!("/api/search?q={}", percent_encode(&q));
    if let Some((200, body)) = winhttp_get_https("lrclib.net", &search_path) {
        if let Ok(Value::Array(items)) = serde_json::from_str::<Value>(&body) {
            // Prefer first result with genuine syncedLyrics, matching duration closest if available
            let mut best_synced: Option<(f64, LyricsData)> = None;
            let mut first_plain: Option<LyricsData> = None;
            for item in items.iter().take(8) {
                if let Some(data) = extract_lyrics_from_item(item, req.track_key) {
                    if data.synced {
                        let d_diff = item["duration"]
                            .as_f64()
                            .map(|d| (d - req.duration_secs).abs())
                            .unwrap_or(999.0);
                        if best_synced.as_ref().is_none_or(|(best_d, _)| d_diff < *best_d) {
                            best_synced = Some((d_diff, data));
                        }
                    } else if first_plain.is_none() {
                        first_plain = Some(data);
                    }
                }
            }
            if let Some((_, data)) = best_synced {
                return data;
            }
            if let Some(data) = first_plain {
                return data;
            }
        }
    }

    LyricsData {
        track_key: req.track_key,
        loading: false,
        synced: false,
        lines: Vec::new(),
    }
}

impl LyricsService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<LyricsRequest>();
        let (resp_tx, resp_rx) = mpsc::channel::<LyricsData>();

        thread::Builder::new()
            .name("menotch-lyrics".into())
            .spawn(move || {
                while let Ok(mut req) = req_rx.recv() {
                    // Coalesce rapid track skips so we only query the latest track
                    while let Ok(newer) = req_rx.try_recv() {
                        req = newer;
                    }
                    let data = fetch_lrclib_lyrics(&req);
                    let _ = resp_tx.send(data);
                    unsafe {
                        let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                    }
                }
            })
            .ok();

        Self { req_tx, resp_rx }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lrc_timestamps_and_tracks_active_line() {
        let lrc = "[00:12.50] Dòng đầu tiên\n[00:18.00] Mỗi đêm mình anh u hoài\n[00:24.20] Nên dừng lại hay yêu chẳng ngần ngại?";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 3);
        let data = LyricsData {
            track_key: 1,
            loading: false,
            synced: true,
            lines,
        };
        assert_eq!(data.active_line_text(13.0), Some("Dòng đầu tiên"));
        assert_eq!(data.active_line_text(18.1), Some("Mỗi đêm mình anh u hoài"));
        assert_eq!(data.active_line_text(25.0), Some("Nên dừng lại hay yêu chẳng ngần ngại?"));
    }

    #[test]
    fn normalizes_youtube_mv_titles_cleanly() {
        let (t, a) = normalize_track_query("OSAD - Như Một Người Rừng (Official MV) [4K]", "OSAD Official");
        assert_eq!(t, "Như Một Người Rừng");
        assert_eq!(a, "OSAD");
    }

    #[test]
    fn karaoke_sweep_progress_and_enhanced_word_tags_work() {
        let lrc = "[00:10.00]<00:10.00>Anh <00:11.00>yêu <00:12.00>em\n[00:15.00]Mỗi đêm mình anh u hoài\n[00:22.00]Nên dừng lại hay yêu";
        let lines = parse_lrc(lrc);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].text, "Anh yêu em");
        assert_eq!(lines[0].words.len(), 3);
        let data = LyricsData {
            track_key: 7,
            loading: false,
            synced: true,
            lines,
        };
        let p_mid = data.line_progress(11.4, 0);
        assert!(p_mid > 0.35 && p_mid < 0.85, "expected mid-line sweep, got {p_mid}");
        assert_eq!(data.line_progress(14.5, 0), 1.0);
        let p_std = data.line_progress(16.2, 1);
        assert!(p_std > 0.14 && p_std < 0.25, "expected beat-matched sweep at 1.2s/6.9s, got {p_std}");
        let p_end = data.line_progress(21.5, 1);
        assert!(p_end > 0.90, "expected sweep near completion right before next line, got {p_end}");
        assert_eq!(data.intro_countdown(8.0), Some(2));
        assert_eq!(data.intro_countdown(20.0), Some(2));
    }
}
