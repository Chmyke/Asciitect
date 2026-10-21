# Builds packaging/THIRD-PARTY-NOTICES.txt from what the Windows program, the Linux programs and the browser build embed.
# With -Check, writes nothing and fails when the committed file is out of date.
param([switch]$Check)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = Join-Path $root 'packaging/THIRD-PARTY-NOTICES.txt'
$utf8 = New-Object Text.UTF8Encoding($false)
# Words the text of each license always contains. A license missing here is never relied on:
# someone has to read it before it ships.
$markers = [ordered]@{
    'MIT'             = 'Permission is hereby granted'
    'Apache-2.0'      = 'Apache License'
    'BSD-2-Clause'    = 'Redistributions of source code'
    'BSD-3-Clause'    = 'Redistributions of source code'
    'ISC'             = 'Permission to use, copy, modify'
    'Zlib'            = 'This software is provided ''as-is'''
    'BSL-1.0'         = 'Boost Software License'
    'Unicode-3.0'     = 'UNICODE LICENSE V3'
    'OFL-1.1'         = 'SIL OPEN FONT LICENSE'
    'Ubuntu-font-1.0' = 'UBUNTU FONT LICENCE'
    'Unlicense'       = 'This is free and unencumbered software'
    'CC0-1.0'         = 'CC0 1.0 Universal'
    'MIT-0'           = 'MIT No Attribution'
    '0BSD'            = 'Permission to use, copy, modify'
}
# Crates that ship no license text of their own (their repository holds it at the workspace
# root), with the copyright notice taken from their Cargo.toml authors (khronos_api: from the
# header of the registry files it embeds). MIT, Apache-2.0 and BSL-1.0 all ask for that notice
# to travel with the work, so it is printed in the crate's entry. They rely on the standard
# texts present elsewhere in the notices. A text-less crate missing here stops the script until
# someone has read its license and found its holders; an entry that is no longer needed stops
# it too, so the table cannot rot.
$copyright = [ordered]@{
    'accesskit'     = @('Copyright (c) The AccessKit contributors')
    'clipboard-win' = @('Copyright (c) Douman')
    'ecolor'        = @('Copyright (c) Emil Ernerfeldt, Andreas Reich')
    'eframe'        = @('Copyright (c) Emil Ernerfeldt')
    'egui'          = @('Copyright (c) Emil Ernerfeldt')
    'egui_glow'     = @('Copyright (c) Emil Ernerfeldt')
    'egui-winit'    = @('Copyright (c) Emil Ernerfeldt')
    'emath'         = @('Copyright (c) Emil Ernerfeldt')
    'epaint'        = @('Copyright (c) Emil Ernerfeldt')
    'gl_generator'  = @('Copyright (c) Brendan Zabarauskas, Corey Richardson, Arseny Kapoulkine')
    'khronos_api'   = @(
        'Copyright (c) Brendan Zabarauskas, Corey Richardson, Arseny Kapoulkine, Pierre Krieger',
        'Copyright (c) 2013-2018 The Khronos Group Inc. (the API registry files it embeds)'
    )
    'profiling'     = @('Copyright (c) Philip Degarmo')
}
$textless = @($copyright.Keys)
# Whether $script:haystack holds the texts a license expression asks for: every term of an AND,
# one term of an OR. AND binds tighter than OR, "X WITH exception" counts as X, and a
# reciprocal or unknown license is never the one relied on. The whole expression must be
# consumed and its parentheses must balance.
function Test-Term {
    $token = $script:tokens[$script:at]
    $script:at++
    if ($null -eq $token) {
        $script:malformed = $true
        return $false
    }
    if ($token -eq '(') {
        $ok = Test-Or
        if ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq ')') {
            $script:at++
        } else {
            $script:malformed = $true
        }
    } else {
        $ok = $token -notmatch 'GPL' -and $markers.Contains($token) -and
            $script:haystack.IndexOf($markers[$token], [StringComparison]::OrdinalIgnoreCase) -ge 0
    }
    if ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'WITH') {
        # The exception name must exist and must not be an operator or a parenthesis.
        if ($script:at + 1 -lt $script:tokens.Count -and $script:tokens[$script:at + 1] -notin @('(', ')', 'AND', 'OR', 'WITH')) {
            $script:at += 2
        } else {
            $script:malformed = $true
        }
    }
    $ok
}
function Test-And {
    $ok = Test-Term
    while ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'AND') {
        $script:at++
        $next = Test-Term
        $ok = $ok -and $next
    }
    $ok
}
function Test-Or {
    $ok = Test-And
    while ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'OR') {
        $script:at++
        $next = Test-And
        $ok = $ok -or $next
    }
    $ok
}
# Whether $text holds what a whole license expression asks for. Legacy manifests write
# "MIT/Apache-2.0" for a choice.
function Test-License([string]$expression, [string]$text) {
    $script:tokens = @([regex]::Matches($expression.Replace('/', ' OR '), '\(|\)|[^\s()]+') | ForEach-Object { $_.Value })
    $script:at = 0
    $script:haystack = $text
    $script:malformed = $false
    if ($script:tokens.Count -eq 0) { return $false }
    $ok = Test-Or
    return [bool]($ok -and -not $script:malformed -and $script:at -eq $script:tokens.Count)
}
# The evaluator proves itself on every run: each failure path below is exercised here.
$mit = $markers['MIT']
$apache = $markers['Apache-2.0']
$unicode = $markers['Unicode-3.0']
$cases = @(
    @('MIT', $mit, $true),
    @('MIT', '', $false),
    @('MIT AND GPL-3.0-only', $mit, $false),
    @('GPL-3.0-or-later', $mit, $false),
    @('LGPL-2.1', $mit, $false),
    @('MPL-2.0', "$mit $apache", $false),
    @('Apache-2.0 OR GPL-2.0-only', $apache, $true),
    @('(MIT OR Apache-2.0) AND Unicode-3.0', $mit, $false),
    @('(MIT OR Apache-2.0) AND Unicode-3.0', "$mit $unicode", $true),
    @('MIT OR Apache-2.0 AND Unicode-3.0', $mit, $true),
    @('MIT AND Apache-2.0', $mit, $false),
    @('Apache-2.0 WITH LLVM-exception', $apache, $true),
    @('MIT WITH (', $mit, $false),
    @('Apache-2.0 WITH )', $apache, $false),
    @('(Apache-2.0 WITH) )', $apache, $false),
    @('MIT WITH', $mit, $false),
    @('MIT WITH AND Apache-2.0', "$mit $apache", $false),
    @('MIT/Apache-2.0', $mit, $true),
    @('MIT GPL-3.0-only', $mit, $false),
    @('MIT FOO', $mit, $false),
    @('(MIT', $mit, $false),
    @('MIT)', $mit, $false),
    @('MIT AND', $mit, $false)
)
foreach ($case in $cases) {
    if ((Test-License $case[0] $case[1]) -ne $case[2]) {
        throw "Self-test failed: '$($case[0])' should give $($case[2])"
    }
}
Push-Location $root
try {
    # One list for the programs that are published: a crate built into any of them is credited.
    $packages = @{}
    $visited = New-Object 'System.Collections.Generic.HashSet[string]'
    foreach ($platform in 'x86_64-pc-windows-msvc', 'x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu', 'wasm32-unknown-unknown') {
        $metadata = cargo metadata --locked --format-version 1 --filter-platform $platform | ConvertFrom-Json
        if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect dependency licenses' }
        # What cargo builds for this platform without the dev-dependencies. cargo metadata alone is not
        # enough: it also counts the features that a dev-dependency turns on (the renderer of the film
        # tests asks eframe for wgpu), and crates only the tests build would be credited.
        $tree = cargo tree --locked -p asciitect_app -e normal,build --target $platform --prefix none --format '{p}'
        if ($LASTEXITCODE -ne 0) { throw 'Cannot list the crates that are built' }
        $built = New-Object 'System.Collections.Generic.HashSet[string]'
        foreach ($line in $tree) {
            if ($line -match '^(\S+) v(\S+)') { [void]$built.Add($Matches[1] + ' ' + $Matches[2]) }
        }
        $nodes = @{}
        foreach ($package in $metadata.packages) { $packages[$package.id] = $package }
        foreach ($node in $metadata.resolve.nodes) { $nodes[$node.id] = $node }
        $app = $metadata.packages | Where-Object { $_.name -eq 'asciitect_app' }
        $queue = New-Object 'System.Collections.Generic.Queue[string]'
        $queue.Enqueue($app.id)
        $reached = New-Object 'System.Collections.Generic.HashSet[string]'
        while ($queue.Count -gt 0) {
            $id = $queue.Dequeue()
            if (-not $reached.Add($id)) { continue }
            [void]$visited.Add($id)
            foreach ($dep in $nodes[$id].deps) {
                $crate = $packages[$dep.pkg]
                if (@($dep.dep_kinds | Where-Object { $_.kind -ne 'dev' }).Count -gt 0 -and $built.Contains($crate.name + ' ' + $crate.version)) {
                    $queue.Enqueue($dep.pkg)
                }
            }
        }
    }
    $text = New-Object Text.StringBuilder
    [void]$text.Append("Asciitect - third-party notices`n`n")
    [void]$text.Append("Bundled resources`n`n")
    # The credits and licenses of the built-in fonts are kept in one file, which the program's own
    # tests hold to the credits it shows; it is UTF-8 (the names of the fonts hold a multiplication sign).
    $fontNotices = [IO.File]::ReadAllText((Join-Path $root 'crates/asciitect_io/assets/library/NOTICES.txt'), $utf8).Replace("`r`n", "`n").TrimEnd()
    [void]$text.Append("$fontNotices`n`n")
    [void]$text.Append("Default palette`n`n")
    [void]$text.Append("Resurrect 64 by Kerrie Lake. Free to use.`n")
    [void]$text.Append("https://lospec.com/palette-list/resurrect-64`n`n")
    # Ordinal order, so the file does not depend on the culture of the machine.
    $byKey = New-Object 'System.Collections.Generic.Dictionary[string,object]' ([StringComparer]::Ordinal)
    foreach ($p in @($visited | ForEach-Object { $packages[$_] } | Where-Object { $_.source })) {
        $byKey.Add($p.name + ' ' + $p.version, $p)
    }
    $sortKeys = [string[]]@($byKey.Keys)
    [Array]::Sort($sortKeys, [StringComparer]::Ordinal)
    $ordered = @($sortKeys | ForEach-Object { $byKey[$_] })
    # sctk-adwaita draws the title bar of the Linux window with a font it embeds (include_bytes of
    # src/title/Cantarell-Regular.ttf) and ships no license text for it: the notice below is the one
    # the font itself carries (name table, ids 0 and 13). The full text of the OFL is printed once,
    # under epaint_default_fonts; the check at the end fails if it ever leaves the file.
    $titleFont = @($ordered | Where-Object { $_.name -eq 'sctk-adwaita' })
    if ($titleFont.Count -gt 0) {
        if (-not (Test-Path -LiteralPath (Join-Path (Split-Path -Parent $titleFont[0].manifest_path) 'src/title/Cantarell-Regular.ttf'))) {
            throw "sctk-adwaita $($titleFont[0].version) no longer embeds src/title/Cantarell-Regular.ttf: read what it embeds now and update its notice in scripts/notices.ps1."
        }
        [void]$text.Append("Font of the Linux title bar`n`n")
        [void]$text.Append("Cantarell, embedded by the crate sctk-adwaita to write the title of the window under GNOME.`n")
        [void]$text.Append("Copyright (c) 2009-2011, Understanding Limited (dave@understandinglimited.com),`n")
        [void]$text.Append("Copyright (c) 2010-2011, Jakub Steiner (jimmac@gmail.com).`n")
        [void]$text.Append("This Font Software is licensed under the SIL Open Font License, Version 1.1.`n")
        [void]$text.Append("Its full text is given below, under epaint_default_fonts; also at http://scripts.sil.org/OFL`n`n")
    }
    [void]$text.Append("Rust crates built into the Windows program, the Linux programs or the browser build`n")
    $crateTexts = @{}
    foreach ($p in $ordered) {
        if (-not $p.license) { throw "No license declared: $($p.name) $($p.version)" }
        [void]$text.Append("`n=== $($p.name) $($p.version) - $($p.license) ===`n")
        if ($p.repository) { [void]$text.Append("$($p.repository)`n") }
        $directory = Split-Path -Parent $p.manifest_path
        $files = Get-ChildItem -LiteralPath $directory -File -Recurse
        # License texts are not always at the crate root: fonts keep theirs next to the font.
        $fontFolders = @($files | Where-Object { $_.Extension -in @('.ttf', '.otf') } | ForEach-Object { $_.DirectoryName } | Sort-Object -Unique)
        # Source files are never license texts, whatever their name starts with.
        $licenses = $files | Where-Object {
            $_.Extension -notin @('.rs', '.c', '.h', '.py', '.js', '.toml', '.json') -and
            ($_.Name -match '^((UN)?LICEN[CS]E|COPYING|NOTICE|OFL|UFL)' -or ($_.Extension -eq '.txt' -and $_.DirectoryName -in $fontFolders))
        }
        $relative = @($licenses | ForEach-Object { $_.FullName.Substring($directory.Length + 1).Replace('\', '/') })
        [Array]::Sort($relative, [StringComparer]::Ordinal)
        if ($relative.Count -eq 0 -and $copyright.Contains($p.name)) {
            foreach ($line in $copyright[$p.name]) { [void]$text.Append("$line`n") }
        }
        $own = New-Object Text.StringBuilder
        foreach ($name in $relative) {
            $body = [IO.File]::ReadAllText((Join-Path $directory $name)).Replace("`r`n", "`n").TrimEnd()
            [void]$text.Append("`n--- $name ---`n$body`n")
            [void]$own.Append("$body`n")
        }
        $crateTexts[$p.id] = $own.ToString()
    }
    $script:notices = $text.ToString()
    if ($titleFont.Count -gt 0 -and -not $script:notices.Contains($markers['OFL-1.1'])) {
        throw 'The notice of Cantarell points to the text of the SIL Open Font License, which is no longer in the file: print it with that notice.'
    }
    # Each crate answers for itself, except the pinned text-less ones.
    $textlessFound = @($ordered | Where-Object { $crateTexts[$_.id].Length -eq 0 } | ForEach-Object { $_.name } | Sort-Object -Unique)
    foreach ($p in $ordered) {
        if ($crateTexts[$p.id].Length -eq 0 -and $textless -cnotcontains $p.name) {
            throw ('Crate ships no license text: ' + $p.name + ' ' + $p.version + ' - ' + $p.license +
                '. Read its license, find its copyright holders, then add ''' + $p.name + ''' to $copyright in scripts/notices.ps1.')
        }
    }
    foreach ($entry in $textless) {
        if ($textlessFound -cnotcontains $entry) {
            throw ('Stale entry in $copyright: ''' + $entry + ''' is not in the dependency tree or now ships a license text. Remove it from scripts/notices.ps1.')
        }
    }
    foreach ($p in $ordered) {
        $searched = if ($crateTexts[$p.id].Length -eq 0) { $script:notices } else { $crateTexts[$p.id] }
        if (-not (Test-License $p.license $searched)) {
            throw "License text missing or license to review: $($p.name) $($p.version) - $($p.license)"
        }
    }
    if ($Check) {
        if (-not (Test-Path -LiteralPath $target) -or [IO.File]::ReadAllText($target) -cne $script:notices) {
            throw 'packaging/THIRD-PARTY-NOTICES.txt is out of date: run scripts/notices.ps1 and commit the result.'
        }
        Write-Output "Third-party notices are current: $(@($ordered).Count) crates"
    } else {
        [void](New-Item -ItemType Directory -Force (Split-Path -Parent $target))
        [IO.File]::WriteAllText($target, $script:notices, $utf8)
        Write-Output "Third-party notices written: $(@($ordered).Count) crates"
    }
} finally { Pop-Location }
