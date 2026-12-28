use crate::services::capture::capture_screen_bgra;
use windows::core::{w, HSTRING, Interface, PCWSTR};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::Buffer;
use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::{GetDC, GetPixel, ReleaseDC};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_LOCATION,
};
use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

#[derive(Debug, Clone)]
pub struct PickedColor {
    pub hex: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Reads exact pixel color right under the screen cursor
pub fn sample_cursor_color() -> Option<PickedColor> {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).ok()?;
        let hdc = GetDC(HWND::default());
        if hdc.is_invalid() {
            return None;
        }
        let col = GetPixel(hdc, pt.x, pt.y);
        ReleaseDC(HWND::default(), hdc);
        if col.0 == 0xFFFF_FFFF {
            return None;
        }
        let r = (col.0 & 0xFF) as u8;
        let g = ((col.0 >> 8) & 0xFF) as u8;
        let b = ((col.0 >> 16) & 0xFF) as u8;
        Some(PickedColor {
            hex: format!("#{r:02X}{g:02X}{b:02X}"),
            r,
            g,
            b,
        })
    }
}

/// Runs native Windows OCR (Windows.Media.Ocr) directly on current screen capture
pub fn run_screen_ocr() -> Result<String, String> {
    let (w, h, pixels) = capture_screen_bgra(false, true)?;
    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows chưa cài gói ngôn ngữ OCR (Cài đặt Windows → Ngôn ngữ)".to_string())?;
    let buf = Buffer::Create(pixels.len() as u32).map_err(|e| format!("{e:?}"))?;
    buf.SetLength(pixels.len() as u32).map_err(|e| format!("{e:?}"))?;
    unsafe {
        let access = buf
            .cast::<windows::Win32::System::WinRT::IBufferByteAccess>()
            .map_err(|e| format!("{e:?}"))?;
        let ptr = access.Buffer().map_err(|e| format!("{e:?}"))?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), ptr, pixels.len());
    }
    let sb = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buf,
        BitmapPixelFormat::Bgra8,
        w as i32,
        h as i32,
        BitmapAlphaMode::Premultiplied,
    )
    .map_err(|e| format!("SoftwareBitmap: {e:?}"))?;
    let res = engine
        .RecognizeAsync(&sb)
        .map_err(|e| format!("{e:?}"))?
        .get()
        .map_err(|e| format!("{e:?}"))?;
    let text = res.Text().map(|s| s.to_string()).unwrap_or_default();
    if text.trim().is_empty() {
        Err("Không phát hiện văn bản rõ ràng trên màn hình.".into())
    } else {
        Ok(text)
    }
}

/// Safe-Open Link Triage: inspects HTTP redirects without executing page JS/downloads
pub fn inspect_link_redirects(raw_url: &str) -> Result<Vec<String>, String> {
    let mut current = raw_url.trim().to_string();
    if !current.starts_with("http://") && !current.starts_with("https://") {
        current = format!("https://{current}");
    }
    let mut chain = vec![current.clone()];

    for _ in 0..5 {
        let (secure, rest) = if let Some(r) = current.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = current.strip_prefix("http://") {
            (false, r)
        } else {
            break;
        };
        let (host_port, path) = match rest.find('/') {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let (host, port) = match host_port.split_once(':') {
            Some((h, p)) => (h, p.parse::<u16>().unwrap_or(if secure { 443 } else { 80 })),
            None => (host_port, if secure { 443 } else { 80 }),
        };
        if host.is_empty() {
            return Err("Đường link không hợp lệ".into());
        }

        let next_loc = unsafe {
            let sess = WinHttpOpen(w!("MeNotch-SafeOpen/0.2"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0);
            if sess.is_null() {
                return Err("WinHTTP không sẵn sàng".into());
            }
            let h_host = HSTRING::from(host);
            let conn = WinHttpConnect(sess, &h_host, port, 0);
            let mut found = None;
            if !conn.is_null() {
                let h_path = HSTRING::from(path);
                let flags = if secure { WINHTTP_FLAG_SECURE } else { windows::Win32::Networking::WinHttp::WINHTTP_OPEN_REQUEST_FLAGS(0) };
                let req = WinHttpOpenRequest(conn, w!("HEAD"), &h_path, PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags);
                if !req.is_null() {
                    let disable_redir = WINHTTP_DISABLE_REDIRECTS;
                    let _ = WinHttpSetOption(
                        Some(req),
                        WINHTTP_OPTION_DISABLE_FEATURE,
                        Some(std::slice::from_raw_parts(&disable_redir as *const u32 as *const u8, 4)),
                    );
                    if WinHttpSendRequest(req, None, None, 0, 0, 0).is_ok()
                        && WinHttpReceiveResponse(req, std::ptr::null_mut()).is_ok()
                    {
                        let mut buf = [0u16; 1024];
                        let mut len = (buf.len() * 2) as u32;
                        if WinHttpQueryHeaders(
                            req,
                            WINHTTP_QUERY_LOCATION,
                            PCWSTR::null(),
                            Some(buf.as_mut_ptr() as *mut _),
                            &mut len,
                            std::ptr::null_mut(),
                        )
                        .is_ok()
                        {
                            let s = String::from_utf16_lossy(&buf[..(len as usize / 2)]);
                            if !s.trim().is_empty() {
                                found = Some(s.trim().to_string());
                            }
                        }
                    }
                    let _ = WinHttpCloseHandle(req);
                }
                let _ = WinHttpCloseHandle(conn);
            }
            let _ = WinHttpCloseHandle(sess);
            found
        };

        if let Some(loc) = next_loc {
            let resolved = if loc.starts_with("http://") || loc.starts_with("https://") {
                loc
            } else if loc.starts_with('/') {
                format!("{}://{}{}", if secure { "https" } else { "http" }, host_port, loc)
            } else {
                break;
            };
            if chain.contains(&resolved) {
                break;
            }
            current = resolved.clone();
            chain.push(resolved);
        } else {
            break;
        }
    }
    Ok(chain)
}
