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
    Write-Output 'PASS'
} finally { Pop-Location }
