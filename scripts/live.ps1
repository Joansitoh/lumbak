# Puts the release build in place as the taskbar of this PC: the copy that runs is asked to end (so it
# gives Windows' taskbar back), the file is swapped and it starts again. What it says goes to last.log in its data folder.
# Another taskbar program is not ours to stop: end it first. To go back: end this one the same way.
# This copy is not the installed one: it has a folder, a file name (the old lumbak closes and deletes by the name lumbak.exe) and
# data of its own. Out of its place, and with --data, it never updates itself, installs, or touches what the old lumbak has.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot)
$place = Join-Path $env:LOCALAPPDATA 'Programs\lumbak2'; $exe = Join-Path $place 'lumbak2.exe'; $data = Join-Path $env:LOCALAPPDATA 'lumbak2'
cargo build --release -p lumbak; if ($LASTEXITCODE) { exit 1 }
# (The task at log on, which an earlier build made: with no --data it would start this one on the installed one's settings.)
$with = "--take --data `"$data`""
$task = Get-ScheduledTask "lumbak2 ($env:USERNAME)" -ErrorAction SilentlyContinue
if ($task -and $task.Actions[0].Arguments -ne $with) { $task.Actions[0].Arguments = $with; $task | Set-ScheduledTask | Out-Null }
# (Asked through its window, as a click on Quit would, so that it puts things back. taskkill finds no window to ask.)
Add-Type 'using System; using System.Runtime.InteropServices; public class Bar {
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowEx(IntPtr p, IntPtr after, string cls, string title);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l); }'
Get-Process lumbak2 -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe -and $_.CommandLine -notmatch '--guard' } | ForEach-Object {
    $h = [IntPtr]::Zero
    while (($h = [Bar]::FindWindowEx([IntPtr]::Zero, $h, 'lumbak2-input', [NullString]::Value)) -ne [IntPtr]::Zero) {
        $id = 0; [void][Bar]::GetWindowThreadProcessId($h, [ref]$id)
        if ($id -eq $_.Id) { [void][Bar]::PostMessage($h, 0x10, [IntPtr]::Zero, [IntPtr]::Zero); break }   # WM_CLOSE
    }
    if (-not $_.WaitForExit(8000)) { throw 'the running copy did not end' }
}
# (Its guard runs from the same file, and ends a moment after it.)
foreach ($try in 1..50) { if (-not (Get-Process lumbak2 -ErrorAction SilentlyContinue | Where-Object Path -eq $exe)) { break }; Start-Sleep -Milliseconds 200 }
New-Item -ItemType Directory -Force $place, $data | Out-Null
Copy-Item target/release/lumbak.exe $exe -Force
# (Started with nothing of ours in its hands: whoever waits for this script's output would wait for the bar's.)
$p = Start-Process $exe -ArgumentList $with -PassThru
Start-Sleep 3; $p.Refresh()
if ($p.HasExited) { Get-Content (Join-Path $data 'last.log'); throw "it ended at once ($($p.ExitCode))" }
"lumbak2 is the taskbar (process $($p.Id))"
