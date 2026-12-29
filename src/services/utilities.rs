use crate::services::capture::capture_screen_bgra;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::{w, HSTRING, Interface, PCWSTR};
use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::Buffer;
use windows::Win32::Foundation::{BOOL, COLORREF, HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, CreateDIBSection,
    CreateEllipticRgn, CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject,
    DrawTextW, Ellipse, EndPaint, FillRect, GetDC, GetPixel, GetStockObject, InvalidateRect,
    LineTo, MoveToEx, Polygon, ReleaseDC, RoundRect, SelectClipRgn, SelectObject, SetBkMode,
    SetDCBrushColor, SetTextColor, UpdateWindow, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    CLIP_DEFAULT_PRECIS, DC_BRUSH, DEFAULT_CHARSET, DEFAULT_PITCH, DEFAULT_QUALITY,
    DIB_RGB_COLORS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, FW_BOLD, FW_MEDIUM,
    HBITMAP, HBRUSH, HDC, HFONT, HRGN, NULL_BRUSH, NULL_PEN, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
    PS_SOLID, SRCCOPY, TRANSPARENT,
};
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders,
    WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_LOCATION,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, ReleaseCapture, SetCapture, VK_DOWN, VK_ESCAPE, VK_LBUTTON, VK_LEFT,
    VK_RETURN, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, PostQuitMessage, RegisterClassW, SetCursor, SetCursorPos,
    SetForegroundWindow, SetWindowLongPtrW, ShowWindow, TranslateMessage, GWLP_USERDATA, HCURSOR,
    HTCLIENT, MSG, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    SW_SHOW, WM_CAPTURECHANGED, WM_ERASEBKGND, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP,
    WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_PAINT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR, WNDCLASSW,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PickedColor {
    pub hex: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl PickedColor {
    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            hex: format!("#{r:02X}{g:02X}{b:02X}"),
            r,
            g,
            b,
        }
    }
}

