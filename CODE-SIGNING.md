# Windows Code Signing Policy — SignPath Foundation

## Why Code Signing Matters

Windows 11 **Smart App Control** blocks unsigned executables downloaded from the internet with *"could not verify its publisher"*.

Because **MeNotch** is free, open-source software licensed under the **MIT License**, it is configured to use free code signing provided by **[SignPath.io](https://about.signpath.io/)**, with certificates issued by the **[SignPath Foundation](https://signpath.org/)**, directly inside GitHub Actions.

---

## Code Signing Policy

- **Source transparency:** Every signed release binary is built exclusively from public, reproducible source code in `https://github.com/Maihuy211/MeNotch` via GitHub Actions (`.github/workflows/release.yml`).
- **Safety commitment:** MeNotch does **not** include malware, hidden telemetry, adware, or undisclosed third-party binaries.
- **License:** MIT License (`LICENSE`).
- **Team roles:**
  - **Repository owner / Committers & Reviewers:** `Maihuy211`
  - **Approvers:** `Maihuy211`
- **Privacy:** This project does not collect or transmit user data. API keys and 2FA secrets entered by the user are encrypted locally with Windows DPAPI (`%APPDATA%\MeNotch-rs\secrets.dat`).

---

## Maintainer Setup (One-Time Configuration)

1. **Apply for free OSS code signing:**
   - Visit **https://signpath.org/about/** and submit `https://github.com/Maihuy211/MeNotch` (MIT license).
2. **Create a Project & Signing Policy on SignPath:**
   - Choose a project slug (for example `menotch`).
   - Connect the GitHub Actions repository `Maihuy211/MeNotch`.
   - Create a signing policy with the exact slug **`release-signing`** (matching `.github/workflows/release.yml`).
3. **Configure GitHub Actions Secrets & Variables:**
   Navigate to **Settings → Secrets and variables → Actions**:
   - **Secret:**
     - `SIGNPATH_API_TOKEN` — API token generated in SignPath.
   - **Variables:**
     - `SIGNPATH_ORG_ID` — Organization ID from SignPath.
     - `SIGNPATH_PROJECT_SLUG` — Project slug (e.g. `menotch`).
     - `SIGNPATH_ENABLED` — set to **`true`** to enable automated signing.
4. **Publish a signed release:**
   - Push a release tag (e.g. `git tag v1.1.0 && git push origin v1.1.0 --force`) or manually run the **`Build & Release MeNotch Windows Portable ZIP`** workflow in the **Actions** tab.
   - The workflow builds `target/release/MeNotch.exe`, submits it to SignPath.io for signing, re-packages the signed binary into the portable `.zip`, generates **`SHA256SUMS.txt`**, and attaches both assets to the GitHub Release.

---

## Temporary Workaround Before Signing Is Enabled

If Windows 11 **Smart App Control** blocks an unsigned release archive:

1. Right-click **`MeNotch-v1.1.0-win-x64.zip`** (or `MeNotch.exe`) → **Properties** → check **Unblock** → **OK**.
2. Alternatively, build locally from source with `cargo build --release` (locally compiled binaries do not carry the internet download marker).
3. Verify file integrity using the **`SHA256SUMS.txt`** checksum file attached to each release.
