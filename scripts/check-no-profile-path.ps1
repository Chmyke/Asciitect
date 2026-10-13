# Fails when the file at -Path still contains the path of the user profile (C:\Users\<name>), as text
# or as UTF-16, with either kind of slash. A published file must not tell where its author keeps things.
# The builds map the profile to "~" (scripts/toolchain.ps1); this is the check that it worked.
param([Parameter(Mandatory = $true)][string]$Path)
$ErrorActionPreference = 'Stop'
if (-not $env:USERPROFILE) { throw 'USERPROFILE is not set.' }
# One character per byte, so that a byte pattern is a string pattern.
$bytes = [Text.Encoding]::GetEncoding(28591)
$content = $bytes.GetString([IO.File]::ReadAllBytes($Path))
$forms = @($env:USERPROFILE, $env:USERPROFILE.Replace('\', '/'), $env:USERPROFILE.Replace('\', '\\')) | Select-Object -Unique
$found = 0
foreach ($form in $forms) {
    $needles = @(
        $bytes.GetString([Text.Encoding]::UTF8.GetBytes($form)),
        $bytes.GetString([Text.Encoding]::Unicode.GetBytes($form))
    )
    foreach ($needle in $needles) {
        $at = $content.IndexOf($needle, [StringComparison]::OrdinalIgnoreCase)
        while ($at -ge 0) {
            $found++
            $at = $content.IndexOf($needle, $at + $needle.Length, [StringComparison]::OrdinalIgnoreCase)
        }
    }
}
if ($found -gt 0) { throw "$Path contains the user profile path $found time(s)." }
Write-Output "No user profile path in $(Split-Path -Leaf $Path)"
