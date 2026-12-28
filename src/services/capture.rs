use chrono::Local;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{GENERIC_WRITE, HWND};
use windows::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    IWICImagingFactory, WICBitmapEncoderNoCache,
};
use windows::Win32::Media::MediaFoundation::{
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFCreateSinkWriterFromURL,
    MFShutdown, MFStartup, MFVideoFormat_H264, MFVideoFormat_RGB32, MF_MT_AVG_BITRATE,
    MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE, MF_MT_MAJOR_TYPE,
    MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE, MF_VERSION, MFMediaType_Video,
    MFVideoInterlace_Progressive, MFSTARTUP_NOSOCKET,
};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
    COINIT_MULTITHREADED,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetCursorInfo, GetSystemMetrics, CURSORINFO, CURSOR_SHOWING, DI_NORMAL,
    SM_CXSCREEN, SM_CYSCREEN, SW_SHOWNORMAL,
};

#[derive(Debug, Clone)]
pub struct CaptureResult {
    pub is_video: bool,
    pub file_path: String,
    pub duration_secs: u64,
    pub size_bytes: u64,
}

#[derive(Debug, Clone)]
pub enum CaptureEvent {
    RecordingState { active: bool, elapsed_secs: u64 },
    Completed(CaptureResult),
    Error(String),
}

pub enum CaptureCommand {
    ScreenshotFull { include_cursor: bool },
    StartRecording { include_cursor: bool, fps: u32 },
    StopRecording,
    Shutdown,
}

pub struct CaptureService {
    pub cmd_tx: Sender<CaptureCommand>,
    pub evt_rx: Receiver<CaptureEvent>,
    stop_flag: Arc<AtomicBool>,
}

pub fn pictures_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("Pictures").join("MeNotch")
}

pub fn videos_dir() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    home.join("Videos").join("MeNotch")
}

pub fn open_folder_select(file_path: &str) {
    let arg = HSTRING::from(format!("/select,\"{file_path}\""));
    unsafe {
        ShellExecuteW(None, w!("open"), w!("explorer.exe"), &arg, None, SW_SHOWNORMAL);
    }
}

pub fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let p = HSTRING::from(dir.as_os_str());
    unsafe {
        ShellExecuteW(None, w!("open"), &p, None, None, SW_SHOWNORMAL);
    }
}

/// Captures primary screen BGRA pixels (top-down if top_down=true, bottom-up for MF RGB32 if false)
pub fn capture_screen_bgra(include_cursor: bool, top_down: bool) -> Result<(u32, u32, Vec<u8>), String> {
    unsafe {
        let w = (GetSystemMetrics(SM_CXSCREEN) & !1).max(2) as i32;
        let h = (GetSystemMetrics(SM_CYSCREEN) & !1).max(2) as i32;
        let hdc_screen = GetDC(HWND::default());
        if hdc_screen.is_invalid() {
            return Err("Không lấy được DC màn hình".into());
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let hbmp = CreateCompatibleBitmap(hdc_screen, w, h);
        let old = SelectObject(hdc_mem, hbmp);
        let _ = BitBlt(hdc_mem, 0, 0, w, h, hdc_screen, 0, 0, SRCCOPY);

        if include_cursor {
            let mut ci = CURSORINFO {
                cbSize: std::mem::size_of::<CURSORINFO>() as u32,
                ..Default::default()
            };
            if GetCursorInfo(&mut ci).is_ok() && (ci.flags.0 & CURSOR_SHOWING.0) != 0 {
                let _ = DrawIconEx(
                    hdc_mem,
                    ci.ptScreenPos.x,
                    ci.ptScreenPos.y,
                    ci.hCursor,
                    0,
                    0,
                    0,
                    None,
                    DI_NORMAL,
                );
            }
        }

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: if top_down { -h } else { h },
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0u8; (w * h * 4) as usize];
        let lines = GetDIBits(
            hdc_mem,
            hbmp,
            0,
            h as u32,
            Some(pixels.as_mut_ptr() as *mut _),
            &mut bmi,
            DIB_RGB_COLORS,
        );

        SelectObject(hdc_mem, old);
        let _ = DeleteObject(hbmp);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(HWND::default(), hdc_screen);

        if lines == 0 {
            return Err("GetDIBits thất bại".into());
        }
        // Only force opaque alpha for top-down PNG screenshots; RGB32 H.264 ignores alpha!
        if top_down {
            for px in pixels.chunks_exact_mut(4) {
                px[3] = 255;
            }
        }
        Ok((w as u32, h as u32, pixels))
    }
}

