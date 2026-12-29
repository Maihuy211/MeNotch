# Changelog

Tất cả các thay đổi nổi bật của **MeNotch** được ghi lại tại đây.

## [v1.1.0] — 2026-12-29

### Tính năng nổi bật mới
- **Snip, Highlight, Blur & OCR Studio toàn màn hình:**
  - Dock 3 hàng với 12 công cụ vector: `Cắt` (`1:1`, `16:9`, `4:3`), `Bôi` dạ quang quang học (hòa trộn Multiply trên nền sáng, glow trên nền tối), `Tâm điểm` Spotlight, `Bút`, `Mũi tên`, `Đo px`, `Khung`, `Tròn`, `Số ①`, `Che mờ` (**Mosaic 10×10 / Blur mờ mịn**), `Chữ` (nền pill / chữ trần), và **`Tẩy` (`E`)**.
  - Khung nền gradient kiểu CleanShot (`Cực quang`, `Đại dương`, `Hoàng hôn`, `Rừng đêm`, `Đêm`), `Undo/Redo`, `Xóa hết`, kính lúp 5× trước khi cắt, **`OCR` tự chép Clipboard** và **`Chép ảnh` / `Lưu PNG`**.
  - Thanh kết quả OCR luôn hiện rõ kể cả khi đã lưu bảng màu Hút màu, có nút chuyển nhanh `Màu ⇄ OCR`.
- **Nhận diện chính xác nguồn nhạc nền (UI Automation):**
  - Quét thẳng các tab trình duyệt chạy nền (`Chrome_WidgetWin_1`, `MozillaWindowClass`) để hiển thị đúng **`Spotify`**, **`YouTube`**, **`YouTube Music`**, **`SoundCloud`**, **`Zing MP3`**... thay vì `Chrome`.
- **Hẹn giờ trực quan `HH:MM:SS` + `AM/PM` & Chuông tùy chọn:**
  - Gõ số trực tiếp vào từng ô `Giờ / Phút / Giây` (tự nhảy ô), dùng `▲/▼` hoặc lăn chuột.
  - 4 chuông tích hợp (`Dịu nhẹ`, `Sáng trong`, `Báo thức`, `Đồng hồ`) + chọn file **`.mp3 / .wav / .m4a / .flac`** tùy ý.
- **Gửi ĐT (QR) 1 chạm:**
  - Tách thẻ **`Gửi ĐT (QR)`** trực tiếp ra tab **Tiện ích** và **Cài đặt → Quay & Chụp màn hình**.
  - Nút **`+ Chọn tệp từ máy...`** tạo mã QR ngay không cần qua Shelf; truyền file lớn dạng streaming tiết kiệm RAM.
- **8 âm thanh chill stereo 44.1 kHz MP3** (Media Foundation + `waveOut`) + chọn nhạc nền cá nhân.
- **Đa ngôn ngữ 5 thứ tiếng (`VI · EN · JA · KO · ZH`)** đổi nóng không cần khởi động lại.
- **Giao diện & chuyển động mượt 60–120fps:**
  - NavBar pill lướt mượt, thanh kéo dọc tương tác ở sidebar Cài đặt, 3 mức kích thước khác biệt rõ (`Nhỏ gọn 440×246` · `Tiêu chuẩn 564×292` · `Rộng rãi 654×324`).
  - Sửa dứt điểm lỗi tràn nút `Mở nhanh` ở Tiện ích và lỗi chữ `RAM` đè nhãn trong Widget CPU/RAM.
  - Chế độ **kéo thả tự do** cho viên thuốc nổi + ống hút màu kính lúp 11×11 pixel.

---

## [v1.0.0] — 2026-12-28
- Bản phát hành đầu tiên viết 100% bằng Rust thuần + Direct2D 1.1 (13 tab Notch, 11 mục Cài đặt, linh vật mèo Mẻ, AI Chat, SMTC karaoke, quay/chụp MP4/PNG, DPAPI Vault & OTP 2FA).
