param(
    [string]$Version = "1.1.0.0",
    [Parameter(Mandatory = $false)][string]$IdentityName = "Maihuy211.MeNotch",
    [Parameter(Mandatory = $false)][string]$PublisherCN = "CN=Maihuy211",
    [Parameter(Mandatory = $false)][string]$PublisherDisplayName = "Maihuy211"
)

$ErrorActionPreference = "Stop"

$repoRoot = Split-Path -Parent $PSScriptRoot
$exeSrc = Join-Path $repoRoot "target\release\MeNotch.exe"
$manifestTpl = Join-Path $repoRoot "packaging\msix\AppxManifest.xml"
$assetsSrc = Join-Path $repoRoot "packaging\msix\Assets"
$outRoot = Join-Path $repoRoot "release-artifacts"
$stageDir = Join-Path $outRoot "msix-stage"
$msixPath = Join-Path $outRoot "MeNotch-v$Version-x64.msix"

if (-not (Test-Path $exeSrc)) {
    throw "Release binary not found at $exeSrc. Run 'cargo build --release' first."
}

# Locate MakeAppx.exe from Windows 10/11 SDK
$makeAppx = (Get-Command makeappx.exe -ErrorAction SilentlyContinue).Source
if (-not $makeAppx) {
    $kits = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (Test-Path $kits) {
        $makeAppx = Get-ChildItem -Path $kits -Recurse -Filter "makeappx.exe" -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match "\\x64\\" } |
            Sort-Object FullName -Descending |
            Select-Object -First 1 -ExpandProperty FullName
    }
}
if (-not $makeAppx) {
    throw "makeappx.exe not found. Install the Windows 10/11 SDK, or run the GitHub Actions workflow '.github/workflows/msix.yml'."
}

if (Test-Path $stageDir) { Remove-Item -Recurse -Force $stageDir }
New-Item -ItemType Directory -Force -Path (Join-Path $stageDir "Assets") | Out-Null

# Stage binary & icon assets
Copy-Item -Force $exeSrc (Join-Path $stageDir "MeNotch.exe")
Copy-Item -Force (Join-Path $assetsSrc "*.png") (Join-Path $stageDir "Assets\")

# Render AppxManifest.xml with exact version & Partner Center identity
$xml = Get-Content -Path $manifestTpl -Raw -Encoding UTF8
$xml = $xml.Replace("__IDENTITY_NAME__", $IdentityName)
$xml = $xml.Replace("__PUBLISHER_CN__", $PublisherCN)
$xml = $xml.Replace("__PUBLISHER_DISPLAY_NAME__", $PublisherDisplayName)
$xml = [regex]::Replace($xml, '(<Identity\b[^>]*?\b)Version="[^"]+"', "`$1Version=`"$Version`"")
[System.IO.File]::WriteAllText((Join-Path $stageDir "AppxManifest.xml"), $xml, (New-Object System.Text.UTF8Encoding $false))

if (Test-Path $msixPath) { Remove-Item -Force $msixPath }
Write-Output "Using MakeAppx: $makeAppx"
& $makeAppx pack /d $stageDir /p $msixPath /o
if ($LASTEXITCODE -ne 0) {
    throw "makeappx.exe failed with exit code $LASTEXITCODE"
}

$hash = (Get-FileHash -Path $msixPath -Algorithm SHA256).Hash.ToLowerInvariant()
$sizeKb = [math]::Round((Get-Item $msixPath).Length / 1KB, 1)
Write-Output "PACKAGED_MSIX=$msixPath"
Write-Output "MSIX_SIZE_KB=$sizeKb"
Write-Output "MSIX_SHA256=$hash"
