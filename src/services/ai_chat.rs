use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Networking::WinHttp::{
    WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest, WinHttpQueryDataAvailable,
    WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
    WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
    WINHTTP_QUERY_STATUS_CODE,
};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

#[derive(Debug, Clone, Copy)]
pub struct AiModelDef {
    pub id: &'static str,
    pub label: &'static str,
    pub provider: &'static str,
}

pub const AI_MODELS: &[AiModelDef] = &[
    AiModelDef { id: "gemini-3.5-flash-lite", label: "Gemini 3.5 Flash-Lite", provider: "gemini" },
    AiModelDef { id: "gpt-4o-mini", label: "GPT-4o mini", provider: "openai" },
    AiModelDef { id: "gpt-4o", label: "GPT-4o", provider: "openai" },
    AiModelDef { id: "claude-sonnet-4-20250514", label: "Claude Sonnet 4", provider: "claude" },
    AiModelDef { id: "llama-3.3-70b-versatile", label: "Groq Llama 3.3 70B", provider: "groq" },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String, // "user" | "assistant"
    pub content: String,
    pub model: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatThread {
    pub id: String,
    pub title: String,
    pub model: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone)]
pub struct AiRequest {
    pub thread_id: String,
    pub model_id: String,
    pub provider: String,
    pub api_key: String,
    pub history: Vec<ChatMessage>,
}

#[derive(Debug, Clone)]
pub struct AiResponse {
    pub thread_id: String,
    pub model_id: String,
    pub reply: Result<String, String>,
}

pub struct AiChatService {
    pub req_tx: Sender<AiRequest>,
    pub resp_rx: Receiver<AiResponse>,
}

fn chats_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("MeNotch-rs").join("chats.json")
}

pub fn load_chat_threads() -> Vec<ChatThread> {
    if let Ok(raw) = fs::read_to_string(chats_path()) {
        if let Ok(list) = serde_json::from_str::<Vec<ChatThread>>(&raw) {
            return list;
        }
    }
    Vec::new()
}

pub fn save_chat_threads(threads: &[ChatThread]) {
    let path = chats_path();
    if let Some(p) = path.parent() {
        let _ = fs::create_dir_all(p);
    }
    if let Ok(json) = serde_json::to_string_pretty(threads) {
        let _ = fs::write(path, json);
    }
}

/// Instant offline calculator & converter: math ("= 25 * 48"), percent ("20% of 450000"),
/// currency ("100 usd to vnd"), and temperature/length ("37 c to f", "10 km to mi").
pub fn try_quick_calc(input: &str) -> Option<String> {
    let raw = input.trim();
    if raw.is_empty() {
        return None;
    }
    let lower = raw.to_lowercase();

    // Percentage helper: "20% of 450000" or "15% cua 200000"
    if let Some((lhs, rhs)) = lower.split_once("% of ").or_else(|| lower.split_once("% cua ")) {
        if let (Ok(p), Ok(base)) = (lhs.trim().parse::<f64>(), rhs.trim().replace(',', "").parse::<f64>()) {
            let res = base * (p / 100.0);
            return Some(format!("= {:.2}", res).trim_end_matches('0').trim_end_matches('.').to_string());
        }
    }

    // Quick unit/currency conversions
    let parts: Vec<&str> = lower.split_whitespace().collect();
    if parts.len() == 4 && (parts[2] == "to" || parts[2] == "->") {
        if let Ok(v) = parts[0].replace(',', "").parse::<f64>() {
            match (parts[1], parts[3]) {
                ("usd", "vnd") => return Some(format!("≈ {} ₫", format_thousands((v * 25_400.0).round() as i64))),
                ("vnd", "usd") => return Some(format!("≈ ${:.2}", v / 25_400.0)),
                ("eur", "vnd") => return Some(format!("≈ {} ₫", format_thousands((v * 27_600.0).round() as i64))),
                ("c", "f") => return Some(format!("= {:.1} °F", v * 9.0 / 5.0 + 32.0)),
                ("f", "c") => return Some(format!("= {:.1} °C", (v - 32.0) * 5.0 / 9.0)),
                ("km", "mi") => return Some(format!("= {:.2} mi", v * 0.621371)),
                ("mi", "km") => return Some(format!("= {:.2} km", v * 1.60934)),
                ("kg", "lb") => return Some(format!("= {:.2} lb", v * 2.20462)),
                ("gb", "mb") => return Some(format!("= {:.0} MB", v * 1024.0)),
                _ => {}
            }
        }
    }

    let s = raw.strip_prefix('=').unwrap_or(raw).trim();
    if s.is_empty() || !s.chars().all(|c| c.is_ascii_digit() || "+-*/(). %".contains(c)) {
        return None;
    }
    if !s.contains(['+', '-', '*', '/']) {
        return None;
    }
    let val = eval_expr(s)?;
    if val.is_finite() {
        if (val - val.round()).abs() < 1e-9 {
            Some(format!("= {}", val.round() as i64))
        } else {
            Some(format!("= {:.4}", val).trim_end_matches('0').trim_end_matches('.').to_string())
        }
    } else {
        None
    }
}

