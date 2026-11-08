# Renders the artwork of the showcase page with asciitect-cli, from the projects of
# packaging/site/art. One command; exit code 1 on any failure.
#   render-art.ps1 -Out <dir> [-Cli <path to asciitect-cli.exe>]
# Without -Cli, the release CLI is built first. A missing project is written by make-art.mjs;
# an existing one is never overwritten (they are retouched in the application).
# Every project must pass "asciitect-cli check", and the pieces drawn with characters must
# keep to them (check-glyph-art.mjs). walls-before and walls-after are not rendered: the glyph
# film opens the first and must end on the second (crates/asciitect_app/tests/ui/film/glyph.rs).
param([Parameter(Mandatory = $true)][string]$Out, [string]$Cli)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$art = Join-Path $PSScriptRoot 'art'
$Out = [IO.Path]::GetFullPath([IO.Path]::Combine((Get-Location).Path, $Out))
# Name, command, output, scale. The scale sets the size the page shows at 1:1:
# title 1152 px, gallery 512 px, layers 384 px.
$renders = @(
    @('title', 'render', 'title.png', 2),
    @('aquarium', 'export-gif', 'gallery-aquarium.gif', 1),
    @('lighthouse', 'export-gif', 'gallery-lighthouse.gif', 1),
    @('planet', 'export-gif', 'gallery-planet.gif', 1),
    @('great-wave', 'export-gif', 'gallery-great-wave.gif', 1),
    @('starry-night', 'export-gif', 'gallery-starry-night.gif', 1),
    @('wanderer', 'export-gif', 'gallery-wanderer.gif', 1),
    @('skull-on-fire', 'export-gif', 'gallery-skull-on-fire.gif', 1),
    @('layers', 'export-gif', 'layers.gif', 1)
)
# The pieces drawn with characters only: one plain background, no block glyphs
# (check-glyph-art.mjs). The campfire the films open keeps the colored cells of the mockup.
$glyphArt = @('aquarium', 'lighthouse', 'planet')
# The koi pond keeps colored cells, each with a glyph of another shade (check-glyph-art.mjs
# --on-color). It is not rendered here either: the timelapse film paints it.
$glyphOnColor = @('koi-timelapse')
# The slime has backgrounds (backdrop, ground, jelly) that every glyph stands out from
# (check-glyph-art.mjs --backdrop).
$glyphOnBackdrop = @('layers')
try {
    if (-not $Cli) {
        Push-Location $root
        try {
            . (Join-Path $root 'scripts/toolchain.ps1')
            cargo build --release --locked -p asciitect_cli
            if ($LASTEXITCODE -ne 0) { throw 'Building asciitect-cli failed.' }
        } finally { Pop-Location }
        $Cli = Join-Path $root 'target/release/asciitect-cli.exe'
    }
    if (-not (Test-Path -LiteralPath $Cli)) { throw "No asciitect-cli at $Cli." }
    node (Join-Path $art 'make-art.mjs')
    if ($LASTEXITCODE -ne 0) { throw 'make-art.mjs failed.' }
    [void](New-Item -ItemType Directory -Force $Out)
    foreach ($r in $renders) {
        $project = Join-Path $art ($r[0] + '.asciitect')
        & $Cli check $project
        if ($LASTEXITCODE -ne 0) { throw "asciitect-cli check refused $($r[0]).asciitect." }
        & $Cli $r[1] $project (Join-Path $Out $r[2]) --scale $r[3]
        if ($LASTEXITCODE -ne 0) { throw "asciitect-cli $($r[1]) failed on $($r[0]).asciitect." }
    }
    # The pieces of the gallery page (art/gallery, drawn by art/etudes/<slug>.mjs), each at 1:1.
    foreach ($project in Get-ChildItem -LiteralPath (Join-Path $art 'gallery') -Filter '*.asciitect') {
        & $Cli check $project.FullName
        if ($LASTEXITCODE -ne 0) { throw "asciitect-cli check refused gallery/$($project.Name)." }
        & $Cli export-gif $project.FullName (Join-Path $Out "gallery-$($project.BaseName).gif") --scale 1
        if ($LASTEXITCODE -ne 0) { throw "asciitect-cli export-gif failed on gallery/$($project.Name)." }
    }
    node (Join-Path $art 'check-glyph-art.mjs') @($glyphArt | ForEach-Object { Join-Path $art "$_.asciitect" })
    if ($LASTEXITCODE -ne 0) { throw 'A piece meant to be drawn with characters uses cell backgrounds or block glyphs.' }
    node (Join-Path $art 'check-glyph-art.mjs') --on-color @($glyphOnColor | ForEach-Object { Join-Path $art "$_.asciitect" })
    if ($LASTEXITCODE -ne 0) { throw 'A piece drawn on colored cells has a bare cell, a hidden glyph or a block glyph.' }
    node (Join-Path $art 'check-glyph-art.mjs') --backdrop @($glyphOnBackdrop | ForEach-Object { Join-Path $art "$_.asciitect" })
    if ($LASTEXITCODE -ne 0) { throw 'A piece drawn on backgrounds has a glyph lost in its background, a bare cell or a block glyph.' }
} catch {
    [Console]::Error.WriteLine("render-art: $_")
    exit 1
}
