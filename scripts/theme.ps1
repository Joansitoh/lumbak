# Shows a theme of the quick settings without opening lumbak nor compiling: reads and checks the file, tries all there is with it
# (sliders, edit mode, subviews), and paints it off-screen. Says what is wrong with it, or writes a picture.
#   pwsh scripts/theme.ps1 crates/core/themes/aurora.toml -Out aurora.png
# Several files give one picture with all of them side by side. It takes the last tests that were built (cargo test --no-run -p lumbak).
param([Parameter(Mandatory)][string[]]$Files, [string]$Out = 'theme.png', [string]$Exe, [switch]$All)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
if (-not $Exe) { $Exe = Get-ChildItem "$root/target/debug/build/lumbak/*/out/lumbak-*.exe" | Sort-Object LastWriteTime | Select-Object -Last 1 -ExpandProperty FullName }
if (-not $Exe) { throw 'build the tests first: cargo test --no-run -p lumbak' }
$Out = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Out)
$shots = Join-Path ([IO.Path]::GetTempPath()) "lumbak-theme-$PID"
$cells = @()
try {
    foreach ($file in $Files) {
        $dir = Join-Path $shots $cells.Count; [void](New-Item -ItemType Directory $dir)
        $env:LUMBAK_THEME = (Resolve-Path $file).Path; $env:LUMBAK_SHOTS = $dir
        Push-Location "$root/app"; try { $said = & $Exe every_theme 2>&1 | Out-String } finally { Pop-Location }
        if ($LASTEXITCODE) { "$file is not right:"; ($said -split "`n" | Select-String 'panicked' -Context 0, 2 | Select-Object -First 1); exit 1 }
        # As it opens; with -All, also while it is edited and with a subview.
        foreach ($what in $(if ($All) { 'open', 'edited', 'sound', 'calc' } else { , 'open' })) { $cells += Join-Path $dir "theme-tried-Islands-$what.bmp" }
    }
    Add-Type -AssemblyName System.Drawing
    # (The panel is 540 px wide at 150 %, in the middle of the picture and at its foot.)
    $w = 600; $from = 370; $h = 1300
    $sheet = [Drawing.Bitmap]::new($w * $cells.Count, $h); $g = [Drawing.Graphics]::FromImage($sheet)
    for ($n = 0; $n -lt $cells.Count; $n++) {
        $one = [Drawing.Image]::FromFile($cells[$n])
        $g.DrawImage($one, [Drawing.Rectangle]::new($n * $w, 0, $w, $h), [Drawing.Rectangle]::new($from, 0, $w, $h), 'Pixel'); $one.Dispose()
    }
    $g.Dispose(); $sheet.Save($Out, [Drawing.Imaging.ImageFormat]::Png); $sheet.Dispose()
    "right: $Out"
} finally { Remove-Item $shots -Recurse -Force -ErrorAction SilentlyContinue; Remove-Item Env:LUMBAK_THEME, Env:LUMBAK_SHOTS -ErrorAction SilentlyContinue }
