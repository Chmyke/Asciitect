param([Parameter(Mandatory = $true)][string]$Directory)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
foreach ($name in @('global', 'local')) {
    $image = [Drawing.Bitmap]::FromFile((Join-Path $Directory ($name + '.gif')))
    try {
        if ($image.GetFrameCount([Drawing.Imaging.FrameDimension]::Time) -ne 3) {
            throw ('Unexpected frame count: ' + $name)
        }
        foreach ($frame in @(0, 1, 2, 0)) {
            [void]$image.SelectActiveFrame([Drawing.Imaging.FrameDimension]::Time, $frame)
            $expected = [IO.File]::ReadAllBytes((Join-Path $Directory ($name + '-' + $frame + '.rgba')))
            for ($y = 0; $y -lt $image.Height; $y++) {
                for ($x = 0; $x -lt $image.Width; $x++) {
                    $color = $image.GetPixel($x, $y)
                    $offset = ($y * $image.Width + $x) * 4
                    $alphaMismatch = $color.A -ne $expected[$offset + 3]
                    $rgbMismatch = $color.A -ne 0 -and (
                        $color.R -ne $expected[$offset] -or
                        $color.G -ne $expected[$offset + 1] -or
                        $color.B -ne $expected[$offset + 2])
                    if ($alphaMismatch -or $rgbMismatch) {
                        throw ('Pixel mismatch: ' + $name + ', frame ' + $frame + ', ' + $x + ',' + $y)
                    }
                }
            }
        }
    } finally { $image.Dispose() }
}
Write-Output 'Independent GIF decoding: PASS'
