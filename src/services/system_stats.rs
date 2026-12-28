use crate::state::SystemStatsSnapshot;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{FILETIME, HWND};
use windows::Win32::NetworkManagement::IpHelper::{FreeMibTable, GetIfTable2, MIB_IF_TABLE2};
use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
use windows::Win32::System::Power::{
    GetSystemPowerStatus, SetThreadExecutionState, ES_CONTINUOUS, ES_DISPLAY_REQUIRED,
    ES_SYSTEM_REQUIRED, SYSTEM_POWER_STATUS,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_READ,
};
use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows::Win32::System::Threading::GetSystemTimes;
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

pub enum StatsCommand {
    SetKeepAwake(bool),
    Shutdown,
}

pub struct SystemStatsService {
    pub cmd_tx: Sender<StatsCommand>,
    pub update_rx: Receiver<SystemStatsSnapshot>,
}

const PDH_FMT_DOUBLE: u32 = 0x0000_0200;

#[repr(C)]
struct PdhFmtCounterValue {
    c_status: u32,
    _pad: u32,
    double_value: f64,
}

#[link(name = "pdh")]
extern "system" {
    fn PdhOpenQueryW(sz_data_source: *const u16, dw_user_data: usize, ph_query: *mut isize) -> u32;
    fn PdhAddEnglishCounterW(
        h_query: isize,
        sz_full_counter_path: *const u16,
        dw_user_data: usize,
        ph_counter: *mut isize,
    ) -> u32;
    fn PdhCollectQueryData(h_query: isize) -> u32;
    fn PdhGetFormattedCounterValue(
        h_counter: isize,
        dw_format: u32,
        lpdw_type: *mut u32,
        p_value: *mut PdhFmtCounterValue,
    ) -> u32;
    fn PdhCloseQuery(h_query: isize) -> u32;
}

/// Uses the exact Windows 10/11 Task Manager CPU counter:
/// `\Processor Information(_Total)\% Processor Utility` (accounts for Turbo Boost & P/E cores).
struct PdhCpuSampler {
    query: isize,
    counter: isize,
}

impl PdhCpuSampler {
    fn open() -> Option<Self> {
        unsafe {
            let mut query: isize = 0;
            if PdhOpenQueryW(std::ptr::null(), 0, &mut query) != 0 || query == 0 {
                return None;
            }
            let path: Vec<u16> = "\\Processor Information(_Total)\\% Processor Utility\0"
                .encode_utf16()
                .collect();
            let mut counter: isize = 0;
            if PdhAddEnglishCounterW(query, path.as_ptr(), 0, &mut counter) != 0 || counter == 0 {
                let _ = PdhCloseQuery(query);
                return None;
            }
            // Prime first baseline sample immediately
            let _ = PdhCollectQueryData(query);
            Some(Self { query, counter })
        }
    }

    fn sample_percent(&self) -> Option<u8> {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return None;
            }
            let mut val = PdhFmtCounterValue {
                c_status: 0,
                _pad: 0,
                double_value: 0.0,
            };
            let mut ctype = 0u32;
            if PdhGetFormattedCounterValue(self.counter, PDH_FMT_DOUBLE, &mut ctype, &mut val) != 0
            {
                return None;
            }
            if val.c_status == 0 && val.double_value.is_finite() {
                Some(val.double_value.round().clamp(0.0, 100.0) as u8)
            } else {
                None
            }
        }
    }
}

impl Drop for PdhCpuSampler {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                let _ = PdhCloseQuery(self.query);
            }
        }
    }
}

