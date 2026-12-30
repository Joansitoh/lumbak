# The macOS look

What `look = "macos"` (`lumbak_core::settings::Look::Macos`) is: the bar in two, as a Mac has it. At the bottom a **Dock** with
the apps and Start, and at the top a **menu bar** with all the rest. The shapes and the places are those of today's macOS (27,
"Golden Gate"; what 26, "Tahoe", had already is said so). The glass, the panels and what they hold are ours: it is not a flat look
([`Look::flat`](ARCHITECTURE.md)), and nearly all the options of Islands and Base are read ([OPTIONS.md](OPTIONS.md)).

Sizes are px at 100 %, which are a Mac's points. Where a number comes from:

| Mark | Meaning |
|---|---|
| **S** | Said by a source ([list](#7-sources)) |
| **M** | Measured in a picture of the real one at two px per point |
| **M~** | In a scaled picture, ± 5 % |
| **G** | A guess: nothing found to measure |
| **P** | Proposed here, because macOS has no such thing |

Nothing of Apple's is copied: no logo, no symbol, no typeface, no icon and no wallpaper. All is drawn from boxes or with the typefaces
lumbak has already, and the pictures the numbers were read in are not in the repo.

## 1. The Dock

| | macOS | Mark | Here |
|---|---|---|---|
| Place | in the middle of its edge: bottom, left or right | S [DOCK] | the same three; an option of the top is the bottom here, for the menu bar is there |
| Off the edge | 5.5 | M | 10, as the pills are |
| Height, for icons of 37 / 43 | 65.5 / 69 | M | 76 for icons of 48 (P: the order was for icons of 48 to 52) |
| From one icon to the next | the icon and 13.5 / 12 | M | 62, the icon and 14 |
| Over the icon, and under it | 14 and 13.5 | M | 14 and 14 |
| From the end to the first icon | 14.3 | M | 14 |
| Corner | about 22: the icon's own and the air around it | M | 24 |
| Glass | what is behind nearly as it is, a line of light around | M | ours, clearer than under words: `#2c303c` a88 |
| An open app | one dot, 4 across, its middle 5.5 from the foot, however many windows | M | the same. Brighter under the app in front (P) |
| Badge | red, 18 high, out of the icon's corner by 5 | M | ours, that is the same but for 1 or 2 px |

Start is an icon there, the first: a light plate with the mark chosen in the settings (macOS has its "Apps" there: S [APPS]).

With more apps than fit they come closer (down to 52 each), and then they scroll or go on closer, as the option says.

## 2. The menu bar

| | macOS | Mark | Here |
|---|---|---|---|
| Height | 30 since macOS 26; 24 before | S [MENU], M | 30 |
| Glass | none since 26: only what is written is seen | M | a sheet of ours without a line, for what is behind may be a white window |
| At the left | the system's mark at 20 to 33, the name of the app in front, bold, from 53, and its menus every 20 | M | our mark at 20, and the name at 51. **No menus**: Windows has no bar for those of all programs, and one that did nothing would be a lie |
| At the right | the extras one after another with some 20 between, the system's signs, the control centre's, the day and time, ending 20 from the side | M | the widgets, the tray with its arrow, the signs, the day and time. The clock always begins with the day of the week; its date is an option |
| What is open | a capsule behind it | M | the same, and under the pointer too |

With no window in front it says "Desktop". The mark opens the main panel (P: Apple's opens a menu of the system).

**The main pill** has a place there while it has something to say (a song, a timer, a question): the first of those at the right. With
only the greeting to say it has none: a menu bar says nothing for the sake of it. Its panel opens from it or from the mark.

The parts at the right can be dragged into another order. The mark and what the pill says stay where they are, and the order that is
written down keeps their places for the other looks (`mac::dropped`).

## 3. The panels

They hang from the menu bar, each under what it is of, but for two that are in the corner whatever was clicked, as on a Mac:

| | macOS | Mark | Here |
|---|---|---|---|
| Control Center | 338 wide, 18 from the bar and from the side; modules of 74 with 14 between, round, or capsules of 162 with a circle of 42 in them; bars of 9 px | M~ [CC] | the quick settings, in the corner |
| Notification Center | from the clock, at the right: notifications over the widgets | S [NC] | the month with the notifications over it, in the corner. With the option "On their own" these have their sign |

## 4. What each option does

- **Position**: where the Dock is. **Order**, **widgets**, **tray**, **lock**: the menu bar's.
- **Hide automatically**: both, each at its edge.
- Start in the main pill, and notifications in it: there is no such pill, so Start is the Dock's icon and they are with the clock.
- Asleep, for they are always one way: app names, a mark for each window, the clock joined with the tray, the calendar's place, where
  Start's button is and where it opens.

## 5. How it is made

A bar is a `Bar`; this look has **two on each monitor**, each with its own options out of the user's
(`lumbak_core::mac::dress`): the Dock is one island with the apps, and the menu bar the look Base at the top with the rest. So all that
those have is here too, and what is only of this look asks `Bar::is_dock` or `Bar::is_menu`. In the list of bars the menu bars go
first, then the Docks, then what is hooked: the first bar is the one with the panels. What wants the apps (Start, a folder, Alt+Tab)
asks for `bar::with_apps`. `Settings::strip` says which of the two some options are for; it is never written.

| Where | What |
|---|---|
| `crates/core/src/mac.rs` | The options of each of the two, and the order after a drag |
| `app/src/bar/mac.rs` | Measures, the mark and the name, the dots, Start's icon |

## 6. Left out

- The menus of the app in front: see above.
- Minimised windows and the bin in the Dock: Windows' minimised windows stay with their app, and lumbak has no bin on the bar.

## 7. Sources

| | |
|---|---|
| [MENU] | [The menu bar's height in macOS 26](https://developer.apple.com/forums/thread/848254), Apple's developer forum |
| [DOCK] | [Use the Dock](https://support.apple.com/guide/mac-help/mh35859/mac) and [its settings](https://support.apple.com/guide/mac-help/mchlp1119/mac), Apple |
| [BAR] | [The menu bar](https://support.apple.com/guide/mac-help/mchlp1446/mac), Apple |
| [CC] | [Control Center](https://support.apple.com/guide/mac-help/mchl50f94f8f/mac), Apple |
| [NC] | [Notification Center](https://support.apple.com/guide/mac-help/mchl2fb1258f/mac), Apple |
| [APPS] | [Open apps](https://support.apple.com/guide/mac-help/mh35840/mac), Apple |
| Pictures of 27 | [macOS 27: the MacStories review](https://www.macstories.net/stories/macos-27-the-macstories-review/), at 6016 × 3384 |
| Pictures of 26 and 27 | [Liquid Glass in Golden Gate](https://www.macrumors.com/2026/06/09/macos-golden-gate-liquid-glass/), [macOS 26](https://www.macrumors.com/roundup/macos-26/), [its apps view](https://www.macrumors.com/2025/06/09/macos-tahoe-launchpad-app-library/), MacRumors |
| History | [macOS Golden Gate](https://en.wikipedia.org/wiki/MacOS_Golden_Gate), [macOS Tahoe](https://en.wikipedia.org/wiki/MacOS_Tahoe), [the Dock](https://en.wikipedia.org/wiki/Dock_(macOS)), Wikipedia |
