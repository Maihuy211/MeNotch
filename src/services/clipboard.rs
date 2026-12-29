use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard, SetClipboardData,
};
use windows::Win32::System::Memory::{GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE};

const CF_UNICODETEXT: u32 = 13;
const CF_DIB: u32 = 8;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelfFileItem {
    pub id: String,
    pub path: String,
    pub name: String,
    pub size_bytes: u64,
    pub added_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub text: String,
    pub pinned: bool,
    pub burn_after_paste: bool,
    pub timestamp: u64,
}

pub struct ClipboardGuard {
    pub ignore_next_text: Option<String>,
    pub auto_wipe_at: Option<(Instant, String)>,
}

impl Default for ClipboardGuard {
    fn default() -> Self {
        Self {
            ignore_next_text: None,
            auto_wipe_at: None,
        }
    }
}

pub fn read_clipboard_text(hwnd: HWND) -> Option<String> {
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return None;
        }
        let result = (|| {
            let h = GetClipboardData(CF_UNICODETEXT).ok()?;
            let ptr = GlobalLock(HGLOBAL(h.0)) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0usize;
            while len < 65536 && *ptr.add(len) != 0 {
                len += 1;
            }
            let text = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
            let _ = GlobalUnlock(HGLOBAL(h.0));
            Some(text)
        })();
        let _ = CloseClipboard();
        result
    }
}

pub fn write_clipboard_text(hwnd: HWND, text: &str) -> bool {
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let bytes = wide.len() * 2;
        let ok = if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, bytes) {
            let dst = GlobalLock(hmem) as *mut u16;
            if !dst.is_null() {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                let _ = GlobalUnlock(hmem);
                SetClipboardData(CF_UNICODETEXT, HANDLE(hmem.0)).is_ok()
            } else {
                false
            }
        } else {
            false
        };
        let _ = CloseClipboard();
        ok
    }
}

pub fn write_clipboard_bgra(hwnd: HWND, w: u32, h: u32, top_down_bgra: &[u8]) -> bool {
    let expected = (w as usize) * (h as usize) * 4;
    if w == 0 || h == 0 || top_down_bgra.len() < expected {
        return false;
    }
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return false;
        }
        let _ = EmptyClipboard();
        let hdr_sz = std::mem::size_of::<windows::Win32::Graphics::Gdi::BITMAPINFOHEADER>();
        let total = hdr_sz + expected;
        let ok = if let Ok(hmem) = GlobalAlloc(GMEM_MOVEABLE, total) {
            let dst = GlobalLock(hmem) as *mut u8;
            if !dst.is_null() {
                let bih = windows::Win32::Graphics::Gdi::BITMAPINFOHEADER {
                    biSize: hdr_sz as u32,
                    biWidth: w as i32,
                    biHeight: h as i32, // bottom-up DIB for maximum app compatibility (Discord/Zalo/Chrome/Word)
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: windows::Win32::Graphics::Gdi::BI_RGB.0,
                    biSizeImage: expected as u32,
                    ..Default::default()
                };
                std::ptr::copy_nonoverlapping(&bih as *const _ as *const u8, dst, hdr_sz);
                let stride = (w as usize) * 4;
                let pix_dst = dst.add(hdr_sz);
                for y in 0..(h as usize) {
                    let src_row = top_down_bgra.as_ptr().add((h as usize - 1 - y) * stride);
                    std::ptr::copy_nonoverlapping(src_row, pix_dst.add(y * stride), stride);
                }
                let _ = GlobalUnlock(hmem);
                SetClipboardData(CF_DIB, HANDLE(hmem.0)).is_ok()
            } else {
                false
            }
        } else {
            false
        };
        let _ = CloseClipboard();
        ok
    }
}

pub fn clear_clipboard_if_matches(hwnd: HWND, expected: &str) {
    if read_clipboard_text(hwnd).as_deref() == Some(expected) {
        unsafe {
            if OpenClipboard(hwnd).is_ok() {
                let _ = EmptyClipboard();
                let _ = CloseClipboard();
            }
        }
    }
}

pub fn make_shelf_item(path_str: String) -> ShelfFileItem {
    let p = PathBuf::from(&path_str);
    let name = p
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("file")
        .to_string();
    let size_bytes = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    ShelfFileItem {
        id: format!("sf_{now}_{}", name.len()),
        path: path_str,
        name,
        size_bytes,
        added_at: now,
    }
}

pub fn format_bytes(b: u64) -> String {
    if b >= 1024 * 1024 * 1024 {
        format!("{:.1} GB", b as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024.0 * 1024.0))
    } else if b >= 1024 {
        format!("{} KB", b / 1024)
    } else {
        format!("{b} B")
    }
}