pub fn save_bgra_png(path: &Path, w: u32, h: u32, pixels: &[u8]) -> Result<(), String> {
    if let Some(p) = path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    unsafe {
        let wic: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)
                .map_err(|e| format!("WIC init: {e:?}"))?;
        let stream = wic.CreateStream().map_err(|e| format!("{e:?}"))?;
        let hpath = HSTRING::from(path.as_os_str());
        stream.InitializeFromFilename(&hpath, GENERIC_WRITE.0).map_err(|e| format!("{e:?}"))?;
        let encoder = wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()).map_err(|e| format!("{e:?}"))?;
        encoder.Initialize(&stream, WICBitmapEncoderNoCache).map_err(|e| format!("{e:?}"))?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut()).map_err(|e| format!("{e:?}"))?;
        let frame = frame.unwrap();
        frame.Initialize(None).map_err(|e| format!("{e:?}"))?;
        frame.SetSize(w, h).map_err(|e| format!("{e:?}"))?;
        let mut fmt = GUID_WICPixelFormat32bppBGRA;
        frame.SetPixelFormat(&mut fmt).map_err(|e| format!("{e:?}"))?;
        frame.WritePixels(h, w * 4, pixels).map_err(|e| format!("{e:?}"))?;
        frame.Commit().map_err(|e| format!("{e:?}"))?;
        encoder.Commit().map_err(|e| format!("{e:?}"))?;
        Ok(())
    }
}

fn pack_u64(hi: u32, lo: u32) -> u64 {
    ((hi as u64) << 32) | (lo as u64)
}

