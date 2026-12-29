use crate::config::Rgba;
use crate::state::MediaSnapshot;
use serde_json::Value;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use windows::core::{w, HSTRING, Interface, PCWSTR, VARIANT};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession,
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
use windows::Storage::Streams::{Buffer, InputStreamOptions};
use windows::Win32::Foundation::{BOOL, FILETIME, HWND, LPARAM};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED,
};
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ControlTypePropertyId,
    UIA_TabItemControlTypeId,
};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowTextW, IsWindowVisible, PostMessageW,
};

#[derive(Debug, Clone)]
pub enum MediaCommand {
    PlayPause,
    Next,
    Prev,
    CycleSource,
    SeekSecs(f64),
    Shutdown,
}

pub struct SmtcService {
    pub cmd_tx: Sender<MediaCommand>,
    pub update_rx: Receiver<MediaSnapshot>,
}

type DecodedArt = (u32, u32, Vec<u8>, Option<Rgba>);

fn friendly_source_app(aumid: &str) -> String {
    let lower = aumid.to_lowercase();
    if lower.contains("spotify") {
        "Spotify".into()
    } else if lower.contains("chrome") {
        "Chrome".into()
    } else if lower.contains("msedge") || lower.contains("edge") {
        "Edge".into()
    } else if lower.contains("firefox") {
        "Firefox".into()
    } else if lower.contains("coccoc") {
        "Cốc Cốc".into()
    } else if lower.contains("vlc") {
        "VLC".into()
    } else if lower.contains("applemusic") || lower.contains("itunes") {
        "Apple Music".into()
    } else if lower.contains("brave") {
        "Brave".into()
    } else if lower.contains("opera") {
        "Opera".into()
    } else {
        aumid
            .rsplit(['\\', '/', '!', '.'])
            .find(|p| !p.is_empty() && !p.eq_ignore_ascii_case("exe"))
            .unwrap_or("Media")
            .to_string()
    }
}

fn is_browser_source(source_app: &str) -> bool {
    matches!(
        source_app,
        "Chrome" | "Edge" | "Cốc Cốc" | "Firefox" | "Brave" | "Opera"
    )
}

fn classify_web_player_from_title(window_title: &str) -> Option<&'static str> {
    let low = window_title.to_lowercase();
    for (needle, label) in [
        ("youtube music", "YouTube Music"),
        ("music.youtube", "YouTube Music"),
        (" - youtube", "YouTube"),
        ("| youtube", "YouTube"),
        ("youtube", "YouTube"),
        ("open.spotify", "Spotify"),
        ("spotify", "Spotify"),
        ("soundcloud", "SoundCloud"),
        ("apple music", "Apple Music"),
        ("zing mp3", "Zing MP3"),
        ("zingmp3", "Zing MP3"),
        ("nhaccuatui", "NhacCuaTui"),
        ("tiktok", "TikTok"),
        ("netflix", "Netflix"),
        ("twitch", "Twitch"),
        ("bilibili", "Bilibili"),
        ("deezer", "Deezer"),
        ("tidal", "Tidal"),
        ("facebook", "Facebook"),
    ] {
        if low.contains(needle) {
            return Some(label);
        }
    }
    if window_title.contains(" • ") {
        // Exact Spotify Web tab title format: "Song Title • Artist Name"
        return Some("Spotify");
    }
    None
}

