# Builds packaging/out/Asciitect-Setup-<version>.exe from the release program that
# verify.ps1 -Installer approved on the commit now checked out (HEAD).
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# Untracked files do not count: only what git follows goes into the program.
if (git -C $root status --porcelain --untracked-files=no) { throw 'Commit source changes before building the deliverable.' }
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml' }
$exe = Join-Path $root 'target/release/asciitect.exe'
$verified = Join-Path $root 'target/reports/verified-sha256.txt'
$verifiedCommit = Join-Path $root 'target/reports/verified-commit.txt'
if (-not (Test-Path -LiteralPath $exe) -or -not (Test-Path -LiteralPath $verified) -or
    (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne ([IO.File]::ReadAllText($verified)).Trim()) {
    throw 'This release program was not approved: run verify.ps1 -Installer.'
}
# The approval is for one commit: a program approved before HEAD moved is not the one of HEAD.
$head = (git -C $root rev-parse HEAD)
if ($LASTEXITCODE -ne 0 -or -not $head) { throw 'Cannot read HEAD.' }
if (-not (Test-Path -LiteralPath $verifiedCommit) -or ([IO.File]::ReadAllText($verifiedCommit)).Trim() -ne $head) {
    throw "This release program was approved on another commit than HEAD ($head): run verify.ps1 -Installer."
}
# Nothing in the installer may tell where its author keeps things.
& (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path $exe
# Per-user install first, then the two all-users folders, then PATH.
$compiler = $null
foreach ($folder in (Join-Path $env:LOCALAPPDATA 'Programs'), ${env:ProgramFiles(x86)}, $env:ProgramFiles) {
    if (-not $folder) { continue }
    $candidate = Join-Path $folder 'Inno Setup 6/ISCC.exe'
    if (Test-Path -LiteralPath $candidate) { $compiler = $candidate; break }
}
if (-not $compiler) {
    $found = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if (-not $found) { throw 'Inno Setup 6.3 or later is required: install it from https://jrsoftware.org/isdl.php' }
    $compiler = $found.Source
}
& $compiler /Q "/DAppVersion=$version" (Join-Path $PSScriptRoot 'asciitect.iss')
if ($LASTEXITCODE -ne 0) { throw 'Installer compilation failed' }
$name = "Asciitect-Setup-$version.exe"
$hash = (Get-FileHash -LiteralPath (Join-Path $PSScriptRoot "out/$name") -Algorithm SHA256).Hash
[IO.File]::WriteAllText((Join-Path $PSScriptRoot 'out/SHA256.txt'), "$hash  $name`n", (New-Object Text.UTF8Encoding($false)))
Write-Output "Installer: packaging/out/$name"
Write-Output "SHA256: $hash"
