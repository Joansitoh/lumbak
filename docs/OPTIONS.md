# Options (proposal)

A proposal for the owner to trim. v1's `settings.json` has about 150 keys, 37 templates and a Settings app of 23 pages.
`docs/brief/v1-settings-layout.png` is one section of one page: ten controls, three of them sliders, one with a warning
that it doesn't work with the chosen look. v2 must not get there again.

## The rule

An option exists only if it passes all six:

1. **People really differ on it.** Two values that real users defend, not one that somebody might want one day. If a
   good default settles it, it is not an option.
2. **It does its job by itself.** It works in every state where it is shown, with no warning beside it and no other
   option to set first. Where it would not work, it is not shown.
3. **It is not part of a look.** Sizes, corners, colours, spacing, how an open app is marked, where Start sits: that is
   what a look *is*. Choosing Windows 7 gives the Windows 7 bar.
4. **Windows doesn't already hold it.** Dark or light, transparency and animations are read
   from Windows. (So were the language and the accent; the owner asked for a choice of each, and Windows' is one of its values.)
5. **It is a choice, not a dial.** A switch or two to four named values. No sliders, no free colours, no text fields. (But those the
   owner asked for: the accent and the icons' colours, and the sliders under "Settings".)
6. **It fits the count.** Ten options for the whole program, at most two that belong to one look. An eleventh replaces
   one, or its reason is written here.

No hidden keys: an option that exists only in the file is still an option, and the worst kind.

What the user arranges by hand is not an option and needs no Settings: pinning, folders of apps, the order of the apps and of the bar's
parts, which tray icons are hidden. That is done on the bar, as in Windows, and kept in a state file (the parts' order, which
the looks go by, with the settings). What one app's icon has of its own is kept there too, though it is chosen in the settings:
its picture (`app_icons`), being left out of the look they all have (`plain_icons`), and the look it has then (`icon_looks`: a
line `app|tint=#ff5c8a strength=100 plate=#1e222e corners=44 border=accent width=6 glow=40 size=100` for each, with the values of the
settings below, in hundredths; an app left out with no line there is plain: its own colors, no background, full size). A folder has the
same three, under `folder:<its number>`, and its name and its sign in `folders` (a line `number|sign|name` for each, the sign as its
hexadecimal code, or nothing for the small icons of its apps). So is whether all of Windows 10's quick
actions show, or only the first row (`tiles_unfolded`), whether the month under the quick settings is folded (`calendar_folded`), and whether the welcome tour was seen (`welcomed`; the tour has no option of
its own: it offers the look, the accent, the glass and starting with Windows, and Settings > System opens it again).

## For every look

| Option | Values | Why people differ |
|---|---|---|
| Look | Islands · Base · Windows 10 · Windows 8.1 · Windows 7 · Windows Vista · macOS | The point of the program. Islands and Base are ours; Base is one bar against the edge. macOS is a Dock and a menu bar: [MACOS.md](MACOS.md). (Windows 11 is still in the file's values but not offered: the owner named the other three) |
| Position | Bottom · Top · Left · Right | Habit, and how wide screens are: at a side the bar takes room there is plenty of. The same on every monitor. For now a flat look (Windows 10, 8.1, 7, Vista) has only the first two. It is one layout, turned (`ARCHITECTURE.md`, "At the other edges"). The owner asked for the sides |
| Hide automatically (`hide_automatically`, `hide_only_covered`) | Never · If covered · Always | Small screens against always-visible; and in between, there while the desktop shows and gone from under a window. Either way windows have the whole screen. Never over a full-screen app, as in Windows: no second option for it |
| Screens | All · Only the main one | Second monitors used for games or video |
| Each monitor's own windows (`apps_by_monitor`) | Off · On | A monitor for each task, or one desk of several monitors. The pins and the folders are on every bar; asleep with only the main one's. The owner asked for it |
| If it doesn't fit (`overflow`) | Compress (`compress`) · Scroll (`scroll`) | Everything in sight and tighter, or everything at its size and the wheel to go along it. Compress to begin with: nothing is out of sight without having been asked for, and a bar that fits is the same in both. Past what it can give, it scrolls too. The owner asked for it |
| Accent color (`accent`) | Lumbak's own blue (`default`) · Windows' own, whatever it is (`windows`) · a colour (`"#rrggbb"`: seven offered, and any other picked by hand). Anything else in the file is the first | What is on or chosen, everywhere. The owner asked for it, as v1 had it. In Windows 10's and Windows 7's looks the first two are both Windows' own, as those looks have always been; a colour of the user's is followed there too, a little darker where white words go on it |
| Light that follows the mouse (`pointer_light`) | Off · On | The edge of liquid glass also shines where the pointer is. Asleep without the liquid effect. The owner asked for it to be a choice: what lights the edge by itself is what is behind |
| Font (`font`) | Inter, which comes inside the program (`inter`) · Segoe UI, Windows' own (`windows`) | One of lumbak's own, or the one of everything else on the PC. Windows' looks write with theirs whatever it is |
| Background color (`bar_tint`) | Automatic (nothing written) · the accent, whatever it is (`accent`) · a colour (`"#rrggbb"`: black, two greys and four dark colours offered, and any other picked by hand, made dark enough for the white words on it) | Of the bar and of all that comes out of it, and of our Alt+Tab. In Islands and Base; Windows' looks have their own colours, and the two rows aren't there. The owner asked for it, as for the next |
| Status panel: theme (`quick_theme`), chosen in the panel itself, with its pencil | lumbak's own · those of `crates/core/themes` | Of the quick settings' panel and what opens in it: how it is arranged and painted. In Islands and Base. The owner asked for it, as for the next two ([docs/THEMES.md](THEMES.md)) |
| Status panel: color (`quick_accent`) | the theme's own (nothing written) · the accent (`accent`) · a colour | What is on in it |
| Status panel: darkness (`quick_black`) | 0 to 1; 0 to begin with | How much blacker it is than its theme |
| Background: intensity (`bar_tint_strength`) | 0 to 1; 0.5 to begin with, as each thing is by itself. At 0 it covers three quarters of that, at 1 all | What is behind is nice to see, or it is in the way |
| Background: blur (`bar_blur`) | 0 to 1; 0.5 to begin with, as each effect is by itself. In the blurred look, from none to twice that; in the liquid one, which blurs much less, from half to four times. Asleep where nothing shows through | What is behind is nice to see, or it distracts from what is written. The owner asked for it |
| App names | Off · On | Windows 11's most contested change: icons alone, or a button with its title. Not shown in Islands |
| Alt+Tab | Windows' own · Pictures · Carousel · Icons · List | Habit, and how many windows one has: a picture tells two documents apart, the carousel (`carousel`) shows a few of them big and goes by one at a time, an icon is found faster, a list fits the most. The next nine are ours' own, asleep while it is Windows' own; place and order are settled |
| Alt+Tab: show the keys (`alt_tab_keys`) | On · Off | A line along its foot that says what each key does: a help until one knows them. The owner asked for it, as for the next eight |
| Alt+Tab: type to search (`alt_tab_search`) | On · Off | Many windows are found by name; or the letters go on to the window in front |
| Alt+Tab: minimised windows (`alt_tab_minimized`) | On · Off | Put away to be out of the way, or only for a moment |
| Alt+Tab: only this monitor's windows (`alt_tab_here`) | Off · On | A monitor for each task, or one desk of several monitors |
| Alt+Tab: one entry per app (`alt_tab_apps`) | Off · On | One thinks of windows, or of apps |
| Alt+Tab: size (`alt_tab_size`) | Medium · Small · Large | Bigger pictures, or a smaller panel |
| Alt+Tab: behind it (`alt_tab_behind`) | Nothing (`none`) · Dim the screen (`dim`) | What was being done still there to be seen, or only the panel |
| Alt+Tab: docked to the bar (`alt_tab_docked`) | Off · On | In the middle of the screen, where one looks, or out of the bar as its other islands. Any of ours |
| Win+Tab: the task view (`win_tab`) | lumbak's (`lumbak`) · Windows' own (`windows`) | Ours finds a window by typing, takes one to another desktop and closes any desktop; Windows' is the one they know. The owner asked for it, and for ours to be the first |
| What is hooked to another edge of the screen (`hooks`) | Nothing · a list of part, edge and place (`load:right:5000`) | A widget that is looked at all day has a better place than the bar, and nothing is kept from the windows for it. Any part but the apps, by dragging it off the bar, and back, in every look (Windows' looks have no main pill to take). The first times a card in the middle of the screen says where it can go: after two it is known (`hooks_learnt` in `state.toml`). The owner asked for it |
| Places at the other edges (`hook_sections`) | 5 · 3 · 7 · 9 | How many there are along each edge for what is hooked: with a few, two things are level without aiming. The owner asked for it |
| A bar at the edge that faces the taskbar's (`far_bar`) | Off · On | What is hooked there over the windows, or a second bar that they stop at. No switch in Settings: a button comes out beside what is hooked there, and the bar's own menu removes it. The owner asked for it |
| Win+C: the charms bar (`charms`) | On · Off | Search, Start, Devices and Settings at the right edge, as in Windows 8. Off, the keys are Windows', which gives them to other things. The owner asked for it |
| Start menu | From its tile · In the main pill · Windows' own | A menu apart, one panel for everything, or the one they know |
| Start: its mark (`start_icon`, `start_image`) | Rounded panes · Windows' panes · Dots · lumbak's · Circle · any picture of the user's | It is always in sight. Only with its tile. The owner asked for it |
| Start: the mark's colour (`start_tint`) | White · the accent · the ready ones · any | A picture of several colours keeps its own. Only with its tile. The owner asked for it |
| Start: where it opens (`start_place`) | Where one clicks: over its tile, or the main pill where it is (`tile`) · In the middle (`middle`) | Near the pointer, or always in the same place. The owner asked for it |
| Start: where its button is (`start_side`) | Before the apps, at their left or their top (`start`) · After them (`end`) | Habit, and which hand is nearer. By dragging it too. In Islands and Base, with Windows' own Start as well; Windows' looks have it where that Windows had it. The owner asked for it |
| Lock the taskbar (`lock_bar`) | Off · On | The bar's parts and the Start button move by dragging them; on, they can't be moved by accident. The apps are dragged either way. In the bar's own menu too, as in Windows. The owner asked for it |
| Start: the Windows key opens it (`start_key`) | On · Off | Ours with the pointer and Windows' own with the key. The owner asked for it |
| Start: what it shows (`start_pins`, `start_used`, `start_greeting`, `start_user`, `start_power`) | Each on or off; the most used off to begin with | Whoever has the pins on the bar doesn't need them twice; whoever never turns the PC off there wants no button for it. The greeting is only the main pill's. The owner asked for it |
| Start: Windows' pinned apps too (`start_windows`) | On · Off | What is pinned from Windows itself ("Pin to Start" on a shortcut) shows after lumbak's own pins. Off, only lumbak's. The owner asked for it |
| Start: folders to search (`search_folders`) | None to begin with; any folder or drive | Windows' index has the documents and the desktop, and few have the rest of their disks in it. The owner asked for it |
| Start: left out of the search (`search_leave_out`) | None to begin with; any folder, and in the file also names with `*` | Old copies, or what isn't for others to see come up |
| Start: hidden files in the search (`search_hidden`) | Off · On | What Explorer hides is noise for most, and what some look for. Asleep with no folder added |
| Start: Windows' index in the search (`search_windows`) | On · Off | Only what is in the folders one chose |
| Start with Windows | On · Off | Trying it without committing to it |
| Control administrator windows too (not in the file) | On · Off; off to begin with | Windows keeps a program that isn't an administrator's from acting on the windows of one that is, and from hearing the keys over them. Turning it on takes the user's consent, which is why it isn't on by itself. It is what is on the PC and not a setting: on is that the helper is there (`ARCHITECTURE.md`, "Administrators' windows"). Shown only to accounts that are an administrator's; for the others there is nothing to turn on. The owner asked for it |
| Offer to reopen your apps after a restart (`resume_apps`) | On · Off; off to begin with | After the PC restarts, the main pill asks whether to open again the apps that were open, each window where it was, those of the apps that came by themselves too. It keeps which apps they were, in a file of its own that turning it off deletes: not something to do unasked. Asleep in the flat looks, which have no pill to ask |
| Let Windows' Start and search rest (`rest_windows`) | On · Off; off to begin with | Behind a Start of lumbak's, Windows' own and its search go on holding some 200 MB and use next to no processor. Nothing turns them off (ended, they are back in 2 to 4 seconds), so every quarter of an hour what they don't use is given back to Windows: 200 MB to 18, seen 45 seconds later. On the Performance page, only with a Start of ours. Off, as the first time Windows' own opens after it is a little slower |
| Clock: the calendar (`calendar_on_clock`) | In the main pill's panel (off) · On the clock (on); off to begin with | One panel with all of the day, or the month by itself where the date is, where it folds to its line. The owner asked for it |
| Clock: the notifications (`notifications`) | At the end of the main pill and in its panel (`pill`), to begin with · In a pill of their own, there only while there are any (`own`) · In the clock's panel, with their icons by the time (`clock`); joined with the tray, a click on those icons opens them alone | One panel with all of the day, or the notifications by themselves at the end of the bar, where Windows has them. Not read by Windows' own looks, which have a button for them. The owner asked for it |
| Performance mode (`light_motion`) | On · Off; off to begin with | Lumbak's motion costs the graphics card what the size of the glass that moves does. With this on a panel is there whole and fades in at once, coming a few px from its bar, in 130 ms; nothing swings, no water, waves nor anything that moves with nobody touching it. At rest the memory in use is given back to Windows. The glass stays as chosen. First on the Performance page |
| Main pill: notifications over full-screen apps (`notices_full_screen`) | On · Off; on to begin with | Hearing of a message in the middle of a film or a game, or a screen with nothing over it. Only the card comes, and the bar with the pointer on it. Asleep without `pill_notifications`. Do not disturb is respected, but not when Windows turns it on by itself for that very app: it does so in every game to begin with, and none would come. The owner asked for it |
| Notifications: new mail (`mail_notices`) | On · Off; on to begin with | A message that comes to one of the mailboxes the user added is a notification as any other. For who has another program that tells of the same ones. Shown only with a mailbox; off, no server is listened to. The menu of one of them turns it off too, with Undo |
| Notifications: sign-in codes big (`code_notices`) | On · Off; on to begin with | The code of a notification on plates of its own with a button to copy it, before the others and for 30 seconds; and, of a message that has just come, its text looked at for one. Off for who wants no text of their mail read by itself, or each notification as it is. Asleep without `pill_notifications` and in Windows' own looks. The owner asked for it |
| Notifications: monitors (`notices_on`) | Only one, chosen on a map of them (`main`, or its id) · All (`all`); the main one to begin with | With several monitors, new ones in one place, as Windows' own come, and nothing over the film on the other. The bars of the others keep them in their list. If that monitor isn't there they come out on the main one. It is kept as a sum of the monitor's name, and isn't exported. There only with a bar on every monitor and more than one. The owner asked for it |
| Clock: joined with the tray (`clock_in_status`) | Off · On; off to begin with | Two pills, or one whose click has the quick settings, and the calendar with them if it is the clock's, which folds. The calendar is there or in the main pill's panel, as the option for it says. Not shown in Windows' own looks, which have both in one already. The owner asked for it |
| Clock: the hours (`hours`) | As Windows has them (`windows`), to begin with · 12 (`12`) · 24 (`24`) | Windows' region is right for most, and not for who wants the other one only here. A user asked for it |
| A mark for each window (`window_marks`) | On · Off | Under an app, one for each window up to three; or one for all, as in Windows |
| End task in an app's menu (`end_task`) | On · Off | The right click on an app with a window can cut its process at once, as Task Manager does. On, as the owner asked; off for who fears a slip of the hand: nothing is asked before |
| Drag the previews (`drag_previews`) | On · Off | A live picture dropped on the screen takes its window there. For whoever only wants to click them |
| Widgets (`widgets`) | The list of those that are on: the load (`load`), on to begin with; AI usage (`ai`), the peripherals (`devices`), calls (`talk`: there only during one, or while somebody calls) and Lumbi (`lumbi`: type commands in English or Spanish), off; or none | What is on the bar besides what a taskbar has. Off, it costs nothing. Five for now; the place of each is in the bar's order (`load`, `ai`, `devices`, `talk` and `lumbi` in `order`; a file of before one of them has it after the one before it). The owner asked for it, as a page of the settings with a card for each, where its own options are; and a page of its own for Lumbi, which is to be more than a widget. (It took the place of `system_load`: a file that has only that one, off, is read as no widgets) |
| Load: which of its values only the history has (`load_panel`) | The button at the end of each value in the settings: on the bar too, or not | Seven values are a long pill, and some are only looked at now and then. The owner asked for it |
| Load: what it tells (`load_values`) | Processor (`cpu`) · Memory (`ram`) · Graphics card (`gpu`) · Its memory (`vram`) · Windows' disk (`disk`) · Network down (`down`) · Network up (`up`), each or none, in any order (the network's two, if both are, are one value in two small lines, where the first of them is, and one tile in the settings: one way alone is for who writes the file) | What one watches: a game fills the card, work the memory, a download the network. The owner asked for it |
| Load: which drives (`load_disks`) | Windows' (`windows`) · All (`all`): every fixed one, up to eight | One disk that fills, or several to keep an eye on. The owner asked for it |
| Load: how (`load_look`) | Numbers · Rings (`rings`) · Charts (`charts`) | Read a figure, see it from the corner of the eye, or how it has been this last minute. The owner asked for the three |
| Load: a click | Its history · Task Manager | A look at the last minutes (with a button there for Task Manager), or a program to end. The owner asked for it |
| AI accounts: whose (`ai_providers`) | Any of the 45 of `core::ai::SOURCES`, by v1's ids, in the order they are shown; or none. By an app's sign-in: `claude_cli`, `codex_local`, `cursor`, `copilot`, `antigravity`, `gemini`, `grok`, `windsurf`, `zed`, `jetbrains`, `kiro`. Plans, by a key: `opencode_go`, `zai`, `zhipu`, `kimi`, `minimax`, `minimax_cn`, `amp`, `factory`, `kilo`, `cline`, `warp`, `synthetic`, `chutes`, `commandcode`, `devpass`, `zenmux`, `neuralwatt`. APIs, by a key: `anthropic_admin`, `openai_admin`, `openrouter`, `deepseek`, `moonshot`, `moonshot_cn`, `huggingface`, `vercel`, `elevenlabs`, `deepgram`, `fal`, `deepinfra`, `venice`, `poe`, `tavily`, `linkup`, `atlascloud` | Whoever pays for one wants to see that one: they are added, taken away and put in order in a page of their own, AI accounts, whatever is on: the widget, the quick settings and Lumbi use them. (`claude` and `codex`, of the first copies, are still read.) The keys are never here: Windows' Credential Manager has them. The owner asked for it, as for the next three |
| AI: only in the panel (`ai_panel`) | Those of `ai_providers` that the pill doesn't tell of; none | The pill has room for four: the first four that aren't here. With so many added, one chooses which are seen at a glance: a tile for each in the widget's card, there only with more than one |
| AI: more than one account (`ai_providers`, `ai_panel`) | `openrouter` is the first and `openrouter:2` the second, up to 9; only of those by a key, and of Claude and Antigravity, whose others are signed in to from lumbak in the browser | One of work and one of one's own. The owner asked for it |
| AI: what an account is called (`ai_names`) | A list of `id=name`, up to 24 letters each; none to begin with, and then the second and on go by their number | Two accounts of one provider look the same but for this. The owner asked for it |
| AI: how (`ai_look`) | Numbers (`numbers`) · Rings (`rings`) | As the load's, and apart from it |
| AI: what it shows (`ai_shows`) | Used (`used`) · Left (`left`) | Some count what they have spent, some what remains. One choice for all the limits |
| AI: a mark of the pace (`ai_pace`) | Off · On | On each bar of the panel, where the figure would be at an even pace: past it the user is spending too fast, and it is amber if it will run out before it starts anew. Not everybody wants one more thing to read. The owner asked for it |
| Peripherals: which (`devices_kinds`) | Mouse (`mouse`) · Keyboard (`keyboard`) · Headphones (`audio`) · Controller (`gamepad`) · Others (`other`), each or none | A keyboard with a cable, or one that always says the same, is only in the way. The owner asked for the widget, as v1 has it, and so for the next four |
| Peripherals: how many on the pill (`devices_many`) | 1 to 4, one to begin with; the ones with least battery first | One is enough to know whether something has to be charged; the panel has them all |
| Peripherals: the number (`devices_numbers`) | On · Off | Off, the pill has only what each is, in red if it is low |
| Peripherals: when a battery is low (`devices_low`) | 10, 20 or 30 %, 20 to begin with; the file takes 1 to 99 | One lasts weeks and another an afternoon |
| Peripherals: only when one is low (`devices_only_low`) | On · Off, off to begin with | Whoever wants to hear of it only when there is something to do |
| Calls: always show the time (`talk_time`) | On · Off, off to begin with | The pill is small and says how long the call has lasted with the pointer on it; on, for who wants it in sight. The owner asked for it |
| Lumbi: a key to speak (`lumbi_mic`) | On · Off, on to begin with | It opens the microphone only when it is pressed, for a conversation that stays open until it is ended or nobody speaks for a while. Off, for who only types. The owner asked for the three ways to call it, each its own choice |
| Lumbi: listen for its name (`lumbi_wake`) | On · Off, off to begin with | “Hey Lumbi”, “Oye Lumbi”. The microphone stays open, which nobody should find out later: the row says so, and a mark on the bar while it is. The same switch is in Lumbi's panel and in its right-click menu: the owner found going to the settings to be left alone very uncomfortable |
| Lumbi: how it hears the person (`lumbi_hears`) | Automatic (`""`), to begin with: the provider that thinks, if it talks or writes down; else this PC · this PC (`here`) · one that writes down, by its name, of those there is a key for (`openai`, `google`, `xai`, `openrouter`, `zai`, `venice`) | The row says where what is said goes and who pays. Automatic never goes to anybody who doesn't think already, so nothing costs by surprise. With no such key there is nothing to choose, and only the row is there. This PC wants 35 MB, downloaded once by a button that is also how it is taken away: it is free and no sound leaves the PC, and the line under it says what it takes while one talks. Until then only short orders are heard |
| Lumbi: read its answers aloud (`lumbi_aloud`) | On · Off, to begin with | In a conversation, with a voice of Windows. It isn't there with a provider that talks itself |
| Lumbi: who may hear the person (`lumbi_lent`) | Nobody, to begin with; the names of the providers | It has no row: Lumbi asks the first time what is said is to go to one, and keeps the yes |
| Lumbi: its microphone (`lumbi_microphone`) | Windows' default, to begin with · one of those there are | For who has several, as a headset and a webcam. Kept by the id Windows gives it, not by its name. If it isn't connected Lumbi hears by Windows' default one, and says so |
| Lumbi: for what it can't do by itself, an AI (`lumbi_ai`) | Nobody, to begin with · one of these, those among the AI accounts first: by its own program with the person's plan (Claude, Codex, Antigravity, OpenCode, Copilot, Cursor, Grok, Kimi), by its API with a key, or on this PC (Ollama, LM Studio). Only one that is connected can be used; those that aren't come last, each with the way to connect it. Antigravity goes only by an account signed in to from lumbak, which its box begins at once. The rest are named as "Soon" | It uses up a plan or costs money, so nobody is chosen for the person: the box says where what they ask goes and who pays. There is no other in its place if it fails, nor if it isn't connected any more: it stays chosen and says so |
| Lumbi: its model (`lumbi_model`) | One of those it says it has, or one typed by its name; empty, the one its program is set to | A small one answers sooner and costs less. By an API there is none until it is chosen |
| Lumbi: the effort of its model (`lumbi_effort`) | Automatic, to begin with (the least that does, or what its program is set to) · those that provider and model say they take, five at most | More is slower and uses more of the plan. The row is there only where it can be chosen. Another model or AI goes back to Automatic. If the model won't take it, it is asked again without |
| Lumbi: see your windows without asking (`lumbi_sees`) | On · Off, off to begin with, and again whenever who thinks changes | What is seen goes to that provider. Off, it asks once for each app in each task, naming the window and who will have it; the names in a window of an app the person's own order says need no question |
| Lumbi: let it work without asking at each step (`lumbi_free`) | On · Off, off to begin with, and again whenever who thinks changes | A job of many steps is tiresome to say yes to one by one. On, what it doesn't know is done. On or off it asks before sending, buying, deleting, closing with something unsaved, installing, signing in or out, changing Windows' settings or calling; and it never pays nor writes a password |
| Status panel: its sections (`quick_sections`) | Wide tiles (`wide`) · Sliders (`sliders`) · Small tiles (`small`) · Foot (`foot`), each or none, in any order (the foot is always the last). All four to begin with, in that order | Whoever only wants the volume has only the volume. The owner asked for it, as for the next two |
| Status panel: wide tiles (`quick_wide`) | To begin with `network` · `bluetooth` · `sound` · `power`; any of those of the next row too, or none, in any order. A tile is in one of the two at most: one the file has in both is wide | What one looks at before pressing. One the PC doesn't have isn't shown. The owner asked for any of them to be wide or small |
| Status panel: small tiles (`quick_small`) | To begin with `quiet` · `dark` · `night_light` · `keep_awake` · `screenshot` · `color_picker` · `cast` · `project`; and `energy_saver` · `airplane` · `hotspot` · `accessibility` · `captions` · `sharing` · `windows_settings` · `system_load` · `ai_usage` · `peripherals` · `mail` · `passwords` · `calculator` · `notes` · `calendar`, and the four of the row before, in any order | The ones each person uses. `system_load`, `ai_usage` and `peripherals` open the panel of that widget, also when it isn't on the bar, with the widget's own options; `mail`, the last messages of the user's mailboxes, and says how many are unread; `passwords`, the user's password manager, to find, copy and edit ([PASSWORDS](PASSWORDS.md)); `calculator` `notes` and `calendar`, ours. Windows' looks don't offer these eight. The tiles of a flat look's notifications are these and the wide ones |
| macOS look: the cards of its notification center (`center_cards`) | The day (`day`) · The month (`month`) · A clock (`clock`) · A timer (`timer`) · The system's load (`load`) · The peripherals' batteries (`devices`) · The AIs' usage (`ai`) · To do (`todo`); any, in any order, or none. To begin with, the day, the month, the clock, the timer and to do. Chosen there, from "Edit widgets" at its foot | They are under the notifications, two in a row, in the order they were added. On a low screen the last ones give way to the notifications |
| Status panel: keys for its tiles (`quick_keys`) | None, to begin with; one line for each, the tile and its keys: `mail ctrl+alt+m`, `dark f9`. Any key with Ctrl, Alt or Win (and Shift), or a function key alone. Not Ctrl and a letter alone, nor what Windows or the bar has (Win and a digit, Win+A, Alt+Tab, Alt+F4…). A tile has one at most, and a combination is a single tile's | What one opens all day is at hand from any program. They are chosen in the panel itself, in the edit mode or with the right button on a tile, not in the settings window. A tile that is taken out loses its own. The owner asked for it |
| Mail: the mailboxes (`mail_boxes`) | None, to begin with; one line for each, `address` or `address server`, in the order they were added. The server is there only if its provider isn't one of `core::mail::PROVIDERS`; of one that is, it is not read | Whose mail is shown is the user's to say: they are added and taken away in the mail's view, by the gear in it. The passwords are never here: Windows' Credential Manager has them, under `lumbak:mail:<address>`. The owner asked for it |
| Mail: locked with Windows Hello (not in the file: it is so if there is a lock in Windows' vault) | Off, to begin with · On, from the mail's own gear | Windows' vault keeps the passwords from other users and from a copy of the disk, not from a program of the same user. The owner asked for it |
| Passwords: when a vault locks (`vault_lock`) | After 5 minutes (`5m`), 15 minutes (`15m`), an hour (`1h`, to begin with) or 4 hours (`4h`) with nobody using it · only when Windows locks (`windows`) | Whatever is chosen, it also locks with Windows, with a sleep and at the end. There is no "never". Its control is in the card of the status panel, while the passwords are among its tiles. `docs/PASSWORDS.md` has the rest |
| The look in the Start menu too (`icons_in_start`) | Off · On | The Start menu's apps wear the look the bar's icons have (Windows 10's menu not yet). Off, they are as they are. The owner asked for it |
| Icon pack (`icon_pack`; `look_icons`: macOS' and Windows' looks bring their own, one switch under the looks) | None · one of those ready to be had (macOS, Windows 10, 8.1 and 7), fetched when it is chosen · a folder | A set of icons drawn alike, for every app that has a file in it. The owner asked for it |
| Icons: color (`icon_tint`, `icon_tint_strength`) | Their own (`own`) · the accent, whatever it is (`accent`) · a colour (`"#rrggbb"`: white and six more offered, and any other picked by hand); how much of it, 0.1 to 1 | A row of icons all of one kind, or each as its maker drew it. The owner asked for it, as for the rest of the icons' |
| Icons: background (`icon_plate`) | None (`none`) · the accent (`accent`) · a colour (`"#rrggbb"`: a dark, a light and six more offered, and any other picked by hand; `dark` and `light`, as it was written before, are still read) | The same shape behind each, whatever its own |
| Icons: the background's corners (`icon_plate_corners`) | 0 (square) to 1 (a circle); 0.44 to begin with | Those of the bar around them are of any roundness too |
| Icons: border (`icon_border`, `icon_border_width`) | None (`none`) · the accent (`accent`) · a colour (`"#rrggbb"`); how wide, 0.02 to 0.14 of the background | A line that tells the icon from what is behind. Only with a background |
| Icons: outer glow (`icon_glow`) | 0 (none) to 1 | A neon sign, in the border's colour. Only with a border |
| Icons: size (`icon_scale`) | 0.6 to 1 of their place | More air between them, without another bar |
| Language (`language`) | Automatic (`auto`) · English (`en`) · Español (`es`) · Português (Brasil) (`pt-br`) · Català, Français, Deutsch, Italiano, Nederlands, Polski, Čeština, Русский, Українська, Türkçe, 日本語, 한국어, 简体中文, 繁體中文 (`ca fr de it nl pl cs ru uk tr ja ko zh-cn zh-tw`), from a list with their flags | A Windows in one language and a taste for another. Automatic is Windows' own, or the nearest to it, and English for one we don't speak. The dates go with it. The owner asked for it |
| Update channel (`update_channel`) | Stable · Nightly | Each version as it is made, or only those that are done. The owner asked for it |

Past the ceiling of ten: the owner asked for each monitor's own windows, what a bar that doesn't fit does, the accent, the bar's colour, those of Alt+Tab's and of Start's own, Win+Tab's, the windows' marks and clicks, the load's, the AI widget's, the status panel's, the icons' pack and look, the language and the updates' channel.

## Per look

| Look | Its own options | Fixed, because that is the look |
|---|---|---|
| **Windows 11** | Apps: centred · left (Windows 11 has it too) | Icon and bar size, rounded highlight, the line under open apps, centred Start, tray with Quick settings |
| **Windows 10** | none | Square, flat, accent line under open apps, Start at the left, wide tray, "show desktop" sliver |
| **Windows 8.1** | none | The bar in the accent, see-through and not blurred; a plate under open apps, Start at the left, "show desktop" zone |
| **Windows 7** | none | Aero glass, button with glow, the orb, classic tray, "show desktop" button |
| **Windows Vista** | none | 30 high, black glass, the orb out of its top; a button with a title for each window, small icons beside the orb, the time in one line |
| **Islands** | Glass: blur · liquid; its colour and how much of it | Separate pills, centred, floating, a pill grows into its panel |
| **Base** | none: it has all of Islands' | One bar of the same glass against its edge, 40 px high, square; the apps in the middle and the rest at its two ends, in the user's order; a panel comes out over its part |
| **macOS** | Whether the Dock's icons grow under the pointer (on), and how much (50 %, from 20 to 100): Bar and apps, "Dock" | Two bars on each monitor: a Dock (at the bottom or a side) with Start and the apps, and a menu bar at the top with all the rest. It reads what Islands and Base do, but what has one way there: a mark for each window, the names of the apps, the clock joined with the tray, the day by the time (always said), the calendar's place, and where Start's button is and opens. Start and the notifications "in the main pill" are in the Dock and with the clock. [MACOS.md](MACOS.md) |

In Windows' looks (10, 8.1, 7 and Vista) what is only of ours (Islands and Base) is not read, and is asleep in the settings window: the glass, its colour and how much of it (not even shown), the corners,
what a bar that doesn't fit does, all of the main pill (there is none: Windows' banners stay), the order of the parts, a mark for each window (its line says one or
several), the date (always there), where the calendar is (their clocks have their own), the clock joined with the tray (not even shown) and all of the Start menu's (its button opens a menu of its own whatever `start_menu` and its own options say).
The sound, the clock and the notifications open lumbak's own as Windows 10 had them (Windows 7's look has a volume, a clock and hidden icons of its own; the signs of the network and the
battery open theirs, the flag the notifications, and the orb a Start menu of two columns: [WINDOWS7.md](WINDOWS7.md); Vista's has the same in its own skin: [VISTA.md](VISTA.md); 8.1's has a volume,
a clock and a pane with six tiles of its own, which don't follow the tiles chosen for the quick settings; its Start is all of the screen, with the same pins as tiles: [WINDOWS81.md](WINDOWS81.md)). A page with nothing awake says why in a line.

v1's other templates (mac-dock, liquid, focus, code, studio, neon, synthwave, arena, stealth...) are not looks of v2
unless the owner names one. A new look is a new row here with at most two options.

## The ten controls of the picture

| v1 control | In v2 |
|---|---|
| Lock the bar | Kept (`lock_bar`), of the bar's parts: the apps are always dragged |
| Position (4 values) | Kept |
| Hide automatically | Kept |
| Shape (4 values, 2 disabled, a warning) | The look decides |
| Line after Start | The look decides |
| Open apps (4 values) | The look decides |
| Show desktop (3 values) | The look decides |
| Icon size (slider) | The look decides; Windows' display scale does the rest |
| Bar height (slider) | The look decides |
| Corners (slider) | The look decides |

Ten controls become two.

## Settings

The owner turned down one short page: with several looks, each with options of its own, it needs places to go. So:
one window, an app's, with its pages down the left side in groups: Personalization (Style, Colors and background, Icons), Taskbar (Bar and apps, Notifications, Clock and tray, Widgets), Menus (Start menu, Keyboard shortcuts), Artificial intelligence (AI accounts, Lumbi), System and Performance; and over them a box to search them all. Style is the look picker, a picture of each, with the corners and the font under it. No search, no previews to keep in step with the bar: changing an
option changes the bar behind the window at once. The ten-option count above was the owner's to raise, and they did: what
the main pill tells, which widgets there are, what the load and the AI widget show, what the clock says, how apps are marked and clicked, which Start menu opens. The sliders are theirs too:
the pills' corners, how much of its colour the bar has, and what is a matter of how much in the icons' look (the colour's strength, the background's corners, the border's width, the glow, the size). The order of the bar is arranged on the bar; System has the button that puts it back, and the language.

The naming rules of v1's `lumbak-ux` skill still hold when the texts are written: name the effect the user sees, use
Windows' own words, positive switches, no hint that repeats its label.

## Changed where it is, with no control

What is put in order by hand has no place in the settings: the order of the bar and of the pins, the tray's icons and
their drawer, the folders; and in the Start menu, by a right click, its own pins (`start_pins` in `state.toml`: the bar's until one
is changed there) and their folders (`start_folder_N` and `start_folders`, as the bar's `folder_N` and `folders`), those of Windows' own Start taken off it (`windows_start_off`; pinned there anew, they show again) and the apps that are not to be among the most used (`unlisted` in `started.toml`). To have one back in that list,
its line is taken out of the file: there is no button for it yet.
The Start menu's blocks (`start_blocks` in `settings.toml`: empty, it is as it comes) are arranged in the menu itself, with the pencil in its foot, as the quick
settings are: which there are, where, how big, the twenty templates (each brings its own width), and the way back to how it comes. How wide the menu is, in columns (`wide 18` in the same list), is there too, by
its sides; and as "Width" in Settings > Start menu, only once it has blocks. The user's own last one (`start_own`) is among the templates, to come back to. In Windows' looks it isn't read. The owner asked for it. What there is to do is written and ticked in its own block (`todo.toml`).
The chosen result told beside what is found has no option of its own: it is there where the menu is wide enough for both, so its width is the option.

## Not decided here

- Widgets: which others there will be. (The load, AI usage, the peripherals and the calls are the first.)
- Notifications: the panel is Windows' own, or lumbak's. (That one app's go together isn't an option, nor which are unfolded kept. An app
  is turned off in Windows' own settings, from the menu of one of its notifications: lumbak has no list of its own.) The pill tells of one that comes (`pill_notifications`), and can
  take the place of Windows' banners (`quiet_banners`, off by default; without the first it does nothing). (Start is lumbak's
  now, with those above. Alt+Tab too, which of the four.)
- Which languages come next (one from right to left needs the layout too), and who reviews them: of the seventeen only English and Spanish are. What one takes is in LANGUAGES.md.
- Whether v1's `settings.json` is read on the first run. With this list, only look, position, auto-hide and screens
  could be carried over.