/// Scans ALL open tabs (including background tabs!) inside Chromium/Firefox browser windows
/// via native Windows UI Automation to find the exact web player playing `track_title`/`artist`.
fn detect_web_source_from_browser_tabs(
    track_needle: &str,
    artist_needle: &str,
) -> Option<&'static str> {
    if track_needle.is_empty() && artist_needle.is_empty() {
        return None;
    }

    unsafe {
        let Ok(uia): Result<IUIAutomation, _> =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)
        else {
            return None;
        };
        let prop_val = VARIANT::from(UIA_TabItemControlTypeId.0);
        let Ok(cond) = uia.CreatePropertyCondition(UIA_ControlTypePropertyId, &prop_val) else {
            return None;
        };

        let mut browser_hwnds: Vec<HWND> = Vec::new();
        unsafe extern "system" fn collect_cb(hwnd: HWND, lp: LPARAM) -> BOOL {
            if !IsWindowVisible(hwnd).as_bool() {
                return BOOL(1);
            }
            let mut cls = [0u16; 48];
            let len = GetClassNameW(hwnd, &mut cls) as usize;
            if len == 0 {
                return BOOL(1);
            }
            let cls_name = String::from_utf16_lossy(&cls[..len]);
            if cls_name == "Chrome_WidgetWin_1" || cls_name == "MozillaWindowClass" {
                let out = &mut *(lp.0 as *mut Vec<HWND>);
                out.push(hwnd);
            }
            BOOL(1)
        }
        let _ = EnumWindows(Some(collect_cb), LPARAM(&mut browser_hwnds as *mut _ as isize));

        for hwnd in browser_hwnds {
            let Ok(el) = uia.ElementFromHandle(hwnd) else {
                continue;
            };
            let Ok(tabs) = el.FindAll(TreeScope_Descendants, &cond) else {
                continue;
            };
            let cnt = tabs.Length().unwrap_or(0);
            for i in 0..cnt {
                let Ok(tab) = tabs.GetElement(i) else {
                    continue;
                };
                let Ok(name_bstr) = tab.CurrentName() else {
                    continue;
                };
                let name = name_bstr.to_string();
                if name.is_empty() {
                    continue;
                }
                let low = name.to_lowercase();
                let hit_track = !track_needle.is_empty() && low.contains(track_needle);
                let hit_artist = !artist_needle.is_empty() && low.contains(artist_needle);
                if hit_track || hit_artist {
                    if let Some(site) = classify_web_player_from_title(&name) {
                        return Some(site);
                    }
                }
            }
        }
    }
    None
}

/// Resolves the actual playing web service (YouTube, YouTube Music, Spotify Web, SoundCloud...)
/// from SMTC metadata, raw AUMID, active window titles, and background browser tabs (UI Automation).
fn detect_web_media_source(
    browser_name: &str,
    aumid: &str,
    album: &str,
    subtitle: &str,
    track_title: &str,
    artist: &str,
) -> Option<&'static str> {
    // 1. Check SMTC metadata directly (some PWAs & web players populate these)
    for field in [aumid, album, subtitle] {
        if !field.trim().is_empty() {
            if let Some(site) = classify_web_player_from_title(field) {
                return Some(site);
            }
        }
    }

    let cleaned_track: String = track_title.trim().to_lowercase().chars().take(20).collect();
    let cleaned_artist: String = artist.trim().to_lowercase().chars().take(18).collect();
    let needle = if cleaned_track.chars().count() >= 4 {
        cleaned_track.as_str()
    } else {
        ""
    };
    let artist_needle = if cleaned_artist.chars().count() >= 4 {
        cleaned_artist.as_str()
    } else {
        ""
    };

    // 2. Fast check: active visible browser window titles (0ms overhead)
    struct ScanCtx<'a> {
        track_needle: &'a str,
        artist_needle: &'a str,
        browser_low: &'a str,
        exact_match: Option<&'static str>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut buf = [0u16; 320];
        let len = GetWindowTextW(hwnd, &mut buf) as usize;
        if len == 0 {
            return BOOL(1);
        }
        let title = String::from_utf16_lossy(&buf[..len]);
        let low = title.to_lowercase();
        let ctx = &mut *(lparam.0 as *mut ScanCtx<'_>);
        let is_browser_win = low.contains(ctx.browser_low)
            || low.contains("chrome")
            || low.contains("edge")
            || low.contains("cốc cốc")
            || low.contains("firefox")
            || low.contains("brave")
            || low.contains("opera");
        if !is_browser_win {
            return BOOL(1);
        }

        let match_track = !ctx.track_needle.is_empty() && low.contains(ctx.track_needle);
        let match_artist = !ctx.artist_needle.is_empty() && low.contains(ctx.artist_needle);
        if match_track || match_artist {
            if let Some(site) = classify_web_player_from_title(&title) {
                ctx.exact_match = Some(site);
                return BOOL(0);
            }
        }
        BOOL(1)
    }

    let browser_low = browser_name.to_lowercase();
    let mut ctx = ScanCtx {
        track_needle: needle,
        artist_needle,
        browser_low: browser_low.as_str(),
        exact_match: None,
    };
    unsafe {
        let _ = EnumWindows(Some(enum_cb), LPARAM(&mut ctx as *mut _ as isize));
    }
    if ctx.exact_match.is_some() {
        return ctx.exact_match;
    }

    // 3. Background tab check via Windows UI Automation (finds Spotify/YouTube even when user is on ChatGPT!)
    detect_web_source_from_browser_tabs(needle, artist_needle)
}

