# Tries the folder built by build-web.ps1 in a headless Edge, driven through its debugging port.
# Needs Node 22 or later (built-in WebSocket) and Microsoft Edge. Nothing is installed or downloaded.
$ErrorActionPreference = 'Stop'
$site = Join-Path $PSScriptRoot 'out/web'
if (-not (Test-Path -LiteralPath (Join-Path $site 'asciitect_bg.wasm'))) { throw 'No web folder: run packaging/build-web.ps1 first.' }
if (-not (Get-Command node -ErrorAction SilentlyContinue)) { throw 'Node.js 22 or later is required for the browser bench: install it from https://nodejs.org' }
$major = [int]([regex]::Match((node --version | Out-String), '\d+').Value)
if ($major -lt 22) { throw "Node.js $major is installed, the browser bench needs 22 or later." }
node (Join-Path $PSScriptRoot 'web-bench/bench.mjs') $site
if ($LASTEXITCODE -ne 0) { throw 'The browser bench failed.' }
Write-Output 'Browser bench: passed'
