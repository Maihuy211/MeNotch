<div align="center">

<img src="docs/assets/cat-mascot.png" alt="MeNotch Mẻ Mascot" width="96" />

# MeNotch

**Desktop Notch siêu nhẹ cho Windows 10/11 — 100% Rust thuần + Direct2D 1.1**

[![Version](https://img.shields.io/badge/version-v1.1.0-38bdf8?style=flat-square)](releases/MeNotch-v1.1.0-win-x64.zip)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0ea5e9?style=flat-square)](INSTALL.md)
[![RAM](https://img.shields.io/badge/RAM-~18%E2%80%9326%20MB-34d399?style=flat-square)](#hiệu-năng)
[![Size](https://img.shields.io/badge/EXE-~3.9%20MB-a78bfa?style=flat-square)](releases/MeNotch-v1.1.0-win-x64.zip)
[![License](https://img.shields.io/badge/license-MIT-fbbf24?style=flat-square)](LICENSE)

[**Tải ngay v1.1.0 (.zip)**](releases/MeNotch-v1.1.0-win-x64.zip) · [**Có gì mới ở v1.1.0**](CHANGELOG.md) · [**Video giới thiệu**](docs/assets/menotch-v1.0.0-showcase.mp4) · [**Tính năng chi tiết**](FEATURES.md) · [**Cài đặt & sử dụng**](INSTALL.md) · [**MIT**](LICENSE)

</div>

---

## Giới thiệu

**MeNotch** biến cạnh trên màn hình Windows thành thanh **Dynamic Notch** mượt mà 60–120fps cùng linh vật mèo **Mẻ** (đôi mắt nhìn theo chuột theo thời gian thực).

Được viết **100% bằng Rust thuần + Direct2D 1.1 / DirectWrite / DirectComposition** — không Electron, không WebView2, không .NET Runtime:
- **Siêu nhẹ:** file thực thi duy nhất `~3.9 MB` (đã tích hợp sẵn 8 bản âm thanh chill stereo 44.1 kHz), chỉ tốn **`~18–26 MB` Private RAM**.
- **Không cản thao tác:** tự thu gọn & xuyên chuột thông minh khi mở ứng dụng toàn màn hình.
- **Bảo mật cục bộ:** API Key & OTP 2FA mã hóa bằng **Windows DPAPI** ngay trên máy bạn.

---

## Điểm mới nổi bật — `v1.1.0`

| Tính năng | Mô tả ngắn |
| :--- | :--- |
| **Snip, Highlight & OCR Studio** | Kéo khoanh vùng toàn màn hình với **12 công cụ**: `Cắt` (`1:1 / 16:9 / 4:3`), `Bôi` dạ quang quang học (Multiply trên nền sáng, glow trên nền tối), `Tâm điểm` Spotlight, `Bút`, `Mũi tên`, `Đo px`, `Khung`, `Tròn`, `Số ①`, `Che mờ` (**Mosaic / Blur mịn**), `Chữ` (nền pill / trần) và **`Tẩy` (`E`)**. Hỗ trợ **khung nền gradient đẹp**, `Undo/Redo`, kính lúp 5×, `Chép ảnh`, `Lưu PNG`, và **`OCR` tự chép Clipboard**. |
| **Nhận diện nhạc nền chính xác** | Quét thẳng **tab chạy nền** trên Chrome/Edge/Firefox qua Windows **UI Automation** để hiện đúng **`Spotify`**, **`YouTube`**, **`YouTube Music`**, **`SoundCloud`**, **`Zing MP3`**... kể cả khi bạn đang ở tab khác. |
| **Hẹn giờ trực quan & Chuông riêng** | Bộ chọn **`HH : MM : SS` + `AM / PM`** hỗ trợ **gõ số trực tiếp**, `▲/▼` và lăn chuột. Kèm **4 chuông tích hợp** (`Dịu nhẹ`, `Sáng trong`, `Báo thức`, `Đồng hồ`) + **chọn file `.mp3 / .wav` tùy ý**. |
| **Gửi ĐT (QR) 1 chạm** | Tách thẻ **`Gửi ĐT (QR)`** trực tiếp ngay trong **Tiện ích** & **Cài đặt**, thêm nút **`+ Chọn tệp từ máy...`**, truyền file lớn dạng streaming không tốn RAM. |
| **8 âm thanh chill stereo thật** | Tích hợp 8 bản loop **44.1 kHz stereo MP3** chất lượng cao (Lo-fi, Mưa đêm, Sóng biển, Lò sưởi, Rừng đêm, Brown Noise, Quán cà phê, Sóng Theta) + chọn file cá nhân. |
| **Đa ngôn ngữ & Motion mượt** | Chuyển tức thì **`VI · EN · JA · KO · ZH`** không cần khởi động lại. NavBar pill lướt mượt 60–120fps, thanh kéo dọc trong Cài đặt, chế độ **kéo thả tự do**, và **3 cỡ rõ rệt**: `Nhỏ gọn (440×246)` · `Tiêu chuẩn (564×292)` · `Rộng rãi (654×324)`. |
| **Hút màu phóng đại & Lưu bảng màu** | Kính lúp 11×11 pixel bắt màu toàn màn hình, tự chép `#HEX` và lưu tối đa 12 màu gần nhất. |

Xem chi tiết toàn bộ thay đổi tại **[CHANGELOG.md](CHANGELOG.md)**.

---

## Tải xuống & Cài đặt nhanh

1. Tải bản mới nhất: **[`MeNotch-v1.1.0-win-x64.zip`](releases/MeNotch-v1.1.0-win-x64.zip)** *(hoặc mục **Releases** bên phải GitHub)*.
2. Giải nén vào thư mục bất kỳ (ví dụ `C:\Apps\MeNotch`).
3. Chạy **`MeNotch.exe`** — nhấn **`Ctrl + Alt + N`** hoặc rê chuột lên cạnh trên màn hình để mở.
4. *(Tùy chọn)* Vào **`Cài đặt → Bảo mật & Hiệu năng`** để bật **Khởi động cùng Windows**.

> **Windows 11 báo *"Smart App Control blocked an app"*?** Chuột phải vào file `.zip`/`.exe` → **Properties** → tích **Unblock** → **OK** (hoặc tự build cục bộ). Xem chính sách ký mã tại [CODE-SIGNING.md](CODE-SIGNING.md).

---

## Code Signing Policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). *(Xem chi tiết & danh sách người duyệt tại [CODE-SIGNING.md](CODE-SIGNING.md).)*

---

## Phím tắt nhanh

| Phím tắt | Chức năng |
| :--- | :--- |
| `Ctrl + Alt + N` | Mở / Thu gọn MeNotch |
| `Ctrl + Alt + M` | Tắt / Bật nhanh Micro toàn hệ thống |
| `Ctrl + Alt + S` | Bật / Tắt Khiên tàng hình (ẩn khi chia sẻ màn hình) |
| **Trong Snip Studio** | `1–9, 0, T, E` chọn công cụ · `B` đổi nền đẹp · `Shift` khóa thẳng/góc 45° · `Cuộn chuột` đổi cỡ nét · `Ctrl+Z/Y` Undo/Redo · `Ctrl+C` Chép ảnh · `Ctrl+S` Lưu PNG |

---

## Hiệu năng

| Chỉ số | Giá trị thực tế (`v1.1.0`) |
| :--- | :--- |
| Kích thước `MeNotch.exe` | **`~3.9 MB`** *(gồm 8 âm thanh chill stereo 44.1 kHz)* |
| Private RAM (chạy nền) | **`~18–26 MB`** |
| Đồ họa | Direct2D 1.1 + DirectWrite + DirectComposition |
| Phụ thuộc ngoài | **0** (không WebView2, không .NET, không Electron) |
| Hệ điều hành | Windows 10 (2004+) / Windows 11 (x64) |

---

## Tự build từ mã nguồn

```powershell
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch
cargo test
cargo build --release
.\scripts\install-local.ps1
```

---

## Giấy phép

Phát hành theo giấy phép **[MIT License](LICENSE)** — Copyright (c) 2026 Maihuy211.
