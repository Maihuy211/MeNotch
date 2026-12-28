use crate::config::Rgba;
use std::collections::HashMap;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, FILETIME, HWND};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone)]
pub struct LiveAgentSession {
    pub id: String,
    pub agent_name: String,
    pub pid: u32,
    pub ram_mb: f32,
    pub uptime_secs: u64,
    pub exe_name: String,
    pub accent: Rgba,
}

pub enum AgentCommand {
    Refresh,
    Shutdown,
}

pub struct AgentMonitorService {
    pub cmd_tx: Sender<AgentCommand>,
    pub update_rx: Receiver<Vec<LiveAgentSession>>,
}

/// Strict real-process classifier (zero fake agents, zero WMI bloat)
pub fn classify_agent_exe(exe_name: &str, full_path: &str) -> Option<(&'static str, Rgba)> {
    let exe = exe_name.to_lowercase();
    let path = full_path.to_lowercase();

    if exe.starts_with("language_server_windows")
        || exe == "antigravity.exe"
        || path.contains("\\antigravity\\")
    {
        return Some(("Antigravity", Rgba::from_hex("#a78bfa").unwrap()));
    }
    if exe == "codex.exe" || path.contains("\\codex\\") || path.contains("openai-codex") {
        return Some(("Codex CLI", Rgba::from_hex("#34d399").unwrap()));
    }
    if exe == "claude.exe" || path.contains("\\claude-code\\") || path.contains("@anthropic-ai\\claude") {
        return Some(("Claude Code", Rgba::from_hex("#fb923c").unwrap()));
    }
    if exe == "cursor.exe" || path.contains("\\cursor\\cursor.exe") {
        return Some(("Cursor AI", Rgba::from_hex("#38bdf8").unwrap()));
    }
    if exe == "aider.exe" || path.contains("\\aider\\") {
        return Some(("Aider", Rgba::from_hex("#f472b6").unwrap()));
    }
    if exe == "gemini.exe" || path.contains("gemini-cli") {
        return Some(("Gemini CLI", Rgba::from_hex("#60a5fa").unwrap()));
    }
    if exe == "windsurf.exe" || path.contains("\\windsurf\\") {
        return Some(("Windsurf", Rgba::from_hex("#2dd4bf").unwrap()));
    }
    None
}

fn filetime_to_unix_secs(ft: FILETIME) -> u64 {
    let raw = ((ft.dwHighDateTime as u64) << 32) | (ft.dwLowDateTime as u64);
    (raw / 10_000_000).saturating_sub(11_644_473_600)
}

pub fn scan_real_running_agents() -> Vec<LiveAgentSession> {
    let mut best_by_agent: HashMap<&'static str, LiveAgentSession> = HashMap::new();
    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Vec::new();
        };
        let mut entry = PROCESSENTRY32W {
            dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(snap, &mut entry).is_ok() {
            loop {
                let nul = entry.szExeFile.iter().position(|&c| c == 0).unwrap_or(entry.szExeFile.len());
                let exe_name = String::from_utf16_lossy(&entry.szExeFile[..nul]);
                let pid = entry.th32ProcessID;

                let mut full_path = String::new();
                let mut ram_mb = 0.0f32;
                let mut uptime_secs = 0u64;

                let quick_hint = {
                    let l = exe_name.to_lowercase();
                    l.contains("antigravity")
                        || l.starts_with("language_server")
                        || l.contains("codex")
                        || l.contains("claude")
                        || l.contains("cursor")
                        || l.contains("aider")
                        || l.contains("gemini")
                        || l.contains("windsurf")
                };

                if quick_hint && pid > 4 {
                    if let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                        let mut pbuf = [0u16; 512];
                        let mut plen = pbuf.len() as u32;
                        if QueryFullProcessImageNameW(
                            handle,
                            PROCESS_NAME_WIN32,
                            PWSTR(pbuf.as_mut_ptr()),
                            &mut plen,
                        )
                        .is_ok()
                        {
                            full_path = String::from_utf16_lossy(&pbuf[..plen as usize]);
                        }
                        let mut pmc = PROCESS_MEMORY_COUNTERS {
                            cb: std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                            ..Default::default()
                        };
                        if GetProcessMemoryInfo(
                            handle,
                            &mut pmc,
                            std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                        )
                        .is_ok()
                        {
                            ram_mb = pmc.WorkingSetSize as f32 / (1024.0 * 1024.0);
                        }
                        let mut ct = FILETIME::default();
                        let mut et = FILETIME::default();
                        let mut kt = FILETIME::default();
                        let mut ut = FILETIME::default();
                        if GetProcessTimes(handle, &mut ct, &mut et, &mut kt, &mut ut).is_ok() {
                            let start_s = filetime_to_unix_secs(ct);
                            uptime_secs = now_secs.saturating_sub(start_s);
                        }
                        let _ = CloseHandle(handle);
                    }

                    if let Some((agent_name, accent)) = classify_agent_exe(&exe_name, &full_path) {
                        let candidate = LiveAgentSession {
                            id: format!("agent:{agent_name}:{pid}"),
                            agent_name: agent_name.to_string(),
                            pid,
                            ram_mb,
                            uptime_secs,
                            exe_name,
                            accent,
                        };
                        // Group multi-process Electron/language-server apps by highest-RAM primary process
                        match best_by_agent.get(agent_name) {
                            Some(prev) if prev.ram_mb >= candidate.ram_mb => {}
                            _ => {
                                best_by_agent.insert(agent_name, candidate);
                            }
                        }
                    }
                }

                if Process32NextW(snap, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
    }

    let mut out: Vec<LiveAgentSession> = best_by_agent.into_values().collect();
    out.sort_by(|a, b| a.agent_name.cmp(&b.agent_name));
    out
}

impl AgentMonitorService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<AgentCommand>();
        let (update_tx, update_rx) = mpsc::channel::<Vec<LiveAgentSession>>();

        thread::Builder::new()
            .name("menotch-agents".into())
            .spawn(move || loop {
                let list = scan_real_running_agents();
                let _ = update_tx.send(list);
                unsafe {
                    let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                }
                match cmd_rx.recv_timeout(Duration::from_secs(4)) {
                    Ok(AgentCommand::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                    Ok(AgentCommand::Refresh) | Err(mpsc::RecvTimeoutError::Timeout) => {}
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
    fn classifies_only_genuine_agents() {
        assert_eq!(classify_agent_exe("language_server_windows_x64.exe", "").map(|x| x.0), Some("Antigravity"));
        assert_eq!(classify_agent_exe("codex.exe", "C:\\tools\\codex.exe").map(|x| x.0), Some("Codex CLI"));
        assert_eq!(classify_agent_exe("claude.exe", "").map(|x| x.0), Some("Claude Code"));
        assert!(classify_agent_exe("notepad.exe", "C:\\Windows\\notepad.exe").is_none());
    }
}