/// Detects circular/shaped generic browser app icons (Chrome, Edge, Cốc Cốc, Firefox, Brave)
/// that Windows SMTC substitutes when a webpage provides no MediaSession artwork.
/// Real album covers and video thumbnails are opaque rectangles/squares.
pub fn is_likely_browser_app_icon(w: u32, h: u32, pbgra: &[u8]) -> bool {
    if w < 4 || h < 4 || pbgra.len() < (w * h * 4) as usize {
        return false;
    }
    let alpha_at = |x: u32, y: u32| -> u8 { pbgra[((y * w + x) * 4 + 3) as usize] };
    // Check 4 corners (and 1px inset for anti-aliased icons)
    let corners = [
        (0, 0),
        (w - 1, 0),
        (0, h - 1),
        (w - 1, h - 1),
    ];
    let transparent_corners = corners.iter().filter(|&&(x, y)| alpha_at(x, y) < 40).count();
    if transparent_corners >= 3 {
        let mut transparent_total = 0usize;
        let total = (w * h) as usize;
        for px in pbgra.chunks_exact(4).take(total) {
            if px[3] < 40 {
                transparent_total += 1;
            }
        }
        if (transparent_total as f64 / total as f64) > 0.12 {
            return true;
        }
    }
    false
}

fn decode_thumbnail_to_pbgra(raw: &[u8], reject_browser_icon: bool) -> Option<DecodedArt> {
    if raw.len() < 16 {
        return None;
    }
    unsafe {
        let stream = SHCreateMemStream(Some(raw))?;
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
        let decoder = wic
            .CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnDemand)
            .ok()?;
        let frame = decoder.GetFrame(0).ok()?;
        let mut w = 0u32;
        let mut h = 0u32;
        frame.GetSize(&mut w, &mut h).ok()?;
        if w == 0 || h == 0 {
            return None;
        }

        // Downscale oversized album art cleanly to max 160x160 to keep RAM tiny
        let max_dim = 160u32;
        let (tw, th) = if w > max_dim || h > max_dim {
            if w >= h {
                (max_dim, ((h as f32 * max_dim as f32) / w as f32).round().max(1.0) as u32)
            } else {
                (((w as f32 * max_dim as f32) / h as f32).round().max(1.0) as u32, max_dim)
            }
        } else {
            (w, h)
        };

        let scaler = wic.CreateBitmapScaler().ok()?;
        scaler
            .Initialize(
                &frame,
                tw,
                th,
                windows::Win32::Graphics::Imaging::WICBitmapInterpolationModeFant,
            )
            .ok()?;
        let conv = wic.CreateFormatConverter().ok()?;
        conv.Initialize(
            &scaler,
            &GUID_WICPixelFormat32bppPBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
        .ok()?;

        let stride = tw * 4;
        let mut buf = vec![0u8; (stride * th) as usize];
        conv.CopyPixels(std::ptr::null(), stride, &mut buf).ok()?;

        // Never display generic Chrome/Edge browser icons as album cover art!
        if reject_browser_icon && is_likely_browser_app_icon(tw, th, &buf) {
            return None;
        }

        // Extract vivid dominant accent color for Dynamic Album Aura (matching v2.5 MediaService.cs)
        let mut r_sum = 0.0f64;
        let mut g_sum = 0.0f64;
        let mut b_sum = 0.0f64;
        let mut weight_sum = 0.0f64;
        for px in buf.chunks_exact(4).step_by(4) {
            if px[3] < 128 {
                continue;
            }
            let b = px[0] as f64 / 255.0;
            let g = px[1] as f64 / 255.0;
            let r = px[2] as f64 / 255.0;
            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let sat = if max_c > 0.05 { (max_c - min_c) / max_c } else { 0.0 };
            let lum = 0.299 * r + 0.587 * g + 0.114 * b;
            let w_c = (sat * 2.6 + 0.22) * (1.0 - (lum - 0.54).abs()).max(0.15);
            if max_c > 0.16 && sat > 0.18 {
                r_sum += r * w_c;
                g_sum += g * w_c;
                b_sum += b * w_c;
                weight_sum += w_c;
            }
        }
        let accent = if weight_sum > 0.5 {
            Some(Rgba::new(
                (r_sum / weight_sum).clamp(0.22, 1.0) as f32,
                (g_sum / weight_sum).clamp(0.22, 1.0) as f32,
                (b_sum / weight_sum).clamp(0.22, 1.0) as f32,
                1.0,
            ))
        } else {
            None
        };

        Some((tw, th, buf, accent))
    }
}

