# Danh sách tính năng chi tiết — MeNotch v1.0.0

Tài liệu mô tả đầy đủ **13 tab trên thanh Notch** và **11 mục trong Trung tâm Cài đặt**, kèm ảnh chụp thực tế.

---

## A. 13 Tab trên thanh Notch

### 1. Nhạc (`music`)
- Điều khiển phát nhạc chuẩn Windows **SMTC** (Spotify, Chrome, Edge, Cốc Cốc, Firefox, VLC, Apple Music...).
- **Lấy đúng ảnh bìa bài hát:** tự phát hiện và loại bỏ logo tròn mặc định của trình duyệt; tự tìm ảnh bìa độ phân giải cao qua iTunes nếu trang web không trả về ảnh bìa.
- **Lời bài hát đồng bộ (LRCLIB):** hiển thị cột lời không khung bên cạnh trình phát kèm **hiệu ứng chạy chữ sáng dần (karaoke sweep 60fps)** bám sát mốc thời gian SMTC thật.
- **Bấm vào ảnh bìa** để chuyển nhanh giữa nhiều ứng dụng phát nhạc đang mở.
- **Nền mờ động** lấy từ màu ảnh bìa bài hát đang phát.

| Notch cổ điển | Viên thuốc nổi | Lời bài hát + hiệu ứng karaoke |
| :---: | :---: | :---: |
| ![Music Classic](docs/assets/v1/music-classic-ears.png) | ![Music Floating](docs/assets/v1/music-floating-pill.png) | ![Lyrics](docs/assets/v1/music-lyrics-karaoke.png) |

---

### 2. AI Chat (`ai`)
- Hỗ trợ đa model:
  - **Google Gemini 3.5 Flash-Lite** *(khuyên dùng — miễn phí qua Google AI Studio)*
  - **OpenAI:** `GPT-4o mini`, `GPT-4o` *(yêu cầu tài khoản API có credit trả trước)*
  - **Anthropic:** `Claude Sonnet 4`
  - **Groq:** `Llama 3.3 70B` *(tốc độ cao, có gói miễn phí)*
