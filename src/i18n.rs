use crate::config::AppLanguage;
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Translates any UI string from the canonical Vietnamese source text into the active `AppLanguage`.
/// - Returns `Cow::Borrowed(text)` in O(1) with zero allocation for `AppLanguage::Vi`.
/// - Uses an O(1) static dictionary for exact UI labels/sentences + structured pattern handlers
///   for dynamic formatted UI strings, leaving user-entered text (chat messages, songs, filenames)
///   completely untouched.
pub fn translate<'a>(lang: AppLanguage, text: &'a str) -> Cow<'a, str> {
    let Some(idx) = lang.idx() else {
        return Cow::Borrowed(text);
    };
    if text.is_empty() {
        return Cow::Borrowed(text);
    }
    if let Some(arr) = dict().get(text) {
        return Cow::Borrowed(arr[idx]);
    }
    if let Some(dyn_s) = translate_dynamic(lang, idx, text) {
        return Cow::Owned(dyn_s);
    }
    Cow::Borrowed(text)
}

/// System prompt for Mẻ AI tailored to the user's selected display language.
pub fn ai_system_prompt(lang: AppLanguage) -> &'static str {
    match lang {
        AppLanguage::Vi => "Bạn là Mẻ, trợ lý AI gọn nhẹ tích hợp trên MeNotch. Trả lời ngắn gọn, rõ ràng bằng tiếng Việt trừ khi người dùng dùng ngôn ngữ khác.",
        AppLanguage::En => "You are Me, a lightweight AI assistant built into MeNotch. Reply concisely and clearly in English unless the user writes in another language.",
        AppLanguage::Ja => "あなたはMeNotchに内蔵された軽量AIアシスタント「Me」です。ユーザーが別の言語を使わない限り、簡潔かつ分かりやすく日本語で答えてください。",
        AppLanguage::Ko => "당신은 MeNotch에 내장된 가벼운 AI 비서 'Me'입니다. 사용자가 다른 언어를 쓰지 않는 한 간결하고 명확하게 한국어로 답하세요.",
        AppLanguage::Zh => "你是内置在 MeNotch 中的轻量 AI 助手「Me」。除非用户使用其他语言，否则请用简洁清晰的简体中文回答。",
    }
}

fn translate_dynamic(lang: AppLanguage, idx: usize, s: &str) -> Option<String> {
    // 1. Weekday + date ("Thứ 2, 29/12", "CN, 29/12")
    for (vi_wd, trans) in [
        ("Thứ 2, ", ["Mon, ", "月 ", "월, ", "周一 "]),
        ("Thứ 3, ", ["Tue, ", "火 ", "화, ", "周二 "]),
        ("Thứ 4, ", ["Wed, ", "水 ", "수, ", "周三 "]),
        ("Thứ 5, ", ["Thu, ", "木 ", "목, ", "周四 "]),
        ("Thứ 6, ", ["Fri, ", "金 ", "금, ", "周五 "]),
        ("Thứ 7, ", ["Sat, ", "土 ", "토, ", "周六 "]),
        ("CN, ", ["Sun, ", "日 ", "일, ", "周日 "]),
    ] {
        if let Some(rest) = s.strip_prefix(vi_wd) {
            return Some(format!("{}{}", trans[idx], rest));
        }
    }

    // 2. Month header ("Thg 12, 2026")
    if let Some(rest) = s.strip_prefix("Thg ") {
        if let Some((m_str, y_str)) = rest.split_once(", ") {
            if let Ok(m) = m_str.trim().parse::<usize>() {
                if (1..=12).contains(&m) {
                    const EN_M: [&str; 12] = [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
                        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
                    ];
                    return Some(match lang {
                        AppLanguage::En => format!("{} {}", EN_M[m - 1], y_str),
                        AppLanguage::Ja => format!("{}年{}月", y_str, m),
                        AppLanguage::Ko => format!("{}년 {}월", y_str, m),
                        AppLanguage::Zh => format!("{}年{}月", y_str, m),
                        AppLanguage::Vi => s.to_string(),
                    });
                }
            }
        }
    }

    // 2b. Snip copied image toast ("Đã chép ảnh 640×480 vào Clipboard")
    if let Some(rest) = s.strip_prefix("Đã chép ảnh ") {
        if let Some(dims) = rest.strip_suffix(" vào Clipboard") {
            return Some(match lang {
                AppLanguage::En => format!("Copied {dims} image to Clipboard"),
                AppLanguage::Ja => format!("画像({dims})をコピーしました"),
                AppLanguage::Ko => format!("{dims} 이미지를 클립보드에 복사함"),
                AppLanguage::Zh => format!("已复制 {dims} 图片到剪贴板"),
                AppLanguage::Vi => s.to_string(),
            });
        }
    }

    // 3. Settings slider & dimension labels
    for (prefix, trans) in [
        ("Cường độ ánh sáng đáy: ", ["Bottom Glow Intensity: ", "ボトム発光強度: ", "하단 글로우 강도: ", "底部光晕强度："]),
        ("Độ rõ hình nền App: ", ["App Wallpaper Clarity: ", "背景の不透明度: ", "앱 배경 선명도: ", "应用壁纸清晰度："]),
        ("Cỡ linh vật: ", ["Mascot Size: ", "マスコットサイズ: ", "마스코트 크기: ", "吉祥物大小："]),
        ("Phát sáng Mẻ: ", ["Mascot Glow: ", "マスコット発光: ", "마스코트 발광: ", "吉祥物发光："]),
        ("Hào quang ", ["Glow ", "グロー ", "글로우 ", "光晕 "]),
        ("Rộng Pill: ", ["Pill Width: ", "ピル幅: ", "알약 너비: ", "药丸宽度："]),
        ("Rộng mở: ", ["Expanded Width: ", "展開時の幅: ", "확장 너비: ", "展开宽度："]),
        ("Cao mở: ", ["Expanded Height: ", "展開時の高さ: ", "확장 높이: ", "展开高度："]),
        ("Tốc độ: ", ["Speed: ", "速度: ", "속도: ", "速度："]),
        ("Hôm nay (", ["Today (", "今日 (", "오늘 (", "今天 ("]),
        ("Ngày ", ["Date ", "日付 ", "날짜 ", "日期 "]),
        ("Âm lượng từng ứng dụng (", ["Per-App Volume (", "アプリ別音量 (", "앱별 볼륨 (", "分应用音量 ("]),
        ("Tự hủy (", ["TTL (", "自動削除 (", "자동 삭제 (", "定时销毁 ("]),
        ("Đang chạy: ", ["Running: ", "実行中: ", "실행 중: ", "正在运行："]),
        ("Đang đếm  ", ["Counting  ", "計測中  ", "카운트 중  ", "计时中  "]),
        ("Dừng ", ["Stop ", "停止 ", "중지 ", "停止 "]),
        ("Tính nhanh  ", ["Quick Calc  ", "クイック計算  ", "빠른 계산  ", "快捷计算  "]),
        ("Nhắc việc  ·  ", ["Reminder  ·  ", "リマインダー  ·  ", "알림  ·  ", "任务提醒  ·  "]),
        ("Nhắc lại lúc ", ["Snoozed until ", "スヌーズ: ", "다시 알림: ", "稍后提醒："]),
        ("Đã lưu & chép ", ["Saved & copied ", "保存・コピー済み ", "저장 및 복사됨 ", "已保存并复制 "]),
        ("Đã chép ", ["Copied ", "コピー済み ", "복사됨 ", "已复制 "]),
        ("✓ Đã lưu ", ["✓ Saved ", "✓ 保存済み ", "✓ 저장됨 ", "✓ 已保存 "]),
        ("Lỗi quay/chụp: ", ["Capture error: ", "録画/撮影エラー: ", "캡처 오류: ", "录屏/截图错误："]),
        ("Theo chủ đề (", ["Theme Auto (", "テーマ連動 (", "테마 자동 (", "跟随主题 ("]),
        ("Tùy chỉnh (", ["Custom (", "カスタム (", "사용자 지정 (", "自定义 ("]),
        ("Xanh (", ["Sky (", "ブルー (", "스카이 (", "蓝色 ("]),
        ("Hồng (", ["Rose (", "ピンク (", "핑크 (", "粉色 ("]),
        ("Tím (", ["Violet (", "パープル (", "퍼플 (", "紫色 ("]),
        ("Vàng (", ["Amber (", "イエロー (", "옐로우 (", "黄色 ("]),
        ("Lục (", ["Emerald (", "グリーン (", "그린 (", "绿色 ("]),
        ("Trắng (", ["White (", "ホワイト (", "화이트 (", "白色 ("]),
        ("Đã dán & mã hóa DPAPI khóa ", ["Pasted & DPAPI-encrypted key: ", "DPAPI暗号化・保存完了: ", "DPAPI 암호화 저장 완료: ", "已粘贴并 DPAPI 加密保存密钥："]),
        ("Đã mã hóa DPAPI khóa ", ["DPAPI-encrypted key: ", "DPAPI暗号化完了: ", "DPAPI 암호화 완료: ", "已 DPAPI 加密保存密钥："]),
        ("Bấm 'Hiện tin' để xem nội dung từ ", ["Click 'Show' to view message from ", "「表示」で次のメッセージを確認: ", "'보기'를 눌러 다음 메시지 확인: ", "点击“显示”查看来自此应用的消息："]),
        ("Chưa có API Key cho ", ["No API key for ", "APIキー未設定: ", "API 키가 없습니다: ", "尚未配置 API 密钥："]),
    ] {
        if let Some(rest) = s.strip_prefix(prefix) {
            return Some(format!("{}{}", trans[idx], rest));
        }
    }

    // 4. Saved API key masked line: "✓ Đã lưu: AIza••••1234   (Ctrl+V để thay thế)"
    if let Some(rest) = s.strip_prefix("✓ Đã lưu: ") {
        if let Some((masked, _)) = rest.split_once("   (Ctrl+V") {
            let tail = [
                "   (Ctrl+V to replace)",
                "   (Ctrl+Vで置換)",
                "   (Ctrl+V로 교체)",
                "   (按 Ctrl+V 替换)",
            ][idx];
            let head = ["✓ Saved: ", "✓ 保存済み: ", "✓ 저장됨: ", "✓ 已保存："][idx];
            return Some(format!("{head}{masked}{tail}"));
        }
    }

    // 5. Sidebar footer & compact stats: "Pin 85% · CPU 12%" / "Loa 60% · Pin 85%"
    if let Some(rest) = s.strip_prefix("Pin ") {
        if let Some((bat, after)) = rest.split_once(" · CPU ") {
            let lbl = ["Bat ", "電池 ", "배터리 ", "电量 "][idx];
            return Some(format!("{lbl}{bat} · CPU {after}"));
        }
        if let Some((pct, _)) = rest.strip_prefix("yếu (").and_then(|r| r.split_once("%)")) {
            return Some(match lang {
                AppLanguage::En => format!("Low battery ({pct}%) — Plug in charger"),
                AppLanguage::Ja => format!("バッテリー残量低下 ({pct}%) — 充電してください"),
                AppLanguage::Ko => format!("배터리 부족 ({pct}%) — 충전기를 연결하세요"),
                AppLanguage::Zh => format!("电量过低 ({pct}%) — 请立即连接电源"),
                AppLanguage::Vi => s.to_string(),
            });
        }
    }
    if let Some(rest) = s.strip_prefix("Loa ") {
        if let Some((vol, bat)) = rest.split_once(" · Pin ") {
            let (v_lbl, b_lbl) = [
                ("Vol ", " · Bat "),
                ("音量 ", " · 電池 "),
                ("볼륨 ", " · 배터리 "),
                ("音量 ", " · 电量 "),
            ][idx];
            return Some(format!("{v_lbl}{vol}{b_lbl}{bat}"));
        }
    }

    // 6. Audio summary banner in Settings:
    // "Loa hệ thống: {}% ({})   ·   Micro: {}% ({})   ·   WASAPI: {} phiên hoạt động"
    if let Some(rest) = s.strip_prefix("Loa hệ thống: ") {
        if let Some((spk_part, after_mic)) = rest.split_once("   ·   Micro: ") {
            if let Some((mic_part, wasapi_part)) = after_mic.split_once("   ·   WASAPI: ") {
                let count = wasapi_part.split_whitespace().next().unwrap_or("0");
                let tr_state = |p: &str| {
                    p.replace("Đang bật", ["On", "オン", "켜짐", "开启"][idx])
                        .replace("Đang tắt", ["Muted", "ミュート", "음소거", "静音"][idx])
                };
                let spk_t = tr_state(spk_part);
                let mic_t = tr_state(mic_part);
                return Some(match lang {
                    AppLanguage::En => format!("System Audio: {spk_t}   ·   Mic: {mic_t}   ·   WASAPI: {count} active"),
                    AppLanguage::Ja => format!("システム音量: {spk_t}   ·   マイク: {mic_t}   ·   WASAPI: {count} 件稼働中"),
                    AppLanguage::Ko => format!("시스템 오디오: {spk_t}   ·   마이크: {mic_t}   ·   WASAPI: {count}개 활성"),
                    AppLanguage::Zh => format!("系统音量：{spk_t}   ·   麦克风：{mic_t}   ·   WASAPI：{count} 个活跃会话"),
                    AppLanguage::Vi => s.to_string(),
                });
            }
        }
    }

    // 7. RAM usage & resize HUD & relative times & TTL countdown
    if let Some(num) = s.strip_suffix(" GB đã dùng") {
        let suf = [" GB used", " GB 使用中", " GB 사용됨", " GB 已用"][idx];
        return Some(format!("{num}{suf}"));
    }
    if let Some((dims, _)) = s.split_once(" · Nháy đúp viền để đặt lại") {
        let suf = [
            " · Double-click edge to reset",
            " · 枠をダブルクリックでリセット",
            " · 테두리 더블클릭으로 초기화",
            " · 双击边缘重置尺寸",
        ][idx];
        return Some(format!("{dims}{suf}"));
    }
    if let Some(rest) = s.strip_prefix("Còn ") {
        if let Some(mins) = rest.strip_suffix('p') {
            return Some(match lang {
                AppLanguage::En => format!("{mins}m left"),
                AppLanguage::Ja => format!("残り{mins}分"),
                AppLanguage::Ko => format!("{mins}분 남음"),
                AppLanguage::Zh => format!("剩余 {mins} 分钟"),
                AppLanguage::Vi => s.to_string(),
            });
        }
    }
    if let Some(n) = s.strip_suffix("p trước") {
        let suf = ["m ago", "分前", "분 전", "分钟前"][idx];
        return Some(format!("{n}{suf}"));
    }
    if let Some(n) = s.strip_suffix("g trước") {
        let suf = ["h ago", "時間前", "시간 전", "小时前"][idx];
        return Some(format!("{n}{suf}"));
    }
    if let Some(n) = s.strip_suffix("n trước") {
        let suf = ["d ago", "日前", "일 전", "天前"][idx];
        return Some(format!("{n}{suf}"));
    }
    if let Some(n) = s.strip_suffix(" bước chuyển hướng") {
        let suf = [" redirect hops", " 件のリダイレクト", "단계 리디렉션", " 次重定向跳转"][idx];
        return Some(format!("{n}{suf}"));
    }
    if let Some(rest) = s.strip_prefix("Đang quét AI Agent (") {
        if let Some(n) = rest.strip_suffix(" đang chạy)") {
            return Some(match lang {
                AppLanguage::En => format!("Scanning AI Agents ({n} active)"),
                AppLanguage::Ja => format!("AIエージェントをスキャン ({n} 件実行中)"),
                AppLanguage::Ko => format!("AI 에이전트 스캔 중 ({n}개 실행 중)"),
                AppLanguage::Zh => format!("正在扫描 AI Agent（{n} 个运行中）"),
                AppLanguage::Vi => s.to_string(),
            });
        }
    }
    if let Some(rest) = s.strip_prefix("Đã thêm ") {
        if let Some(n) = rest.strip_suffix(" tệp vào Shelf") {
            return Some(match lang {
                AppLanguage::En => format!("Added {n} file(s) to Shelf"),
                AppLanguage::Ja => format!("Shelfに{n}件追加しました"),
                AppLanguage::Ko => format!("Shelf에 {n}개 파일 추가됨"),
                AppLanguage::Zh => format!("已添加 {n} 个文件到暂存架"),
                AppLanguage::Vi => s.to_string(),
            });
        }
    }
    if let Some(rest) = s.strip_prefix("RAM gần đầy (") {
        return Some(match lang {
            AppLanguage::En => format!("RAM nearly full ({rest}"),
            AppLanguage::Ja => format!("メモリ残量わずか ({rest}"),
            AppLanguage::Ko => format!("RAM 거의 가득 참 ({rest}"),
            AppLanguage::Zh => format!("内存即将耗尽（{rest}"),
            AppLanguage::Vi => s.to_string(),
        });
    }

    // 8. Summary pill: "1 thông báo · 2 việc · 1 Agent"
    if s.contains(" thông báo · ") && s.contains(" việc · ") {
        let out = match lang {
            AppLanguage::En => s.replace(" thông báo · ", " alerts · ").replace(" việc · ", " tasks · "),
            AppLanguage::Ja => s.replace(" thông báo · ", " 通知 · ").replace(" việc · ", " タスク · "),
            AppLanguage::Ko => s.replace(" thông báo · ", " 알림 · ").replace(" việc · ", " 할 일 · "),
            AppLanguage::Zh => s.replace(" thông báo · ", " 通知 · ").replace(" việc · ", " 任务 · "),
            AppLanguage::Vi => s.to_string(),
        };
        return Some(out);
    }

    // 9. PID status lines
    if s.starts_with("PID ") && s.contains(" MB RAM · ") {
        let out = match lang {
            AppLanguage::En => s.replace(" · Chạy ", " · Up ").replace("p · ", "m · "),
            AppLanguage::Ja => s.replace(" · Chạy ", " · 稼働 ").replace("p · ", "分 · "),
            AppLanguage::Ko => s.replace(" · Chạy ", " · 실행 ").replace("p · ", "분 · "),
            AppLanguage::Zh => s.replace(" · Chạy ", " · 运行 ").replace("p · ", "分钟 · "),
            AppLanguage::Vi => s.to_string(),
        };
        return Some(out);
    }

    // 10. Custom web quick links / Notification badge count "Thông báo (3)"
    if let Some(rest) = s.strip_prefix("Thông báo (") {
        let lbl = ["Alerts (", "通知 (", "알림 (", "通知 ("][idx];
        return Some(format!("{lbl}{rest}"));
    }

    None
}

