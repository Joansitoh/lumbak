# The Windows 7 look

What to build for `look = "windows7"` (`lumbak_core::settings::Look::Windows7`): one choice, no options of its own
([OPTIONS.md](OPTIONS.md)). It is Windows 7's shell with the Aero theme, as it comes: glass, light, and things that glow
under the pointer. Its bar is a flat one as Windows 10's is ([WINDOWS10.md](WINDOWS10.md)): the same parts in the same
order, in another skin and with some places of their own.

Sizes are px at 100 %; colours are `#rrggbb`, with alpha apart (of 255). Where a number comes from:

| Mark | Meaning |
|---|---|
| **S** | Said by a source ([list](#7-sources)) |
| **M** | Measured px by px in a picture of real Windows 7 at 100 %. "M~": in a scaled picture, ± 5 % |
| **A** | Taken from somebody's re-creation: second hand |
| **G** | A guess: nothing found. Check it on a Windows 7 machine before arguing about 1 px |
| **P** | Proposed here, because Windows 7 has no such thing |

Nothing of Microsoft's is copied: the orb, the flag and the glass are drawn from circles, boxes and gradients, and signs
come from the system's own fonts. The pictures the numbers were read in are not in the repo.

**The best picture** is one of the bar with its transparency kept [WPT]: the theme's sheet alone, without what is behind.
Laid over the glass it gives the real screenshots back to within 2 levels. Microsoft's own guideline pictures are partly
of betas: their sizes were trusted, their colours of the bar were not.

## 1. The bar

| | Windows 7 | Mark |
|---|---|---|
| Height | 40, the whole width, at the screen's edge | S [E7], M |
| Glass | what is behind, blurred a little, and tinted with the window colour. Over `#4395d1` it is about `#4b8dc4` | M |
| Top edge | 1 px `#04070a` a173, then 1 px `#ced6dc` a132 | M |
| Body | `#2d4b64` a51, all the same from top to foot | M |
| Both ends | darker, `#121f27` a97: at the left as far as 50, then lighter until 100; at the right it begins 35 px before the arrow | M |
| Streaks | wide soft slanted bands of light, 5 to 10 levels | M. Left out: they are of the wallpaper's size and hardly seen |
| Colour | "Sky" as it comes, `#74b8fc` | S |

**Ours**: the tint is the user's accent, made as light as Windows 7's own colours are (`aero::glass`). The bar's colour is
Windows 7's window colour, and the accent is what Windows has of that today.

### The orb

36 px across, its middle at 27, 20: it stays inside the bar (M). A glass ball with the four-coloured flag in it: grey
light at the top, a hard break a little over the middle, dark blue under it and a bright cyan light at the foot. Under the
pointer the ball glows and the flag gets brighter; pressed, darker (the glow's colours are G). Its button is 54
wide (G) from the screen's edge.

### The buttons

| | Windows 7 | Mark |
|---|---|---|
| Button | 60 × 40, all of the bar's height; one every 62, the first at 59 | M |
| Icon | 32, at 14, 4 | M |
| Corner | 2 | M |
| Pinned, not open | nothing around the icon | M |
| Open | 1 px dark line `#06090e` a163, 1 px light one inside `#f1f3f3` a201 at the top to `#e3e6eb` a166 at the foot; filled `#c0c9d2` a115 at the top, `#7d8fa0` a73 in the middle, `#6e8594` a67 at the foot | M |
| In front | the same frame, the light line white, filled from `#e5edf4` at the top through `#98b9d6` to `#acc7de` | M |
| Under the pointer, open | a light in the colour the icon has most of, brightest at the foot, that follows the pointer along the button; the top stays white | S [E7], M |
| The light's shape | a circle with its middle on the foot of the button, 1.2 of its width across and 1.1 of its height up: the colour whole in the middle, 75 % half way, 40 % at three quarters | A |
| Under the pointer, not open | the frame of an open one, paler, with no colour | M, from a beta |
| Pressed | darker than an open one | G |
| Several windows | the button stays 60 wide. Two: a frame of 55 and an edge of 5 behind it. Three or more: 52 and two edges of 4. The icon goes to the middle of the first frame | M |
| Wants attention | orange (`#ecc656` to `#ffe516`), three flashes and then it stays | S [UXM]; the colour is A |
| Progress | green behind the icon, from the left | M |
| The light comes and goes in | 250 ms | A |

**Ours**: the colour of attention is more orange than what was read of it (`#eda63c` to `#ffcb20`), not to be taken for a paused
progress, which is yellow; one that failed is red. Both are inside the frame's lines, over its glass (`aero.rs`, `calls.rs`). A badge is the
app's own picture at the icon's bottom right; with none the number in red with a line of light around it, or a dot. A light under a button that isn't open follows the pointer too, white.

### The other end

| | Windows 7 | Mark |
|---|---|---|
| Arrow | a triangle 7 wide in a button of 21 × 20 with round corners of 2 | M |
| Icons | 16, one every 24, white with a dark line around | M |
| Order | arrow, the user's icons, the flag of the Action Center, network, sound, clock | M |
| Clock | two lines in the middle of each other, time and day, Segoe UI 9 pt (12 px) white; the figures at 8–16 and 25–33 | M |
| Between the clock and the strip | 7 | M |
| Desktop strip | 15 wide, all the height, at the edge of the screen: a small sheet of glass, dark line and light line at its left, light at the top with a hard break at 9, dark under it | M |
| Under the pointer | it lights up (G); every window turns to glass (Aero Peek) after 500 ms (S~) | |

**Ours**: a click on the strip shows the desktop, as in the other looks. Aero Peek is not done: Windows gives no way to
turn others' windows to glass but one it doesn't document. The signs are Segoe MDL2's, white, as in Windows 10's look.

## 2. What comes out of the bar

All the small panels are the same thing (M): a frame of glass 8 px wide (dark line, light line, 4 of glass, light line,
dark line) with corners of 6, and in it a square white sheet. A soft black shadow of about 14. It stands **8 px** away from
the bar and from the screen's side, in the middle of what it came out of as far as that lets it. At its foot a band of
43 px, `#f1f5fb` with a line `#ccd9ea` over it, has one link in its middle, `#0066cc`: the way to the big window.

They fade in and out where they are (S [UXA]); for how long nobody says: 200 ms (G). Nothing slides.

| Panel | Windows 7 | Ours |
|---|---|---|
| **Volume** | 84 × 305 (M). The device's picture (32) at the top, a button; a slider standing up, 117 high, with a wedge at its right that gets wider up; the sound's sign under it, that mutes; "Mixer" | The same. The device's button says the outputs there are, in a wider sheet: Windows 7 opened its Control Panel. "Mixer" opens Windows' own (`sndvol`) |
| **Network** | about 288 wide (M~). "Currently connected to:", each network with its name and "Internet access"; the wireless ones there are; "Open Network and Sharing Center" | What it is connected to and whether that reaches the internet; Wi-Fi and Bluetooth as boxes to tick, those this PC has (P). The link opens Windows' own Network and Sharing Center. **No list of networks**: lumbak doesn't look for them in any look, and Windows' own is one link away |
| **Clock** | 352 × 263 (M). The day in letters, blue; the month at the left (rows every 15, columns every 25); a clock with hands at the right, 125 across, and the time under it with seconds; "Change date and time settings…" | The same. The link opens Windows' own box (`timedate.cpl`). The user's events are not in it: the calendar of no flat look has them |
| **Hidden icons** | the icons one every 32, three to a row (M); "Customize…" | The same; the link opens lumbak's settings, where that is chosen |
| **Battery** | how much is left, two power plans, "More power options" (S, no picture found) | How much is left, and the three ways of working of today's Windows where Windows 7 had the plans (P), when it has them; "Adjust screen brightness" (`ms-settings:display`) and "More power options" (`powercfg.cpl`). Only with a battery |
| **Action Center** | 306 wide (M). A flag and "2 messages", what they are as links, "Open Action Center" | [Below](#3-notifications) |

**Left out**, because Windows 7 has no place for it and lumbak's settings window does: night light, focus and the rest of
the quick settings' tiles. Media controls stay on the previews of the app that plays.

## 3. Notifications

Windows 7 has **balloons** and no list of what was said. A balloon (M [UXN]) is a box with round corners of 3 and a line
`#767676`, white to `#e4e5f0`, with a tail of 20 whose tip is on the icon it comes from; a picture, a title bigger than the
text and dark blue (`#003399`), the text, and a cross at the right. It stays 9 seconds (S [UXM]) and one shows at a time.
The **Action Center** is the flag at the left of the network's sign: a small panel says what is wrong with the PC.

**Ours**: the notifications Windows holds are read in the flag's panel. It has Windows 7's sheet and foot; its head says
how many there are, as the Action Center's does, with "Clear all" at its right (P); under it they are listed by app, with their
buttons and their field to answer, as in Windows 10's look. The foot's link goes to Windows' own settings for them. It is 306 wide (M), as high
as what there is to say needs, from 200 to 460 (G), and follows it while it is open: the frame is as high as what it holds, on the compositor's way, with its foot where it was. A card is only seen under the pointer, a pale
blue box (G); a title is a link's blue, an app's name `#003399` with a line to the end of its row (G). With something nobody
has looked at, the flag is filled.

**No balloons.** In the flat looks a new notification shows as Windows' own banner: lumbak quiets those only where the main
pill shows them in their place, and a flat look has no pill (`main.rs`: `quiet_banners && pill_notifications && !is_flat`). A
balloon would be one of lumbak's beside Windows' own. If the flat looks ever show them themselves, it is Windows 7's face of that.

## 4. Previews, menus, names

| | Windows 7 | Mark |
|---|---|---|
| Previews | a sheet of glass 8 over the bar with corners of 6; a card of 215 × 180 per window, one every 217, 10 of air around | M |
| A card | icon of 16 and title in white, their middle 16 under its top; the picture 28 under it, 200 wide with a dark line | M |
| Under the pointer | a white veil, a line around, and a red cross of 14 at the end of the picture | M |
| They come after | 400 ms, or at once from one app to the next | S [HT] |
| Shadow | about 17 out, a little lower than the sheet | M |
| Jump list | 261 wide, in the middle of its button, 8 over the bar; the same glass frame, 7 a side; white, with a band `#f1f5fb` at the foot for the app itself | M |
| A row of it | every 22, 20 high and 7 from the sides; its icon at 9, its text at 31, black | M |
| Under the pointer | `#dcebfd` to `#c2dcfd`, a line `#7da2ce` and a light one `#eaf4fd` inside, corners of 3 | M |
| A group's name | `#003399`, and a line `#aabbde` from it to the end | M |
| Other menus | `#f5f5f5`, a line `#bebcc0`, square, icons on a darker gutter; under the pointer `#f9f9fb` to `#e9f0f9` with a line `#afd0f8` | M |
| A name (tooltip) | white to `#e4e5f0`, a line `#767676`, corners of 3, text `#575757`; 21 high | M |
| It comes after | 500 ms, 100 from one thing to the next | S [UXT2] |

**Ours**: a right click on an app or on a widget brings a jump list: its name on top, and what the other looks' menu has, in the
same order. The last group is on the band, 7 over it and under it (G), if there is more than one. It is wider where a name
needs it, to 380 (G). The other menus, the bar's own and that of a thing of Start, are the plain ones, with our signs in the gutter; they
have the pale sheet of the one of "Shut down", `#f8f9fa` to `#f0f1f2` with a line `#979797`, and one light for all: the jump list's.
One asked for while another shows comes in its own place as that one fades. A tray icon's menu is its program's. Names and
previews come when they do in the other looks.

## 5. The Start menu

| | Windows 7 | Mark |
|---|---|---|
| Size | 411 × 476 with ten rows; it stands in the corner, against the bar and the side of the screen | M |
| | wider where the words at the right are long: 453 in Spanish | M~ |
| Frame | glass, 9 a side (dark line, light line, 5 of glass, light line, dark line); corners of 6 at the top | M |
| **The white pane** | 250 wide: the pinned programs, a line `#d6e5f5`, those used most; one every 38, an icon of 32 at 3 and the name at 42 | M |
| All Programs | under a line, a row of 23 with a small dark triangle. It turns the pane into the list: programs first and then folders, icons of 16, one every 19; and becomes "Back" | M |
| A folder in it | opens in place, what it holds 16 further in | G for the 16 |
| Under the pointer | `#d2e6fc` to `#b4d5fc`, a line `#7099c9`, a light one `#e8f1fd` inside, corners of 3 | M |
| **The search box** | in a band of 45 as the panels' foot: 222 × 22, white, "Search programs and files" in italics, a blue magnifier at its end that turns into a cross | M |
| What it finds | takes all of the menu, white from side to side: groups with their name in dark blue and how many there are, a line after it, rows of 21; the first one is chosen | M~ |
| **The dark pane** | 148 of glass, darkest half way down: the user's name, Documents, Pictures, Music, a line, Games, Computer, a line, Control Panel, Devices and Printers, Default Programs, Help and Support; one every 35, white | M |
| Under the pointer | a sheet of lighter glass with a hard break in its middle | A |
| The user's picture | 48 in a frame of glass of 56, over the pane's middle, 24 of it out of the menu's top | M |
| | it turns into the picture of the link under the pointer | S~ |
| **Shut down** | 94 × 22: blue glass with a hard break half way, a divider, and an arrow | M |
| Its menu | Switch user, Log off, Lock, Restart, Sleep, Hibernate | M |
| How it opens | with no movement of its own | S~ |
| From one list to the other | they slide past each other to the side (said of Vista), or fade | S~ |

**Ours**: it fades in fast where it is, for nothing in lumbak comes in a cut. The pinned rows are Start's pins and the
others the most used, as in Windows 10's look. The links open the real places: the user's folders, This PC, the Control
Panel and its pages; of Games, which Windows no longer has, nothing. A row has no arrow for the documents of its program:
lumbak doesn't know them. A right click does what it does in the other looks.

And where it is not as it was: in "All Programs" a folder within a folder is not seen, what it has is in the outer one; a program is matched to
its shortcut by name, so of two with one name the first folder has it; a folder has the system font's sign, open or not, no menu of
its own, and Enter or a click opens and closes it; the box says "programs and settings", for lumbak
doesn't find files, and what is found is in those two groups; "Shut down" stays blue over what is found; its menu opens over the arrow and has no
"Switch user" nor "Hibernate", which lumbak doesn't do; "Devices and Printers", "Default Programs" and "Help and Support" open Windows' settings
and its help app. The picture stays the user's whatever link the pointer is on, a click on it opens their account, and under a bar at the top it is inside the menu. The menu is
as high as its pins ask for when it opens, ten rows at the least; past what the screen has, they roll.

## 6. What is left out

Aero Peek and Aero Shake; the streaks of the glass; gadgets; the documents of a jump list; balloons (section 3).

## 7. Sources

- [E7] Engineering Windows 7, "The Windows 7 Taskbar": https://learn.microsoft.com/en-us/archive/blogs/e7/the-windows-7-taskbar
- [E7AC] The same, "Action Center": https://learn.microsoft.com/en-us/archive/blogs/e7/action-center
- [UXT] Windows 7 UX Guidelines, "Taskbar": https://learn.microsoft.com/en-us/windows/win32/uxguide/winenv-taskbar
- [UXN] "Notification area": https://learn.microsoft.com/en-us/windows/win32/uxguide/winenv-notification
- [UXM] "Notifications": https://learn.microsoft.com/en-us/windows/win32/uxguide/mess-notif
- [UXB] "Balloons": https://learn.microsoft.com/en-us/windows/win32/uxguide/ctrl-balloons
- [UXA] "Animations and transitions": https://learn.microsoft.com/en-us/windows/win32/uxguide/vis-animations
- [LO] Larry Osterman on the volume panel: https://learn.microsoft.com/en-us/archive/blogs/larryosterman/a-few-of-my-favorite-win7-sound-features-ui-refinements
- [TT] Screenshots of the release at 1024 × 768: http://toastytech.com/guis/win7.html
- [WPT] The bar and the panels' pictures of https://en.wikipedia.org/wiki/Features_new_to_Windows_7
- [SH] The clock's panel: https://www.simplehelp.net/?p=5126
- [ST] The network's panel: https://uit.stanford.edu/service/ess/pc/docs/wireless/win7
- [UXT2] "Tooltips and Infotips": https://learn.microsoft.com/en-us/windows/win32/uxguide/ctrl-tooltips-and-infotips
- [HT] What the previews wait: https://atmarkit.itmedia.co.jp/fwin2k/win2ktips/1297hovertime/hovertime.html
- The Start menu: http://toastytech.com/guis/win7shutdown.png and http://toastytech.com/guis/win7allprograms.png; what it finds: https://technet.microsoft.com/en-us/ee449429; in Spanish: https://www.solvetic.com/tutoriales/article/937-windows-7-%E2%80%93-basico-%E2%80%93-el-menu-de-inicio/; that it has no movement, from the author of a re-creation: https://www.classicshell.net/forum/viewtopic.php?p=6830
- The glass's colour, `6b74b8fc`: https://learn.microsoft.com/en-us/windows/win32/controls/themesfileformat-overview
- Re-creations, for the numbers marked A: https://github.com/aeroshell-desktop/aerothemeplasma and https://github.com/khang-nd/7.css; the Start menu's, https://github.com/Open-Shell/Open-Shell-Menu

## 8. Where the work is

Built, and chosen in Settings > Style: the bar (section 1) whole, the names and the previews' glass (section 4); and the panels
in a frame of glass (2): the volume, the network, the battery, the clock and the hidden icons; and the flag's, with the
notifications (3); the Start menu (5); and the menus (4). The bar, the volume, the clock, the notifications and Start were seen on a
screen in a trial; the menus and the folders of "All Programs" only in pictures that tests make.

Still Windows 10's, in the 7's look: the load's and the plans' panels are dark glass, with the content of Windows 10's. The
notifications that come by themselves are Windows' own.

Folders of apps (ours: Windows 7 had none) are the ones of the other looks: on the bar, a button with the frames of its windows and the light of its
icons' colour; open, a white box in a frame of glass, as the volume's, with the name in blue over a line and a frame around the apps that are open.
In the Start menu, whose list of pins had none either, there are none: each app of a folder has its own row, in the folder's place.

To see it: `--trial --data <folder> --fake-flat` with `look = "windows7"` in the folder's settings, and `--fake-flyouts`, all of it or
`volume`, `network`, `power`, `calendar` or `notes` alone; `--fake-start` for the Start menu; the pictures, with `LUMBAK_SHOTS=<folder>` and `cargo test -p lumbak -- aero frame7 start7 menu7`.
