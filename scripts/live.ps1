# Installs the release build on this PC, the way an update does: the taskbar that runs ends, gives its place to this one,
# and it starts again. With -Quick, the one that is made in seconds: to try a change. Its version is the one the next nightly would have, so that later ones still come by themselves.
param([switch]$Quick)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
# (As CI works it out: of a version that is out already, the next one.)
$version = [version][regex]::Match((Get-Content Cargo.toml -Raw), '(?m)^version = "([\d.]+)"').Groups[1].Value
if (git tag --list "v$version") { $version = [version]::new($version.Major, $version.Minor, $version.Build + 1) }
$env:LUMBAK_VERSION = "$version-nightly.$(git rev-list --count HEAD)"
$how = $Quick ? 'quick' : 'release'
if ($Quick) { cargo build --profile quick -p lumbak } else { & "$PSScriptRoot/ship.ps1" }; if ($LASTEXITCODE) { exit 1 }
# (A copy: whoever builds meanwhile needs the file.)
$setup = Join-Path $env:TEMP 'lumbak-live-setup.exe'
Copy-Item target/$how/lumbak.exe $setup -Force
# Defender looks at it before it takes the place of the taskbar that works: one it takes for something else it removes
# minutes later, and leaves the PC with none. Only asked: what it says is not changed nor gone around. It is off where another
# antivirus has its place, and then it fails with the same number as when it finds something: it is not asked, and that is said.
$scan = Join-Path $env:ProgramFiles 'Windows Defender\MpCmdRun.exe'
if ((Get-Service WinDefend -ErrorAction SilentlyContinue).Status -ne 'Running') { 'Defender is off: nobody has looked at this build' }
elseif (Test-Path $scan) {
    & $scan -Scan -ScanType 3 -File $setup -DisableRemediation | Out-Null
    if ($LASTEXITCODE -eq 2) { throw 'Defender takes this build for something else: not installed' }
}
$p = Start-Process $setup -ArgumentList '/S /UPDATE /R /ARGS --updated' -PassThru
if (-not $p.WaitForExit(60000)) { throw 'it is still installing after a minute' }
if ($p.ExitCode) { throw "it did not install ($($p.ExitCode))" }
$place = Join-Path $env:LOCALAPPDATA 'Programs\lumbak\lumbak.exe'
if ((Get-FileHash $place).Hash -ne (Get-FileHash $setup).Hash) { throw 'the installed file is not this build' }
foreach ($try in 1..25) { if (Get-Process lumbak -ErrorAction SilentlyContinue | Where-Object Path -eq $place) { break }; Start-Sleep -Milliseconds 200 }
if (-not (Get-Process lumbak -ErrorAction SilentlyContinue | Where-Object Path -eq $place)) { throw 'it did not start again' }
"installed: $env:LUMBAK_VERSION ($(git rev-parse --short HEAD))"
