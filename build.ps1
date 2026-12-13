# Builds Flyre with the GNU toolchain (MinGW-w64).
# Usage: powershell -ExecutionPolicy Bypass -File build.ps1 [debug|release] [-Bundle]

param(
    [string]$Profile = "release",
    [switch]$Bundle
)

$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
if (-not $root) { $root = (Get-Location).Path }

$mingw = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -Filter "BrechtSanders.WinLibs*" |
    Select-Object -First 1
if (-not $mingw) {
    throw "MinGW-w64 not found. Install: winget install BrechtSanders.WinLibs.POSIX.UCRT"
}

$env:PATH = "$($mingw.FullName)\mingw64\bin;$env:PATH"
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"

if ($Bundle) {
    Push-Location $root
    try {
        npx tauri build --bundles nsis
        Write-Host "Installer: src-tauri\target\x86_64-pc-windows-gnu\release\bundle\nsis" -ForegroundColor Green
    } finally {
        Pop-Location
    }
    return
}

Push-Location (Join-Path $root "src-tauri")
try {
    if ($Profile -eq "release") {
        cargo +stable-x86_64-pc-windows-gnu build --release
        Write-Host "Built: src-tauri\target\x86_64-pc-windows-gnu\release\flyre.exe" -ForegroundColor Green
    } else {
        cargo +stable-x86_64-pc-windows-gnu build
        Write-Host "Built: src-tauri\target\x86_64-pc-windows-gnu\debug\flyre.exe" -ForegroundColor Green
    }
} finally {
    Pop-Location
}
