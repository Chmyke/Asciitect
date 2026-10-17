# Builds the two Linux programs we ship, x86-64 and ARM64, on this PC, and packs each in
# packaging/out/linux/asciitect-<version>-linux-<arch>.tar.gz with install.sh, uninstall.sh,
# README.txt, the licenses and the icons. Also writes packaging/out/linux/SHA256.txt and
# returns (Write-Output) the paths of the two archives; every other message goes to the host.
# The programs are cross-built with cargo-zigbuild against glibc 2.31 (Debian 11, Ubuntu 20.04
# and later). The archives are written by Windows' own tar from an mtree description, which is
# the only way to give a file its Linux mode (0755 for the program and the scripts) from Windows.
# Needs: the rustup targets x86_64-unknown-linux-gnu and aarch64-unknown-linux-gnu, cargo-zigbuild
# and Zig (python -m pip install --user ziglang). scripts/check-linux.ps1 runs this script, then
# sends the archives to the Raspberry Pi, which installs and removes each one for real.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
. (Join-Path $root 'scripts/toolchain.ps1')
. (Join-Path $root 'scripts/zig.ps1')
Add-Type -AssemblyName System.Drawing

$utf8 = New-Object Text.UTF8Encoding($false)
$latin1 = [Text.Encoding]::GetEncoding(28591)
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
if (-not $version) { throw 'No version found in Cargo.toml' }
# Windows' own tar (bsdtar), never Git's: only bsdtar reads an mtree description.
$tar = Join-Path $env:SystemRoot 'System32\tar.exe'
if (-not (Test-Path -LiteralPath $tar)) { throw "Windows' tar.exe not found: $tar" }
# The date of the commit being built, so that the files of an archive carry a date that means something.
$stamp = (git -C $root log -1 --format=%ct HEAD)
if ($LASTEXITCODE -ne 0 -or $stamp -notmatch '^\d+$') { throw 'Cannot read the date of HEAD.' }

$targets = @(
    @{ Arch = 'x86_64'; Triple = 'x86_64-unknown-linux-gnu'; Machine = 62 },
    @{ Arch = 'arm64'; Triple = 'aarch64-unknown-linux-gnu'; Machine = 183 }
)
$sizes = 16, 24, 32, 48, 256
$out = Join-Path $root 'packaging/out/linux'
$stage = Join-Path $root 'packaging/out/linux-stage'
$modeText = @{ '0755' = 'rwxr-xr-x'; '0644' = 'rw-r--r--' }

# Text that travels as it is in the repository must reach Linux with LF endings.
function Copy-AsLf([string]$from, [string]$to) {
    $text = $latin1.GetString([IO.File]::ReadAllBytes($from)).Replace("`r`n", "`n")
    [IO.File]::WriteAllBytes($to, $latin1.GetBytes($text))
}

# One icon of the .ico as a PNG. System.Drawing.Icon reads the BMP images of an .ico at any of
# its sizes, but not a PNG-compressed one (it hands back the 48 px image for a request of 256
# px), so a PNG image is copied out of the .ico as it is stored.
function Save-IconPng([string]$icoPath, [byte[]]$ico, [int]$size, [string]$png) {
    $count = $ico[4] + 256 * $ico[5]
    for ($i = 0; $i -lt $count; $i++) {
        $entry = 6 + 16 * $i
        $width = if ($ico[$entry] -eq 0) { 256 } else { [int]$ico[$entry] }
        if ($width -ne $size) { continue }
        $length = [int][BitConverter]::ToUInt32($ico, $entry + 8)
        $offset = [int][BitConverter]::ToUInt32($ico, $entry + 12)
        if ($ico[$offset] -eq 0x89 -and $ico[$offset + 1] -eq 0x50 -and $ico[$offset + 2] -eq 0x4E -and $ico[$offset + 3] -eq 0x47) {
            $data = New-Object byte[] $length
            [Array]::Copy($ico, $offset, $data, 0, $length)
            [IO.File]::WriteAllBytes($png, $data)
        } else {
            $icon = New-Object -TypeName System.Drawing.Icon -ArgumentList $icoPath, $size, $size
            try {
                $bitmap = $icon.ToBitmap()
                try { $bitmap.Save($png, [System.Drawing.Imaging.ImageFormat]::Png) } finally { $bitmap.Dispose() }
            } finally { $icon.Dispose() }
        }
        # Read it back: it must measure what the file name says.
        $image = [System.Drawing.Image]::FromFile($png)
        try {
            if ($image.Width -ne $size -or $image.Height -ne $size) { throw "The $size px icon is $($image.Width) x $($image.Height) px." }
        } finally { $image.Dispose() }
        return
    }
    throw "The icon file has no image of $size px."
}

