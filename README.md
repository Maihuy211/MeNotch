<div align="center">

<img src="docs/assets/cat-mascot.png" alt="MeNotch Mẻ Mascot" width="96" />

# MeNotch

**An ultra-lightweight Dynamic Notch & floating pill utility for Windows 10/11 — 100% pure Rust + Direct2D 1.1**

[![Version](https://img.shields.io/badge/version-v1.1.0-38bdf8?style=flat-square)](releases/MeNotch-v1.1.0-win-x64.zip)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0ea5e9?style=flat-square)](INSTALL.md)
[![RAM](https://img.shields.io/badge/RAM-~18%E2%80%9326%20MB-34d399?style=flat-square)](#performance)
[![Size](https://img.shields.io/badge/EXE-~3.9%20MB-a78bfa?style=flat-square)](releases/MeNotch-v1.1.0-win-x64.zip)
[![License](https://img.shields.io/badge/license-MIT-fbbf24?style=flat-square)](LICENSE)

[**Download v1.1.0 (.zip)**](releases/MeNotch-v1.1.0-win-x64.zip) · [**Demo Video (16:9)**](docs/assets/menotch-v1.1.0-demo.mp4) · [**Vertical Reel (9:16)**](docs/assets/menotch-v1.1.0-demo-vertical.mp4) · [**What's New**](CHANGELOG.md) · [**Features**](FEATURES.md) · [**Install & Guide**](INSTALL.md) · [**Microsoft Store (MSIX)**](MICROSOFT-STORE.md) · [**Privacy**](PRIVACY.md) · [**Code Signing**](CODE-SIGNING.md) · [**MIT**](LICENSE)

<br />

<a href="docs/assets/menotch-v1.1.0-demo.mp4">
  <img src="docs/assets/menotch-v1.1.0-demo-thumb.png" alt="MeNotch v1.1.0 60fps Interactive Demo" width="760" />
</a>

<sub>▶ Click preview to watch the <strong>46-second 60fps demo</strong> (<a href="docs/assets/menotch-v1.1.0-demo.mp4">16:9 HD</a> · <a href="docs/assets/menotch-v1.1.0-demo-vertical.mp4">9:16 Vertical</a>)</sub>

</div>

---

## Overview

**MeNotch** transforms the top edge of your Windows desktop into a smooth 60–120 fps **Dynamic Notch** (or a freely draggable **Floating Pill**), accompanied by **Mẻ** — an interactive cat mascot whose eyes follow your cursor in real time.

Built **100% in pure native Rust with Direct2D 1.1, DirectWrite, and DirectComposition** — no Electron, no WebView2, and no .NET Runtime:

- **Tiny footprint:** a single `~3.9 MB` portable executable (including 8 embedded 44.1 kHz stereo ambient audio loops), consuming only **`~18–26 MB` of private RAM**.
- **Stays out of your way:** smart auto-collapse and click-through behavior when running fullscreen apps or games.
- **Privacy first:** zero telemetry; AI API keys and 2FA/TOTP secrets are encrypted locally with **Windows DPAPI**.
- **Multi-language UI:** instant hot-switching across **English, Vietnamese, Japanese, Korean, and Chinese** (`VI · EN · JA · KO · ZH`) with no restart required.

---

## Highlights in `v1.1.0`

| Feature | Description |
| :--- | :--- |
| **Snip, Highlight, Blur & OCR Studio** | Full-screen region capture with a 3-row floating dock and **12 vector tools**: `Crop` (`1:1 / 16:9 / 4:3`), optical `Highlighter` (Multiply blend on light backgrounds, soft glow on dark), `Spotlight`, `Pen`, `Arrow`, pixel `Ruler`, `Rectangle`, `Ellipse`, auto-incrementing `Step Badges ①`, `Pixelate / Blur` toggle (10×10 Mosaic or smooth blur), `Text` (pill or plain), and smart vector `Eraser (E)`. Includes 5 gradient backdrops, Undo/Redo, 5× loupe, Copy Image (`CF_DIB`), Save PNG, and **auto-copy OCR**. |
| **Accurate Background Media Detection** | Uses **Windows UI Automation** to inspect background tabs in Chrome, Edge, and Firefox so the player correctly identifies **`Spotify`**, **`YouTube`**, **`YouTube Music`**, **`SoundCloud`**, **`Zing MP3`**, and more — even while you browse another tab. |
| **Visual Task Time Picker & Custom Alarms** | 12-hour **`HH : MM : SS` + `AM / PM`** picker supporting direct keyboard typing, `▲/▼` buttons, and mouse wheel scrolling. Comes with **4 built-in ringtones** plus custom **`.mp3 / .wav / .m4a / .flac`** selection configured inside Settings. |
| **One-Click LAN QR File Share** | Dedicated **`Send to Phone (QR)`** card in **Utilities** and **Settings**, featuring a direct **`+ Choose file...`** picker and a RAM-efficient streaming local HTTP server for instant transfers over Wi-Fi with no phone app required. |
| **8 Stereo Chill Ambient Loops** | Embedded **44.1 kHz stereo MP3** loops (Lo-fi, Night Rain, Ocean Waves, Fireplace, Night Forest, Brown Noise, Café, Theta Waves) decoded via Windows Media Foundation, plus custom audio file support. |
| **Smooth Motion, Free Drag & 3 Presets** | Fluid 60–120 fps animated navigation pill, draggable vertical scrollbar in Settings, **free-floating draggable pill mode** (saves position automatically), and 3 distinct expanded sizes: **`Compact (440×246)`**, **`Standard (564×292)`**, and **`Wide (654×324)`**. |
| **11×11 Magnifier Eyedropper** | System-wide color picker with a live pixel loupe, automatic `#HEX` clipboard copy, and a 12-slot color history palette. |

See the complete list of changes in **[CHANGELOG.md](CHANGELOG.md)** and the full visual breakdown in **[FEATURES.md](FEATURES.md)**.

---

## Feature Modules at a Glance

- **13 Notch Tabs:** `Music (SMTC + LRCLIB Karaoke)` · `AI Chat (Gemini / OpenAI / Claude / Groq)` · `Calendar & Tasks` · `Notifications` · `Widgets (Weather, CPU, RAM, Battery, Network)` · `Audio Mixer (WASAPI)` · `Pomodoro & Focus` · `Laptop Controls & Ambient Sound` · `Studio (PNG / H.264 MP4 / Teleprompter / QR Share)` · `Shelf & Clipboard History` · `Security Vault (TOTP 2FA / Capture Shield / Link Quarantine)` · `AI Coding Agents` · `Utilities (OCR, Snip Studio, QR Share, Eyedropper, Quick Notes, Lock PC)`.
- **11 Settings Sections:** Appearance & Aura · Shape, Surfaces & Free-Drag · Mascot Customization · Pinned Tabs · Multi-Source Notifications & Alarm Ringtones · Audio & Ambient Sound · AI Chat & DPAPI Keys · Capture & Recording Studio · AI Coding Agents · Security & Performance · About & Shortcuts.

---

## Download & Quick Start

1. Download the latest portable archive: **[`MeNotch-v1.1.0-win-x64.zip`](releases/MeNotch-v1.1.0-win-x64.zip)** *(or visit the **Releases** page on GitHub)*.
2. Extract it to any folder (for example `C:\Apps\MeNotch`).
3. Run **`MeNotch.exe`** — press **`Ctrl + Alt + N`** or hover at the top edge of your screen to expand.
4. *(Optional)* Open **Settings → Security & Performance** to enable **Start with Windows**.

> **Windows 11 Smart App Control warning?** Right-click the `.zip` or `.exe` → **Properties** → check **Unblock** → **OK** (or build from source below).

---

## Code Signing Policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). *(See full policy, setup instructions, and approvers in [CODE-SIGNING.md](CODE-SIGNING.md).)*

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Alt + N` | Expand / collapse MeNotch |
| `Ctrl + Alt + M` | Toggle system microphone mute |
| `Ctrl + Alt + S` | Toggle Capture Shield (hide MeNotch during screen sharing) |
| **Snip Studio** | `1–9, 0, T, E` select tool · `B` cycle gradient backdrop · `Shift` constrain line / 45° · `Mouse Wheel` adjust stroke size · `Ctrl+Z / Ctrl+Y` Undo / Redo · `Ctrl+C` copy image · `Ctrl+S` save PNG |

---

## Performance

| Metric | Measured Value (`v1.1.0`) |
| :--- | :--- |
| `MeNotch.exe` size | **`~3.9 MB`** *(includes 8 embedded 44.1 kHz stereo MP3 loops)* |
| Idle private RAM | **`~18–26 MB`** |
| Rendering engine | Direct2D 1.1 + DirectWrite + DirectComposition |
| External runtime dependencies | **0** (no WebView2, no .NET, no Electron) |
| Supported OS | Windows 10 (2004+) / Windows 11 (x64) |

---

## Build from Source

```powershell
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch
cargo test
cargo build --release
.\scripts\install-local.ps1
```

---

## License

Released under the **[MIT License](LICENSE)** — Copyright (c) 2026 Maihuy211.
