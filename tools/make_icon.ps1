$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$root = Split-Path $PSScriptRoot -Parent
$source = [Drawing.Image]::FromFile((Join-Path $PSScriptRoot 'app-icon.png'))
try {
    foreach ($entry in @(@('32x32.png',32), @('64x64.png',64), @('128x128.png',128), @('128x128@2x.png',256), @('icon.png',256))) {
        $bitmap = [Drawing.Bitmap]::new([int]$entry[1], [int]$entry[1])
        $graphics = [Drawing.Graphics]::FromImage($bitmap)
        try {
            $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
            $graphics.DrawImage($source, 0, 0, $bitmap.Width, $bitmap.Height)
            $bitmap.Save((Join-Path $root "desktop/icons/$($entry[0])"), [Drawing.Imaging.ImageFormat]::Png)
        } finally { $graphics.Dispose(); $bitmap.Dispose() }
    }
    $png = [IO.File]::ReadAllBytes((Join-Path $root 'desktop/icons/icon.png'))
    $stream = [IO.File]::Create((Join-Path $root 'desktop/icons/icon.ico'))
    $writer = [IO.BinaryWriter]::new($stream)
    try {
        $writer.Write([uint16]0); $writer.Write([uint16]1); $writer.Write([uint16]1)
        $writer.Write([byte]0); $writer.Write([byte]0); $writer.Write([byte]0); $writer.Write([byte]0)
        $writer.Write([uint16]1); $writer.Write([uint16]32)
        $writer.Write([uint32]$png.Length); $writer.Write([uint32]22); $writer.Write($png)
    } finally { $writer.Dispose() }
    Copy-Item (Join-Path $root 'desktop/icons/32x32.png') (Join-Path $root 'web/img/icon-32.png')
    Copy-Item (Join-Path $root 'desktop/icons/128x128.png') (Join-Path $root 'web/img/icon-128.png')
} finally { $source.Dispose() }
