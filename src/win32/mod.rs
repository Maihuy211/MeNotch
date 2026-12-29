use crate::config::NotchAnchor;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::{
    CombineRgn, CreatePolygonRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, GetDC,
    GetMonitorInfoW, MonitorFromWindow, ReleaseDC, SetWindowRgn, HRGN, MONITORINFO,
    MONITOR_DEFAULTTOPRIMARY, RGN_AND, RGN_OR, WINDING,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::UI::ColorSystem::SetDeviceGammaRamp;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows::Win32::UI::Shell::{
    SHQueryUserNotificationState, ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE,
    NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW, QUNS_BUSY, QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, EnumWindows, GetClassNameW, GetCursorPos,
    GetForegroundWindow, GetSystemMetrics, GetWindowLongW, GetWindowRect, GetWindowThreadProcessId,
    IsIconic, IsWindowVisible, IsZoomed, LoadIconW, LoadImageW, SendMessageW, SetForegroundWindow,
    SetWindowDisplayAffinity, SetWindowLongW, SetWindowPos, ShowWindow, TrackPopupMenu,
    GWL_EXSTYLE, HICON, ICON_BIG, ICON_SMALL, IDI_APPLICATION, IMAGE_ICON, LR_DEFAULTSIZE,
    LR_SHARED, MF_SEPARATOR, MF_STRING, SM_CXICON, SM_CXSCREEN, SM_CXSMICON, SM_CYSCREEN,
    SWP_FRAMECHANGED,
    SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SW_RESTORE, SW_SHOWNORMAL, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WM_SETICON, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TRANSPARENT,
};

pub const HK_TOGGLE_NOTCH: i32 = 101;
pub const HK_TOGGLE_MIC: i32 = 102;
pub const HK_TOGGLE_STEALTH: i32 = 103;

pub const MENU_TOGGLE_EXPAND: usize = 2001;
pub const MENU_TOGGLE_PIN: usize = 2002;
pub const MENU_TOGGLE_STYLE: usize = 2003;
pub const MENU_RESET_SIZE: usize = 2004;
pub const MENU_OPEN_SETTINGS: usize = 2005;
pub const MENU_EXIT: usize = 2099;

/// Loads the embedded MeNotch Mẻ icon from EXE resource #1 (with fallback to IDI_APPLICATION).
pub fn load_app_icon(small: bool) -> Option<HICON> {
    unsafe {
        if let Ok(hinst) = GetModuleHandleW(None) {
            let sz = if small {
                GetSystemMetrics(SM_CXSMICON).max(16)
            } else {
                GetSystemMetrics(SM_CXICON).max(32)
            };
            if let Ok(h) = LoadImageW(
                hinst,
                PCWSTR(1 as *const u16),
                IMAGE_ICON,
                sz,
                sz,
                LR_SHARED,
            ) {
                if !h.0.is_null() {
                    return Some(HICON(h.0));
                }
            }
            if let Ok(h) = LoadImageW(
                hinst,
                PCWSTR(1 as *const u16),
                IMAGE_ICON,
                0,
                0,
                LR_DEFAULTSIZE | LR_SHARED,
            ) {
                if !h.0.is_null() {
                    return Some(HICON(h.0));
                }
            }
        }
        LoadIconW(None, IDI_APPLICATION).ok()
    }
}

/// Applies the embedded MeNotch icon to a window's titlebar, taskbar, and Alt+Tab switcher.
pub fn apply_window_app_icon(hwnd: HWND) {
    unsafe {
        if let Some(big) = load_app_icon(false) {
            let _ = SendMessageW(hwnd, WM_SETICON, windows::Win32::Foundation::WPARAM(ICON_BIG as usize), LPARAM(big.0 as isize));
        }
        if let Some(sm) = load_app_icon(true) {
            let _ = SendMessageW(hwnd, WM_SETICON, windows::Win32::Foundation::WPARAM(ICON_SMALL as usize), LPARAM(sm.0 as isize));
        }
    }
}

#[repr(C)]
struct OpenFileNameW {
    l_struct_size: u32,
    hwnd_owner: isize,
    h_instance: isize,
    lpstr_filter: *const u16,
    lpstr_custom_filter: *mut u16,
    n_max_cust_filter: u32,
    n_filter_index: u32,
    lpstr_file: *mut u16,
    n_max_file: u32,
    lpstr_file_title: *mut u16,
    n_max_file_title: u32,
    lpstr_initial_dir: *const u16,
    lpstr_title: *const u16,
    flags: u32,
    n_file_offset: u16,
    n_file_extension: u16,
    lpstr_def_ext: *const u16,
    l_cust_data: isize,
    lpfn_hook: isize,
    lp_template_name: *const u16,
    pv_reserved: *mut core::ffi::c_void,
    dw_reserved: u32,
    flags_ex: u32,
}

#[link(name = "comdlg32")]
extern "system" {
    fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
}

/// Opens the native Windows file picker for custom wallpaper images (0 extra dependencies).
pub fn pick_image_file_dialog(owner: HWND) -> Option<String> {
    pick_file_dialog(
        owner,
        "Ảnh nền (*.png;*.jpg;*.jpeg;*.webp;*.bmp)\0*.png;*.jpg;*.jpeg;*.webp;*.bmp\0Tất cả tệp (*.*)\0*.*\0\0",
        "Chọn ảnh nền cho MeNotch\0",
    )
}

/// Opens the native Windows file picker for custom ambient sound (.mp3, .wav, .m4a, .flac...) files.
pub fn pick_audio_file_dialog(owner: HWND) -> Option<String> {
    pick_file_dialog(
        owner,
        "Âm thanh nền (*.mp3;*.wav;*.m4a;*.flac;*.aac;*.wma)\0*.mp3;*.wav;*.m4a;*.flac;*.aac;*.wma\0Tất cả tệp (*.*)\0*.*\0\0",
        "Chọn âm thanh nền chill của bạn (.mp3 / .wav)\0",
    )
}

/// Opens the native Windows file picker to share any file via LAN QR code.
pub fn pick_any_file_dialog(owner: HWND) -> Option<String> {
    pick_file_dialog(
        owner,
        "Tất cả tệp (*.*)\0*.*\0Ảnh & Video (*.png;*.jpg;*.mp4)\0*.png;*.jpg;*.mp4\0\0",
        "Chọn tệp để phát mã QR gửi sang điện thoại\0",
    )
}

fn pick_file_dialog(owner: HWND, filter_str: &str, title_str: &str) -> Option<String> {
    let filter: Vec<u16> = filter_str.encode_utf16().collect();
    let title: Vec<u16> = title_str.encode_utf16().collect();
    let mut file_buf = vec![0u16; 1024];
    let mut ofn = OpenFileNameW {
        l_struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: owner.0 as isize,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: 0x0000_1808, // OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };
    let ok = unsafe { GetOpenFileNameW(&mut ofn) != 0 };
    if ok {
        let end = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        let s = String::from_utf16_lossy(&file_buf[..end]).trim().to_string();
        if !s.is_empty() {
            return Some(s);
        }
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowInputShape {
    Classic {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        ear: i32,
        bot_r: i32,
    },
    Floating {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        r: i32,
    },
}

/// Positions the Notch overlay canvas horizontally according to `NotchAnchor` (Left / Center / Right).
pub fn position_notch_window(
    hwnd: HWND,
    canvas_w: u32,
    canvas_h: u32,
    scale: f32,
    anchor: NotchAnchor,
) {
    unsafe {
        let screen_w = GetSystemMetrics(SM_CXSCREEN).max(860);
        let phys_w = (canvas_w as f32 * scale).round() as i32;
        let phys_h = (canvas_h as f32 * scale).round() as i32;
        let pos_x = match anchor {
            NotchAnchor::Left => 0,
            NotchAnchor::Center | NotchAnchor::Free => ((screen_w - phys_w) / 2).max(0),
            NotchAnchor::Right => (screen_w - phys_w).max(0),
        };
        let _ = SetWindowPos(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST,
            pos_x,
            0,
            phys_w,
            phys_h,
            SWP_NOACTIVATE,
        );
    }
}

/// Positions the free-floating pill window anywhere on the primary monitor, clamped to visible bounds.
pub fn position_notch_window_free(
    hwnd: HWND,
    canvas_w: u32,
    canvas_h: u32,
    scale: f32,
    x: i32,
    y: i32,
) -> (i32, i32) {
    unsafe {
        let screen_w = GetSystemMetrics(SM_CXSCREEN).max(860);
        let screen_h = GetSystemMetrics(SM_CYSCREEN).max(600);
        let phys_w = (canvas_w as f32 * scale).round() as i32;
        let phys_h = (canvas_h as f32 * scale).round() as i32;
        // Allow partial horizontal/vertical canvas overhang so the visible centered pill can reach screen edges!
        let min_x = -(phys_w / 2) + 80;
        let max_x = screen_w - (phys_w / 2) - 80;
        let min_y = 0;
        let max_y = (screen_h - 64).max(0);
        let cx = if x < -5000 { ((screen_w - phys_w) / 2).max(0) } else { x.clamp(min_x, max_x.max(min_x)) };
        let cy = if y < 0 { 16 } else { y.clamp(min_y, max_y) };
        let _ = SetWindowPos(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::HWND_TOPMOST,
            cx,
            cy,
            phys_w,
            phys_h,
            SWP_NOACTIVATE,
        );
        (cx, cy)
    }
}

/// Reads the current window top-left screen coordinates and cursor screen coordinates.
pub fn window_and_cursor_pos(hwnd: HWND) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let mut rect = RECT::default();
        let mut pt = POINT::default();
        GetWindowRect(hwnd, &mut rect).ok()?;
        GetCursorPos(&mut pt).ok()?;
        Some((rect.left, rect.top, pt.x, pt.y))
    }
}

/// Applies true cross-process kernel click-through (`WS_EX_LAYERED | WS_EX_TRANSPARENT`)
/// and shapes the HWND input region (`SetWindowRgn`) to the EXACT visible Notch pixels —
/// preserving flat top + real concave MacBook ears for Classic Notch and full 4-corner pill
/// rounding for Floating Pill — so surrounding browser tabs NEVER lose clicks!
pub fn apply_window_input_shape(
    hwnd: HWND,
    click_through: bool,
    shape: Option<WindowInputShape>,
) {
    unsafe {
        let ct_mask = (WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0) as i32;
        let cur_ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let desired_ex = if click_through {
            cur_ex | ct_mask
        } else {
            cur_ex & !ct_mask
        };
        if desired_ex != cur_ex {
            SetWindowLongW(hwnd, GWL_EXSTYLE, desired_ex);
            let _ = SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }

        if click_through {
            let _ = SetWindowRgn(hwnd, HRGN::default(), false);
        } else if let Some(sh) = shape {
            let hrgn = match sh {
                WindowInputShape::Floating { x1, y1, x2, y2, r } => {
                    CreateRoundRectRgn(x1, y1, x2, y2, r * 2, r * 2)
                }
                WindowInputShape::Classic { x1, y1, x2, y2, ear, bot_r } => {
                    let br = bot_r.max(2);
                    // Flat top at y1 + rounded bottom corners (never clips top corners!)
                    let body = CreateRoundRectRgn(x1, y1 - br, x2, y2, br * 2, br * 2);
                    let clip = CreateRectRgn(x1, y1, x2, y2);
                    if !body.0.is_null() && !clip.0.is_null() {
                        let _ = CombineRgn(body, body, clip, RGN_AND);
                        let _ = DeleteObject(clip);
                    }
                    // Add exact concave left & right MacBook ear polygons so ears are 100% visible
                    // while pixels just outside the concave curve remain 100% click-through!
                    if !body.0.is_null() && ear > 1 {
                        let steps = 7usize;
                        let ef = ear as f32;
                        let mut lpts = Vec::with_capacity(steps + 3);
                        lpts.push(POINT { x: x1 - ear, y: y1 });
                        lpts.push(POINT { x: x1 + 2, y: y1 });
                        lpts.push(POINT { x: x1 + 2, y: y1 + ear });
                        for i in 1..steps {
                            let t = i as f32 / steps as f32;
                            let ang = t * std::f32::consts::FRAC_PI_2;
                            let px = (x1 - ear) as f32 + ef * ang.cos();
                            let py = (y1 + ear) as f32 - ef * ang.sin();
                            lpts.push(POINT { x: px.round() as i32, y: py.round() as i32 });
                        }
                        let lrgn = CreatePolygonRgn(&lpts, WINDING);
                        if !lrgn.0.is_null() {
                            let _ = CombineRgn(body, body, lrgn, RGN_OR);
                            let _ = DeleteObject(lrgn);
                        }

                        let mut rpts = Vec::with_capacity(steps + 3);
                        rpts.push(POINT { x: x2 - 2, y: y1 });
                        rpts.push(POINT { x: x2 + ear, y: y1 });
                        for i in 1..steps {
                            let t = i as f32 / steps as f32;
                            let ang = std::f32::consts::FRAC_PI_2 * (1.0 - t);
                            let px = (x2 + ear) as f32 - ef * ang.cos();
                            let py = (y1 + ear) as f32 - ef * ang.sin();
                            rpts.push(POINT { x: px.round() as i32, y: py.round() as i32 });
                        }
                        rpts.push(POINT { x: x2 - 2, y: y1 + ear });
                        let rrgn = CreatePolygonRgn(&rpts, WINDING);
                        if !rrgn.0.is_null() {
                            let _ = CombineRgn(body, body, rrgn, RGN_OR);
                            let _ = DeleteObject(rrgn);
                        }
                    }
                    body
                }
            };
            if !hrgn.0.is_null() {
                if SetWindowRgn(hwnd, hrgn, false) == 0 {
                    let _ = DeleteObject(hrgn);
                }
            }
        } else {
            let _ = SetWindowRgn(hwnd, HRGN::default(), false);
        }
    }
}

pub fn set_stealth_shield(hwnd: HWND, enabled: bool) {
    unsafe {
        let affinity = if enabled {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        };
        let _ = SetWindowDisplayAffinity(hwnd, affinity);
    }
}

pub fn register_global_hotkeys(hwnd: HWND) {
    unsafe {
        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        let _ = RegisterHotKey(hwnd, HK_TOGGLE_NOTCH, mods, b'N' as u32);
        let _ = RegisterHotKey(hwnd, HK_TOGGLE_MIC, mods, b'M' as u32);
        let _ = RegisterHotKey(hwnd, HK_TOGGLE_STEALTH, mods, b'S' as u32);
    }
}

pub fn unregister_global_hotkeys(hwnd: HWND) {
    unsafe {
        let _ = UnregisterHotKey(hwnd, HK_TOGGLE_NOTCH);
        let _ = UnregisterHotKey(hwnd, HK_TOGGLE_MIC);
        let _ = UnregisterHotKey(hwnd, HK_TOGGLE_STEALTH);
    }
}

pub fn open_external_url(url: &str) {
    let u = HSTRING::from(url);
    unsafe {
        ShellExecuteW(None, w!("open"), &u, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL);
    }
}

/// Launches a Windows desktop app or command with automatic fallback (e.g. wt.exe -> powershell.exe -> cmd.exe).
pub fn launch_app_command(cmd: &str) {
    let try_shell = |target: &str| -> bool {
        let u = HSTRING::from(target);
        let h = unsafe {
            ShellExecuteW(None, w!("open"), &u, PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL)
        };
        (h.0 as usize) > 32
    };
    if try_shell(cmd) {
        return;
    }
    if cmd.eq_ignore_ascii_case("wt.exe") {
        if try_shell("powershell.exe") {
            return;
        }
        let _ = try_shell("cmd.exe");
        return;
    }
    let _ = std::process::Command::new(cmd).spawn();
}

pub fn lock_workstation() {
    unsafe {
        let _ = LockWorkStation();
    }
}

/// Applies Windows 11/10 native dark or light title bar frame via DWM.
pub fn set_dwm_dark_titlebar(hwnd: HWND, dark: bool) {
    unsafe {
        let val: i32 = if dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &val as *const i32 as *const _,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

/// Returns true when MeNotch is running inside an MSIX / Microsoft Store package identity.
pub fn is_packaged_msix() -> bool {
    type GetPkgFullNameFn = unsafe extern "system" fn(*mut u32, *mut u16) -> i32;
    unsafe {
        let hmod = windows::Win32::System::LibraryLoader::GetModuleHandleW(w!("kernel32.dll"));
        let Ok(hmod) = hmod else { return false };
        let Some(proc) = windows::Win32::System::LibraryLoader::GetProcAddress(
            hmod,
            windows::core::s!("GetCurrentPackageFullName"),
        ) else {
            return false;
        };
        let f: GetPkgFullNameFn = std::mem::transmute(proc);
        let mut len = 0u32;
        // ERROR_INSUFFICIENT_BUFFER (122) means the process has a valid package identity.
        f(&mut len, std::ptr::null_mut()) == 122
    }
}

fn msix_startup_task_state() -> Option<windows::ApplicationModel::StartupTaskState> {
    use windows::ApplicationModel::StartupTask;
    let op = StartupTask::GetAsync(&windows::core::HSTRING::from("MeNotchStartupTask")).ok()?;
    let task = op.get().ok()?;
    task.State().ok()
}

/// Checks whether MeNotch is registered to launch automatically at Windows sign-in.
/// Uses WinRT StartupTask when packaged as MSIX, and HKCU\...\Run when running portable.
pub fn is_startup_enabled() -> bool {
    if is_packaged_msix() {
        use windows::ApplicationModel::StartupTaskState;
        return matches!(
            msix_startup_task_state(),
            Some(StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy)
        );
    }
    unsafe {
        let mut hkey = HKEY::default();
        let sub = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut sz = 0u32;
        let ok = RegQueryValueExW(hkey, w!("MeNotch"), None, None, None, Some(&mut sz)).is_ok() && sz > 0;
        let _ = RegCloseKey(hkey);
        ok
    }
}

/// Registers or removes MeNotch for automatic Windows sign-in startup.
/// Uses WinRT StartupTask when packaged as MSIX, and HKCU\...\Run when running portable.
pub fn set_startup_enabled(enable: bool) -> bool {
    if is_packaged_msix() {
        use windows::ApplicationModel::{StartupTask, StartupTaskState};
        let Ok(op) = StartupTask::GetAsync(&windows::core::HSTRING::from("MeNotchStartupTask")) else {
            return false;
        };
        let Ok(task) = op.get() else {
            return false;
        };
        if enable {
            return task
                .RequestEnableAsync()
                .ok()
                .and_then(|r| r.get().ok())
                .map(|st| matches!(st, StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy))
                .unwrap_or(false);
        } else {
            return task.Disable().is_ok();
        }
    }
    unsafe {
        let mut hkey = HKEY::default();
        let sub = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub, 0, KEY_WRITE, &mut hkey).is_err() {
            return false;
        }
        let ok = if enable {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let mut wide: Vec<u16> = cmd.encode_utf16().collect();
                wide.push(0);
                let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                RegSetValueExW(hkey, w!("MeNotch"), 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            RegDeleteValueW(hkey, w!("MeNotch")).is_ok()
        };
        let _ = RegCloseKey(hkey);
        ok
    }
}

/// Applies gentle warm blue-light reduction (Night Light) via native GDI gamma ramp.
pub fn set_night_light_warm(enable: bool) {
    unsafe {
        let hdc = GetDC(HWND::default());
        if hdc.is_invalid() {
            return;
        }
        let mut ramp = [[0u16; 256]; 3];
        let (r_mul, g_mul, b_mul) = if enable { (1.0f32, 0.86f32, 0.68f32) } else { (1.0, 1.0, 1.0) };
        for i in 0..256 {
            let base = (i as f32) * 256.0;
            ramp[0][i] = (base * r_mul).min(65535.0) as u16;
            ramp[1][i] = (base * g_mul).min(65535.0) as u16;
            ramp[2][i] = (base * b_mul).min(65535.0) as u16;
        }
        let _ = SetDeviceGammaRamp(hdc, ramp.as_ptr() as *const _);
        ReleaseDC(HWND::default(), hdc);
    }
}

/// Temporarily clears WS_EX_NOACTIVATE and attaches thread input so clicking any Notch
/// text input (Quick Notes, AI Chat, Tasks, OTP, Link Scan) ALWAYS receives real keyboard typing.
pub fn focus_notch_for_typing(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_NOACTIVATE.0) != 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, (ex & !WS_EX_NOACTIVATE.0) as i32);
        }
        let fg = GetForegroundWindow();
        let fg_tid = GetWindowThreadProcessId(fg, None);
        let my_tid = windows::Win32::System::Threading::GetCurrentThreadId();
        let attached = fg_tid != 0 && fg_tid != my_tid && {
            windows::Win32::System::Threading::AttachThreadInput(my_tid, fg_tid, true).as_bool()
        };
        let _ = SetForegroundWindow(hwnd);
        let _ = windows::Win32::UI::Input::KeyboardAndMouse::SetFocus(hwnd);
        if attached {
            let _ = windows::Win32::System::Threading::AttachThreadInput(my_tid, fg_tid, false);
        }
    }
}

