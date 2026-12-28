# Hướng dẫn tải, cài đặt & sử dụng — MeNotch v1.0.0

---

## 1. Cách tải và cài đặt nhanh (dành cho người dùng thường)

1. Mở kho lưu trữ GitHub và tải file nén:
   **[`releases/MeNotch-v1.0.0-win-x64.zip`](releases/MeNotch-v1.0.0-win-x64.zip)** → bấm nút **Download raw file**.
2. Giải nén file `.zip` vào một thư mục cố định (khuyên dùng: `C:\Users\<TenBan>\AppData\Local\Programs\MeNotch` hoặc `C:\Apps\MeNotch`).
3. Nhấn đúp **`MeNotch.exe`** để khởi chạy.
   - Nếu Windows SmartScreen hiện cảnh báo *"Windows protected your PC"* (do app mã nguồn mở chưa mua chứng chỉ EV), bấm **More info** → **Run anyway**.
4. Thanh **MeNotch** sẽ xuất hiện ngay cạnh trên màn hình và biểu tượng nằm ở góc dưới bên phải (System Tray).

### Bật tự động chạy khi mở Windows
- Bấm **`Cài đặt`** trên thanh Notch → chọn mục **`Bảo mật & Hiệu năng`** → gạt bật **`Khởi động cùng Windows`**.
- Có thể tắt lại bất cứ lúc nào ở cùng vị trí đó.

---

## 2. Hướng dẫn lấy & dùng AI Chat bằng hình ảnh (Khuyên dùng Gemini miễn phí)

**MeNotch** hỗ trợ nhiều nhà cung cấp AI. **Google Gemini (`Gemini 3.5 Flash-Lite`)** được khuyên dùng vì có **gói miễn phí hào phóng** và phản hồi rất nhanh.

### Bước 1 — Mở `Cài đặt → Chat AI & API Keys`
Tại đây bạn sẽ thấy thẻ **Google Gemini API Key** được gắn nhãn **`★ Khuyên dùng · Free`**. Bấm **`Lấy key ↗`** để mở Google AI Studio (`https://aistudio.google.com/apikey`).

![Bước 1: Mở Chat AI & API Keys và bấm Lấy key Gemini](docs/assets/v1/settings-ai-keys.png)

### Bước 2 — Tạo & sao chép API Key trên Google AI Studio
1. Đăng nhập tài khoản Google của bạn.
2. Bấm **`Create API Key`** (nếu được hỏi chọn dự án, chọn tạo dự án mới mặc định).
3. Sao chép chuỗi key vừa tạo (bắt đầu bằng `AIza...` hoặc `AQ.A...`).

### Bước 3 — Dán & mã hóa cục bộ (Windows DPAPI)
1. Quay lại MeNotch → bấm **`Dán & Lưu`** (hoặc bấm vào ô nhập → `Ctrl+V` → bấm **`Lưu DPAPI`**).
2. Khi lưu thành công, khung sẽ chuyển sang **viền xanh lá** kèm huy hiệu **`● Đã lưu`** (xem ảnh ở Bước 1).

### Bước 4 — Bắt đầu trò chuyện & tính nhanh ngay trên Notch
Mở tab **`AI`** trên thanh Notch:
- Bấm **`● Gemini 3.5 Flash-Lite ▾`** để đổi model bất cứ lúc nào.
- Bấm **`[◫ N]`** để mở cột **Lịch sử**, tạo chat mới hoặc xóa cuộc trò chuyện cũ.
- Gõ phép tính (ví dụ `= 125 * 48`) để tính trực tiếp ngay trong ô chat.

| Hội thoại AI sạch sẽ, tự lọc markdown thô & nút Chép | Lịch sử chat không khung | Tính nhanh inline |
| :---: | :---: | :---: |
| ![AI Chat Conversation](docs/assets/v1/ai-chat-conversation.png) | ![AI History](docs/assets/v1/ai-chat-history.png) | ![AI Quick Calc](docs/assets/v1/ai-chat-quickcalc.png) |

