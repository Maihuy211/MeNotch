# Privacy Policy — MeNotch

**Last updated:** December 30, 2026

**MeNotch** is an open-source, MIT-licensed desktop utility for Windows 10/11 developed by **Maihuy211**. We respect your privacy and designed MeNotch to operate locally on your device with **zero telemetry**.

---

## 1. Data We Collect
**None.** MeNotch does **not** operate any backend server, analytics service, advertising SDK, crash uploader, or tracking system. We do not collect, store, sell, or share any personal information.

---

## 2. Local Data Storage
All user settings and content remain strictly on your Windows device:

- **Preferences & theme:** `%APPDATA%\MeNotch-rs\config.json`
- **API keys & 2FA (TOTP) secrets:** encrypted locally using **Windows DPAPI** in `%APPDATA%\MeNotch-rs\secrets.dat` (only decryptable by your Windows user account)
- **Tasks, reminders & quick notes:** `%APPDATA%\MeNotch-rs\productivity.json`
- **Screenshots & recordings:** `%USERPROFILE%\Pictures\MeNotch\` and `%USERPROFILE%\Videos\MeNotch\`

---

## 3. Optional Network & System Features
Network requests occur **only** when you actively use the corresponding feature:

- **AI Chat:** sends prompts directly from your computer to the provider you configure (Google Gemini, OpenAI, Anthropic, or Groq) using your own API key. Each provider's own privacy policy applies.
- **Weather Widget:** requests current weather for your configured city from **Open-Meteo** (`api.open-meteo.com`).
- **Synced Lyrics:** queries track lyrics from **LRCLIB** (`lrclib.net`) when music is playing.
- **LAN QR File Share:** starts a temporary local HTTP server restricted to your local Wi-Fi network so you can transfer a selected file directly to your phone. No files leave your local network.

---

## 4. Windows Permissions & Capabilities
- **Notifications (`userNotificationListener`):** read locally to display incoming app alerts inside the notch. Never transmitted anywhere.
- **Screen Capture & OCR (`Windows.Media.Ocr`):** processed entirely offline on your device.
- **UI Automation:** reads browser tab titles locally solely to identify the active web media player (e.g., Spotify Web, YouTube).
- **Microphone / Audio:** accessed locally to provide mute toggle and per-application volume mixing (WASAPI).

---

## 5. Contact
For privacy questions or security reports, open an issue at:  
**https://github.com/Maihuy211/MeNotch/issues**
