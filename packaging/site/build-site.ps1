# Fills <Site>/asciitect/ from Asciitect's own outputs. One command; exit code 1 on any failure.
#   build-site.ps1 -Site <path of the site repository>
# It refuses unless "verify.ps1 -Installer" passed, installer test included, on this very commit
# (HEAD) with the release program now in target/release (target/reports/installer-passed.txt).
# It also refuses a version without its changelog entry (scripts/changelog.mjs check), and a
# version already built here from other program sources: new content means a new number. The
# local tag v<version>, set at the end of the first successful run, records what a number holds;
# "git tag -d v<version>" frees a number that was built but never deployed.
# It builds the installer (build-installer.ps1 refuses unless "verify.ps1 -Installer" approved
# the release program on this very commit, HEAD), the two Linux archives (build-linux.ps1, whose
# archives are reproducible: the same commit gives the bytes "verify.ps1 -Installer" installed on
# the Pi), the browser folder, the films, the artwork and a capture of the online application
# (capture-online.mjs, in Edge).
# Then, under <Site>/asciitect/:
#   downloads/  Asciitect-Setup-<version>.exe, asciitect-<version>-linux-<x86_64|arm64>.tar.gz
#               (copied byte for byte; any older installer or archive is removed) and SHA256.txt,
#               which lists the three
#   app/        a mirror of packaging/out/web (extra files removed)
#   assets/     the films, the artwork and online.png (the online application, filmed in Edge)
# and stamps <Site>/asciitect/index.html (version, size, hash, download link) with stamp.mjs.
# While that page does not exist yet, the files are copied and the stamping is skipped.
# The site repository must have no change in tracked files outside asciitect/; nothing is
# committed or published here, and nothing outside asciitect/ is touched.
param([Parameter(Mandatory = $true)][string]$Site)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
# Resolved first: a relative -Site is relative to where the command was typed.
$Site = [IO.Path]::GetFullPath([IO.Path]::Combine((Get-Location).Path, $Site))
$work = Join-Path ([IO.Path]::GetTempPath()) ('asciitect-site-' + [Guid]::NewGuid().ToString('N'))

# Runs a script in its own PowerShell, so that its failure is seen through the exit code.
function Invoke-Step([string]$Name, [string]$File, [string[]]$Arguments = @()) {
    Write-Output "== $Name"
    & powershell -NoProfile -ExecutionPolicy Bypass -File $File @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Name failed (exit code $LASTEXITCODE)." }
}

