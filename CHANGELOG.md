# Changelog

All notable changes to **MeNotch** are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and Semantic Versioning.

---

## Quick Comparison: `v1.0.0` vs `v1.1.0`

| Feature Area | `v1.0.0` | `v1.1.0` |
| :--- | :--- | :--- |
| **Snip & OCR Studio** | Basic region capture & OCR | **12-tool vector studio** (Crop, Highlighter, Spotlight, Pen, Arrow, Ruler, Rect, Ellipse, Step Badges, 10×10 Mosaic/Blur, Text, Eraser), 5 gradients, 5× loupe, Undo/Redo, auto-copy OCR |
| **Media Tab Detection** | Generic browser name (`Chrome`) | **Windows UI Automation** detects real background services (`Spotify`, `YouTube`, `YouTube Music`, `SoundCloud`, `Zing MP3`) |
| **Calendar & Alarms** | Plain text time input | **Visual `HH:MM:SS` + `AM/PM` picker** (direct typing, steppers, mouse wheel) + **4 built-in ringtones** & custom MP3/WAV/M4A/FLAC files |
| **Wi-Fi QR File Share** | Indirect via Shelf | Dedicated **`Send to Phone (QR)`** card with direct **`+ Choose file...`** picker & streaming HTTP server |
| **Ambient Focus Audio** | Basic synthesized audio | **8 embedded 44.1 kHz stereo MP3 loops** + custom user audio files |
| **Languages** | Single language | **5 instant languages** (`EN · VI · JA · KO · ZH`) with zero restart |
| **Window Modes & Sizing** | Fixed top-edge notch | Added **Free-Floating Draggable Pill** & 3 distinct presets (`Compact`, `Standard`, `Wide`) |
| **Eyedropper Tool** | — | **11×11 magnifier eyedropper** with auto `#HEX` copy & 12-slot color palette |
| **Distribution** | Manual ZIP | **Microsoft Store MSIX pipeline**, **SignPath.io** CI integration & `SHA256SUMS.txt` |

---

## [v1.1.0] — 2026-12-29

### Added
- **Full-Screen Snip, Highlight, Blur & OCR Studio:**
  - 3-row floating dock with **12 vector tools**: `Crop` (`1:1 / 16:9 / 4:3`), optical `Highlighter` (Multiply blend on light backgrounds, soft glow on dark), `Spotlight`, `Pen`, `Arrow`, pixel `Ruler`, `Rectangle`, `Ellipse`, auto-incrementing `Step Badges ①`, `Pixelate / Blur` (10×10 Mosaic or smooth Box Blur), `Text` (pill badge or plain), and smart vector `Eraser (E)`.
  - 5 gradient backdrops (`Aurora`, `Ocean`, `Sunset`, `Forest`, `Midnight`), Undo/Redo, Clear All, 5× pre-crop loupe, auto-copy **Windows OCR**, **Copy Image (`CF_DIB`)**, and **Save PNG**.
  - Persistent OCR output bar visible even when eyedropper colors are saved, with a quick `Colors ⇄ OCR` toggle.
- **Accurate Background Browser Media Detection (Windows UI Automation):**
  - Inspects background browser tabs (`Chrome_WidgetWin_1`, `MozillaWindowClass`) so the player displays the actual playing service (`Spotify`, `YouTube`, `YouTube Music`, `SoundCloud`, `Zing MP3`, etc.) instead of a generic browser label.
- **Visual `HH:MM:SS` + `AM/PM` Task Reminder Picker & Custom Ringtones:**
  - Direct 2-digit keyboard typing (auto-advances across Hour, Minute, Second; `A`/`P` toggles AM/PM), `▲/▼` stepper buttons, mouse wheel scrolling, and Arrow/Tab navigation.
  - 4 built-in ringtones (*Gentle*, *Crisp*, *Alarm*, *Chime*) plus custom **`.mp3 / .wav / .m4a / .flac`** ringtone selection inside **Settings → Multi-Source Notifications**.
- **One-Click LAN Wi-Fi QR File Sharing:**
  - Dedicated **`Send to Phone (QR)`** card in **Utilities** and **Settings → Capture & Recording Studio** with a direct **`+ Choose file...`** picker.
  - Upgraded local HTTP server to stream large files (`std::io::copy`) with RFC 5987 UTF-8 filenames.
- **8 Embedded 44.1 kHz Stereo Chill MP3 Loops:**
  - Lo-fi, Night Rain, Ocean Waves, Fireplace, Night Forest, Brown Noise, Café, and Theta Waves decoded via Windows Media Foundation + `waveOut`, plus custom user audio file support.
- **5-Language Localization (`EN · VI · JA · KO · ZH`):**
  - Instant hot-switching across the entire UI with no restart required.
- **11×11 Pixel Magnifier Eyedropper:**
  - Live magnifier loupe, automatic `#HEX` clipboard copy, and 12-color history palette.
- **Free-Floating Draggable Pill Mode:**
  - Floating Pill can be dragged anywhere on screen with persisted coordinates (`free_pos_x` / `free_pos_y`), while Classic Notch stays anchored at the top edge.
- **Microsoft Store & Code Signing Pipeline:**
  - Added MSIX packaging (`packaging/msix/`, `.github/workflows/msix.yml`, `scripts/package-msix.ps1`) with dual `StartupTask` + Registry startup support.
  - Integrated **SignPath.io** (`SignPath/github-action-submit-signing-request@v1`) into `.github/workflows/release.yml` (gated behind `vars.SIGNPATH_ENABLED == 'true'`).
  - Added automatic `SHA256SUMS.txt` generation in `scripts/package-release.ps1`, plus `CODE-SIGNING.md` and `PRIVACY.md`.

### Changed & Fixed
- Synchronized collapsed and expanded Notch / **Mẻ** mascot theme colors (removed amber override in `AppState::glow_palette()` when the microphone was in use).
- Smooth 60–120 fps animated navigation pill and interactive draggable vertical scrollbar in Settings.
- Distinct expanded size presets: **`Compact (440×246)`**, **`Standard (564×292)`**, and **`Wide (654×324)`**.
- Fixed `Quick Launch` button overflow in **Utilities** and `RAM` label overlap in the CPU/RAM hardware widget.
- Added English documentation across `README.md`, `FEATURES.md`, `INSTALL.md`, `PRIVACY.md`, `MICROSOFT-STORE.md`, and `CODE-SIGNING.md`.

---

## [v1.0.0] — 2026-12-28

### Initial Release
- 100% pure native Rust + Direct2D 1.1 / DirectWrite / DirectComposition Dynamic Notch for Windows 10/11 (~0.6 MB portable ZIP, zero external runtimes).
- 13 Notch tabs and 11 Settings sections covering Music (SMTC + LRCLIB karaoke lyrics), AI Chat (multi-provider with DPAPI key encryption), Calendar & Tasks, Multi-Source Notifications, Hardware Vitals & Widgets, WASAPI Audio Mixer, Pomodoro & Focus, Laptop Controls, Screen Capture Studio (PNG / H.264 MP4), Shelf & Clipboard History, Security Vault (TOTP 2FA & Capture Shield via `WDA_EXCLUDEFROMCAPTURE`), AI Coding Agent detection, and Quick Utilities.
- Interactive **Mẻ** cat mascot with real-time cursor-tracking eyes.
