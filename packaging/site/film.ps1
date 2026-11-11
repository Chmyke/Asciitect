# Films the editor for the showcase page. One command, twelve files in -Out:
#   editor.gif, editor-poster.png (drawing a stroke),
#   frames.gif, frames-poster.png (the koi pond: frames, onion skin, layers, a tool, playback),
#   timelapse.gif, timelapse-poster.png (a koi pond painted from an empty canvas),
#   glyph.gif, glyph-poster.png (the glyph # redrawn as bricks, the walls following),
#   replace.gif, replace-poster.png (the Replace glyph filter turns the rain into snow),
#   layers-film.gif, layers-film-poster.png (layers hidden while the koi swim).
# The real interface is drawn off screen by the GPU renderer: it needs a graphics adapter (any
# Windows machine with a display driver has one), no window opens and no input is taken.
# The clips come from the ignored tests of crates/asciitect_app/tests/ui/film.rs.
param([Parameter(Mandatory = $true)][string]$Out)
$ErrorActionPreference = 'Stop'
# Resolved before Push-Location: a relative -Out is relative to where the command was typed.
$Out = [IO.Path]::GetFullPath([IO.Path]::Combine((Get-Location).Path, $Out))
Push-Location (Join-Path $PSScriptRoot '../..')
$savedTargetDir = $env:CARGO_TARGET_DIR
$work = Join-Path ([IO.Path]::GetTempPath()) ('asciitect-film-' + [Guid]::NewGuid().ToString('N'))
try {
    . (Join-Path (Get-Location) 'scripts/toolchain.ps1')
    [void](New-Item -ItemType Directory -Force $work)
    $env:ASCIITECT_FILM_OUT = $work
    # Own target folder: the film's release build must not relink target/release/asciitect.exe,
    # whose hash verify.ps1 -Installer approved for the installer.
    $env:CARGO_TARGET_DIR = Join-Path (Get-Location) 'target/film'
    cargo test --release --locked -p asciitect_app --test ui film:: -- --ignored --test-threads=1
    if ($LASTEXITCODE -ne 0) { throw 'The film tests failed.' }
    python (Join-Path $PSScriptRoot 'make_gif.py') $work $Out
    if ($LASTEXITCODE -ne 0) { throw 'make_gif.py failed.' }
    foreach ($clip in 'editor', 'frames', 'timelapse', 'glyph', 'replace', 'layers-film') {
        foreach ($name in "$clip.gif", "$clip-poster.png") {
            if (-not (Test-Path (Join-Path $Out $name))) { throw "Missing $name in $Out." }
        }
    }
} catch {
    # Write-Error would throw under Stop before the exit code is set.
    [Console]::Error.WriteLine("film: $_")
    exit 1
} finally {
    Remove-Item Env:ASCIITECT_FILM_OUT -ErrorAction SilentlyContinue
    if ($null -eq $savedTargetDir) { Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue } else { $env:CARGO_TARGET_DIR = $savedTargetDir }
    Pop-Location
    Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue
}
