$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$exeSrc = Join-Path $repoRoot "target\release\MeNotch.exe"
$installDir = Join-Path $env:LOCALAPPDATA "Programs\MeNotch"
$oldRsDir = Join-Path $env:LOCALAPPDATA "Programs\MeNotch-rs"

if (-not (Test-Path $exeSrc)) {
    Push-Location $repoRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
}

foreach ($procName in @("MeNotch", "MeNotch-rs")) {
    $running = Get-Process -Name $procName -ErrorAction SilentlyContinue
    if ($running) {
        $running | Stop-Process -Force -ErrorAction SilentlyContinue
        try { $running | Wait-Process -Timeout 5 -ErrorAction SilentlyContinue } catch {}
    }
}

# Remove old C# install files & temporary MeNotch-rs install folder
if (Test-Path $installDir) {
    Remove-Item -Path $installDir -Recurse -Force -ErrorAction SilentlyContinue
}
if (Test-Path $oldRsDir) {
    Remove-Item -Path $oldRsDir -Recurse -Force -ErrorAction SilentlyContinue
}
$oldRsLink = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\MeNotch Rust.lnk"
if (Test-Path $oldRsLink) {
    Remove-Item -Path $oldRsLink -Force -ErrorAction SilentlyContinue
}

New-Item -ItemType Directory -Force -Path $installDir | Out-Null
$exeDest = Join-Path $installDir "MeNotch.exe"
Copy-Item -Path $exeSrc -Destination $exeDest -Force

$shortcutPath = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\MeNotch.lnk"
$wshell = New-Object -ComObject WScript.Shell
$sc = $wshell.CreateShortcut($shortcutPath)
$sc.TargetPath = $exeDest
$sc.WorkingDirectory = $installDir
$sc.IconLocation = "$exeDest,0"
$sc.Description = "MeNotch — Ultra-lightweight Pure Rust Windows Desktop Notch with Me"
$sc.Save()

# Refresh Windows Shell / Taskbar / Start Menu icon cache immediately
Start-Process -FilePath "ie4uinit.exe" -ArgumentList "-show" -WindowStyle Hidden -ErrorAction SilentlyContinue | Out-Null
try {
    Add-Type -TypeDefinition @"
    using System;
    using System.Runtime.InteropServices;
    public static class ShellIconNotify {
        [DllImport("shell32.dll")]
        public static extern void SHChangeNotify(uint wEventId, uint uFlags, IntPtr dwItem1, IntPtr dwItem2);
    }
"@ -ErrorAction SilentlyContinue
    [ShellIconNotify]::SHChangeNotify(0x08000000, 0x0000, [IntPtr]::Zero, [IntPtr]::Zero)
} catch {}

Write-Output "INSTALLED_EXE=$exeDest"
Write-Output "SHORTCUT=$shortcutPath"
