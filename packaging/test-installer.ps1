# Checks the setup's version info, installs the built installer silently, twice, checks the
# uninstall entry, opens a drawing through its association, uninstalls while the program runs
# (it must be closed, and a copy running from another folder must not be), and fails on
# anything left behind. Needs a desktop session. The programs it launches get their own data
# folder: the real %APPDATA%\Asciitect must come out unchanged.
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$version = [regex]::Match([IO.File]::ReadAllText((Join-Path $root 'Cargo.toml')), '(?m)^version = "([^"]+)"').Groups[1].Value
$setup = Join-Path $PSScriptRoot "out/Asciitect-Setup-$version.exe"
$classes = 'HKCU:\Software\Classes'
$uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{8E78C804-0DA3-4825-955A-31A31D18B12E}_is1'
$startMenu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Asciitect.lnk'
$desktop = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'Asciitect.lnk'
$realAppData = $env:APPDATA
$realData = Join-Path $realAppData 'Asciitect'
$traces = @((Join-Path $env:LOCALAPPDATA 'Programs/Asciitect/asciitect.exe'), $uninstallKey, "$classes\.asciitect", "$classes\Asciitect.Drawing", $startMenu, $desktop)
foreach ($trace in $traces) {
    if (Test-Path -LiteralPath $trace) { throw "This test needs a machine without Asciitect. Found: $trace" }
}
# Every file of the real data folder with its hash, to prove the test left it alone.
function Get-DataState {
    if (-not (Test-Path -LiteralPath $realData)) { return '' }
    (Get-ChildItem -LiteralPath $realData -File -Recurse | Sort-Object FullName |
        ForEach-Object { $_.FullName + ' ' + (Get-FileHash -LiteralPath $_.FullName).Hash }) -join "`n"
}
$before = Get-DataState
$accent = [char]0xE9
$work = Join-Path $root 'target/installer-test'
if (Test-Path -LiteralPath $work) { Remove-Item -LiteralPath $work -Recurse -Force }
$appDir = Join-Path $work ("Asciitect espace $accent")
$exe = Join-Path $appDir 'asciitect.exe'
$uninstaller = Join-Path $appDir 'unins000.exe'
$silent = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART')
# A copy of the release program that runs from another folder while the uninstall happens.
$decoyExe = Join-Path $work 'decoy/asciitect.exe'
$log = Join-Path $work 'uninstall.log'
# What Explorer and "Apps & features" show for the setup itself, read before anything installs.
$info = (Get-Item -LiteralPath $setup).VersionInfo
$setupFields = [ordered]@{
    ProductName    = 'Asciitect'
    CompanyName    = 'Mickael Mancini'
    LegalCopyright = 'Copyright (c) 2026 Mickael Mancini'
}
foreach ($field in $setupFields.Keys) {
    # Inno pads the strings of its version resource with spaces, to a fixed width.
    $value = ([string]$info.$field).TrimEnd(' ')
    if ($value -cne $setupFields[$field]) { throw "Setup version info mismatch: $field is '$value'" }
}
if (-not ([string]$info.ProductVersion).StartsWith($version, [StringComparison]::Ordinal)) {
    throw "Setup version info mismatch: ProductVersion is '$($info.ProductVersion)'"
}
try {
    # First in French, then over itself in English: each pass leaves the code of its language
    # beside the program (its first launch speaks it) and names the drawings' type in it.
    $passes = @(
        @{ Name = 'First install, in French'; Lang = 'french'; Code = 'fr'; Type = 'Dessin Asciitect' },
        @{ Name = 'Install over itself, in English'; Lang = 'english'; Code = 'en'; Type = 'Asciitect drawing' }
    )
    foreach ($run in $passes) {
        $pass = $run.Name
        $p = Start-Process -FilePath $setup -ArgumentList ($silent + ('/DIR="' + $appDir + '"') + ('/LANG=' + $run.Lang)) -PassThru -Wait
        if ($p.ExitCode -ne 0) { throw "$pass failed: $($p.ExitCode)" }
        $code = [IO.File]::ReadAllText((Join-Path $appDir 'language.txt')).Trim()
        if ($code -cne $run.Code) { throw "$pass left the language '$code', expected '$($run.Code)'" }
        $typeName = (Get-Item -LiteralPath "$classes\Asciitect.Drawing" -ErrorAction SilentlyContinue).GetValue('')
        if ($typeName -cne $run.Type) { throw "$pass named the file type '$typeName', expected '$($run.Type)'" }
        # The entry Windows lists the program by, and the one the uninstaller is found through.
        $entry = Get-ItemProperty -LiteralPath $uninstallKey -ErrorAction SilentlyContinue
        if (-not $entry) { throw 'The uninstall entry is missing' }
        $entryFields = [ordered]@{ DisplayName = 'Asciitect'; DisplayVersion = $version; Publisher = 'Mickael Mancini' }
        foreach ($field in $entryFields.Keys) {
            if ($entry.$field -cne $entryFields[$field]) { throw "Uninstall entry mismatch: $field is '$($entry.$field)'" }
        }
    }
    if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath (Join-Path $root 'target/release/asciitect.exe') -Algorithm SHA256).Hash) {
        throw 'The installed program is not the verified one'
    }
    & (Join-Path $root 'scripts/check-identity.ps1') -Path $exe
    foreach ($file in 'LICENSE.txt', 'THIRD-PARTY-NOTICES.txt') {
        if (-not (Test-Path -LiteralPath (Join-Path $appDir $file))) { throw "Not installed: $file" }
    }
    $extensionKey = Get-Item -LiteralPath "$classes\.asciitect" -ErrorAction SilentlyContinue
    if (-not $extensionKey -or $extensionKey.GetValue('') -cne 'Asciitect.Drawing') { throw 'The .asciitect extension is not associated' }
    $commandKey = Get-Item -LiteralPath "$classes\Asciitect.Drawing\shell\open\command" -ErrorAction SilentlyContinue
    if (-not $commandKey) { throw 'Association command mismatch: the open command is missing' }
    $command = $commandKey.GetValue('')
    if ($command -cne ('"' + $exe + '" "%1"')) { throw "Association command mismatch: $command" }
    # The type's display name and the icon .asciitect files carry in Explorer.
    $typeKey = Get-Item -LiteralPath "$classes\Asciitect.Drawing" -ErrorAction SilentlyContinue
    if (-not $typeKey) { throw 'The Asciitect.Drawing type is missing' }
    if ($typeKey.GetValue('') -cne 'Asciitect drawing') { throw "File type name mismatch: $($typeKey.GetValue(''))" }
    $iconKey = Get-Item -LiteralPath "$classes\Asciitect.Drawing\DefaultIcon" -ErrorAction SilentlyContinue
    if (-not $iconKey) { throw 'File type icon mismatch: the DefaultIcon key is missing' }
    if ($iconKey.GetValue('') -cne ($exe + ',0')) { throw "File type icon mismatch: $($iconKey.GetValue(''))" }
    foreach ($shortcut in $startMenu, $desktop) {
        if (-not (Test-Path -LiteralPath $shortcut)) { throw "Missing shortcut: $shortcut" }
    }

    # Open a drawing the way a double-click does, in a folder with a space and an accent.
    $stem = 'feu ' + $accent + 't' + $accent
    $drawings = Join-Path $work ("dessins espace $accent")
    [void](New-Item -ItemType Directory -Force $drawings)
    $drawing = Join-Path $drawings ($stem + '.asciitect')
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'sample.asciitect') -Destination $drawing
    $title = $stem + ' - Asciitect'
    $fakeAppData = Join-Path $work 'appdata'
    [void](New-Item -ItemType Directory -Force $fakeAppData)
    $env:APPDATA = $fakeAppData
    try { Start-Process -FilePath $drawing } finally { $env:APPDATA = $realAppData }
    $deadline = (Get-Date).AddSeconds(30)
    $window = $null
    do {
        Start-Sleep -Milliseconds 250
        $window = Get-Process -Name asciitect -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Select-Object -First 1
    } until (($window -and $window.MainWindowTitle -ceq $title) -or (Get-Date) -gt $deadline)
    if (-not $window) { throw 'Opening the drawing did not start the installed program' }
    $seen = $window.MainWindowTitle
    if ($seen -cne $title) {
        Stop-Process -Id $window.Id -Force
        throw "Window title is '$seen', expected '$title'"
    }
    # The program claims its backup file under %APPDATA%\Asciitect\recovery at launch: finding
    # it under the stand-in folder proves the redirect worked, so that the check that the real
    # data folder is unchanged means something.
    $claims = Get-ChildItem -LiteralPath (Join-Path $fakeAppData 'Asciitect/recovery') -Filter 'session-*.lock' -ErrorAction SilentlyContinue
    if (-not $claims) { throw "The program did not use the stand-in data folder: no backup claim under $fakeAppData" }
    [void]$window.CloseMainWindow()
    if (-not $window.WaitForExit(15000)) {
        Stop-Process -Id $window.Id -Force
        throw 'The installed program did not close'
    }

    # Uninstall while the installed program runs, next to a copy of it that runs from another
    # folder. The uninstaller must close the first and leave the second alone: it closes by
    # exact path.
    [void](New-Item -ItemType Directory -Force (Split-Path -Parent $decoyExe))
    Copy-Item -LiteralPath (Join-Path $root 'target/release/asciitect.exe') -Destination $decoyExe
    $env:APPDATA = $fakeAppData
    try {
        $running = Start-Process -FilePath $exe -PassThru
        $decoy = Start-Process -FilePath $decoyExe -PassThru
    } finally { $env:APPDATA = $realAppData }
    $deadline = (Get-Date).AddSeconds(30)
    do {
        Start-Sleep -Milliseconds 250
        $running.Refresh()
    } until ($running.MainWindowTitle -or (Get-Date) -gt $deadline)
    if (-not $running.MainWindowTitle) { throw 'The installed program showed no window before the uninstall' }
    # The check below judges that the uninstaller left the copy alone: it means nothing if the copy was never running.
    if ($decoy.HasExited) { throw 'The copy of the program outside the install folder did not stay running: the uninstall-while-running check cannot be judged' }

    $p = Start-Process -FilePath $uninstaller -ArgumentList ($silent + "/LOG=`"$log`"") -PassThru -Wait
    if ($p.ExitCode -ne 0) { throw "Uninstall failed: $($p.ExitCode)" }
    # The log can stay open for a moment while the uninstaller exits.
    $deadline = (Get-Date).AddSeconds(10)
    $logged = $false
    $unread = ''
    do {
        $unread = ''
        try {
            $stream = [IO.File]::Open($log, 'Open', 'Read', 'ReadWrite')
            try { $logged = (New-Object IO.StreamReader($stream)).ReadToEnd().Contains('Closing running Asciitect processes') } finally { $stream.Dispose() }
        } catch { $logged = $false; $unread = " (the log could not be read: $($_.Exception.Message))" }
        if (-not $logged) { Start-Sleep -Milliseconds 250 }
    } until ($logged -or (Get-Date) -gt $deadline)
    if (-not $logged) { throw "The uninstaller did not log that it closed the running program: $log$unread" }
    $running.Refresh()
    if (-not $running.HasExited) { throw 'The uninstaller left the installed program running' }
    if ($decoy.HasExited) { throw 'The uninstaller closed a copy of the program that runs from another folder' }
    foreach ($trace in @($exe) + $traces) {
        if (Test-Path -LiteralPath $trace) { throw "Left behind after uninstall: $trace" }
    }
    # The uninstaller removes its own folder in a second, asynchronous phase.
    $deadline = (Get-Date).AddSeconds(10)
    while ((Test-Path -LiteralPath $appDir) -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 250 }
    if (Test-Path -LiteralPath $appDir) {
        $left = (Get-ChildItem -LiteralPath $appDir -Force -Recurse -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName }) -join ', '
        throw "Left behind after uninstall: the folder $appDir still holds: $left"
    }
    if ((Get-DataState) -cne $before) { throw "The test changed the real data folder: $realData" }
} finally {
    # A failed run must not block the next one: close the programs this test started (only the
    # ones running from $exe and from the copy), then take the installation away again.
    Get-Process -Name asciitect -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe -or $_.Path -eq $decoyExe } | ForEach-Object {
        Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue
        [void]$_.WaitForExit(15000)
    }
    if (Test-Path -LiteralPath $uninstaller) { Start-Process -FilePath $uninstaller -ArgumentList $silent -Wait }
}
Remove-Item -LiteralPath $work -Recurse -Force
Write-Output 'Installer: install, reinstall, association, drawing opened by its file, uninstall: PASS'
