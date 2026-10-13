# Builds packaging/out/web/, the folder that goes on a web server: the page, the program and its
# credits, with relative paths only. Needs wasm-bindgen at the version of Cargo.lock.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
. (Join-Path $root 'scripts/toolchain.ps1')
# The tool that cuts the program for the browser must be the version of the library inside it.
$lock = [IO.File]::ReadAllText((Join-Path $root 'Cargo.lock'))
$entry = [regex]::Match($lock, '(?m)^name = "wasm-bindgen"\r?\nversion = "([^"]+)"')
if (-not $entry.Success) { throw 'wasm-bindgen is not in Cargo.lock.' }
$wanted = $entry.Groups[1].Value
$install = "cargo install wasm-bindgen-cli --version $wanted --locked --force"
if (-not (Get-Command wasm-bindgen -ErrorAction SilentlyContinue)) { throw "wasm-bindgen $wanted is required: run $install" }
$have = [regex]::Match((wasm-bindgen --version | Out-String), '\d+\.\d+\.\d+').Value
if ($have -ne $wanted) { throw "wasm-bindgen $have is installed, Cargo.lock needs $wanted : run $install" }
if ((rustup target list --installed) -notcontains 'wasm32-unknown-unknown') {
    throw 'Missing Rust target: run rustup target add wasm32-unknown-unknown'
}
# A failed build leaves no folder behind that could be published by mistake.
$out = Join-Path $PSScriptRoot 'out/web'
if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
try {
    cargo build --locked --release --target wasm32-unknown-unknown -p asciitect_app --bin asciitect
    if ($LASTEXITCODE -ne 0) { throw 'Web build failed' }
    $work = Join-Path $root 'target/web-bindgen'
    if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
    wasm-bindgen --target web --no-typescript --out-dir $work --out-name asciitect (Join-Path $root 'target/wasm32-unknown-unknown/release/asciitect.wasm')
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed' }
    [void](New-Item -ItemType Directory -Force $out)
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'web/index.html') $out
    Copy-Item -LiteralPath (Join-Path $work 'asciitect.js') $out
    Copy-Item -LiteralPath (Join-Path $work 'asciitect_bg.wasm') $out
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') $out
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'THIRD-PARTY-NOTICES.txt') $out
    # A debug build is about 29 MiB: this is the sign that the wrong one was built.
    $size = (Get-Item -LiteralPath (Join-Path $out 'asciitect_bg.wasm')).Length
    if ($size -gt 8MB) { throw "asciitect_bg.wasm is $([math]::Round($size / 1MB, 1)) MiB, over the 8 MiB limit: is it a debug build?" }
    foreach ($file in 'asciitect_bg.wasm', 'asciitect.js', 'index.html') {
        & (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path (Join-Path $out $file)
    }
} catch {
    if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
    throw
}
Write-Output "Web folder: packaging/out/web ($([math]::Round($size / 1MB, 2)) MiB program)"
