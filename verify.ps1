# Single authoritative verification command for Asciitect.
# With -Installer, also builds the release program and its installer, and tests it for real.
param([switch]$Installer)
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
    # What Windows shows for the program, read on the binary the tests just built.
    & (Join-Path $PSScriptRoot 'scripts/check-identity.ps1') -Path (Join-Path $PSScriptRoot 'target/debug/asciitect.exe')
    # The credits shipped with the program follow Cargo.lock.
    & (Join-Path $PSScriptRoot 'scripts/notices.ps1') -Check
    # Everything but the command line must stay portable to the browser.
    $targets = rustup target list --installed
    if ($targets -notcontains 'wasm32-unknown-unknown') {
        throw 'Missing Rust target: run rustup target add wasm32-unknown-unknown'
    }
    cargo build --locked --target wasm32-unknown-unknown -p asciitect_core -p asciitect_render -p asciitect_io -p asciitect_app
    if ($LASTEXITCODE -ne 0) { exit 1 }
    if ($Installer) {
        cargo build --release --locked -p asciitect_app
        if ($LASTEXITCODE -ne 0) { exit 1 }
        $reports = Join-Path $PSScriptRoot 'target/reports'
        [void](New-Item -ItemType Directory -Force $reports)
        $hash = (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot 'target/release/asciitect.exe') -Algorithm SHA256).Hash
        [IO.File]::WriteAllText((Join-Path $reports 'verified-sha256.txt'), $hash, (New-Object Text.UTF8Encoding($false)))
        & (Join-Path $PSScriptRoot 'packaging/build-installer.ps1')
        & (Join-Path $PSScriptRoot 'packaging/test-installer.ps1')
    }
    Write-Output 'PASS'
} finally { Pop-Location }