- **Giao diện hội thoại gọn gàng:** bong bóng người dùng ôm sát chữ, câu trả lời AI không khung kèm avatar `✨`, tự lọc sạch ký tự markdown thô (`**`, `__`, `# `, `` ` ``) và nút **`Chép`** dưới mỗi câu trả lời.
- **Lịch sử nhiều cuộc trò chuyện:** mở/đóng cột lịch sử không khung bên trái, tạo chat mới, xóa từng cuộc trò chuyện hoặc xóa hết.
- **Tính nhanh inline:** gõ `= 125 * 48` để xem kết quả tức thì và sao chép 1 chạm.
- **Nút máy ảnh OCR** ngay trong ô nhập chat để quét chữ trên màn hình gửi thẳng cho AI.

| Hội thoại thực tế | Cột lịch sử không khung | Tính nhanh inline |
| :---: | :---: | :---: |
| ![AI Chat](docs/assets/v1/ai-chat-conversation.png) | ![AI History](docs/assets/v1/ai-chat-history.png) | ![AI Calc](docs/assets/v1/ai-chat-quickcalc.png) |

---

### 3. Lịch & Nhắc việc (`tasks`)
- **Lịch tháng ô vuông** (bắt đầu Thứ 2) đánh dấu chấm màu những ngày có công việc.
- **Thêm việc kèm hẹn giờ chính xác đến giây (`HH:MM:SS`):**
  - Bấm nút **`[🔔 Giờ]`** cạnh ô nhập việc để gõ thẳng giờ hẹn (hỗ trợ `14:30:00`, `14:30`, hoặc `143000`).
  - Dữ liệu lưu bền vững tại `%APPDATA%\MeNotch-rs\productivity.json`.
- **Chuông báo thức lặp liên tục:** đến đúng giờ đã hẹn, Notch tự bung banner nhấp nháy và đổ chuông nhắc lại **mỗi 4 giây** cho đến khi bạn bấm **`Xong`**, **`+5p`**, **`Tắt`**, hoặc **`Xóa`**.

![Calendar Tasks](docs/assets/v1/tasks-calendar.png)

---

### 4. Thông báo (`notifications`)
- Đọc thông báo Windows Toast thời gian thực từ **Zalo, Lark, Discord, Messenger, Telegram, WhatsApp, trình duyệt** và cảnh báo hệ thống (pin yếu, RAM cao, nhắc việc).
- **Chế độ riêng tư:** ẩn nội dung tin nhắn trên banner và danh sách khi chia sẻ màn hình.
- **Âm thanh thông báo** có thể bật/tắt nhanh.

![Notifications](docs/assets/v1/notifications.png)

---

### 5. Widget (`widgets`)
- **Thời tiết trực tiếp** theo thành phố cấu hình (Open-Meteo).
- **Thông số phần cứng thật:** tên chip CPU đọc trực tiếp từ Windows Registry, `% CPU` chuẩn Task Manager qua bộ đếm PDH (`% Processor Utility`), RAM đã dùng, phần trăm Pin & trạng thái sạc, tốc độ tải lên/xuống mạng.

![Widgets](docs/assets/v1/widgets-grid.png)

---

### 6. Âm thanh (`audio`)
- Thanh trượt âm lượng **Loa hệ thống**, **Micro**, và **mixer riêng cho từng ứng dụng** đang phát tiếng qua Windows WASAPI.

---

### 7. Pomo & Tập trung (`focus`)
- Đồng hồ **Pomodoro** vòng tròn (`25p` Tập trung / `5p` Nghỉ ngắn / `15p` Nghỉ dài).
- Theo dõi số cốc **Uống nước** trong ngày (tự reset sang ngày mới).
- **Hẹn giờ nhanh** (`1p / 3p / 5p / 10p / 15p`).

![Focus Pomodoro](docs/assets/v1/focus-pomo.png)

---

### 8. Laptop (`laptop`)
- Nút bật/tắt nhanh **Micro** (`Ctrl+Alt+M`), **Giữ sáng màn hình (Keep Awake)**, **Khiên tàng hình** (`Ctrl+Alt+S`).
- **Âm nền tập trung tích hợp:** Mưa, Gió, Focus, Lửa ấm.
- Lối tắt nhanh Windows Settings: Wi-Fi, Bluetooth, Tiết kiệm pin, Chế độ máy bay.
- Bật/tắt **Ánh sáng ấm** và **Eco Pin**.

![Laptop Tools](docs/assets/v1/laptop-tools.png)

---

### 9. Studio (`studio`)
- **Chụp màn hình PNG** và **Quay video màn hình H.264 MP4** (timestamp thời gian thực chuẩn **1.0×**, không bị tua nhanh).
- Tùy chọn **Quay con trỏ** và **Ẩn Notch khi quay**.
- Nút mở nhanh thư mục **`Pictures\MeNotch`** và **`Videos\MeNotch`**.
- **Máy nhắc chữ (Teleprompter)** cuộn mượt sát cạnh webcam.
- **Chia sẻ tệp qua mã QR LAN** sang điện thoại cùng Wi-Fi không cần cài app.

![Studio](docs/assets/v1/studio-capture.png)

---

### 10. Shelf & Clipboard (`shelf`)
- Kéo thả tệp lên Notch để giữ tạm, mở nhanh, mở thư mục chứa tệp hoặc tạo mã QR chia sẻ qua Wi-Fi.
- Lịch sử Clipboard có ghim các đoạn văn bản hay dùng.

---

### 11. Bảo mật (`vault`)
- **Kho mã OTP / 2FA (TOTP RFC 6238)** chạy hoàn toàn cục bộ, tự xóa clipboard sau 30 giây.
- **Khiên tàng hình (`WDA_EXCLUDEFROMCAPTURE`):** ẩn Notch khỏi OBS, Zoom, Discord, Teams khi chia sẻ màn hình.
- **Kiểm dịch link** và **ghi chú tự hủy (TTL)**.

---

### 12. AI Agent (`agents`)
- Tự động phát hiện các **AI Coding Agent** đang chạy trên Windows (Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider...).
- Cho phép bấm chuyển nhanh tới cửa sổ của agent đang hoạt động.

---

### 13. Tiện ích (`utilities`)
- **Smart OCR** (nhận diện chữ trên màn hình bằng Windows Media OCR).
- **Hút màu (Eyedropper)** sao chép mã HEX tại vị trí con trỏ.
- Ghi chú nhanh, khóa máy nhanh (`Lock Workstation`) và các phím tắt mở nhanh.

![Utilities](docs/assets/v1/utilities.png)

---

## B. 11 Mục trong Trung tâm Cài đặt

1. **Màu sắc & Hào quang:** chọn bộ màu thiết kế sẵn (Đen Tối Giản, Đại Dương, Cực Quang Tím, Hoa Anh Đào, Lá Bạc Hà, Hổ Phách, Đỏ Neon, Băng Bạc), cường độ ánh sáng đáy và hình nền app (Đêm Mèo Mẻ, Bầu Trời Sao, Sóng Cực Quang, Lưới Cyber, Đen tối giản, hoặc chọn ảnh PNG/JPG/WEBP từ máy).
2. **Kiểu dáng & Kích thước:** chuyển giữa **Notch cổ điển** / **Viên thuốc nổi**, 5 chất liệu bề mặt (**Cổ điển / Khói / Kính mờ / Kính lỏng / Sáng**), chọn màn hình, neo **Trái / Giữa / Phải** và chỉnh rộng/cao theo từng px.
3. **Linh vật Mẻ:** tùy chỉnh dáng mèo, kiểu mắt (nhìn theo chuột), phụ kiện, kích thước và đồng bộ màu.
4. **Ghim tab lên Notch:** chọn những tab muốn hiển thị ở thanh trên cùng.
5. **Thông báo đa nguồn:** bật/tắt từng ứng dụng, thêm nguồn web/email tùy chỉnh.
6. **Loa, Mic & Âm nền:** cấu hình âm thanh hệ thống và âm thông báo.
7. **Chat AI & API Keys:** chọn model mặc định, dán và mã hóa API Key bằng Windows DPAPI (khung đã lưu nổi bật **viền xanh lá + `● Đã lưu`**; **Google Gemini** được gắn nhãn **`★ Khuyên dùng · Free`**).
8. **Quay / Chụp màn hình:** tùy chọn con trỏ, ẩn Notch khi quay, mở thư mục lưu trữ.
9. **AI Coding Agents:** xem danh sách các agent đang chạy.
10. **Bảo mật & Hiệu năng:** bật/tắt **Khởi động cùng Windows**, Eco Mode tiết kiệm pin, Khiên tàng hình.
11. **Giới thiệu & Phím tắt:** thông tin phiên bản và danh sách phím tắt.

| Chat AI & API Keys | Kiểu dáng & 5 chất liệu | Linh vật Mẻ | Giao diện Sáng |
| :---: | :---: | :---: | :---: |
| ![AI Keys](docs/assets/v1/settings-ai-keys.png) | ![Shape](docs/assets/v1/settings-shape-surfaces.png) | ![Mascot](docs/assets/v1/settings-mascot-dark.png) | ![Light](docs/assets/v1/settings-light-theme.png) |

| Ghim tab lên Notch | Thông báo đa nguồn & thêm nguồn Web tùy chỉnh |
| :---: | :---: |
| ![Pinned Tabs](docs/assets/v1/settings-pinned-tabs.png) | ![Settings Notifications](docs/assets/v1/settings-notifications.png) |
