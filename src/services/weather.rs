use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::Duration;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone)]
pub struct WeatherSnapshot {
    pub city: String,
    pub temp_c: i32,
    pub high_c: i32,
    pub low_c: i32,
    pub condition_vi: String,
}

impl Default for WeatherSnapshot {
    fn default() -> Self {
        Self {
            city: "Hanoi".into(),
            temp_c: 24,
            high_c: 28,
            low_c: 20,
            condition_vi: "Đang cập nhật".into(),
        }
    }
}

pub struct WeatherService {
    pub update_rx: Receiver<WeatherSnapshot>,
}

impl WeatherService {
    pub fn start(hwnd_raw: isize, wake_msg: u32, city: String) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || loop {
            if let Some(snap) = fetch_open_meteo(&city) {
                let _ = tx.send(snap);
                unsafe {
                    let _ = PostMessageW(HWND(hwnd_raw as *mut _), wake_msg, None, None);
                }
            }
            thread::sleep(Duration::from_secs(1800));
        });
        Self { update_rx: rx }
    }
}

fn city_coords(city: &str) -> (&'static str, f64, f64) {
    let lower = city.to_lowercase();
    if lower.contains("hcm") || lower.contains("ho chi minh") || lower.contains("sai gon") {
        ("TP.HCM", 10.8231, 106.6297)
    } else if lower.contains("da nang") || lower.contains("danang") {
        ("Đà Nẵng", 16.0544, 108.2022)
    } else if lower.contains("tokyo") {
        ("Tokyo", 35.6762, 139.6503)
    } else if lower.contains("singapore") {
        ("Singapore", 1.3521, 103.8198)
    } else {
        ("Hanoi", 21.0285, 105.8542)
    }
}

fn wmo_to_vi(code: i64) -> &'static str {
    match code {
        0 => "Trời quang",
        1 | 2 => "Ít mây",
        3 => "Nhiều mây",
        45 | 48 => "Sương mù",
        51..=57 => "Mưa phùn",
        61..=67 | 80..=82 => "Có mưa",
        71..=77 => "Tuyết rơi",
        95..=99 => "Mưa dông",
        _ => "Mát mẻ",
    }
}

fn winhttp_get_json(host: &str, path: &str) -> Option<serde_json::Value> {
    unsafe {
        let sess = WinHttpOpen(
            w!("MeNotch-Weather/0.2"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if sess.is_null() {
            return None;
        }
        let h_host = HSTRING::from(host);
        let conn = WinHttpConnect(sess, &h_host, 443, 0);
        let mut body = Vec::new();
        if !conn.is_null() {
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
            if !req.is_null() {
                if WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
                    && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok()
                {
                    loop {
                        let mut avail = 0u32;
                        if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                            break;
                        }
                        let mut chunk = vec![0u8; avail as usize];
                        let mut read = 0u32;
                        if WinHttpReadData(req, chunk.as_mut_ptr() as *mut _, avail, &mut read).is_ok()
                            && read > 0
                        {
                            body.extend_from_slice(&chunk[..read as usize]);
                            if body.len() > 65536 {
                                break;
                            }
                        } else {
                            break;
                        }
                    }
                }
                let _ = WinHttpCloseHandle(req);
            }
            let _ = WinHttpCloseHandle(conn);
        }
        let _ = WinHttpCloseHandle(sess);
        serde_json::from_slice(&body).ok()
    }
}

pub fn fetch_open_meteo(city: &str) -> Option<WeatherSnapshot> {
    let (label, lat, lon) = city_coords(city);
    let path = format!(
        "/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&current=temperature_2m,weather_code&daily=temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=1"
    );
    let v = winhttp_get_json("api.open-meteo.com", &path)?;
    let temp = v.pointer("/current/temperature_2m")?.as_f64()?.round() as i32;
    let code = v.pointer("/current/weather_code").and_then(|c| c.as_i64()).unwrap_or(0);
    let hi = v
        .pointer("/daily/temperature_2m_max/0")
        .and_then(|x| x.as_f64())
        .map(|x| x.round() as i32)
        .unwrap_or(temp + 3);
    let lo = v
        .pointer("/daily/temperature_2m_min/0")
        .and_then(|x| x.as_f64())
        .map(|x| x.round() as i32)
        .unwrap_or(temp - 3);
    Some(WeatherSnapshot {
        city: label.to_string(),
        temp_c: temp,
        high_c: hi,
        low_c: lo,
        condition_vi: wmo_to_vi(code).to_string(),
    })
}