#[inline]
const fn gdi_rgb(r: u8, g: u8, b: u8) -> COLORREF {
    COLORREF((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

/// Reads exact pixel color right under the screen cursor
#[allow(dead_code)]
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
        Some(PickedColor::from_rgb(r, g, b))
    }
}

// ============================================================================
// INTERACTIVE FULLSCREEN EYEDROPPER LOUPE (Pipette Cursor + Magnifier + Click-to-Save)
// ============================================================================

struct EyedropperSession {
    lang: crate::config::AppLanguage,
    vx: i32,
    vy: i32,
    vw: i32,
    vh: i32,
    src_dc: HDC,
    src_bmp: HBITMAP,
    pixels: *const u8,
    mx: i32,
    my: i32,
    zoom_px: i32,
    font_bold: HFONT,
    font_small: HFONT,
    prev_bounds: Option<RECT>,
    pending_pick: Option<PickedColor>,
    result: Option<PickedColor>,
}

impl EyedropperSession {
    #[inline]
    fn sample_local(&self, x: i32, y: i32) -> (u8, u8, u8) {
        if self.pixels.is_null() || self.vw <= 0 || self.vh <= 0 {
            return (0, 0, 0);
        }
        let cx = x.clamp(0, self.vw - 1) as usize;
        let cy = y.clamp(0, self.vh - 1) as usize;
        let idx = (cy * (self.vw as usize) + cx) * 4;
        unsafe {
            let b = *self.pixels.add(idx);
            let g = *self.pixels.add(idx + 1);
            let r = *self.pixels.add(idx + 2);
            (r, g, b)
        }
    }

    /// Computes center of circular loupe & badge, flipping smartly near screen edges.
    fn loupe_center(&self) -> (i32, i32) {
        let mut cx = self.mx + 82;
        let mut cy = self.my + 82;
        if cx + 96 > self.vw {
            cx = self.mx - 82;
        }
        if cy + 122 > self.vh {
            cy = self.my - 98;
        }
        cx = cx.clamp(92, (self.vw - 92).max(92));
        cy = cy.clamp(68, (self.vh - 122).max(68));
        (cx, cy)
    }

    /// Tight bounding rect covering cursor crosshair, pipette icon, circular loupe & readout pill.
    fn overlay_bounds(&self) -> RECT {
        let (cx, cy) = self.loupe_center();
        let left = (self.mx - 22).min(cx - 94).max(0);
        let top = (self.my - 36).min(cy - 68).max(0);
        let right = (self.mx + 34).max(cx + 94).min(self.vw);
        let bottom = (self.my + 22).max(cy + 120).min(self.vh);
        RECT { left, top, right, bottom }
    }

    unsafe fn paint_overlay_on_dc(&self, dc: HDC, ox: i32, oy: i32) {
        let (sr, sg, sb) = self.sample_local(self.mx, self.my);
        let sampled_col = gdi_rgb(sr, sg, sb);
        let (cx, cy) = self.loupe_center();
        let lx = cx - ox;
        let ly = cy - oy;
        let pmx = self.mx - ox;
        let pmy = self.my - oy;

        // 1. CIRCULAR PIXEL MAGNIFIER LOUPE (radius 56px, 6px live-color ring)
        let inner_r = 49;
        let outer_r = 56;
        let zoom = self.zoom_px.clamp(6, 16);
        let half_cells = (inner_r / zoom) + 1;

        let clip_rgn = CreateEllipticRgn(lx - inner_r, ly - inner_r, lx + inner_r + 1, ly + inner_r + 1);
        SelectClipRgn(dc, clip_rgn);

        let dark_bg = CreateSolidBrush(gdi_rgb(12, 16, 26));
        let circle_box = RECT {
            left: lx - inner_r,
            top: ly - inner_r,
            right: lx + inner_r + 1,
            bottom: ly + inner_r + 1,
        };
        FillRect(dc, &circle_box, dark_bg);
        let _ = DeleteObject(dark_bg);

        let half_z = zoom / 2;
        let dc_brush = HBRUSH(GetStockObject(DC_BRUSH).0);
        for dy in -half_cells..=half_cells {
            for dx in -half_cells..=half_cells {
                let px = self.mx + dx;
                let py = self.my + dy;
                let (pr, pg, pb) = self.sample_local(px, py);
                let cell = RECT {
                    left: lx + dx * zoom - half_z,
                    top: ly + dy * zoom - half_z,
                    right: lx + dx * zoom - half_z + zoom,
                    bottom: ly + dy * zoom - half_z + zoom,
                };
                SetDCBrushColor(dc, gdi_rgb(pr, pg, pb));
                FillRect(dc, &cell, dc_brush);
            }
        }

        // Subtle pixel gridlines inside loupe
        if zoom >= 8 {
            let grid_pen = CreatePen(PS_SOLID, 1, gdi_rgb(56, 64, 82));
            let old_p = SelectObject(dc, grid_pen);
            for d in -half_cells..=half_cells {
                let gx = lx + d * zoom - half_z;
                let _ = MoveToEx(dc, gx, ly - inner_r, None);
                let _ = LineTo(dc, gx, ly + inner_r);
                let gy = ly + d * zoom - half_z;
                let _ = MoveToEx(dc, lx - inner_r, gy, None);
                let _ = LineTo(dc, lx + inner_r, gy);
            }
            SelectObject(dc, old_p);
            let _ = DeleteObject(grid_pen);
        }

        // Sharp dual-contrast center target pixel frame
        let t_left = lx - half_z;
        let t_top = ly - half_z;
        let t_right = t_left + zoom + 1;
        let t_bot = t_top + zoom + 1;
        let old_br = SelectObject(dc, GetStockObject(NULL_BRUSH));
        let black_pen = CreatePen(PS_SOLID, 1, gdi_rgb(8, 10, 16));
        let white_pen = CreatePen(PS_SOLID, 1, gdi_rgb(255, 255, 255));
        let old_p = SelectObject(dc, black_pen);
        let _ = RoundRect(dc, t_left - 1, t_top - 1, t_right + 1, t_bot + 1, 0, 0);
        SelectObject(dc, white_pen);
        let _ = RoundRect(dc, t_left, t_top, t_right, t_bot, 0, 0);
        SelectObject(dc, old_p);
        SelectObject(dc, old_br);
        let _ = DeleteObject(black_pen);
        let _ = DeleteObject(white_pen);

        SelectClipRgn(dc, HRGN::default());
        let _ = DeleteObject(clip_rgn);

        // Loupe outer chromatic ring + high-contrast optical bezel
        let old_br = SelectObject(dc, GetStockObject(NULL_BRUSH));
        let ring_col = if self.pending_pick.is_some() {
            gdi_rgb(52, 211, 153)
        } else {
            sampled_col
        };
        let ring_pen = CreatePen(PS_SOLID, 7, ring_col);
        let old_p = SelectObject(dc, ring_pen);
        let mid_r = (inner_r + outer_r) / 2;
        let _ = Ellipse(dc, lx - mid_r, ly - mid_r, lx + mid_r + 1, ly + mid_r + 1);
        let _ = DeleteObject(ring_pen);

        let dark_rim = CreatePen(PS_SOLID, 2, gdi_rgb(10, 14, 24));
        SelectObject(dc, dark_rim);
        let _ = Ellipse(dc, lx - outer_r - 2, ly - outer_r - 2, lx + outer_r + 3, ly + outer_r + 3);
        let _ = Ellipse(dc, lx - inner_r, ly - inner_r, lx + inner_r + 1, ly + inner_r + 1);
        let _ = DeleteObject(dark_rim);

        let white_rim = CreatePen(PS_SOLID, 2, gdi_rgb(248, 250, 252));
        SelectObject(dc, white_rim);
        let _ = Ellipse(dc, lx - outer_r, ly - outer_r, lx + outer_r + 1, ly + outer_r + 1);
        SelectObject(dc, old_p);
        SelectObject(dc, old_br);
        let _ = DeleteObject(white_rim);

        // 2. FLOATING DARK GLASS READOUT PILL BELOW LOUPE
        let pill_w = 176;
        let pill_h = 46;
        let px1 = lx - pill_w / 2;
        let py1 = ly + outer_r + 8;
        let px2 = px1 + pill_w;
        let py2 = py1 + pill_h;

        let pill_bg = CreateSolidBrush(gdi_rgb(13, 17, 28));
        let border_col = if self.pending_pick.is_some() {
            gdi_rgb(52, 211, 153)
        } else {
            let luma = (sr as u32 * 30 + sg as u32 * 59 + sb as u32 * 11) / 100;
            if luma < 72 { gdi_rgb(92, 104, 134) } else { sampled_col }
        };
        let pill_pen = CreatePen(PS_SOLID, 1, border_col);
        let old_b = SelectObject(dc, pill_bg);
        let old_p = SelectObject(dc, pill_pen);
        let _ = RoundRect(dc, px1, py1, px2, py2, 14, 14);
        SelectObject(dc, old_b);
        SelectObject(dc, old_p);
        let _ = DeleteObject(pill_bg);
        let _ = DeleteObject(pill_pen);

        // Live color swatch box inside pill
        let sw_br = CreateSolidBrush(sampled_col);
        let sw_pen = CreatePen(PS_SOLID, 1, gdi_rgb(230, 236, 248));
        let old_b = SelectObject(dc, sw_br);
        let old_p = SelectObject(dc, sw_pen);
        let _ = RoundRect(dc, px1 + 10, py1 + 11, px1 + 34, py1 + 35, 7, 7);
        SelectObject(dc, old_b);
        SelectObject(dc, old_p);
        let _ = DeleteObject(sw_br);
        let _ = DeleteObject(sw_pen);

        // Text lines inside pill
        SetBkMode(dc, TRANSPARENT);
        let old_f = SelectObject(dc, self.font_bold);
        let top_txt = if let Some(ref c) = self.pending_pick {
            SetTextColor(dc, gdi_rgb(52, 211, 153));
            crate::i18n::translate(self.lang, &format!("✓ Đã lưu {}", c.hex)).into_owned()
        } else {
            SetTextColor(dc, gdi_rgb(248, 250, 252));
            format!("#{sr:02X}{sg:02X}{sb:02X} · {sr},{sg},{sb}")
        };
        let mut top_w: Vec<u16> = top_txt.encode_utf16().collect();
        let mut tr = RECT {
            left: px1 + 41,
            top: py1 + 6,
            right: px2 - 8,
            bottom: py1 + 25,
        };
        DrawTextW(dc, &mut top_w, &mut tr, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);

        SelectObject(dc, self.font_small);
        SetTextColor(dc, gdi_rgb(154, 168, 194));
        let sub_raw = if self.pending_pick.is_some() {
            "Đã sao chép mã HEX vào bộ nhớ"
        } else {
            "Click: Lưu màu · Esc: Hủy"
        };
        let sub_txt = crate::i18n::translate(self.lang, sub_raw);
        let mut sub_w: Vec<u16> = sub_txt.encode_utf16().collect();
        let mut sr_rect = RECT {
            left: px1 + 41,
            top: py1 + 25,
            right: px2 - 8,
            bottom: py2 - 4,
        };
        DrawTextW(dc, &mut sub_w, &mut sr_rect, DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old_f);

        // 3. CUSTOM PRECISION CROSSHAIR + LIVE-FILLED PIPETTE CURSOR AT (pmx, pmy)
        let dark_xh = CreatePen(PS_SOLID, 3, gdi_rgb(10, 13, 20));
        let white_xh = CreatePen(PS_SOLID, 1, gdi_rgb(255, 255, 255));
        let old_p = SelectObject(dc, dark_xh);
        for (x1, y1, x2, y2) in [
            (pmx - 11, pmy, pmx - 3, pmy),
            (pmx + 4, pmy, pmx + 12, pmy),
            (pmx, pmy - 11, pmx, pmy - 3),
            (pmx, pmy + 4, pmx, pmy + 12),
        ] {
            let _ = MoveToEx(dc, x1, y1, None);
            let _ = LineTo(dc, x2, y2);
        }
        SelectObject(dc, white_xh);
        for (x1, y1, x2, y2) in [
            (pmx - 11, pmy, pmx - 3, pmy),
            (pmx + 4, pmy, pmx + 12, pmy),
            (pmx, pmy - 11, pmx, pmy - 3),
            (pmx, pmy + 4, pmx, pmy + 12),
        ] {
            let _ = MoveToEx(dc, x1, y1, None);
            let _ = LineTo(dc, x2, y2);
        }
        SelectObject(dc, old_p);
        let _ = DeleteObject(dark_xh);
        let _ = DeleteObject(white_xh);

        // Sleek vector pipette (eyedropper) angled 45° top-right of the crosshair tip!
        let barrel = [
            POINT { x: pmx + 2, y: pmy - 2 },
            POINT { x: pmx + 5, y: pmy - 9 },
            POINT { x: pmx + 15, y: pmy - 19 },
            POINT { x: pmx + 19, y: pmy - 15 },
            POINT { x: pmx + 9, y: pmy - 5 },
        ];
        let liquid = [
            POINT { x: pmx + 3, y: pmy - 3 },
            POINT { x: pmx + 6, y: pmy - 9 },
            POINT { x: pmx + 12, y: pmy - 15 },
            POINT { x: pmx + 15, y: pmy - 12 },
            POINT { x: pmx + 9, y: pmy - 6 },
        ];
        let bulb = [
            POINT { x: pmx + 14, y: pmy - 20 },
            POINT { x: pmx + 21, y: pmy - 27 },
            POINT { x: pmx + 26, y: pmy - 26 },
            POINT { x: pmx + 27, y: pmy - 21 },
            POINT { x: pmx + 20, y: pmy - 14 },
        ];

        let glass_br = CreateSolidBrush(gdi_rgb(245, 248, 255));
        let outline_pen = CreatePen(PS_SOLID, 2, gdi_rgb(12, 16, 26));
        let old_b = SelectObject(dc, glass_br);
        let old_p = SelectObject(dc, outline_pen);
        let _ = Polygon(dc, &barrel);
        let _ = DeleteObject(glass_br);

        let liq_br = CreateSolidBrush(sampled_col);
        SelectObject(dc, liq_br);
        SelectObject(dc, GetStockObject(NULL_PEN));
        let _ = Polygon(dc, &liquid);
        let _ = DeleteObject(liq_br);

        // Re-stroke pipette barrel crisply
        SelectObject(dc, GetStockObject(NULL_BRUSH));
        SelectObject(dc, outline_pen);
        let _ = Polygon(dc, &barrel);

        // Dark rubber bulb + collar with bright rim
        let bulb_br = CreateSolidBrush(gdi_rgb(24, 30, 46));
        let bulb_rim = CreatePen(PS_SOLID, 1, gdi_rgb(245, 248, 255));
        SelectObject(dc, bulb_br);
        SelectObject(dc, bulb_rim);
        let _ = Polygon(dc, &bulb);

        // Collar crossbar between glass tube and bulb
        let collar_pen = CreatePen(PS_SOLID, 2, gdi_rgb(248, 250, 252));
        SelectObject(dc, collar_pen);
        let _ = MoveToEx(dc, pmx + 12, pmy - 21, None);
        let _ = LineTo(dc, pmx + 21, pmy - 12);

        SelectObject(dc, old_b);
        SelectObject(dc, old_p);
        let _ = DeleteObject(outline_pen);
        let _ = DeleteObject(bulb_br);
        let _ = DeleteObject(bulb_rim);
        let _ = DeleteObject(collar_pen);
    }
}

fn eyedropper_class_registered() -> &'static OnceLock<()> {
    static LOCK: OnceLock<()> = OnceLock::new();
    &LOCK
}

