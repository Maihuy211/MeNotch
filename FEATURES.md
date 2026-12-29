# Detailed Feature Reference — MeNotch v1.1.0

This document describes all **13 Notch tabs**, **11 Settings sections**, and the full-screen **Snip, Highlight, Blur & OCR Studio**, accompanied by real screenshots from MeNotch.

---

## A. 13 Notch Tabs

### 1. Music (`music`)
- **Windows SMTC media control:** works with Spotify, Chrome, Edge, Cốc Cốc, Firefox, VLC, Apple Music, and other media-session players.
- **Accurate background web player detection:** scans background browser tabs (`Chrome_WidgetWin_1`, `MozillaWindowClass`) via **Windows UI Automation** to identify **`Spotify`**, **`YouTube`**, **`YouTube Music`**, **`SoundCloud`**, **`Zing MP3`**, and more — even when a different tab is active.
- **High-resolution artwork:** filters out generic browser favicons and falls back to iTunes artwork search when a web player omits album art.
- **Synced lyrics (LRCLIB):** displays a frameless lyrics column beside the player with a smooth 60 fps **karaoke sweep effect** synchronized to live SMTC playback timestamps.
- **Click album art** to switch quickly between active media sessions.
- **Dynamic ambient backdrop:** subtly tinted from the currently playing track's cover art.

| Classic Notch | Floating Pill | Synced Lyrics & Karaoke Sweep |
| :---: | :---: | :---: |
| ![Music Classic](docs/assets/v1/music-classic-ears.png) | ![Music Floating](docs/assets/v1/music-floating-pill.png) | ![Lyrics](docs/assets/v1/music-lyrics-karaoke.png) |

---

### 2. AI Chat (`ai`)
- **Multi-provider support:**
  - **Google Gemini (`Gemini 3.5 Flash-Lite`)** — *recommended; fast with a generous free tier via Google AI Studio.*
  - **OpenAI:** `GPT-4o mini`, `GPT-4o` *(requires prepaid OpenAI API credits).*
  - **Anthropic:** `Claude Sonnet 4`.
  - **Groq:** `Llama 3.3 70B` *(fast inference with a free tier).*
- **Clean conversation UI:** fitted user bubbles, frameless AI responses with clean plain-text formatting (strips raw markdown syntax like `**`, `__`, `# `, and backticks), and a one-click **Copy** button under every answer.
- **Multi-thread history:** collapsible left history column to start new conversations, switch threads, delete individual chats, or clear all history.
- **Inline quick calculator:** type `= 125 * 48` directly in the input box for instant evaluation and one-click copy.
- **OCR camera button:** capture text directly from the screen and insert it into the chat prompt.

| Conversation View | Frameless History Sidebar | Inline Quick Calculator |
| :---: | :---: | :---: |
| ![AI Chat](docs/assets/v1/ai-chat-conversation.png) | ![AI History](docs/assets/v1/ai-chat-history.png) | ![AI Calc](docs/assets/v1/ai-chat-quickcalc.png) |

---

### 3. Calendar & Tasks (`tasks`)
- **Monthly calendar grid** (Monday-first) with color indicator dots for days containing scheduled tasks.
- **Visual `HH : MM : SS` + `AM / PM` reminder picker:**
  - Supports **direct 2-digit keyboard typing** (auto-advances between Hour, Minute, and Second; `A`/`P` toggles AM/PM), **`▲/▼` stepper buttons**, **mouse wheel scrolling**, and `Tab`/Arrow key navigation.
  - All data is persisted locally in `%APPDATA%\MeNotch-rs\productivity.json`.
- **Persistent alarm alerts:** when a task's scheduled time arrives, MeNotch expands a flashing reminder banner and repeats the selected alarm sound every 4 seconds until you click **Done**, **+5m**, **Dismiss**, or **Delete**.
- **Configurable alarm ringtones:** choose from 4 built-in sounds (*Gentle*, *Crisp*, *Alarm*, *Chime*) or pick your own `.mp3 / .wav / .m4a / .flac` file inside **Settings → Multi-Source Notifications**.

![Calendar Tasks](docs/assets/v1/tasks-calendar.png)

---

### 4. Notifications (`notifications`)
- Reads live Windows Toast notifications from **Zalo, Lark, Discord, Messenger, Telegram, WhatsApp, browsers**, and built-in system alerts (low battery, high RAM, task reminders).
- **Privacy mode:** hides message bodies inside banners and the list during screen sharing or presentations.
- **Per-app filtering & sound toggle:** enable or disable individual sources and alert chimes.

