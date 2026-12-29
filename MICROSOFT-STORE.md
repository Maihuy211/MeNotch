# Publishing MeNotch to the Microsoft Store (Free MSIX Guide)

Submitting **MeNotch** as an **MSIX package** is the easiest, completely **free** way to distribute on Windows 11 with **zero Smart App Control warnings** — Microsoft automatically code-signs your MSIX during certification and hosts/updates it on the Store CDN.

---

## 1. Register a Free Developer Account
1. Open **[Microsoft Partner Center](https://partner.microsoft.com/dashboard)** and sign in with your Microsoft account.
2. Select **Windows & Xbox** → **Individual** account (free, no registration fee — requires government ID + selfie verification).

## 2. Reserve the App Name & Copy Product Identity
1. Go to **Apps and games** → **New product** → **MSIX or PWA app**.
2. Reserve the name **`MeNotch`**.
3. Open **Product management → Product identity** and copy these exact 3 values:
   - **Package/Identity/Name** (e.g. `12345Maihuy211.MeNotch`)
   - **Package/Identity/Publisher** (e.g. `CN=XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX`)
   - **Package/Properties/PublisherDisplayName** (e.g. `Maihuy211`)

## 3. Build the `.msix` Package (Two Options)

### Option A — Automated GitHub Actions (Recommended, No Local SDK Needed)
1. Go to your GitHub repo → **Actions** → **`Build MeNotch MSIX for Microsoft Store`**.
2. Click **Run workflow** and paste the 3 values from Step 2 (or save them as repository variables `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER_CN`, `MSIX_PUBLISHER_DISPLAY_NAME`).
3. Download the generated **`MeNotch-v1.1.0-x64.msix`** artifact from the completed workflow run.

### Option B — Build Locally (Requires Windows 10/11 SDK)
```powershell
.\scripts\package-msix.ps1 `
  -Version "1.1.0.0" `
  -IdentityName "YOUR_IDENTITY_NAME" `
  -PublisherCN "CN=YOUR_PUBLISHER_GUID" `
  -PublisherDisplayName "YOUR_DISPLAY_NAME"
```
Output: `release-artifacts\MeNotch-v1.1.0.0-x64.msix`

---

## 4. Upload & Submit on Partner Center
1. **Packages:** upload `MeNotch-v1.1.0.0-x64.msix`. *(Microsoft automatically signs it after certification — no paid certificate required!)*
2. **Properties:**
   - **Category:** `Utilities & tools` (subcategory: `Productivity` or `File management`)
   - **Privacy Policy URL:** `https://github.com/Maihuy211/MeNotch/blob/main/PRIVACY.md`
3. **Age ratings:** complete the quick IARC questionnaire (MeNotch is suitable for all ages).
4. **Store listings (English):**
   - Upload screenshots from `docs/assets/v1/` and poster `docs/assets/menotch-v1.1.0-demo-thumb.png`.
   - Copy feature overview from `README.md` and `FEATURES.md`.
5. **Submission options → Notes for certification:** copy-paste the text below.

---

## Copy-Paste: Notes for Certification

```text
MeNotch is a lightweight open-source (MIT) native Rust + Direct2D desktop notch utility for Windows 10/11.
Source code: https://github.com/Maihuy211/MeNotch

Why runFullTrust is required:
- MeNotch renders a frameless top-edge desktop overlay (Dynamic Notch / Floating Pill) and global hotkeys (Ctrl+Alt+N, Ctrl+Alt+M, Ctrl+Alt+S).
- It uses Win32/Direct2D/DirectComposition, WASAPI per-app volume mixing, PDH CPU counters, GDI screen capture for the built-in Snip/OCR Studio, DPAPI local encryption for user-supplied API keys/2FA secrets, and Windows UI Automation to read background browser tab titles (solely to identify Spotify Web / YouTube media sessions).

Why userNotificationListener is required:
- Optionally mirrors incoming Windows Toast notifications inside the notch UI locally on the device. Nothing is transmitted externally.

Startup behavior:
- Uses Windows StartupTask ("MeNotchStartupTask") declared in AppxManifest.xml and disabled by default. Users can opt in from Settings -> Security & Performance.

Privacy:
- Zero telemetry or backend servers. Privacy policy: https://github.com/Maihuy211/MeNotch/blob/main/PRIVACY.md
```