try {
    if (-not (Test-Path -LiteralPath $Site -PathType Container)) { throw "No site folder at $Site." }
    git -C $Site rev-parse --git-dir | Out-Null
    if ($LASTEXITCODE -ne 0) { throw "$Site is not a git repository." }
    # Tracked files only: untracked mockups are judged when the site is deployed.
    $dirty = @(git -C $Site status --porcelain --untracked-files=no | ForEach-Object {
            # "XY path" or "XY old -> new"; git quotes paths with unusual characters.
            ($_.Substring(3) -split ' -> ') | ForEach-Object { $_.Trim('"') }
        } | Where-Object { -not $_.StartsWith('asciitect/') })
    if ($dirty.Count -gt 0) {
        throw "The site has uncommitted changes outside asciitect/, commit or discard them first:`n  $($dirty -join "`n  ")"
    }

    $version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
    if (-not $version) { throw 'No version found in Cargo.toml' }
    $installerName = "Asciitect-Setup-$version.exe"

    # Only a program whose installer passed its real test, on this very commit, goes online:
    # verify.ps1 -Installer writes this marker (commit, then program hash) once that test passes.
    $head = (git -C $root rev-parse HEAD)
    if ($LASTEXITCODE -ne 0 -or -not $head) { throw 'Cannot read the HEAD of Asciitect.' }
    $exe = Join-Path $root 'target/release/asciitect.exe'
    $passed = Join-Path $root 'target/reports/installer-passed.txt'
    if (-not (Test-Path -LiteralPath $exe) -or -not (Test-Path -LiteralPath $passed) -or
        ([IO.File]::ReadAllText($passed)).Trim() -ne "$head`n$((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash)") {
        throw "The installer of this program has not passed its test on commit $($head): run verify.ps1 -Installer."
    }

    # No version ships without its entry in changelog.json, and CHANGELOG.md must follow it.
    node (Join-Path $root 'scripts/changelog.mjs') check
    if ($LASTEXITCODE -ne 0) { throw "changelog.json is not ready for version $version (see above)." }
    # The sources of what goes online: a number already built from other sources is refused.
    $programPaths = @('crates', 'Cargo.toml', 'Cargo.lock', 'LICENSE', 'packaging/asciitect.iss',
        'packaging/web', 'packaging/THIRD-PARTY-NOTICES.txt')
    $tag = "v$version"
    $tagged = git -C $root rev-parse -q --verify "refs/tags/$tag^{commit}"
    if ($tagged) {
        git -C $root diff --quiet $tagged $head -- @programPaths
        if ($LASTEXITCODE -eq 1) {
            throw "Version $version was built from commit $tagged and the program has changed since: give it a new number (Cargo.toml and changelog.json)."
        }
        if ($LASTEXITCODE -ne 0) { throw "Cannot compare HEAD with tag $tag." }
    }

    Invoke-Step 'Installer' (Join-Path $root 'packaging/build-installer.ps1')
    Invoke-Step 'Linux archives' (Join-Path $root 'packaging/build-linux.ps1')
    Invoke-Step 'Browser folder' (Join-Path $root 'packaging/build-web.ps1')
    $films = Join-Path $work 'films'
    $art = Join-Path $work 'art'
    Invoke-Step 'Films' (Join-Path $PSScriptRoot 'film.ps1') @('-Out', $films)
    Invoke-Step 'Artwork' (Join-Path $PSScriptRoot 'render-art.ps1') @('-Out', $art)
    # The online application as a visitor sees it, opened on the campfire drawing.
    Write-Output '== Online capture'
    node (Join-Path $PSScriptRoot 'capture-online.mjs') (Join-Path $root 'packaging/out/web') (Join-Path $PSScriptRoot 'art/campfire.asciitect') (Join-Path $art 'online.png')
    if ($LASTEXITCODE -ne 0) { throw "Online capture failed (exit code $LASTEXITCODE)." }

    # The installer must be the one of this version, and SHA256.txt must tell its hash.
    $out = Join-Path $root 'packaging/out'
    $installer = Join-Path $out $installerName
    $sums = Join-Path $out 'SHA256.txt'
    foreach ($file in $installer, $sums, (Join-Path $out 'web/index.html')) {
        if (-not (Test-Path -LiteralPath $file)) { throw "Missing $file after the build." }
    }
    $listed = [IO.File]::ReadAllText($sums).Trim()
    $actual = (Get-FileHash -LiteralPath $installer -Algorithm SHA256).Hash
    if ($listed -ne "$actual  $installerName") { throw "SHA256.txt does not match $installerName." }

    # The two Linux archives of this version, each one vouched for by build-linux.ps1's SHA256.txt.
    $linuxOut = Join-Path $out 'linux'
    $linuxSums = [IO.File]::ReadAllText((Join-Path $linuxOut 'SHA256.txt')).Trim()
    $archives = foreach ($arch in 'x86_64', 'arm64') {
        $name = "asciitect-$version-linux-$arch.tar.gz"
        $archive = Join-Path $linuxOut $name
        if (-not (Test-Path -LiteralPath $archive)) { throw "Missing $archive after the build." }
        $hash = (Get-FileHash -LiteralPath $archive -Algorithm SHA256).Hash.ToLower()
        if (($linuxSums -split "`n" | ForEach-Object { $_.Trim() }) -notcontains "$hash  $name") {
            throw "packaging/out/linux/SHA256.txt does not match $name."
        }
        $archive
    }
    # One SHA256.txt for the three downloads: the installer's line, then the archives'.
    $allSums = "$listed`n$linuxSums`n"

    # Everything is checked: from here on, the copies.
    $target = Join-Path $Site 'asciitect'
    foreach ($folder in 'downloads', 'app', 'assets') { [void](New-Item -ItemType Directory -Force (Join-Path $target $folder)) }

    $downloads = Join-Path $target 'downloads'
    Get-ChildItem -LiteralPath $downloads -Filter 'Asciitect-Setup-*.exe' | Remove-Item -Force
    Get-ChildItem -LiteralPath $downloads -Filter 'asciitect-*-linux-*.tar.gz' | Remove-Item -Force
    Copy-Item -LiteralPath $installer -Destination $downloads
    foreach ($archive in $archives) { Copy-Item -LiteralPath $archive -Destination $downloads }
    [IO.File]::WriteAllText((Join-Path $downloads 'SHA256.txt'), $allSums, (New-Object Text.UTF8Encoding($false)))

    $app = Join-Path $target 'app'
    Get-ChildItem -LiteralPath $app -Force | Remove-Item -Recurse -Force
    Copy-Item -Path (Join-Path $out 'web/*') -Destination $app -Recurse

    $assets = Join-Path $target 'assets'
    foreach ($source in $films, $art) {
        Copy-Item -Path (Join-Path $source '*') -Destination $assets -Force
    }

    $page = Join-Path $target 'index.html'
    if (Test-Path -LiteralPath $page) {
        Write-Output '== Gallery tiles'
        node (Join-Path $PSScriptRoot 'gallery-page.mjs') $page
        if ($LASTEXITCODE -ne 0) { throw "gallery-page.mjs failed (exit code $LASTEXITCODE)." }
        Write-Output '== Stamp'
        $sitedArchives = foreach ($archive in $archives) { Join-Path $downloads (Split-Path -Leaf $archive) }
        node (Join-Path $PSScriptRoot 'stamp.mjs') $page (Join-Path $downloads $installerName) (Join-Path $downloads 'SHA256.txt') @sitedArchives
        if ($LASTEXITCODE -ne 0) { throw "stamp.mjs failed (exit code $LASTEXITCODE)." }
    } else {
        Write-Output "No $page yet: files copied, stamping skipped. Run this command again once the page exists."
    }
    if (-not $tagged) {
        git -C $root tag $tag $head
        if ($LASTEXITCODE -ne 0) { throw "Cannot set tag $tag on $head." }
        Write-Output "Version $version is now tied to commit $head (tag $tag)."
    }
    Write-Output "Site folder filled: $target"
} catch {
    [Console]::Error.WriteLine("build-site: $_")
    exit 1
} finally {
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