![Notifications](docs/assets/v1/notifications.png)

---

### 5. Widgets (`widgets`)
- **Live weather** powered by Open-Meteo for your configured city.
- **Real hardware telemetry:** CPU model name read directly from the Windows Registry, Task Manager–accurate CPU utilization via PDH (`% Processor Utility`), RAM usage (`used / total GB` with non-overlapping labels), battery percentage and charging status, and live network upload/download speeds.

![Widgets](docs/assets/v1/widgets-grid.png)

---

### 6. Audio Mixer (`audio`)
- Dedicated sliders for **master speakers**, **microphone input**, and **per-application volume mixing** using Windows WASAPI.

---

### 7. Pomodoro & Focus (`focus`)
- Circular **Pomodoro timer** (`25m` Focus / `5m` Short Break / `15m` Long Break).
- Daily **water intake tracker** (automatically resets each day).
- **Quick countdown presets** (`1m / 3m / 5m / 10m / 15m`).

![Focus Pomodoro](docs/assets/v1/focus-pomo.png)

---

### 8. Laptop & Ambient Sound (`laptop`)
- Quick toggles for **Microphone mute** (`Ctrl+Alt+M`), **Keep Awake**, and **Capture Shield** (`Ctrl+Alt+S`).
- **8 embedded 44.1 kHz stereo MP3 ambient loops:** Lo-fi, Night Rain, Ocean Waves, Fireplace, Night Forest, Brown Noise, Café, and Theta Waves — decoded natively via Windows Media Foundation, with support for importing your own local audio files.
- Quick shortcuts to Windows Settings: Wi-Fi, Bluetooth, Battery Saver, and Airplane Mode.
- Toggle shortcuts for **Warm Light** and **Eco Battery** mode.

![Laptop Tools](docs/assets/v1/laptop-tools.png)

---

### 9. Studio (`studio`)
- **Screen capture (PNG)** and **screen recording (H.264 MP4)** with real-time **1.0×** timestamps.
- Options to **include cursor** and **hide MeNotch while recording**.
- Direct buttons to open **`Pictures\MeNotch`** and **`Videos\MeNotch`**.
- **Teleprompter:** smooth scrolling script overlay positioned right beside your webcam.
- **LAN QR File Share:** spin up a local Wi-Fi download link and QR code to transfer files to your phone without installing any companion app.

![Studio](docs/assets/v1/studio-capture.png)

---

### 10. Shelf & Clipboard (`shelf`)
- **Drag-and-drop file shelf:** temporarily park files on the notch, open them, reveal them in Explorer, or send them via LAN QR code.
- **Clipboard history:** view recent text entries and pin frequently used snippets.

---

### 11. Security Vault (`vault`)
- **Local TOTP / 2FA authenticator (RFC 6238):** stores secrets encrypted with Windows DPAPI and automatically clears copied codes from the clipboard after 30 seconds.
- **Capture Shield (`WDA_EXCLUDEFROMCAPTURE`):** hides MeNotch from OBS, Zoom, Discord, and Teams during screen sharing.
- **Link quarantine** and **self-destructing (TTL) notes**.

---

### 12. AI Coding Agents (`agents`)
- Automatically detects running **AI coding agents** on Windows (Antigravity, Codex CLI, Claude Code, Cursor, Windsurf, Aider, etc.).
- Click any detected agent to jump directly to its window.

---

### 13. Utilities (`utilities`)
- **5 clear top-row action cards:**
  1. **Smart OCR** — drag a region to extract text via Windows Media OCR, auto-copy to clipboard, and view results in a dedicated bar even when saved colors are present (with quick `Colors ⇄ OCR` toggle).
  2. **Capture / Record** — launch the full-screen **Snip, Highlight, Blur & OCR Studio**.
  3. **Send to Phone (QR)** — open the direct `+ Choose file...` picker and generate a LAN QR code immediately using a RAM-efficient streaming HTTP server.
  4. **Eyedropper** — live 11×11 pixel magnifier loupe, auto-copy `#HEX`, and 12-slot saved palette.
  5. **Lock PC** — lock the Windows workstation in one click.
- **Quick Notes** (auto-saved locally) and **Quick Launch** shortcuts (`Terminal`, `Explorer`, `Calculator`, `Notepad`).