/// Reads the real CPU model string from Windows Registry (`HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0`).
pub fn read_cpu_model_name() -> String {
    unsafe {
        let mut hkey = HKEY::default();
        let sub = windows::core::w!("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0");
        if RegOpenKeyExW(HKEY_LOCAL_MACHINE, sub, 0, KEY_READ, &mut hkey).is_err() {
            return String::new();
        }
        let mut buf = [0u16; 128];
        let mut byte_len = (buf.len() * 2) as u32;
        let ok = RegQueryValueExW(
            hkey,
            windows::core::w!("ProcessorNameString"),
            None,
            None,
            Some(buf.as_mut_ptr() as *mut u8),
            Some(&mut byte_len),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if !ok || byte_len < 4 {
            return String::new();
        }
        let chars = (byte_len as usize / 2).min(buf.len());
        let raw = String::from_utf16_lossy(&buf[..chars]);
        let cleaned = raw
            .trim_matches('\0')
            .replace("(R)", "")
            .replace("(TM)", "")
            .replace("12th Gen ", "")
            .replace("13th Gen ", "")
            .replace("14th Gen ", "")
            .replace("11th Gen ", "")
            .replace("Intel Core ", "Core ")
            .replace("AMD ", "");
        let before_at = cleaned.split('@').next().unwrap_or(&cleaned);
        let no_cpu = before_at.replace(" CPU", "");
        no_cpu.split_whitespace().take(3).collect::<Vec<_>>().join(" ")
    }
}

fn ft_to_u64(ft: FILETIME) -> u64 {
    ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64)
}

fn read_net_octets() -> (u64, u64) {
    unsafe {
        let mut table: *mut MIB_IF_TABLE2 = std::ptr::null_mut();
        if GetIfTable2(&mut table).is_err() || table.is_null() {
            return (0, 0);
        }
        let count = (*table).NumEntries as usize;
        let rows = std::slice::from_raw_parts((*table).Table.as_ptr(), count);
        let mut rx = 0u64;
        let mut tx = 0u64;
        for row in rows {
            // Skip loopback (24) & tunnel (131) interfaces
            if row.OperStatus == IfOperStatusUp && row.Type != 24 && row.Type != 131 {
                rx = rx.saturating_add(row.InOctets);
                tx = tx.saturating_add(row.OutOctets);
            }
        }
        FreeMibTable(table as *const _);
        (rx, tx)
    }
}

