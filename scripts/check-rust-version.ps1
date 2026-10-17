# Fails when the installed Rust is not the one Cargo.toml asks for (rust-version, major.minor).
# verify.ps1 lints with that Rust: a newer Clippy brings warnings that nobody has read yet.
# -Wanted replaces the value read from Cargo.toml (used to prove that the failure works).
param([string]$Wanted)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# True when the line printed by "rustc --version" has the same major.minor as $Wanted.
function Test-RustVersion([string]$Rustc, [string]$Wanted) {
    $m = [regex]::Match($Rustc, '^rustc (\d+)\.(\d+)\.\d+')
    return $m.Success -and ("$($m.Groups[1].Value).$($m.Groups[2].Value)" -eq $Wanted)
}
# Checked at every run, so the comparison cannot rot.
$cases = @(
    @('rustc 1.98.0 (88d9e12ae 2026-08-18)', '1.98', $true),
    @('rustc 1.98.3 (x)', '1.98', $true),
    @('rustc 1.99.0 (x)', '1.98', $false),
    @('rustc 1.9.8 (x)', '1.98', $false),
    @('nonsense', '1.98', $false)
)
foreach ($case in $cases) {
    if ((Test-RustVersion $case[0] $case[1]) -ne $case[2]) {
        throw "Self-test failed: '$($case[0])' against '$($case[1])' should give $($case[2])"
    }
}
if (-not $Wanted) {
    $Wanted = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^rust-version = "([^"]+)"').Groups[1].Value
    if (-not $Wanted) { throw 'No rust-version found in Cargo.toml' }
}
$line = rustc --version
if ($LASTEXITCODE -ne 0 -or -not $line) { throw 'Cannot run rustc' }
$wanted = $Wanted
$have = $line -replace '^rustc (\S+).*', '$1'
if (-not (Test-RustVersion $line $wanted)) {
    throw "verify.ps1 checks with Rust $wanted (rust-version in Cargo.toml), but $have is installed: install Rust $wanted, or raise rust-version once the new Clippy passes."
}
Write-Output "Rust $have matches rust-version $wanted"
