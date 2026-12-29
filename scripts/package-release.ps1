param(
    [string]$Version = "1.1.0"
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$exeSrc = Join-Path $repoRoot "target\release\MeNotch.exe"

if (-not (Test-Path $exeSrc)) {
    Push-Location $repoRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
}

$outRoot = Join-Path $repoRoot "release-artifacts"
$stageDir = Join-Path $outRoot "MeNotch-v$Version-win-x64"
$zipPath = Join-Path $outRoot "MeNotch-v$Version-win-x64.zip"

if (Test-Path $stageDir) { Remove-Item $stageDir -Recurse -Force }
if (Test-Path $zipPath) { Remove-Item $zipPath -Force }
New-Item -ItemType Directory -Force -Path $stageDir | Out-Null

Copy-Item -Path $exeSrc -Destination (Join-Path $stageDir "MeNotch.exe") -Force
Copy-Item -Path (Join-Path $repoRoot "LICENSE") -Destination (Join-Path $stageDir "LICENSE") -Force

$quickStart = @"
MeNotch v$Version — Pure Rust + Direct2D 1.1 (Windows 10/11 x64)
================================================================

CACH DUNG NHANH:
1. Giai nen thu muc nay va nhay dup MeNotch.exe (khong can cai .NET hay WebView2).
2. Re chuot len mep tren giua man hinh de mo MeNotch, hoac nhan Ctrl+Alt+N.
3. Bam nut "Cai dat" tren Notch de mo Trung tam Cai dat (Ho tro giao dien Toi/Sang,
   Studio Linh vat Me, Them Web tuy chinh, API Key AI ma hoa DPAPI, Khoi dong cung Windows).

PHIM TAT TOAN CUC:
- Ctrl + Alt + N : Mo / Thu gon MeNotch
- Ctrl + Alt + M : Tat / Bat Micro toan he thong
- Ctrl + Alt + S : Bat / Tat Khien tang hinh (an khi chia se man hinh)
- Esc            : Thu gon Notch

Ma nguon & cap nhat: https://github.com/Maihuy211/MeNotch
"@
Set-Content -Path (Join-Path $stageDir "README-QUICKSTART.txt") -Value $quickStart -Encoding UTF8

Compress-Archive -Path (Join-Path $stageDir "*") -DestinationPath $zipPath -CompressionLevel Optimal -Force
$exeHash = (Get-FileHash -Path $exeSrc -Algorithm SHA256).Hash.ToLowerInvariant()
$zipHash = (Get-FileHash -Path $zipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$sumsPath = Join-Path $outRoot "SHA256SUMS.txt"
@"
$zipHash  MeNotch-v$Version-win-x64.zip
$exeHash  MeNotch.exe
"@ | Set-Content -Path $sumsPath -Encoding UTF8

$sizeKb = [math]::Round((Get-Item $zipPath).Length / 1KB, 1)
Write-Output "PACKAGED_ZIP=$zipPath"
Write-Output "SHA256_SUMS=$sumsPath"
Write-Output "ZIP_SIZE_KB=$sizeKb"
