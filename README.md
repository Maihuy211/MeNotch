<div align="center">

<img src="docs/assets/cat-mascot.png" alt="MeNotch Mẻ Mascot" width="96" />

# MeNotch

**Desktop Notch siêu nhẹ cho Windows 10/11 — Viết 100% bằng Rust thuần + Direct2D 1.1**

[![Version](https://img.shields.io/badge/version-v1.0.0-38bdf8?style=flat-square)](releases/MeNotch-v1.0.0-win-x64.zip)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0ea5e9?style=flat-square)](INSTALL.md)
[![RAM](https://img.shields.io/badge/RAM-~22%E2%80%9326%20MB-34d399?style=flat-square)](#hiệu-năng)
[![Size](https://img.shields.io/badge/EXE-~1.4%20MB-a78bfa?style=flat-square)](releases/MeNotch-v1.0.0-win-x64.zip)
[![License](https://img.shields.io/badge/license-MIT-fbbf24?style=flat-square)](LICENSE)

[**Tải ngay (.zip)**](releases/MeNotch-v1.0.0-win-x64.zip) · [**Xem video giới thiệu (3:07, có nhạc & voice)**](docs/assets/menotch-v1.0.0-showcase.mp4) · [**Tính năng chi tiết**](FEATURES.md) · [**Hướng dẫn cài đặt & sử dụng**](INSTALL.md) · [**Giấy phép MIT**](LICENSE)

</div>

---

## Giới thiệu

**MeNotch** biến cạnh trên màn hình Windows thành một thanh tiện ích thông minh nhỏ gọn, mượt mà 60–120fps cùng linh vật mèo **Mẻ** (đôi mắt nhìn theo chuột theo thời gian thực).

Khác với các app Notch chạy Electron hay WebView2 tốn hàng trăm MB RAM, **MeNotch** được viết **100% bằng Rust thuần + Direct2D 1.1 / DirectWrite / DirectComposition**:
- **Siêu nhẹ:** file thực thi duy nhất `~1.4 MB`, ăn chỉ **`~22–26 MB` Private RAM** lúc chạy nền.
- **Không phụ thuộc:** không cần cài .NET Runtime, không cần WebView2, không cần Electron.
- **Không cản thao tác:** tự thu gọn sát mép khi mở ứng dụng toàn màn hình / trình duyệt phóng to (Adaptive Edge-Yield, bật xuyên chuột click-through khi thu gọn).
- **Bảo mật cục bộ:** API Key được mã hóa bằng **Windows DPAPI** ngay trên máy bạn, không gửi về bất kỳ máy chủ trung gian nào.

---

## Tải xuống nhanh (Khuyên dùng)

1. Tải gói dựng sẵn: **[`MeNotch-v1.0.0-win-x64.zip`](releases/MeNotch-v1.0.0-win-x64.zip)** *(bấm nút **Download raw file** trên GitHub)*.
2. Giải nén ra một thư mục bất kỳ (ví dụ `C:\Apps\MeNotch`).
3. Chạy **`MeNotch.exe`** — biểu tượng sẽ xuất hiện ngay cạnh trên màn hình và khay hệ thống (System Tray).
4. *(Tùy chọn)* Vào **`Cài đặt → Bảo mật & Hiệu năng`** để bật/tắt **Khởi động cùng Windows**.

> Xem hướng dẫn đầy đủ, cách khắc phục SmartScreen và cách tự biên dịch từ mã nguồn tại **[INSTALL.md](INSTALL.md)**.

---

## Video giới thiệu (1080p · Nhạc nền Lo-fi + Voice tiếng Việt)

> Xem / tải trực tiếp video chi tiết 13 phân cảnh (**`3 phút 07 giây`**, `1920×1080 @ 30fps`, `10.9 MB`): **[`docs/assets/menotch-v1.0.0-showcase.mp4`](docs/assets/menotch-v1.0.0-showcase.mp4)**

![Thanh pill karaoke trực tiếp khi phát nhạc](docs/assets/v1/compact-lyric-pill.png)

---

## Hình ảnh thực tế

### 1. Hai kiểu dáng: Notch cổ điển & Viên thuốc nổi + 5 chất liệu bề mặt

| Notch cổ điển (dính cạnh trên, tai lõm liền mạch) | Viên thuốc nổi (tách mép 12px, bo tròn 4 góc) |
| :---: | :---: |
| ![Classic Notch](docs/assets/v1/music-classic-ears.png) | ![Floating Pill](docs/assets/v1/music-floating-pill.png) |

| Lời bài hát đồng bộ kèm hiệu ứng chạy chữ karaoke 60fps | Chất liệu Kính lỏng (Liquid Glass) |
| :---: | :---: |
| ![Lyrics Karaoke Sweep](docs/assets/v1/music-lyrics-karaoke.png) | ![Liquid Glass](docs/assets/v1/music-liquid-glass.png) |

### 2. AI Chat đa model (Khuyên dùng Google Gemini miễn phí)

| Hội thoại sạch sẽ, tự lọc markdown thô & nút Chép | Lịch sử chat không khung & tính nhanh trực tiếp |
| :---: | :---: |
| ![AI Chat Conversation](docs/assets/v1/ai-chat-conversation.png) | ![AI Chat History](docs/assets/v1/ai-chat-history.png) |

### 3. Lịch tháng, Hẹn giờ nhắc việc có chuông lặp & Tiện ích hằng ngày

| Lịch tháng ô vuông + Công việc có hẹn giờ `HH:MM:SS` | Thông báo đa nguồn (Zalo, Lark, Discord, Laptop...) |
| :---: | :---: |
| ![Calendar Tasks](docs/assets/v1/tasks-calendar.png) | ![Notifications](docs/assets/v1/notifications.png) |

| Widget thời tiết, CPU/RAM/Pin thật & Mạng | Pomodoro, Uống nước & Hẹn giờ nhanh |
| :---: | :---: |
| ![Widgets](docs/assets/v1/widgets-grid.png) | ![Focus Pomodoro](docs/assets/v1/focus-pomo.png) |

| Điều khiển Laptop & Âm nền tập trung | Studio: Chụp PNG & Quay MP4 1.0× |
| :---: | :---: |
| ![Laptop Tools](docs/assets/v1/laptop-tools.png) | ![Studio Capture](docs/assets/v1/studio-capture.png) |

### 4. Trung tâm Cài đặt riêng biệt (Giao diện Tối & Sáng)

| Chat AI & API Keys (Khuyên dùng Gemini miễn phí) | Kiểu dáng, 5 chất liệu & vị trí neo màn hình |
| :---: | :---: |
| ![Settings AI Keys](docs/assets/v1/settings-ai-keys.png) | ![Settings Shape & Surfaces](docs/assets/v1/settings-shape-surfaces.png) |

| Tùy biến linh vật Mẻ | Giao diện Sáng (Light Mode) |
| :---: | :---: |
| ![Settings Mascot](docs/assets/v1/settings-mascot-dark.png) | ![Settings Light](docs/assets/v1/settings-light-theme.png) |

---

## Tính năng nổi bật

- **Phát nhạc (SMTC) + Hiệu ứng karaoke 60fps:** lấy đúng ảnh bìa (tự loại bỏ icon trình duyệt Chrome/Edge và tự tìm ảnh bìa fallback qua iTunes), đồng bộ lời từ LRCLIB kèm **hiệu ứng quét sáng từng chữ** khớp mốc thời gian SMTC thật. Hỗ trợ chuyển nguồn phát khi mở nhiều ứng dụng nhạc.
- **AI Chat đa model:** hỗ trợ **Google Gemini 3.5 Flash-Lite *(khuyên dùng miễn phí)***, OpenAI (`GPT-4o mini`, `GPT-4o`), Anthropic Claude (`Claude Sonnet 4`), và Groq (`Llama 3.3 70B`). Tích hợp **máy tính nhanh inline** (gõ `= 125 * 48`), lịch sử nhiều cuộc trò chuyện, tự lọc ký tự markdown thô và mã hóa API Key bằng Windows DPAPI.
- **Lịch & Nhắc việc đúng từng giây (`HH:MM:SS`):** chọn ngày trên lịch tháng ô vuông, nhập thẳng giờ phút giây hẹn nhắc; đến giờ Notch hiện banner nhấp nháy và **đổ chuông lặp mỗi 4 giây** cho đến khi bạn bấm `Xong`, `+5p`, `Tắt`, hoặc `Xóa`.
- **Quay / Chụp màn hình MP4 & PNG:** quay video H.264 bằng Media Foundation với timestamp **thời gian thực 1.0×** (không bị tua nhanh), lưu vào `Pictures\MeNotch` và `Videos\MeNotch` kèm nút mở thư mục ngay sau khi lưu.
- **Thông báo đa nguồn:** nhận thông báo Windows Toast từ Zalo, Lark, Messenger, Discord, Telegram, trình duyệt, và cảnh báo hệ thống Laptop (pin yếu, RAM cao...). Hỗ trợ chế độ riêng tư ẩn nội dung tin nhắn.
- **Điều khiển âm thanh (WASAPI):** chỉnh loa, micro, tắt tiếng nhanh và mixer riêng cho từng ứng dụng.
- **Bộ tiện ích nâng cao:** Khay tệp tạm (Shelf) + chia sẻ tệp qua **mã QR mạng LAN**, lịch sử Clipboard có ghim, kho mã **OTP 2FA** chống chụp màn hình (`WDA_EXCLUDEFROMCAPTURE`), kiểm dịch link, Smart OCR, hút màu màn hình, theo dõi **AI Coding Agents** đang chạy (Antigravity, Codex CLI, Claude Code, Cursor...).
- **Linh vật Mẻ:** nhiều dáng (Classic, Cyber, Chibi, Minimal, Pixel), nhiều kiểu mắt nhìn theo chuột, phụ kiện (Tai nghe, Vương miện, Kính, Hào quang, Nơ) và tự đồng bộ màu chủ đề.

Xem danh sách đầy đủ cả **13 tab Notch** và **11 mục Cài đặt** tại **[FEATURES.md](FEATURES.md)**.

---

## Phím tắt nhanh

| Phím tắt | Chức năng |
| :--- | :--- |
| `Ctrl + Alt + N` | Mở / Thu gọn nhanh Notch |
| `Ctrl + Alt + M` | Tắt / Bật nhanh Micro toàn cục |
| `Ctrl + Alt + S` | Bật / Tắt Khiên tàng hình (ẩn khi chia sẻ màn hình) |
| **Cuộn chuột** trên thanh Tab | Cuộn ngang các tab (hoặc kéo thanh cuộn phía dưới) |
| **Kéo viền trái/phải/đáy** | Chỉnh trực tiếp chiều rộng & chiều cao Notch |

---

## Hiệu năng

| Chỉ số | Giá trị thực tế |
| :--- | :--- |
| Kích thước `MeNotch.exe` | **`~1.4 MB`** |
| Private RAM (chạy nền) | **`~22–26 MB`** |
| Công nghệ đồ họa | Direct2D 1.1 + DirectWrite + DirectComposition |
| Phụ thuộc ngoài | **Không** (0 WebView2, 0 .NET, 0 Electron) |
| Hệ điều hành | Windows 10 (2004+) / Windows 11 (x64) |

---

## Tài liệu

- **[FEATURES.md](FEATURES.md)** — Mô tả chi tiết từng tab trên Notch & từng mục trong Trung tâm Cài đặt.
- **[INSTALL.md](INSTALL.md)** — Hướng dẫn tải về, cài đặt, lấy **Google Gemini API Key miễn phí**, sử dụng hằng ngày và tự build bằng Rust.
- **[LICENSE](LICENSE)** — Giấy phép mã nguồn mở **MIT**.

---

## Tự build từ mã nguồn

Yêu cầu: **Windows 10/11 x64** và **Rust toolchain** (MSVC hoặc GNU).

```powershell
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch
cargo test
cargo build --release
.\scripts\install-local.ps1
```

File đầu ra nằm tại `target\release\MeNotch.exe`.

---

## Giấy phép

Phát hành theo giấy phép **[MIT License](LICENSE)** — Copyright (c) 2026 Maihuy211.