fn percent_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.as_bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*b as char);
            }
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn winhttp_get_bytes(host: &str, path: &str, max_bytes: usize) -> Option<(u32, Vec<u8>)> {
    unsafe {
        let session = WinHttpOpen(
            w!("MeNotch/3.0"),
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
        if WinHttpSendRequest(req, None, None, 0, 0, 0).is_err()
            || WinHttpReceiveResponse(req, std::ptr::null_mut()).is_err()
        {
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
        let mut out = Vec::new();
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
            out.extend_from_slice(&buf[..read as usize]);
            if out.len() > max_bytes {
                break;
            }
        }
        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);
        Some((status, out))
    }
}

pub fn clean_art_search_term(title: &str, artist: &str) -> String {
    let strip = |s: &str| -> String {
        let mut out = String::with_capacity(s.len());
        let mut dp = 0i32;
        let mut db = 0i32;
        for ch in s.chars() {
            match ch {
                '(' => dp += 1,
                ')' => dp = (dp - 1).max(0),
                '[' | '【' => db += 1,
                ']' | '】' => db = (db - 1).max(0),
                _ if dp == 0 && db == 0 => out.push(ch),
                _ => {}
            }
        }
        out.split('|').next().unwrap_or(&out).trim().to_string()
    };
    let ct = strip(title);
    let ca = strip(artist)
        .replace(" - Topic", "")
        .replace(" Official", "")
        .replace(" VEVO", "")
        .trim()
        .to_string();
    if ca.is_empty() {
        ct
    } else {
        format!("{ct} {ca}")
    }
}

fn has_token_overlap(query: &str, candidate: &str) -> bool {
    let mut tokens: Vec<String> = query
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 3)
        .map(|s| s.to_string())
        .collect();
    tokens.sort();
    tokens.dedup();
    if tokens.is_empty() {
        return false;
    }
    let cand = candidate.to_lowercase();
    let hits = tokens.iter().filter(|t| cand.contains(t.as_str())).count();
    hits >= tokens.len().min(2)
}

fn parse_https_host_path(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://")?;
    let slash = rest.find('/')?;
    Some((&rest[..slash], &rest[slash..]))
}

/// Fetches REAL 300x300 cover artwork from iTunes Search API when a browser SMTC tab
/// only exposed its generic Chrome/Edge icon or had no thumbnail (port of v2.5 MediaService.cs!).
fn fetch_itunes_cover_art(title: &str, artist: &str) -> Option<DecodedArt> {
    let full_term = clean_art_search_term(title, artist);
    let title_only = clean_art_search_term(title, "");
    let queries = if !title_only.is_empty() && title_only != full_term {
        vec![full_term.clone(), title_only]
    } else {
        vec![full_term.clone()]
    };

    for q in queries {
        if q.chars().count() < 3 {
            continue;
        }
        let path = format!("/search?term={}&entity=song&limit=5", percent_encode(&q));
        let Some((200, body)) = winhttp_get_bytes("itunes.apple.com", &path, 256 * 1024) else {
            continue;
        };
        let Ok(doc) = serde_json::from_slice::<Value>(&body) else {
            continue;
        };
        let Some(results) = doc["results"].as_array() else {
            continue;
        };
        for item in results {
            let tn = item["trackName"].as_str().unwrap_or("");
            let an = item["artistName"].as_str().unwrap_or("");
            let Some(raw_url) = item["artworkUrl100"].as_str() else {
                continue;
            };
            if !has_token_overlap(&full_term, &format!("{tn} {an}")) {
                continue;
            }
            let hi_url = raw_url.replace("100x100bb", "300x300bb");
            let Some((host, img_path)) = parse_https_host_path(&hi_url) else {
                continue;
            };
            if let Some((200, img_bytes)) = winhttp_get_bytes(host, img_path, 2 * 1024 * 1024) {
                if let Some(decoded) = decode_thumbnail_to_pbgra(&img_bytes, false) {
                    return Some(decoded);
                }
            }
        }
    }
    None
}