fn dict() -> &'static HashMap<&'static str, [&'static str; 4]> {
    static MAP: OnceLock<HashMap<&'static str, [&'static str; 4]>> = OnceLock::new();
    MAP.get_or_init(|| {
        // Order: [English, Japanese, Korean, Simplified Chinese]
        let entries: &[(&'static str, [&'static str; 4])] = &[
            // ── Tabs & NavBar ─────────────────────────────────────────────────
            ("Nhạc", ["Music", "音楽", "음악", "音乐"]),
            ("Widget", ["Widgets", "ウィジェット", "위젯", "小组件"]),
            ("Pomo", ["Focus", "集中", "집중", "专注"]),
            ("Lịch", ["Tasks", "予定", "일정", "日程"]),
            ("AI", ["AI", "AI", "AI", "AI"]),
            ("Tiện ích", ["Tools", "ツール", "도구", "工具"]),
            ("Âm thanh", ["Audio", "音量", "오디오", "音频"]),
            ("Thông báo", ["Alerts", "通知", "알림", "通知"]),
            ("T.báo", ["Alerts", "通知", "알림", "通知"]),
            ("Shelf", ["Shelf", "シェルフ", "선반", "暂存架"]),
            ("Laptop", ["Laptop", "PC状態", "노트북", "设备"]),
            ("Bảo mật", ["Vault", "保護", "보안", "安全"]),
            ("Studio", ["Studio", "録画", "스튜디오", "录制"]),
            ("AI Agent", ["Agents", "エージェント", "에이전트", "智能体"]),
            ("Cài đặt", ["Settings", "設定", "설정", "设置"]),

            // ── Tab Descriptions (Settings → Pinned Tabs) ─────────────────────
            ("Phát nhạc kiểu Nusa, ảnh bìa, lời đồng bộ & thanh tua", [
                "Nusa-style player, album art, synced lyrics & seek bar",
                "カバーアート・同期歌詞・シークバー付き音楽プレーヤー",
                "앨범 아트, 동기화 가사 및 탐색 바 음악 플레이어",
                "音乐控制、专辑封面、同步卡拉OK歌词与进度条",
            ]),
            ("Chat AI đa model, lịch sử & tính toán tức thì", [
                "Multi-model AI chat, history & instant quick math",
                "マルチモデルAIチャット・履歴・即時計算",
                "멀티 모델 AI 채팅, 기록 및 즉시 계산기",
                "多模型 AI 对话、历史记录与即时计算",
            ]),
            ("Thông báo đa nguồn (Zalo, Lark, Messenger, Laptop)", [
                "Multi-source alerts (Zalo, Lark, Messenger, Laptop)",
                "マルチソース通知（Zalo・Lark・Messenger・システム）",
                "다중 소스 알림 (Zalo, Lark, Messenger, 노트북)",
                "多来源通知聚合（Zalo、飞书、Messenger、系统）",
            ]),
            ("Loa, Micro & trộn âm lượng từng ứng dụng (WASAPI)", [
                "Speaker, Mic & per-app WASAPI volume mixer",
                "スピーカー・マイク・アプリ別WASAPI音量ミキサー",
                "스피커, 마이크 및 앱별 WASAPI 볼륨 믹서",
                "扬声器、麦克风与分应用 WASAPI 音量混音",
            ]),
            ("Thời tiết trực tiếp, CPU/RAM, Pin Laptop & Tốc độ mạng", [
                "Live weather, CPU/RAM, laptop battery & network speed",
                "リアルタイム天気・CPU/RAM・バッテリー・通信速度",
                "실시간 날씨, CPU/RAM, 배터리 및 네트워크 속도",
                "实时天气、CPU/内存、笔记本电量与网速监控",
            ]),
            ("Lịch tháng ô vuông & Công việc theo ngày", [
                "Monthly grid calendar & scheduled daily tasks",
                "月間カレンダーと日別タスクリマインダー",
                "월간 격자 캘린더 및 일별 할 일 알림",
                "方形月历与每日待办定时提醒",
            ]),
            ("Kéo thả tệp tạm, gửi QR LAN & lịch sử Clipboard", [
                "Temporary drag-and-drop file shelf, LAN QR & clipboard",
                "ファイル一時置き場・LAN QR転送・クリップボード履歴",
                "임시 파일 선반, LAN QR 전송 및 클립보드 기록",
                "临时文件拖放架、局域网扫码传文件与剪贴板历史",
            ]),
            ("Pomodoro vòng tròn, Uống nước & Hẹn giờ nhanh", [
                "Circular Pomodoro, hydration tracker & quick timer",
                "ポモドーロタイマー・水分補給・クイックタイマー",
                "원형 뽀모도로, 수분 섭취 및 빠른 타이머",
                "圆形番茄钟、喝水打卡与快捷倒计时",
            ]),
            ("Mic nhanh, Giữ sáng, Âm nền tập trung & Cài đặt nhanh", [
                "Quick mic, Keep Awake, chill ambient audio & toggles",
                "マイク切替・スリープ防止・環境音・クイック設定",
                "빠른 마이크, 화면 유지, 배경음 및 빠른 설정",
                "快捷静音、防休眠、白噪音背景音与快捷开关",
            ]),
            ("Kho OTP 2FA, Kiểm dịch Link & Tự hủy TTL", [
                "Offline 2FA OTP vault, link triage & TTL scratchpad",
                "オフライン2FA・リンク検査・自動削除メモ",
                "오프라인 2FA OTP, 링크 검사 및 TTL 메모",
                "本地 2FA 验证码库、安全链接检测与阅后即焚便签",
            ]),
            ("Quay/Chụp MP4+PNG, Nhắc chữ, QR LAN & Tua 60s", [
                "MP4/PNG capture, teleprompter, LAN QR & 60s audio lens",
                "録画/スクショ・テレプロンプター・QR転送・60秒再生",
                "MP4/PNG 캡처, 텔레프롬프터, LAN QR 및 60초 되감기",
                "MP4/PNG 录屏截图、提词器、扫码传文件与音频回听",
            ]),
            ("Theo dõi các AI Agent đang chạy (Antigravity, Codex, Claude)", [
                "Monitor live AI coding agents (Antigravity, Codex, Claude)",
                "実行中のAIコーディングエージェントを監視",
                "실행 중인 AI 코딩 에이전트 실시간 모니터링",
                "实时监控运行中的 AI 编程助手（Antigravity、Codex、Claude）",
            ]),
            ("Smart OCR, Hút màu, Khóa máy, Ghi chú & Mở nhanh", [
                "Smart OCR, Color Picker, Lock PC, quick notes & launcher",
                "Smart OCR・スポイト・画面ロック・メモ・ランチャー",
                "스마트 OCR, 색상 추출, PC 잠금, 메모 및 빠른 실행",
                "智能 OCR 识字、屏幕取色器、锁屏、便签与快捷启动",
            ]),

            // ── Settings Sidebar & Chrome ─────────────────────────────────────
            ("MeNotch — Trung tâm Cài đặt", [
                "MeNotch — Control Center",
                "MeNotch — コントロールセンター",
                "MeNotch — 설정 센터",
                "MeNotch — 控制中心",
            ]),
            ("MeNotch Settings", ["MeNotch Settings", "MeNotch 設定", "MeNotch 설정", "MeNotch 设置"]),
            ("Linh vật Mẻ · v1.1.0", ["Me Mascot · v1.1.0", "マスコット Me · v1.1.0", "마스코트 Me · v1.1.0", "吉祥物 Me · v1.1.0"]),
            ("Ngôn ngữ", ["Language", "言語", "언어", "语言"]),
            ("NOTCH & HIỂN THỊ", ["NOTCH & DISPLAY", "ノッチと表示", "노치 및 표시", "灵动岛与显示"]),
            ("THÔNG BÁO & ÂM THANH", ["ALERTS & AUDIO", "通知とサウンド", "알림 및 오디오", "通知与音频"]),
            ("AI & CÔNG CỤ", ["AI & TOOLS", "AIとツール", "AI 및 도구", "AI 与工具"]),
            ("BẢO MẬT & HỆ THỐNG", ["PRIVACY & SYSTEM", "プライバシーとシステム", "보안 및 시스템", "隐私与系统"]),
            ("Màu sắc & Hào quang", ["Colors & Aura", "カラーと発光", "색상 및 오라", "配色与光晕"]),
            ("Kiểu dáng & Kích thước", ["Shape & Size", "形状とサイズ", "모양 및 크기", "外观与尺寸"]),
            ("Linh vật Mẻ", ["Me Mascot", "マスコット Me", "마스코트 Me", "吉祥物 Me"]),
            ("Ghim tab lên Notch", ["Pinned Tabs", "タブのピン留め", "고정 탭 관리", "固定标签页"]),
            ("Thông báo đa nguồn", ["Multi-Source Alerts", "マルチ通知設定", "다중 소스 알림", "多来源通知"]),
            ("Loa, Mic & Âm nền", ["Audio & Ambient", "音量と環境音", "오디오 및 배경음", "音频与背景音"]),
            ("Chat AI & API Keys", ["AI Chat & API Keys", "AIチャットとAPIキー", "AI 채팅 및 API 키", "AI 对话与密钥"]),
            ("Quay / Chụp màn hình", ["Screen Capture", "録画・スクリーンショット", "화면 녹화 및 캡처", "录屏与截图"]),
            ("AI Coding Agents", ["AI Coding Agents", "AIコーディング監視", "AI 코딩 에이전트", "AI 编程助手"]),
            ("Bảo mật & Hiệu năng", ["Privacy & System", "保護とシステム", "보안 및 시스템", "安全与系统"]),
            ("Giới thiệu & Phím tắt", ["About & Shortcuts", "情報とショートカット", "정보 및 단축키", "关于与快捷键"]),
            ("Tối", ["Dark", "ダーク", "다크", "深色"]),
            ("Sáng", ["Light", "ライト", "라이트", "浅色"]),
            ("Thoát MeNotch", ["Quit MeNotch", "MeNotchを終了", "MeNotch 종료", "退出 MeNotch"]),
            ("Hệ thống", ["System", "システム", "시스템", "系统"]),

            // ── Settings: Colors & Background ─────────────────────────────────
            ("Màu sắc & Hào quang đáy dâng", [
                "Colors & Bottom Ambient Glow",
                "カラーとボトムグロー発光",
                "색상 및 하단 오라 글로우",
                "配色方案与底部流光",
            ]),
            ("Chọn dải sáng nền dâng từ đáy Notch và cường độ hào quang theo phong cách riêng.", [
                "Customize the bottom-rising ambient glow palette and intensity.",
                "ノッチ下部から広がるアンビエント発光と強度をカスタマイズします。",
                "노치 하단에서 퍼지는 오라 색상과 밝기를 취향대로 설정하세요.",
                "自定义从底部升起的流光色彩方案与光晕强度。",
            ]),
            ("MeNotch · Xem trước trực tiếp", [
                "MeNotch · Live Preview",
                "MeNotch · ライブプレビュー",
                "MeNotch · 실시간 미리보기",
                "MeNotch · 实时预览",
            ]),
            ("Bộ màu thiết kế sẵn", ["Curated Color Presets", "プリセットカラー", "추천 색상 프리셋", "精选配色预设"]),
            ("Đen Tối Giản", ["Midnight Ink", "ミッドナイト", "미드나잇 잉크", "极简暗夜"]),
            ("Cực Quang Tím", ["Violet Aurora", "バイオレットオーロラ", "바이올렛 오로라", "极光紫"]),
            ("Đại Dương", ["Deep Ocean", "ディープオーシャン", "딥 오션", "深海蓝"]),
            ("Hoa Anh Đào", ["Sakura Bloom", "桜ピンク", "사쿠라 핑크", "樱花粉"]),
            ("Lá Bạc Hà", ["Mint Leaf", "ミントグリーン", "민트 리프", "薄荷绿"]),
            ("Hổ Phách", ["Warm Amber", "アンバーゴールド", "웜 앰버", "暖琥珀"]),
            ("Băng Bạc", ["Silver Frost", "シルバーフロスト", "실버 프로스트", "冰川银"]),
            ("Đỏ Neon", ["Neon Crimson", "ネオンレッド", "네온 레드", "霓虹红"]),
            ("Giao diện nền cho App (Notch & Cài đặt)", [
                "App Wallpaper (Notch & Settings)",
                "アプリの背景テーマ（ノッチ・設定）",
                "앱 배경 테마 (노치 및 설정)",
                "应用背景主题（灵动岛与设置）",
            ]),
            ("Đêm Mèo Mẻ", ["Me Aurora", "Me オーロラ", "Me 오로라", "猫咪极光"]),
            ("Nền Mẻ & cực quang tích hợp", ["Built-in Me cat & aurora art", "内蔵マスコットとオーロラ", "내장 마스코트와 오로라", "内置猫咪与极光背景"]),
            ("Nền đen obsidian chuẩn mực", ["Pure obsidian dark canvas", "純粋なオブシディアン黒", "깔끔한 옵시디언 다크", "纯粹黑曜石暗色底"]),
            ("Bầu Trời Sao", ["Starfield", "星空", "별빛 밤하늘", "璀璨星空"]),
            ("Tinh vân & sao lấp lánh GPU", ["GPU-rendered twinkling stars", "GPU描画のきらめく星空", "GPU 렌더링 반짝이는 별빛", "GPU 渲染闪烁星云"]),
            ("Sóng Cực Quang", ["Aurora Waves", "オーロラウェーブ", "오로라 웨이브", "极光波浪"]),
            ("Dải ánh sáng mềm đồng bộ màu", ["Soft accent-synced light waves", "テーマ連動の柔らかな光波", "테마 연동 부드러운 빛의 파동", "随主题色律动的柔光波"]),
            ("Lưới Cyber", ["Cyber Grid", "サイバーグリッド", "사이버 그리드", "赛博网格"]),
            ("Đường chân trời neon tối giản", ["Minimal neon horizon grid", "ミニマルなネオン地平線", "미니멀 네온 그리드", "极简霓虹地平线网格"]),
            ("Ảnh đã chọn", ["Custom Image", "カスタム画像", "사용자 이미지", "已选图片"]),
            ("Chọn ảnh từ máy...", ["Choose Image...", "画像を選択...", "이미지 선택...", "选择本地图片..."]),
            ("PNG / JPG / WEBP từ máy", ["Local PNG / JPG / WEBP file", "PC内のPNG/JPG/WEBP", "PC의 PNG/JPG/WEBP 파일", "本地 PNG / JPG / WEBP 图片"]),
            ("Hào quang động theo ảnh bìa nhạc", [
                "Dynamic Album Art Aura",
                "アルバムアート連動発光",
                "앨범 아트 연동 동적 오라",
                "跟随音乐封面动态染色",
            ]),
            ("Tự động trích xuất màu chủ đạo của bài hát đang phát để nhuộm ánh sáng đáy", [
                "Automatically tint the bottom glow using the playing track's artwork",
                "再生中のジャケット写真からメインカラーを自動抽出します",
                "재생 중인 음악의 커버 색상을 추출해 하단 빛에 적용합니다",
                "自动提取正在播放歌曲封面的主色调来渲染底部流光",
            ]),
            ("Đã cập nhật ảnh nền MeNotch", [
                "Updated MeNotch wallpaper",
                "MeNotchの壁紙を更新しました",
                "MeNotch 배경화면이 업데이트됨",
                "已更新 MeNotch 应用背景",
            ]),

            // ── Settings: Shape & Size ────────────────────────────────────────
            ("Phân biệt rõ rệt giữa Notch cổ điển dính cạnh trên có tai lõm và Viên thuốc nổi tách cạnh bo tròn 4 góc.", [
                "Choose between the top-glued Classic Notch with concave ears or the detached 4-corner Floating Pill.",
                "上端に密着するクラシックノッチと、4角が丸いフローティングピルを切り替えられます。",
                "상단에 밀착된 클래식 노치와 4면이 둥근 플로팅 알약 중 선택하세요.",
                "自由切换贴合屏幕顶部的经典刘海，或四角圆润的悬浮药丸样式。",
            ]),
            ("HÌNH DÁNG & KIỂU DÁNG", ["SHAPE & SILHOUETTE", "形状とスタイル", "형태 및 스타일", "外观与造型"]),
            ("Notch cổ điển", ["Classic Notch", "クラシックノッチ", "클래식 노치", "经典刘海"]),
            ("Dính cạnh trên, có tai lõm", ["Glued to top edge with concave ears", "上端密着・曲線イヤー付き", "상단 밀착 · 오목한 이어 곡선", "贴合顶部边缘 · 经典内凹弧角"]),
            ("Viên thuốc nổi", ["Floating Pill", "フローティングピル", "플로팅 알약", "悬浮药丸"]),
            ("Tách cạnh trên, bo tròn 4 góc", ["Detached capsule, 4 rounded corners", "上端から浮く・全角丸カプセル", "상단 분리 · 4면 둥근 캡슐", "脱离顶部边缘 · 四角全圆润"]),
            ("Cổ điển", ["Classic", "クラシック", "클래식", "经典"]),
            ("Khói", ["Smoky", "スモーク", "스모키", "烟熏"]),
            ("Kính mờ", ["Frosted", "すりガラス", "프로스트", "磨砂"]),
            ("Kính lỏng", ["Liquid", "リキッド", "리퀴드", "液态玻璃"]),
            ("MÀN HÌNH & VỊ TRÍ NEO", ["DISPLAY & ANCHOR POSITION", "ディスプレイと配置", "화면 및 고정 위치", "屏幕与停靠位置"]),
            ("Chính", ["Primary", "メイン", "기본", "主屏"]),
            ("Vị trí neo trên cạnh màn hình", ["Top Edge Anchor Position", "画面上端の固定位置", "화면 상단 고정 위치", "屏幕顶部停靠位置"]),
            ("Neo cạnh trên hoặc chọn Tự do để kéo thả viên thuốc khắp màn hình.", [
                "Anchor to the top edge or choose Free Drag to move the pill anywhere on screen.",
                "上端に固定するか、「自由移動」で画面の好きな場所へドラッグできます。",
                "상단에 고정하거나 '자유 이동'으로 화면 어디든 드래그하세요.",
                "停靠在屏幕顶部，或选择“自由拖动”将药丸移至屏幕任意位置。",
            ]),
            ("Neo Notch ở bên trái, chính giữa hoặc bên phải màn hình chính.", [
                "Anchor the Notch to the left, center, or right of the primary display.",
                "メイン画面の左・中央・右端にノッチを固定します。",
                "주 모니터의 왼쪽, 중앙 또는 오른쪽에 노치를 고정합니다.",
                "将灵动岛固定在主屏幕顶部左侧、居中或右侧。",
            ]),
            ("Trái", ["Left", "左", "왼쪽", "左侧"]),
            ("Giữa", ["Center", "中央", "가운데", "居中"]),
            ("Phải", ["Right", "右", "오른쪽", "右侧"]),
            ("Tự do · Kéo", ["Free Drag", "自由移動", "자유 이동", "自由拖动"]),
            ("Chế độ Tự do · Kéo thả khắp màn hình", [
                "Free Mode · Drag Anywhere on Screen",
                "自由モード · 画面の好きな場所へ移動",
                "자유 모드 · 화면 어디든 드래그",
                "自由模式 · 全屏任意拖动",
            ]),
            ("ĐẶC BIỆT", ["FEATURED", "注目", "특별", "特色"]),
            ("ĐANG BẬT", ["ACTIVE", "有効", "활성", "已开启"]),
            ("Bật Tự do", ["Enable Free", "自由にする", "자유 켜기", "开启自由"]),
            ("Bỏ neo cạnh trên · Tắt thu gọn sợi chỉ · Kéo từ viên thuốc hoặc Header khi mở.", [
                "Detached from top edge · Sliver off · Drag from pill or expanded header.",
                "上端固定を解除・極細収納オフ・ピルまたは展開ヘッダーをドラッグ。",
                "상단 고정 해제 · 얇은 줄 축소 끔 · 알약이나 헤더를 끌어 이동.",
                "解除顶部停靠 · 关闭细线收纳 · 可直接拖动药丸或展开标题栏。",
            ]),
            ("Đang bật Tự do: Nhấn giữ kéo khắp màn hình · Click để mở · Đã tắt thu gọn sợi chỉ.", [
                "Free Drag active: Hold & drag anywhere · Click to expand · Sliver auto-shrink disabled.",
                "自由移動オン：長押しで移動・クリックで展開・極細収納は無効です。",
                "자유 이동 활성: 길게 끌어 이동 · 클릭해 펼치기 · 얇은 줄 축소 꺼짐.",
                "已开启自由模式：按住可全屏拖动 · 单击展开 · 已关闭细线收纳。",
            ]),
            ("Bấm 'Tự do · Kéo' để kéo viên thuốc khắp màn hình (bỏ thu gọn sợi chỉ).", [
                "Click 'Free Drag' to drag the pill anywhere on screen (disables top sliver).",
                "「自由移動」を押すと画面全体へ自由にドラッグできます。",
                "'자유 이동'을 눌러 알약을 화면 어디로든 드래그하세요.",
                "点击“自由拖动”即可将药丸拖拽到屏幕任意位置。",
            ]),
            ("Hiện ngày & đồng hồ trên thanh thu gọn", [
                "Show Date & Clock on Compact Pill",
                "縮小バーに日付と時計を表示",
                "축소 바에 날짜 및 시계 표시",
                "在收起胶囊上显示日期与时间",
            ]),
            ("Hiển thị thứ, ngày tháng và giờ hiện tại ngay cạnh Mẻ khi thu gọn", [
                "Display weekday, date, and live time next to Me while collapsed",
                "縮小時にマスコットの横へ曜日・日付・現在時刻を表示します",
                "축소 상태에서 마스코트 옆에 요일, 날짜 및 시간을 표시합니다",
                "收起状态时在吉祥物旁实时显示星期、日期和时钟",
            ]),
            ("Kích thước mặc định & Tinh chỉnh chiều dài / chiều rộng (px)", [
                "Preset Sizes & Fine Width / Height Tuning (px)",
                "サイズプリセットと幅・高さの微調整 (px)",
                "기본 크기 및 가로/세로 픽셀 미세 조정 (px)",
                "预设尺寸与宽高像素微调 (px)",
            ]),
            ("Nhỏ gọn", ["Compact", "コンパクト", "컴팩트", "紧凑"]),
            ("Tiêu chuẩn", ["Standard", "標準", "표준", "标准"]),
            ("Rộng rãi", ["Wide", "ワイド", "와이드", "宽大"]),
            ("Đặt lại px", ["Reset px", "リセット", "px 초기화", "重置像素"]),
            ("Về 0px mặc định", ["Reset to 0px", "デフォルト0px", "기본 0px로", "恢复默认 0px"]),

            // ── Settings: Mascot Studio ───────────────────────────────────────
            ("Studio Tùy biến Linh vật Mẻ", [
                "Me Mascot Customization Studio",
                "マスコット Me カスタムスタジオ",
                "마스코트 Me 커스텀 스튜디오",
                "吉祥物 Me 自定义工坊",
            ]),
            ("Di chuyển chuột để thấy Mẻ liếc mắt 60fps. Tùy biến dáng, mắt, phụ kiện, màu sắc và kích cỡ.", [
                "Move your cursor to watch Me track at 60fps. Customize shape, eyes, gear, color & scale.",
                "カーソルを動かすと60fpsで視線が追従。形状・目・アクセサリ・色を自由に設定できます。",
                "마우스를 움직여 60fps 시선 추적을 확인하세요. 모양, 눈, 액세서리, 색상을 꾸며보세요.",
                "移动鼠标即可看到 Me 60fps 灵动追眼，自由定制外观、眼神、配饰与配色。",
            ]),
            ("Xem trước trực tiếp · Mắt nhìn theo chuột", [
                "Live Preview · 60fps Eye Tracking",
                "ライブプレビュー · 視線追従",
                "실시간 미리보기 · 시선 추적",
                "实时预览 · 眼神跟随鼠标",
            ]),
            ("Mẻ Chuẩn", ["Classic Me", "定番 Me", "기본 Me", "经典 Me"]),
            ("Cyber DJ", ["Cyber DJ", "サイバーDJ", "사이버 DJ", "赛博 DJ"]),
            ("Hoàng Gia", ["Royal Me", "ロイヤル", "로열", "皇家"]),
            ("Học Bài", ["Study Mode", "勉強モード", "공부 모드", "学习模式"]),
            ("Pixel Retro", ["Pixel Retro", "ピクセル", "픽셀 레트로", "复古像素"]),
            ("Dáng linh vật (5 kiểu)", ["Mascot Silhouette (5 styles)", "シルエット（5種類）", "마스코트 실루엣 (5종)", "吉祥物造型（5种）"]),
            ("Biểu cảm mắt (5 kiểu)", ["Eye Expression (5 styles)", "目の表情（5種類）", "눈 표정 (5종)", "眼神表情（5种）"]),
            ("Phụ kiện cho Mẻ (6 kiểu)", ["Accessories (6 styles)", "アクセサリ（6種類）", "액세서리 (6종)", "配饰（6种）"]),
            ("Tối Giản", ["Minimal", "ミニマル", "미니멀", "极简"]),
            ("Tối giản", ["Minimal", "ミニマル", "미니멀", "极简"]),
            ("Tròn", ["Round", "丸目", "동그란 눈", "圆眼"]),
            ("Mắt mèo", ["Cat Slit", "猫目", "고양이 눈", "猫眼"]),
            ("Cười", ["Happy", "笑顔", "웃는 눈", "笑眼"]),
            ("Sao", ["Star", "星目", "별 눈", "星眼"]),
            ("Không", ["None", "なし", "없음", "无"]),
            ("Tai nghe", ["Headphones", "ヘッドホン", "헤드폰", "耳机"]),
            ("Vương miện", ["Crown", "王冠", "왕관", "皇冠"]),
            ("Kính", ["Glasses", "メガネ", "안경", "眼镜"]),
            ("Hào quang", ["Halo", "ヘイロー", "후광", "光环"]),
            ("Nơ hồng", ["Pink Bow", "リボン", "리본", "蝴蝶结"]),
            ("Phản ứng", ["Reactive", "リアクト", "반응형", "灵动"]),
            ("Luôn thức", ["Awake", "常に起きる", "항상 깨어남", "常亮"]),
            ("Buồn ngủ", ["Sleepy", "おねむ", "졸림", "瞌睡"]),
            ("Ẩn Mẻ", ["Hide Me", "非表示", "숨기기", "隐藏"]),
            ("Màu linh vật:", ["Mascot Color:", "マスコット色:", "마스코트 색상:", "吉祥物颜色："]),
            ("Tự động", ["Auto", "自動", "자동", "自动"]),
            ("Xanh", ["Sky", "青", "하늘", "蓝色"]),
            ("Hồng", ["Rose", "桃", "분홍", "粉色"]),
            ("Tím", ["Violet", "紫", "보라", "紫色"]),
            ("Vàng", ["Amber", "黄", "노랑", "黄色"]),
            ("Lục", ["Green", "緑", "초록", "绿色"]),
            ("Trắng", ["White", "白", "흰색", "白色"]),
            ("Theo chủ đề", ["Theme Auto", "テーマ連動", "테마 자동", "跟随主题"]),
            ("Tùy chỉnh", ["Custom", "カスタム", "사용자 지정", "自定义"]),

            // ── Settings: Pinned Tabs ─────────────────────────────────────────
            ("Ghim tính năng lên thanh Notch", [
                "Pin Features to Notch Bar",
                "ノッチバーに表示する機能",
                "노치 바에 고정할 기능",
                "固定功能到灵动岛导航栏",
            ]),
            ("Cơ bản (6)", ["Core (6)", "基本 (6)", "기본 (6)", "基础 (6)"]),
            ("Tất cả (13)", ["All (13)", "すべて (13)", "전체 (13)", "全部 (13)"]),
            ("Mặc định ghim sẵn 6 chức năng cơ bản nhất; bật thêm các công cụ nâng cao bên dưới khi cần:", [
                "6 essential features are pinned by default; toggle advanced tools below anytime:",
                "標準で6つの基本機能を固定済み。必要に応じて下の高度なツールを追加できます：",
                "기본 핵심 기능 6개가 고정되어 있습니다. 아래에서 고급 도구를 자유롭게 켜고 끄세요:",
                "默认固定 6 项核心功能，可按需开启下方进阶工具：",
            ]),
            ("CHỨC NĂNG CƠ BẢN (GHIM SẴN)", [
                "ESSENTIAL FEATURES (PINNED BY DEFAULT)",
                "基本機能（デフォルト固定）",
                "핵심 기능 (기본 고정)",
                "核心功能（默认固定）",
            ]),
            ("CHỨC NĂNG NÂNG CAO (BẬT THÊM KHI CẦN)", [
                "ADVANCED TOOLS (ENABLE AS NEEDED)",
                "高度なツール（必要に応じて有効化）",
                "고급 기능 (필요 시 활성화)",
                "进阶工具（按需启用）",
            ]),

            // ── Settings: Notifications ───────────────────────────────────────
            ("Thông báo đa nguồn & Web tùy chỉnh", [
                "Multi-Source Alerts & Custom Web",
                "マルチ通知とカスタムWeb",
                "다중 소스 알림 및 맞춤 웹",
                "多来源通知与自定义网页",
            ]),
            ("Không làm phiền (Do Not Disturb)", [
                "Do Not Disturb",
                "おやすみモード (DND)",
                "방해 금지 모드 (DND)",
                "勿扰模式 (DND)",
            ]),
            ("Tạm tắt pop-up banner và âm thanh thông báo đến", [
                "Silence incoming pop-up banners and notification chimes",
                "ポップアップバナーと通知音を一時停止します",
                "수신 팝업 배너와 알림음을 일시적으로 끕니다",
                "暂时静默顶部通知横幅和提示音",
            ]),
            ("Ẩn nội dung tin nhắn riêng tư", [
                "Privacy Mode (Hide Message Previews)",
                "プライバシーモード（内容を隠す）",
                "프라이버시 모드 (메시지 내용 숨김)",
                "隐私模式（隐藏消息正文）",
            ]),
            ("Chỉ hiện 'Bạn vừa nhận được thông báo mới' khi có người đứng cạnh", [
                "Show only 'You have a new notification' when others are nearby",
                "周囲に人がいるとき通知本文を隠して表示します",
                "주변에 사람이 있을 때 '새 알림이 도착했습니다'만 표시합니다",
                "防窥显示：仅提示“您有新通知”，隐藏具体内容",
            ]),
            ("Âm thanh chuông khi có thông báo", [
                "Notification Chime Sound",
                "通知チャイム音",
                "알림 벨소리",
                "通知提示音",
            ]),
            ("Phát âm báo tổng hợp siêu nhẹ trong bộ nhớ (0 file ngoài)", [
                "Play an ultra-light in-RAM synthesized chime (zero audio files)",
                "メモリ内で軽量合成されたチャイム音を再生します",
                "메모리에서 합성된 초경량 알림음을 재생합니다",
                "播放内存实时合成的超轻提示音（无需外部音频文件）",
            ]),
            ("Chọn ứng dụng nhận thông báo", [
                "Filter Notification Sources",
                "通知を受け取るアプリを選択",
                "알림을 받을 앱 선택",
                "筛选接收通知的应用",
            ]),
            ("Tất cả (trừ app tắt)", ["All (except muted)", "すべて（オフ以外）", "전체 (끈 앱 제외)", "全部（已关除外）"]),
            ("Chỉ ứng dụng chọn", ["Selected Only", "選択アプリのみ", "선택한 앱만", "仅已选应用"]),
            ("Bấm từng ứng dụng (Messenger, Lark, Zalo, Discord, Laptop...) để bật/tắt thông báo:", [
                "Toggle individual apps (Messenger, Lark, Zalo, Discord, Laptop...) on or off:",
                "アプリごとに通知のオン/オフを切り替えられます：",
                "앱별로 알림 수신 여부를 개별 전환하세요:",
                "点击各个应用（Messenger、飞书、Zalo、Discord、系统等）单独开关通知：",
            ]),
            ("Pin & Sạc Laptop", ["Battery & Power", "バッテリーと充電", "배터리 및 충전", "电池与电源"]),
            ("Hệ thống Laptop", ["Laptop System", "PCシステム", "노트북 시스템", "电脑系统"]),
            ("Đăng nhập Web / Email & Thêm trang Web tùy chỉnh", [
                "Web / Email Sign-In & Custom Web Shortcuts",
                "Web・メール連携とカスタムサイト追加",
                "웹/이메일 로그인 및 맞춤 웹 추가",
                "网页/邮箱快捷入口与自定义网站",
            ]),
            ("Mở nhanh để bật thông báo Windows — các trang bạn thêm cũng hiện ngay ở mục Mở nhanh trên Notch:", [
                "Open quickly to enable Windows notifications — added sites also appear in Notch Quick Launch:",
                "素早く開いて通知を有効化。追加したサイトはノッチのクイック起動にも表示されます：",
                "빠르게 열어 Windows 알림을 켜세요. 추가한 사이트는 노치 빠른 실행에도 나타납니다:",
                "快速打开以开启系统通知——添加的网页也会出现在灵动岛“快捷启动”中：",
            ]),
            ("+ Thêm Web tùy chỉnh", ["+ Add Custom Web", "+ カスタムWeb追加", "+ 맞춤 웹 추가", "+ 添加自定义网站"]),
            ("Tên web (VD: Notion)...", ["Site name (e.g. Notion)...", "サイト名 (例: Notion)...", "웹 이름 (예: Notion)...", "网站名称（如 Notion）..."]),
            ("+ Thêm Web", ["+ Add Web", "+ 追加", "+ 웹 추가", "+ 添加"]),

            // ── Settings: Audio & Chill Soundscapes ───────────────────────────
            ("Loa, Micro & Âm nền thư giãn", [
                "Audio, Mic & Chill Soundscapes",
                "音量・マイクとリラックス環境音",
                "오디오, 마이크 및 힐링 배경음",
                "扬声器、麦克风与助眠背景音",
            ]),
            ("8 bản thu âm stereo chill thực tế 44.1 kHz (Moodist & Open Lofi) — hoặc chọn file .mp3 / .wav của bạn.", [
                "8 real 44.1 kHz stereo chill recordings (Moodist & Open Lofi) — or pick your own .mp3 / .wav.",
                "44.1kHzステレオ実録のチル環境音8種（Moodist・Open Lofi）またはお手持ちの.mp3/.wav。",
                "44.1kHz 스테레오 실황 칠 사운드 8종 (Moodist & Open Lofi) 또는 나만의 .mp3 / .wav.",
                "8 首 44.1 kHz 立体声实录疗愈背景音（Moodist & Open Lofi）——也可选本地 .mp3 / .wav。",
            ]),
            ("Tắt âm nền", ["Stop Ambient", "環境音を停止", "배경음 끄기", "关闭背景音"]),
            ("Hợp âm Lo-fi", ["Lo-fi Chords", "Lo-fi コード", "로파이 코드", "Lo-fi 音乐"]),
            ("Empty Mind · Lo-fi study ấm dịu", ["Empty Mind · Warm lo-fi study beat", "Empty Mind · 温かいLo-fiビート", "Empty Mind · 따뜻한 로파이 스터디", "Empty Mind · 温暖 Lo-fi 学习曲"]),
            ("Mưa Đêm", ["Night Rain", "夜の雨", "밤비 소리", "夜雨声"]),
            ("Mưa rơi cửa kính & tán lá thật", ["Real rain on window & leaves", "窓と葉に降る本物の雨音", "창문과 나뭇잎의 실제 빗소리", "实录窗雨与树叶滴雨"]),
            ("Sóng Biển", ["Ocean Waves", "波の音", "파도 소리", "海浪声"]),
            ("Sóng đại dương stereo êm đềm", ["Real rolling stereo ocean surf", "穏やかなステレオ波音", "잔잔한 스테레오 파도 소리", "立体声舒缓海浪声"]),
            ("Lò Sưởi Ấm", ["Warm Hearth", "暖炉の火", "따뜻한 벽난로", "温暖壁炉"]),
            ("Củi lửa tí tách thu âm thực", ["Real crackling campfire hearth", "本物の薪が弾ける暖炉音", "실제 장작 타닥타닥 소리", "实录壁炉木柴噼啪声"]),
            ("Rừng Đêm", ["Night Forest", "夜の森", "밤의 숲", "夜林虫鸣"]),
            ("Dế đêm yên bình & gió qua lá", ["Real night crickets & forest breeze", "夜の虫の声と木々のそよ風", "평온한 밤 귀뚜라미와 숲바람", "实录夜虫鸣与林间微风"]),
            ("Brown Noise", ["Brown Noise", "ブラウンノイズ", "브라운 노이즈", "布朗噪音"]),
            ("Lọc trầm mượt · Tập trung sâu", ["Velvet studio brown noise · Focus", "滑らかな重低音・深い集中", "부드러운 스튜디오 브라운 노이즈", "丝滑低频降噪 · 深度专注"]),
            ("Quán Cà Phê", ["Cozy Cafe", "カフェの雨", "아늑한 카페", "雨日咖啡馆"]),
            ("Không gian cafe thật & mưa hiên", ["Real coffee shop & porch rain", "本物のカフェ音と軒先の雨", "실제 카페 분위기와 창밖 비", "实录咖啡馆氛围与檐下雨"]),
            ("Sóng Theta", ["Theta Waves", "シータ波", "세타파", "西塔脑波"]),
            ("Chuông xoay Tây Tạng & sóng Theta", ["Tibetan singing bowl & Theta waves", "シンギングボウル＆シータ波", "티베트 싱잉볼 및 세타파", "实录颂钵与西塔脑波"]),
            ("Âm thanh riêng của bạn (.mp3 / .wav)", ["Your Own Sound (.mp3 / .wav)", "お好みの音源 (.mp3 / .wav)", "나만의 배경음 (.mp3 / .wav)", "自定义本地音频 (.mp3 / .wav)"]),
            ("Đang phát âm thanh nền riêng", ["Playing custom audio loop", "カスタム音源を再生中", "사용자 배경음 재생 중", "正在循环播放自定义音频"]),
            ("Chọn bất kỳ file .mp3 / .wav / .m4a chill yêu thích từ máy tính của bạn", [
                "Pick any .mp3 / .wav / .m4a chill track from your PC",
                "PC内の好きな.mp3/.wav/.m4aファイルを選択",
                "PC에서 원하는 .mp3 / .wav / .m4a 파일 선택",
                "从电脑选择任意 .mp3 / .wav / .m4a 舒缓音频",
            ]),
            ("Tệp âm thanh của bạn", ["Your Audio File", "選択済み音源", "선택한 오디오", "你的音频文件"]),
            ("Phát", ["Play", "再生", "재생", "播放"]),
            ("Chọn file...", ["Browse...", "選択...", "파일 선택...", "选择文件..."]),

            // ── Settings: AI Hub ──────────────────────────────────────────────
            ("Chat AI & Khóa API (Mã hóa DPAPI)", [
                "AI Chat & API Keys (DPAPI Encrypted)",
                "AIチャットとAPIキー（DPAPI暗号化）",
                "AI 채팅 및 API 키 (DPAPI 암호화)",
                "AI 对话与 API 密钥（DPAPI 加密）",
            ]),
            ("Model mặc định (chọn nhanh hoặc đổi trực tiếp trên khung chat AI):", [
                "Default AI model (switch anytime right inside the AI chat bar):",
                "デフォルトモデル（AIチャット内からも即時切替できます）：",
                "기본 모델 (AI 채팅창에서도 바로 변경 가능):",
                "默认模型（也可在 AI 对话界面随时切换）：",
            ]),
            ("★ Khuyên dùng · Free", ["★ Recommended · Free", "★ おすすめ · 無料", "★ 추천 · 무료", "★ 推荐 · 免费"]),
            ("Lấy key ↗", ["Get Key ↗", "キー取得 ↗", "키 발급 ↗", "获取密钥 ↗"]),
            ("Đã lưu", ["Saved", "保存済み", "저장됨", "已保存"]),
            ("Chưa nhập", ["Not set", "未設定", "미설정", "未设置"]),
            ("Dán & Lưu", ["Paste & Save", "貼付して保存", "붙여넣기 저장", "粘贴并保存"]),
            ("Lưu DPAPI", ["Save DPAPI", "DPAPI保存", "DPAPI 저장", "加密保存"]),
            ("Chưa nhập API key (Bấm ô nhập rồi Ctrl+V hoặc bấm 'Dán & Lưu')", [
                "No API key yet (Click input + Ctrl+V or click 'Paste & Save')",
                "APIキー未設定（入力欄でCtrl+V、または「貼付して保存」）",
                "API 키 없음 (입력창 클릭 후 Ctrl+V 또는 '붙여넣기 저장')",
                "尚未填写密钥（点击输入框按 Ctrl+V，或点击“粘贴并保存”）",
            ]),
            ("Hướng dẫn lấy Gemini API Key miễn phí trong 30 giây:", [
                "How to get a free Gemini API Key in 30 seconds:",
                "無料でGemini APIキーを30秒で取得する手順：",
                "30초 만에 무료 Gemini API 키 발급받는 방법:",
                "30 秒免费获取 Gemini API 密钥指南：",
            ]),
            ("1. Bấm 'Lấy key ↗' ở khung Google Gemini để mở Google AI Studio và đăng nhập tài khoản Google.\n2. Bấm 'Create API Key' → sao chép chuỗi bắt đầu bằng AIza...\n3. Quay lại đây, bấm vào ô nhập → Ctrl+V → bấm 'Lưu DPAPI' (khóa mã hóa Windows DPAPI cục bộ, không hết hạn).", [
                "1. Click 'Get Key ↗' in the Google Gemini card to open Google AI Studio and sign in.\n2. Click 'Create API Key' → copy the key starting with AIza...\n3. Return here, click the box → Ctrl+V → click 'Save DPAPI' (encrypted locally via Windows DPAPI).",
                "1. Google Gemini枠の「キー取得 ↗」でGoogle AI Studioを開きログインします。\n2.「Create API Key」→ AIza...で始まるキーをコピーします。\n3. ここへ戻り入力欄でCtrl+V →「DPAPI保存」を押します（Windows DPAPIでローカル暗号化）。",
                "1. Google Gemini 카드의 '키 발급 ↗'을 눌러 Google AI Studio에 로그인하세요.\n2. 'Create API Key' 클릭 → AIza...로 시작하는 키를 복사하세요.\n3. 여기로 돌아와 입력창에 Ctrl+V → 'DPAPI 저장'을 누르세요 (Windows DPAPI 로컬 암호화).",
                "1. 点击 Google Gemini 卡片中的“获取密钥 ↗”打开 Google AI Studio 并登录。\n2. 点击 “Create API Key” → 复制以 AIza... 开头的密钥。\n3. 回到此处点击输入框按 Ctrl+V → 点击“加密保存”（采用 Windows DPAPI 本地加密）。",
            ]),

            // ── Settings: Screen Capture ──────────────────────────────────────
            ("Quay & Chụp màn hình", ["Screen Capture & Recorder", "録画とスクリーンショット", "화면 녹화 및 캡처", "录屏与截图"]),
            ("Chụp màn hình", ["Screenshot", "スクショ撮影", "스크린샷", "截屏"]),
            ("PNG toàn màn", ["Full-screen PNG", "全画面PNG", "전체 화면 PNG", "全屏 PNG"]),
            ("Dừng quay", ["Stop Rec", "録画停止", "녹화 중지", "停止录制"]),
            ("Quay Video MP4", ["Record MP4", "MP4録画", "MP4 녹화", "录制 MP4"]),
            ("H.264 Native", ["Native H.264", "ネイティブH.264", "네이티브 H.264", "原生 H.264"]),
            ("Thư mục Ảnh", ["Pictures", "画像フォルダ", "사진 폴더", "图片目录"]),
            ("Thư mục Video", ["Videos", "動画フォルダ", "동영상 폴더", "视频目录"]),
            ("Quay con trỏ chuột", ["Capture Mouse Cursor", "マウスカーソルを含める", "마우스 커서 포함", "录制鼠标指针"]),
            ("Hiển thị con trỏ chuột trong ảnh chụp và video xuất ra", [
                "Include the cursor in screenshots and recorded MP4 videos",
                "スクリーンショットや録画動画にマウスカーソルを表示します",
                "스크린샷 및 녹화 영상에 마우스 커서를 표시합니다",
                "在截图和录制的视频中显示鼠标光标",
            ]),
            ("Khung đỏ báo vùng đang quay", ["Red Recording Indicator", "録画中の赤枠インジケーター", "녹화 중 빨간 테두리", "录制红色提示框"]),
            ("Chỉ hiện trên màn hình để dễ căn chỉnh, không xuất hiện trong video", [
                "Visible on-screen for alignment only; never appears in the MP4",
                "画面上の目印としてのみ表示され、録画ファイルには映りません",
                "화면 정렬용으로만 표시되며 실제 영상에는 녹화되지 않습니다",
                "仅在屏幕上提示录制范围，不会录入最终视频",
            ]),
            ("Ẩn Notch khi quay video", ["Hide Notch While Recording", "録画中はノッチを隠す", "녹화 중 노치 숨기기", "录屏时隐藏灵动岛"]),
            ("Kích hoạt WDA_EXCLUDEFROMCAPTURE để ẩn Notch khỏi file MP4", [
                "Enable WDA_EXCLUDEFROMCAPTURE so MeNotch is invisible in MP4 files",
                "WDA_EXCLUDEFROMCAPTUREで録画映像からノッチを除外します",
                "WDA_EXCLUDEFROMCAPTURE로 녹화 영상에서 노치를 제외합니다",
                "启用 WDA_EXCLUDEFROMCAPTURE 使灵动岛不出现在录屏视频中",
            ]),
            ("Ghi âm thanh hệ thống", ["Record System Audio", "システム音声を録音", "시스템 오디오 녹음", "录制系统声音"]),
            ("Thu âm thanh đang phát trên máy qua WASAPI Loopback", [
                "Capture desktop playback via native WASAPI Loopback",
                "WASAPIループバックでPCの再生音声を収録します",
                "WASAPI 루프백으로 PC 재생 소리를 함께 녹음합니다",
                "通过 WASAPI 回环采集电脑正在播放的系统音频",
            ]),
            ("Ghi âm Micro", ["Record Microphone", "マイク音声を録音", "마이크 소리 녹음", "录制麦克风"]),
            ("Thu và trộn giọng nói từ Micro mặc định vào video quay", [
                "Mix your default microphone voice directly into the recording",
                "既定のマイク音声を動画へミックスして収録します",
                "기본 마이크 음성을 녹화 영상에 함께 믹싱합니다",
                "将默认麦克风人声混录进视频中",
            ]),
            ("Chất lượng quay (FPS)", ["Recording Frame Rate (FPS)", "録画フレームレート (FPS)", "녹화 프레임률 (FPS)", "录制帧率 (FPS)"]),
            ("60 fps mượt hơn nhưng dung lượng video lớn hơn", [
                "60 fps is smoother but creates larger MP4 files",
                "60 fpsは滑らかですが動画サイズが大きくなります",
                "60 fps는 더 부드럽지만 파일 용량이 커집니다",
                "60 fps 画面更流畅，但视频体积会更大",
            ]),
            ("Đường dẫn lưu video", ["Video Save Folder", "動画の保存先", "동영상 저장 경로", "视频保存路径"]),
            ("Mở... ↗", ["Open... ↗", "開く... ↗", "열기... ↗", "打开... ↗"]),
            ("Tự động đưa video & ảnh lên Shelf", ["Auto-Add Captures to Shelf", "録画・画像を自動でShelfへ追加", "캡처 파일 자동 Shelf 추가", "截屏/录屏后自动加入暂存架"]),
            ("Tự động thêm tệp sau khi quay/chụp vào Khay tệp để chia sẻ nhanh QR", [
                "Automatically place new captures on File Shelf for instant QR sharing",
                "撮影後のファイルを自動でShelfへ追加しQR共有できます",
                "캡처한 파일을 자동으로 파일 선반에 올려 QR로 바로 공유합니다",
                "录屏或截屏完成后自动添加到文件暂存架，便于一键扫码分享",
            ]),

            // ── Settings: AI Agents ───────────────────────────────────────────
            ("Theo dõi AI Coding Agents", ["AI Coding Agents Monitor", "AIコーディングエージェント監視", "AI 코딩 에이전트 모니터링", "AI 编程助手监控"]),
            ("MeNotch tự động phát hiện các AI Coding Agent đang chạy trên Windows.", [
                "MeNotch automatically detects active AI coding agents running on Windows.",
                "Windows上で動作中のAIコーディングエージェントを自動検出します。",
                "Windows에서 실행 중인 AI 코딩 에이전트를 자동으로 감지합니다.",
                "MeNotch 会自动检测正在 Windows 上运行的 AI 编程助手进程。",
            ]),
            ("Hiện không có AI Coding Agent nào đang chạy (Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider...).", [
                "No live AI coding agents detected right now (Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider...).",
                "現在実行中のAIコーディングエージェントはありません（Antigravity・Codex CLI・Claude Code・Cursor等）。",
                "현재 실행 중인 AI 코딩 에이전트가 없습니다 (Antigravity, Codex CLI, Claude Code, Cursor 등).",
                "当前未检测到运行中的 AI 编程助手（Antigravity、Codex CLI、Claude Code、Cursor 等）。",
            ]),

            // ── Settings: System & Privacy & Language ─────────────────────────
            ("Bảo mật & Tối ưu Hiệu năng", [
                "Language, Privacy & Performance",
                "言語・プライバシーとパフォーマンス",
                "언어, 보안 및 성능 최적화",
                "语言、隐私与性能优化",
            ]),
            ("Ngôn ngữ hiển thị", ["Display Language", "表示言語", "표시 언어", "界面语言"]),
            ("Chuyển đổi tức thì toàn bộ giao diện Notch, Cài đặt, Menu khay hệ thống & Trợ lý AI.", [
                "Instantly switch Notch, Settings, Tray Menu, Eyedropper & AI language with zero restart.",
                "再起動なしでノッチ・設定・トレイメニュー・AIの言語を即座に切り替えます。",
                "재시작 없이 노치, 설정, 트레이 메뉴 및 AI 언어를 즉시 전환합니다.",
                "无需重启，立即切换灵动岛、设置中心、托盘菜单与 AI 助手的语言。",
            ]),
            ("Khiên tàng hình (WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S)", [
                "Stealth Shield (WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S)",
                "ステルスシールド (WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S)",
                "스텔스 실드 (WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S)",
                "隐身护盾（WDA_EXCLUDEFROMCAPTURE · Ctrl+Alt+S）",
            ]),
            ("Ẩn hoàn toàn cửa sổ MeNotch khỏi Zoom, Teams, Discord, OBS khi chia sẻ màn hình", [
                "Completely hide MeNotch from Zoom, Teams, Discord & OBS screen sharing",
                "画面共有時（Zoom・Teams・Discord・OBS）からMeNotchを完全に隠します",
                "Zoom, Teams, Discord, OBS 화면 공유에서 MeNotch를 완전히 숨깁니다",
                "屏幕共享时在 Zoom、Teams、Discord、OBS 中完全隐藏 MeNotch",
            ]),
            ("Nhường cạnh trên thông minh (Adaptive Edge-Yield)", [
                "Adaptive Edge-Yield (Smart Top-Edge Avoidance)",
                "アダプティブ・エッジ回避（上端スマート収納）",
                "스마트 상단 회피 (Adaptive Edge-Yield)",
                "智能顶部避让 (Adaptive Edge-Yield)",
            ]),
            ("Tự thu thành sợi chỉ sáng khi mở trình duyệt/IDE, tự ẩn trong game toàn màn hình", [
                "Shrink to a thin light sliver over maximized browsers/IDEs and auto-hide in fullscreen games",
                "ブラウザ/IDE最大化時は極細ラインに縮小し、全画面ゲームでは自動非表示にします",
                "브라우저/IDE 최대화 시 얇은 선으로 줄어들고 전체화면 게임에서는 자동 숨김됩니다",
                "最大化浏览器/IDE 时自动缩成细线防遮挡标签页，全屏游戏时自动隐藏",
            ]),
            ("Chế độ tiết kiệm pin Laptop (Eco Mode)", [
                "Laptop Battery Saver (Eco Mode)",
                "省電力モード (Eco Mode)",
                "노트북 배터리 절약 (Eco Mode)",
                "笔记本省电模式 (Eco Mode)",
            ]),
            ("Tạm dừng sóng ánh sáng động khi dùng pin để giảm CPU nghỉ về ~0%", [
                "Pause ambient light animations on battery to drop idle CPU to ~0%",
                "バッテリー駆動時は発光アニメを一時停止し、待機CPU使用率を約0%に抑えます",
                "배터리 사용 시 오라 애니메이션을 멈춰 유휴 CPU 사용량을 ~0%로 낮춥니다",
                "使用电池时暂停流光动画，将待机 CPU 占用降至接近 0%",
            ]),
            ("Ánh sáng ấm bảo vệ mắt (Night Light)", [
                "Warm Eye-Care Filter (Night Light)",
                "ブルーライト軽減（ナイトライト）",
                "시력 보호 따뜻한 화면 (Night Light)",
                "护眼暖光滤镜 (Night Light)",
            ]),
            ("Giảm ánh sáng xanh bằng bộ lọc gamma gốc Windows, tự khôi phục khi thoát", [
                "Reduce blue light via native Windows gamma ramp; auto-restores on exit",
                "Windowsネイティブのガンマ調整でブルーライトを軽減（終了時に自動復元）",
                "Windows 기본 감마 필터로 블루라이트를 줄이고 종료 시 자동 복원합니다",
                "采用 Windows 原生伽马滤镜减少蓝光，退出应用自动恢复",
            ]),
            ("Giữ sáng màn hình (Keep Awake)", [
                "Keep Screen Awake",
                "スリープ防止 (Keep Awake)",
                "화면 꺼짐 방지 (Keep Awake)",
                "保持屏幕常亮 (Keep Awake)",
            ]),
            ("Ngăn Windows tắt màn hình tự động khi đang đọc tài liệu hoặc họp", [
                "Prevent Windows from turning off the display during reading or meetings",
                "読書中や会議中にWindowsが自動で画面を消灯するのを防ぎます",
                "문서 읽기나 회의 중 Windows 화면이 자동으로 꺼지지 않도록 유지합니다",
                "阅读文档或开会时阻止 Windows 自动熄屏与休眠",
            ]),
            ("Khởi động cùng Windows", [
                "Start with Windows",
                "Windows起動時に自動起動",
                "Windows 시작 시 자동 실행",
                "随 Windows 开机自启",
            ]),
            ("Tự động mở MeNotch ngay khi bật máy tính (đăng ký Registry HKCU\\Run)", [
                "Launch MeNotch automatically on Windows login (HKCU\\Run)",
                "PC起動時にMeNotchを自動で立ち上げます (HKCU\\Run)",
                "PC를 켤 때 MeNotch를 자동으로 실행합니다 (HKCU\\Run)",
                "开机登录 Windows 时自动运行 MeNotch（注册表 HKCU\\Run）",
            ]),

            // ── Settings: About & Shortcuts ───────────────────────────────────
            ("Notch thông minh thuần Rust + Direct2D 1.1 · ~19–26 MB RAM · 0 MB WebView2 · 0 MB .NET", [
                "Pure Rust + Direct2D 1.1 Smart Desktop Notch · ~19–26 MB RAM · 0 MB WebView2 · 0 MB .NET",
                "純Rust + Direct2D 1.1 スマートノッチ · 約19〜26 MB RAM · WebView2/.NET不要",
                "순수 Rust + Direct2D 1.1 스마트 노치 · ~19–26 MB RAM · WebView2/.NET 없음",
                "纯 Rust + Direct2D 1.1 轻量桌面灵动岛 · ~19–26 MB 内存 · 零 WebView2 · 零 .NET",
            ]),
            ("PHÍM TẮT TOÀN CỤC & THAO TÁC", [
                "GLOBAL SHORTCUTS & GESTURES",
                "グローバルショートカットと操作",
                "전역 단축키 및 제스처",
                "全局快捷键与手势操作",
            ]),
            ("Mở rộng / Thu gọn Notch", ["Toggle Expand / Collapse Notch", "ノッチの展開 / 縮小", "노치 펼치기 / 접기", "展开 / 收起灵动岛"]),
            ("Gọi nhanh thanh Notch từ bất kỳ ứng dụng hoặc game nào", [
                "Summon or collapse MeNotch from any app or game",
                "どのアプリやゲームからでもノッチを素早く呼び出します",
                "어떤 앱이나 게임에서도 노치를 즉시 호출하거나 접습니다",
                "在任意应用或游戏中快速呼出/收起灵动岛",
            ]),
            ("Tắt / Bật Micro toàn cục", ["Global Mute / Unmute Mic", "マイクのグローバル消音切替", "전역 마이크 음소거 전환", "全局一键静音/开麦"]),
            ("Tắt mic khẩn cấp khi đang họp (hiện chấm đỏ trên Mẻ)", [
                "Emergency mic mute during calls (shows red dot on Me)",
                "会議中に即座にマイクをミュート（マスコットに赤点表示）",
                "회의 중 긴급 마이크 음소거 (마스코트에 빨간 점 표시)",
                "会议中紧急静音麦克风（吉祥物亮起红点提示）",
            ]),
            ("Khiên tàng hình (Stealth)", ["Stealth Shield Toggle", "ステルスシールド切替", "스텔스 실드 전환", "隐身防录屏护盾"]),
            ("Ẩn Notch khỏi màn hình chia sẻ Zoom, Teams, Discord, OBS", [
                "Hide MeNotch from Zoom, Teams, Discord & OBS capture",
                "Zoom・Teams・Discord・OBSの画面共有から隠します",
                "Zoom, Teams, Discord, OBS 화면 공유에서 노치 숨김",
                "在 Zoom、Teams、Discord、OBS 共享屏幕中隐身",
            ]),
            ("Đóng / Hủy thao tác", ["Close / Cancel Action", "閉じる / キャンセル", "닫기 / 작업 취소", "关闭 / 取消操作"]),
            ("Bỏ chọn ô nhập liệu, tắt hút màu hoặc thu gọn Notch", [
                "Unfocus text input, cancel color picker, or collapse Notch",
                "入力解除・スポイト中止・ノッチの縮小を行います",
                "입력 포커스 해제, 스포이드 취소 또는 노치 축소",
                "退出输入框、取消取色器或收起灵动岛",
            ]),
            ("Dán nhanh văn bản / Key", ["Quick Paste Text / Key", "テキスト・キーの貼付", "텍스트 / 키 빠른 붙여넣기", "快速粘贴文本 / 密钥"]),
            ("Dán nội dung Clipboard vào ô chat AI, lịch hoặc API Key", [
                "Paste clipboard into AI chat, task input, or API key fields",
                "クリップボードをAIチャット・タスク・APIキー欄へ貼り付け",
                "클립보드 내용을 AI 채팅, 일정 또는 API 키에 붙여넣기",
                "将剪贴板内容粘贴至 AI 聊天、任务或 API 密钥框",
            ]),
            ("Kéo chuột", ["Mouse Drag", "ドラッグ", "마우스 드래그", "鼠标拖动"]),
            ("Di chuyển & đổi kích thước", ["Move Pill & Resize Edges", "移動とサイズ変更", "이동 및 크기 조절", "拖动移动与缩放"]),
            ("Kéo viên thuốc ở chế độ Tự do · Kéo viền để chỉnh dài/rộng", [
                "Drag pill anywhere in Free mode · Drag edges to resize width/height",
                "自由モードでピルを移動・枠ドラッグで幅と高さを調整",
                "자유 모드에서 알약 이동 · 테두리 드래그로 가로/세로 조절",
                "自由模式下拖动药丸任意移动 · 拖动边缘自由调节宽高",
            ]),
            ("Cuộn chuột", ["Mouse Wheel", "ホイール", "마우스 휠", "鼠标滚轮"]),
            ("Cuộn thanh Tab & danh sách", ["Scroll Nav Tabs & Lists", "タブとリストのスクロール", "탭 및 목록 스크롤", "滚动导航栏与列表"]),
            ("Cuộn ngang các tab trên Notch hoặc cuộn tin nhắn / lời nhạc", [
                "Scroll horizontally across Notch tabs or scroll chats & lyrics",
                "ノッチのタブ横スクロールやチャット・歌詞のスクロール",
                "노치 탭 가로 스크롤 및 채팅/가사 목록 스크롤",
                "横向滚动灵动岛标签栏，或上下滚动聊天与歌词",
            ]),
            ("LIÊN KẾT & THƯ MỤC LƯU TRỮ", ["LINKS & STORAGE FOLDERS", "リンクと保存フォルダ", "링크 및 저장 폴더", "链接与保存目录"]),
            ("Thư mục ảnh chụp", ["Screenshots Folder", "スクショフォルダ", "스크린샷 폴더", "截图文件夹"]),
            ("Thư mục video quay", ["Recordings Folder", "録画フォルダ", "녹화 영상 폴더", "录屏文件夹"]),
            ("Mã nguồn GitHub", ["GitHub Repository", "GitHubリポジトリ", "GitHub 저장소", "GitHub 仓库"]),

            // ── Notch Music, Lyrics & Audio ───────────────────────────────────
            ("Đang phát", ["Playing", "再生中", "재생 중", "正在播放"]),
            ("Chưa có nhạc hoặc âm thanh đang phát", [
                "No music or media currently playing",
                "再生中の音楽・メディアはありません",
                "재생 중인 음악이나 미디어가 없습니다",
                "当前没有正在播放的音乐或媒体",
            ]),
            ("Mở Spotify, YouTube Music, Apple Music hoặc trình duyệt để tự động hiện bìa & lời đồng bộ.", [
                "Play Spotify, YouTube Music, Apple Music, or browser audio for live cover art & synced lyrics.",
                "Spotify・YouTube Music・ブラウザで再生するとカバーと同期歌詞が自動表示されます。",
                "Spotify, YouTube Music, 브라우저에서 재생하면 앨범 아트와 동기화 가사가 표시됩니다.",
                "打开 Spotify、YouTube Music、Apple Music 或浏览器播放，即可自动显示封面与同步歌词。",
            ]),
            ("Đang tải lời Karaoke đồng bộ...", ["Loading synced karaoke lyrics...", "同期歌詞を読み込み中...", "동기화 가사 불러오는 중...", "正在加载同步卡拉OK歌词..."]),
            ("Đang tải lời bài hát...", ["Loading lyrics...", "歌詞を取得中...", "가사 불러오는 중...", "正在获取歌词..."]),
            ("Chưa có lời đồng bộ (LRCLIB)", ["No synced lyrics found (LRCLIB)", "同期歌詞が見つかりません", "동기화 가사를 찾을 수 없음", "暂未找到同步歌词 (LRCLIB)"]),
            ("Chưa tìm thấy lời đồng bộ cho bài hát này (LRCLIB)", [
                "No synced lyrics found for this track on LRCLIB",
                "この曲の同期歌詞はLRCLIBに見つかりませんでした",
                "LRCLIB에서 이 곡의 동기화 가사를 찾지 못했습니다",
                "在 LRCLIB 中未找到该歌曲的同步歌词",
            ]),
            ("Tìm lời ↗", ["Find Lyrics ↗", "歌詞を検索 ↗", "가사 검색 ↗", "搜索歌词 ↗"]),
            ("Loa hệ thống", ["System Audio", "システム音量", "시스템 오디오", "系统音量"]),
            ("Chưa có ứng dụng nào đang phát âm thanh (mở Spotify, trình duyệt, game...).", [
                "No apps are playing audio yet (open Spotify, browser, game...).",
                "音声を再生中のアプリがありません（Spotify・ブラウザ等を開いてください）。",
                "오디오를 재생 중인 앱이 없습니다 (Spotify, 브라우저 등 실행).",
                "当前暂无应用播放音频（打开音乐、浏览器或游戏后显示）。",
            ]),

            // ── Notch Widgets, Laptop & Weather ───────────────────────────────
            ("Pin Laptop", ["Battery", "バッテリー", "배터리", "电池"]),
            ("Đang sạc pin", ["Charging", "充電中", "충전 중", "充电中"]),
            ("Đang dùng pin", ["On Battery", "バッテリー駆動", "배터리 사용 중", "使用电池"]),
            ("Nguồn AC", ["AC Power", "AC電源", "AC 전원", "交流电源"]),
            ("Mạng & Trạng thái", ["Network & Status", "ネットワークと状態", "네트워크 및 상태", "网络与状态"]),
            ("Trời quang", ["Clear Sky", "快晴", "맑음", "晴朗"]),
            ("Ít mây", ["Partly Cloudy", "晴れ時々曇り", "구름 조금", "少云"]),
            ("Nhiều mây", ["Cloudy", "曇り", "흐림", "多云"]),
            ("Sương mù", ["Foggy", "霧", "안개", "有雾"]),
            ("Mưa phùn", ["Drizzle", "霧雨", "이슬비", "毛毛雨"]),
            ("Có mưa", ["Rain", "雨", "비", "降雨"]),
            ("Mưa dông", ["Thunderstorm", "雷雨", "뇌우", "雷阵雨"]),
            ("Tuyết rơi", ["Snow", "雪", "눈", "降雪"]),
            ("Mát mẻ", ["Mild", "快適", "선선함", "凉爽"]),
            ("Đang cập nhật", ["Updating", "更新中", "업데이트 중", "更新中"]),
            ("Mic Bật", ["Mic On", "マイクオン", "마이크 켜짐", "麦克风开"]),
            ("Mic Tắt", ["Mic Muted", "マイク消音", "마이크 꺼짐", "麦克风关"]),
            ("Giữ sáng", ["Keep Awake", "スリープ防止", "화면 유지", "屏幕常亮"]),
            ("Ánh ấm", ["Warm Light", "ナイトライト", "야간 모드", "护眼暖光"]),
            ("Khiên ẩn", ["Stealth", "ステルス", "스텔스", "隐身护盾"]),
            ("Khiên", ["Stealth", "ステルス", "스텔스", "护盾"]),
            ("Eco Pin", ["Eco Mode", "省電力", "절전 모드", "省电"]),
            ("Tiết kiệm pin", ["Battery Saver", "バッテリー節約", "배터리 절약", "省电模式"]),
            ("Máy bay", ["Airplane", "機内モード", "비행기 모드", "飞行模式"]),
            ("Âm nền", ["Ambient", "環境音", "배경음", "背景音"]),
            ("Mở Mixer ứng dụng", ["Open App Mixer", "音量ミキサー", "앱 믹서 열기", "打开应用混音"]),
            ("Mixer ↗", ["Mixer ↗", "ミキサー ↗", "믹서 ↗", "混音 ↗"]),
            ("Mưa", ["Rain", "雨", "비", "雨声"]),
            ("Biển", ["Ocean", "海", "바다", "海浪"]),
            ("Lửa", ["Fire", "焚火", "모닥불", "壁炉"]),
            ("Rừng", ["Forest", "森", "숲", "森林"]),

            // ── Notch AI Chat ─────────────────────────────────────────────────
            ("Lịch sử", ["History", "履歴", "기록", "历史"]),
            ("+ Chat mới", ["+ New Chat", "+ 新規チャット", "+ 새 채팅", "+ 新对话"]),
            ("+ Mới", ["+ New", "+ 新規", "+ 새로", "+ 新建"]),
            ("Xóa hết", ["Clear All", "すべて削除", "모두 삭제", "全部清空"]),
            ("Trò chuyện mới", ["New Chat", "新しいチャット", "새 대화", "新对话"]),
            ("Hỏi Mẻ AI hoặc tính nhanh", ["Ask Me AI or quick math", "Me AIに質問・計算", "Me AI에게 질문 또는 계산", "向 Me AI 提问或快捷计算"]),
            ("Chọn gợi ý nhanh hoặc gõ câu hỏi bên dưới", [
                "Pick a quick prompt or type a question below",
                "クイック提案を選ぶか下に質問を入力してください",
                "빠른 제안을 선택하거나 아래에 질문을 입력하세요",
                "选择下方快捷提示，或直接输入问题",
            ]),
            ("Kết nối API Key hoặc mở bản web miễn phí", [
                "Add an API Key or open free Gemini Web",
                "APIキーを設定するか無料Web版を開きます",
                "API 키를 연결하거나 무료 웹 버전을 여세요",
                "配置 API 密钥，或免费打开 Gemini 网页版",
            ]),
            ("Dán API Key ngay", ["Add API Key", "APIキーを設定", "API 키 설정", "立即配置密钥"]),
            ("Mở Gemini Web ↗", ["Open Gemini Web ↗", "Gemini Webを開く ↗", "Gemini 웹 열기 ↗", "打开 Gemini 网页版 ↗"]),
            ("Tóm tắt nhanh", ["Summarize", "要約して", "빠른 요약", "快速总结"]),
            ("Dịch sang EN", ["Translate EN", "英語に翻訳", "영어로 번역", "翻译为英文"]),
            ("Giải thích code", ["Explain Code", "コード解説", "코드 설명", "解释代码"]),
            ("Đang suy nghĩ...", ["Thinking...", "考え中...", "생각 중...", "思考中..."]),
            ("Nhắn cho Mẻ AI hoặc = 125*48...", ["Message Me AI or = 125*48...", "Me AIへ送信、または = 125*48...", "Me AI에게 입력 또는 = 125*48...", "发消息给 Me AI 或输入 = 125*48..."]),
            ("Nhắn cho Mẻ AI hoặc nhập phép tính (= 125 * 48)...", [
                "Message Me AI or type math (= 125 * 48)...",
                "Me AIに質問、または計算式 (= 125 * 48)...",
                "Me AI에게 질문하거나 계산식 입력 (= 125 * 48)...",
                "给 Me AI 发消息，或直接输入算式（= 125 * 48）...",
            ]),

            // ── Notch Notifications, Shelf, Focus, Tasks ──────────────────────
            ("Hiện tin", ["Show", "表示", "보기", "显示"]),
            ("Ẩn", ["Hide", "隠す", "숨김", "隐藏"]),
            ("Hiện", ["Show", "表示", "표시", "显示"]),
            ("Chưa có thông báo mới", ["No new notifications", "新しい通知はありません", "새 알림이 없습니다", "暂无新通知"]),
            ("Tin nhắn Zalo, Lark, Messenger, Discord & cảnh báo Laptop sẽ hiện tại đây.", [
                "Messages from Zalo, Lark, Messenger, Discord & laptop alerts appear here.",
                "Zalo・Lark・Messenger・Discordやシステム通知がここに表示されます。",
                "Zalo, Lark, Messenger, Discord 및 시스템 알림이 여기에 표시됩니다.",
                "来自 Zalo、飞书、Messenger、Discord 及系统预警的通知将显示在此。",
            ]),
            ("Đăng nhập Web / Email & chọn nguồn thông báo", [
                "Configure Web / Email & Alert Sources",
                "Web・メール連携と通知ソース設定",
                "웹/이메일 및 알림 소스 설정",
                "配置网页/邮箱与通知来源",
            ]),
            ("Bạn vừa nhận được thông báo mới", ["You have a new notification", "新しい通知が届きました", "새 알림이 도착했습니다", "您收到了一条新通知"]),
            ("Bạn có thông báo mới (bấm để xem)", ["New notification (click to view)", "新しい通知（クリックで確認）", "새 알림 도착 (클릭해 확인)", "您有新通知（点击查看）"]),
            ("Kéo tệp lên đỉnh màn hình để giữ tạm", [
                "Drag files to the top of your screen to stash here",
                "ファイルを画面上端へドラッグして一時保管できます",
                "파일을 화면 상단으로 끌어다 임시 보관하세요",
                "将文件拖到屏幕顶部即可暂存在此处",
            ]),
            ("Hỗ trợ mở nhanh, mở thư mục và phát mã QR Wi-Fi gửi sang điện thoại.", [
                "Quick open, reveal in folder, or share to phone via Wi-Fi QR code.",
                "クイック起動・フォルダを開く・Wi-Fi QR転送に対応。",
                "빠른 열기, 폴더 열기 및 Wi-Fi QR 스마트폰 전송을 지원합니다.",
                "支持快捷打开、定位目录及局域网生成二维码发送到手机。",
            ]),
            ("Sao chép (Ctrl+C) bất kỳ văn bản nào để lưu lịch sử tại đây.", [
                "Copy (Ctrl+C) any text to keep clipboard history right here.",
                "テキストをコピー (Ctrl+C) すると履歴がここに保存されます。",
                "텍스트를 복사(Ctrl+C)하면 클립보드 기록이 여기에 저장됩니다.",
                "复制 (Ctrl+C) 任意文本即可在此保留剪贴板历史。",
            ]),
            ("Ghim", ["Pin", "固定", "고정", "置顶"]),
            ("Chép", ["Copy", "コピー", "복사", "复制"]),
            ("Mở", ["Open", "開く", "열기", "打开"]),
            ("Xóa", ["Del", "削除", "삭제", "删除"]),
            ("QR ĐT", ["Phone QR", "スマホQR", "QR 전송", "扫码传"]),
            ("Uống nước", ["Hydration", "水分補給", "물 마시기", "喝水打卡"]),
            ("Hẹn giờ nhanh", ["Quick Timer", "クイックタイマー", "빠른 타이머", "快捷计时"]),
            ("Hẹn nhanh", ["Timer", "タイマー", "타이머", "计时"]),
            ("Hẹn giờ", ["Timer", "タイマー", "타이머", "定时"]),
            ("Bắt đầu", ["Start", "開始", "시작", "开始"]),
            ("Chạy", ["Start", "開始", "시작", "开始"]),
            ("Tạm dừng", ["Pause", "一時停止", "일시정지", "暂停"]),
            ("Dừng", ["Stop", "停止", "정지", "停止"]),
            ("Dừng phát", ["Stop", "停止", "중지", "停止"]),
            ("Đặt lại", ["Reset", "リセット", "초기화", "重置"]),
            ("T2", ["Mo", "月", "월", "一"]),
            ("T3", ["Tu", "火", "화", "二"]),
            ("T4", ["We", "水", "수", "三"]),
            ("T5", ["Th", "木", "목", "四"]),
            ("T6", ["Fr", "金", "금", "五"]),
            ("T7", ["Sa", "土", "토", "六"]),
            ("CN", ["Su", "日", "일", "日"]),
            ("Hôm nay", ["Today", "今日", "오늘", "今天"]),
            ("Thêm công việc mới...", ["Add a new task...", "新しいタスクを入力...", "새 할 일 추가...", "添加新任务..."]),
            ("HH:MM:SS (vd 14:30:00)", ["HH:MM:SS (e.g. 14:30:00)", "HH:MM:SS (例 14:30:00)", "HH:MM:SS (예 14:30:00)", "HH:MM:SS（如 14:30:00）"]),
            ("Chưa có việc nào trong ngày này.", ["No tasks scheduled for this day.", "この日のタスクはありません。", "이 날짜에 등록된 할 일이 없습니다.", "这一天暂无待办任务。"]),
            ("Xong", ["Done", "完了", "완료", "完成"]),
            ("Tắt", ["Off", "オフ", "끄기", "关闭"]),
            ("Giờ", ["Time", "時刻", "시간", "时间"]),

            // ── Notch Vault, Studio, Agents & Utilities ───────────────────────
            ("OTP 2FA", ["OTP 2FA", "2FA認証", "OTP 2FA", "2FA 令牌"]),
            ("Kiểm dịch", ["Link Scan", "リンク検査", "링크 검사", "链接检测"]),
            ("TOTP 30s", ["TOTP 30s", "TOTP 30秒", "TOTP 30초", "TOTP 30秒"]),
            ("+ Thêm 2FA", ["+ Add 2FA", "+ 2FA追加", "+ 2FA 추가", "+ 添加 2FA"]),
            ("Đóng form", ["Close", "閉じる", "닫기", "收起"]),
            ("Chép 1 chạm · Tự xóa khỏi Clipboard sau 30s (Zero-Cloud DPAPI)", [
                "1-click copy · Auto-clears clipboard after 30s (Zero-Cloud DPAPI)",
                "ワンクリックコピー・30秒後に自動消去（ローカルDPAPI）",
                "원클릭 복사 · 30초 후 클립보드 자동 삭제 (로컬 DPAPI)",
                "一键复制 · 30秒后自动清空剪贴板（纯本地 DPAPI）",
            ]),
            ("Chưa có tài khoản 2FA. Bấm '+ Thêm 2FA' để tạo mã TOTP ngoại tuyến an toàn.", [
                "No 2FA accounts yet. Click '+ Add 2FA' to create offline TOTP codes.",
                "2FAアカウント未登録。「+ 2FA追加」でオフラインTOTPを作成できます。",
                "등록된 2FA가 없습니다. '+ 2FA 추가'로 오프라인 TOTP를 추가하세요.",
                "暂无 2FA 账户，点击“+ 添加 2FA”创建离线安全动态口令。",
            ]),
            ("Tên (GitHub..)", ["Label (GitHub..)", "名前 (GitHub等)", "이름 (GitHub..)", "名称（如 GitHub）"]),
            ("Mã Base32 Secret...", ["Base32 Secret Key...", "Base32シークレット...", "Base32 비밀키...", "Base32 密钥..."]),
            ("Lưu", ["Save", "保存", "저장", "保存"]),
            ("Chép 30s", ["Copy 30s", "30秒コピー", "30초 복사", "复制30秒"]),
            ("Dán link rút gọn (bit.ly, tinyurl...) để soi đích thật...", [
                "Paste shortened URL (bit.ly, tinyurl...) to inspect final target...",
                "短縮URL (bit.ly等) を貼り付けて本当の遷移先を検査...",
                "단축 링크(bit.ly 등)를 붙여넣어 실제 목적지를 확인하세요...",
                "粘贴短链接（bit.ly、tinyurl 等）以检测真实目标地址...",
            ]),
            ("Soi link", ["Inspect", "検査", "검사", "检测"]),
            ("AN TOÀN", ["SAFE", "安全", "안전", "安全"]),
            ("THẬN TRỌNG", ["CAUTION", "注意", "주의", "谨慎"]),
            ("Mở an toàn ↗", ["Open Safely ↗", "安全に開く ↗", "안전하게 열기 ↗", "安全打开 ↗"]),
            ("Gửi HEAD request (tắt JavaScript & không tải tệp) để giải nén chuỗi redirect và kiểm tra tên miền đích thật.", [
                "Sends a safe HEAD request (no JS, no downloads) to trace redirects and reveal the true destination.",
                "JS実行やダウンロードなしでHEADリクエストを送り、リダイレクト先の真のドメインを調べます。",
                "JS 실행이나 다운로드 없이 HEAD 요청으로 리디렉션 경로와 실제 도메인을 확인합니다.",
                "发送无脚本、无下载的 HEAD 请求，解析完整重定向链路并识别真实域名。",
            ]),
            ("Dán tab URL / ghi chú tạm tự hủy...", [
                "Paste tab URL / ephemeral note...",
                "一時保存するURL・メモを入力...",
                "임시 탭 URL / 자동 삭제 메모 입력...",
                "粘贴临时标签链接或阅后即焚便签...",
            ]),
            ("+ 2g", ["+ 2h", "+ 2時間", "+ 2시간", "+ 2小时"]),
            ("+ 24g", ["+ 24h", "+ 24時間", "+ 24시간", "+ 24小时"]),
            ("Bãi đỗ Tab & ghi chú tạm tự hủy — hết giờ tự động dọn sạch.", [
                "Ephemeral Tab & Note parking — auto-purges cleanly when TTL expires.",
                "一時タブ＆メモ置き場 — 期限切れで自動クリーンアップされます。",
                "임시 탭 및 메모 보관함 — 시간이 지나면 자동으로 정리됩니다.",
                "临时标签与便签停放处——到期自动清理不留垃圾。",
            ]),
            ("Quay / Chụp", ["Capture", "録画/撮影", "캡처/녹화", "录屏/截图"]),
            ("Quay/Chụp", ["Capture", "録画/撮影", "캡처/녹화", "录屏/截图"]),
            ("Nhắc chữ", ["Prompter", "プロンプター", "프롬프터", "提词器"]),
            ("Gửi ĐT (QR)", ["Phone QR", "QR転送", "QR 전송", "扫码传"]),
            ("Tua 60s", ["60s Audio", "60秒再生", "60초 오디오", "回听60秒"]),
            ("Lưu PNG", ["Save PNG", "PNG保存", "PNG 저장", "存为 PNG"]),
            ("Quay MP4", ["Rec MP4", "MP4録画", "MP4 녹화", "录 MP4"]),
            ("Quay con trỏ", ["Show Cursor", "カーソル", "커서 포함", "含光标"]),
            ("Ẩn Notch khi quay", ["Hide Notch", "ノッチ非表示", "노치 숨김", "隐藏灵动岛"]),
            ("Gần đây: Ảnh chụp lưu Pictures\\MeNotch · Video H.264 lưu Videos\\MeNotch.", [
                "Saved to Pictures\\MeNotch (PNG) · Videos\\MeNotch (H.264 MP4).",
                "保存先：Pictures\\MeNotch (PNG) · Videos\\MeNotch (MP4)。",
                "저장 경로: Pictures\\MeNotch (PNG) · Videos\\MeNotch (MP4).",
                "保存路径：Pictures\\MeNotch (PNG) · Videos\\MeNotch (H.264 MP4)。",
            ]),
            ("Về đầu", ["Top", "先頭へ", "처음으로", "回到顶部"]),
            ("Chạy chữ", ["Scroll", "再生", "스크롤", "滚动"]),
            ("Chậm", ["Slower", "遅く", "느리게", "减速"]),
            ("Nhanh", ["Faster", "速く", "빠르게", "加速"]),
            ("Đang phát cùng Wi-Fi", ["Sharing on local Wi-Fi", "同一Wi-Fiで配信中", "같은 Wi-Fi로 공유 중", "局域网 Wi-Fi 共享中"]),
            ("Quét mã QR bằng điện thoại cùng Wi-Fi để tải trực tiếp không cần cài app.", [
                "Scan QR with your phone on the same Wi-Fi to download directly — no app needed.",
                "同じWi-FiのスマホでQRを読み取るだけでアプリ不要で直接ダウンロードできます。",
                "같은 Wi-Fi의 스마트폰으로 QR을 스캔하면 앱 설치 없이 바로 다운로드됩니다.",
                "手机连接同一 Wi-Fi 扫码即可直接下载，无需安装任何 App。",
            ]),
            ("Kéo tệp vào tab 'Shelf' rồi bấm icon QR để tạo mã tải về điện thoại qua Wi-Fi!", [
                "Drop a file into 'Shelf' and click the QR button to send it to your phone over Wi-Fi!",
                "「Shelf」へファイルをドロップしてQRを押すとWi-Fi経由でスマホへ送信できます！",
                "'Shelf' 탭에 파일을 끌어다 놓고 QR을 누르면 Wi-Fi로 휴대폰에 전송됩니다!",
                "将文件拖入“暂存架”并点击扫码按钮，即可通过 Wi-Fi 发送到手机！",
            ]),
            ("Bộ đệm âm thanh WASAPI (Tua lại 60s)", [
                "WASAPI Per-App Audio Lens (60s Buffer)",
                "WASAPIアプリ別オーディオ（60秒バッファ）",
                "WASAPI 앱별 오디오 렌즈 (60초 버퍼)",
                "WASAPI 分应用音频透镜（60秒回听）",
            ]),
            ("Tách luồng âm thanh theo ứng dụng bằng WASAPI Loopback cục bộ. Bấm 'Âm thanh' để chỉnh từng ứng dụng hoặc quay video kèm âm thanh hệ thống.", [
                "Isolates per-app audio locally via WASAPI Loopback. Open 'Audio' to mix apps or record desktop sound.",
                "WASAPIループバックでアプリ別音声を分離します。「音量」から個別調整や録画収録ができます。",
                "로컬 WASAPI 루프백으로 앱별 소리를 분리합니다. '오디오'에서 앱별 볼륨을 조절하세요.",
                "通过本地 WASAPI 回环分离各应用音频，可在“音频”页单独调节或录屏采集。",
            ]),
            ("Quét lại", ["Rescan", "再スキャン", "다시 스캔", "重新扫描"]),
            ("Chưa phát hiện AI Coding Agent nào đang chạy.", [
                "No running AI coding agents detected.",
                "実行中のAIコーディングエージェントは検出されませんでした。",
                "실행 중인 AI 코딩 에이전트가 감지되지 않았습니다.",
                "暂未检测到正在运行的 AI 编程助手。",
            ]),
            ("Hỗ trợ phát hiện thật: Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider.", [
                "Detects live processes: Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider.",
                "対応：Antigravity・Codex CLI・Claude Code・Cursor・Windsurf・Aider。",
                "지원: Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider.",
                "支持实时检测：Antigravity、Codex CLI、Claude Code、Cursor、Windsurf、Aider。",
            ]),
            ("Đang chạy", ["Running", "実行中", "실행 중", "运行中"]),
            ("Smart OCR", ["Smart OCR", "Smart OCR", "스마트 OCR", "智能 OCR"]),
            ("Quét chữ ảnh", ["Extract Text", "文字認識", "텍스트 추출", "屏幕识字"]),
            ("Đang quét...", ["Scanning...", "スキャン中...", "스캔 중...", "识别中..."]),
            ("Mở Studio", ["Open Studio", "スタジオを開く", "스튜디오 열기", "打开录制"]),
            ("Hút màu", ["Color Picker", "スポイト", "색상 추출", "屏幕取色"]),
            ("Chấm màu", ["Pick Pixel", "色を取得", "픽셀 추출", "点击取色"]),
            ("Đang chọn...", ["Picking...", "取得中...", "선택 중...", "取色中..."]),
            ("Khóa máy", ["Lock PC", "画面ロック", "PC 잠금", "锁定电脑"]),
            ("Chép HEX", ["Copy HEX", "HEXコピー", "HEX 복사", "复制 HEX"]),
            ("Ghi chú nhanh", ["Quick Notes", "クイックメモ", "빠른 메모", "快捷便签"]),
            ("Tự lưu", ["Auto-save", "自動保存", "자동 저장", "自动保存"]),
            ("Gõ ghi chú tự động lưu xuống máy...", [
                "Type notes (auto-saved locally)...",
                "メモを入力（自動でローカル保存）...",
                "메모 입력 (로컬에 자동 저장)...",
                "输入便签（自动保存在本地）...",
            ]),
            ("Mở nhanh", ["Quick Launch", "クイック起動", "빠른 실행", "快捷启动"]),
            ("Máy tính", ["Calculator", "電卓", "계산기", "计算器"]),
            ("Click: Lưu màu · Esc: Hủy", [
                "Click: Save · Esc: Cancel",
                "クリック:保存 · Esc:中止",
                "클릭:저장 · Esc:취소",
                "单击保存 · Esc取消",
            ]),
            ("Đã sao chép mã HEX vào bộ nhớ", [
                "HEX code copied to clipboard",
                "HEXコードをコピーしました",
                "HEX 코드가 복사되었습니다",
                "已将 HEX 色值复制到剪贴板",
            ]),
            // ── Snip, Annotate & OCR Studio + QR File Picker ──────────────────
            ("Cắt · Sửa · OCR", ["Snip · Edit · OCR", "切抜・編集・OCR", "캡처·편집·OCR", "截图·标注·识字"]),
            ("Cắt & Sửa", ["Snip & Edit", "切抜・編集", "영역 캡처·편집", "区域截图标注"]),
            ("Chụp vùng · Vẽ", ["Region · Annotate", "範囲選択・描画", "영역 선택 · 그리기", "框选 · 涂鸦标注"]),
            ("Chụp toàn màn", ["Full Screen", "全画面撮影", "전체 화면 캡처", "全屏截图"]),
            ("Ảnh & MP4", ["Photo & MP4", "画像・MP4", "사진·MP4", "截图与视频"]),
            ("Chia sẻ LAN", ["Wi-Fi Share", "LAN共有", "Wi-Fi 공유", "局域网快传"]),
            ("Đang phát ●", ["Sharing ●", "共有中 ●", "공유 중 ●", "共享中 ●"]),
            ("Chọn file ra QR ngay", ["Pick file → instant QR", "選択して即QR化", "파일 선택 → 즉시 QR", "选文件即生成二维码"]),
            ("Chạy chữ mượt", ["Smooth script scroll", "滑らかスクロール", "부드러운 스크롤", "平滑滚动提词"]),
            ("Tua 60s Audio", ["60s Audio Lens", "60秒音声再生", "60초 오디오", "60秒音频回听"]),
            ("Lọc âm WASAPI", ["WASAPI loopback", "WASAPI音声分離", "WASAPI 루프백", "WASAPI 音频分离"]),
            ("+ Chọn tệp từ máy...", ["+ Pick Local File...", "+ ファイルを選択...", "+ 파일 선택...", "+ 选择本地文件..."]),
            ("Đổi tệp...", ["Change File...", "ファイル変更...", "파일 변경...", "更换文件..."]),
            ("Chép link", ["Copy Link", "リンクコピー", "링크 복사", "复制链接"]),
            ("Chọn tệp từ máy hoặc kéo vào Shelf để tạo mã QR tải về điện thoại qua Wi-Fi!", [
                "Pick a local file or drop into Shelf to create a Wi-Fi QR download code!",
                "ファイルを選択またはShelfにドロップしてWi-Fi転送用QRを作成します！",
                "파일을 선택하거나 Shelf에 끌어다 놓아 Wi-Fi QR 다운로드 코드를 만드세요!",
                "选择本地文件或拖入文件架，即可生成局域网 Wi-Fi 扫码下载链接！",
            ]),
            ("Đã tạo mã QR chia sẻ Wi-Fi", [
                "Wi-Fi QR share ready",
                "Wi-Fi共有QRを作成しました",
                "Wi-Fi 공유 QR 코드 생성됨",
                "已生成局域网共享二维码",
            ]),
            ("Màu", ["Color", "色", "색상", "色板"]),
            ("Cắt", ["Crop", "切抜", "자르기", "裁剪"]),
            ("Tâm điểm", ["Spotlight", "注目枠", "스포트라이트", "聚光框"]),
            ("Bút", ["Pen", "ペン", "펜", "画笔"]),
            ("Mũi tên", ["Arrow", "矢印", "화살표", "箭头"]),
            ("Khung", ["Box", "枠", "사각형", "方框"]),
            ("Tròn", ["Oval", "楕円", "원형", "椭圆"]),
            ("Số ①", ["Step ①", "番号 ①", "번호 ①", "序号 ①"]),
            ("Bôi", ["Highlight", "蛍光", "형광펜", "荧光"]),
            ("Che mờ", ["Blur", "ぼかし", "모자이크", "马赛克"]),
            ("Chữ", ["Text", "文字", "텍스트", "文字"]),
            ("Tẩy", ["Erase", "消ゴム", "지우개", "橡皮"]),
            ("Nền: Tắt", ["BG: Off", "背景: オフ", "배경: 끔", "背景：关"]),
            ("Nền: Cực quang", ["BG: Aurora", "背景: 極光", "배경: 오로라", "背景：极光"]),
            ("Nền: Đại dương", ["BG: Ocean", "背景: 深海", "배경: 오션", "背景：深海"]),
            ("Nền: Hoàng hôn", ["BG: Sunset", "背景: 夕暮", "배경: 노을", "背景：落日"]),
            ("Nền: Rừng đêm", ["BG: Forest", "背景: 森夜", "배경: 숲밤", "背景：森林"]),
            ("Nền: Đêm", ["BG: Night", "背景: 夜", "배경: 밤", "背景：暗夜"]),
            ("Đo", ["Ruler", "定規", "측정", "测距"]),
            ("Ô vuông", ["Mosaic", "モザイク", "모자이크", "马赛克"]),
            ("Mờ mịn", ["Blur", "ぼかし", "블러", "柔化模糊"]),
            ("Tỉ lệ: Tự do", ["Ratio: Free", "比率: 自由", "비율: 자유", "比例：自由"]),
            ("Tỉ lệ: 1:1", ["Ratio: 1:1", "比率: 1:1", "비율: 1:1", "比例：1:1"]),
            ("Tỉ lệ: 16:9", ["Ratio: 16:9", "比率: 16:9", "비율: 16:9", "比例：16:9"]),
            ("Tỉ lệ: 4:3", ["Ratio: 4:3", "比率: 4:3", "비율: 4:3", "比例：4:3"]),
            ("Nền chữ", ["Pill On", "背景あり", "배경 있음", "文字底色"]),
            ("Chữ trần", ["Plain", "文字のみ", "배경 없음", "纯文字"]),
            ("Xóa", ["Clear", "消去", "지우기", "清空"]),
            ("Chép ảnh", ["Copy Img", "画像コピー", "이미지 복사", "复制图片"]),
            ("Đã quét & chép chữ OCR", [
                "OCR scanned & copied",
                "OCRテキストをコピーしました",
                "OCR 텍스트 추출 및 복사됨",
                "已识别并复制 OCR 文字",
            ]),
            ("Đã lưu ảnh cắt PNG", [
                "Snipped PNG saved",
                "切り抜きPNGを保存しました",
                "캡처 PNG가 저장되었습니다",
                "已保存裁剪 PNG 图片",
            ]),
            ("Kéo chuột khoanh vùng chữ để quét OCR hoặc Highlight · Chỉnh sửa  ·  Esc: Hủy", [
                "Drag to select region for Smart OCR or Highlight & Annotate  ·  Esc: Cancel",
                "ドラッグして範囲選択（OCR・蛍光ペン・編集）  ·  Esc: キャンセル",
                "드래그하여 OCR 또는 형광펜 · 편집 영역 선택  ·  Esc: 취소",
                "拖动框选区域以识别文字或荧光高亮 · 标注编辑  ·  Esc: 取消",
            ]),
            ("Kéo chuột khoanh vùng để Cắt · Highlight · Tâm điểm · Số ① · Nền đẹp  ·  Esc: Hủy", [
                "Drag to Snip · Highlight · Spotlight · Step ① · Studio Backdrop  ·  Esc: Cancel",
                "ドラッグして切抜・蛍光ペン・注目枠・番号①・背景装飾  ·  Esc: キャンセル",
                "드래그하여 캡처 · 형광펜 · 스포트라이트 · 번호① · 배경 꾸미기  ·  Esc: 취소",
                "拖动框选以裁剪 · 荧光笔 · 聚光框 · 序号① · 渐变背景美化  ·  Esc: 取消",
            ]),

            // ── HUD Toasts, Alerts, Banners & Tray Menu ───────────────────────
            ("Mở thư mục", ["Open Folder", "フォルダを開く", "폴더 열기", "打开目录"]),
            ("Thư mục ↗", ["Folder ↗", "フォルダ ↗", "폴더 ↗", "目录 ↗"]),
            ("Chi tiết ↗", ["Details ↗", "詳細 ↗", "자세히 ↗", "详情 ↗"]),
            ("■ Dừng", ["■ Stop", "■ 停止", "■ 중지", "■ 停止"]),
            ("Thoát", ["Exit", "終了", "종료", "退出"]),
            ("Đã chụp màn hình PNG", ["PNG Screenshot Saved", "PNGスクショを保存しました", "PNG 스크린샷 저장됨", "PNG 截图已保存"]),
            ("Đã lưu video MP4", ["MP4 Video Saved", "MP4動画を保存しました", "MP4 영상 저장됨", "MP4 视频已保存"]),
            ("Đã sao chép", ["Copied", "コピーしました", "복사됨", "已复制"]),
            ("Đã chép vào Clipboard", ["Copied to Clipboard", "クリップボードにコピー", "클립보드에 복사됨", "已复制到剪贴板"]),
            ("Đã chép OTP (tự xóa sau 30s)", ["OTP Copied (auto-clears in 30s)", "OTPコピー（30秒後消去）", "OTP 복사됨 (30초 후 삭제)", "已复制验证码（30秒后清除）"]),
            ("Đã lưu mã 2FA (DPAPI)", ["2FA Secret Saved (DPAPI)", "2FAキーを保存しました", "2FA 키 저장됨 (DPAPI)", "已加密保存 2FA 密钥"]),
            ("Cần nhập Tên và mã Base32 hợp lệ", ["Enter a name & valid Base32 key", "名前と有効なBase32キーを入力", "이름과 올바른 Base32 키 입력", "请输入名称和有效的 Base32 密钥"]),
            ("Đã bật Micro", ["Mic Unmuted", "マイクをオンにしました", "마이크 켜짐", "麦克风已开启"]),
            ("Đã tắt Micro", ["Mic Muted", "マイクをミュートしました", "마이크 음소거됨", "麦克风已静音"]),
            ("Đã tắt tiếng Loa", ["Speaker Muted", "スピーカーを消音", "스피커 음소거됨", "扬声器已静音"]),
            ("Âm lượng Loa", ["Speaker Volume", "スピーカー音量", "스피커 볼륨", "扬声器音量"]),
            ("Đã làm mới thông báo", ["Notifications Refreshed", "通知を更新しました", "알림 새로고침 완료", "通知已刷新"]),
            ("Hoàn thành phiên Pomodoro!", ["Pomodoro session complete!", "ポモドーロ完了！", "뽀모도로 세션 완료!", "番茄专注已完成！"]),
            ("Hết giờ hẹn nhanh!", ["Quick timer finished!", "タイマー終了！", "타이머가 완료되었습니다!", "快捷倒计时已结束！"]),
            ("Nhắc việc đúng giờ", ["Scheduled Task Reminder", "タスクリマインダー", "예약된 할 일 알림", "定时任务提醒"]),
            ("Bấm Xong, +5p, Tắt hoặc Xóa trên Notch để dừng chuông.", [
                "Click Done, +5m, Off, or Del on the Notch to dismiss.",
                "ノッチの完了・+5分・オフ・削除でアラームを止めます。",
                "노치에서 완료, +5분, 끄기 또는 삭제를 눌러 알람을 끄세요.",
                "点击灵动岛上的完成、+5分、关闭或删除即可停止响铃。",
            ]),
            ("Bật Eco Mode hoặc cắm sạc để tránh sập nguồn.", [
                "Enable Eco Mode or plug in your charger soon.",
                "省電力モードをオンにするか充電器を接続してください。",
                "절전 모드를 켜거나 충전기를 연결해 주세요.",
                "请开启省电模式或尽快连接电源适配器。",
            ]),
            ("Đóng bớt tab trình duyệt hoặc ứng dụng không dùng để tránh giật lag.", [
                "Close unused browser tabs or apps to keep things smooth.",
                "不要なタブやアプリを閉じて動作の重さを防ぎましょう。",
                "사용하지 않는 브라우저 탭이나 앱을 닫아 렉을 방지하세요.",
                "建议关闭多余浏览器标签页或闲置应用以防卡顿。",
            ]),
            ("Bộ nhớ RAM", ["System Memory", "メモリ使用率", "시스템 메모리", "系统内存"]),
            ("Vừa xong", ["Just now", "たった今", "방금 전", "刚刚"]),
            ("+ Chuông...", ["+ Sound...", "+ 着信音...", "+ 벨소리...", "+ 选铃声..."]),
            ("Nghe thử", ["Preview", "試聴", "미리듣기", "试听"]),
            ("+ Chọn file", ["+ Pick File", "+ ファイル選択", "+ 파일 선택", "+ 选文件"]),
            ("Chuông báo hẹn giờ (Lịch & Nhắc việc)", [
                "Task Alarm Ringtone (Calendar & Reminders)",
                "タスクアラーム着信音（カレンダー・通知）",
                "할 일 알람 벨소리 (캘린더 및 알림)",
                "任务闹钟铃声（日历与定时提醒）",
            ]),
            ("Dịu nhẹ", ["Soft Bell", "やさしい鐘", "부드러운 종", "轻柔铃声"]),
            ("Sáng trong", ["Crystal", "クリスタル", "맑은 차임", "清脆风铃"]),
            ("Báo thức", ["Alarm", "アラーム", "알람음", "闹钟铃声"]),
            ("Đồng hồ", ["Digital", "デジタル", "디지털", "电子闹铃"]),
            ("Tùy chọn", ["Custom", "カスタム", "사용자 지정", "自定义"]),
            ("Bỏ", ["Clear", "解除", "해제", "取消"]),
            ("Chưa bật", ["Off", "オフ", "꺼짐", "未开启"]),
            ("Đang bật", ["Active", "オン", "켜짐", "已开启"]),
            ("Đang tắt", ["Muted", "ミュート", "음소거", "已静音"]),
            ("Đang ẩn", ["Hidden", "非表示", "숨김", "已隐身"]),
            ("KHẨN", ["URGENT", "緊急", "긴급", "紧急"]),
            ("Mở / Thu gọn MeNotch (Ctrl+Alt+N)", [
                "Expand / Collapse MeNotch (Ctrl+Alt+N)",
                "MeNotchを展開 / 縮小 (Ctrl+Alt+N)",
                "MeNotch 펼치기 / 접기 (Ctrl+Alt+N)",
                "展开 / 收起 MeNotch (Ctrl+Alt+N)",
            ]),
            ("Ghim / Bỏ ghim mở", ["Pin / Unpin Open", "開いたまま固定 / 解除", "열림 고정 / 해제", "固定 / 取消固定展开"]),
            ("Đổi kiểu Notch cổ điển / Viên thuốc", [
                "Switch Classic Notch / Floating Pill",
                "クラシック / ピル形状を切替",
                "클래식 노치 / 플로팅 알약 전환",
                "切换经典刘海 / 悬浮药丸",
            ]),
            ("Đặt lại kích thước mặc định", ["Reset Default Size", "デフォルトサイズに戻す", "기본 크기로 재설정", "重置默认尺寸"]),
            ("Mở Trung tâm Cài đặt", ["Open Control Center", "コントロールセンターを開く", "설정 센터 열기", "打开控制中心"]),
            ("Thoát MeNotch Rust", ["Quit MeNotch", "MeNotchを終了", "MeNotch 종료", "退出 MeNotch"]),
            ("MeNotch Rust — Mẻ siêu nhẹ", [
                "MeNotch — Lightweight Desktop Notch",
                "MeNotch — 超軽量デスクトップノッチ",
                "MeNotch — 초경량 데스크톱 노치",
                "MeNotch — 超轻量桌面灵动岛",
            ]),
        ];

        let mut map = HashMap::with_capacity(entries.len() * 2);
        for &(k, v) in entries {
            map.insert(k, v);
        }
        map
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vietnamese_returns_borrowed_without_modification() {
        let out = translate(AppLanguage::Vi, "Cài đặt");
        assert!(matches!(out, Cow::Borrowed("Cài đặt")));
    }

    #[test]
    fn static_and_dynamic_translations_work_across_all_five_languages() {
        assert_eq!(translate(AppLanguage::En, "Hút màu").as_ref(), "Color Picker");
        assert_eq!(translate(AppLanguage::Ja, "Hút màu").as_ref(), "スポイト");
        assert_eq!(translate(AppLanguage::Ko, "Hút màu").as_ref(), "색상 추출");
        assert_eq!(translate(AppLanguage::Zh, "Hút màu").as_ref(), "屏幕取色");

        assert_eq!(translate(AppLanguage::En, "Thứ 2, 29/12").as_ref(), "Mon, 29/12");
        assert_eq!(translate(AppLanguage::Ja, "Thg 12, 2026").as_ref(), "2026年12月");
        assert_eq!(translate(AppLanguage::Ko, "Pin 85% · CPU 12%").as_ref(), "배터리 85% · CPU 12%");
        assert_eq!(translate(AppLanguage::Zh, "Cường độ ánh sáng đáy: 65%").as_ref(), "底部光晕强度：65%");
        assert_eq!(translate(AppLanguage::En, "Đã lưu & chép #38BDF8").as_ref(), "Saved & copied #38BDF8");

        // Arbitrary user text must NEVER be mangled!
        assert_eq!(
            translate(AppLanguage::En, "My custom song title - Artist").as_ref(),
            "My custom song title - Artist"
        );
    }
}
