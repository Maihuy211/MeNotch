# Changelog

All notable changes to **MeNotch** are documented in this file.

---

## [v1.1.0] — 2026-12-29

### Added
- **Full-Screen Snip, Highlight, Blur & OCR Studio:**
  - 3-row floating dock with **12 vector tools**: `Crop` (`1:1`, `16:9`, `4:3`), optical `Highlighter` (Multiply blend on light surfaces, soft glow on dark), `Spotlight`, `Pen`, `Arrow`, pixel `Ruler`, `Rectangle`, `Ellipse`, auto-incrementing `Step Badges ①`, `Pixelate / Blur` toggle (10×10 Mosaic or smooth Box Blur), `Text` (pill badge or plain), and smart vector `Eraser (E)`.
  - 5 CleanShot-style gradient backdrops (`Aurora`, `Ocean`, `Sunset`, `Forest`, `Midnight`), Undo/Redo, Clear All, 5× pre-crop loupe, auto-copy **OCR**, **Copy Image (`CF_DIB`)**, and **Save PNG**.
  - Persistent OCR output bar visible even when saved eyedropper colors exist, with a quick `Colors ⇄ OCR` toggle.
- **Accurate Background Browser Media Detection (Windows UI Automation):**
  - Inspects background browser tabs (`Chrome_WidgetWin_1`, `MozillaWindowClass`) to identify **`Spotify`**, **`YouTube`**, **`YouTube Music`**, **`SoundCloud`**, **`Zing MP3`**, and more instead of displaying a generic browser name.
- **Visual `HH:MM:SS` + `AM/PM` Task Reminder Picker & Custom Ringtones:**
  - Supports direct 2-digit keyboard typing (auto-advances across Hour, Minute, and Second; `A`/`P` toggles AM/PM), `▲/▼` stepper buttons, mouse wheel scrolling, and Arrow/Tab keys.
  - Added 4 built-in ringtones (*Gentle*, *Crisp*, *Alarm*, *Chime*) plus custom **`.mp3 / .wav / .m4a / .flac`** selection moved cleanly into **Settings → Multi-Source Notifications**.
- **Direct One-Click LAN QR File Sharing:**
  - Separated **`Send to Phone (QR)`** into its own top-row card in **Utilities** and quick-action cards in **Settings → Capture & Recording Studio**.
  - Added a direct **`+ Choose file...`** picker and upgraded the local HTTP server to stream large files (`std::io::copy`) with RFC 5987 UTF-8 filenames.
- **8 Embedded 44.1 kHz Stereo Chill MP3 Loops:**
  - Lo-fi, Night Rain, Ocean Waves, Fireplace, Night Forest, Brown Noise, Café, and Theta Waves decoded via Windows Media Foundation + `waveOut`, plus custom user audio file support.
- **5-Language Localization (`VI · EN · JA · KO · ZH`):**
  - Instant hot-switching across all UI elements without restarting.
- **11×11 Pixel Magnifier Eyedropper:**
  - Live color loupe, automatic `#HEX` clipboard copy, and 12-color history palette.
- **Free-Floating Draggable Pill Mode:**
  - Floating Pill can now be dragged freely anywhere on screen with saved coordinates, while Classic Notch remains anchored at the top edge.
- **CI/CD & Code Signing Readiness:**
  - Integrated **SignPath.io** (`SignPath/github-action-submit-signing-request@v1`) into `.github/workflows/release.yml` (gated behind `vars.SIGNPATH_ENABLED == 'true'`).
  - Added automatic **`SHA256SUMS.txt`** generation in `scripts/package-release.ps1` and published [CODE-SIGNING.md](CODE-SIGNING.md).

### Changed & Fixed
- Smooth 60–120 fps animated navigation pill and interactive draggable vertical scrollbar in Settings.
- Distinct expanded size presets: **`Compact (440×246)`**, **`Standard (564×292)`**, and **`Wide (654×324)`**.
- Fixed `Quick Launch` button overflow in **Utilities** and `RAM` label overlap in the CPU/RAM hardware widget.
- Added **Code Signing Policy** section to `README.md` acknowledging the SignPath Foundation.

---

## [v1.0.0] — 2026-12-28

### Initial Release
- 100% pure native Rust + Direct2D 1.1 / DirectWrite / DirectComposition desktop notch for Windows 10/11.
- 13 Notch tabs, 11 Settings sections, interactive **Mẻ** cat mascot, multi-provider AI Chat with DPAPI key storage, SMTC player with LRCLIB karaoke lyrics, H.264 MP4/PNG screen capture, local TOTP 2FA vault, and Capture Shield (`WDA_EXCLUDEFROMCAPTURE`).