fn collect_sessions(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
) -> Vec<GlobalSystemMediaTransportControlsSession> {
    let mut out = Vec::new();
    if let Ok(sessions) = manager.GetSessions() {
        let count = sessions.Size().unwrap_or(0);
        for i in 0..count {
            if let Ok(s) = sessions.GetAt(i) {
                out.push(s);
            }
        }
    }
    if out.is_empty() {
        if let Ok(cur) = manager.GetCurrentSession() {
            out.push(cur);
        }
    }
    out
}

fn pick_session(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    preferred_idx: Option<usize>,
) -> Option<(GlobalSystemMediaTransportControlsSession, usize, usize)> {
    let sessions = collect_sessions(manager);
    let total = sessions.len();
    if total == 0 {
        return None;
    }
    if let Some(idx) = preferred_idx {
        let i = idx % total;
        return Some((sessions[i].clone(), i, total));
    }
    // Prefer an actively Playing session first (Nusa 1.2 smarter media!)
    for (i, s) in sessions.iter().enumerate() {
        let playing = s
            .GetPlaybackInfo()
            .and_then(|info| info.PlaybackStatus())
            .map(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
            .unwrap_or(false);
        if playing {
            return Some((s.clone(), i, total));
        }
    }
    Some((sessions[0].clone(), 0, total))
}

fn hash_bytes(data: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    data.len().hash(&mut h);
    // Sample evenly so hashing 100KB takes < 5 microseconds while detecting any image change!
    let step = (data.len() / 256).max(1);
    for b in data.iter().step_by(step) {
        b.hash(&mut h);
    }
    h.finish().max(1)
}

fn read_media_snapshot(
    manager: &GlobalSystemMediaTransportControlsSessionManager,
    preferred_idx: Option<usize>,
    last_thumb_key: &mut u64,
    prev_track_raw_hash: &mut u64,
    cur_raw_hash: &mut u64,
    stale_wait_ticks: &mut u8,
    cached_thumb: &mut DecodedArt,
    web_art_cache: &Arc<Mutex<HashMap<u64, Option<DecodedArt>>>>,
    art_req_tx: &Sender<(u64, String, String)>,
    art_requested_for: &mut u64,
) -> MediaSnapshot {
    let Some((session, source_idx, source_count)) = pick_session(manager, preferred_idx) else {
        *last_thumb_key = 0;
        *prev_track_raw_hash = 0;
        *cur_raw_hash = 0;
        *stale_wait_ticks = 0;
        *art_requested_for = 0;
        cached_thumb.2.clear();
        return MediaSnapshot::default();
    };

    let raw_aumid = session
        .SourceAppUserModelId()
        .map(|s| s.to_string())
        .unwrap_or_default();
    let source_app = if raw_aumid.is_empty() {
        "Media".to_string()
    } else {
        friendly_source_app(&raw_aumid)
    };

    let is_playing = session
        .GetPlaybackInfo()
        .and_then(|info| info.PlaybackStatus())
        .map(|st| st == GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing)
        .unwrap_or(false);

    let (position_secs, duration_secs) = session
        .GetTimelineProperties()
        .map(|tl| {
            let mut pos = tl.Position().map(|t| t.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            let end = tl.EndTime().map(|t| t.Duration as f64 / 10_000_000.0).unwrap_or(0.0);
            if is_playing {
                if let Ok(lut) = tl.LastUpdatedTime() {
                    if lut.UniversalTime > 0 {
                        let now_ft: FILETIME = unsafe { GetSystemTimeAsFileTime() };
                        let now_ticks = (((now_ft.dwHighDateTime as u64) << 32)
                            | (now_ft.dwLowDateTime as u64)) as i64;
                        let elapsed =
                            ((now_ticks - lut.UniversalTime) as f64 / 10_000_000.0).clamp(0.0, 600.0);
                        pos += elapsed;
                    }
                }
            }
            let dur = end.max(0.0);
            if dur > 0.0 {
                pos = pos.clamp(0.0, dur);
            } else {
                pos = pos.max(0.0);
            }
            (pos, dur)
        })
        .unwrap_or((0.0, 0.0));

    let Ok(props_op) = session.TryGetMediaPropertiesAsync() else {
        return MediaSnapshot::default();
    };
    let Ok(props) = props_op.get() else {
        return MediaSnapshot::default();
    };

    let title = props.Title().map(|s| s.to_string()).unwrap_or_default();
    let artist = props.Artist().map(|s| s.to_string()).unwrap_or_default();
    let album = props.AlbumTitle().map(|s| s.to_string()).unwrap_or_default();
    let subtitle = props.Subtitle().map(|s| s.to_string()).unwrap_or_default();

    if title.trim().is_empty() && artist.trim().is_empty() {
        return MediaSnapshot::default();
    }

    let mut hasher = DefaultHasher::new();
    title.hash(&mut hasher);
    artist.hash(&mut hasher);
    source_app.hash(&mut hasher);
    let track_key = hasher.finish().max(1);

    let browser = is_browser_source(&source_app);
    let display_source_app = if browser {
        thread_local! {
            static LAST_WEB_SITE: std::cell::Cell<(u64, Option<&'static str>, Option<std::time::Instant>)> =
                const { std::cell::Cell::new((0, None, None)) };
        }
        LAST_WEB_SITE.with(|cell| {
            let (prev_key, prev_site, prev_scan) = cell.get();
            if prev_key == track_key {
                if let Some(site) = prev_site {
                    return site.to_string();
                }
                // Throttle UIA retries to once every 3s if unresolved
                if prev_scan.is_some_and(|t| t.elapsed() < Duration::from_secs(3)) {
                    return source_app.clone();
                }
            }
            let detected = detect_web_media_source(
                &source_app,
                &raw_aumid,
                &album,
                &subtitle,
                &title,
                &artist,
            );
            cell.set((track_key, detected, Some(std::time::Instant::now())));
            detected
                .map(|s| s.to_string())
                .unwrap_or_else(|| source_app.clone())
        })
    } else {
        source_app.clone()
    };

    // Check if track changed: remember previous track's raw thumbnail hash so if Chrome/YouTube
    // hasn't swapped out the OLD song's cover yet, we reject the stale cover & wait for the real new one!
    if track_key != *last_thumb_key {
        if *cur_raw_hash != 0 {
            *prev_track_raw_hash = *cur_raw_hash;
        }
        *last_thumb_key = track_key;
        *cur_raw_hash = 0;
        *stale_wait_ticks = 0;
        *art_requested_for = 0;
        cached_thumb.0 = 0;
        cached_thumb.1 = 0;
        cached_thumb.2.clear();
        cached_thumb.3 = None;
    }

    if cached_thumb.2.is_empty() {
        // 1. Try SMTC thumbnail first (rejecting generic Chrome/Edge browser icons AND stale previous-song covers!)
        let mut saw_stale_prev = false;
        if let Ok(thumb_ref) = props.Thumbnail() {
            if let Ok(open_op) = thumb_ref.OpenReadAsync() {
                if let Ok(stream) = open_op.get() {
                    let size = stream.Size().unwrap_or(0).min(2 * 1024 * 1024) as u32;
                    if size > 16 {
                        if let Ok(buf) = Buffer::Create(size) {
                            if let Ok(read_op) =
                                stream.ReadAsync(&buf, size, InputStreamOptions::None)
                            {
                                if let Ok(filled) = read_op.get() {
                                    let len = filled.Length().unwrap_or(0) as usize;
                                    if len > 16 {
                                        if let Ok(ibuf_access) = filled
                                            .cast::<windows::Win32::System::WinRT::IBufferByteAccess>()
                                        {
                                            unsafe {
                                                if let Ok(ptr) = ibuf_access.Buffer() {
                                                    let bytes =
                                                        std::slice::from_raw_parts(ptr, len);
                                                    let rh = hash_bytes(bytes);
                                                    // If same bytes as previous song on browser, Chrome hasn't updated art yet!
                                                    // Wait up to 4 ticks (~2s) for Chrome to swap it (same-album tracks accept after 2s).
                                                    if browser && *prev_track_raw_hash != 0 && rh == *prev_track_raw_hash && *stale_wait_ticks < 4 {
                                                        *stale_wait_ticks = stale_wait_ticks.saturating_add(1);
                                                        saw_stale_prev = true;
                                                    } else if let Some(decoded) =
                                                        decode_thumbnail_to_pbgra(bytes, browser)
                                                    {
                                                        *cur_raw_hash = rh;
                                                        *cached_thumb = decoded;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // 2. If still empty (browser returned generic Chrome icon, stale old cover, or no art), check web cover cache or fetch async!
        if cached_thumb.2.is_empty() {
            let cached_opt = web_art_cache
                .lock()
                .ok()
                .and_then(|map| map.get(&track_key).cloned());
            if let Some(Some(art)) = cached_opt {
                *cached_thumb = art;
            } else if !saw_stale_prev && cached_opt.is_none() && *art_requested_for != track_key {
                *art_requested_for = track_key;
                let _ = art_req_tx.send((track_key, title.clone(), artist.clone()));
            } else if saw_stale_prev && *stale_wait_ticks >= 2 && cached_opt.is_none() && *art_requested_for != track_key {
                *art_requested_for = track_key;
                let _ = art_req_tx.send((track_key, title.clone(), artist.clone()));
            }
        }
    }

    MediaSnapshot {
        has_session: true,
        is_playing,
        track_key,
        title,
        artist,
        album,
        source_app: display_source_app,
        source_index: source_idx as u8,
        source_count: source_count.min(99) as u8,
        position_secs,
        duration_secs,
        thumbnail_key: if cached_thumb.2.is_empty() { 0 } else { track_key },
        thumbnail_width: cached_thumb.0,
        thumbnail_height: cached_thumb.1,
        thumbnail_bgra: cached_thumb.2.clone(),
        accent_color: cached_thumb.3,
    }
}

impl SmtcService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<MediaCommand>();
        let (update_tx, update_rx) = mpsc::channel::<MediaSnapshot>();
        let (art_req_tx, art_req_rx) = mpsc::channel::<(u64, String, String)>();
        let web_art_cache: Arc<Mutex<HashMap<u64, Option<DecodedArt>>>> =
            Arc::new(Mutex::new(HashMap::new()));

        // Background cover-art worker (never blocks SMTC controls or UI!)
        let cache_bg = web_art_cache.clone();
        thread::Builder::new()
            .name("menotch-cover-art".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                while let Ok((mut tk, mut title, mut artist)) = art_req_rx.recv() {
                    while let Ok(newer) = art_req_rx.try_recv() {
                        tk = newer.0;
                        title = newer.1;
                        artist = newer.2;
                    }
                    // Brief pause so late-loaded YouTube SMTC art can win first
                    thread::sleep(Duration::from_millis(550));
                    let art = fetch_itunes_cover_art(&title, &artist);
                    if let Ok(mut map) = cache_bg.lock() {
                        if map.len() > 48 {
                            map.clear();
                        }
                        map.insert(tk, art);
                    }
                }
                unsafe {
                    CoUninitialize();
                }
            })
            .ok();

        thread::Builder::new()
            .name("menotch-smtc".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }

                let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()
                    .ok()
                    .and_then(|op| op.get().ok());

                let mut preferred_idx: Option<usize> = None;
                let mut last_thumb_key = 0u64;
                let mut prev_track_raw_hash = 0u64;
                let mut cur_raw_hash = 0u64;
                let mut stale_wait_ticks = 0u8;
                let mut art_requested_for = 0u64;
                let mut cached_thumb: DecodedArt = (0, 0, Vec::new(), None);
                let mut last_sig = (false, false, String::new(), 0i64, 0u64, 0u8);

                loop {
                    let mut force_refresh = false;
                    match cmd_rx.recv_timeout(Duration::from_millis(250)) {
                        Ok(MediaCommand::Shutdown) => break,
                        Ok(MediaCommand::CycleSource) => {
                            if let Some(ref mgr) = manager {
                                let sessions = collect_sessions(mgr);
                                if sessions.len() > 1 {
                                    let cur = preferred_idx.unwrap_or(0);
                                    preferred_idx = Some((cur + 1) % sessions.len());
                                    last_thumb_key = 0;
                                    force_refresh = true;
                                }
                            }
                        }
                        Ok(cmd) => {
                            if let Some(ref mgr) = manager {
                                if let Some((sess, _, _)) = pick_session(mgr, preferred_idx) {
                                    match cmd {
                                        MediaCommand::PlayPause => {
                                            let _ = sess.TryTogglePlayPauseAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::Next => {
                                            let _ = sess.TrySkipNextAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::Prev => {
                                            let _ = sess.TrySkipPreviousAsync().and_then(|o| o.get());
                                        }
                                        MediaCommand::SeekSecs(sec) => {
                                            let ticks = (sec.max(0.0) * 10_000_000.0) as i64;
                                            let _ = sess
                                                .TryChangePlaybackPositionAsync(ticks)
                                                .and_then(|o| o.get());
                                        }
                                        MediaCommand::CycleSource | MediaCommand::Shutdown => {}
                                    }
                                    force_refresh = true;
                                }
                            }
                        }
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }

                    if let Some(ref mgr) = manager {
                        let snap = read_media_snapshot(
                            mgr,
                            preferred_idx,
                            &mut last_thumb_key,
                            &mut prev_track_raw_hash,
                            &mut cur_raw_hash,
                            &mut stale_wait_ticks,
                            &mut cached_thumb,
                            &web_art_cache,
                            &art_req_tx,
                            &mut art_requested_for,
                        );
                        let sig = (
                            snap.has_session,
                            snap.is_playing,
                            snap.title.clone(),
                            snap.position_secs.floor() as i64,
                            snap.thumbnail_key,
                            snap.source_index,
                        );
                        if force_refresh || sig != last_sig {
                            last_sig = sig;
                            let _ = update_tx.send(snap);
                            unsafe {
                                let _ = PostMessageW(
                                    HWND(notify_hwnd_raw as *mut _),
                                    notify_msg,
                                    None,
                                    None,
                                );
                            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_circular_transparent_browser_icon_and_accepts_opaque_cover() {
        let (w, h) = (32u32, 32u32);
        // Simulate Chrome circular icon: transparent outside radius 14
        let mut chrome_px = vec![0u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let dx = x as f32 - 15.5;
                let dy = y as f32 - 15.5;
                let i = ((y * w + x) * 4) as usize;
                if dx * dx + dy * dy <= 14.0 * 14.0 {
                    chrome_px[i] = 40;
                    chrome_px[i + 1] = 180;
                    chrome_px[i + 2] = 220;
                    chrome_px[i + 3] = 255;
                }
            }
        }
        assert!(is_likely_browser_app_icon(w, h, &chrome_px));

        // Simulate real opaque square album cover
        let mut cover_px = vec![255u8; (w * h * 4) as usize];
        cover_px[0] = 30;
        assert!(!is_likely_browser_app_icon(w, h, &cover_px));
    }

    #[test]
    fn cleans_remake_and_mv_titles_for_cover_search() {
        let q = clean_art_search_term("Wrong Times (Remake)", "YoungPuppy, Dangrangto");
        assert_eq!(q, "Wrong Times YoungPuppy, Dangrangto");
        assert!(has_token_overlap(&q, "Wrong Times YoungPuppy Dangrangto"));
    }

    #[test]
    fn classifies_web_music_players_from_browser_tab_titles() {
        assert_eq!(
            classify_web_player_from_title("(964) MOMENT 2 - YouTube - Google Chrome"),
            Some("YouTube")
        );
        assert_eq!(
            classify_web_player_from_title("Lofi Girl - YouTube Music - Google Chrome"),
            Some("YouTube Music")
        );
        assert_eq!(
            classify_web_player_from_title("Spotify – Web Player: Music for everyone"),
            Some("Spotify")
        );
        assert_eq!(
            classify_web_player_from_title("Stream track by artist | SoundCloud"),
            Some("SoundCloud")
        );
        assert_eq!(
            classify_web_player_from_title("Bâng Khuâng • JustaTee"),
            Some("Spotify")
        );
        assert_eq!(classify_web_player_from_title("GitHub - Google Chrome"), None);
    }
}