fn format_thousands(n: i64) -> String {
    let neg = n < 0;
    let digits: Vec<char> = n.unsigned_abs().to_string().chars().collect();
    let mut out = String::new();
    for (i, ch) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*ch);
    }
    if neg { format!("-{out}") } else { out }
}

fn eval_expr(s: &str) -> Option<f64> {
    let tokens: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut pos = 0usize;
    let res = parse_add_sub(&tokens, &mut pos)?;
    if pos == tokens.len() { Some(res) } else { None }
}

fn parse_add_sub(t: &[char], pos: &mut usize) -> Option<f64> {
    let mut v = parse_mul_div(t, pos)?;
    while *pos < t.len() {
        match t[*pos] {
            '+' => { *pos += 1; v += parse_mul_div(t, pos)?; }
            '-' => { *pos += 1; v -= parse_mul_div(t, pos)?; }
            _ => break,
        }
    }
    Some(v)
}

fn parse_mul_div(t: &[char], pos: &mut usize) -> Option<f64> {
    let mut v = parse_primary(t, pos)?;
    while *pos < t.len() {
        match t[*pos] {
            '*' => { *pos += 1; v *= parse_primary(t, pos)?; }
            '/' => {
                *pos += 1;
                let rhs = parse_primary(t, pos)?;
                if rhs.abs() < 1e-12 { return None; }
                v /= rhs;
            }
            _ => break,
        }
    }
    Some(v)
}

fn parse_primary(t: &[char], pos: &mut usize) -> Option<f64> {
    if *pos >= t.len() { return None; }
    if t[*pos] == '-' {
        *pos += 1;
        return Some(-parse_primary(t, pos)?);
    }
    if t[*pos] == '(' {
        *pos += 1;
        let v = parse_add_sub(t, pos)?;
        if *pos < t.len() && t[*pos] == ')' {
            *pos += 1;
            return Some(v);
        }
        return None;
    }
    let start = *pos;
    while *pos < t.len() && (t[*pos].is_ascii_digit() || t[*pos] == '.') {
        *pos += 1;
    }
    if *pos == start { return None; }
    let num_str: String = t[start..*pos].iter().collect();
    let mut val = num_str.parse::<f64>().ok()?;
    if *pos < t.len() && t[*pos] == '%' {
        *pos += 1;
        val /= 100.0;
    }
    Some(val)
}

