# Cross-builds the workspace tests for Linux ARM64 on this PC (cargo-zigbuild, glibc 2.31, the
# floor of the programs we ship), sends them to a Raspberry Pi over SSH and runs them there at
# the lowest priority. Nothing is compiled on the Pi, and nothing is written outside
# ~/asciitect-dev/<working copy>/ there. Modelled on Shotoshot's check-linux.ps1, with three
# differences: one remote folder per working copy plus a flock so that passes queue up, a
# connect timeout on SSH and a timeout per test binary, and the 2.31 floor instead of 2.36.
# Needs: the rustup target aarch64-unknown-linux-gnu, cargo-zigbuild, Zig (pip install ziglang)
# and key-based SSH access to the host (default alias "pi"). Before building anything it asks the
# host to run `true`: a host that is off ends the pass at once, with the unreachable-host message.
# -Packages: release archives (.tar.gz) that scripts/linux/run-tests.sh tries to install on the Pi
# (packaging/linux/test-install.sh). Without it, packaging/build-linux.ps1 builds the two archives
# we ship, x86-64 and ARM64, so that every pass tries what a user would download.
param([string]$RemoteHost = 'pi', [string[]]$Packages = @())
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = 'aarch64-unknown-linux-gnu'

# Test binaries that cannot pass on the Pi for a reason that belongs to the test or to the code
# it checks, not to this script. Key: "<crate folder>/<test target name>", value: why, with the
# test name and message. A skipped binary is not run at all: the lot that owns it fixes it and
# strikes its line here. Never edit the test itself to get around this list.
$Skip = [ordered]@{
}

# The same message for every way the Pi can fail us: the unreachable one is the common case.
function Stop-Linux {
    throw "Linux checks failed on $RemoteHost (see FAILED lines above). If $RemoteHost is unreachable, run verify.ps1 without -Linux and say so."
}

# The Pi is asked first, before anything is built: one that is off ends the pass in seconds, not
# after the cross-build and the two archives. The command is read-only (it runs `true`).
$sshOptions = '-o', 'BatchMode=yes', '-o', 'ConnectTimeout=10'
ssh @sshOptions $RemoteHost true
if ($LASTEXITCODE -ne 0) { Stop-Linux }

. (Join-Path $PSScriptRoot 'toolchain.ps1')
. (Join-Path $PSScriptRoot 'zig.ps1')
if (@(rustup target list --installed) -notcontains $target) {
    throw "Missing Rust target: run rustup target add $target"
}

