# Fails unless Windows presents the program at -Path as Asciitect, with its publisher and the
# workspace version.
param([Parameter(Mandatory = $true)][string]$Path)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml' }
$info = (Get-Item -LiteralPath $Path).VersionInfo
$expected = [ordered]@{
    FileDescription = 'Asciitect'
    ProductName     = 'Asciitect'
    CompanyName     = 'Mickael Mancini'
    ProductVersion  = $version
}
foreach ($field in $expected.Keys) {
    if ($info.$field -cne $expected[$field]) { throw "$field is '$($info.$field)', expected '$($expected[$field])': $Path" }
}
Write-Output "Program identity: Asciitect $version, Mickael Mancini"