/// Native zero-dependency HTTPS POST using Windows WinHTTP (Schannel TLS 1.3)
pub fn winhttp_post_json(
    host: &str,
    path: &str,
    headers: &[(&str, &str)],
    body_json: &str,
) -> Result<(u32, String), String> {
    unsafe {
        let session = WinHttpOpen(
            w!("MeNotch-rs/0.2"),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        );
        if session.is_null() {
            return Err("Không khởi tạo được WinHTTP".into());
        }
        let h_host = HSTRING::from(host);
        let conn = WinHttpConnect(session, &h_host, 443, 0);
        if conn.is_null() {
            let _ = WinHttpCloseHandle(session);
            return Err(format!("Không kết nối được tới {host}"));
        }
        let h_path = HSTRING::from(path);
        let req = WinHttpOpenRequest(
            conn,
            w!("POST"),
            &h_path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err("Không tạo được HTTP request".into());
        }

        let mut hdr_block = String::from("Content-Type: application/json\r\n");
        for (k, v) in headers {
            hdr_block.push_str(k);
            hdr_block.push_str(": ");
            hdr_block.push_str(v);
            hdr_block.push_str("\r\n");
        }
        let hdr_wide: Vec<u16> = hdr_block.encode_utf16().collect();
        let body_bytes = body_json.as_bytes();

        let sent = WinHttpSendRequest(
            req,
            Some(&hdr_wide),
            Some(body_bytes.as_ptr() as *const _),
            body_bytes.len() as u32,
            body_bytes.len() as u32,
            0,
        );
        if sent.is_err() || WinHttpReceiveResponse(req, std::ptr::null_mut()).is_err() {
            let _ = WinHttpCloseHandle(req);
            let _ = WinHttpCloseHandle(conn);
            let _ = WinHttpCloseHandle(session);
            return Err("Lỗi mạng hoặc không thể gửi yêu cầu tới AI API".into());
        }

        let mut status: u32 = 0;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some(&mut status as *mut u32 as *mut _),
            &mut status_len,
            std::ptr::null_mut(),
        );

        let mut response_bytes = Vec::new();
        loop {
            let mut avail = 0u32;
            if WinHttpQueryDataAvailable(req, &mut avail).is_err() || avail == 0 {
                break;
            }
            let chunk_len = avail.min(32768) as usize;
            let mut buf = vec![0u8; chunk_len];
            let mut read = 0u32;
            if WinHttpReadData(req, buf.as_mut_ptr() as *mut _, chunk_len as u32, &mut read).is_err()
                || read == 0
            {
                break;
            }
            response_bytes.extend_from_slice(&buf[..read as usize]);
        }

        let _ = WinHttpCloseHandle(req);
        let _ = WinHttpCloseHandle(conn);
        let _ = WinHttpCloseHandle(session);

        Ok((status, String::from_utf8_lossy(&response_bytes).to_string()))
    }
}

