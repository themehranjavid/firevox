$ErrorActionPreference = "Stop"
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust/Cargo not found. Install Rust from https://rustup.rs/"
}
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "Cargo build failed." }
$dist = Join-Path $PSScriptRoot "dist"
New-Item -ItemType Directory -Force -Path $dist | Out-Null
Copy-Item (Join-Path $PSScriptRoot "target\release\firefox-vpn-bridge.exe") $dist -Force
Copy-Item (Join-Path $PSScriptRoot "README.fa.md") $dist -Force
$zip = Join-Path $PSScriptRoot "FirefoxVPNBridge-Windows-x64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path (Join-Path $dist "*") -DestinationPath $zip
Write-Host "Release package created: $zip"