Push-Location $root
$savedDebug = $env:CARGO_PROFILE_DEV_DEBUG
try {
    # The archives to try on the Pi: those given, otherwise the two we ship, built now. The build
    # script writes other messages to the host and its output here is only the archive paths.
    if (-not $PSBoundParameters.ContainsKey('Packages')) {
        $Packages = @(& (Join-Path $root 'packaging/build-linux.ps1') | Where-Object { $_ -like '*.tar.gz' })
        if ($Packages.Count -ne 2) { throw "packaging/build-linux.ps1 returned $($Packages.Count) archives instead of 2." }
    }
    foreach ($package in $Packages) {
        if ((Split-Path -Leaf $package) -notmatch '^asciitect-.+-linux-(x86_64|arm64)\.tar\.gz$') { throw "Not the name of an Asciitect Linux archive: $package" }
    }

    # Line tables only: far smaller binaries to send, and enough for a panic location.
    $env:CARGO_PROFILE_DEV_DEBUG = 'line-tables-only'
    $messages = cargo zigbuild --target "$target.2.31" --workspace --tests --locked --message-format json-render-diagnostics |
        Where-Object { $_ -like '{*' }
    if ($LASTEXITCODE -ne 0) { throw 'Cross-compilation failed.' }
    # Only the artifacts are read: a line is "{"reason":"compiler-artifact",...", and parsing
    # the other kinds of message would cost time for nothing.
    $artifacts = @($messages | Where-Object { $_ -like '{"reason":"compiler-artifact",*' } |
        ForEach-Object { $_ | ConvertFrom-Json } |
        Where-Object { $_.package_id -like 'path+*' })

    # One folder per package of the workspace, named after the package folder.
    $crates = @{}
    foreach ($artifact in $artifacts) {
        $folder = $artifact.manifest_path -replace '\\Cargo\.toml$', ''
        $crates[$folder] = Split-Path -Leaf $folder
    }
    # Name = the last part of the executable path, which is unique (a test binary carries a hash).
    $tests = @($artifacts | Where-Object { $_.profile.test -and $_.executable } | ForEach-Object {
        $crate = $crates[($_.manifest_path -replace '\\Cargo\.toml$', '')]
        [pscustomobject]@{ Path = $_.executable; Name = Split-Path -Leaf $_.executable; Crate = $crate; Key = "$crate/$($_.target.name)" }
    })
    $programs = @($artifacts | Where-Object { ($_.target.kind -contains 'bin') -and -not $_.profile.test -and $_.executable } |
        ForEach-Object { [pscustomobject]@{ Path = $_.executable; Name = Split-Path -Leaf $_.executable } } |
        Sort-Object Path -Unique)
    if ($tests.Count -eq 0) { throw 'No test binary found in the build output.' }
    foreach ($key in $Skip.Keys) {
        if (-not ($tests | Where-Object { $_.Key -eq $key })) { throw "Skip entry '$key' matches no test binary: strike it." }
    }
    foreach ($key in $Skip.Keys) { Write-Output "Skipped on the Pi: $key ($($Skip[$key]))" }
    $tests = @($tests | Where-Object { -not $Skip.Contains($_.Key) })
    if ($tests.Count -eq 0) { throw 'Every test binary is in the Skip list: nothing would run on the Pi.' }

    # The run folder: what the Pi receives, rebuilt from nothing every time.
    $run = Join-Path $root 'target/linux-run'
    if (Test-Path -LiteralPath $run) { Remove-Item -LiteralPath $run -Recurse -Force }
    foreach ($sub in 'bin/tests', 'bin/exe', 'src', 'packages') { [void](New-Item -ItemType Directory -Force (Join-Path $run $sub)) }
    foreach ($test in $tests) { Copy-Item -LiteralPath $test.Path -Destination (Join-Path $run "bin/tests/$($test.Name)") }
    foreach ($program in $programs) { Copy-Item -LiteralPath $program.Path -Destination (Join-Path $run "bin/exe/$($program.Name)") }
    # The sources the tests read, as the working copy has them (tracked and new, not ignored).
    $files = @(git -c core.quotePath=false ls-files -co --exclude-standard crates packaging)
    if ($LASTEXITCODE -ne 0 -or $files.Count -eq 0) { throw 'Cannot list the source files.' }
    foreach ($file in $files) {
        if ($file -match '[^\x20-\x7E]') { throw "Non-ASCII file name under crates or packaging: $file" }
        if (-not (Test-Path -LiteralPath $file)) { continue }
        $destination = Join-Path $run "src/$file"
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($destination))
        [IO.File]::Copy((Join-Path $root $file), $destination, $true)
    }
    foreach ($package in $Packages) {
        if (-not (Test-Path -LiteralPath $package) -or $package -notlike '*.tar.gz') { throw "Not an archive: $package" }
        Copy-Item -LiteralPath $package -Destination (Join-Path $run 'packages')
    }

    # Compile-time Windows paths become links (see run-tests.sh): every package folder and every
    # program, repeated in each crate folder because each test binary runs in its own.
    $links = @($crates.GetEnumerator() | ForEach-Object { @{ Name = $_.Key; Target = "src/crates/$($_.Value)" } }) +
        @($programs | ForEach-Object { @{ Name = $_.Path; Target = "bin/exe/$($_.Name)" } })
    $linksText = New-Object Text.StringBuilder
    foreach ($crate in $crates.Values) {
        foreach ($link in $links) { [void]$linksText.Append("$($link.Name)`t$($link.Target)`tsrc/crates/$crate`n") }
    }
    $testsText = New-Object Text.StringBuilder
    foreach ($test in $tests) { [void]$testsText.Append("$($test.Name)`tsrc/crates/$($test.Crate)`n") }
    # LF, no BOM: these files are read by sh.
    $utf8 = New-Object Text.UTF8Encoding($false)
    [IO.File]::WriteAllText((Join-Path $run 'links.tsv'), $linksText.ToString(), $utf8)
    [IO.File]::WriteAllText((Join-Path $run 'tests.tsv'), $testsText.ToString(), $utf8)
    $script = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'linux/run-tests.sh')).Replace("`r`n", "`n")
    [IO.File]::WriteAllText((Join-Path $run 'run.sh'), $script, $utf8)

    # Windows' own tar, never Git's.
    $archive = 'target/linux-run.tar.gz'
    if (Test-Path -LiteralPath $archive) { Remove-Item -LiteralPath $archive -Force }
    & (Join-Path $env:SystemRoot 'System32\tar.exe') -czf $archive -C 'target/linux-run' .
    if ($LASTEXITCODE -ne 0) { throw 'Cannot pack the run folder.' }
    $megabytes = [math]::Round((Get-Item -LiteralPath $archive).Length / 1MB, 1)
    Write-Output "Sending $($tests.Count) test binaries, $($programs.Count) programs, $($Packages.Count) archives ($megabytes MB) to $RemoteHost"

    # One folder per working copy: the name of the root folder, reduced to safe characters.
    $name = (Split-Path -Leaf $root) -replace '[^A-Za-z0-9._-]', '_'
    if ($name -notmatch '[A-Za-z0-9]') { throw "No usable folder name for the remote copy: $root" }
    ssh @sshOptions $RemoteHost 'mkdir -p ~/asciitect-dev'
    if ($LASTEXITCODE -ne 0) { Stop-Linux }
    scp -B -o ConnectTimeout=10 -o ServerAliveInterval=15 -o ServerAliveCountMax=8 $archive "${RemoteHost}:asciitect-dev/$name.tar.gz"
    if ($LASTEXITCODE -ne 0) { Stop-Linux }
    # What the Pi runs, as one script for "sh -c". It holds no double quote and no single quote,
    # which Windows PowerShell 5.1 would mangle or which would end the sh -c argument: that is
    # why $D is not quoted (the name holds only [A-Za-z0-9._-]) and why "\~" keeps the tilde
    # from being expanded in the message.
    # It runs INSIDE the lock, which departs from the plan's order (unpack, then lock) on purpose:
    # two passes of the same working copy can no longer erase each other's folder. Everything
    # runs at the lowest priority, and under ionice class 3 when ionice exists.
    # First it refuses to start when less than 5 GB (5242880 KB) is free where it unpacks.
    $body = 'D=$HOME/asciitect-dev/' + $name + '; ' +
        'set -- $(df -Pk $HOME/asciitect-dev | tail -n 1); ' +
        'if [ ${4:-0} -lt 5242880 ]; then echo FAILED: less than 5 GB free in \~/asciitect-dev; rm -f $D.tar.gz; exit 1; fi; ' +
        'if command -v ionice >/dev/null 2>&1; then set -- ionice -c3 nice -n 19; else set -- nice -n 19; fi; ' +
        '$@ rm -rf $D && $@ mkdir -p $D && $@ tar -xzf $D.tar.gz -C $D; s=$?; ' +
        '$@ rm -f $D.tar.gz; [ $s = 0 ] || exit $s; ' +
        'exec $@ sh $D/run.sh'
    $remote = 'flock ~/asciitect-dev/.lock nice -n 19 sh -c ' + "'" + $body + "'"
    $output = ssh @sshOptions -o ServerAliveInterval=15 -o ServerAliveCountMax=8 $RemoteHost $remote |
        ForEach-Object { Write-Host $_; $_ }
    if ($LASTEXITCODE -ne 0) { Stop-Linux }
    $summary = [regex]::Match(($output -join "`n"), '(?m)^LINUX passed=(\d+) status=0\s*$')
    if (-not $summary.Success) { throw "The Pi ended without its LINUX summary line: the verdict cannot be read." }
    # Every archive sent must have been installed and removed: its own PASS line, not just a 0 status.
    foreach ($package in $Packages) {
        $arch = [regex]::Match((Split-Path -Leaf $package), '-linux-(x86_64|arm64)\.tar\.gz$').Groups[1].Value
        if (-not [regex]::IsMatch(($output -join "`n"), "(?m)^PACKAGE $arch PASS\s*$")) { throw "The Pi did not report PACKAGE $arch PASS: the $arch archive was not tried." }
    }
    Write-Output "Linux: $($summary.Groups[1].Value) tests passed on $RemoteHost (aarch64, glibc 2.31 floor)"
    if ($Packages.Count -gt 0) { Write-Output "Linux: $($Packages.Count) archive(s) installed and removed on ${RemoteHost}: $(($Packages | ForEach-Object { Split-Path -Leaf $_ }) -join ', ')" }
    $skipped = @($output | Where-Object { $_ -like 'SKIPPED:*' }).Count
    if ($skipped -gt 0) { Write-Output "Linux: $skipped test(s) skipped on the Pi, see the SKIPPED lines above: they passed without reaching what they check." }
} finally {
    $env:CARGO_PROFILE_DEV_DEBUG = $savedDebug
    Pop-Location
}