$ok = $false
Push-Location $root
try {
    foreach ($leftover in $out, $stage) {
        if (Test-Path -LiteralPath $leftover) { Remove-Item -LiteralPath $leftover -Recurse -Force }
    }
    [void](New-Item -ItemType Directory -Force $out)
    [void](New-Item -ItemType Directory -Force (Join-Path $stage 'icons'))

    # The files that do not depend on the architecture: the scripts must reach Linux with LF endings
    # (.gitattributes keeps *.sh in LF), the documents are given LF endings here.
    $scripts = @('install.sh', 'uninstall.sh')
    foreach ($script in $scripts) {
        $path = Join-Path $PSScriptRoot "linux/$script"
        if ([IO.File]::ReadAllBytes($path) -contains 13) {
            throw "$path has CRLF line endings: .gitattributes keeps *.sh in LF, check it out again"
        }
    }
    Copy-AsLf (Join-Path $PSScriptRoot 'linux/README.txt') (Join-Path $stage 'README.txt')
    Copy-AsLf (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')
    Copy-AsLf (Join-Path $PSScriptRoot 'THIRD-PARTY-NOTICES.txt') (Join-Path $stage 'THIRD-PARTY-NOTICES.txt')
    $icoPath = Join-Path $root 'crates/asciitect_app/assets/asciitect.ico'
    $ico = [IO.File]::ReadAllBytes($icoPath)
    foreach ($size in $sizes) { Save-IconPng $icoPath $ico $size (Join-Path $stage "icons/asciitect-$size.png") }

    $archives = @()
    foreach ($target in $targets) {
        $arch = $target.Arch
        $triple = $target.Triple
        if (@(rustup target list --installed) -notcontains $triple) { throw "Missing Rust target: run rustup target add $triple" }
        cargo zigbuild --target "$triple.2.31" --release --locked -p asciitect_app --bin asciitect
        if ($LASTEXITCODE -ne 0) { throw "The $arch build failed." }
        $exe = Join-Path $root "target/$triple/release/asciitect"

        # An ELF file (0x7F E L F) for the right machine: e_machine is the little-endian u16 at byte 18.
        $stream = [IO.File]::OpenRead($exe)
        try {
            $head = New-Object byte[] 20
            if ($stream.Read($head, 0, 20) -ne 20) { throw "$exe is too short to be a program." }
        } finally { $stream.Dispose() }
        if ($head[0] -ne 0x7F -or $head[1] -ne 0x45 -or $head[2] -ne 0x4C -or $head[3] -ne 0x46) { throw "$exe is not an ELF file." }
        $machine = $head[18] + 256 * $head[19]
        if ($machine -ne $target.Machine) { throw "$exe is built for machine $machine, not $($target.Machine) ($arch)." }
        # The profile folder of this PC must not be in a file we publish (the build maps it to "~").
        & (Join-Path $root 'scripts/check-no-profile-path.ps1') -Path $exe | Out-Host

        # What goes in the archive: the folder, then each entry with its mode and where its bytes come from.
        $folder = "asciitect-$version-linux-$arch"
        $entries = @(
            @{ Path = $folder; Type = 'dir'; Mode = '0755' },
            @{ Path = "$folder/asciitect"; Type = 'file'; Mode = '0755'; Source = $exe },
            @{ Path = "$folder/install.sh"; Type = 'file'; Mode = '0755'; Source = (Join-Path $PSScriptRoot 'linux/install.sh') },
            @{ Path = "$folder/uninstall.sh"; Type = 'file'; Mode = '0755'; Source = (Join-Path $PSScriptRoot 'linux/uninstall.sh') },
            @{ Path = "$folder/README.txt"; Type = 'file'; Mode = '0644'; Source = (Join-Path $stage 'README.txt') },
            @{ Path = "$folder/LICENSE.txt"; Type = 'file'; Mode = '0644'; Source = (Join-Path $stage 'LICENSE.txt') },
            @{ Path = "$folder/THIRD-PARTY-NOTICES.txt"; Type = 'file'; Mode = '0644'; Source = (Join-Path $stage 'THIRD-PARTY-NOTICES.txt') },
            @{ Path = "$folder/icons"; Type = 'dir'; Mode = '0755' }
        ) + @($sizes | ForEach-Object {
            @{ Path = "$folder/icons/asciitect-$_.png"; Type = 'file'; Mode = '0644'; Source = (Join-Path $stage "icons/asciitect-$_.png") }
        })
        # mtree: one line per entry, forward slashes, ASCII. A keyword ends at a space, so a
        # source path with a space, a # or an = cannot be written: refuse it.
        $spec = New-Object Text.StringBuilder
        [void]$spec.Append("#mtree`n")
        foreach ($entry in $entries) {
            $line = "./$($entry.Path) type=$($entry.Type) uname=root gname=root uid=0 gid=0 mode=$($entry.Mode) time=$stamp.0"
            if ($entry.Type -eq 'file') {
                $source = $entry.Source.Replace('\', '/')
                if ($source -match '[^\x21-\x7E]|[#=]') { throw "An archive source path cannot go in an mtree description: $source" }
                $line += " contents=$source"
            }
            [void]$spec.Append("$line`n")
        }
        $specPath = Join-Path $stage "$folder.mtree"
        [IO.File]::WriteAllText($specPath, $spec.ToString(), $utf8)

        $archive = Join-Path $out "$folder.tar.gz"
        # No date in the gzip header: the same files give the same archive, and the same SHA256.
        & $tar --options 'gzip:!timestamp' -czf $archive -C $stage "@$specPath"
        if ($LASTEXITCODE -ne 0) { throw "Windows' tar could not write the $arch archive." }

        # Read it back: exactly the expected entries, each with its mode. The mode is what a Linux
        # user gets, so a wrong one (a program that is not executable) must stop the build.
        $listing = @(& $tar -tvzf $archive)
        if ($LASTEXITCODE -ne 0) { throw "Windows' tar cannot read the $arch archive back." }
        $found = @{}
        foreach ($line in $listing) {
            if ($line -match '^(\S{10})\s.*\s(\S+)$') {
                $found[($Matches[2] -replace '^\./', '' -replace '/$', '')] = $Matches[1]
            } else {
                throw "Unreadable line in the listing of the $arch archive: $line"
            }
        }
        $problems = @()
        foreach ($entry in $entries) {
            $want = $(if ($entry.Type -eq 'dir') { 'd' } else { '-' }) + $modeText[$entry.Mode]
            if (-not $found.ContainsKey($entry.Path)) { $problems += "missing: $($entry.Path)" }
            elseif ($found[$entry.Path] -ne $want) { $problems += "$($entry.Path) has mode $($found[$entry.Path]), expected $want" }
        }
        $expectedPaths = @($entries | ForEach-Object { $_.Path })
        foreach ($path in $found.Keys) { if ($expectedPaths -notcontains $path) { $problems += "unexpected: $path" } }
        if ($problems.Count -gt 0) {
            Remove-Item -LiteralPath $archive -Force
            throw "FAIL: the $arch archive does not hold the expected entries and modes. Nothing was kept in packaging/out/linux. $($problems -join '; ')"
        }
        $archives += $archive
    }

    $hashes = New-Object Text.StringBuilder
    foreach ($archive in $archives) {
        $hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLower()
        [void]$hashes.Append("$hash  $(Split-Path -Leaf $archive)`n")
        Write-Host ("{0}  {1} ({2} bytes)" -f $hash, (Split-Path -Leaf $archive), (Get-Item -LiteralPath $archive).Length)
    }
    [IO.File]::WriteAllText((Join-Path $out 'SHA256.txt'), $hashes.ToString(), $utf8)
    $ok = $true
    Write-Output $archives
} finally {
    Pop-Location
    # The staging folder never stays; a failed build leaves nothing in packaging/out/linux either.
    if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
    if (-not $ok -and (Test-Path -LiteralPath $out)) { Remove-Item -LiteralPath $out -Recurse -Force }
}
