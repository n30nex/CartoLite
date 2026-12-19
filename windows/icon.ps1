# Run with pwsh -STA before publishing. Render the site's own vector mark
# at each Windows display size so small icons never upscale a raster copy.
using namespace System.IO
using namespace System.Windows
using namespace System.Windows.Media
using namespace System.Windows.Media.Imaging

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName WindowsBase, PresentationCore

[xml]$favicon = Get-Content -LiteralPath (Join-Path $PSScriptRoot '..\web\public\favicon.svg') -Raw
$svg = $favicon.DocumentElement
if ($svg.viewBox -ne '0 0 32 32' -or $svg.path.Count -ne 2) {
    throw 'The favicon layout changed. Update the Windows icon renderer.'
}
$background = [SolidColorBrush]::new([ColorConverter]::ConvertFromString($svg.rect.fill))
$centre = [SolidColorBrush]::new([ColorConverter]::ConvertFromString($svg.circle.fill))
$outline = [SolidColorBrush]::new([ColorConverter]::ConvertFromString($svg.stroke))
$pen = [Pen]::new($outline, [double]$svg.'stroke-width')
$pen.StartLineCap = $pen.EndLineCap = [PenLineCap]::Round
$pen.LineJoin = [PenLineJoin]::Round
$paths = foreach ($path in $svg.path) {
    # Separate compact SVG coordinates such as "6.2.7" and "4.6-.9"
    # before handing the leaf and radio strokes to WPF's path parser.
    $tokens = [regex]::Matches($path.d, '[A-Za-z]|-?(?:\d+(?:\.\d*)?|\.\d+)')
    [Geometry]::Parse($tokens.Value -join ' ')
}

$sizes = 16, 20, 24, 32, 40, 48, 64, 96, 128, 256
$frames = @{}
foreach ($size in $sizes) {
    $visual = [DrawingVisual]::new()
    $drawing = $visual.RenderOpen()
    try {
        $drawing.PushTransform([ScaleTransform]::new($size / 32.0, $size / 32.0))
        $drawing.DrawRoundedRectangle($background, $null, [Rect]::new(0, 0, 32, 32), $svg.rect.rx, $svg.rect.rx)
        foreach ($geometry in $paths) {
            $drawing.DrawGeometry($null, $pen, $geometry)
        }
        $point = [Point]::new($svg.circle.cx, $svg.circle.cy)
        $drawing.DrawEllipse($centre, $null, $point, $svg.circle.r, $svg.circle.r)
        $drawing.Pop()
    } finally {
        $drawing.Close()
    }
    $bitmap = [RenderTargetBitmap]::new($size, $size, 96, 96, [PixelFormats]::Pbgra32)
    $bitmap.Render($visual)
    $encoder = [PngBitmapEncoder]::new()
    $encoder.Frames.Add([BitmapFrame]::Create($bitmap))
    $buffer = [MemoryStream]::new()
    try {
        $encoder.Save($buffer)
        $frames[$size] = $buffer.ToArray()
    } finally {
        $buffer.Dispose()
    }
}

# ICO has a six-byte header and a 16-byte directory entry per PNG.
$outputPath = Join-Path $PSScriptRoot 'CartoLite\CartoLite.ico'
$writer = [BinaryWriter]::new([File]::Create($outputPath))
try {
    $writer.Write([uint16]0)
    $writer.Write([uint16]1)
    $writer.Write([uint16]$sizes.Count)
    $offset = 6 + 16 * $sizes.Count
    foreach ($size in $sizes) {
        $dimension = [byte]($size % 256) # 0 denotes 256 pixels
        $writer.Write($dimension)
        $writer.Write($dimension)
        $writer.Write([uint16]0) # no palette, reserved byte
        $writer.Write([uint16]1) # planes
        $writer.Write([uint16]32) # bits per pixel
        $writer.Write([uint32]$frames[$size].Length)
        $writer.Write([uint32]$offset)
        $offset += $frames[$size].Length
    }
    foreach ($size in $sizes) {
        $writer.Write([byte[]]$frames[$size])
    }
} finally {
    $writer.Dispose()
}
