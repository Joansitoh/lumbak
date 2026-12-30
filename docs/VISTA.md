# The Windows Vista look

What `look = "windowsvista"` (`lumbak_core::settings::Look::WindowsVista`) is: one choice, no options of its own
([OPTIONS.md](OPTIONS.md)). It is Vista's shell with the Aero theme, as it came: black glass, small icons and a button with a
title for each window. Where Vista is as Windows 7 it is that look's parts in another skin ([WINDOWS7.md](WINDOWS7.md)); here is
only what is different.

Sizes are px at 100 %; colours are `#rrggbb`, with alpha apart (of 255). Where a number comes from:

| Mark | Meaning |
|---|---|
| **S** | Said by a source ([list](#7-sources)) |
| **M** | Measured px by px in a picture of real Vista at 100 %. "M~": in a scaled picture, ± 5 % |
| **G** | A guess: nothing found |
| **P** | Proposed here, because Vista has no such thing |

Nothing of Microsoft's is copied: the orb, the flag and the glass are drawn from circles, boxes and gradients, and the pictures
the numbers were read in are not in the repo.

## 1. The bar

| | Windows Vista | Mark |
|---|---|---|
| Height | 30, the whole width | M |
| Glass | nearly black, not tinted: 1 px `#545657` a221 and 1 px `#b6babc` a222 at the top; then `#909297` a212 to `#464a51` a192 in the upper half; a hard break at 15; `#060f17` a166 to `#040d14` a176 under it; a black line at the foot | M |
| Order | orb, Quick Launch, the windows, the arrow and the tray, the clock. No strip for the desktop | M |

**Ours**: the accent doesn't tint it, for Vista's glass came without a colour on the bar.

**The orb** is 42 across with its middle at 30, and stands 3 to 4 px out of the bar's top (M): a black ring, grey light in the
upper half, blue in the lower with a cyan light at the foot. Under the pointer it glows. It is over the foot of the Start menu too.

**Quick Launch**: icons of 16, one every 23, the first at 65 (M). They are the pinned apps with no window (P: Vista's stayed there with the app open); and before them, the two
it came with: "Show desktop", and "Switch between windows". That one was Flip 3D's; here it opens the Win+Tab view (P).

**The buttons** of the windows, in the order of the apps, those of one app together:

| | Windows Vista | Mark |
|---|---|---|
| Size | one every 160, the button 158 × 28 with corners of 3; the more there are, the narrower | M |
| Frame | 1 px of light around 1 px of black | M |
| Not in front | light glass, less and less until the break, and nothing under it | M |
| In front | all of it dark, `#44484e` to `#2e343c` and `#0b1320` to `#0a121d`, with a brighter line around | M |
| Under the pointer | a blue light at the foot (`#3aa6e8`); the one in front too | M |
| Pressed | darker | M~ |
| Icon and title | 16, at 9 from the black line; the title 3 after it, Segoe UI 9 pt (12 px), white, cut with "…" | M |
| Together | when there is no room, the windows of an app go in one button, with how many there are in bold, the app's name and a small ▼; those with more windows first | S [ANN], M |
| How narrow before that | 68 | G |

A click on one of those opens the list of its windows over it: dark glass, from the button's left, blue under the pointer (M).
What still doesn't fit is in rows, as in the other flat looks.

**The tray**: icons of 16 one every 18, the arrow a "‹" with a round light under the pointer, and the clock in one line, only the time,
ending 16 from the screen's edge (M). Ours are one every 20: the system's signs of today are wider. The date is in the clock's tooltip, as there.

At 125 and 150 % all of it grows; at the top edge it hangs from there, with the orb out of its foot.

## 2. What comes out of the bar

As Windows 7's, whose glass has the windows' colour, with a grey band (`#f0f0f0`) at the foot (M), 4 from the bar. They fade.

| Panel | |
|---|---|
| Clock | 285 × 229: the day at the top, the month at the left, a clock with hands of 100 at the right with the time under it (M; the real one is 270 high with a notice of 48) |
| Volume, network, battery, notifications | Windows 7's: no good picture of Vista's was found (G). There was no list of notifications (P) |
| Hidden icons | Vista opened the tray itself. Here they are in a panel, as in every other look (P) |

## 3. Names, previews and menus

- **Tooltip**: white to `#e4e5f0`, line `#767676` (M). On a button it says the whole title.
- **Preview**: a glass box with only the live picture, 3 to 4 over the bar, and the title in a tooltip over it (M). One window at a time; a
  button with several has none, only its name (M). The cross and the player's buttons are ours (P): the cross is on the picture's corner.
- **Menus**: a plain sheet, `#f5f5f5` with a line `#bebcc0`, rows of 22 (M).

## 4. The Start menu

405 × 542 (M). The white pane is 250 wide, 9 in; the search is in the glass under it, and what is found takes the pane, which stays as
wide as it was. "All Programs" opens in the same column. At the right, over black glass, the links, one every 35. The user's picture, 48
in a frame of 56, is 24 out of the top (over a link Vista put that link's sign there; as in Windows 7's look, it is not done). At the foot, the button that puts the PC to sleep
(amber), the one that locks it, and the arrow with the rest, "Shut down" last: 50, 50 and 20 wide (M, S).

## 5. Alt+Tab

With `alt_tab = "pictures"`, a band of glass with corners of 5: the title at the top middle, dark in a white glow, and the pictures under
it, each 128 × 90 at most and standing on the same foot, one every 143; the chosen one is in a lit cyan box. No icons, no crosses (M).
The other ways of `alt_tab` are the same as in every look, and `windows` is Windows' own. The options of Alt+Tab work on the band too.

## 6. With no transparency, and what is left out

With Windows' transparency off, or the effects reduced, all the glass is solid: the same gradients over a dark ground, as Windows 7's look does.

Left out:

- **Flip 3D** (Win+Tab). It is not cheap here: the deck of the Win+Tab view would need another perspective, with its clicks found in it, and the
  keys followed while Win is held, which today only opens and closes the view. About 500 lines and some 12 KB. Win+Tab opens lumbak's
  own view, as in every look.
- **The sign of the link** under the pointer in the picture's place, in the Start menu.
- **The Sidebar** and its gadgets; the streaks of the glass; a dark variant; a colour for the glass.

## 7. Sources

- [WT] The bar with its transparency kept, and the Start menu: https://en.wikipedia.org/wiki/Windows_Vista, https://en.wikipedia.org/wiki/Taskbar and https://en.wikipedia.org/wiki/Start_menu
- [TT] Screenshots of the release: https://toastytech.com/guis/winvista.html (and winvista2, winvista3)
- [UX] Windows Vista User Experience Guidelines: https://www.ics.uci.edu/~kobsa/courses/ICS104/course-notes/UXGuide.pdf
- [WALK] Microsoft's walkthrough of the shell, with Alt+Tab: https://archive.org/download/windows-vista-docs-for-it-pros/Windows_Vista_UX_Walkthrough.pdf
- [ANN] How windows are grouped: https://oreilly.com/library/view/windows-vista-annoyances/9780596527624/ch03s09.html
- The clock's panel: https://istartedsomething.com/20070319/little-things-add-up/
- The previews: https://itprotoday.com/macos/windows-vista-feature-focus-live-taskbar-thumbnails and https://techjourney.net/change-increase-decrease-size-of-taskbar-window-preview-with-vista-thumbnail-sizer/
- Buttons, Quick Launch and the tray: https://helpwithwindows.com/WindowsVista/Customize_Windows_Vista_Taskbar.html, http://freewindowsvistatutorials.com/meetWindowsVista/taskbarAndSystemTray/configureTaskbarPropertiesAndSettings.php and https://bit-tech.net/reviews/Windows_Vista_review/2/
- The volume: https://learn.microsoft.com/en-us/archive/blogs/larryosterman/volume-control-in-vista

## 8. Where the work is

Built, and chosen in Settings > Style. Never seen on a screen: only in the pictures of its tests.

The buttons with titles and Quick Launch are `app/src/bar/looks/titles.rs`, and what decides how wide they are and which go together
`crates/core/src/apps/titles.rs`; its skin is `Skin::VISTA`; the rest are parameters of what Windows 7's look has (`start7::VISTA`, `calendar::VISTA`,
`skin::VISTA_FRAME`), and `How::band` of Alt+Tab (`crates/core/src/switcher/switch.rs`).

To see it: `--trial --data <folder> --fake-flat` with `look = "windowsvista"` in the folder's settings, and with it `--fake-flyouts`,
`--fake-start` and the others, as Windows 7's; the pictures, with `LUMBAK_SHOTS=<folder>` and
`cargo test -p lumbak -- titles start7 frame7 a_band_of_pictures`.