fn record_mp4_loop(
    out_path: &Path,
    include_cursor: bool,
    fps: u32,
    stop_flag: Arc<AtomicBool>,
    evt_tx: &Sender<CaptureEvent>,
    notify_hwnd_raw: isize,
    notify_msg: u32,
) -> Result<CaptureResult, String> {
    if let Some(p) = out_path.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let (w, h, first_frame) = capture_screen_bgra(include_cursor, false)?;
    let fps = fps.clamp(15, 60);
    let frame_dur_100ns: i64 = 10_000_000 / (fps as i64);

    unsafe {
        MFStartup(MF_VERSION, MFSTARTUP_NOSOCKET).map_err(|e| format!("MFStartup: {e:?}"))?;
        let res = (|| -> Result<u64, String> {
            let hpath = HSTRING::from(out_path.as_os_str());
            let writer = MFCreateSinkWriterFromURL(&hpath, None, None)
                .map_err(|e| format!("SinkWriter: {e:?}"))?;

            // Output H.264 stream
            let out_type = MFCreateMediaType().map_err(|e| format!("{e:?}"))?;
            out_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| format!("{e:?}"))?;
            out_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264).map_err(|e| format!("{e:?}"))?;
            out_type.SetUINT32(&MF_MT_AVG_BITRATE, 6_000_000).map_err(|e| format!("{e:?}"))?;
            out_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| format!("{e:?}"))?;
            out_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(w, h)).map_err(|e| format!("{e:?}"))?;
            out_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u64(fps, 1)).map_err(|e| format!("{e:?}"))?;
            out_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1)).map_err(|e| format!("{e:?}"))?;
            let stream_idx = writer.AddStream(&out_type).map_err(|e| format!("AddStream: {e:?}"))?;

            // Input RGB32 (bottom-up BGRA)
            let in_type = MFCreateMediaType().map_err(|e| format!("{e:?}"))?;
            in_type.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video).map_err(|e| format!("{e:?}"))?;
            in_type.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32).map_err(|e| format!("{e:?}"))?;
            in_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32).map_err(|e| format!("{e:?}"))?;
            in_type.SetUINT64(&MF_MT_FRAME_SIZE, pack_u64(w, h)).map_err(|e| format!("{e:?}"))?;
            in_type.SetUINT64(&MF_MT_FRAME_RATE, pack_u64(fps, 1)).map_err(|e| format!("{e:?}"))?;
            in_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack_u64(1, 1)).map_err(|e| format!("{e:?}"))?;
            writer.SetInputMediaType(stream_idx, &in_type, None).map_err(|e| format!("SetInput: {e:?}"))?;

            writer.BeginWriting().map_err(|e| format!("BeginWriting: {e:?}"))?;

            let start_t = Instant::now();
            let mut last_reported_sec = 0u64;
            let frame_bytes = (w * h * 4) as u32;

            let write_sample = |pixels: &[u8], sample_time_100ns: i64, sample_dur_100ns: i64| -> Result<(), String> {
                let sample = MFCreateSample().map_err(|e| format!("{e:?}"))?;
                let buf = MFCreateMemoryBuffer(frame_bytes).map_err(|e| format!("{e:?}"))?;
                let mut dst: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut dst, None, None).map_err(|e| format!("{e:?}"))?;
                std::ptr::copy_nonoverlapping(pixels.as_ptr(), dst, frame_bytes as usize);
                buf.Unlock().map_err(|e| format!("{e:?}"))?;
                buf.SetCurrentLength(frame_bytes).map_err(|e| format!("{e:?}"))?;
                sample.AddBuffer(&buf).map_err(|e| format!("{e:?}"))?;
                sample.SetSampleTime(sample_time_100ns).map_err(|e| format!("{e:?}"))?;
                sample.SetSampleDuration(sample_dur_100ns.max(10_000)).map_err(|e| format!("{e:?}"))?;
                writer.WriteSample(stream_idx, &sample).map_err(|e| format!("WriteSample: {e:?}"))?;
                Ok(())
            };

            // Use real-time wall-clock timestamps (variable frame rate) so playback is ALWAYS
            // exact 1.0x speed regardless of CPU/GPU BitBlt throughput (never fast-forwarded!).
            let mut prev_frame = first_frame;
            let mut prev_ts_100ns: i64 = 0;

            let interval = Duration::from_secs_f64(1.0 / fps as f64);
            while !stop_flag.load(Ordering::Relaxed) {
                let t0 = Instant::now();
                let spent_before_cap = t0.duration_since(start_t);
                if let Ok((cw, ch, pix)) = capture_screen_bgra(include_cursor, false) {
                    if cw == w && ch == h {
                        let raw_ts = (spent_before_cap.as_nanos() / 100) as i64;
                        let cur_ts = raw_ts.max(prev_ts_100ns + 10_000);
                        let dur = (cur_ts - prev_ts_100ns).max(10_000);
                        let _ = write_sample(&prev_frame, prev_ts_100ns, dur);
                        prev_frame = pix;
                        prev_ts_100ns = cur_ts;
                    }
                }
                let elapsed = start_t.elapsed().as_secs();
                if elapsed != last_reported_sec {
                    last_reported_sec = elapsed;
                    let _ = evt_tx.send(CaptureEvent::RecordingState {
                        active: true,
                        elapsed_secs: elapsed,
                    });
                    let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                        HWND(notify_hwnd_raw as *mut _),
                        notify_msg,
                        None,
                        None,
                    );
                }
                let spent = t0.elapsed();
                if spent < interval {
                    thread::sleep(interval - spent);
                }
            }

            // Flush final buffered frame with its exact remaining wall-clock duration
            let end_ts = ((start_t.elapsed().as_nanos() / 100) as i64).max(prev_ts_100ns + frame_dur_100ns);
            let final_dur = (end_ts - prev_ts_100ns).clamp(10_000, 10_000_000);
            write_sample(&prev_frame, prev_ts_100ns, final_dur)?;

            writer.Finalize().map_err(|e| format!("Finalize: {e:?}"))?;
            Ok(start_t.elapsed().as_secs().max(1))
        })();
        let _ = MFShutdown();

        let dur = res?;
        let size = std::fs::metadata(out_path).map(|m| m.len()).unwrap_or(0);
        Ok(CaptureResult {
            is_video: true,
            file_path: out_path.to_string_lossy().to_string(),
            duration_secs: dur,
            size_bytes: size,
        })
    }
}

