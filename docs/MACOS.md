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

**The line** goes after the last pinned app when another that is only open follows it: 1 wide and 44 high, in the gap there is. macOS parts the
apps from the folders and the bin there, and since 10.14 from the recent ones: S [DOCK]. Another one is before **the recycle bin**, the last
of the Dock whatever is pinned: full or empty as Explorer shows it, a click opens it, and its menu can empty it.
Files and folders let go on it go to it, and Explorer's Ctrl+Z brings them back; Windows asks before one that no bin can hold.

**Magnification** ([DOCK]: an option there too, with its size). Under the pointer an icon is 50 % bigger as it comes; the option goes from 20 to
100 %. The curve is one bell of half a cosine, 2.6 icons to each side (**G**: read by eye in pictures of it grown), and each icon is pushed aside by what
those between it and the pointer grow. What is right under the pointer doesn't move at all, so the icon that answers is always the one that is seen
there. The Dock's glass gets longer with them and not higher: they stand out of it, on the same foot. The badge goes on the icon's corner, and the dot
stays as big as it was.

It is at rest while something is dragged, while a panel or a folder is open, and with performance mode or Windows' animations off. With the pointer on
the pictures that came out of an icon, that one stays big.

**A hop**: an app that starts goes up 30 and down, 560 ms each (**G**), until its window is there. One that asks for attention does it five times, and its
dot stays amber till it is looked at (P: a Mac's goes on hopping, which is a lot for a chat).

**The name** comes in a bubble over the icon, and live pictures of its windows after it, that a Mac's Dock doesn't have.

With more apps than fit they come closer (down to 52 each), and then they scroll or go on closer, as the option says.

## 2. The menu bar

| | macOS | Mark | Here |
|---|---|---|---|
| Height | 30 since macOS 26; 24 before | S [MENU], M | 30 |
| Glass | none since 26: only what is written is seen | M | a sheet of ours without a line, for what is behind may be a white window |
| At the left | the system's mark at 20 to 33, the name of the app in front, bold, from 53, and its menus every 20 | M | our mark at 20, and the name at 51. File, Edit, View and Window after it, or Go on the desktop |
| At the right | the extras one after another with some 20 between, the system's signs, the control centre's, the day and time, ending 20 from the side | M | the widgets, the tray with its arrow, the signs, the day and time. The clock always begins with the day of the week; its date is an option |
| What is open | a capsule behind it | M | the same, and under the pointer too |

With no window in front it says "Desktop".

**The menus** (`bar/looks/words.rs`) open as the button goes down; the pointer or the arrows go from one to the next. The mark's is of the PC: about it, its
settings, sleep, restart (which is asked first). The name's is of the app: hide it, hide the others, quit. Windows has no way to ask a program
for its own menus, so the rest have what nearly all programs share, and an item types its shortcut in the window that was in front (P). It says which one
it is. An app that has no such shortcut does nothing with it.

**The magnifier**, before the control centre's sign, opens a search alone (`start_pad.rs`): a capsule of 640 × 58 a fifth down the screen, and
under what is typed a row of 44 for each thing found, eight in sight (G). It finds what Start does.

**The main pill** has a place there while it has something to say (a song, a timer, a question): the first of those at the right. With
only the greeting to say it has none: a menu bar says nothing for the sake of it. Its panel opens from it.

The parts at the right can be dragged into another order. The mark and what the pill says stay where they are, and the order that is
written down keeps their places for the other looks (`mac::dropped`).

## 3. The panels

They hang from the menu bar, each under what it is of, but for two that are in the corner whatever was clicked, as on a Mac:

| | macOS | Mark | Here |
|---|---|---|---|
| Control Center | 338 wide, 18 from the bar and from the side; modules of 74 with 14 between, round, or capsules of 162 with a circle of 42 in them; bars of 9 px | M~ [CC] | the quick settings, in the corner: with lumbak's own theme, capsules of 64 with a circle of 42 in them, circles of 74 with their name under, and white bars. It has no other theme. What is behind them is blurred once for all (`Cloud`): a blur for each made it stutter as it opened. While it is edited there is one panel under it, with two rows of what can be added |
| Notification Center | from the clock, at the right: notifications over the widgets | S [NC] | a column of 344 in the corner (`bar/main_pill/center.rs`): each notification on its own glass, and under them the widgets, squares of 164 with 16 between, dark and solid: the day, the month, a clock, a timer, the system's load, the peripherals' batteries, the AIs' plans, and what there is to do, as wide as two. "Edit widgets" and a cross that clears the notifications are at its foot |
| A notification that comes | a card in the top right corner, from the side | S [NC] | the same, always, and never a line in the menu bar; and it goes back to the side. Windows' own are hidden. "Now", or how many more there are, at the end of its title, and a cross at its corner while the pointer is on it |
| Menus | rows of 24, 5 from the sides, corners of 8 in one of 13; the accent under the pointer | M~ | rows of 24, 5 and 8, the accent. The icons at the left of each row are there since macOS 26 |
| Apps | over the Dock, some 640 × 547: the search on top, five across every 122, icons of 64 with the name under | M~ [APPS] | Start: 638 wide, the same five and the same icons; the pinned ones first, then the most used if they are asked for, and all the rest. What is found is in rows, with what can be done with it beside |
| Volume and brightness | a small one under the signs since 26 | M~ | the volume, the PC's or an app's: a card of 290 × 66 in the corner, with a line between two signs (`bar/looks/hud.rs`). With the control centre open there is none, for it has the same line |
| Command and Tab | the icons of the apps in a row, a grey plate under the one chosen and its name under it | M~ | the style "Icons" of our Alt+Tab, with a white plate in place of the accent's. With the windows' pictures, and not only icons, for one to be told from another: "Pictures" is what there is unless the user chose the carousel or the list |

**The menu of an app of the Dock** (`menu.rs`, `docked`) has a Mac's order: its windows, a new one, keep it in the Dock or take it out, hide it and quit; Force
quit with them. What else ours can do goes with the pin.

**The settings window** (`sheet/system.rs`) is as System Settings: close and minimise are circles at the top left, whose signs come out under the pointer
(the third is grey: the window has one size), each page has its white sign on a square of its colour, the chosen one is full of the accent, the groups have
no name, and rows are of 52. The colours of the squares are ours (P). It goes from one shape to the other as the look is changed.

The control centre's sign (two switches, one on and one off) is drawn from boxes, at the end of the system's signs; all of them open the same panel.

A folder among the apps opens over its icon as it does on our other bars. Start's own blocks, if the user has arranged some, are as they made them.

## 4. What each option does

- **Corners**, the quick settings' **theme** and Windows' **banners**: this look has its own way of all three, and they are asleep.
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

What grows does it by the compositor alone. A `Swell` has two numbers in a property set (where the pointer is, and how much there is of it), and each
icon's, dot's and badge's place and size are expressions of those and of where it is at rest. The pointer's move sets one number: nothing is laid out
or painted, and there is no timer. The clicks need nothing either, for what is under the pointer is what would be there at rest; what stands out of the
Dock is added to what takes the pointer. Each icon has another picture twice as big over it, that is seen as it grows, so it is sharp at any size.

| Where | What |
|---|---|
| `crates/core/src/looks/mac.rs` | The options of each of the two, the order after a drag, and the curve (`Growth`), with tests |
| `crates/compose/src/moves/swell.rs` | `Swell`: what grows, is carried along and hops |
| `app/src/bar/looks/mac.rs` | Measures, the mark and the name, the dots, the line, Start's icon, the control centre's sign |
| `app/src/bar/{words,center,start_pad,hud}.rs` | The menus, the Notification Center, the apps with the search, the volume's card |

To see it: `--trial --data <folder> --fake-dock` with `look = "macos"` in the folder's settings: the pointer goes along the Dock, and what was painted is said
(nothing should be, once the icons are there).

## 6. Left out

- The menus a program has of its own: see above.
- Minimised windows in the Dock: Windows' stay with their app.
- The window that goes into the Dock as it is minimised: Windows draws that.
- Light glass with dark words: ours is dark in all our looks, over anything.
- A number for the badge as sharp as its icon when it has grown: it is made bigger with it.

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
