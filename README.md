<div align="center">

<img src="docs/assets/cat-mascot.png" alt="MeNotch Mẻ Mascot" width="96" />

# MeNotch

**An ultra-lightweight Dynamic Notch & Floating Pill for Windows 10/11 — 100% pure Rust + Direct2D 1.1**

[![Version](https://img.shields.io/badge/version-v1.1.0-38bdf8?style=flat-square)](https://github.com/Maihuy211/MeNotch/releases/tag/v1.1.0)
[![Microsoft Store](https://img.shields.io/badge/Microsoft%20Store-In%20Certification-0078d4?style=flat-square&logo=windows)](MICROSOFT-STORE.md)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-0ea5e9?style=flat-square)](INSTALL.md)
[![RAM](https://img.shields.io/badge/RAM-~18%E2%80%9326%20MB-34d399?style=flat-square)](#performance)
[![Size](https://img.shields.io/badge/EXE-~3.9%20MB-a78bfa?style=flat-square)](https://github.com/Maihuy211/MeNotch/releases/latest)
[![License](https://img.shields.io/badge/license-MIT-fbbf24?style=flat-square)](LICENSE)

[**Download v1.1.0**](https://github.com/Maihuy211/MeNotch/releases/tag/v1.1.0) · [**Compare v1.0.0 vs v1.1.0**](#whats-changed-v100--v110) · [**Demo Video (16:9)**](docs/assets/menotch-v1.1.0-demo.mp4) · [**Features**](FEATURES.md) · [**Changelog**](CHANGELOG.md) · [**Install Guide**](INSTALL.md) · [**Microsoft Store**](MICROSOFT-STORE.md) · [**Privacy**](PRIVACY.md) · [**Code Signing**](CODE-SIGNING.md)

<br />

<a href="docs/assets/menotch-v1.1.0-demo.mp4">
  <img src="docs/assets/menotch-v1.1.0-demo-thumb.png" alt="MeNotch v1.1.0 Interactive Demo" width="820" />
</a>

<sub>▶ Click preview to watch the <strong>46-second 60fps demo</strong> (<a href="docs/assets/menotch-v1.1.0-demo.mp4">16:9 HD</a> · <a href="docs/assets/menotch-v1.1.0-demo-vertical.mp4">9:16 Vertical</a>)</sub>

</div>

---

## Overview

**MeNotch** transforms the top edge of your Windows 10/11 desktop into a fluid **60–120 fps Dynamic Notch** — or a freely draggable **Floating Pill** — accompanied by **Mẻ**, an interactive cat mascot whose eyes follow your cursor in real time.

Engineered **100% in pure native Rust with Direct2D 1.1, DirectWrite, and DirectComposition** — zero Electron, zero WebView2, zero .NET Runtime, and zero telemetry:

- **Tiny footprint:** A single `~3.9 MB` portable executable (with 8 embedded 44.1 kHz stereo ambient audio loops), using only **`~18–26 MB` of private RAM**.
- **Built for daily flow:** Smart auto-collapse and click-through when running fullscreen apps or games.
- **Privacy first:** All AI API keys and 2FA TOTP secrets are encrypted locally with **Windows DPAPI**. Nothing leaves your PC without your action.
- **Global & customizable:** Instant hot-switching across **English, Vietnamese, Japanese, Korean, and Chinese** (`EN · VI · JA · KO · ZH`), Dark & Light themes, 5 surface materials, and 3 size presets.

---

## Real App Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/01-music-liquid-glass.png" alt="Dynamic Notch & Live Media" width="100%" /><br />
      <sub><strong>Dynamic Notch & Live Media</strong> — Liquid glass surface, Windows SMTC & album aura</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/02-music-lyrics-karaoke.png" alt="60 fps Synced Karaoke Lyrics" width="100%" /><br />
      <sub><strong>60 fps Synced Karaoke Lyrics</strong> — Real-time LRCLIB sync & background tab detection</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/04-studio-capture.png" alt="12-Tool Snip, Edit & OCR Studio" width="100%" /><br />
      <sub><strong>12-Tool Snip, Edit & OCR Studio</strong> — Highlighter, Blur/Mosaic, Step Badges & Windows OCR</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/03-ai-chat-conversation.png" alt="Multi-Model AI Chat" width="100%" /><br />
      <sub><strong>Multi-Model AI Chat</strong> — Gemini, GPT-4o, Claude & Groq with local DPAPI keys</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/05-tasks-calendar.png" alt="Calendar & Visual HH:MM:SS Alarms" width="100%" /><br />
      <sub><strong>Calendar & Visual Alarms</strong> — HH:MM:SS + AM/PM picker & custom ringtones</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/08-utilities.png" alt="Power Utilities & 2FA Vault" width="100%" /><br />
      <sub><strong>Power Utilities & 2FA Vault</strong> — LAN Wi-Fi QR sharing, 11×11 eyedropper & TOTP vault</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/09-settings-mascot-dark.png" alt="Settings Dark Theme & Mẻ Studio" width="100%" /><br />
      <sub><strong>Settings — Dark Theme & Mẻ Studio</strong> — Mascot expressions, surfaces & anchors</sub>
    </td>
    <td width="50%" align="center">
      <img src="docs/assets/store-screenshots/10-settings-light-theme.png" alt="Settings Light Theme" width="100%" /><br />
      <sub><strong>Settings — Light Theme</strong> — High-contrast surfaces & 5 instant languages</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="docs/assets/store-screenshots"><strong>Browse all 20 real app screenshots →</strong></a>
</p>

---

## What's Changed: `v1.0.0` → `v1.1.0`

| Area | `v1.0.0` (Initial Release) | `v1.1.0` (Current Release) |
| :--- | :--- | :--- |
| **Screen Capture & OCR** | Basic region screenshot & simple OCR | **Full-screen 12-tool Snip Studio** (Crop, Highlighter, Spotlight, Pen, Arrow, Pixel Ruler, Rect, Ellipse, Step Badges `①`, 10×10 Mosaic/Blur, Text, Eraser `E`), 5 gradient backdrops, Undo/Redo, 5× loupe & auto-copy OCR |
| **Browser Media Detection** | Generic browser app name (e.g. `Chrome`) | **Windows UI Automation** detects real background services (`Spotify`, `YouTube`, `YouTube Music`, `SoundCloud`, `Zing MP3`) even on inactive tabs |
| **Calendar & Alarms** | Text-based time input | **Visual 12-hour `HH:MM:SS` + `AM/PM` picker** (direct typing, `▲/▼` buttons, mouse wheel) + **4 built-in ringtones** & custom `.mp3/.wav/.m4a/.flac` alarms in Settings |
| **File Sharing (QR)** | Required routing through Shelf | Dedicated **`Send to Phone (QR)`** card with direct **`+ Choose file...`** picker & streaming HTTP server (zero phone app required) |
| **Ambient Focus Audio** | Basic synthesized audio | **8 embedded 44.1 kHz stereo chill MP3 loops** (Lo-fi, Night Rain, Ocean, Fireplace, Forest, Brown Noise, Café, Theta Waves) + custom user audio files |
| **Localization** | Single language | **5 instant languages** with no restart required (`EN · VI · JA · KO · ZH`) |
| **Window Modes & Sizes** | Top-anchored Classic Notch | Added **Free-Floating Draggable Pill** (persists position) & **3 distinct presets**: `Compact (440×246)`, `Standard (564×292)`, `Wide (654×324)` |
| **Color Picking** | Not included | **11×11 magnifier eyedropper** with live hex copy & 12-slot palette |
| **Distribution & Signing** | Manual ZIP release | **Microsoft Store MSIX packaging** (`In Certification`), **SignPath.io** workflow integration & `SHA256SUMS.txt` |
| **Binary Size** | `~0.6 MB` ZIP | `~2.9 MB` ZIP (`~3.9 MB` EXE including all 8 stereo MP3 loops) |

See full release notes on the **[Releases page](https://github.com/Maihuy211/MeNotch/releases)** and in **[CHANGELOG.md](CHANGELOG.md)**.

---

## Feature Modules

- **13 Notch Tabs:** `Music (SMTC + LRCLIB Karaoke)` · `AI Chat (Gemini / OpenAI / Claude / Groq)` · `Calendar & Tasks` · `Notifications` · `Widgets (Weather, CPU, RAM, Battery, Network)` · `Audio Mixer (WASAPI)` · `Pomodoro & Focus` · `Laptop Controls & Ambient Sound` · `Studio (PNG / H.264 MP4 / Teleprompter / QR Share)` · `Shelf & Clipboard History` · `Security Vault (TOTP 2FA / Capture Shield / Link Quarantine)` · `AI Coding Agents` · `Utilities (OCR, Snip Studio, QR Share, Eyedropper, Quick Notes, Lock PC)`.
- **11 Settings Sections:** Appearance & Aura · Shape, Surfaces & Free-Drag · Mascot Customization · Pinned Tabs · Multi-Source Notifications & Alarm Ringtones · Audio & Ambient Sound · AI Chat & DPAPI Keys · Capture & Recording Studio · AI Coding Agents · Security & Performance · About & Shortcuts.

---

## Download & Installation

### Option 1 — Microsoft Store *(Recommended — In Certification)*
MeNotch is currently undergoing Microsoft Store certification (free, Microsoft-signed MSIX package that bypasses Windows 11 Smart App Control). Check **[MICROSOFT-STORE.md](MICROSOFT-STORE.md)** for details.

### Option 2 — Portable Release (GitHub)
1. Download **`MeNotch-v1.1.0-win-x64.zip`** from **[Releases](https://github.com/Maihuy211/MeNotch/releases/tag/v1.1.0)**.
2. Extract to any folder (e.g. `C:\Apps\MeNotch`).
3. Run **`MeNotch.exe`** — hover at the top edge or press **`Ctrl + Alt + N`**.
4. *(Optional)* Enable **Start with Windows** in **Settings → Security & Performance**.

> **Windows 11 Smart App Control prompt?** Right-click the downloaded `.zip` or `.exe` → **Properties** → check **Unblock** → **OK** (or build from source below).

### Option 3 — Build from Source
```powershell
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch
cargo test
cargo build --release
.\scripts\install-local.ps1
```

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Alt + N` | Expand / collapse MeNotch |
| `Ctrl + Alt + M` | Toggle system microphone mute |
| `Ctrl + Alt + S` | Toggle Capture Shield (hide MeNotch from OBS / Zoom / Teams) |
| **Snip Studio** | `1–9, 0, T, E` select tool · `B` cycle gradient backdrop · `Shift` constrain angle · `Mouse Wheel` stroke width · `Ctrl+Z / Ctrl+Y` Undo / Redo · `Ctrl+C` copy image · `Ctrl+S` save PNG |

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

## Code Signing Policy

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). See **[CODE-SIGNING.md](CODE-SIGNING.md)** for full details.

---

## License

Released under the **[MIT License](LICENSE)** — Copyright (c) 2026 Maihuy211.