impl CaptureService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<CaptureCommand>();
        let (evt_tx, evt_rx) = mpsc::channel::<CaptureEvent>();
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_bg = stop_flag.clone();

        thread::Builder::new()
            .name("menotch-capture".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                while let Ok(cmd) = cmd_rx.recv() {
                    match cmd {
                        CaptureCommand::Shutdown => break,
                        CaptureCommand::StopRecording => {
                            stop_bg.store(true, Ordering::Relaxed);
                        }
                        CaptureCommand::ScreenshotFull { include_cursor } => {
                            let ts = Local::now().format("%Y%m%d_%H%M%S");
                            let path = pictures_dir().join(format!("MeNotch_{ts}.png"));
                            match capture_screen_bgra(include_cursor, true)
                                .and_then(|(w, h, pix)| save_bgra_png(&path, w, h, &pix))
                            {
                                Ok(()) => {
                                    let sz = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                                    let _ = evt_tx.send(CaptureEvent::Completed(CaptureResult {
                                        is_video: false,
                                        file_path: path.to_string_lossy().to_string(),
                                        duration_secs: 0,
                                        size_bytes: sz,
                                    }));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(CaptureEvent::Error(e));
                                }
                            }
                            unsafe {
                                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                                    HWND(notify_hwnd_raw as *mut _),
                                    notify_msg,
                                    None,
                                    None,
                                );
                            }
                        }
                        CaptureCommand::StartRecording { include_cursor, fps } => {
                            stop_bg.store(false, Ordering::Relaxed);
                            let _ = evt_tx.send(CaptureEvent::RecordingState {
                                active: true,
                                elapsed_secs: 0,
                            });
                            unsafe {
                                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
                                    HWND(notify_hwnd_raw as *mut _),
                                    notify_msg,
                                    None,
                                    None,
                                );
                            }
                            let ts = Local::now().format("%Y%m%d_%H%M%S");
                            let path = videos_dir().join(format!("MeNotch_REC_{ts}.mp4"));
                            match record_mp4_loop(
                                &path,
                                include_cursor,
                                fps,
                                stop_bg.clone(),
                                &evt_tx,
                                notify_hwnd_raw,
                                notify_msg,
                            ) {
                                Ok(res) => {
                                    let _ = evt_tx.send(CaptureEvent::RecordingState {
                                        active: false,
                                        elapsed_secs: 0,
                                    });
                                    let _ = evt_tx.send(CaptureEvent::Completed(res));
                                }
                                Err(e) => {
                                    let _ = evt_tx.send(CaptureEvent::RecordingState {
                                        active: false,
                                        elapsed_secs: 0,
                                    });
                                    let _ = evt_tx.send(CaptureEvent::Error(e));
                                }
                            }
                            unsafe {
                                let _ = windows::Win32::UI::WindowsAndMessaging::PostMessageW(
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

        Self {
            cmd_tx,
            evt_rx,
            stop_flag,
        }
    }

    pub fn stop_recording_now(&self) {
        self.stop_flag.store(true, Ordering::Relaxed);
    }
}
