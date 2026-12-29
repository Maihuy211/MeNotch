# Installation & User Guide — MeNotch v1.1.0

---

## 1. Download & Quick Install (End Users)

1. Download the latest portable archive from GitHub:
   **[`releases/MeNotch-v1.1.0-win-x64.zip`](releases/MeNotch-v1.1.0-win-x64.zip)** *(or from the **Releases** page).*
2. *(Optional)* Verify file integrity against the accompanying **`SHA256SUMS.txt`** release asset:
   ```powershell
   Get-FileHash .\MeNotch-v1.1.0-win-x64.zip -Algorithm SHA256
   ```
3. Extract the `.zip` archive to a permanent folder (recommended: `C:\Users\<YourName>\AppData\Local\Programs\MeNotch` or `C:\Apps\MeNotch`).
4. Double-click **`MeNotch.exe`** to launch.
   - **Windows SmartScreen / Smart App Control notice:** while code signing via the SignPath Foundation is pending approval, Windows 11 may block unsigned downloads from the internet. Right-click the `.zip` or `.exe` → **Properties** → check **Unblock** → **OK** (see [CODE-SIGNING.md](CODE-SIGNING.md)).
5. **MeNotch** appears along the top edge of your primary monitor, with a companion icon in the System Tray.

### Enable Launch at Startup
- Open **Settings** on the notch → **Security & Performance** → toggle on **Start with Windows**.
- You can disable it at any time from the same screen.

---

## 2. Setting Up AI Chat (Recommended: Free Google Gemini API Key)

MeNotch supports multiple AI providers. **Google Gemini (`Gemini 3.5 Flash-Lite`)** is recommended because it offers a fast, generous **free tier**.

### Step 1 — Open `Settings → AI Chat & API Keys`
Locate the **Google Gemini API Key** card (marked **`★ Recommended · Free`**) and click **`Get Key ↗`** to open Google AI Studio (`https://aistudio.google.com/apikey`).

![Step 1: Open AI Chat & API Keys](docs/assets/v1/settings-ai-keys.png)

### Step 2 — Create & Copy Your Key
1. Sign in with your Google account.
2. Click **`Create API Key`** (create a default project if prompted).
3. Copy the generated key string (starts with `AIza...` or `AQ.A...`).

### Step 3 — Save Locally with Windows DPAPI
1. Return to MeNotch and click **`Paste & Save`** (or paste into the input box with `Ctrl+V` and click **`Save DPAPI`**).
2. A saved key displays a **green border** and **`● Saved`** badge.

### Step 4 — Chat & Calculate Inside the Notch
Open the **`AI`** tab:
- Click the model dropdown (e.g. `● Gemini 3.5 Flash-Lite ▾`) to switch providers at any time.
- Click the history toggle to open the collapsible thread list, create new chats, or delete old conversations.
- Prefix math expressions with `=` (for example `= 125 * 48`) for instant inline evaluation.

| Clean AI Conversation & Copy Button | Frameless History Sidebar | Inline Quick Calculator |
| :---: | :---: | :---: |
| ![AI Chat Conversation](docs/assets/v1/ai-chat-conversation.png) | ![AI History](docs/assets/v1/ai-chat-history.png) | ![AI Quick Calc](docs/assets/v1/ai-chat-quickcalc.png) |

> **Note about OpenAI (`GPT-4o mini` / `GPT-4o`):** OpenAI API billing is separate from ChatGPT web subscriptions. If you receive a `429: You have no credits remaining` error, switch to **`Gemini 3.5 Flash-Lite`** or add a free **Groq** key (`https://console.groq.com/keys`).

---

## 3. Everyday Workflows

### Scheduling Task Reminders & Custom Alarm Ringtones
1. Open the **`Calendar`** tab and select a date on the left grid.
2. Enter your task title in the input field.
3. Click the reminder clock toggle to open the **`HH : MM : SS` + `AM / PM`** picker:
   - Type 2 digits directly into any segment (auto-advances; press `A`/`P` to toggle AM/PM), click **`▲/▼`**, or scroll with the mouse wheel.
4. Add the task. At the exact scheduled time, MeNotch expands a flashing banner and repeats your alarm sound every 4 seconds until you click **Done**, **+5m**, **Dismiss**, or **Delete**.
5. To change the ringtone (4 built-in sounds or your own `.mp3 / .wav / .m4a / .flac` file), go to **Settings → Multi-Source Notifications**.

### Customizing Shape, Size & Free-Floating Mode
Open **Settings → Shape, Surfaces & Size**:
- Choose **Classic Notch** (anchored to the top edge with concave ears) or **Floating Pill** (rounded capsule).
- Pick from **5 surface materials:** *Classic / Smoke / Frosted Glass / Liquid Glass / Light*.
- Anchor to **Left / Center / Right** — or switch the Floating Pill to **Free** mode to drag it anywhere on screen (its coordinates are saved automatically).
- Choose one of **3 expanded size presets**: **`Compact (440×246)`**, **`Standard (564×292)`**, or **`Wide (654×324)`**.

### Switching Languages
Open **Settings → Security & Performance** to switch instantly between **Vietnamese (`VI`), English (`EN`), Japanese (`JA`), Korean (`KO`), and Chinese (`ZH`)** with no restart required.

### Screen Capture, Annotation & OCR
- Open **Utilities → Capture / Record** (or **Smart OCR**) to launch the full-screen **Snip, Highlight, Blur & OCR Studio**.
- Drag to select a region, annotate with any of the 12 tools (`1–9, 0, T, E`), press `B` to apply a gradient backdrop, then click **OCR** (auto-copies text), **Copy Image**, or **Save PNG**.
- For video recording (H.264 MP4 at real-time 1.0× speed), use the **Studio** tab.

### Sending Files to Your Phone via QR Code
1. Open **Utilities → Send to Phone (QR)** *(or from the Shelf tab)*.
2. Click **`+ Choose file...`** to pick any file from your PC.
3. Scan the generated QR code from any phone on the same Wi-Fi network to download directly in the browser.

---

## 4. Building from Source

### Prerequisites
- Windows 10 (2004+) or Windows 11 (64-bit)
- Rust toolchain (`rustup` / `cargo`)

### Build Commands
```powershell
# Clone the repository
git clone https://github.com/Maihuy211/MeNotch.git
cd MeNotch

# Run the unit test suite
cargo test

# Build optimized release binary (LTO + strip)
cargo build --release

# (Optional) Install locally to %LOCALAPPDATA%\Programs\MeNotch + Start Menu shortcut
.\scripts\install-local.ps1
```

---

## 5. Local Data Locations & Uninstalling

All settings, notes, and encrypted secrets stay strictly on your machine:

- Configuration & theme: `%APPDATA%\MeNotch-rs\config.json`
- API keys & TOTP secrets (Windows DPAPI encrypted): `%APPDATA%\MeNotch-rs\secrets.dat`
- Calendar, tasks & notes: `%APPDATA%\MeNotch-rs\productivity.json`
- Screenshots: `%USERPROFILE%\Pictures\MeNotch\`
- Screen recordings: `%USERPROFILE%\Videos\MeNotch\`

To uninstall:
1. Exit MeNotch (**Settings → Exit MeNotch** or right-click the System Tray icon → **Exit**).
2. Delete the folder containing `MeNotch.exe`.
3. *(Optional)* Delete `%APPDATA%\MeNotch-rs` to remove all saved configuration and data.
