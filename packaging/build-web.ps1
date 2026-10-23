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
    # The two files of the program carry a fingerprint in their names: the first 16 hexadecimal digits of the
    # SHA-256 of the glue script followed by the program. A visitor can then never get the new script with the
    # old program (or the reverse) during a deployment, and a cache can keep both for ever. The bench
    # (packaging/web-bench/bench.mjs) computes the same fingerprint again from the files of the folder.
    $glueBytes = [IO.File]::ReadAllBytes((Join-Path $work 'asciitect.js'))
    $wasmBytes = [IO.File]::ReadAllBytes((Join-Path $work 'asciitect_bg.wasm'))
    $both = New-Object byte[] ($glueBytes.Length + $wasmBytes.Length)
    [Array]::Copy($glueBytes, 0, $both, 0, $glueBytes.Length)
    [Array]::Copy($wasmBytes, 0, $both, $glueBytes.Length, $wasmBytes.Length)
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $digest = $sha.ComputeHash($both) } finally { $sha.Dispose() }
    $fp = ([BitConverter]::ToString($digest).Replace('-', '').ToLowerInvariant()).Substring(0, 16)
    $glueName = "asciitect-$fp.js"
    $wasmName = "asciitect_bg-$fp.wasm"
    [IO.File]::WriteAllBytes((Join-Path $out $glueName), $glueBytes)
    [IO.File]::WriteAllBytes((Join-Path $out $wasmName), $wasmBytes)
    # The page names the two files once each; it is rewritten to name them by their fingerprinted names. Its
    # line endings are brought back to LF whatever the checkout did to them, and it is written without BOM.
    $page = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'web/index.html')).Replace("`r`n", "`n")
    foreach ($rename in @(@("'./asciitect.js'", "'./$glueName'"), @("'./asciitect_bg.wasm'", "'./$wasmName'"))) {
        if ([regex]::Matches($page, [regex]::Escape($rename[0])).Count -ne 1) {
            throw 'index.html must name ./asciitect.js and ./asciitect_bg.wasm exactly once'
        }
        $page = $page.Replace($rename[0], $rename[1])
    }
    [IO.File]::WriteAllText((Join-Path $out 'index.html'), $page, (New-Object Text.UTF8Encoding($false)))
    Copy-Item -LiteralPath (Join-Path $root 'LICENSE') $out
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'THIRD-PARTY-NOTICES.txt') $out
    # A debug build is about 29 MiB: this is the sign that the wrong one was built. The limit is an
    # alarm, not a budget: visitors download the compressed file (about 2 MiB).
    $size = $wasmBytes.Length
    $limit = 12MB
    if ($size -gt $limit) { throw "$wasmName is $size bytes ($([math]::Round($size / 1MB, 2)) MiB), over the 12 MiB limit ($limit bytes): is it a debug build?" }
    foreach ($file in $wasmName, $glueName, 'index.html') {
        & (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path (Join-Path $out $file)
    }
} catch {
    if (Test-Path -LiteralPath $out) { Remove-Item -LiteralPath $out -Recurse -Force }
    throw
}
Write-Output "Web folder: packaging/out/web ($([math]::Round($size / 1MB, 2)) MiB program, fingerprint $fp)"
Write-Output "Program: $size bytes, margin to the 12 MiB limit: $($limit - $size) bytes"