![Utilities](docs/assets/v1/utilities.png)

---

## B. Full-Screen Snip, Highlight, Blur & OCR Studio

Invoked from **Utilities** or **Settings → Capture & Recording Studio**, featuring a 3-row floating dock with **12 vector-icon tools**:

| Tool | Key | Capabilities |
| :--- | :---: | :--- |
| **Crop** | `1` | Freeform or locked aspect ratios (`1:1`, `16:9`, `4:3`) with a 5× pixel loupe |
| **Highlighter** | `2` | Optical glaze (Multiply blend on light areas, soft glow on dark); hold `Shift` for straight lines |
| **Spotlight** | `3` | Dim everything outside the selected focus region |
| **Pen** | `4` | Smooth freehand drawing |
| **Arrow** | `5` | Clean directional arrows; hold `Shift` for 45° angle snapping |
| **Ruler** | `0` | Live pixel distance measurement overlay |
| **Rectangle** | `6` | Outlined or filled vector rectangle |
| **Ellipse** | `7` | Outlined or filled vector ellipse |
| **Step Badge** | `8` | Auto-incrementing anti-aliased numbered callouts (`①`, `②`, `③`...) |
| **Pixelate / Blur** | `9` | Toggle between **10×10 Mosaic pixelation** and smooth **Box Blur** |
| **Text** | `T` | Place crisp annotations with pill badge or plain text styling |
| **Eraser** | `E` | Smart vector eraser with full Undo/Redo support |

Additional Studio controls: **8 stroke colors**, **`S / M / L / XL` + mouse wheel sizing**, **5 CleanShot-style gradient backdrops (`B`)**, **Undo / Redo / Clear All**, **`OCR` (auto-copy)**, **`Copy Image` (`CF_DIB`)**, and **`Save PNG`**.

---

## C. 11 Settings Sections

1. **Appearance & Aura:** curated color presets, bottom glow intensity, and custom wallpapers (built-in scenes or local `PNG / JPG / WEBP` images).
2. **Shape, Surfaces & Size:** switch between **Classic Notch** and **Floating Pill**, **5 surface materials** (*Classic / Smoke / Frosted Glass / Liquid Glass / Light*), monitor selection, **Left / Center / Right** anchor, **Free-Floating Draggable mode**, and **3 distinct expanded presets** (*Compact `440×246`* · *Standard `564×292`* · *Wide `654×324`*) plus pixel-level resizing.
3. **Mascot (`Mẻ`):** customize posture, eye style (cursor tracking), accessories, size, and accent color sync.
4. **Pinned Tabs:** choose which tabs stay pinned to the top navigation bar.
5. **Multi-Source Notifications & Ringtones:** filter notification sources, add custom web/email sources, and select built-in or custom task alarm ringtones with live preview.
6. **Audio & Ambient Sound:** configure speaker, microphone, alert chimes, and ambient focus loops.
7. **AI Chat & API Keys:** pick the default model and securely store API keys via **Windows DPAPI** (saved fields highlight with a green border and `● Saved` badge; **Google Gemini** is marked **`★ Recommended · Free`**).
8. **Capture & Recording Studio:** cursor visibility, hide-notch-while-recording toggle, quick-access Studio action cards, and output folder shortcuts.
9. **AI Coding Agents:** inspect active agent processes detected on your machine.
10. **Security & Performance:** **Start with Windows**, Eco Battery mode, Capture Shield, and **language selector** (`VI · EN · JA · KO · ZH`).
11. **About & Shortcuts:** version info and full keyboard shortcut reference.

*Settings features a smooth draggable vertical scrollbar and animated navigation pill transitions.*

| AI Chat & API Keys | Shape & 5 Surfaces | Mascot (`Mẻ`) | Light Theme |
| :---: | :---: | :---: | :---: |
| ![AI Keys](docs/assets/v1/settings-ai-keys.png) | ![Shape](docs/assets/v1/settings-shape-surfaces.png) | ![Mascot](docs/assets/v1/settings-mascot-dark.png) | ![Light](docs/assets/v1/settings-light-theme.png) |

| Pinned Tabs | Multi-Source Notifications |
| :---: | :---: |
| ![Pinned Tabs](docs/assets/v1/settings-pinned-tabs.png) | ![Settings Notifications](docs/assets/v1/settings-notifications.png) |