/// Restores WS_EX_NOACTIVATE once typing finishes so hovering/clicking the Notch never steals focus.
pub fn restore_notch_noactivate(hwnd: HWND) {
    unsafe {
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if (ex & WS_EX_NOACTIVATE.0) == 0 {
            SetWindowLongW(hwnd, GWL_EXSTYLE, (ex | WS_EX_NOACTIVATE.0) as i32);
        }
    }
}

pub fn focus_process_window(target_pid: u32) {
    struct Ctx {
        pid: u32,
        found: HWND,
    }
    unsafe extern "system" fn cb(hwnd: HWND, lp: LPARAM) -> BOOL {
        let ctx = &mut *(lp.0 as *mut Ctx);
        if !IsWindowVisible(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == ctx.pid {
            ctx.found = hwnd;
            return BOOL(0);
        }
        BOOL(1)
    }
    unsafe {
        let mut ctx = Ctx {
            pid: target_pid,
            found: HWND::default(),
        };
        let _ = EnumWindows(Some(cb), LPARAM(&mut ctx as *mut Ctx as isize));
        if !ctx.found.0.is_null() {
            if IsIconic(ctx.found).as_bool() {
                let _ = ShowWindow(ctx.found, SW_RESTORE);
            }
            let _ = SetForegroundWindow(ctx.found);
        }
    }
}

/// Adaptive Edge-Yield check: returns (other_app_active, fullscreen_hidden)
pub fn query_edge_yield_state(own_hwnd: HWND) -> (bool, bool) {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() || fg == own_hwnd {
            return (false, false);
        }

        // Ignore Windows desktop/taskbar shells
        let mut cls = [0u16; 64];
        let len = GetClassNameW(fg, &mut cls);
        if len > 0 {
            let name = String::from_utf16_lossy(&cls[..len as usize]);
            if matches!(
                name.as_str(),
                "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "NotifyIconOverflowWindow"
            ) {
                return (false, false);
            }
        }

        let mut fg_rect = RECT::default();
        if GetWindowRect(fg, &mut fg_rect).is_err() {
            return (false, false);
        }
        let mon = MonitorFromWindow(fg, MONITOR_DEFAULTTOPRIMARY);
        let mut mi = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return (false, false);
        }

        let mon_r = mi.rcMonitor;
        let covers_full = fg_rect.left <= mon_r.left + 2
            && fg_rect.top <= mon_r.top + 2
            && fg_rect.right >= mon_r.right - 2
            && fg_rect.bottom >= mon_r.bottom - 2;

        let quns = SHQueryUserNotificationState().ok();
        let d3d_full = matches!(quns, Some(QUNS_RUNNING_D3D_FULL_SCREEN))
            || (matches!(quns, Some(QUNS_BUSY)) && covers_full);
        if d3d_full {
            return (true, true);
        }

        let near_top = IsZoomed(fg).as_bool() || fg_rect.top <= mon_r.top + 24;
        (near_top, false)
    }
}

