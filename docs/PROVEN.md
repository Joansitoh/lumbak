# Proven, and open

What was measured or seen on screen before the rest was built on it, and what is still open.

## Proven so far

On the owner's PC (Windows 11 build 26300, three monitors, 240 Hz), release build, `scripts/budget.ps1`:

- The pair of whole-monitor windows on each of three monitors, with a glass on each: 0.2 MB program, 1.7 MB private
  memory, 5 threads, no cycles at rest, no graphics driver loaded, 40 ms from process start to everything told to the
  compositor. The owner's own taskbar (v1) did not hide: `NonRudeHWND` works.
- A glass tied to five numbers, moved by Windows' springs, grows from pill to panel and back with no code of ours
  running meanwhile. The backdrop blur is `CreateBackdropBrush` behind a Direct2D blur and saturation effect.
- The corners are a `CompositionGeometricClip` over a rounded rectangle geometry. `RectangleClip`'s corner radii
  cannot be animated by an expression ("property not found or cannot be animated").
- An interrupted spring starts the next from the modelled position and velocity (`lumbak_core::spring`). The model is
  the compositor's: filmed at 240 Hz, a growing and a shrinking pill follow it all along, two refreshes late (so its
  `Period` is 1/ω). Still on others' word: that its velocity is per second.

- A bar on each of the three monitors, with the icons of the open apps and a clock, painted by Direct2D on WARP:
  0.4 MB program, 13.9 MB private memory, 10 threads, 0.2 Mcycles/s at rest, no graphics driver loaded, 127 ms from
  process start. WARP is told to make no worker threads (it makes one per core otherwise: 15 threads).
- Icons are read from the files they live in, on a worker thread that ends when done: about 8 ms each, and memory
  stays flat when they are read again.
- Taking the taskbar's place and giving it back (`lumbak --take`), tried with v1 stopped: Windows' taskbar hides, the
  work area ends 60 px above the bottom edge, and the state file is on disk first. Leaving by itself puts everything
  back. Killed by force, the guard process puts everything back within 3 s. Not tried yet: Explorer restarting, the
  session ending, a real display change (a made-up one rebuilds the three bars and memory stays flat), a panic.
- As the taskbar, with everything wired (tried with v1 stopped): the tray's window takes the programs' icons (nine came
  within 7 s) and Explorer has them back afterwards; Win+1, typed by a script, starts the first pin and Windows does
  nothing of its own with it; a click on the clock opens Windows' notification centre and a second one closes it; a
  right click on a tray icon opens its program's menu and a click on the bar puts it away. 17 threads (4 ours),
  17.3 MB private memory. Not tried: a left or double click on a tray icon, hovering one, Quick Settings.
- Live window pictures inside a glass, following its springs (`compose::Thumb`), on the bar over an app's icon. They
  need two things Windows does not document; without them there is no picture and nothing else changes.
- The pill, seen on screen: the wheel moves the volume and the pill shows it for a moment; a notification sent by a
  script shows with its sender's icon for six seconds and what was playing comes back; a click grows the pill into
  its panel and another puts it back.

## Open

- **Windows 10.** Everything above exists on late Windows 10 except, probably, a live blur behind the window; there the
  glass would be the wallpaper or solid. Not tried by anyone here: needs one run of the spike on a Windows 10 machine.
- **The liquid look**: not tried on other refresh rates than 240 Hz, at 4K, in HDR, on integrated graphics or on Windows
  10. It uses undocumented parts of Windows (the pictures, as `Thumb`). `budget.ps1` measures the default look only.
- **What is on screen for widgets** depends on what the owner keeps.
