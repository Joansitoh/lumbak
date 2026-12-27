# Draws lumbak's mark (assets/brand/app/static.svg: the bar with its two eyes and the line under it)
# at every size Windows asks for, writes app/lumbak.ico and compiles app/lumbak.res with Windows' rc.exe.
# Run it after the mark changes; a build needs neither this nor a resource compiler.
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path (Split-Path $PSScriptRoot) 'app')
Add-Type -AssemblyName System.Drawing

function Round($g, $brush, [double]$x, [double]$y, [double]$w, [double]$h, [double]$r) {
    $p = New-Object System.Drawing.Drawing2D.GraphicsPath; $d = 2 * $r
    $p.AddArc($x, $y, $d, $d, 180, 90); $p.AddArc($x + $w - $d, $y, $d, $d, 270, 90)
    $p.AddArc($x + $w - $d, $y + $h - $d, $d, $d, 0, 90); $p.AddArc($x, $y + $h - $d, $d, $d, 90, 90); $p.CloseFigure()
    $g.FillPath($brush, $p)
}

$sizes = 16, 20, 24, 32, 40, 48, 64, 128, 256
$pngs = foreach ($size in $sizes) {
    $bmp = New-Object System.Drawing.Bitmap $size, $size, ([System.Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'; $g.PixelOffsetMode = 'HighQuality'; $g.ScaleTransform($size / 32, $size / 32)
    $dark = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 58, 60, 70)); $white = [System.Drawing.Brushes]::White
    $rim = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 92, 95, 110))
    # (In the units of the drawing, 32 across. The rim, a pixel or a little more, shows the tile on a dark bar.
    # The same as `mark` in app/src/bar/start.rs draws for the Start tile.)
    $e = [math]::Max(1, [math]::Round($size / 48)) * 32 / $size
    Round $g $rim 0 0 32 32 7.2
    Round $g $dark $e $e (32 - 2 * $e) (32 - 2 * $e) (7.2 - $e)
    Round $g $white 3 9.01 26 10.83 2.93
    Round $g $dark 16.54 12.15 2.17 4.55 1.08
    Round $g $dark 21.96 12.15 2.17 4.55 1.08
    Round $g $white 16 21.36 8.67 1.63 0.81
    $g.Dispose()
    $ms = New-Object System.IO.MemoryStream; $bmp.Save($ms, [System.Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
    , $ms.ToArray()
}
# An .ico: its head, a line for each picture, and the pictures (as PNG, which Windows reads at any size).
$out = New-Object System.IO.MemoryStream; $w = New-Object System.IO.BinaryWriter $out
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$at = 6 + 16 * $sizes.Count
for ($i = 0; $i -lt $sizes.Count; $i++) {
    $side = [byte]($sizes[$i] % 256)   # 0 says 256
    $w.Write($side); $w.Write($side); $w.Write([byte]0); $w.Write([byte]0); $w.Write([uint16]1); $w.Write([uint16]32)
    $w.Write([uint32]$pngs[$i].Length); $w.Write([uint32]$at); $at += $pngs[$i].Length
}
foreach ($png in $pngs) { $w.Write($png) }
[System.IO.File]::WriteAllBytes((Join-Path (Get-Location) 'lumbak.ico'), $out.ToArray())

$rc = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\rc.exe" | Sort-Object FullName | Select-Object -Last 1
if (-not $rc) { throw "no rc.exe: Windows' SDK is not here" }
& $rc.FullName /nologo /fo lumbak.res lumbak.rc; if ($LASTEXITCODE) { exit 1 }
"lumbak.ico ($((Get-Item lumbak.ico).Length) bytes) and lumbak.res written"