impl SystemStatsService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32, initial_keep_awake: bool) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<StatsCommand>();
        let (update_tx, update_rx) = mpsc::channel::<SystemStatsSnapshot>();

        thread::Builder::new()
            .name("menotch-stats".into())
            .spawn(move || {
                let pdh = PdhCpuSampler::open();
                let cpu_name = read_cpu_model_name();
                let mut smoothed_cpu: Option<f32> = None;
                let mut prev_idle = 0u64;
                let mut prev_total = 0u64;
                // Prime fallback GetSystemTimes baseline before brief warm-up so first reading is real
                unsafe {
                    let mut idle = FILETIME::default();
                    let mut kernel = FILETIME::default();
                    let mut user = FILETIME::default();
                    if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                        prev_idle = ft_to_u64(idle);
                        prev_total = ft_to_u64(kernel).saturating_add(ft_to_u64(user));
                    }
                }
                let (mut prev_rx, mut prev_tx) = read_net_octets();
                let mut prev_t = Instant::now();

                if initial_keep_awake {
                    unsafe {
                        SetThreadExecutionState(ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED);
                    }
                }

                // Short 250ms warm-up so PDH % Processor Utility has a valid 2-point delta on startup
                thread::sleep(Duration::from_millis(250));

                loop {
                    let mut snap = SystemStatsSnapshot::default();
                    unsafe {
                        let mut pwr = SYSTEM_POWER_STATUS::default();
                        if GetSystemPowerStatus(&mut pwr).is_ok() {
                            snap.has_battery = (pwr.BatteryFlag & 128) == 0 && pwr.BatteryLifePercent <= 100;
                            snap.battery_percent = if snap.has_battery { pwr.BatteryLifePercent } else { 100 };
                            snap.is_charging = pwr.ACLineStatus == 1;
                            snap.battery_saver_on = pwr.SystemStatusFlag == 1;
                        }

                        let mut mem = MEMORYSTATUSEX {
                            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
                            ..Default::default()
                        };
                        if GlobalMemoryStatusEx(&mut mem).is_ok() {
                            snap.ram_percent = mem.dwMemoryLoad.min(100) as u8;
                            snap.ram_total_gb = (mem.ullTotalPhys as f64 / (1024.0 * 1024.0 * 1024.0)) as f32;
                            let used = mem.ullTotalPhys.saturating_sub(mem.ullAvailPhys);
                            snap.ram_used_gb = (used as f64 / (1024.0 * 1024.0 * 1024.0)) as f32;
                        }

                        // Primary: exact Windows Task Manager `% Processor Utility` via PDH (gently smoothed like Task Manager)
                        let raw_cpu = if let Some(pct) = pdh.as_ref().and_then(|s| s.sample_percent()) {
                            pct
                        } else {
                            // Fallback: GetSystemTimes if PDH counter unavailable
                            let mut pct = 0u8;
                            let mut idle = FILETIME::default();
                            let mut kernel = FILETIME::default();
                            let mut user = FILETIME::default();
                            if GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)).is_ok() {
                                let i = ft_to_u64(idle);
                                let tot = ft_to_u64(kernel).saturating_add(ft_to_u64(user));
                                if prev_total > 0 && tot > prev_total {
                                    let d_idle = i.saturating_sub(prev_idle);
                                    let d_tot = tot.saturating_sub(prev_total);
                                    let busy = d_tot.saturating_sub(d_idle);
                                    pct = ((busy * 100) / d_tot.max(1)).min(100) as u8;
                                }
                                prev_idle = i;
                                prev_total = tot;
                            }
                            pct
                        };
                        let ema = match smoothed_cpu {
                            None => raw_cpu as f32,
                            Some(prev) => prev * 0.35 + (raw_cpu as f32) * 0.65,
                        };
                        smoothed_cpu = Some(ema);
                        snap.cpu_percent = ema.round().clamp(0.0, 100.0) as u8;
                        snap.cpu_name = cpu_name.clone();
                    }

                    let now = Instant::now();
                    let dt = now.duration_since(prev_t).as_secs_f32().max(0.2);
                    let (rx, tx) = read_net_octets();
                    if rx >= prev_rx {
                        snap.net_down_kbps = ((rx - prev_rx) as f32 / 1024.0) / dt;
                    }
                    if tx >= prev_tx {
                        snap.net_up_kbps = ((tx - prev_tx) as f32 / 1024.0) / dt;
                    }
                    prev_rx = rx;
                    prev_tx = tx;
                    prev_t = now;

                    let _ = update_tx.send(snap);
                    unsafe {
                        let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                    }

                    // 1-second cadence matching Windows Task Manager live refresh
                    match cmd_rx.recv_timeout(Duration::from_millis(1000)) {
                        Ok(StatsCommand::Shutdown) => break,
                        Ok(StatsCommand::SetKeepAwake(on)) => unsafe {
                            if on {
                                SetThreadExecutionState(
                                    ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED,
                                );
                            } else {
                                SetThreadExecutionState(ES_CONTINUOUS);
                            }
                        },
                        Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                    }
                }

                unsafe {
                    SetThreadExecutionState(ES_CONTINUOUS);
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
    fn pdh_cpu_utility_sampler_reads_live_windows_metric() {
        assert_eq!(std::mem::size_of::<PdhFmtCounterValue>(), 16);
        let sampler = PdhCpuSampler::open().expect("PDH Processor Utility query should open on Windows");
        thread::sleep(Duration::from_millis(260));
        let pct = sampler.sample_percent().expect("PDH sample should return a valid CPU percentage");
        assert!(pct <= 100);
    }

    #[test]
    fn cpu_model_name_reads_clean_registry_string() {
        let name = read_cpu_model_name();
        assert!(!name.is_empty(), "CPU model string should be read from Windows Registry");
        assert!(!name.contains(" CPU"), "CPU model should omit redundant 'CPU' suffix: {name}");
        assert!(!name.contains('@'), "CPU model should omit '@ GHz' suffix: {name}");
    }
}