unsafe extern "system" fn eyedropper_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut EyedropperSession;
    if ptr.is_null() {
        return DefWindowProcW(hwnd, msg, wparam, lparam);
    }
    let st = &mut *ptr;

    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_SETCURSOR => {
            if (lparam.0 & 0xFFFF) as u32 == HTCLIENT {
                // Hide standard OS pointer so our custom pipette + crosshair loupe IS the cursor!
                SetCursor(HCURSOR::default());
                return LRESULT(1);
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            if x != st.mx || y != st.my {
                let old_r = st.prev_bounds.unwrap_or_else(|| st.overlay_bounds());
                st.mx = x.clamp(0, (st.vw - 1).max(0));
                st.my = y.clamp(0, (st.vh - 1).max(0));
                let new_r = st.overlay_bounds();
                let _ = InvalidateRect(hwnd, Some(&old_r), BOOL(0));
                let _ = InvalidateRect(hwnd, Some(&new_r), BOOL(0));
                let _ = UpdateWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) as u16) as i16;
            let old_r = st.prev_bounds.unwrap_or_else(|| st.overlay_bounds());
            st.zoom_px = (st.zoom_px + if delta > 0 { 2 } else { -2 }).clamp(6, 16);
            let new_r = st.overlay_bounds();
            let _ = InvalidateRect(hwnd, Some(&old_r), BOOL(0));
            let _ = InvalidateRect(hwnd, Some(&new_r), BOOL(0));
            let _ = UpdateWindow(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            st.mx = x.clamp(0, (st.vw - 1).max(0));
            st.my = y.clamp(0, (st.vh - 1).max(0));
            let (r, g, b) = st.sample_local(st.mx, st.my);
            st.pending_pick = Some(PickedColor::from_rgb(r, g, b));
            let nr = st.overlay_bounds();
            let _ = InvalidateRect(hwnd, Some(&nr), BOOL(0));
            let _ = UpdateWindow(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            if let Some(c) = st.pending_pick.take() {
                st.result = Some(c);
                let _ = ReleaseCapture();
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        WM_RBUTTONDOWN => LRESULT(0),
        WM_RBUTTONUP => {
            st.result = None;
            let _ = ReleaseCapture();
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_KEYDOWN => {
            let vk = wparam.0 as u16;
            if vk == VK_ESCAPE.0 {
                st.result = None;
                let _ = ReleaseCapture();
                PostQuitMessage(0);
                return LRESULT(0);
            }
            if vk == VK_RETURN.0 {
                let (r, g, b) = st.sample_local(st.mx, st.my);
                st.result = Some(PickedColor::from_rgb(r, g, b));
                let _ = ReleaseCapture();
                PostQuitMessage(0);
                return LRESULT(0);
            }
            let (dx, dy) = if vk == VK_LEFT.0 {
                (-1, 0)
            } else if vk == VK_RIGHT.0 {
                (1, 0)
            } else if vk == VK_UP.0 {
                (0, -1)
            } else if vk == VK_DOWN.0 {
                (0, 1)
            } else {
                (0, 0)
            };
            if dx != 0 || dy != 0 {
                let old_r = st.prev_bounds.unwrap_or_else(|| st.overlay_bounds());
                st.mx = (st.mx + dx).clamp(0, (st.vw - 1).max(0));
                st.my = (st.my + dy).clamp(0, (st.vh - 1).max(0));
                let _ = SetCursorPos(st.vx + st.mx, st.vy + st.my);
                let new_r = st.overlay_bounds();
                let _ = InvalidateRect(hwnd, Some(&old_r), BOOL(0));
                let _ = InvalidateRect(hwnd, Some(&new_r), BOOL(0));
                let _ = UpdateWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_CAPTURECHANGED => {
            if st.pending_pick.is_some() {
                st.result = st.pending_pick.take();
            }
            PostQuitMessage(0);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);
            if !hdc.is_invalid() {
                let pr = ps.rcPaint;
                let pw = (pr.right - pr.left).max(0);
                let ph = (pr.bottom - pr.top).max(0);
                let ov = st.overlay_bounds();

                if pw > 380 || ph > 380 {
                    // Initial full-screen paint: blit frozen desktop first, then double-buffer only overlay patch
                    let _ = BitBlt(hdc, pr.left, pr.top, pw, ph, st.src_dc, pr.left, pr.top, SRCCOPY);
                    let ow = (ov.right - ov.left).max(1);
                    let oh = (ov.bottom - ov.top).max(1);
                    let patch_dc = CreateCompatibleDC(hdc);
                    let patch_bmp = CreateCompatibleBitmap(hdc, ow, oh);
                    let old_bmp = SelectObject(patch_dc, patch_bmp);
                    let _ = BitBlt(patch_dc, 0, 0, ow, oh, st.src_dc, ov.left, ov.top, SRCCOPY);
                    st.paint_overlay_on_dc(patch_dc, ov.left, ov.top);
                    let _ = BitBlt(hdc, ov.left, ov.top, ow, oh, patch_dc, 0, 0, SRCCOPY);
                    SelectObject(patch_dc, old_bmp);
                    let _ = DeleteObject(patch_bmp);
                    let _ = DeleteDC(patch_dc);
                } else if pw > 0 && ph > 0 {
                    // Ultra-fast flicker-free dirty patch double-buffer (~220 KB transient)
                    let patch_dc = CreateCompatibleDC(hdc);
                    let patch_bmp = CreateCompatibleBitmap(hdc, pw, ph);
                    let old_bmp = SelectObject(patch_dc, patch_bmp);
                    let _ = BitBlt(patch_dc, 0, 0, pw, ph, st.src_dc, pr.left, pr.top, SRCCOPY);
                    let intersects = !(pr.right <= ov.left || pr.left >= ov.right || pr.bottom <= ov.top || pr.top >= ov.bottom);
                    if intersects {
                        st.paint_overlay_on_dc(patch_dc, pr.left, pr.top);
                    }
                    let _ = BitBlt(hdc, pr.left, pr.top, pw, ph, patch_dc, 0, 0, SRCCOPY);
                    SelectObject(patch_dc, old_bmp);
                    let _ = DeleteObject(patch_bmp);
                    let _ = DeleteDC(patch_dc);
                }
                st.prev_bounds = Some(ov);
            }
            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

/// Opens a fullscreen native Windows color-picker loupe with custom pipette cursor & pixel magnifier.
/// Left-click saves and returns `Some(PickedColor)`; Right-click or Esc cancels and returns `None`.
pub fn run_eyedropper_overlay(lang: crate::config::AppLanguage) -> Option<PickedColor> {
    unsafe {
        // Wait briefly for the initial trigger click to release so it never leaks into the overlay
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
            return None;
        }
        let src_dc = CreateCompatibleDC(screen_dc);
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: vw,
                biHeight: -vh, // top-down BGRA
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits_ptr: *mut c_void = std::ptr::null_mut();
        let src_bmp = match CreateDIBSection(src_dc, &bmi, DIB_RGB_COLORS, &mut bits_ptr, HANDLE::default(), 0) {
            Ok(b) => b,
            Err(_) => {
                let _ = DeleteDC(src_dc);
                ReleaseDC(HWND::default(), screen_dc);
                return None;
            }
        };
        let old_src_bmp = SelectObject(src_dc, src_bmp);
        let _ = BitBlt(src_dc, 0, 0, vw, vh, screen_dc, vx, vy, SRCCOPY);
        ReleaseDC(HWND::default(), screen_dc);

        let hinst = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("MeNotchEyedropperLoupeV1");
        eyedropper_class_registered().get_or_init(|| {
            let wc = WNDCLASSW {
                lpfnWndProc: Some(eyedropper_wnd_proc),
                hInstance: hinst.into(),
                lpszClassName: class_name,
                ..Default::default()
            };
            let _ = RegisterClassW(&wc);
        });

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let mx = (pt.x - vx).clamp(0, vw - 1);
        let my = (pt.y - vy).clamp(0, vh - 1);

        let font_bold = CreateFontW(
            -13,
            0,
            0,
            0,
            FW_BOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Segoe UI"),
        );
        let font_small = CreateFontW(
            -11,
            0,
            0,
            0,
            FW_MEDIUM.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET.0 as u32,
            OUT_DEFAULT_PRECIS.0 as u32,
            CLIP_DEFAULT_PRECIS.0 as u32,
            DEFAULT_QUALITY.0 as u32,
            DEFAULT_PITCH.0 as u32,
            w!("Segoe UI"),
        );

        let mut session = Box::new(EyedropperSession {
            lang,
            vx,
            vy,
            vw,
            vh,
            src_dc,
            src_bmp,
            pixels: bits_ptr as *const u8,
            mx,
            my,
            zoom_px: 10,
            font_bold,
            font_small,
            prev_bounds: None,
            pending_pick: None,
            result: None,
        });

        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class_name,
            w!("MeNotch Eyedropper"),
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

        let picked = if let Ok(hwnd) = hwnd {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&mut *session as *mut EyedropperSession) as isize);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
            SetCapture(hwnd);
            SetCursor(HCURSOR::default());
            let _ = UpdateWindow(hwnd);

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            let _ = DestroyWindow(hwnd);
            session.result.take()
        } else {
            None
        };

        SelectObject(src_dc, old_src_bmp);
        let _ = DeleteObject(session.src_bmp);
        let _ = DeleteDC(session.src_dc);
        let _ = DeleteObject(session.font_bold);
        let _ = DeleteObject(session.font_small);
        picked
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picked_color_formats_uppercase_hex_cleanly() {
        let c = PickedColor::from_rgb(56, 189, 248);
        assert_eq!(c.hex, "#38BDF8");
        assert_eq!((c.r, c.g, c.b), (56, 189, 248));
        assert_eq!(PickedColor::from_rgb(0, 7, 15).hex, "#00070F");
    }
}
