use crate::config::AppLanguage;
use crate::services::capture::{pictures_dir, save_bgra_png, CaptureResult};
use crate::services::clipboard::write_clipboard_bgra;
use chrono::Local;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::{w, Interface};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::Buffer;
use windows::Win32::Foundation::{BOOL, COLORREF, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, CreatePen,
    CreateRectRgn, CreateSolidBrush, DeleteDC, DeleteObject, DrawTextW, Ellipse, EndPaint,
    GdiFlush, GetDC, GetStockObject, InvalidateRect, LineTo, MoveToEx, Polygon, ReleaseDC,
    RoundRect, SelectClipRgn, SelectObject, SetBkMode, SetTextColor, UpdateWindow, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH,
    DEFAULT_QUALITY, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE,
    DT_VCENTER, FW_BOLD, FW_MEDIUM, HBITMAP, HDC, HFONT, HRGN, NULL_BRUSH, OUT_DEFAULT_PRECIS,
    PAINTSTRUCT, PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, ReleaseCapture, SetCapture, VK_CONTROL, VK_ESCAPE, VK_LBUTTON,
    VK_RETURN, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, LoadCursorW, PostQuitMessage, RegisterClassW, SetCursor,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, TranslateMessage, GWLP_USERDATA, HTCLIENT,
    IDC_ARROW, IDC_CROSS, IDC_HAND, IDC_IBEAM, IDC_SIZEALL, IDC_SIZENESW, IDC_SIZENS,
    IDC_SIZENWSE, IDC_SIZEWE, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN,
    SM_YVIRTUALSCREEN, SW_SHOW, WM_CHAR, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONUP, WM_SETCURSOR, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

#[derive(Debug, Clone)]
pub enum SnipOutcome {
    Cancelled,
    OcrResult(Result<String, String>),
    CopiedImage { width: u32, height: u32 },
    SavedPng(CaptureResult),
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SnipTool {
    Select,
    Highlight,
    Spotlight,
    Pen,
    Arrow,
    Ruler,
    Rect,
    Ellipse,
    StepBadge,
    Mosaic,
    Text,
    Eraser,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackdropStyle {
    None,
    Aurora,
    Ocean,
    Sunset,
    Forest,
    Obsidian,
}

impl BackdropStyle {
    fn next(self) -> Self {
        match self {
            Self::None => Self::Aurora,
            Self::Aurora => Self::Ocean,
            Self::Ocean => Self::Sunset,
            Self::Sunset => Self::Forest,
            Self::Forest => Self::Obsidian,
            Self::Obsidian => Self::None,
        }
    }

    fn label_vi(self) -> &'static str {
        match self {
            Self::None => "Nền: Tắt",
            Self::Aurora => "Nền: Cực quang",
            Self::Ocean => "Nền: Đại dương",
            Self::Sunset => "Nền: Hoàng hôn",
            Self::Forest => "Nền: Rừng đêm",
            Self::Obsidian => "Nền: Đêm",
        }
    }

    fn accent_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::None => (56, 189, 248),
            Self::Aurora => (168, 85, 247),
            Self::Ocean => (56, 189, 248),
            Self::Sunset => (251, 146, 60),
            Self::Forest => (52, 211, 153),
            Self::Obsidian => (148, 163, 184),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CensorKind {
    Mosaic,
    Blur,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CropRatio {
    Free,
    Square,
    Wide16_9,
    Std4_3,
}

impl CropRatio {
    fn next(self) -> Self {
        match self {
            Self::Free => Self::Square,
            Self::Square => Self::Wide16_9,
            Self::Wide16_9 => Self::Std4_3,
            Self::Std4_3 => Self::Free,
        }
    }

    fn label_vi(self) -> &'static str {
        match self {
            Self::Free => "Tỉ lệ: Tự do",
            Self::Square => "Tỉ lệ: 1:1",
            Self::Wide16_9 => "Tỉ lệ: 16:9",
            Self::Std4_3 => "Tỉ lệ: 4:3",
        }
    }

    fn apply_to_rect(self, c: RECT, max_w: i32, max_h: i32) -> RECT {
        let Some((rw, rh)) = (match self {
            Self::Free => None,
            Self::Square => Some((1.0f32, 1.0f32)),
            Self::Wide16_9 => Some((16.0, 9.0)),
            Self::Std4_3 => Some((4.0, 3.0)),
        }) else {
            return c;
        };
        let cx = (c.left + c.right) / 2;
        let cy = (c.top + c.bottom) / 2;
        let cw = (c.right - c.left).max(20) as f32;
        let ch = (c.bottom - c.top).max(20) as f32;
        let target = rw / rh;
        let (mut nw, mut nh) = if cw / ch > target {
            (ch * target, ch)
        } else {
            (cw, cw / target)
        };
        nw = nw.clamp(24.0, max_w as f32);
        nh = nh.clamp(24.0, max_h as f32);
        let hw = (nw * 0.5).round() as i32;
        let hh = (nh * 0.5).round() as i32;
        let l = (cx - hw).clamp(0, (max_w - hw * 2).max(0));
        let t = (cy - hh).clamp(0, (max_h - hh * 2).max(0));
        RECT {
            left: l,
            top: t,
            right: (l + hw * 2).min(max_w),
            bottom: (t + hh * 2).min(max_h),
        }
    }
}

#[derive(Debug, Clone)]
enum Annotation {
    HighlightStroke {
        pts: Vec<(i32, i32)>,
        rgb: (u8, u8, u8),
        radius: i32,
    },
    Spotlight {
        r: RECT,
    },
    Pen {
        pts: Vec<(i32, i32)>,
        rgb: (u8, u8, u8),
        width: i32,
    },
    Arrow {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        rgb: (u8, u8, u8),
        width: i32,
    },
    Ruler {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        rgb: (u8, u8, u8),
        width: i32,
    },
    RectBox {
        r: RECT,
        rgb: (u8, u8, u8),
        width: i32,
    },
    EllipseBox {
        r: RECT,
        rgb: (u8, u8, u8),
        width: i32,
    },
    StepBadge {
        x: i32,
        y: i32,
        num: u32,
        rgb: (u8, u8, u8),
        radius: i32,
    },
    Mosaic {
        r: RECT,
        block: i32,
    },
    Blur {
        r: RECT,
        radius: i32,
    },
    Text {
        x: i32,
        y: i32,
        text: String,
        rgb: (u8, u8, u8),
        pill_bg: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragMode {
    None,
    CreatingCrop { sx: i32, sy: i32 },
    MovingCrop { sx: i32, sy: i32, orig: RECT },
    ResizingCrop { handle: u8, orig: RECT },
    DrawingTool { sx: i32, sy: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TbAction {
    Tool(SnipTool),
    Color(usize),
    CycleStroke,
    CycleBackdrop,
    CycleRatio,
    ToggleCensorKind,
    ToggleTextPill,
    Undo,
    Redo,
    ClearAll,
    RunOcr,
    CopyImage,
    SavePng,
    Cancel,
}

struct TbHit {
    r: RECT,
    act: TbAction,
}

/// 8 curated luminous colors: Neon Yellow, Rose, Orange, Sky, Mint, Violet, Slate, White.
const PALETTE: [(u8, u8, u8); 8] = [
    (250, 204, 21),  // Neon Yellow
    (244, 63, 94),   // Electric Rose
    (251, 146, 60),  // Warm Orange
    (56, 189, 248),  // Sky Cyan
    (52, 211, 153),  // Mint Emerald
    (168, 85, 247),  // Vibrant Violet
    (30, 41, 59),    // Obsidian Slate
    (248, 250, 252), // Pure White
];

#[inline]
const fn gdi_rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

#[inline]
fn norm_rect(x1: i32, y1: i32, x2: i32, y2: i32) -> RECT {
    RECT {
        left: x1.min(x2),
        top: y1.min(y2),
        right: x1.max(x2),
        bottom: y1.max(y2),
    }
}

#[inline]
fn rect_contains(r: RECT, x: i32, y: i32) -> bool {
    x >= r.left && x <= r.right && y >= r.top && y <= r.bottom
}

#[inline]
fn is_shift_down() -> bool {
    unsafe { (GetKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0 }
}

/// Computes squared distance from point `(px, py)` to line segment `(x0, y0)-(x1, y1)`.
#[inline]
fn point_seg_dist_sq(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let vx = x1 - x0;
    let vy = y1 - y0;
    let wx = px - x0;
    let wy = py - y0;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq <= 1e-4 {
        0.0
    } else {
        ((wx * vx + wy * vy) / len_sq).clamp(0.0, 1.0)
    };
    let dx = px - (x0 + t * vx);
    let dy = py - (y0 + t * vy);
    dx * dx + dy * dy
}

/// Optical highlighter pixel blend: uses vivid Multiply tint on bright/paper backgrounds
/// (so dark text stays razor-sharp black!) and luminous translucent glaze on dark themes.
#[inline]
fn blend_optical_highlighter(sb: u8, sg: u8, sr: u8, rgb: (u8, u8, u8), cov: f32) -> (u8, u8, u8) {
    let lum = (0.299 * sr as f32 + 0.587 * sg as f32 + 0.114 * sb as f32) / 255.0;
    // Smooth weight: 0.0 on dark screens -> 1.0 on white documents
    let light_w = ((lum - 0.30) / 0.32).clamp(0.0, 1.0);

    // Multiply tint (classic fluorescent marker over printed text)
    let mul_r = (sr as f32) * (0.26 + 0.74 * (rgb.0 as f32 / 255.0));
    let mul_g = (sg as f32) * (0.26 + 0.74 * (rgb.1 as f32 / 255.0));
    let mul_b = (sb as f32) * (0.26 + 0.74 * (rgb.2 as f32 / 255.0));

    // Luminous screen/alpha glaze (vivid highlighter over dark IDE/UI)
    let glaze_a = 0.40;
    let glz_r = sr as f32 * (1.0 - glaze_a) + rgb.0 as f32 * glaze_a;
    let glz_g = sg as f32 * (1.0 - glaze_a) + rgb.1 as f32 * glaze_a;
    let glz_b = sb as f32 * (1.0 - glaze_a) + rgb.2 as f32 * glaze_a;

    let tr = glz_r + (mul_r - glz_r) * light_w;
    let tg = glz_g + (mul_g - glz_g) * light_w;
    let tb = glz_b + (mul_b - glz_b) * light_w;

    let or = (sr as f32 + (tr - sr as f32) * cov).clamp(0.0, 255.0) as u8;
    let og = (sg as f32 + (tg - sg as f32) * cov).clamp(0.0, 255.0) as u8;
    let ob = (sb as f32 + (tb - sb as f32) * cov).clamp(0.0, 255.0) as u8;
    (ob, og, or)
}

/// Seamless, zero-overlap-seam anti-aliased freehand optical highlighter stroke.
pub fn apply_highlight_stroke_bgra(
    bits: &mut [u8],
    buf_w: i32,
    buf_h: i32,
    pts: &[(i32, i32)],
    rgb: (u8, u8, u8),
    radius: i32,
    ox: i32,
    oy: i32,
) {
    if pts.is_empty() || buf_w <= 0 || buf_h <= 0 {
        return;
    }
    let rad = radius.max(4) as f32;
    let pad = radius.max(4) + 2;

    let mut min_x = i32::MAX;
    let mut min_y = i32::MAX;
    let mut max_x = i32::MIN;
    let mut max_y = i32::MIN;
    for &(px, py) in pts {
        let lx = px - ox;
        let ly = py - oy;
        min_x = min_x.min(lx);
        min_y = min_y.min(ly);
        max_x = max_x.max(lx);
        max_y = max_y.max(ly);
    }
    let bx0 = (min_x - pad).clamp(0, buf_w);
    let by0 = (min_y - pad).clamp(0, buf_h);
    let bx1 = (max_x + pad + 1).clamp(0, buf_w);
    let by1 = (max_y + pad + 1).clamp(0, buf_h);
    if bx1 <= bx0 || by1 <= by0 {
        return;
    }

    let mw = (bx1 - bx0) as usize;
    let mh = (by1 - by0) as usize;
    let mut mask = vec![0u8; mw * mh];
    let outer_sq = (rad + 1.1) * (rad + 1.1);

    let seg_count = if pts.len() == 1 { 1 } else { pts.len() - 1 };
    for si in 0..seg_count {
        let (ax, ay) = pts[si];
        let (bx, by) = if pts.len() == 1 { pts[0] } else { pts[si + 1] };
        let x0 = (ax - ox) as f32;
        let y0 = (ay - oy) as f32;
        let x1 = (bx - ox) as f32;
        let y1 = (by - oy) as f32;

        let sx0 = ((x0.min(x1) as i32) - pad).clamp(bx0, bx1);
        let sy0 = ((y0.min(y1) as i32) - pad).clamp(by0, by1);
        let sx1 = ((x0.max(x1) as i32) + pad + 1).clamp(bx0, bx1);
        let sy1 = ((y0.max(y1) as i32) + pad + 1).clamp(by0, by1);

        for y in sy0..sy1 {
            let py = y as f32 + 0.5;
            let row = (y - by0) as usize * mw;
            for x in sx0..sx1 {
                let d2 = point_seg_dist_sq(x as f32 + 0.5, py, x0, y0, x1, y1);
                if d2 <= outer_sq {
                    let cov = ((rad + 0.8 - d2.sqrt()) / 1.6).clamp(0.0, 1.0);
                    let u = (cov * 255.0).round() as u8;
                    let idx = row + (x - bx0) as usize;
                    if u > mask[idx] {
                        mask[idx] = u;
                    }
                }
            }
        }
    }

    for y in by0..by1 {
        let mrow = (y - by0) as usize * mw;
        let brow = (y as usize) * (buf_w as usize) * 4;
        for x in bx0..bx1 {
            let mv = mask[mrow + (x - bx0) as usize];
            if mv == 0 {
                continue;
            }
            let cov = mv as f32 / 255.0;
            let i = brow + (x as usize) * 4;
            let (ob, og, or) = blend_optical_highlighter(bits[i], bits[i + 1], bits[i + 2], rgb, cov);
            bits[i] = ob;
            bits[i + 1] = og;
            bits[i + 2] = or;
            bits[i + 3] = 255;
        }
    }
}

/// Softly dims everything inside `clip_area` that is OUTSIDE all `spotlights`,
/// keeping every spotlight box crystal clear like CleanShot X / Shottr!
pub fn apply_spotlights_bgra(
    bits: &mut [u8],
    buf_w: i32,
    buf_h: i32,
    clip_area: RECT,
    spotlights: &[RECT],
) {
    if spotlights.is_empty() || buf_w <= 0 || buf_h <= 0 {
        return;
    }
    let x0 = clip_area.left.clamp(0, buf_w);
    let y0 = clip_area.top.clamp(0, buf_h);
    let x1 = clip_area.right.clamp(0, buf_w);
    let y1 = clip_area.bottom.clamp(0, buf_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }

    for y in y0..y1 {
        let row = (y as usize) * (buf_w as usize) * 4;
        for x in x0..x1 {
            let mut inside = false;
            for sp in spotlights {
                if x >= sp.left && x < sp.right && y >= sp.top && y < sp.bottom {
                    inside = true;
                    break;
                }
            }
            if !inside {
                let i = row + (x as usize) * 4;
                bits[i] = ((bits[i] as u16 * 108 + 22 * 148) >> 8) as u8;
                bits[i + 1] = ((bits[i + 1] as u16 * 108 + 14 * 148) >> 8) as u8;
                bits[i + 2] = ((bits[i + 2] as u16 * 108 + 10 * 148) >> 8) as u8;
                bits[i + 3] = 255;
            }
        }
    }
}

/// Applies genuine 10x10 pixelation mosaic censor directly onto a top-down 32-bit BGRA buffer.
pub fn apply_mosaic_bgra(bits: &mut [u8], buf_w: i32, buf_h: i32, area: RECT, block: i32) {
    let b = block.max(4);
    let x0 = area.left.clamp(0, buf_w);
    let y0 = area.top.clamp(0, buf_h);
    let x1 = area.right.clamp(0, buf_w);
    let y1 = area.bottom.clamp(0, buf_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let mut by = y0;
    while by < y1 {
        let by_end = (by + b).min(y1);
        let mut bx = x0;
        while bx < x1 {
            let bx_end = (bx + b).min(x1);
            let mut sb = 0u64;
            let mut sg = 0u64;
            let mut sr = 0u64;
            let mut cnt = 0u64;
            for y in by..by_end {
                let row = (y as usize) * (buf_w as usize) * 4;
                for x in bx..bx_end {
                    let i = row + (x as usize) * 4;
                    sb += bits[i] as u64;
                    sg += bits[i + 1] as u64;
                    sr += bits[i + 2] as u64;
                    cnt += 1;
                }
            }
            if cnt > 0 {
                let ab = (sb / cnt) as u8;
                let ag = (sg / cnt) as u8;
                let ar = (sr / cnt) as u8;
                for y in by..by_end {
                    let row = (y as usize) * (buf_w as usize) * 4;
                    for x in bx..bx_end {
                        let i = row + (x as usize) * 4;
                        bits[i] = ab;
                        bits[i + 1] = ag;
                        bits[i + 2] = ar;
                        bits[i + 3] = 255;
                    }
                }
            }
            bx = bx_end;
        }
        by = by_end;
    }
}

/// Fast 2-pass separable box blur directly on a top-down 32-bit BGRA buffer.
/// Produces a smooth, silky frosted blur (great for censoring faces, emails, passwords).
pub fn apply_blur_bgra(bits: &mut [u8], buf_w: i32, buf_h: i32, area: RECT, radius: i32) {
    let r = radius.clamp(2, 18);
    let x0 = area.left.clamp(0, buf_w);
    let y0 = area.top.clamp(0, buf_h);
    let x1 = area.right.clamp(0, buf_w);
    let y1 = area.bottom.clamp(0, buf_h);
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let rw = (x1 - x0) as usize;
    let rh = (y1 - y0) as usize;
    let mut tmp = vec![0u8; rw * rh * 4];

    // Horizontal pass -> tmp
    for ly in 0..rh {
        let sy = (y0 + ly as i32) as usize;
        let srow = sy * (buf_w as usize) * 4;
        let trow = ly * rw * 4;
        for lx in 0..rw {
            let sx = x0 + lx as i32;
            let lo = (sx - r).max(x0);
            let hi = (sx + r).min(x1 - 1);
            let mut sb = 0u32;
            let mut sg = 0u32;
            let mut sr = 0u32;
            let cnt = (hi - lo + 1) as u32;
            for kx in lo..=hi {
                let i = srow + (kx as usize) * 4;
                sb += bits[i] as u32;
                sg += bits[i + 1] as u32;
                sr += bits[i + 2] as u32;
            }
            let ti = trow + lx * 4;
            tmp[ti] = (sb / cnt) as u8;
            tmp[ti + 1] = (sg / cnt) as u8;
            tmp[ti + 2] = (sr / cnt) as u8;
            tmp[ti + 3] = 255;
        }
    }

    // Vertical pass -> bits
    for ly in 0..rh {
        let sy = y0 + ly as i32;
        let lo = (sy - r).max(y0) - y0;
        let hi = (sy + r).min(y1 - 1) - y0;
        let cnt = (hi - lo + 1) as u32;
        let drow = (sy as usize) * (buf_w as usize) * 4;
        for lx in 0..rw {
            let mut sb = 0u32;
            let mut sg = 0u32;
            let mut sr = 0u32;
            for ky in lo..=hi {
                let ti = ((ky as usize) * rw + lx) * 4;
                sb += tmp[ti] as u32;
                sg += tmp[ti + 1] as u32;
                sr += tmp[ti + 2] as u32;
            }
            let di = drow + ((x0 + lx as i32) as usize) * 4;
            bits[di] = (sb / cnt) as u8;
            bits[di + 1] = (sg / cnt) as u8;
            bits[di + 2] = (sr / cnt) as u8;
            bits[di + 3] = 255;
        }
    }
}

/// Anti-aliased numbered step badge circle with soft drop shadow & crisp white ring.
fn draw_aa_step_badge_bgra(
    bits: &mut [u8],
    buf_w: i32,
    buf_h: i32,
    cx: i32,
    cy: i32,
    radius: i32,
    rgb: (u8, u8, u8),
) {
    let r = radius.max(11) as f32;
    let pad = radius + 10;
    let x0 = (cx - pad).clamp(0, buf_w);
    let y0 = (cy - pad).clamp(0, buf_h);
    let x1 = (cx + pad + 1).clamp(0, buf_w);
    let y1 = (cy + pad + 1).clamp(0, buf_h);
    let fcx = cx as f32;
    let fcy = cy as f32;

    for y in y0..y1 {
        let row = (y as usize) * (buf_w as usize) * 4;
        for x in x0..x1 {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let i = row + (x as usize) * 4;

            // Soft shadow shifted +2px down
            let sdx = fx - fcx;
            let sdy = fy - (fcy + 2.5);
            let sd = (sdx * sdx + sdy * sdy).sqrt() - (r + 1.5);
            if sd < 6.0 {
                let sa = (1.0 - (sd.max(0.0) / 6.0)).powi(2) * 0.42;
                let inv = 1.0 - sa;
                bits[i] = (bits[i] as f32 * inv) as u8;
                bits[i + 1] = (bits[i + 1] as f32 * inv) as u8;
                bits[i + 2] = (bits[i + 2] as f32 * inv) as u8;
            }

            let dx = fx - fcx;
            let dy = fy - fcy;
            let d = (dx * dx + dy * dy).sqrt();

            // Outer white ring [r-1.8 .. r+1.6]
            let ring_outer = r + 1.6;
            if d <= ring_outer + 0.8 {
                let a_outer = ((ring_outer + 0.8 - d) / 1.6).clamp(0.0, 1.0);
                let inner_t = ((r - 0.6 - d) / 1.4).clamp(0.0, 1.0);
                let tr = 248.0 + (rgb.0 as f32 - 248.0) * inner_t;
                let tg = 250.0 + (rgb.1 as f32 - 250.0) * inner_t;
                let tb = 252.0 + (rgb.2 as f32 - 252.0) * inner_t;
                let inv = 1.0 - a_outer;
                bits[i] = (bits[i] as f32 * inv + tb * a_outer).clamp(0.0, 255.0) as u8;
                bits[i + 1] = (bits[i + 1] as f32 * inv + tg * a_outer).clamp(0.0, 255.0) as u8;
                bits[i + 2] = (bits[i + 2] as f32 * inv + tr * a_outer).clamp(0.0, 255.0) as u8;
                bits[i + 3] = 255;
            }
        }
    }
}

/// Signed distance to a rounded rectangle centered at `(cx, cy)` with half-extents `(hx, hy)` and corner radius `cr`.
#[inline]
fn rounded_rect_sdf(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, cr: f32) -> f32 {
    let qx = (px - cx).abs() - (hx - cr);
    let qy = (py - cy).abs() - (hy - cr);
    let out_x = qx.max(0.0);
    let out_y = qy.max(0.0);
    (out_x * out_x + out_y * out_y).sqrt() + qx.max(qy).min(0.0) - cr
}

/// Wraps a finished cropped screenshot in a CleanShot X-style mesh gradient frame
/// with anti-aliased rounded corners, specular rim light, and realistic drop shadow.
pub fn wrap_with_backdrop_bgra(
    cw: u32,
    ch: u32,
    crop_bgra: &[u8],
    style: BackdropStyle,
) -> (u32, u32, Vec<u8>) {
    if style == BackdropStyle::None {
        return (cw, ch, crop_bgra.to_vec());
    }
    let pad = ((cw.min(ch) as f32 * 0.085).round() as u32).clamp(28, 56);
    let ow = cw + pad * 2;
    let oh = ch + pad * 2;
    let mut out = vec![255u8; (ow as usize) * (oh as usize) * 4];

    let (c0, c1, c2) = match style {
        BackdropStyle::Aurora => ((34.0f32, 22.0, 78.0), (124.0, 58.0, 237.0), (14.0, 165.0, 233.0)),
        BackdropStyle::Ocean => ((12.0, 32.0, 74.0), (14.0, 116.0, 144.0), (52.0, 211.0, 153.0)),
        BackdropStyle::Sunset => ((88.0, 28.0, 135.0), (225.0, 29.0, 72.0), (251.0, 146.0, 60.0)),
        BackdropStyle::Forest => ((10.0, 32.0, 28.0), (16.0, 95.0, 75.0), (52.0, 211.0, 153.0)),
        BackdropStyle::Obsidian => ((12.0, 16.0, 28.0), (30.0, 41.0, 59.0), (51.0, 65.0, 85.0)),
        BackdropStyle::None => ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
    };

    let f_ow = (ow.max(1)) as f32;
    let f_oh = (oh.max(1)) as f32;
    let cx = pad as f32 + cw as f32 * 0.5;
    let cy = pad as f32 + ch as f32 * 0.5;
    let hx = cw as f32 * 0.5;
    let hy = ch as f32 * 0.5;
    let cr = (cw.min(ch) as f32 * 0.06).clamp(10.0, 16.0);
    let shadow_blur = (pad as f32 * 0.72).clamp(18.0, 34.0);

    for y in 0..oh {
        let fy = y as f32 + 0.5;
        let v = fy / f_oh;
        let row = (y as usize) * (ow as usize) * 4;
        for x in 0..ow {
            let fx = x as f32 + 0.5;
            let u = fx / f_ow;

            // Smooth 3-color diagonal gradient with subtle radial glow
            let t = (u * 0.68 + v * 0.32).clamp(0.0, 1.0);
            let (mut br, mut bg, mut bb) = if t < 0.5 {
                let k = t * 2.0;
                (
                    c0.0 + (c1.0 - c0.0) * k,
                    c0.1 + (c1.1 - c0.1) * k,
                    c0.2 + (c1.2 - c0.2) * k,
                )
            } else {
                let k = (t - 0.5) * 2.0;
                (
                    c1.0 + (c2.0 - c1.0) * k,
                    c1.1 + (c2.1 - c1.1) * k,
                    c1.2 + (c2.2 - c1.2) * k,
                )
            };
            // Subtle warm/cool corner sheen
            let sheen = ((1.0 - ((u - 0.18).powi(2) + (v - 0.14).powi(2)).sqrt() * 1.4).max(0.0)).powi(2);
            br = (br + sheen * 32.0).min(255.0);
            bg = (bg + sheen * 36.0).min(255.0);
            bb = (bb + sheen * 44.0).min(255.0);

            // Realistic multi-falloff drop shadow shifted slightly downwards
            let sd_sh = rounded_rect_sdf(fx, fy - 9.0, cx, cy, hx + 1.0, hy + 1.0, cr);
            if sd_sh < shadow_blur {
                let k = (1.0 - (sd_sh.max(0.0) / shadow_blur)).powi(2);
                let sa = k * 0.52;
                let inv = 1.0 - sa;
                br = br * inv + 6.0 * sa;
                bg = bg * inv + 8.0 * sa;
                bb = bb * inv + 16.0 * sa;
            }

            // Rounded-corner anti-aliased screenshot composite + 1px specular glass border
            let sd = rounded_rect_sdf(fx, fy, cx, cy, hx, hy, cr);
            if sd <= 1.0 {
                let sx = (x as i32 - pad as i32).clamp(0, cw as i32 - 1) as usize;
                let sy = (y as i32 - pad as i32).clamp(0, ch as i32 - 1) as usize;
                let si = (sy * cw as usize + sx) * 4;
                let mut fb = crop_bgra[si] as f32;
                let mut fg = crop_bgra[si + 1] as f32;
                let mut fr = crop_bgra[si + 2] as f32;

                // Subtle 1px luminous inner edge rim
                if sd > -1.35 {
                    let rim = (1.0 - (sd + 0.35).abs()).clamp(0.0, 1.0) * 0.28;
                    fr = fr * (1.0 - rim) + 255.0 * rim;
                    fg = fg * (1.0 - rim) + 255.0 * rim;
                    fb = fb * (1.0 - rim) + 255.0 * rim;
                }

                let cov = (0.5 - sd).clamp(0.0, 1.0);
                let inv = 1.0 - cov;
                br = br * inv + fr * cov;
                bg = bg * inv + fg * cov;
                bb = bb * inv + fb * cov;
            }

            let i = row + (x as usize) * 4;
            out[i] = bb.clamp(0.0, 255.0) as u8;
            out[i + 1] = bg.clamp(0.0, 255.0) as u8;
            out[i + 2] = br.clamp(0.0, 255.0) as u8;
            out[i + 3] = 255;
        }
    }

    (ow, oh, out)
}

/// Runs native Windows OCR directly on an arbitrary top-down 32-bit BGRA region.
/// Pads very small strips (< 48px) with a clean border so single-line text recognizes reliably.
pub fn run_ocr_on_bgra(w: u32, h: u32, pixels: &[u8]) -> Result<String, String> {
    if w < 8 || h < 8 || pixels.len() < (w as usize * h as usize * 4) {
        return Err("Vùng chọn quá nhỏ để quét chữ.".into());
    }
    let pad = if w < 64 || h < 48 { 16u32 } else { 0u32 };
    let (ow, oh, buf_pixels): (u32, u32, Vec<u8>) = if pad > 0 {
        let nw = w + pad * 2;
        let nh = h + pad * 2;
        let bg_b = pixels[0];
        let bg_g = pixels[1];
        let bg_r = pixels[2];
        let mut out = vec![0u8; (nw * nh * 4) as usize];
        for px in out.chunks_exact_mut(4) {
            px[0] = bg_b;
            px[1] = bg_g;
            px[2] = bg_r;
            px[3] = 255;
        }
        let src_stride = (w * 4) as usize;
        let dst_stride = (nw * 4) as usize;
        for y in 0..h as usize {
            let s_off = y * src_stride;
            let d_off = (y + pad as usize) * dst_stride + (pad as usize) * 4;
            out[d_off..d_off + src_stride].copy_from_slice(&pixels[s_off..s_off + src_stride]);
        }
        (nw, nh, out)
    } else {
        (w, h, pixels.to_vec())
    };

    let engine = OcrEngine::TryCreateFromUserProfileLanguages()
        .map_err(|_| "Windows chưa cài gói ngôn ngữ OCR (Cài đặt Windows → Ngôn ngữ)".to_string())?;
    let buf = Buffer::Create(buf_pixels.len() as u32).map_err(|e| format!("{e:?}"))?;
    buf.SetLength(buf_pixels.len() as u32)
        .map_err(|e| format!("{e:?}"))?;
    unsafe {
        let access = buf
            .cast::<windows::Win32::System::WinRT::IBufferByteAccess>()
            .map_err(|e| format!("{e:?}"))?;
        let ptr = access.Buffer().map_err(|e| format!("{e:?}"))?;
        std::ptr::copy_nonoverlapping(buf_pixels.as_ptr(), ptr, buf_pixels.len());
    }
    let sb = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(
        &buf,
        BitmapPixelFormat::Bgra8,
        ow as i32,
        oh as i32,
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
        Err("Không phát hiện văn bản rõ ràng trong vùng đã chọn.".into())
    } else {
        Ok(text.trim().to_string())
    }
}

struct SnipSession {
    lang: AppLanguage,
    default_ocr: bool,
    vw: i32,
    vh: i32,
    src_dc: HDC,
    src_bmp: HBITMAP,
    src_bits: *const u8,
    dim_dc: HDC,
    dim_bmp: HBITMAP,
    buf_dc: HDC,
    buf_bmp: HBITMAP,
    buf_bits: *mut u8,
    font_bold: HFONT,
    font_sm: HFONT,
    font_xs: HFONT,
    font_annot: HFONT,
    font_badge: HFONT,

    crop: Option<RECT>,
    tool: SnipTool,
    color_idx: usize,
    stroke_w: i32,
    backdrop: BackdropStyle,
    censor_kind: CensorKind,
    crop_ratio: CropRatio,
    text_pill_bg: bool,
    drag: DragMode,
    annotations: Vec<Annotation>,
    redo_stack: Vec<Annotation>,
    in_progress: Option<Annotation>,
    editing_text: Option<(i32, i32, String)>,
    tb_hits: Vec<TbHit>,
    hovered_tb: Option<usize>,
    mx: i32,
    my: i32,
    outcome: SnipOutcome,
}

impl SnipSession {
    fn cur_rgb(&self) -> (u8, u8, u8) {
        PALETTE[self.color_idx % PALETTE.len()]
    }

    fn highlighter_radius(&self) -> i32 {
        match self.stroke_w {
            2 => 9,
            4 => 14,
            _ => 20,
        }
    }

    fn next_step_num(&self) -> u32 {
        self.annotations
            .iter()
            .filter_map(|a| match a {
                Annotation::StepBadge { num, .. } => Some(*num),
                _ => None,
            })
            .max()
            .unwrap_or(0)
            + 1
    }

    fn push_annotation(&mut self, ann: Annotation) {
        self.annotations.push(ann);
        self.redo_stack.clear();
    }

    fn commit_editing_text(&mut self) {
        if let Some((x, y, txt)) = self.editing_text.take() {
            if !txt.trim().is_empty() {
                self.push_annotation(Annotation::Text {
                    x,
                    y,
                    text: txt,
                    rgb: self.cur_rgb(),
                    pill_bg: self.text_pill_bg,
                });
            }
        }
    }

    fn select_tool(&mut self, t: SnipTool) {
        self.commit_editing_text();
        // Auto-pick vibrant Neon Yellow if switching to Highlighter from Pure White / Slate
        if t == SnipTool::Highlight && self.color_idx >= PALETTE.len() - 2 {
            self.color_idx = 0;
        }
        self.tool = t;
    }

    fn step_stroke_wheel(&mut self, dir: i32) {
        const SIZES: [i32; 4] = [2, 4, 7, 11];
        let cur_idx = SIZES.iter().position(|&s| s >= self.stroke_w).unwrap_or(1) as i32;
        let next_idx = (cur_idx + dir).clamp(0, (SIZES.len() - 1) as i32) as usize;
        self.stroke_w = SIZES[next_idx];
    }

    fn eraser_radius(&self) -> f32 {
        match self.stroke_w {
            2 => 10.0,
            4 => 16.0,
            7 => 24.0,
            _ => 34.0,
        }
    }

    fn hit_test_annotation(ann: &Annotation, px: i32, py: i32, eraser_r: f32) -> bool {
        let fx = px as f32;
        let fy = py as f32;
        match ann {
            Annotation::HighlightStroke { pts, radius, .. } => {
                let lim = eraser_r + (*radius as f32);
                let lim_sq = lim * lim;
                if pts.len() == 1 {
                    let dx = fx - pts[0].0 as f32;
                    let dy = fy - pts[0].1 as f32;
                    dx * dx + dy * dy <= lim_sq
                } else {
                    pts.windows(2).any(|w| {
                        point_seg_dist_sq(fx, fy, w[0].0 as f32, w[0].1 as f32, w[1].0 as f32, w[1].1 as f32) <= lim_sq
                    })
                }
            }
            Annotation::Pen { pts, width, .. } => {
                let lim = eraser_r + (*width as f32) * 0.5;
                let lim_sq = lim * lim;
                if pts.len() == 1 {
                    let dx = fx - pts[0].0 as f32;
                    let dy = fy - pts[0].1 as f32;
                    dx * dx + dy * dy <= lim_sq
                } else {
                    pts.windows(2).any(|w| {
                        point_seg_dist_sq(fx, fy, w[0].0 as f32, w[0].1 as f32, w[1].0 as f32, w[1].1 as f32) <= lim_sq
                    })
                }
            }
            Annotation::Arrow { x1, y1, x2, y2, width, .. }
            | Annotation::Ruler { x1, y1, x2, y2, width, .. } => {
                let lim = eraser_r + (*width as f32) * 0.6 + 6.0;
                point_seg_dist_sq(fx, fy, *x1 as f32, *y1 as f32, *x2 as f32, *y2 as f32) <= lim * lim
            }
            Annotation::RectBox { r, width, .. } | Annotation::EllipseBox { r, width, .. } => {
                let pad = eraser_r as i32 + *width;
                let expanded = RECT {
                    left: r.left - pad,
                    top: r.top - pad,
                    right: r.right + pad,
                    bottom: r.bottom + pad,
                };
                if !rect_contains(expanded, px, py) {
                    return false;
                }
                // Hit border ring or small shapes cleanly
                let inner_pad = (eraser_r as i32 + *width).max(6);
                if (r.right - r.left) <= inner_pad * 2 || (r.bottom - r.top) <= inner_pad * 2 {
                    return true;
                }
                let inner = RECT {
                    left: r.left + inner_pad,
                    top: r.top + inner_pad,
                    right: r.right - inner_pad,
                    bottom: r.bottom - inner_pad,
                };
                !rect_contains(inner, px, py)
            }
            Annotation::Spotlight { r } | Annotation::Mosaic { r, .. } | Annotation::Blur { r, .. } => {
                let pad = eraser_r as i32;
                let expanded = RECT {
                    left: r.left - pad,
                    top: r.top - pad,
                    right: r.right + pad,
                    bottom: r.bottom + pad,
                };
                rect_contains(expanded, px, py)
            }
            Annotation::StepBadge { x, y, radius, .. } => {
                let dx = fx - *x as f32;
                let dy = fy - *y as f32;
                let lim = eraser_r + *radius as f32 + 2.0;
                dx * dx + dy * dy <= lim * lim
            }
            Annotation::Text { x, y, text, .. } => {
                let approx_w = (text.chars().count() as f32 * 10.5).max(32.0) as i32;
                let approx_h = 26;
                let pad = eraser_r as i32 + 6;
                let box_r = RECT {
                    left: *x - 8 - pad,
                    top: *y - 4 - pad,
                    right: *x + approx_w + 8 + pad,
                    bottom: *y + approx_h + 4 + pad,
                };
                rect_contains(box_r, px, py)
            }
        }
    }

    /// Erases any annotation touching `(px, py)` and pushes it to `redo_stack` for instant Undo.
    fn erase_at(&mut self, px: i32, py: i32) -> bool {
        let er = self.eraser_radius();
        let mut removed = false;
        let mut i = self.annotations.len();
        while i > 0 {
            i -= 1;
            if Self::hit_test_annotation(&self.annotations[i], px, py, er) {
                let ann = self.annotations.remove(i);
                self.redo_stack.push(ann);
                removed = true;
            }
        }
        removed
    }

    fn tool_hint_vi(&self, t: SnipTool) -> &'static str {
        match t {
            SnipTool::Select => "Cắt  ·  Phím 1  ·  Kéo dời vùng hoặc kéo 8 nút góc  ·  Chuột phải: Khoanh lại",
            SnipTool::Highlight => "Bôi Highlight  ·  Phím 2  ·  Giữ Shift kẻ thẳng  ·  Cuộn chuột đổi cỡ đầu bút",
            SnipTool::Spotlight => "Tâm điểm  ·  Phím 3  ·  Làm tối vùng xung quanh để làm nổi vùng quan trọng",
            SnipTool::Pen => "Bút vẽ tay  ·  Phím 4  ·  Giữ Shift vẽ đường thẳng  ·  Cuộn chuột đổi nét",
            SnipTool::Arrow => "Mũi tên  ·  Phím 5  ·  Giữ Shift khóa góc 45°  ·  Cuộn chuột đổi nét",
            SnipTool::Ruler => "Đo khoảng cách  ·  Phím 0  ·  Kéo để đo px chuẩn  ·  Giữ Shift khóa góc 45°",
            SnipTool::Rect => "Khung chữ nhật  ·  Phím 6  ·  Giữ Shift vẽ hình vuông  ·  Cuộn chuột đổi nét",
            SnipTool::Ellipse => "Hình tròn / Oval  ·  Phím 7  ·  Giữ Shift vẽ hình tròn  ·  Cuộn chuột đổi nét",
            SnipTool::StepBadge => "Đóng số bước ①  ·  Phím 8  ·  Click đặt 1 → 2 → 3 tự động  ·  Undo để lùi số",
            SnipTool::Mosaic => "Che mờ bảo mật  ·  Phím 9  ·  Chọn Ô vuông / Mờ mịn ở hàng dưới",
            SnipTool::Text => "Gõ chữ  ·  Phím T  ·  Click đặt chữ, Enter chốt  ·  Bật/tắt nền pill ở hàng dưới",
            SnipTool::Eraser => "Tẩy nét  ·  Phím E  ·  Click hoặc kéo qua nét vẽ/chữ/che mờ để xóa  ·  Cuộn chuột đổi cỡ tẩy",
        }
    }

    fn crop_handles(c: RECT) -> [(u8, i32, i32); 8] {
        let mx = (c.left + c.right) / 2;
        let my = (c.top + c.bottom) / 2;
        [
            (0, c.left, c.top),
            (1, mx, c.top),
            (2, c.right, c.top),
            (3, c.right, my),
            (4, c.right, c.bottom),
            (5, mx, c.bottom),
            (6, c.left, c.bottom),
            (7, c.left, my),
        ]
    }

    fn hit_handle(&self, x: i32, y: i32) -> Option<u8> {
        let c = self.crop?;
        for (id, hx, hy) in Self::crop_handles(c) {
            if (x - hx).abs() <= 7 && (y - hy).abs() <= 7 {
                return Some(id);
            }
        }
        None
    }

    /// Renders all annotations in proper layering order:
    /// 1) Mosaic / Spotlight background dimming first so callouts stay 100% bright
    /// 2) Optical Highlighter strokes & shapes (Pen, Rect, Ellipse, Arrow)
    /// 3) Step Badges & Text Callout pills on top
    unsafe fn render_annotations_layer(
        &self,
        dc: HDC,
        bits: &mut [u8],
        buf_w: i32,
        buf_h: i32,
        clip_rect: RECT,
        ox: i32,
        oy: i32,
        extra: Option<&Annotation>,
    ) {
        let mut all_refs: Vec<&Annotation> = self.annotations.iter().collect();
        if let Some(ex) = extra {
            all_refs.push(ex);
        }

        // Layer 0: Mosaics & Smooth Blur directly on pixels first
        let _ = GdiFlush();
        for ann in &all_refs {
            match ann {
                Annotation::Mosaic { r, block } => {
                    let adj = RECT {
                        left: r.left - ox,
                        top: r.top - oy,
                        right: r.right - ox,
                        bottom: r.bottom - oy,
                    };
                    apply_mosaic_bgra(bits, buf_w, buf_h, adj, *block);
                }
                Annotation::Blur { r, radius } => {
                    let adj = RECT {
                        left: r.left - ox,
                        top: r.top - oy,
                        right: r.right - ox,
                        bottom: r.bottom - oy,
                    };
                    apply_blur_bgra(bits, buf_w, buf_h, adj, *radius);
                }
                _ => {}
            }
        }

        // Layer 1: Spotlight dim-around + luminous crisp border around every spotlight box
        let spotlights: Vec<RECT> = all_refs
            .iter()
            .filter_map(|a| match a {
                Annotation::Spotlight { r } => {
                    let nr = RECT {
                        left: r.left - ox,
                        top: r.top - oy,
                        right: r.right - ox,
                        bottom: r.bottom - oy,
                    };
                    if nr.right - nr.left >= 4 && nr.bottom - nr.top >= 4 {
                        Some(nr)
                    } else {
                        None
                    }
                }
                _ => None,
            })
            .collect();
        if !spotlights.is_empty() {
            let clip_adj = RECT {
                left: clip_rect.left - ox,
                top: clip_rect.top - oy,
                right: clip_rect.right - ox,
                bottom: clip_rect.bottom - oy,
            };
            apply_spotlights_bgra(bits, buf_w, buf_h, clip_adj, &spotlights);
            for sp in &spotlights {
                let pen = CreatePen(PS_SOLID, 2, gdi_rgb(248, 250, 252));
                let op = SelectObject(dc, pen);
                let ob = SelectObject(dc, GetStockObject(NULL_BRUSH));
                let _ = RoundRect(dc, sp.left, sp.top, sp.right, sp.bottom, 6, 6);
                SelectObject(dc, op);
                SelectObject(dc, ob);
                let _ = DeleteObject(pen);
            }
            let _ = GdiFlush();
        }

        // Layer 2: Optical Highlighter strokes (pixel-blended before vector arrows/text)
        for ann in &all_refs {
            if let Annotation::HighlightStroke { pts, rgb, radius } = ann {
                apply_highlight_stroke_bgra(bits, buf_w, buf_h, pts, *rgb, *radius, ox, oy);
            }
        }

        // Layer 3: Crisp vector shapes (Rect, Ellipse, Pen, Arrow)
        for ann in &all_refs {
            match ann {
                Annotation::RectBox { r, rgb, width } => {
                    let pen = CreatePen(PS_SOLID, *width, gdi_rgb(rgb.0, rgb.1, rgb.2));
                    let old_p = SelectObject(dc, pen);
                    let old_b = SelectObject(dc, GetStockObject(NULL_BRUSH));
                    let _ = RoundRect(
                        dc,
                        r.left - ox,
                        r.top - oy,
                        r.right - ox,
                        r.bottom - oy,
                        10,
                        10,
                    );
                    SelectObject(dc, old_p);
                    SelectObject(dc, old_b);
                    let _ = DeleteObject(pen);
                }
                Annotation::EllipseBox { r, rgb, width } => {
                    let pen = CreatePen(PS_SOLID, *width, gdi_rgb(rgb.0, rgb.1, rgb.2));
                    let old_p = SelectObject(dc, pen);
                    let old_b = SelectObject(dc, GetStockObject(NULL_BRUSH));
                    let _ = Ellipse(dc, r.left - ox, r.top - oy, r.right - ox, r.bottom - oy);
                    SelectObject(dc, old_p);
                    SelectObject(dc, old_b);
                    let _ = DeleteObject(pen);
                }
                Annotation::Pen { pts, rgb, width } => {
                    if pts.len() < 2 {
                        continue;
                    }
                    let pen = CreatePen(PS_SOLID, *width, gdi_rgb(rgb.0, rgb.1, rgb.2));
                    let old_p = SelectObject(dc, pen);
                    let _ = MoveToEx(dc, pts[0].0 - ox, pts[0].1 - oy, None);
                    for &(px, py) in &pts[1..] {
                        let _ = LineTo(dc, px - ox, py - oy);
                    }
                    SelectObject(dc, old_p);
                    let _ = DeleteObject(pen);
                }
                Annotation::Arrow {
                    x1,
                    y1,
                    x2,
                    y2,
                    rgb,
                    width,
                } => {
                    let (ax1, ay1, ax2, ay2) = (x1 - ox, y1 - oy, x2 - ox, y2 - oy);
                    let dx = (ax2 - ax1) as f64;
                    let dy = (ay2 - ay1) as f64;
                    let len = (dx * dx + dy * dy).sqrt();
                    if len < 4.0 {
                        continue;
                    }
                    let col = gdi_rgb(rgb.0, rgb.1, rgb.2);
                    let pen = CreatePen(PS_SOLID, *width, col);
                    let old_p = SelectObject(dc, pen);
                    let angle = dy.atan2(dx);
                    let head_len = (13.0 + (*width as f64) * 2.0).min(len * 0.48);
                    let shaft_x = ax2 - (head_len * 0.62 * angle.cos()).round() as i32;
                    let shaft_y = ay2 - (head_len * 0.62 * angle.sin()).round() as i32;
                    let _ = MoveToEx(dc, ax1, ay1, None);
                    let _ = LineTo(dc, shaft_x, shaft_y);

                    let wing = 0.44f64;
                    let p1 = POINT { x: ax2, y: ay2 };
                    let p2 = POINT {
                        x: ax2 - (head_len * (angle - wing).cos()).round() as i32,
                        y: ay2 - (head_len * (angle - wing).sin()).round() as i32,
                    };
                    let p3 = POINT {
                        x: ax2 - (head_len * (angle + wing).cos()).round() as i32,
                        y: ay2 - (head_len * (angle + wing).sin()).round() as i32,
                    };
                    let br = CreateSolidBrush(col);
                    let old_b = SelectObject(dc, br);
                    let _ = Polygon(dc, &[p1, p2, p3]);
                    SelectObject(dc, old_b);
                    SelectObject(dc, old_p);
                    let _ = DeleteObject(br);
                    let _ = DeleteObject(pen);
                }
                Annotation::Ruler {
                    x1,
                    y1,
                    x2,
                    y2,
                    rgb,
                    width,
                } => {
                    let (ax1, ay1, ax2, ay2) = (x1 - ox, y1 - oy, x2 - ox, y2 - oy);
                    let dx = (ax2 - ax1) as f64;
                    let dy = (ay2 - ay1) as f64;
                    let len = (dx * dx + dy * dy).sqrt();
                    if len < 3.0 {
                        continue;
                    }
                    let col = gdi_rgb(rgb.0, rgb.1, rgb.2);
                    let pen = CreatePen(PS_SOLID, (*width).max(2), col);
                    let old_p = SelectObject(dc, pen);
                    let _ = MoveToEx(dc, ax1, ay1, None);
                    let _ = LineTo(dc, ax2, ay2);

                    // Crisp perpendicular end ticks
                    let nx = (-dy / len) * 6.0;
                    let ny = (dx / len) * 6.0;
                    let _ = MoveToEx(dc, ax1 - nx.round() as i32, ay1 - ny.round() as i32, None);
                    let _ = LineTo(dc, ax1 + nx.round() as i32, ay1 + ny.round() as i32);
                    let _ = MoveToEx(dc, ax2 - nx.round() as i32, ay2 - ny.round() as i32, None);
                    let _ = LineTo(dc, ax2 + nx.round() as i32, ay2 + ny.round() as i32);
                    SelectObject(dc, old_p);
                    let _ = DeleteObject(pen);

                    // Live pixel length pill right at midpoint
                    let px_lbl = format!("{} px", len.round() as i32);
                    let mx = (ax1 + ax2) / 2;
                    let my = (ay1 + ay2) / 2;
                    let pw = 58;
                    let ph = 20;
                    let pr = RECT {
                        left: mx - pw / 2,
                        top: my - ph / 2,
                        right: mx + pw / 2,
                        bottom: my + ph / 2,
                    };
                    let pbg = CreateSolidBrush(gdi_rgb(12, 16, 26));
                    let pbd = CreatePen(PS_SOLID, 1, col);
                    let ob = SelectObject(dc, pbg);
                    let op = SelectObject(dc, pbd);
                    let _ = RoundRect(dc, pr.left, pr.top, pr.right, pr.bottom, 8, 8);
                    SelectObject(dc, ob);
                    SelectObject(dc, op);
                    let _ = DeleteObject(pbg);
                    let _ = DeleteObject(pbd);

                    SetBkMode(dc, TRANSPARENT);
                    let of = SelectObject(dc, self.font_xs);
                    SetTextColor(dc, gdi_rgb(248, 250, 252));
                    let mut wtxt: Vec<u16> = px_lbl.encode_utf16().collect();
                    let mut rr = pr;
                    DrawTextW(dc, &mut wtxt, &mut rr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                    SelectObject(dc, of);
                }
                _ => {}
            }
        }

        // Layer 4: Anti-aliased Step Badges & Sleek Callout Text Pills
        let _ = GdiFlush();
        for ann in &all_refs {
            if let Annotation::StepBadge {
                x,
                y,
                num,
                rgb,
                radius,
            } = ann
            {
                let bx = x - ox;
                let by = y - oy;
                draw_aa_step_badge_bgra(bits, buf_w, buf_h, bx, by, *radius, *rgb);
                // Crisp high-contrast bold step number
                let lum = 0.299 * rgb.0 as f32 + 0.587 * rgb.1 as f32 + 0.114 * rgb.2 as f32;
                let fg = if lum > 165.0 {
                    gdi_rgb(10, 14, 24)
                } else {
                    gdi_rgb(255, 255, 255)
                };
                SetBkMode(dc, TRANSPARENT);
                let of = SelectObject(dc, self.font_badge);
                SetTextColor(dc, fg);
                let mut num_w: Vec<u16> = num.to_string().encode_utf16().collect();
                let mut nr = RECT {
                    left: bx - *radius,
                    top: by - *radius,
                    right: bx + *radius,
                    bottom: by + *radius,
                };
                DrawTextW(dc, &mut num_w, &mut nr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                SelectObject(dc, of);
                let _ = GdiFlush();
            }
        }

        for ann in &all_refs {
            if let Annotation::Text { x, y, text, rgb, pill_bg } = ann {
                self.draw_callout_text_pill(dc, x - ox, y - oy, text, *rgb, *pill_bg);
            }
        }
    }

    /// Draws a high-contrast rounded callout pill (or crisp outlined bare text) behind annotation text.
    unsafe fn draw_callout_text_pill(
        &self,
        dc: HDC,
        x: i32,
        y: i32,
        text: &str,
        rgb: (u8, u8, u8),
        pill_bg: bool,
    ) {
        SetBkMode(dc, TRANSPARENT);
        let old_f = SelectObject(dc, self.font_annot);
        let mut wtxt: Vec<u16> = text.encode_utf16().collect();
        let mut calc = RECT {
            left: 0,
            top: 0,
            right: 0,
            bottom: 0,
        };
        DrawTextW(dc, &mut wtxt, &mut calc, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        let tw = (calc.right - calc.left).max(12);
        let th = (calc.bottom - calc.top).max(20);

        if pill_bg {
            let pr = RECT {
                left: x - 8,
                top: y - 4,
                right: x + tw + 8,
                bottom: y + th + 4,
            };
            let bg = CreateSolidBrush(gdi_rgb(12, 16, 26));
            let bdr = CreatePen(PS_SOLID, 1, gdi_rgb(rgb.0, rgb.1, rgb.2));
            let ob = SelectObject(dc, bg);
            let op = SelectObject(dc, bdr);
            let _ = RoundRect(dc, pr.left, pr.top, pr.right, pr.bottom, 10, 10);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            let _ = DeleteObject(bg);
            let _ = DeleteObject(bdr);
        } else {
            // Crisp dark shadow offset for legible bare text over bright screenshots
            let mut sh = RECT { left: x + 1, top: y + 1, right: x + tw + 5, bottom: y + th + 3 };
            SetTextColor(dc, gdi_rgb(6, 9, 16));
            DrawTextW(dc, &mut wtxt, &mut sh, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        }

        let mut fg = RECT {
            left: x,
            top: y,
            right: x + tw + 4,
            bottom: y + th + 2,
        };
        SetTextColor(dc, gdi_rgb(rgb.0, rgb.1, rgb.2));
        DrawTextW(dc, &mut wtxt, &mut fg, DT_LEFT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old_f);
    }

    /// Renders the final cropped region (`include_edits=false` for pristine OCR; `true` applies annotations + optional CleanShot backdrop!).
    unsafe fn render_final_crop(&self, include_edits: bool) -> Option<(u32, u32, Vec<u8>)> {
        let c = self.crop?;
        let cw = (c.right - c.left).clamp(0, self.vw);
        let ch = (c.bottom - c.top).clamp(0, self.vh);
        if cw < 4 || ch < 4 {
            return None;
        }
        let out_dc = CreateCompatibleDC(self.src_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: cw,
                biHeight: -ch,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut ptr: *mut c_void = std::ptr::null_mut();
        let out_bmp = CreateDIBSection(out_dc, &bmi, DIB_RGB_COLORS, &mut ptr, HANDLE::default(), 0).ok()?;
        let old_b = SelectObject(out_dc, out_bmp);
        let _ = BitBlt(out_dc, 0, 0, cw, ch, self.src_dc, c.left, c.top, SRCCOPY);
        let _ = GdiFlush();

        let byte_len = (cw as usize) * (ch as usize) * 4;
        let bits = std::slice::from_raw_parts_mut(ptr as *mut u8, byte_len);
        if include_edits {
            self.render_annotations_layer(out_dc, bits, cw, ch, c, c.left, c.top, None);
            let _ = GdiFlush();
        }
        for px in bits.chunks_exact_mut(4) {
            px[3] = 255;
        }
        let raw_crop = bits.to_vec();
        SelectObject(out_dc, old_b);
        let _ = DeleteObject(out_bmp);
        let _ = DeleteDC(out_dc);

        if include_edits && self.backdrop != BackdropStyle::None {
            Some(wrap_with_backdrop_bgra(cw as u32, ch as u32, &raw_crop, self.backdrop))
        } else {
            Some((cw as u32, ch as u32, raw_crop))
        }
    }

    /// Draws a live 5x pixel zoom magnifier near the cursor before the user drags a crop.
    unsafe fn paint_pre_crop_loupe(&self, dc: HDC, buf_slice: &mut [u8]) {
        let cell = 7i32;
        let grid = 15i32; // 15x15 = 105x105 zoomed grid
        let lw = grid * cell + 8;
        let lh = grid * cell + 34;
        let lx = if self.mx + 22 + lw < self.vw {
            self.mx + 22
        } else {
            (self.mx - lw - 22).max(8)
        };
        let ly = if self.my + 22 + lh < self.vh {
            self.my + 22
        } else {
            (self.my - lh - 22).max(8)
        };

        let bg = CreateSolidBrush(gdi_rgb(13, 17, 28));
        let bdr = CreatePen(PS_SOLID, 1, gdi_rgb(56, 189, 248));
        let ob = SelectObject(dc, bg);
        let op = SelectObject(dc, bdr);
        let _ = RoundRect(dc, lx, ly, lx + lw, ly + lh, 12, 12);
        SelectObject(dc, ob);
        SelectObject(dc, op);
        let _ = DeleteObject(bg);
        let _ = DeleteObject(bdr);
        let _ = GdiFlush();

        let src_sl = std::slice::from_raw_parts(self.src_bits, (self.vw as usize) * (self.vh as usize) * 4);
        let half = grid / 2;
        let gx0 = lx + 4;
        let gy0 = ly + 4;

        let mut center_rgb = (0u8, 0u8, 0u8);
        for dy in -half..=half {
            let sy = (self.my + dy).clamp(0, self.vh - 1);
            for dx in -half..=half {
                let sx = (self.mx + dx).clamp(0, self.vw - 1);
                let si = ((sy as usize) * (self.vw as usize) + (sx as usize)) * 4;
                let (b, g, r) = (src_sl[si], src_sl[si + 1], src_sl[si + 2]);
                if dx == 0 && dy == 0 {
                    center_rgb = (r, g, b);
                }
                let px0 = gx0 + (dx + half) * cell;
                let py0 = gy0 + (dy + half) * cell;
                for py in py0..(py0 + cell).min(self.vh) {
                    if py < 0 { continue; }
                    let brow = (py as usize) * (self.vw as usize) * 4;
                    for px in px0..(px0 + cell).min(self.vw) {
                        if px < 0 { continue; }
                        let di = brow + (px as usize) * 4;
                        let is_grid_line = px == px0 || py == py0;
                        buf_slice[di] = if is_grid_line { b.saturating_sub(14) } else { b };
                        buf_slice[di + 1] = if is_grid_line { g.saturating_sub(14) } else { g };
                        buf_slice[di + 2] = if is_grid_line { r.saturating_sub(14) } else { r };
                        buf_slice[di + 3] = 255;
                    }
                }
            }
        }

        // Highlight center target pixel
        let cpx = gx0 + half * cell;
        let cpy = gy0 + half * cell;
        let cp = CreatePen(PS_SOLID, 2, gdi_rgb(56, 189, 248));
        let op = SelectObject(dc, cp);
        let ob = SelectObject(dc, GetStockObject(NULL_BRUSH));
        let _ = RoundRect(dc, cpx, cpy, cpx + cell + 1, cpy + cell + 1, 2, 2);
        SelectObject(dc, op);
        SelectObject(dc, ob);
        let _ = DeleteObject(cp);

        // Footer coordinates + HEX readout
        SetBkMode(dc, TRANSPARENT);
        let of = SelectObject(dc, self.font_xs);
        SetTextColor(dc, gdi_rgb(226, 232, 240));
        let info = format!("{},{} · #{:02X}{:02X}{:02X}", self.mx, self.my, center_rgb.0, center_rgb.1, center_rgb.2);
        let mut iw: Vec<u16> = info.encode_utf16().collect();
        let mut ir = RECT {
            left: lx + 4,
            top: gy0 + grid * cell + 4,
            right: lx + lw - 4,
            bottom: ly + lh - 2,
        };
        DrawTextW(dc, &mut iw, &mut ir, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, of);
    }

    unsafe fn paint_frame(&mut self, hdc_paint: HDC) {
        let _ = BitBlt(self.buf_dc, 0, 0, self.vw, self.vh, self.dim_dc, 0, 0, SRCCOPY);
        self.tb_hits.clear();

        let dc = self.buf_dc;
        let byte_len = (self.vw as usize) * (self.vh as usize) * 4;
        let buf_slice = std::slice::from_raw_parts_mut(self.buf_bits, byte_len);

        if let Some(c) = self.crop {
            let cw = (c.right - c.left).max(0);
            let ch = (c.bottom - c.top).max(0);
            if cw > 0 && ch > 0 {
                let _ = BitBlt(dc, c.left, c.top, cw, ch, self.src_dc, c.left, c.top, SRCCOPY);

                // Clip annotations strictly to crop box
                let rgn = CreateRectRgn(c.left, c.top, c.right, c.bottom);
                SelectClipRgn(dc, rgn);
                self.render_annotations_layer(
                    dc,
                    buf_slice,
                    self.vw,
                    self.vh,
                    c,
                    0,
                    0,
                    self.in_progress.as_ref(),
                );
                if let Some((tx, ty, ref tbuf)) = self.editing_text {
                    let preview = format!("{tbuf}|");
                    self.draw_callout_text_pill(dc, tx, ty, &preview, self.cur_rgb(), self.text_pill_bg);
                }

                // Live translucent brush size preview ring when hovering inside crop
                if rect_contains(c, self.mx, self.my)
                    && (self.drag == DragMode::None || self.tool == SnipTool::Eraser)
                {
                    let preview = match self.tool {
                        SnipTool::Highlight => Some((self.highlighter_radius(), self.cur_rgb())),
                        SnipTool::Pen => Some(((self.stroke_w / 2).max(2), self.cur_rgb())),
                        SnipTool::StepBadge => Some((13 + self.stroke_w / 2, self.cur_rgb())),
                        SnipTool::Eraser => Some((self.eraser_radius().round() as i32, (251, 113, 133))),
                        _ => None,
                    };
                    if let Some((pr, rgb)) = preview {
                        let pen = CreatePen(PS_SOLID, if self.tool == SnipTool::Eraser { 2 } else { 1 }, gdi_rgb(rgb.0, rgb.1, rgb.2));
                        let op = SelectObject(dc, pen);
                        let ob = SelectObject(dc, GetStockObject(NULL_BRUSH));
                        let _ = Ellipse(dc, self.mx - pr, self.my - pr, self.mx + pr, self.my + pr);
                        SelectObject(dc, op);
                        SelectObject(dc, ob);
                        let _ = DeleteObject(pen);
                    }
                }

                SelectClipRgn(dc, HRGN::default());
                let _ = DeleteObject(rgn);

                // Crisp selection frame (accented when CleanShot Backdrop is armed!)
                let frame_rgb = self.backdrop.accent_rgb();
                let frame_w = if self.backdrop != BackdropStyle::None { 3 } else { 2 };
                let frame_pen = CreatePen(PS_SOLID, frame_w, gdi_rgb(frame_rgb.0, frame_rgb.1, frame_rgb.2));
                let old_p = SelectObject(dc, frame_pen);
                let old_b = SelectObject(dc, GetStockObject(NULL_BRUSH));
                let _ = RoundRect(dc, c.left, c.top, c.right, c.bottom, 0, 0);
                SelectObject(dc, old_p);
                SelectObject(dc, old_b);
                let _ = DeleteObject(frame_pen);

                if !matches!(self.drag, DragMode::CreatingCrop { .. }) {
                    let h_br = CreateSolidBrush(gdi_rgb(248, 250, 252));
                    let h_pen = CreatePen(PS_SOLID, 1, gdi_rgb(frame_rgb.0, frame_rgb.1, frame_rgb.2));
                    let old_b = SelectObject(dc, h_br);
                    let old_p = SelectObject(dc, h_pen);
                    for (_, hx, hy) in Self::crop_handles(c) {
                        let _ = Ellipse(dc, hx - 4, hy - 4, hx + 5, hy + 5);
                    }
                    SelectObject(dc, old_b);
                    SelectObject(dc, old_p);
                    let _ = DeleteObject(h_br);
                    let _ = DeleteObject(h_pen);
                }

                // Live dimension pill + optional CleanShot backdrop pill above crop
                let dim_s = if self.backdrop != BackdropStyle::None {
                    let b_tr = crate::i18n::translate(self.lang, self.backdrop.label_vi());
                    format!("{cw} × {ch} px  ·  ✦ {b_tr}")
                } else {
                    format!("{cw} × {ch} px")
                };
                let pill_w = if self.backdrop != BackdropStyle::None { 228 } else { 98 };
                let pill_h = 22;
                let px1 = c.left.clamp(8, (self.vw - pill_w - 8).max(8));
                let py1 = if c.top >= pill_h + 10 { c.top - pill_h - 6 } else { c.top + 6 };
                let p_br = CreateSolidBrush(gdi_rgb(13, 17, 28));
                let p_pen = CreatePen(PS_SOLID, 1, gdi_rgb(frame_rgb.0, frame_rgb.1, frame_rgb.2));
                let old_b = SelectObject(dc, p_br);
                let old_p = SelectObject(dc, p_pen);
                let _ = RoundRect(dc, px1, py1, px1 + pill_w, py1 + pill_h, 9, 9);
                SelectObject(dc, old_b);
                SelectObject(dc, old_p);
                let _ = DeleteObject(p_br);
                let _ = DeleteObject(p_pen);

                SetBkMode(dc, TRANSPARENT);
                let old_f = SelectObject(dc, self.font_xs);
                SetTextColor(dc, gdi_rgb(240, 246, 255));
                let mut dim_w: Vec<u16> = dim_s.encode_utf16().collect();
                let mut dr = RECT {
                    left: px1,
                    top: py1,
                    right: px1 + pill_w,
                    bottom: py1 + pill_h,
                };
                DrawTextW(dc, &mut dim_w, &mut dr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
                SelectObject(dc, old_f);

                // Sleek 2-row Floating Studio Dock once crop is released!
                if !matches!(self.drag, DragMode::CreatingCrop { .. }) && cw >= 12 && ch >= 12 {
                    self.paint_toolbar(dc, c);
                }
            }
        } else {
            // Top instruction pill + Live 5x Magnifier Loupe before cropping
            let hint_raw = if self.default_ocr {
                "Kéo chuột khoanh vùng chữ để quét OCR hoặc Highlight · Chỉnh sửa  ·  Esc: Hủy"
            } else {
                "Kéo chuột khoanh vùng để Cắt · Highlight · Tâm điểm · Số ① · Nền đẹp  ·  Esc: Hủy"
            };
            let hint = crate::i18n::translate(self.lang, hint_raw);
            let bw = 590.min(self.vw - 32);
            let bh = 36;
            let bx1 = (self.vw - bw) / 2;
            let by1 = 22;
            let br = CreateSolidBrush(gdi_rgb(13, 17, 28));
            let pen = CreatePen(PS_SOLID, 1, gdi_rgb(56, 189, 248));
            let old_b = SelectObject(dc, br);
            let old_p = SelectObject(dc, pen);
            let _ = RoundRect(dc, bx1, by1, bx1 + bw, by1 + bh, 18, 18);
            SelectObject(dc, old_b);
            SelectObject(dc, old_p);
            let _ = DeleteObject(br);
            let _ = DeleteObject(pen);

            SetBkMode(dc, TRANSPARENT);
            let old_f = SelectObject(dc, self.font_bold);
            SetTextColor(dc, gdi_rgb(248, 250, 252));
            let mut hw: Vec<u16> = hint.encode_utf16().collect();
            let mut hr = RECT {
                left: bx1 + 12,
                top: by1,
                right: bx1 + bw - 12,
                bottom: by1 + bh,
            };
            DrawTextW(dc, &mut hw, &mut hr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dc, old_f);

            self.paint_pre_crop_loupe(dc, buf_slice);
        }

        let _ = BitBlt(hdc_paint, 0, 0, self.vw, self.vh, self.buf_dc, 0, 0, SRCCOPY);
    }

    /// Draws a crisp mini vector icon centered at `(cx, cy)` inside a toolbar button.
    unsafe fn draw_tool_mini_icon(dc: HDC, tool: SnipTool, cx: i32, cy: i32, col: COLORREF) {
        let pen = CreatePen(PS_SOLID, 1, col);
        let op = SelectObject(dc, pen);
        let ob = SelectObject(dc, GetStockObject(NULL_BRUSH));
        match tool {
            SnipTool::Select => {
                // Crop corner marks
                let _ = MoveToEx(dc, cx - 5, cy - 3, None);
                let _ = LineTo(dc, cx - 5, cy + 4);
                let _ = LineTo(dc, cx + 4, cy + 4);
                let _ = MoveToEx(dc, cx - 3, cy - 4, None);
                let _ = LineTo(dc, cx + 4, cy - 4);
                let _ = LineTo(dc, cx + 4, cy + 5);
            }
            SnipTool::Highlight => {
                // Angled highlighter bar over underline
                let _ = MoveToEx(dc, cx - 5, cy + 4, None);
                let _ = LineTo(dc, cx + 5, cy + 4);
                let _ = MoveToEx(dc, cx - 3, cy + 1, None);
                let _ = LineTo(dc, cx + 2, cy - 4);
                let _ = LineTo(dc, cx + 5, cy - 1);
                let _ = LineTo(dc, cx, cy + 2);
                let _ = LineTo(dc, cx - 3, cy + 1);
            }
            SnipTool::Spotlight => {
                let _ = RoundRect(dc, cx - 5, cy - 4, cx + 5, cy + 4, 2, 2);
                let br = CreateSolidBrush(col);
                let old_b2 = SelectObject(dc, br);
                let _ = Ellipse(dc, cx - 2, cy - 2, cx + 2, cy + 2);
                SelectObject(dc, old_b2);
                let _ = DeleteObject(br);
            }
            SnipTool::Pen => {
                let _ = MoveToEx(dc, cx - 5, cy + 4, None);
                let _ = LineTo(dc, cx + 3, cy - 4);
                let _ = LineTo(dc, cx + 5, cy - 2);
                let _ = LineTo(dc, cx - 2, cy + 4);
                let _ = LineTo(dc, cx - 5, cy + 4);
            }
            SnipTool::Arrow => {
                let _ = MoveToEx(dc, cx - 5, cy + 4, None);
                let _ = LineTo(dc, cx + 4, cy - 4);
                let _ = MoveToEx(dc, cx - 1, cy - 4, None);
                let _ = LineTo(dc, cx + 4, cy - 4);
                let _ = LineTo(dc, cx + 4, cy + 1);
            }
            SnipTool::Ruler => {
                let _ = MoveToEx(dc, cx - 5, cy, None);
                let _ = LineTo(dc, cx + 5, cy);
                let _ = MoveToEx(dc, cx - 5, cy - 3, None);
                let _ = LineTo(dc, cx - 5, cy + 3);
                let _ = MoveToEx(dc, cx + 5, cy - 3, None);
                let _ = LineTo(dc, cx + 5, cy + 3);
                let _ = MoveToEx(dc, cx, cy - 2, None);
                let _ = LineTo(dc, cx, cy + 2);
            }
            SnipTool::Rect => {
                let _ = RoundRect(dc, cx - 5, cy - 4, cx + 5, cy + 4, 3, 3);
            }
            SnipTool::Ellipse => {
                let _ = Ellipse(dc, cx - 5, cy - 4, cx + 5, cy + 4);
            }
            SnipTool::StepBadge => {
                let _ = Ellipse(dc, cx - 5, cy - 5, cx + 5, cy + 5);
                let _ = MoveToEx(dc, cx, cy - 3, None);
                let _ = LineTo(dc, cx, cy + 3);
            }
            SnipTool::Mosaic => {
                // 2x2 mosaic checker grid
                let br = CreateSolidBrush(col);
                let old_b2 = SelectObject(dc, br);
                let _ = RoundRect(dc, cx - 5, cy - 5, cx, cy, 0, 0);
                let _ = RoundRect(dc, cx, cy, cx + 5, cy + 5, 0, 0);
                SelectObject(dc, old_b2);
                let _ = DeleteObject(br);
                let _ = RoundRect(dc, cx - 5, cy - 5, cx + 5, cy + 5, 1, 1);
            }
            SnipTool::Text => {
                let _ = MoveToEx(dc, cx - 4, cy - 4, None);
                let _ = LineTo(dc, cx + 4, cy - 4);
                let _ = MoveToEx(dc, cx, cy - 4, None);
                let _ = LineTo(dc, cx, cy + 4);
                let _ = MoveToEx(dc, cx - 2, cy + 4, None);
                let _ = LineTo(dc, cx + 2, cy + 4);
            }
            SnipTool::Eraser => {
                // Classic angled eraser block with base swipe line
                let _ = MoveToEx(dc, cx - 5, cy + 1, None);
                let _ = LineTo(dc, cx, cy - 4);
                let _ = LineTo(dc, cx + 5, cy + 1);
                let _ = LineTo(dc, cx + 1, cy + 4);
                let _ = LineTo(dc, cx - 3, cy + 4);
                let _ = LineTo(dc, cx - 5, cy + 1);
                let _ = MoveToEx(dc, cx - 4, cy + 4, None);
                let _ = LineTo(dc, cx + 5, cy + 4);
            }
        }
        SelectObject(dc, op);
        SelectObject(dc, ob);
        let _ = DeleteObject(pen);
    }

    /// Sleek 3-row floating Studio Dock (vector icons + contextual sub-mode + shortcut hint bar).
    unsafe fn paint_toolbar(&mut self, dc: HDC, c: RECT) {
        let tb_w = 768.min(self.vw - 16);
        let tb_h = 104;
        let tx = ((c.left + c.right - tb_w) / 2).clamp(8, (self.vw - tb_w - 8).max(8));
        let ty = if c.bottom + tb_h + 12 <= self.vh {
            c.bottom + 10
        } else if c.top >= tb_h + 16 {
            c.top - tb_h - 10
        } else {
            (self.vh - tb_h - 12).max(8)
        };

        // Subtle outer ambient shadow + dark obsidian dock shell
        let sh_br = CreateSolidBrush(gdi_rgb(4, 7, 14));
        let sh_p = CreatePen(PS_SOLID, 1, gdi_rgb(24, 32, 48));
        let ob = SelectObject(dc, sh_br);
        let op = SelectObject(dc, sh_p);
        let _ = RoundRect(dc, tx - 2, ty + 2, tx + tb_w + 2, ty + tb_h + 4, 17, 17);
        SelectObject(dc, ob);
        SelectObject(dc, op);
        let _ = DeleteObject(sh_br);
        let _ = DeleteObject(sh_p);

        let bg = CreateSolidBrush(gdi_rgb(13, 17, 28));
        let bdr = CreatePen(PS_SOLID, 1, gdi_rgb(68, 84, 114));
        let old_b = SelectObject(dc, bg);
        let old_p = SelectObject(dc, bdr);
        let _ = RoundRect(dc, tx, ty, tx + tb_w, ty + tb_h, 15, 15);
        SelectObject(dc, old_b);
        SelectObject(dc, old_p);
        let _ = DeleteObject(bg);
        let _ = DeleteObject(bdr);

        // Delicate 1px hairlines separating Row 1 / Row 2 / Row 3
        let div_p = CreatePen(PS_SOLID, 1, gdi_rgb(30, 39, 58));
        let od = SelectObject(dc, div_p);
        let _ = MoveToEx(dc, tx + 10, ty + 40, None);
        let _ = LineTo(dc, tx + tb_w - 10, ty + 40);
        let _ = MoveToEx(dc, tx + 10, ty + 78, None);
        let _ = LineTo(dc, tx + tb_w - 10, ty + 78);
        SelectObject(dc, od);
        let _ = DeleteObject(div_p);

        SetBkMode(dc, TRANSPARENT);
        let btn_h = 28;
        let hov_idx = self.hovered_tb;

        let draw_btn = |hits: &mut Vec<TbHit>,
                        x: &mut i32,
                        y: i32,
                        w: i32,
                        lbl_vi: &str,
                        bg_c: COLORREF,
                        fg_c: COLORREF,
                        bdr_c: COLORREF,
                        act: TbAction| {
            let idx = hits.len();
            let is_hov = hov_idx == Some(idx);
            let r = RECT {
                left: *x,
                top: y,
                right: *x + w,
                bottom: y + btn_h,
            };
            let br = CreateSolidBrush(bg_c);
            let pn = CreatePen(
                PS_SOLID,
                1,
                if is_hov { gdi_rgb(148, 210, 255) } else { bdr_c },
            );
            let ob = SelectObject(dc, br);
            let op = SelectObject(dc, pn);
            let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, 8, 8);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            let _ = DeleteObject(br);
            let _ = DeleteObject(pn);

            let of = SelectObject(dc, self.font_sm);
            SetTextColor(dc, fg_c);
            let tr = crate::i18n::translate(self.lang, lbl_vi);
            let mut wtxt: Vec<u16> = tr.encode_utf16().collect();
            let mut rr = r;
            DrawTextW(dc, &mut wtxt, &mut rr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dc, of);
            hits.push(TbHit { r, act });
            *x += w + 4;
        };

        // ── ROW 1: 12 Pro Creative Tools with Crisp Vector Icons ─────────────
        let row1_y = ty + 6;
        let tools: [(SnipTool, &str, i32); 12] = [
            (SnipTool::Select, "Cắt", 50),
            (SnipTool::Highlight, "Bôi", 52),
            (SnipTool::Spotlight, "Tâm điểm", 78),
            (SnipTool::Pen, "Bút", 50),
            (SnipTool::Arrow, "Mũi tên", 68),
            (SnipTool::Ruler, "Đo", 48),
            (SnipTool::Rect, "Khung", 62),
            (SnipTool::Ellipse, "Tròn", 54),
            (SnipTool::StepBadge, "Số ①", 56),
            (SnipTool::Mosaic, "Che mờ", 68),
            (SnipTool::Text, "Chữ", 52),
            (SnipTool::Eraser, "Tẩy", 52),
        ];
        let row1_total: i32 = tools.iter().map(|t| t.2 + 4).sum::<i32>() - 4;
        let mut x1 = (tx + (tb_w - row1_total) / 2).max(tx + 8);
        for (t, lbl, w) in tools {
            let idx = self.tb_hits.len();
            let is_hov = hov_idx == Some(idx);
            let active = self.tool == t;
            let r = RECT {
                left: x1,
                top: row1_y,
                right: x1 + w,
                bottom: row1_y + btn_h,
            };
            let (bg_c, fg_c, bdr_c) = if active {
                let acc = match t {
                    SnipTool::Highlight => (250, 204, 21),
                    SnipTool::Ruler => (52, 211, 153),
                    SnipTool::Eraser => (251, 113, 133),
                    _ => (56, 189, 248),
                };
                (gdi_rgb(acc.0, acc.1, acc.2), gdi_rgb(10, 14, 24), gdi_rgb(255, 255, 255))
            } else if is_hov {
                (gdi_rgb(36, 46, 70), gdi_rgb(248, 250, 252), gdi_rgb(96, 144, 204))
            } else {
                (gdi_rgb(23, 30, 46), gdi_rgb(220, 228, 240), gdi_rgb(44, 55, 78))
            };
            let br = CreateSolidBrush(bg_c);
            let pn = CreatePen(PS_SOLID, 1, bdr_c);
            let ob = SelectObject(dc, br);
            let op = SelectObject(dc, pn);
            let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, 8, 8);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            let _ = DeleteObject(br);
            let _ = DeleteObject(pn);

            Self::draw_tool_mini_icon(dc, t, r.left + 12, r.top + btn_h / 2, fg_c);
            let of = SelectObject(dc, self.font_sm);
            SetTextColor(dc, fg_c);
            let tr = crate::i18n::translate(self.lang, lbl);
            let mut wtxt: Vec<u16> = tr.encode_utf16().collect();
            let mut tr_r = RECT {
                left: r.left + 21,
                top: r.top,
                right: r.right - 3,
                bottom: r.bottom,
            };
            DrawTextW(dc, &mut wtxt, &mut tr_r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
            SelectObject(dc, of);
            self.tb_hits.push(TbHit { r, act: TbAction::Tool(t) });
            x1 += w + 4;
        }

        // ── ROW 2: 8 Colors | S/M/L/XL | Backdrop Dot | Contextual Pill | Undo/Redo/Clear | Export ─
        let row2_y = ty + 45;
        let mut x2 = tx + 10;
        for (ci, &(r, g, b)) in PALETTE.iter().enumerate() {
            let sr = RECT {
                left: x2,
                top: row2_y + 6,
                right: x2 + 16,
                bottom: row2_y + 22,
            };
            let sel = ci == self.color_idx;
            if sel {
                let ring_p = CreatePen(PS_SOLID, 1, gdi_rgb(255, 255, 255));
                let ring_b = GetStockObject(NULL_BRUSH);
                let op = SelectObject(dc, ring_p);
                let ob = SelectObject(dc, ring_b);
                let _ = Ellipse(dc, sr.left - 2, sr.top - 2, sr.right + 2, sr.bottom + 2);
                SelectObject(dc, op);
                SelectObject(dc, ob);
                let _ = DeleteObject(ring_p);
            }
            let br = CreateSolidBrush(gdi_rgb(r, g, b));
            let pn = CreatePen(PS_SOLID, 1, gdi_rgb(80, 92, 118));
            let ob = SelectObject(dc, br);
            let op = SelectObject(dc, pn);
            let _ = Ellipse(dc, sr.left, sr.top, sr.right, sr.bottom);
            SelectObject(dc, ob);
            SelectObject(dc, op);
            let _ = DeleteObject(br);
            let _ = DeleteObject(pn);
            self.tb_hits.push(TbHit { r: sr, act: TbAction::Color(ci) });
            x2 += 20;
        }

        x2 += 4;
        let sz_lbl = match self.stroke_w {
            2 => "S",
            4 => "M",
            7 => "L",
            _ => "XL",
        };
        draw_btn(
            &mut self.tb_hits,
            &mut x2,
            row2_y,
            26,
            sz_lbl,
            gdi_rgb(24, 31, 48),
            gdi_rgb(240, 246, 255),
            gdi_rgb(56, 68, 92),
            TbAction::CycleStroke,
        );

        // Backdrop pill with live colored gradient dot inside!
        let bd_on = self.backdrop != BackdropStyle::None;
        let bd_acc = self.backdrop.accent_rgb();
        let bd_w = 102;
        let bd_r = RECT { left: x2, top: row2_y, right: x2 + bd_w, bottom: row2_y + btn_h };
        let bd_hov = hov_idx == Some(self.tb_hits.len());
        let bd_br = CreateSolidBrush(if bd_on { gdi_rgb(38, 28, 66) } else { gdi_rgb(24, 31, 48) });
        let bd_pn = CreatePen(
            PS_SOLID,
            1,
            if bd_hov { gdi_rgb(148, 210, 255) } else if bd_on { gdi_rgb(bd_acc.0, bd_acc.1, bd_acc.2) } else { gdi_rgb(52, 64, 88) },
        );
        let ob = SelectObject(dc, bd_br);
        let op = SelectObject(dc, bd_pn);
        let _ = RoundRect(dc, bd_r.left, bd_r.top, bd_r.right, bd_r.bottom, 8, 8);
        SelectObject(dc, ob);
        SelectObject(dc, op);
        let _ = DeleteObject(bd_br);
        let _ = DeleteObject(bd_pn);
        // Mini color dot
        let dot_br = CreateSolidBrush(gdi_rgb(bd_acc.0, bd_acc.1, bd_acc.2));
        let dot_pn = CreatePen(PS_SOLID, 1, gdi_rgb(255, 255, 255));
        let ob = SelectObject(dc, dot_br);
        let op = SelectObject(dc, dot_pn);
        let _ = Ellipse(dc, bd_r.left + 8, bd_r.top + 10, bd_r.left + 16, bd_r.top + 18);
        SelectObject(dc, ob);
        SelectObject(dc, op);
        let _ = DeleteObject(dot_br);
        let _ = DeleteObject(dot_pn);
        let of = SelectObject(dc, self.font_sm);
        SetTextColor(dc, if bd_on { gdi_rgb(244, 240, 255) } else { gdi_rgb(214, 224, 238) });
        let bd_tr = crate::i18n::translate(self.lang, self.backdrop.label_vi());
        let mut bd_wtxt: Vec<u16> = bd_tr.encode_utf16().collect();
        let mut bd_tr_r = RECT { left: bd_r.left + 19, top: bd_r.top, right: bd_r.right - 4, bottom: bd_r.bottom };
        DrawTextW(dc, &mut bd_wtxt, &mut bd_tr_r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, of);
        self.tb_hits.push(TbHit { r: bd_r, act: TbAction::CycleBackdrop });
        x2 += bd_w + 4;

        // Contextual sub-mode pill (Censor Mosaic/Blur, Crop Ratio, or Text Pill toggle!)
        match self.tool {
            SnipTool::Mosaic => {
                let lbl = if self.censor_kind == CensorKind::Mosaic { "Ô vuông" } else { "Mờ mịn" };
                draw_btn(
                    &mut self.tb_hits,
                    &mut x2,
                    row2_y,
                    58,
                    lbl,
                    gdi_rgb(32, 42, 66),
                    gdi_rgb(125, 211, 252),
                    gdi_rgb(56, 189, 248),
                    TbAction::ToggleCensorKind,
                );
            }
            SnipTool::Select => {
                draw_btn(
                    &mut self.tb_hits,
                    &mut x2,
                    row2_y,
                    76,
                    self.crop_ratio.label_vi(),
                    if self.crop_ratio == CropRatio::Free { gdi_rgb(24, 31, 48) } else { gdi_rgb(22, 44, 68) },
                    if self.crop_ratio == CropRatio::Free { gdi_rgb(203, 213, 225) } else { gdi_rgb(125, 211, 252) },
                    if self.crop_ratio == CropRatio::Free { gdi_rgb(52, 64, 88) } else { gdi_rgb(56, 189, 248) },
                    TbAction::CycleRatio,
                );
            }
            SnipTool::Text => {
                draw_btn(
                    &mut self.tb_hits,
                    &mut x2,
                    row2_y,
                    60,
                    if self.text_pill_bg { "Nền chữ" } else { "Chữ trần" },
                    gdi_rgb(32, 42, 66),
                    gdi_rgb(248, 250, 252),
                    gdi_rgb(96, 144, 204),
                    TbAction::ToggleTextPill,
                );
            }
            _ => {}
        }

        // High-contrast Undo / Redo / Clear All buttons
        let has_ann = !self.annotations.is_empty();
        let has_redo = !self.redo_stack.is_empty();
        draw_btn(
            &mut self.tb_hits,
            &mut x2,
            row2_y,
            26,
            "↶",
            if has_ann { gdi_rgb(34, 44, 66) } else { gdi_rgb(20, 26, 40) },
            if has_ann { gdi_rgb(255, 255, 255) } else { gdi_rgb(100, 114, 138) },
            if has_ann { gdi_rgb(96, 120, 158) } else { gdi_rgb(44, 54, 74) },
            TbAction::Undo,
        );
        draw_btn(
            &mut self.tb_hits,
            &mut x2,
            row2_y,
            26,
            "↷",
            if has_redo { gdi_rgb(34, 44, 66) } else { gdi_rgb(20, 26, 40) },
            if has_redo { gdi_rgb(255, 255, 255) } else { gdi_rgb(100, 114, 138) },
            if has_redo { gdi_rgb(96, 120, 158) } else { gdi_rgb(44, 54, 74) },
            TbAction::Redo,
        );
        if has_ann && x2 + 40 < tx + tb_w - 224 {
            draw_btn(
                &mut self.tb_hits,
                &mut x2,
                row2_y,
                38,
                "Xóa",
                gdi_rgb(54, 22, 34),
                gdi_rgb(253, 164, 175),
                gdi_rgb(136, 40, 66),
                TbAction::ClearAll,
            );
        }

        // Right-aligned Action Group: OCR | Chép ảnh | Lưu PNG | ✕
        let actions_w = 50 + 4 + 70 + 4 + 66 + 4 + 26;
        let mut xa = (tx + tb_w - actions_w - 8).max(x2 + 4);
        draw_btn(
            &mut self.tb_hits,
            &mut xa,
            row2_y,
            50,
            "OCR",
            gdi_rgb(14, 165, 233),
            gdi_rgb(255, 255, 255),
            gdi_rgb(56, 189, 248),
            TbAction::RunOcr,
        );
        draw_btn(
            &mut self.tb_hits,
            &mut xa,
            row2_y,
            70,
            "Chép ảnh",
            gdi_rgb(248, 250, 252),
            gdi_rgb(10, 14, 24),
            gdi_rgb(255, 255, 255),
            TbAction::CopyImage,
        );
        draw_btn(
            &mut self.tb_hits,
            &mut xa,
            row2_y,
            66,
            "Lưu PNG",
            gdi_rgb(16, 185, 129),
            gdi_rgb(6, 24, 18),
            gdi_rgb(52, 211, 153),
            TbAction::SavePng,
        );
        draw_btn(
            &mut self.tb_hits,
            &mut xa,
            row2_y,
            26,
            "✕",
            gdi_rgb(68, 24, 38),
            gdi_rgb(251, 113, 133),
            gdi_rgb(136, 36, 62),
            TbAction::Cancel,
        );

        // ── ROW 3: Contextual Shortcut & Status Micro Strip ──────────────────
        let hint_tool = hov_idx
            .and_then(|i| self.tb_hits.get(i))
            .and_then(|h| match h.act {
                TbAction::Tool(t) => Some(t),
                _ => None,
            })
            .unwrap_or(self.tool);
        let hint_raw = self.tool_hint_vi(hint_tool);
        let hint_tr = crate::i18n::translate(self.lang, hint_raw);
        let of = SelectObject(dc, self.font_xs);
        SetTextColor(dc, gdi_rgb(156, 174, 200));
        let mut htxt: Vec<u16> = hint_tr.encode_utf16().collect();
        let mut hr = RECT {
            left: tx + 14,
            top: ty + 79,
            right: tx + tb_w - 86,
            bottom: ty + tb_h - 3,
        };
        DrawTextW(dc, &mut htxt, &mut hr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

        let right_stat = if has_ann {
            format!("{} nét · Ctrl+Z", self.annotations.len())
        } else {
            "Esc: Hủy".to_string()
        };
        SetTextColor(dc, if has_ann { gdi_rgb(56, 189, 248) } else { gdi_rgb(122, 138, 162) });
        let mut st_w: Vec<u16> = right_stat.encode_utf16().collect();
        let mut sr = RECT {
            left: tx + tb_w - 110,
            top: ty + 79,
            right: tx + tb_w - 12,
            bottom: ty + tb_h - 3,
        };
        DrawTextW(dc, &mut st_w, &mut sr, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, of);
    }

    unsafe fn finish_with_action(&mut self, hwnd: HWND, act: TbAction) {
        self.commit_editing_text();
        match act {
            TbAction::RunOcr => {
                if let Some((w, h, pix)) = self.render_final_crop(false) {
                    self.outcome = SnipOutcome::OcrResult(run_ocr_on_bgra(w, h, &pix));
                } else {
                    self.outcome = SnipOutcome::OcrResult(Err("Chưa khoanh vùng quét chữ.".into()));
                }
            }
            TbAction::CopyImage => {
                if let Some((w, h, pix)) = self.render_final_crop(true) {
                    if write_clipboard_bgra(hwnd, w, h, &pix) {
                        self.outcome = SnipOutcome::CopiedImage { width: w, height: h };
                    } else {
                        self.outcome = SnipOutcome::Error("Không chép được ảnh vào Clipboard".into());
                    }
                } else {
                    self.outcome = SnipOutcome::Cancelled;
                }
            }
            TbAction::SavePng => {
                if let Some((w, h, pix)) = self.render_final_crop(true) {
                    let ts = Local::now().format("%Y%m%d_%H%M%S");
                    let path = pictures_dir().join(format!("MeNotch_Snip_{ts}.png"));
                    match save_bgra_png(&path, w, h, &pix) {
                        Ok(()) => {
                            let sz = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                            self.outcome = SnipOutcome::SavedPng(CaptureResult {
                                is_video: false,
                                file_path: path.to_string_lossy().to_string(),
                                duration_secs: 0,
                                size_bytes: sz,
                            });
                        }
                        Err(e) => self.outcome = SnipOutcome::Error(e),
                    }
                } else {
                    self.outcome = SnipOutcome::Cancelled;
                }
            }
            _ => self.outcome = SnipOutcome::Cancelled,
        }
        let _ = ReleaseCapture();
        PostQuitMessage(0);
    }
}

fn snip_class_registered() -> &'static OnceLock<()> {
    static LOCK: OnceLock<()> = OnceLock::new();
    &LOCK
}

unsafe extern "system" fn snip_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut SnipSession;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SETCURSOR => {
            if (lparam.0 & 0xFFFF) as u32 == HTCLIENT {
                let cid = if st.tb_hits.iter().any(|h| rect_contains(h.r, st.mx, st.my)) {
                    IDC_HAND
                } else if let Some(hid) = st.hit_handle(st.mx, st.my) {
                    match hid {
                        0 | 4 => IDC_SIZENWSE,
                        2 | 6 => IDC_SIZENESW,
                        1 | 5 => IDC_SIZENS,
                        _ => IDC_SIZEWE,
                    }
                } else if let Some(c) = st.crop {
                    if rect_contains(c, st.mx, st.my) {
                        match st.tool {
                            SnipTool::Select => IDC_SIZEALL,
                            SnipTool::Text => IDC_IBEAM,
                            SnipTool::StepBadge => IDC_HAND,
                            _ => IDC_CROSS,
                        }
                    } else {
                        IDC_ARROW
                    }
                } else {
                    IDC_CROSS
                };
                if let Ok(cur) = LoadCursorW(None, cid) {
                    SetCursor(cur);
                }
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            st.mx = x;
            st.my = y;

            // 1. Check floating toolbar clicks first
            if let Some(act) = st.tb_hits.iter().find(|h| rect_contains(h.r, x, y)).map(|h| h.act) {
                match act {
                    TbAction::Tool(t) => st.select_tool(t),
                    TbAction::Color(ci) => st.color_idx = ci,
                    TbAction::CycleStroke => {
                        st.step_stroke_wheel(1);
                    }
                    TbAction::CycleBackdrop => {
                        st.backdrop = st.backdrop.next();
                    }
                    TbAction::CycleRatio => {
                        st.crop_ratio = st.crop_ratio.next();
                        if let Some(c) = st.crop {
                            st.crop = Some(st.crop_ratio.apply_to_rect(c, st.vw, st.vh));
                        }
                    }
                    TbAction::ToggleCensorKind => {
                        st.censor_kind = if st.censor_kind == CensorKind::Mosaic {
                            CensorKind::Blur
                        } else {
                            CensorKind::Mosaic
                        };
                    }
                    TbAction::ToggleTextPill => {
                        st.text_pill_bg = !st.text_pill_bg;
                    }
                    TbAction::ClearAll => {
                        if !st.annotations.is_empty() {
                            st.redo_stack.extend(st.annotations.drain(..).rev());
                        }
                    }
                    TbAction::Undo => {
                        if st.editing_text.is_some() {
                            st.editing_text = None;
                        } else if let Some(popped) = st.annotations.pop() {
                            st.redo_stack.push(popped);
                        }
                    }
                    TbAction::Redo => {
                        if let Some(restored) = st.redo_stack.pop() {
                            st.annotations.push(restored);
                        }
                    }
                    TbAction::RunOcr | TbAction::CopyImage | TbAction::SavePng | TbAction::Cancel => {
                        st.finish_with_action(hwnd, act);
                        return LRESULT(0);
                    }
                }
                let _ = InvalidateRect(hwnd, None, BOOL(0));
                let _ = UpdateWindow(hwnd);
                return LRESULT(0);
            }

            // 2. Check crop resize handles
            if let Some(hid) = st.hit_handle(x, y) {
                if let Some(c) = st.crop {
                    st.commit_editing_text();
                    st.drag = DragMode::ResizingCrop { handle: hid, orig: c };
                    SetCapture(hwnd);
                    return LRESULT(0);
                }
            }

            // 3. Inside existing crop box: apply selected tool or move crop
            if let Some(c) = st.crop {
                if rect_contains(c, x, y) {
                    match st.tool {
                        SnipTool::Select => {
                            st.commit_editing_text();
                            st.drag = DragMode::MovingCrop { sx: x, sy: y, orig: c };
                            SetCapture(hwnd);
                        }
                        SnipTool::Text => {
                            st.commit_editing_text();
                            st.editing_text = Some((x, y - 10, String::new()));
                        }
                        SnipTool::StepBadge => {
                            st.commit_editing_text();
                            let num = st.next_step_num();
                            let r = 13 + st.stroke_w / 2;
                            let rgb = st.cur_rgb();
                            st.push_annotation(Annotation::StepBadge {
                                x,
                                y,
                                num,
                                rgb,
                                radius: r,
                            });
                        }
                        SnipTool::Highlight => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::HighlightStroke {
                                pts: vec![(x, y)],
                                rgb: st.cur_rgb(),
                                radius: st.highlighter_radius(),
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Spotlight => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::Spotlight {
                                r: norm_rect(x, y, x, y),
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Pen => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::Pen {
                                pts: vec![(x, y)],
                                rgb: st.cur_rgb(),
                                width: st.stroke_w,
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Arrow => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::Arrow {
                                x1: x,
                                y1: y,
                                x2: x,
                                y2: y,
                                rgb: st.cur_rgb(),
                                width: st.stroke_w,
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Ruler => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::Ruler {
                                x1: x,
                                y1: y,
                                x2: x,
                                y2: y,
                                rgb: st.cur_rgb(),
                                width: st.stroke_w.min(4),
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Rect => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::RectBox {
                                r: norm_rect(x, y, x, y),
                                rgb: st.cur_rgb(),
                                width: st.stroke_w,
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Ellipse => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(Annotation::EllipseBox {
                                r: norm_rect(x, y, x, y),
                                rgb: st.cur_rgb(),
                                width: st.stroke_w,
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Mosaic => {
                            st.commit_editing_text();
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            st.in_progress = Some(if st.censor_kind == CensorKind::Blur {
                                Annotation::Blur {
                                    r: norm_rect(x, y, x, y),
                                    radius: 9,
                                }
                            } else {
                                Annotation::Mosaic {
                                    r: norm_rect(x, y, x, y),
                                    block: 10,
                                }
                            });
                            SetCapture(hwnd);
                        }
                        SnipTool::Eraser => {
                            st.commit_editing_text();
                            st.erase_at(x, y);
                            st.drag = DragMode::DrawingTool { sx: x, sy: y };
                            SetCapture(hwnd);
                        }
                    }
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                    return LRESULT(0);
                }
            }

            // 4. Outside or no crop yet: start a fresh crop drag!
            st.commit_editing_text();
            st.annotations.clear();
            st.redo_stack.clear();
            st.in_progress = None;
            st.crop = Some(norm_rect(x, y, x, y));
            st.drag = DragMode::CreatingCrop { sx: x, sy: y };
            SetCapture(hwnd);
            let _ = InvalidateRect(hwnd, None, BOOL(0));
            let _ = UpdateWindow(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = ((lparam.0 & 0xFFFF) as i16 as i32).clamp(0, (st.vw - 1).max(0));
            let y = (((lparam.0 >> 16) & 0xFFFF) as i16 as i32).clamp(0, (st.vh - 1).max(0));
            st.mx = x;
            st.my = y;

            if st.drag == DragMode::None {
                let new_hov = st.tb_hits.iter().position(|h| rect_contains(h.r, x, y));
                let hov_changed = new_hov != st.hovered_tb;
                st.hovered_tb = new_hov;
                let need_brush_preview = st.crop.is_some_and(|c| {
                    rect_contains(c, x, y)
                        && matches!(
                            st.tool,
                            SnipTool::Highlight | SnipTool::Pen | SnipTool::StepBadge | SnipTool::Eraser
                        )
                });
                if st.crop.is_none() || hov_changed || need_brush_preview {
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                }
                return LRESULT(0);
            }

            let shift = is_shift_down();
            match st.drag {
                DragMode::None => return LRESULT(0),
                DragMode::CreatingCrop { sx, sy } => {
                    st.crop = Some(norm_rect(sx, sy, x, y));
                }
                DragMode::MovingCrop { sx, sy, orig } => {
                    let w = orig.right - orig.left;
                    let h = orig.bottom - orig.top;
                    let nl = (orig.left + (x - sx)).clamp(0, (st.vw - w).max(0));
                    let nt = (orig.top + (y - sy)).clamp(0, (st.vh - h).max(0));
                    st.crop = Some(RECT {
                        left: nl,
                        top: nt,
                        right: nl + w,
                        bottom: nt + h,
                    });
                }
                DragMode::ResizingCrop { handle, orig } => {
                    let mut l = orig.left;
                    let mut t = orig.top;
                    let mut r = orig.right;
                    let mut b = orig.bottom;
                    match handle {
                        0 => { l = x; t = y; }
                        1 => { t = y; }
                        2 => { r = x; t = y; }
                        3 => { r = x; }
                        4 => { r = x; b = y; }
                        5 => { b = y; }
                        6 => { l = x; b = y; }
                        _ => { l = x; }
                    }
                    st.crop = Some(norm_rect(l, t, r, b));
                }
                DragMode::DrawingTool { sx, sy } => {
                    if st.tool == SnipTool::Eraser {
                        st.erase_at(x, y);
                        let _ = InvalidateRect(hwnd, None, BOOL(0));
                        let _ = UpdateWindow(hwnd);
                        return LRESULT(0);
                    }
                    if let Some(ref mut ann) = st.in_progress {
                        match ann {
                            Annotation::HighlightStroke { pts, .. } => {
                                if shift {
                                    // Laser-straight horizontal or vertical text highlighter bar!
                                    let (ex, ey) = if (x - sx).abs() >= (y - sy).abs() {
                                        (x, sy)
                                    } else {
                                        (sx, y)
                                    };
                                    pts.clear();
                                    pts.push((sx, sy));
                                    pts.push((ex, ey));
                                } else if let Some(&(lx, ly)) = pts.last() {
                                    if (x - lx).abs() + (y - ly).abs() >= 3 {
                                        pts.push((x, y));
                                    }
                                }
                            }
                            Annotation::Pen { pts, .. } => {
                                if shift {
                                    pts.clear();
                                    pts.push((sx, sy));
                                    pts.push((x, y));
                                } else if let Some(&(lx, ly)) = pts.last() {
                                    if (x - lx).abs() + (y - ly).abs() >= 2 {
                                        pts.push((x, y));
                                    }
                                }
                            }
                            Annotation::Arrow { x2, y2, .. } | Annotation::Ruler { x2, y2, .. } => {
                                if shift {
                                    let dx = (x - sx) as f64;
                                    let dy = (y - sy) as f64;
                                    let len = (dx * dx + dy * dy).sqrt();
                                    let snapped = (dy.atan2(dx) / (std::f64::consts::FRAC_PI_4)).round()
                                        * std::f64::consts::FRAC_PI_4;
                                    *x2 = sx + (len * snapped.cos()).round() as i32;
                                    *y2 = sy + (len * snapped.sin()).round() as i32;
                                } else {
                                    *x2 = x;
                                    *y2 = y;
                                }
                            }
                            Annotation::RectBox { r, .. } | Annotation::EllipseBox { r, .. } => {
                                if shift {
                                    let side = (x - sx).abs().max((y - sy).abs());
                                    let ex = sx + if x >= sx { side } else { -side };
                                    let ey = sy + if y >= sy { side } else { -side };
                                    *r = norm_rect(sx, sy, ex, ey);
                                } else {
                                    *r = norm_rect(sx, sy, x, y);
                                }
                            }
                            Annotation::Spotlight { r }
                            | Annotation::Mosaic { r, .. }
                            | Annotation::Blur { r, .. } => {
                                *r = norm_rect(sx, sy, x, y);
                            }
                            Annotation::StepBadge { .. } | Annotation::Text { .. } => {}
                        }
                    }
                }
            }
            let _ = InvalidateRect(hwnd, None, BOOL(0));
            let _ = UpdateWindow(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if st.drag != DragMode::None {
                let _ = ReleaseCapture();
                if matches!(st.drag, DragMode::CreatingCrop { .. }) {
                    if let Some(c) = st.crop {
                        if (c.right - c.left) < 10 || (c.bottom - c.top) < 10 {
                            st.crop = None;
                        }
                    }
                }
                if let Some(ann) = st.in_progress.take() {
                    let keep = match &ann {
                        Annotation::Spotlight { r }
                        | Annotation::Mosaic { r, .. }
                        | Annotation::Blur { r, .. }
                        | Annotation::RectBox { r, .. }
                        | Annotation::EllipseBox { r, .. } => {
                            (r.right - r.left) >= 4 || (r.bottom - r.top) >= 4
                        }
                        Annotation::Ruler { x1, y1, x2, y2, .. } => {
                            (x2 - x1).abs() >= 4 || (y2 - y1).abs() >= 4
                        }
                        _ => true,
                    };
                    if keep {
                        st.push_annotation(ann);
                    }
                }
                st.drag = DragMode::None;
                let _ = InvalidateRect(hwnd, None, BOOL(0));
                let _ = UpdateWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if st.crop.is_some() {
                st.commit_editing_text();
                st.crop = None;
                st.annotations.clear();
                st.redo_stack.clear();
                st.in_progress = None;
                let _ = InvalidateRect(hwnd, None, BOOL(0));
                let _ = UpdateWindow(hwnd);
            } else {
                st.outcome = SnipOutcome::Cancelled;
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_CHAR => {
            if let Some((_, _, ref mut txt)) = st.editing_text {
                if let Some(ch) = char::from_u32(wparam.0 as u32) {
                    if ch == '\x08' {
                        txt.pop();
                    } else if ch == '\r' || ch == '\n' {
                        st.commit_editing_text();
                    } else if !ch.is_control() {
                        txt.push(ch);
                    }
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            let ctrl = (GetKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
            let shift = is_shift_down();
            if vk == VK_ESCAPE.0 {
                if st.editing_text.is_some() {
                    st.editing_text = None;
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                } else {
                    st.outcome = SnipOutcome::Cancelled;
                    let _ = ReleaseCapture();
                    PostQuitMessage(0);
                }
                return LRESULT(0);
            }
            if ctrl && vk == b'Z' as u16 {
                if shift {
                    if let Some(restored) = st.redo_stack.pop() {
                        st.annotations.push(restored);
                    }
                } else if st.editing_text.is_some() {
                    st.editing_text = None;
                } else if let Some(popped) = st.annotations.pop() {
                    st.redo_stack.push(popped);
                }
                let _ = InvalidateRect(hwnd, None, BOOL(0));
                let _ = UpdateWindow(hwnd);
                return LRESULT(0);
            }
            if ctrl && vk == b'Y' as u16 {
                if let Some(restored) = st.redo_stack.pop() {
                    st.annotations.push(restored);
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                }
                return LRESULT(0);
            }
            if ctrl && vk == b'C' as u16 && st.crop.is_some() {
                st.finish_with_action(hwnd, TbAction::CopyImage);
                return LRESULT(0);
            }
            if ctrl && vk == b'S' as u16 && st.crop.is_some() {
                st.finish_with_action(hwnd, TbAction::SavePng);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 && st.editing_text.is_none() && st.crop.is_some() {
                let act = if st.default_ocr {
                    TbAction::RunOcr
                } else {
                    TbAction::CopyImage
                };
                st.finish_with_action(hwnd, act);
                return LRESULT(0);
            }
            // Instant single-key tool & backdrop shortcuts when not typing text
            if !ctrl && st.editing_text.is_none() && st.crop.is_some() {
                let handled = match vk as u8 {
                    b'1' => { st.select_tool(SnipTool::Select); true }
                    b'2' => { st.select_tool(SnipTool::Highlight); true }
                    b'3' => { st.select_tool(SnipTool::Spotlight); true }
                    b'4' => { st.select_tool(SnipTool::Pen); true }
                    b'5' => { st.select_tool(SnipTool::Arrow); true }
                    b'6' => { st.select_tool(SnipTool::Rect); true }
                    b'7' => { st.select_tool(SnipTool::Ellipse); true }
                    b'8' => { st.select_tool(SnipTool::StepBadge); true }
                    b'9' => { st.select_tool(SnipTool::Mosaic); true }
                    b'0' => { st.select_tool(SnipTool::Ruler); true }
                    b'T' => { st.select_tool(SnipTool::Text); true }
                    b'E' => { st.select_tool(SnipTool::Eraser); true }
                    b'B' => { st.backdrop = st.backdrop.next(); true }
                    _ => false,
                };
                if handled {
                    let _ = InvalidateRect(hwnd, None, BOOL(0));
                    let _ = UpdateWindow(hwnd);
                }
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            if st.crop.is_some() {
                let delta = ((wparam.0 >> 16) & 0xFFFF) as u16 as i16;
                st.step_stroke_wheel(if delta > 0 { 1 } else { -1 });
                let _ = InvalidateRect(hwnd, None, BOOL(0));
                let _ = UpdateWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !hdc.is_invalid() {
                st.paint_frame(hdc);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Opens the native fullscreen Snipping, Optical Highlighting, Studio Backdrop & Smart OCR overlay.
pub fn run_snip_studio_overlay(lang: AppLanguage, default_ocr: bool) -> SnipOutcome {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        for _ in 0..40 {
            if (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) == 0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
        }

        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);

        let screen_dc = GetDC(HWND::default());
        if screen_dc.is_invalid() {
            CoUninitialize();
            return SnipOutcome::Error("Không lấy được DC màn hình".into());
        }

        let make_dib = |dc: HDC| -> Option<(HBITMAP, *mut u8)> {
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: vw,
                    biHeight: -vh,
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };
            let mut ptr: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut ptr, HANDLE::default(), 0).ok()?;
            Some((bmp, ptr as *mut u8))
        };

        let src_dc = CreateCompatibleDC(screen_dc);
        let dim_dc = CreateCompatibleDC(screen_dc);
        let buf_dc = CreateCompatibleDC(screen_dc);
        let Some((src_bmp, src_bits)) = make_dib(src_dc) else {
            ReleaseDC(HWND::default(), screen_dc);
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dim_dc);
            let _ = DeleteDC(buf_dc);
            CoUninitialize();
            return SnipOutcome::Error("Không tạo được ảnh chụp nền".into());
        };
        let Some((dim_bmp, dim_bits)) = make_dib(dim_dc) else {
            ReleaseDC(HWND::default(), screen_dc);
            let _ = DeleteObject(src_bmp);
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dim_dc);
            let _ = DeleteDC(buf_dc);
            CoUninitialize();
            return SnipOutcome::Error("Không tạo được lớp phủ".into());
        };
        let Some((buf_bmp, buf_bits)) = make_dib(buf_dc) else {
            ReleaseDC(HWND::default(), screen_dc);
            let _ = DeleteObject(src_bmp);
            let _ = DeleteObject(dim_bmp);
            let _ = DeleteDC(src_dc);
            let _ = DeleteDC(dim_dc);
            let _ = DeleteDC(buf_dc);
            CoUninitialize();
            return SnipOutcome::Error("Không tạo được bộ đệm vẽ".into());
        };

        let old_src = SelectObject(src_dc, src_bmp);
        let old_dim = SelectObject(dim_dc, dim_bmp);
        let old_buf = SelectObject(buf_dc, buf_bmp);
        let _ = BitBlt(src_dc, 0, 0, vw, vh, screen_dc, vx, vy, SRCCOPY);
        let _ = GdiFlush();
        ReleaseDC(HWND::default(), screen_dc);

        // Pre-bake 48% dimmed backdrop once for instant 120fps repaints
        let n_bytes = (vw as usize) * (vh as usize) * 4;
        let src_sl = std::slice::from_raw_parts(src_bits, n_bytes);
        let dim_sl = std::slice::from_raw_parts_mut(dim_bits, n_bytes);
        for (d, s) in dim_sl.chunks_exact_mut(4).zip(src_sl.chunks_exact(4)) {
            d[0] = ((s[0] as u16 * 128 + 18 * 128) >> 8) as u8;
            d[1] = ((s[1] as u16 * 128 + 10 * 128) >> 8) as u8;
            d[2] = ((s[2] as u16 * 128 + 7 * 128) >> 8) as u8;
            d[3] = 255;
        }

        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("MeNotchSnipStudioV1");
        snip_class_registered().get_or_init(|| {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(snip_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let font_bold = CreateFontW(
            -13, 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32, DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32, w!("Segoe UI"),
        );
        let font_sm = CreateFontW(
            -12, 0, 0, 0, FW_MEDIUM.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32, DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32, w!("Segoe UI"),
        );
        let font_xs = CreateFontW(
            -11, 0, 0, 0, FW_MEDIUM.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32, DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32, w!("Segoe UI"),
        );
        let font_annot = CreateFontW(
            -18, 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32, DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32, w!("Segoe UI"),
        );
        let font_badge = CreateFontW(
            -15, 0, 0, 0, FW_BOLD.0 as i32, 0, 0, 0,
            DEFAULT_CHARSET.0 as u32, OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32, DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32, w!("Segoe UI"),
        );

        let mut cur_pt = POINT { x: vx + vw / 2, y: vy + vh / 2 };
        let _ = GetCursorPos(&mut cur_pt);
        let init_mx = (cur_pt.x - vx).clamp(0, vw - 1);
        let init_my = (cur_pt.y - vy).clamp(0, vh - 1);

        let mut session = Box::new(SnipSession {
            lang,
            default_ocr,
            vw,
            vh,
            src_dc,
            src_bmp,
            src_bits,
            dim_dc,
            dim_bmp,
            buf_dc,
            buf_bmp,
            buf_bits,
            font_bold,
            font_sm,
            font_xs,
            font_annot,
            font_badge,
            crop: None,
            tool: SnipTool::Select,
            color_idx: 0, // Neon Yellow ready for immediate highlighting!
            stroke_w: 4,
            backdrop: BackdropStyle::None,
            censor_kind: CensorKind::Mosaic,
            crop_ratio: CropRatio::Free,
            text_pill_bg: true,
            drag: DragMode::None,
            annotations: Vec::new(),
            redo_stack: Vec::new(),
            in_progress: None,
            editing_text: None,
            tb_hits: Vec::new(),
            hovered_tb: None,
            mx: init_mx,
            my: init_my,
            outcome: SnipOutcome::Cancelled,
        });

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name,
            w!("MeNotch Snip Studio"),
            WS_POPUP,
            vx,
            vy,
            vw,
            vh,
            None,
            None,
            hinst,
            None,
        );

        let outcome = if let Ok(hwnd) = hwnd {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&mut *session as *mut SnipSession) as isize);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
            let _ = UpdateWindow(hwnd);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
            std::mem::replace(&mut session.outcome, SnipOutcome::Cancelled)
        } else {
            SnipOutcome::Error("Không mở được cửa sổ Snip Studio".into())
        };

        SelectObject(src_dc, old_src);
        SelectObject(dim_dc, old_dim);
        SelectObject(buf_dc, old_buf);
        let _ = DeleteObject(session.src_bmp);
        let _ = DeleteObject(session.dim_bmp);
        let _ = DeleteObject(session.buf_bmp);
        let _ = DeleteDC(session.src_dc);
        let _ = DeleteDC(session.dim_dc);
        let _ = DeleteDC(session.buf_dc);
        let _ = DeleteObject(session.font_bold);
        let _ = DeleteObject(session.font_sm);
        let _ = DeleteObject(session.font_xs);
        let _ = DeleteObject(session.font_annot);
        let _ = DeleteObject(session.font_badge);
        CoUninitialize();
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mosaic_optical_highlighter_spotlight_and_backdrop_behave_accurately() {
        // 1. Mosaic averages pixels strictly inside target rect
        let mut buf = vec![0u8; 32 * 32 * 4];
        for y in 0..32 {
            for x in 0..32 {
                let i = (y * 32 + x) * 4;
                buf[i] = 250; // light paper background
                buf[i + 1] = 250;
                buf[i + 2] = 250;
                buf[i + 3] = 255;
            }
        }
        // Dark black text pixel inside highlighter path
        let txt_i = (16 * 32 + 16) * 4;
        buf[txt_i] = 10;
        buf[txt_i + 1] = 10;
        buf[txt_i + 2] = 10;

        // 2. Optical highlighter tints white paper vibrant yellow while keeping black text dark & crisp!
        apply_highlight_stroke_bgra(&mut buf, 32, 32, &[(8, 16), (24, 16)], (250, 204, 21), 5, 0, 0);
        let paper_i = (16 * 32 + 12) * 4;
        assert!(buf[paper_i + 2] > 210 && buf[paper_i + 1] > 180 && buf[paper_i] < 120); // yellow tint on paper
        assert!(buf[txt_i + 2] < 120); // dark text stays legible, not washed out

        // 3. Spotlight dims outside pixels while leaving spotlight interior 100% untouched
        let before_inside = [buf[paper_i], buf[paper_i + 1], buf[paper_i + 2]];
        let outside_i = (2 * 32 + 2) * 4;
        apply_spotlights_bgra(
            &mut buf,
            32,
            32,
            RECT { left: 0, top: 0, right: 32, bottom: 32 },
            &[RECT { left: 10, top: 10, right: 22, bottom: 22 }],
        );
        assert_eq!([buf[paper_i], buf[paper_i + 1], buf[paper_i + 2]], before_inside);
        assert!(buf[outside_i + 2] < 140); // dimmed outside

        // 4. Mosaic pixelates target area cleanly
        apply_mosaic_bgra(&mut buf, 32, 32, RECT { left: 0, top: 0, right: 8, bottom: 8 }, 8);
        assert_eq!(&buf[0..4], &buf[(7 * 32 + 7) * 4..(7 * 32 + 7) * 4 + 4]);

        // 5. CleanShot Studio Backdrop wraps with padding, rounded corners & opaque alpha
        let (ow, oh, framed) = wrap_with_backdrop_bgra(32, 32, &buf, BackdropStyle::Aurora);
        assert!(ow > 32 && oh > 32);
        assert_eq!(framed.len(), (ow * oh * 4) as usize);
        assert_eq!(framed[3], 255);

        // 6. Smooth frosted Blur softens high-contrast edges cleanly
        let mut edge = vec![0u8; 20 * 20 * 4];
        for y in 0..20 {
            for x in 0..20 {
                let i = (y * 20 + x) * 4;
                let v = if x < 10 { 0u8 } else { 255u8 };
                edge[i] = v; edge[i + 1] = v; edge[i + 2] = v; edge[i + 3] = 255;
            }
        }
        apply_blur_bgra(&mut edge, 20, 20, RECT { left: 4, top: 4, right: 16, bottom: 16 }, 3);
        let mid_l = (10 * 20 + 9) * 4;
        assert!(edge[mid_l] > 20 && edge[mid_l] < 230);

        // 7. Crop ratio presets enforce exact geometry bounds
        let sq = CropRatio::Square.apply_to_rect(RECT { left: 10, top: 10, right: 210, bottom: 110 }, 400, 300);
        assert_eq!(sq.right - sq.left, sq.bottom - sq.top);

        // 8. Eraser hit-testing accurately matches strokes, badges & mosaic blocks while ignoring far points
        let pen = Annotation::Pen { pts: vec![(10, 10), (50, 10)], rgb: (255, 0, 0), width: 4 };
        assert!(SnipSession::hit_test_annotation(&pen, 30, 12, 12.0));
        assert!(!SnipSession::hit_test_annotation(&pen, 30, 60, 12.0));
        let badge = Annotation::StepBadge { x: 100, y: 100, num: 1, rgb: (56, 189, 248), radius: 14 };
        assert!(SnipSession::hit_test_annotation(&badge, 110, 100, 12.0));
        assert!(!SnipSession::hit_test_annotation(&badge, 160, 100, 12.0));
    }
}
