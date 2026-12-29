# Ký số Windows (Code Signing) với SignPath.io

Vì sao **Windows 11 Smart App Control** chặn `MeNotch.exe` tải từ GitHub?
- Mọi file `.exe` chưa có chữ ký số thương mại (Code Signing Certificate) đều bị Windows 11 báo *"could not verify its publisher"*.
- **MeNotch** phát hành theo giấy phép mã nguồn mở **MIT**, đủ điều kiện đăng ký **SignPath Foundation (miễn phí)** để tự động ký số `MeNotch.exe` ngay trong GitHub Actions.

---

## Quy trình kích hoạt SignPath.io (chỉ làm 1 lần)

1. **Đăng ký dự án mã nguồn mở (miễn phí):**
   - Truy cập **https://signpath.org/about/** → bấm **Apply for free code signing**.
   - Cung cấp link repo công khai: `https://github.com/Maihuy211/MeNotch` (giấy phép `MIT`).
2. **Tạo Project & Signing Policy trên SignPath:**
   - Tạo Project slug (ví dụ `menotch`).
   - Liên kết GitHub Actions repository `Maihuy211/MeNotch`.
   - Tạo Signing Policy có slug **`release-signing`** (khớp với `.github/workflows/release.yml`).
3. **Khai báo biến & bí mật trong GitHub Repo:**
   Vào **Settings → Secrets and variables → Actions**:
   - **Secrets:**
     - `SIGNPATH_API_TOKEN` — API token từ SignPath.
   - **Variables:**
     - `SIGNPATH_ORG_ID` — Organization ID trên SignPath.
     - `SIGNPATH_PROJECT_SLUG` — Project slug (ví dụ `menotch`).
     - `SIGNPATH_ENABLED` — đặt thành **`true`** để bật ký số tự động.
4. **Phát hành bản đã ký:**
   - Đẩy tag mới (ví dụ `git tag v1.1.0 && git push origin v1.1.0 --force`) hoặc chạy thủ công workflow **`Build & Release MeNotch Windows Portable ZIP`** trong tab **Actions**.
   - Workflow sẽ tự build → gửi `MeNotch.exe` sang SignPath ký → đóng gói lại `.zip` + tạo **`SHA256SUMS.txt`** → đính kèm lên GitHub Releases.

---

## Chính sách ký mã (Code Signing Policy)
- Dự án **MeNotch** cam kết chỉ ký các bản build công khai, tái lập được trực tiếp từ mã nguồn trên nhánh chính của `https://github.com/Maihuy211/MeNotch` thông qua GitHub Actions.
- **Không** đưa mã độc, telemetry ẩn hay thư viện đóng không rõ nguồn gốc vào bản phát hành.
- **Người duyệt (Reviewers / Approvers):** chủ sở hữu repository `Maihuy211`.

---

## Cách mở tạm thời khi chưa ký số xong
Nếu Windows 11 **Smart App Control** vẫn chặn bản chưa ký:
1. Chuột phải vào **`MeNotch-v1.1.0-win-x64.zip`** (hoặc `MeNotch.exe`) → **Properties** → tích **Unblock** → **OK**.
2. Hoặc tự build cục bộ bằng `cargo build --release` (không gắn nhãn tải từ Internet).
3. Có thể đối chiếu mã băm toàn vẹn qua file **`SHA256SUMS.txt`** đi kèm trong Release.
