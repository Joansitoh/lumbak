# Checks the budgets of docs/ARCHITECTURE.md and fails if one is passed.
#   pwsh scripts/budget.ps1
# Builds release, then runs it for 15 s beside whatever taskbar is there (it takes nothing over).
# Keep the pointer off the glass and the PC quiet meanwhile: builds, agents and music fake a regression.
# "Start" is until the program has told the compositor everything, not until Windows shows it (a refresh later).
# `-NotMain`: only on the monitors that are not the main one, for when that one is in use (a game).
param([switch]$NotMain)
$ErrorActionPreference = 'Stop'
$where = if ($NotMain) { '--trial', '--not-main' } else { @() }
Set-Location (Split-Path $PSScriptRoot)
$failed = $false
function Check($name, $value, $max, $unit) {
    $ok = $value -le $max
    if (-not $ok) { $script:failed = $true }
    '{0,-6} {1,-34} {2,8:N1} {3,-3} (budget {4})' -f $(if ($ok) { 'ok' } else { 'OVER' }), $name, $value, $unit, $max
}

cargo build --release --quiet; if ($LASTEXITCODE) { exit 1 }
cargo build --quiet; if ($LASTEXITCODE) { exit 1 }

Check 'Program file' ((Get-Item target/release/lumbak.exe).Length / 1MB) 6.25 'MB'
Check 'Crates in Cargo.lock' (Select-String -Path Cargo.lock -Pattern '^\[\[package\]\]').Count 40 ''

# A one-line change in the app, as in daily work: touch it and build again.
(Get-Item app/src/main.rs).LastWriteTime = Get-Date
$t = Measure-Command { cargo build --quiet }
Check 'Build after a change (dev)' $t.TotalSeconds 10 's'

# At rest: memory, processor by cycles (never by percentages), and no graphics driver of the card in us.
# (`--still`: whoever measures may be listening to music, and the waves that move with it are not rest.)
Add-Type 'using System; using System.Runtime.InteropServices; public class Cycles {
  [DllImport("kernel32.dll")] static extern bool QueryProcessCycleTime(IntPtr h, out ulong c);
  public static ulong Of(IntPtr h) { ulong c; QueryProcessCycleTime(h, out c); return c; } }'
$said = New-TemporaryFile
$p = Start-Process target/release/lumbak.exe -ArgumentList (@('--quit-after', '15', '--timing', '--still', '--data', (Join-Path $env:TEMP 'lumbak-budget')) + $where) -PassThru -RedirectStandardError $said
Start-Sleep 5   # the glass has arrived, and the load's pill
# Rest is when nothing happens, and on a PC in use something does (a window changes, a song ends): the
# quietest of five stretches of two seconds, each long enough to hold whatever the bar does by itself.
$rest = 1..5 | ForEach-Object { $before = [Cycles]::Of($p.Handle); Start-Sleep 2; ([Cycles]::Of($p.Handle) - $before) / 2 / 1e6 } | Measure-Object -Minimum
$p.Refresh()
Check 'Memory, private, all monitors' ($p.PrivateMemorySize64 / 1MB) 35 'MB'
Check 'Processor at rest (Mcycles/s)' $rest.Minimum 2 ''
# Ours start in our own file. The rest are Windows' pool: it makes and ends them as it sees fit (COM,
# sound and network notices), so they only have a ceiling that a leak would pass.
Add-Type 'using System; using System.Runtime.InteropServices; public class Th {
  [DllImport("kernel32.dll")] public static extern IntPtr OpenThread(uint a, bool i, uint id);
  [DllImport("ntdll.dll")] public static extern int NtQueryInformationThread(IntPtr h, int c, ref IntPtr v, int l, IntPtr r);
  [DllImport("kernel32.dll")] public static extern bool CloseHandle(IntPtr h); }'
$exe = $p.MainModule
$ours = @($p.Threads | Where-Object {
  $h = [Th]::OpenThread(0x0040, $false, $_.Id); $at = [IntPtr]::Zero
  [void][Th]::NtQueryInformationThread($h, 9, [ref]$at, [IntPtr]::Size, [IntPtr]::Zero); [void][Th]::CloseHandle($h)
  [int64]$at -ge [int64]$exe.BaseAddress -and [int64]$at -lt [int64]$exe.BaseAddress + $exe.ModuleMemorySize }).Count
Check 'Threads of ours at rest' $ours 6 ''
Check 'Threads at rest, Windows'' included' $p.Threads.Count 30 ''
$drivers = @($p.Modules | Where-Object ModuleName -match '^(ati|amd|nv|ig)[a-z0-9_]*(dx|um|umd|wgf|d3d|icd)' | ForEach-Object ModuleName)
Check "Graphics driver loaded $($drivers -join ' ')" $drivers.Count 0 ''
$p.WaitForExit()
# The start is the middle one of three more: the first run of a file just built pays for the antivirus reading it. And
# through cmd, whose `2>` is a plain file: what `Start-Process` gives for stderr makes each line of `--timing` wait a
# tick of the clock (15 ms a step, 120 in all), which the program without `--timing` does not spend.
$starts = 1..3 | ForEach-Object {
    cmd /c "target\release\lumbak.exe --quit-after 1 --timing --still $where --data ""$(Join-Path $env:TEMP 'lumbak-budget')"" 2> ""$said"""
    if ((Get-Content $said -Raw) -match 'start ([\d.]+) ms') { [double]$Matches[1] }
} | Sort-Object
if ($starts.Count -eq 3) { Check 'Start to bar told (ms)' $starts[1] 200 '' } else { $failed = $true; 'OVER   no start time reported' }
Remove-Item $said

if ($failed) { exit 1 }