pub struct TrayIcon {
    hwnd: HWND,
    uid: u32,
    added: bool,
}

impl TrayIcon {
    pub fn add(hwnd: HWND, callback_msg: u32) -> Self {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: 1,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: callback_msg,
            ..Default::default()
        };
        if let Some(ico) = load_app_icon(true) {
            nid.hIcon = ico;
        }
        let tip = "MeNotch Rust — Mẻ siêu nhẹ";
        for (i, ch) in tip.encode_utf16().take(127).enumerate() {
            nid.szTip[i] = ch;
        }
        let added = unsafe { Shell_NotifyIconW(NIM_ADD, &nid).as_bool() };
        Self { hwnd, uid: 1, added }
    }

    pub fn show_context_menu(&self, lang: crate::config::AppLanguage) {
        unsafe {
            let Ok(menu) = CreatePopupMenu() else { return };
            let m1 = HSTRING::from(crate::i18n::translate(lang, "Mở / Thu gọn MeNotch (Ctrl+Alt+N)").as_ref());
            let m2 = HSTRING::from(crate::i18n::translate(lang, "Mở Trung tâm Cài đặt").as_ref());
            let m3 = HSTRING::from(crate::i18n::translate(lang, "Ghim / Bỏ ghim mở").as_ref());
            let m4 = HSTRING::from(crate::i18n::translate(lang, "Đổi kiểu Notch cổ điển / Viên thuốc").as_ref());
            let m5 = HSTRING::from(crate::i18n::translate(lang, "Đặt lại kích thước mặc định").as_ref());
            let m6 = HSTRING::from(crate::i18n::translate(lang, "Thoát MeNotch Rust").as_ref());
            let _ = AppendMenuW(menu, MF_STRING, MENU_TOGGLE_EXPAND, &m1);
            let _ = AppendMenuW(menu, MF_STRING, MENU_OPEN_SETTINGS, &m2);
            let _ = AppendMenuW(menu, MF_STRING, MENU_TOGGLE_PIN, &m3);
            let _ = AppendMenuW(menu, MF_STRING, MENU_TOGGLE_STYLE, &m4);
            let _ = AppendMenuW(menu, MF_STRING, MENU_RESET_SIZE, &m5);
            let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
            let _ = AppendMenuW(menu, MF_STRING, MENU_EXIT, &m6);

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(self.hwnd);
            let _ = TrackPopupMenu(menu, TPM_LEFTALIGN | TPM_BOTTOMALIGN, pt.x, pt.y, 0, self.hwnd, None);
            let _ = DestroyMenu(menu);
        }
    }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        if self.added {
            let nid = NOTIFYICONDATAW {
                cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: self.hwnd,
                uID: self.uid,
                ..Default::default()
            };
            unsafe {
                let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
            }
        }
    }
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    #[test]
    fn openfilenamew_matches_win64_abi_size() {
        assert_eq!(std::mem::size_of::<OpenFileNameW>(), 152);
    }
}
