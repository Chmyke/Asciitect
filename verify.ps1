# Single authoritative verification command for Asciitect.
# It builds the browser folder and tries it in a headless Edge (needs wasm-bindgen, Node 22+, Edge).
# With -Linux, also builds the two Linux archives (x86-64 and ARM64), cross-builds the workspace
# tests for Linux ARM64, runs them on the Raspberry Pi over SSH and installs and uninstalls both
# archives there (scripts/check-linux.ps1; needs Zig, cargo-zigbuild and the Pi).
# With -Installer, also builds the release program and its installer, and tests it for real (and
# times the canvas in a release build, crates/asciitect_app/tests/canvas_timing.rs);
# -Installer implies -Linux, since the program that gets approved must also pass on Linux.
param([switch]$Installer, [switch]$Linux)
$ErrorActionPreference = 'Stop'
if ($Installer) { $Linux = $true }

# -Installer approves a commit: a modified tracked file would put into the program something
# that no commit holds. Untracked files do not count, as in build-installer.ps1.
function Assert-Committed {
    $changes = @(git -C $PSScriptRoot status --porcelain --untracked-files=no)
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read git status.' }
    if ($changes.Count -gt 0) {
        throw "verify.ps1 -Installer approves a commit: commit or discard these changes first:`n  $($changes -join "`n  ")"
    }
}

Push-Location $PSScriptRoot
try {
    # Checked before the long run, and again before the release build.
    if ($Installer) { Assert-Committed }
    # PITFALL: never run cargo from Git Bash on Windows; its link.exe shadows MSVC.
    . (Join-Path $PSScriptRoot 'scripts/toolchain.ps1')
    # The Rust that Cargo.toml asks for (rust-version): a newer Clippy would fail on warnings nobody has read.
    & (Join-Path $PSScriptRoot 'scripts/check-rust-version.ps1')
    # Never let a stray bless flag rewrite the golden reference during verification.
    if (Test-Path Env:ASCIITECT_BLESS) { Remove-Item Env:ASCIITECT_BLESS }
    # No long dash in interface text (the rule of every project).
    & (Join-Path $PSScriptRoot 'scripts/check-dashes.ps1')
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo fmt --all -- --check
    if ($LASTEXITCODE -ne 0) { exit 1 }
    cargo clippy --workspace --all-targets --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # Linux code is linted on every run, as Shotoshot does; linking it needs Zig and runs only with -Linux.
    cargo clippy --workspace --all-targets --locked --target x86_64-unknown-linux-gnu -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The program as it ships: --all-targets turns on the test hooks (a dev-dependency asks for them),
    # so the code built without them is linted only here.
    cargo clippy --workspace --locked -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # On the PC the crash tests must find a window, so not finding one is a failure here. On the
    # Pi they skip, which is why scripts/linux/run-tests.sh never sets this.
    # The value found is put back whatever happens (a Ctrl+C included), or the variable is removed.
    $previousWindow = $env:ASCIITECT_REQUIRE_WINDOW
    try {
        $env:ASCIITECT_REQUIRE_WINDOW = '1'
        cargo test --workspace --locked
        $testExit = $LASTEXITCODE
    } finally {
        $env:ASCIITECT_REQUIRE_WINDOW = $previousWindow
    }
    if ($testExit -ne 0) { exit 1 }
    # What Windows shows for the program, read on the binary the tests just built.
    & (Join-Path $PSScriptRoot 'scripts/check-identity.ps1') -Path (Join-Path $PSScriptRoot 'target/debug/asciitect.exe')
    # The credits shipped with the program follow Cargo.lock.
    & (Join-Path $PSScriptRoot 'scripts/notices.ps1') -Check
    # The tools that fill the site folder (packaging/site/*.test.mjs), and the changelog tool.
    node --test (Join-Path $PSScriptRoot 'packaging/site/*.test.mjs') (Join-Path $PSScriptRoot 'scripts/changelog.test.mjs')
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The changelog itself: valid, an entry for the version of Cargo.toml, CHANGELOG.md up to date.
    node (Join-Path $PSScriptRoot 'scripts/changelog.mjs') check
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The tools of the browser bench (packaging/web-bench/*.test.mjs): how it finds the program in the web folder.
    node --test (Join-Path $PSScriptRoot 'packaging/web-bench/*.test.mjs')
    if ($LASTEXITCODE -ne 0) { exit 1 }
    # The artwork of the showcase: every project still opens and renders, and the pieces drawn
    # with characters keep to them. Rendered with the CLI the tests built.
    $art = Join-Path ([IO.Path]::GetTempPath()) ('asciitect-art-' + [Guid]::NewGuid().ToString('N'))
    try {
        & (Join-Path $PSScriptRoot 'packaging/site/render-art.ps1') -Out $art -Cli (Join-Path $PSScriptRoot 'target/debug/asciitect-cli.exe')
        if ($LASTEXITCODE -ne 0) { exit 1 }
    } finally { Remove-Item -Recurse -Force $art -ErrorAction SilentlyContinue }
    # The browser build: its own code is linted for its own target, then the folder that goes
    # online is built (packaging/out/web).
    cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings
    if ($LASTEXITCODE -ne 0) { exit 1 }
    & (Join-Path $PSScriptRoot 'packaging/build-web.ps1')
    # The folder is tried for real in a headless Edge.
    & (Join-Path $PSScriptRoot 'packaging/test-web.ps1')
    # The workspace tests, cross-built for Linux ARM64 and run on the Raspberry Pi.
    if ($Linux) { & (Join-Path $PSScriptRoot 'scripts/check-linux.ps1') }
    if ($Installer) {
        Assert-Committed
        $reports = Join-Path $PSScriptRoot 'target/reports'
        # A former pass says nothing about this run: it is written again only once the test passes.
        $passed = Join-Path $reports 'installer-passed.txt'
        if (Test-Path -LiteralPath $passed) { Remove-Item -LiteralPath $passed -Force }
        # What the canvas pays on the motion reference, timed in a release build only (some three
        # minutes of building after a change, hence here rather than on every run). It runs before
        # the release build: a test build turns the test hooks on and rewrites
        # target/release/asciitect.exe, so the program that ships must be built after it.
        cargo test --release --locked -p asciitect_app --test canvas_timing
        if ($LASTEXITCODE -ne 0) { exit 1 }
        cargo build --release --locked -p asciitect_app
        if ($LASTEXITCODE -ne 0) { exit 1 }
        & (Join-Path $PSScriptRoot 'scripts/check-no-test-hooks.ps1') -Path (Join-Path $PSScriptRoot 'target/release/asciitect.exe')
        [void](New-Item -ItemType Directory -Force $reports)
        $hash = (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot 'target/release/asciitect.exe') -Algorithm SHA256).Hash
        [IO.File]::WriteAllText((Join-Path $reports 'verified-sha256.txt'), $hash, (New-Object Text.UTF8Encoding($false)))
        # The commit this approval is about: build-installer.ps1 refuses once HEAD has moved.
        $commit = (git -C $PSScriptRoot rev-parse HEAD)
        if ($LASTEXITCODE -ne 0 -or -not $commit) { exit 1 }
        [IO.File]::WriteAllText((Join-Path $reports 'verified-commit.txt'), $commit, (New-Object Text.UTF8Encoding($false)))
        & (Join-Path $PSScriptRoot 'packaging/build-installer.ps1')
        & (Join-Path $PSScriptRoot 'packaging/test-installer.ps1')
        # Reached only if the installer test passed (it throws otherwise): build-site.ps1 puts
        # online only the program of this commit with this hash.
        [IO.File]::WriteAllText($passed, "$commit`n$hash`n", (New-Object Text.UTF8Encoding($false)))
    }
    if (-not $Linux) { Write-Output 'Linux: not run on the Pi (verify.ps1 -Linux runs it)' }
    Write-Output 'PASS'
} finally { Pop-Location }
