# Single authoritative verification command for Asciitect.
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    # PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
    . (Join-Path $PSScriptRoot 'scripts/toolchain.ps1')
    # Never let a stray bless flag rewrite the golden reference during verification.
    if (Test-Path Env:ASCIITECT_BLESS) { Remove-Item Env:ASCIITECT_BLESS }
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo clippy --workspace --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo test --workspace --locked
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The headless crates must stay portable to the browser.
    cargo build --locked --target wasm32-unknown-unknown -p asciitect_core -p asciitect_render -p asciitect_io
    if ($LASTEXITCODE -ne 0) { exit 1 }
    Write-Output 'PASS'
} finally { Pop-Location }
