# Dot-sourced: points cargo-zigbuild at the Zig compiler. The variable wins if it is set,
# otherwise Zig comes from the pip package (python -m pip install --user ziglang).
if (-not $env:CARGO_ZIGBUILD_ZIG_PATH) {
    $zig = $null
    try {
        $zig = python -c "import ziglang, os; print(os.path.join(os.path.dirname(ziglang.__file__), 'zig.exe'))"
    } catch {
        $zig = $null
    }
    if ($LASTEXITCODE -ne 0 -or -not $zig -or -not (Test-Path -LiteralPath $zig)) {
        throw 'Zig not found: python -m pip install --user ziglang'
    }
    $env:CARGO_ZIGBUILD_ZIG_PATH = $zig
}
