# Build the Windows installer. Run from the repo root in PowerShell:
#   powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1
# Requires: Rust (rustup, MSVC toolchain) and Inno Setup 6.
$ErrorActionPreference = "Stop"
$ver = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
cargo build --release
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target\release\claude-switcher.exe "dist\ClaudeAccountSwitcher-$ver-windows-portable.exe"

$iscc = (Get-Command iscc -ErrorAction SilentlyContinue).Source
if (-not $iscc) {
  foreach ($p in @("${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe")) {
    if (Test-Path $p) { $iscc = $p; break }
  }
}
if (-not $iscc) {
  Write-Host "Inno Setup not found. Install it with: winget install JRSoftware.InnoSetup"
  Write-Host "The portable .exe is still available in dist."
  exit 0
}
$url = (Select-String -Path Cargo.toml -Pattern '^repository = "(.*)"').Matches[0].Groups[1].Value
& $iscc "/DAppVersion=$ver" "/DAppURL=$url" packaging\windows\installer.iss
Get-ChildItem dist
