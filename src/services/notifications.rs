use crate::config::Rgba;
use std::collections::HashSet;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use windows::UI::Notifications::Management::{
    UserNotificationListener, UserNotificationListenerAccessStatus,
};
use windows::UI::Notifications::{KnownNotificationBindings, NotificationKinds};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone)]
pub struct NotchNotification {
    pub id: String,
    pub app_name: String,
    pub title: String,
    pub body: String,
    pub accent: Rgba,
    pub timestamp_secs: u64,
    pub is_urgent: bool,
    pub is_read: bool,
}

pub enum NotifCommand {
    Refresh,
    Shutdown,
}

pub struct NotificationService {
    pub cmd_tx: Sender<NotifCommand>,
    pub update_rx: Receiver<Vec<NotchNotification>>,
}

fn app_accent(name: &str) -> Rgba {
    let l = name.to_lowercase();
    if l.contains("zalo") || l.contains("messenger") {
        Rgba::from_hex("#0084ff").unwrap()
    } else if l.contains("lark") || l.contains("feishu") {
        Rgba::from_hex("#00d6b9").unwrap()
    } else if l.contains("discord") {
        Rgba::from_hex("#5865f2").unwrap()
    } else if l.contains("telegram") {
        Rgba::from_hex("#2aabee").unwrap()
    } else if l.contains("slack") {
        Rgba::from_hex("#e01e5a").unwrap()
    } else if l.contains("whatsapp") {
        Rgba::from_hex("#25d366").unwrap()
    } else if l.contains("mail") || l.contains("gmail") || l.contains("outlook") {
        Rgba::from_hex("#ea4335").unwrap()
    } else {
        Rgba::from_hex("#38bdf8").unwrap()
    }
}

fn is_system_noise(name: &str) -> bool {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return true;
    }
    // Filter cryptic internal GUID/system package ids cleanly
    if trimmed.len() >= 18 && trimmed.chars().filter(|c| *c == '-').count() >= 3 {
        return true;
    }
    let l = trimmed.to_lowercase();
    l.contains("accountscontrol")
        || l.contains("brokerplugin")
        || l.contains("creddialoghost")
        || l.contains("cortanaui")
        || l.contains("ddlm")
        || l.contains("menotch")
}

fn fetch_windows_toasts(listener: &UserNotificationListener) -> Vec<NotchNotification> {
    let mut out = Vec::new();
    let Ok(op) = listener.GetNotificationsAsync(NotificationKinds::Toast) else {
        return out;
    };
    let Ok(list) = op.get() else {
        return out;
    };
    let count = list.Size().unwrap_or(0);
    let now_s = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    for i in 0..count.min(40) {
        let Ok(un) = list.GetAt(i) else { continue };
        let id_num = un.Id().unwrap_or(i);
        let app_name = un
            .AppInfo()
            .and_then(|ai| ai.DisplayInfo())
            .and_then(|di| di.DisplayName())
            .map(|s| s.to_string())
            .unwrap_or_else(|_| "Ứng dụng".to_string());
        if is_system_noise(&app_name) {
            continue;
        }

        let mut lines: Vec<String> = Vec::new();
        if let Ok(notif) = un.Notification() {
            if let Ok(visual) = notif.Visual() {
                if let Ok(template) = KnownNotificationBindings::ToastGeneric() {
                    if let Ok(binding) = visual.GetBinding(&template) {
                        if let Ok(elems) = binding.GetTextElements() {
                            for ti in 0..elems.Size().unwrap_or(0) {
                                if let Ok(el) = elems.GetAt(ti) {
                                    if let Ok(txt) = el.Text() {
                                        let s = txt.to_string();
                                        if !s.trim().is_empty() {
                                            lines.push(s.trim().to_string());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let title = lines.first().cloned().unwrap_or_else(|| app_name.clone());
        let body = if lines.len() > 1 {
            lines[1..].join(" · ")
        } else {
            String::new()
        };
        if title.is_empty() && body.is_empty() {
            continue;
        }

        let ts = un
            .CreationTime()
            .map(|dt| {
                // Windows FILETIME (100ns since 1601) -> Unix epoch secs
                let secs_1601 = (dt.UniversalTime / 10_000_000) as u64;
                secs_1601.saturating_sub(11_644_473_600)
            })
            .unwrap_or(now_s);

        out.push(NotchNotification {
            id: format!("win:{id_num}"),
            accent: app_accent(&app_name),
            app_name,
            title,
            body,
            timestamp_secs: ts,
            is_urgent: false,
            is_read: false,
        });
    }
    out.sort_by(|a, b| b.timestamp_secs.cmp(&a.timestamp_secs));
    out
}

impl NotificationService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (cmd_tx, cmd_rx) = mpsc::channel::<NotifCommand>();
        let (update_tx, update_rx) = mpsc::channel::<Vec<NotchNotification>>();

        thread::Builder::new()
            .name("menotch-notifs".into())
            .spawn(move || {
                unsafe {
                    let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                }
                let listener = UserNotificationListener::Current().ok().filter(|l| {
                    l.RequestAccessAsync()
                        .ok()
                        .and_then(|op| op.get().ok())
                        == Some(UserNotificationListenerAccessStatus::Allowed)
                });

                let mut seen_ids: HashSet<String> = HashSet::new();
                loop {
                    if let Some(ref l) = listener {
                        let items = fetch_windows_toasts(l);
                        let changed = items.len() != seen_ids.len()
                            || items.iter().any(|x| !seen_ids.contains(&x.id));
                        if changed {
                            seen_ids = items.iter().map(|x| x.id.clone()).collect();
                            let _ = update_tx.send(items);
                            unsafe {
                                let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                            }
                        }
                    }

                    match cmd_rx.recv_timeout(Duration::from_millis(2500)) {
                        Ok(NotifCommand::Shutdown) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Ok(NotifCommand::Refresh) | Err(mpsc::RecvTimeoutError::Timeout) => {}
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
