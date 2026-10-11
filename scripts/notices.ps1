# Builds packaging/THIRD-PARTY-NOTICES.txt from what the Windows program embeds.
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
# Whether the notices hold the texts a license expression asks for: every term of an AND,
# one term of an OR. AND binds tighter than OR, "X WITH exception" counts as X, and a
# reciprocal or unknown license is never the one relied on.
function Test-Term {
    $token = $script:tokens[$script:at]
    $script:at++
    if ($token -eq '(') {
        $ok = Test-Or
        $script:at++
    } else {
        $ok = $token -notmatch 'GPL' -and $markers.Contains($token) -and
            $script:notices.IndexOf($markers[$token], [StringComparison]::OrdinalIgnoreCase) -ge 0
    }
    if ($script:at -lt $script:tokens.Count -and $script:tokens[$script:at] -eq 'WITH') { $script:at += 2 }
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
Push-Location $root
try {
    $metadata = cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-msvc | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot inspect dependency licenses' }
    $packages = @{}
    $nodes = @{}
    foreach ($package in $metadata.packages) { $packages[$package.id] = $package }
    foreach ($node in $metadata.resolve.nodes) { $nodes[$node.id] = $node }
    $entry = $metadata.packages | Where-Object { $_.name -eq 'asciitect_app' }
    $queue = New-Object 'System.Collections.Generic.Queue[string]'
    $queue.Enqueue($entry.id)
    $visited = New-Object 'System.Collections.Generic.HashSet[string]'
    while ($queue.Count -gt 0) {
        $id = $queue.Dequeue()
        if (-not $visited.Add($id)) { continue }
        foreach ($dep in $nodes[$id].deps) {
            if (@($dep.dep_kinds | Where-Object { $_.kind -ne 'dev' }).Count -gt 0) { $queue.Enqueue($dep.pkg) }
        }
    }
    $text = New-Object Text.StringBuilder
    [void]$text.Append("Asciitect - third-party notices`n`n")
    [void]$text.Append("Bundled resources`n`n")
    [void]$text.Append("- Built-in 8x8 font: font8x8 by Daniel Hepper, after the IBM VGA fonts and the work of`n")
    [void]$text.Append("  Marcel Sondaar. Public domain. https://github.com/dhepper/font8x8`n")
    [void]$text.Append("- Default palette: Resurrect 64 by Kerrie Lake. Free to use.`n")
    [void]$text.Append("  https://lospec.com/palette-list/resurrect-64`n`n")
    [void]$text.Append("Rust crates built into the Windows program`n")
    $ordered = $visited | ForEach-Object { $packages[$_] } | Where-Object { $_.source } | Sort-Object -Property @{ Expression = { $_.name + ' ' + $_.version } }
    foreach ($p in $ordered) {
        if (-not $p.license) { throw "No license declared: $($p.name) $($p.version)" }
        [void]$text.Append("`n=== $($p.name) $($p.version) - $($p.license) ===`n")
        if ($p.repository) { [void]$text.Append("$($p.repository)`n") }
        $directory = Split-Path -Parent $p.manifest_path
        $files = Get-ChildItem -LiteralPath $directory -File -Recurse
        # License texts are not always at the crate root: fonts keep theirs next to the font.
        $fontFolders = @($files | Where-Object { $_.Extension -in @('.ttf', '.otf') } | ForEach-Object { $_.DirectoryName } | Sort-Object -Unique)
        $licenses = $files | Where-Object {
            $_.Name -match '^((UN)?LICEN[CS]E|COPYING|NOTICE|OFL|UFL)' -or ($_.Extension -eq '.txt' -and $_.DirectoryName -in $fontFolders)
        }
        $relative = @($licenses | ForEach-Object { $_.FullName.Substring($directory.Length + 1).Replace('\', '/') })
        [Array]::Sort($relative, [StringComparer]::Ordinal)
        foreach ($name in $relative) {
            $body = [IO.File]::ReadAllText((Join-Path $directory $name)).Replace("`r`n", "`n").TrimEnd()
            [void]$text.Append("`n--- $name ---`n$body`n")
        }
    }
    $script:notices = $text.ToString()
    foreach ($p in $ordered) {
        # Legacy manifests write "MIT/Apache-2.0" for a choice.
        $script:tokens = @([regex]::Matches($p.license.Replace('/', ' OR '), '\(|\)|[^\s()]+') | ForEach-Object { $_.Value })
        $script:at = 0
        if (-not (Test-Or)) { throw "License text missing or license to review: $($p.name) $($p.version) - $($p.license)" }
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
