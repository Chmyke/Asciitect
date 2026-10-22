# Tries the folder built by build-web.ps1 in a headless Edge, driven through its debugging port.
# Needs Node 22 or later (built-in WebSocket) and Microsoft Edge. Nothing is installed or downloaded.
$ErrorActionPreference = 'Stop'
$site = Join-Path $PSScriptRoot 'out/web'
# The program inside has a fingerprinted name: the bench itself finds it (web-bench/web-folder.mjs) and refuses a folder without one.
if (-not (Test-Path -LiteralPath (Join-Path $site 'index.html'))) { throw 'No web folder: run packaging/build-web.ps1 first.' }
if (-not (Get-Command node -ErrorAction SilentlyContinue)) { throw 'Node.js 22 or later is required for the browser bench: install it from https://nodejs.org' }
$major = [int]([regex]::Match((node --version | Out-String), '\d+').Value)
if ($major -lt 22) { throw "Node.js $major is installed, the browser bench needs 22 or later." }
# The bench compares what the page downloads with what asciitect-cli writes on the desktop: it uses the
# program cargo built for the tests of this folder (verify.ps1 runs them just before).
$cli = Join-Path $PSScriptRoot '../target/debug/asciitect-cli.exe'
if (-not (Test-Path -LiteralPath $cli)) { throw 'No asciitect-cli.exe: run cargo build -p asciitect_cli (verify.ps1 builds it with the tests).' }
# Anything after the script's name goes to the bench: `--only <part of a scenario name>` runs one scenario.
node (Join-Path $PSScriptRoot 'web-bench/bench.mjs') $site $cli @args
if ($LASTEXITCODE -ne 0) { throw 'The browser bench failed.' }
Write-Output 'Browser bench: passed'
