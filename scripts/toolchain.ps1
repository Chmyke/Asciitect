$ErrorActionPreference = 'Stop'
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $locator = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio/Installer/vswhere.exe'
    $studio = & $locator -latest -products '*' -property installationPath
    if (-not $studio) { throw 'Visual Studio C++ tools are required.' }
    & (Join-Path $studio 'Common7/Tools/Launch-VsDevShell.ps1') -Arch amd64 -HostArch amd64 -SkipAutomaticLocation | Out-Null
    if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
        $installed = Get-ChildItem (Join-Path $studio 'VC/Tools/MSVC') -Directory |
            Where-Object { Test-Path (Join-Path $_.FullName 'bin/HostX64/x64/link.exe') } |
            Sort-Object Name -Descending | Select-Object -First 1
        if (-not $installed) { throw 'No x64 MSVC linker found.' }
        $env:PATH = (Join-Path $installed.FullName 'bin/HostX64/x64') + ';' + $env:PATH
        $env:LIB = (Join-Path $installed.FullName 'lib/x64') + ';' + $env:LIB
    }
}
# No file we ship may tell where its author keeps things: every build started from a shell that
# loaded this file maps the profile folder to "~" (check-no-profile-path.ps1 proves it worked).
# cargo keys its cache on this setting, so every build of verify.ps1 must get the same one: it is
# set here, once, for the whole shell. A cargo command typed in another shell rebuilds everything.
$remap = "--remap-path-prefix=$env:USERPROFILE=~"
$flags = @($env:CARGO_ENCODED_RUSTFLAGS -split [char]0x1f | Where-Object { $_ })
if ($flags -notcontains $remap) { $env:CARGO_ENCODED_RUSTFLAGS = ($flags + $remap) -join [char]0x1f }