fn dispatch_ai_request(req: &AiRequest) -> Result<String, String> {
    if req.api_key.trim().is_empty() {
        return Err(format!(
            "Chưa có API Key cho {}. Hãy dán key vào Cài đặt → AI Hub.",
            req.provider.to_uppercase()
        ));
    }

    match req.provider.as_str() {
        "gemini" => {
            let contents: Vec<Value> = req
                .history
                .iter()
                .rev()
                .take(12)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .map(|m| {
                    json!({
                        "role": if m.role == "assistant" { "model" } else { "user" },
                        "parts": [{ "text": m.content }]
                    })
                })
                .collect();
            let payload = json!({
                "systemInstruction": {
                    "parts": [{ "text": "Bạn là Mẻ, trợ lý AI gọn nhẹ tích hợp trên MeNotch. Trả lời ngắn gọn, rõ ràng bằng tiếng Việt trừ khi người dùng dùng ngôn ngữ khác." }]
                },
                "contents": contents
            });
            // Try primary Gemini 3.5 Flash-Lite first; auto-fallback only if endpoint returns 404 model-not-found
            let candidates = [
                req.model_id.as_str(),
                "gemini-3.1-flash-lite-preview",
                "gemini-2.5-flash-lite",
                "gemini-2.5-flash",
            ];
            let mut last_err = String::from("Không nhận được phản hồi từ Gemini.");
            for (idx, model_name) in candidates.iter().enumerate() {
                if idx > 0 && *model_name == req.model_id.as_str() {
                    continue;
                }
                let path = format!(
                    "/v1beta/models/{model_name}:generateContent?key={}",
                    req.api_key.trim()
                );
                let (code, body) = winhttp_post_json(
                    "generativelanguage.googleapis.com",
                    &path,
                    &[],
                    &payload.to_string(),
                )?;
                let parsed: Value = serde_json::from_str(&body)
                    .map_err(|_| format!("Phản hồi HTTP {code} không hợp lệ"))?;
                if code == 404 && idx + 1 < candidates.len() {
                    last_err = format!("Model {model_name} không khả dụng (404)");
                    continue;
                }
                if code >= 400 {
                    let err_msg = parsed["error"]["message"]
                        .as_str()
                        .unwrap_or("API key không hợp lệ hoặc hết quota");
                    return Err(format!("Gemini lỗi ({code}): {err_msg}"));
                }
                let text = parsed["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if text.is_empty() {
                    return Err("Gemini không trả về nội dung văn bản.".into());
                }
                return Ok(text);
            }
            Err(last_err)
        }
        "claude" => {
            let msgs: Vec<Value> = req
                .history
                .iter()
                .rev()
                .take(12)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .map(|m| json!({ "role": m.role, "content": m.content }))
                .collect();
            let payload = json!({
                "model": req.model_id,
                "max_tokens": 1024,
                "system": "Bạn là Mẻ, trợ lý AI gọn nhẹ trên MeNotch. Trả lời súc tích, rõ ràng.",
                "messages": msgs
            });
            let (code, body) = winhttp_post_json(
                "api.anthropic.com",
                "/v1/messages",
                &[
                    ("x-api-key", req.api_key.trim()),
                    ("anthropic-version", "2023-06-01"),
                ],
                &payload.to_string(),
            )?;
            let parsed: Value = serde_json::from_str(&body)
                .map_err(|_| format!("Phản hồi HTTP {code} không hợp lệ"))?;
            if code >= 400 {
                let err = parsed["error"]["message"].as_str().unwrap_or("Lỗi Anthropic API");
                return Err(format!("Claude lỗi ({code}): {err}"));
            }
            let text = parsed["content"][0]["text"].as_str().unwrap_or("").trim().to_string();
            if text.is_empty() { Err("Claude trả về rỗng.".into()) } else { Ok(text) }
        }
        _ => {
            // OpenAI & Groq compatible endpoints
            let (host, path) = if req.provider == "groq" {
                ("api.groq.com", "/openai/v1/chat/completions")
            } else {
                ("api.openai.com", "/v1/chat/completions")
            };
            let mut msgs = vec![json!({
                "role": "system",
                "content": "Bạn là Mẻ, trợ lý AI gọn nhẹ trên MeNotch. Trả lời ngắn gọn, rõ ràng."
            })];
            for m in req.history.iter().rev().take(12).collect::<Vec<_>>().into_iter().rev() {
                msgs.push(json!({ "role": m.role, "content": m.content }));
            }
            let payload = json!({
                "model": req.model_id,
                "messages": msgs
            });
            let auth = format!("Bearer {}", req.api_key.trim());
            let (code, body) = winhttp_post_json(
                host,
                path,
                &[("Authorization", &auth)],
                &payload.to_string(),
            )?;
            let parsed: Value = serde_json::from_str(&body)
                .map_err(|_| format!("Phản hồi HTTP {code} không hợp lệ"))?;
            if code >= 400 {
                let err = parsed["error"]["message"].as_str().unwrap_or("API key lỗi hoặc hết hạn mức");
                return Err(format!("API lỗi ({code}): {err}"));
            }
            let text = parsed["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .trim()
                .to_string();
            if text.is_empty() { Err("Model không trả về nội dung.".into()) } else { Ok(text) }
        }
    }
}

impl AiChatService {
    pub fn start(notify_hwnd_raw: isize, notify_msg: u32) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<AiRequest>();
        let (resp_tx, resp_rx) = mpsc::channel::<AiResponse>();

        thread::Builder::new()
            .name("menotch-ai".into())
            .spawn(move || {
                while let Ok(req) = req_rx.recv() {
                    let reply = dispatch_ai_request(&req);
                    let _ = resp_tx.send(AiResponse {
                        thread_id: req.thread_id,
                        model_id: req.model_id,
                        reply,
                    });
                    unsafe {
                        let _ = PostMessageW(HWND(notify_hwnd_raw as *mut _), notify_msg, None, None);
                    }
                }
            })
            .ok();

        Self { req_tx, resp_rx }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_calc_evaluates_arithmetic() {
        assert_eq!(try_quick_calc("= 12 * 5 + 4"), Some("= 64".to_string()));
        assert_eq!(try_quick_calc("(100 - 20) / 4"), Some("= 20".to_string()));
        assert_eq!(try_quick_calc("20% of 450000"), Some("= 90000".to_string()));
        assert_eq!(try_quick_calc("100 usd to vnd"), Some("≈ 2,540,000 ₫".to_string()));
        assert_eq!(try_quick_calc("37 c to f"), Some("= 98.6 °F".to_string()));
        assert_eq!(try_quick_calc("hello world"), None);
    }

    #[test]
    fn gemini_models_only_3_5_flash_lite() {
        let gem: Vec<_> = AI_MODELS.iter().filter(|m| m.provider == "gemini").collect();
        assert_eq!(gem.len(), 1);
        assert_eq!(gem[0].id, "gemini-3.5-flash-lite");
        assert_eq!(gem[0].label, "Gemini 3.5 Flash-Lite");
    }
}