> **Lưu ý về OpenAI (`GPT-4o mini` / `GPT-4o`):** OpenAI API tính phí trả trước riêng (không dùng chung với gói ChatGPT web). Nếu gặp lỗi `429: You have no credits remaining`, hãy chuyển model về **`Gemini 3.5 Flash-Lite`** hoặc thêm key **Groq** miễn phí (`console.groq.com/keys`).

---

## 3. Hướng dẫn nhanh các tính năng hay dùng

### Hẹn giờ nhắc việc có chuông lặp
1. Mở tab **`Lịch`** trên Notch.
2. Bấm vào ngày muốn đặt việc trên lịch tháng bên trái.
3. Gõ nội dung công việc vào ô `Thêm công việc mới...`.
4. Bấm nút **`[🔔 Giờ]`** → nhập thẳng **`HH:MM:SS`** (ví dụ `14:30:00` hoặc `143000`).
5. Bấm nút **`+`** để lưu. Đến đúng giờ, Notch sẽ nhấp nháy và đổ chuông lặp mỗi 4 giây cho tới khi bạn bấm **`Xong`**, **`+5p`**, **`Tắt`**, hoặc **`Xóa`**.

### Tùy chỉnh kiểu dáng & kích thước
- Vào **`Cài đặt → Kiểu dáng & Kích thước`**:
  - Chọn **Notch cổ điển** (dính mép trên, có tai lõm) hoặc **Viên thuốc nổi** (bo tròn 4 góc).
  - Chọn 1 trong 5 chất liệu: **Cổ điển / Khói / Kính mờ / Kính lỏng / Sáng**.
  - Neo vị trí **Trái / Giữa / Phải** cạnh trên màn hình.
  - Ngoài ra có thể **kéo trực tiếp viền trái, phải hoặc đáy Notch** để đổi kích thước theo ý muốn.

### Quay màn hình & chụp ảnh
- Mở tab **`Studio`** (hoặc ghim tab Studio trong `Cài đặt → Ghim tab lên Notch`).
- Bấm **`Chụp màn hình`** (lưu PNG vào `Pictures\MeNotch`) hoặc **`Quay MP4`** (lưu H.264 MP4 tốc độ thật 1.0× vào `Videos\MeNotch`).
- Khi quay xong, bấm **`Mở thư mục`** ngay trên banner thông báo để tới đúng tệp vừa quay.

---

## 4. Tự biên dịch (build) từ mã nguồn Rust

### Yêu cầu
- Windows 10 (2004+) hoặc Windows 11 (64-bit)
- Rust toolchain (`rustup` / `cargo`) — bản `msvc` hoặc `gnu`

### Các lệnh build
```powershell
# Tải mã nguồn
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch

# Chạy toàn bộ unit tests
cargo test

# Biên dịch bản Release tối ưu (LTO + strip -> ~1.4 MB)
cargo build --release

# (Tùy chọn) Cài đặt vào AppData + tạo shortcut Start Menu
.\scripts\install-local.ps1
```

---

## 5. Nơi lưu dữ liệu cục bộ & gỡ cài đặt

Toàn bộ dữ liệu cấu hình và khóa mã hóa chỉ lưu trên máy bạn:
- Cấu hình & giao diện: `%APPDATA%\MeNotch-rs\config.json`
- API Keys (mã hóa Windows DPAPI): `%APPDATA%\MeNotch-rs\secrets.dat`
- Lịch, công việc & ghi chú: `%APPDATA%\MeNotch-rs\productivity.json`
- Ảnh chụp màn hình: `%USERPROFILE%\Pictures\MeNotch\`
- Video quay màn hình: `%USERPROFILE%\Videos\MeNotch\`

Để gỡ cài đặt:
1. Tắt MeNotch (vào `Cài đặt → Thoát MeNotch` hoặc chuột phải biểu tượng System Tray → `Thoát`).
2. Xóa thư mục chứa `MeNotch.exe` và (nếu muốn xóa luôn cấu hình) xóa thư mục `%APPDATA%\MeNotch-rs`.
