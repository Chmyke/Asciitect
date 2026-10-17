# Renders the artwork of the showcase page with asciitect-cli, from the projects of
# packaging/site/art. One command; exit code 1 on any failure.
#   render-art.ps1 -Out <dir> [-Cli <path to asciitect-cli.exe>]
# Without -Cli, the release CLI is built first. A missing project is written by make-art.mjs;
# an existing one is never overwritten (they are retouched in the application).
# Every project must pass "asciitect-cli check", and walls-after must differ from walls-before
# only by the glyph # (check-walls.mjs).
param([Parameter(Mandatory = $true)][string]$Out, [string]$Cli)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '../..')).Path
$art = Join-Path $PSScriptRoot 'art'
$Out = [IO.Path]::GetFullPath([IO.Path]::Combine((Get-Location).Path, $Out))
# Name, command, output, scale. The scale sets the size the page shows at 1:1:
# title 1152 px, glyph sheet 8 squares of 64 px, walls 576 px each, gallery 512 px, layers 384 px.
$renders = @(
    @('title', 'render', 'title.png', 2),
    @('glyph-sheet', 'render', 'glyph-sheet.png', 8),
    @('walls-before', 'render', 'walls-before.png', 2),
    @('walls-after', 'render', 'walls-after.png', 2),
    @('campfire', 'export-gif', 'gallery-campfire.gif', 1),
    @('crypt', 'export-gif', 'gallery-crypt.gif', 1),
    @('rooftops', 'export-gif', 'gallery-rooftops.gif', 1),
    @('great-wave', 'export-gif', 'gallery-great-wave.gif', 1),
    @('red-fuji', 'export-gif', 'gallery-red-fuji.gif', 1),
    @('starry-night', 'export-gif', 'gallery-starry-night.gif', 1),
    @('wanderer', 'export-gif', 'gallery-wanderer.gif', 1),
    @('skull-on-fire', 'export-gif', 'gallery-skull-on-fire.gif', 1),
    @('layers', 'export-gif', 'layers.gif', 2)
)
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
    node (Join-Path $art 'check-walls.mjs') (Join-Path $art 'walls-before.asciitect') (Join-Path $art 'walls-after.asciitect') (Join-Path $Out 'walls-before.png') (Join-Path $Out 'walls-after.png')
    if ($LASTEXITCODE -ne 0) { throw 'The walls check failed.' }
} catch {
    [Console]::Error.WriteLine("render-art: $_")
    exit 1
}
