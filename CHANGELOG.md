# Changelog

What changes for the people who use lumbak, newest first. A release's notes are the lines added here
since the release before it ([how](CONTRIBUTING.md#versions-and-releases)).

## Unreleased

### New

- A macOS style, in Settings › Style, whole: a Dock with your apps and the recycle bin, where you can drop files, whose icons grow under the pointer and hop while an app starts, and a menu bar at the top with the app in front and its menus (File, Edit, View…), your widgets, the tray and the clock.
- In the macOS style, Start is a panel with your apps in groups, a magnifier opens a search in the middle of the screen, the quick settings are a control centre, and the clock opens the notifications with cards you choose. Alt+Tab, Win+Tab, the volume, new notifications and the settings window are as a Mac's too.
- Icon packs ready to use, in Settings › Icons: macOS, Windows 10, 8.1 and 7. Click one and it is downloaded and put on your apps in a moment. They are open sets by their own authors, and an app that isn't in one keeps its icon. Your own packs and icons can be SVG too.
- Matching icons, in Settings › Style: with the macOS and Windows styles, your apps get that system's icons too. With another style you have yours back.
- Write down what you have to do on a day from the month in the main pill's panel or the clock's: click the day, or the plus beside the month. The day opens over the month, which stays where it is.
- The Start menu's search finds lumbak's own settings too, and opens them right where they are.
- Hide the taskbar only when a window covers it: Settings › Bar and apps, Hide automatically, If covered. Each monitor goes by its own windows. (#24)
- Performance mode, in Settings › Performance: short and simple animations. Panels fade in whole and at once instead of growing, nothing moves by itself, and at rest lumbak gives back to Windows the memory it isn't using.
- Create a report for GitHub, in Settings › System: a text file with what failed, your PC and your options. It has no accounts nor pinned apps, you can read it first, and it is you who sends it.
- Take any part of the taskbar but the apps to another edge of the screen: the main pill, the tray, the clock or a widget, in the Windows looks too. Drag it towards an edge and it sticks there, then moves along it from place to place; its panel opens out of there. How many places there are is in Settings. Drag it back, or right click on it, to have it on the taskbar again.
- Drop one part on another at the edge of the screen and they are one piece; drag it out to have it apart. What you don't join never overlaps.
- A second bar: with something at the edge opposite the taskbar, point at it and choose “Make a bar at the top” (or at the bottom). It goes from end to end and maximized windows stop at it. Right click on it to remove it.
- Ctrl and a click on an open app of the taskbar mutes it, and the main pill says so. Once more and it is heard again, as loud as it was. (#25)
- Lock the mail with Windows Hello, from the gear of the mail: what opens your mailboxes is sealed on your PC until you show your face or your finger, or type your PIN. While it is locked no mail is read and no notifications of it come.
- With several mailboxes, each message says which one it came to, and you can see one alone.
- Which keyboard or input method you write with, beside the network's sign, if you have more than one. Click it to choose another. You can take it off the taskbar from the same list, or in Settings › Tray and panel. (#27)
- The size of the apps' buttons, in Settings › Bar and apps: normal, small or compact. Compact fits about twice as many apps. (#18)
- Choose the icon of Start in the Windows 10, 8.1, 7 and Vista styles too: dots, a circle, lumbak's or a picture of yours. (#18)
- The time in 12 or 24 hours, or as Windows has it: Settings › Clock. (#22)
- Pin a tile of the quick settings to the tray, from its menu: it is one click away.
- In the Windows 8.1 look, Start has the whole screen, and you make its tiles and its folders bigger by dragging their corner. A big folder shows its apps, and a click opens them from there.
- The charms bar of Windows 8: Win+C brings Search, Start, Devices and Settings in from the right edge. Turn it off in Settings › Keyboard shortcuts.
- In the Windows 10, 8.1, 7 and Vista looks, new notifications come as they did there: Windows 10's box by the clock, 8.1's in the top corner, and the balloons of 7 and Vista. Windows' own are hidden meanwhile.

- Run as administrator, Open file location and Properties for an app of the taskbar: the arrow beside its name in the menu of a right click, or a right click on the name, as in Windows. (#29)

### Improved

- The button that writes something down beside the month is a button that says so, Add, in your accent, and the box you write in says that it is one.
- The network, the volume, the battery and the keyboard's language can be put in any order on the taskbar, among your tray icons and the buttons you have pinned there: drag them. In the Islands and Base styles.
- The tray and the status panel have a page of their own in Settings, Tray and panel. It shows what is on the taskbar, what is behind the arrow and what is on the panel, Windows' own icons too: drag each one to where you want it, or take it off and put it back with a click. A right click on the tray takes you there.
- In Settings, the name of a button with no words comes sooner and goes along from one to the next, and the light no longer runs after the pointer as you scroll.
- In Settings, the pages of the taskbar go in the order of the taskbar itself, with the notifications last.
- Nothing on the screen waits for the disk any more when you change an option or move an icon.
- Lumbi, which was an alpha, is out for now, to come back when it does its job well. Its chats stay on your PC.
- lumbak is now under the GNU GPL v3, with credit required: you can use it, change it and share it, always with its source code and saying where it comes from. What was published before stays under MIT.
- On Windows 10 (since version 2004) the previews of your windows are live pictures, as on Windows 11. They were an empty card, and an icon in Win+Tab and Alt+Tab.
- The settings are better sorted: the corners and the font are with the style, Icons and Start menu go by parts, and Alt+Tab, Win+Tab and Win+C are together in Keyboard shortcuts.
- A folder of the Start menu opens beside its icon, not in the middle of the menu, so its apps are close to the pointer.
- Each time you take a part of the taskbar to move it, the edges of the screen where it can go light up.
- What's new, in a nightly, tells what changed since the one you had, and what is still in beta.
- A click on the calls widget takes you to the app of the call, with no panel in between. Its two buttons still mute the microphone and the sound.
- Going on where you left off after a restart is quicker and puts everything back: your apps open several at a time, each window of an app goes to its place, not only one, and so do those of the apps that Windows opened by itself.
- Alt+Tab, Win+Tab, the Start menu and every panel open and move quicker, and their corners are as round as you chose. Alt+Tab comes in nearly at its full size, and Win+Tab loses fewer frames as the windows fly to their places.
- On a laptop whose screen changes its refresh rate by itself, lumbak's animations ask Windows for the full rate while they last.
- The Start menu opens sooner, most of all the first time, and has the keyboard from the first moment.
- Win+S and Win+Q open lumbak's Start to search, when the Windows key opens it.
- A smaller program file.
- The panel of the AI usage goes by pages when it would be too tall, and opens again at the page you left it.
- With no notifications, the panel says so on a card, with Do not disturb and the rest at hand over it.
- The quick settings say that there are more tiles to add, as long as there are any.
- Notifications no longer open or move as the pointer goes over them. One with more to show has an arrow that opens it and closes it, and an app's stack unfolds with the newest ready to be answered.
- The small screens of the settings and of the welcome keep still, each with a soft light of your accent colour in another place.
- In lumbak's Win+Tab view, drag a window to another desktop at the foot, or to “New desktop”. You stay on the one you are on.
- Drop a program, a file or a folder on the Start button, or on the main pill if that opens Start, to pin it to the Start menu: also what isn't in the list of all programs. (#23)
- In the Windows looks, turn the wheel with an app in your hand to take it to another row of the taskbar. (#20)
- Sign out is with the other ways of leaving in the Start menu. (#25)

### Fixed

- With another shell than Explorer, the icons of your programs are by the clock, maximized windows stop at the taskbar, Store apps open, and chat and mail programs are told that they may show their notices.
- The list of hidden tray icons, and the light under the buttons of the panels, are as round as you chose in the settings. They were always fully round.
- The mouse wheel no longer changes the volume inside the panel that the main pill opens. Over the pill it does, as before.
- With many notifications, the mouse wheel goes through all of them, and a button under the last one says how many more there are. Before, only those that fit could be seen.
- A notification over a full-screen game no longer makes it stutter as it comes and goes. The game keeps the screen for itself, and the card looks the same.
- An icon by the clock whose program shows a window of its own when you rest the pointer on it shows it again, and those that only write their text then have it up to date. Before, nothing came out.
- On Windows 10, lumbak closed and started again on opening the Style, Start menu, Bar and apps or Keyboard shortcuts page of the settings, and Win+Tab could do the same. (#26)
- What you open from lumbak is no longer counted as part of it in Task Manager, which showed a game's memory as lumbak's.
- As Alt+Tab closed over a maximized window, the switcher could blink for an instant on some graphics cards.
- The 12-hour clock says AM or PM in every region: where Windows has no letters for them it showed the time alone. (#22)
- A folder left open when the Start menu closed showed an empty place the next time, and took two clicks to open.
- Press the Windows key and type at once, as fast as you like: lumbak's Start opens with all you typed, never Windows' own.
- A fault that could make the bar go away and come back, or end with an error, as you moved over it or opened its panels. If something does fail, its log now says what was open.
- Alt+Tab and Win+Tab over a game or program run as administrator, with control of administrator windows turned on: they are lumbak's there too. If you had it on already, turn it on again once in Settings, System.
- If Windows' own Alt+Tab ever comes in place of lumbak's, lumbak asks for the keys again at once.
- An app that came from the pins of Windows' taskbar opens on its own icon, not on another at the end. (#19)
- A folder you add to Start from Explorer's own menu is that folder in lumbak's Start, also when an app has the same name.

## 2.3.0

### New

- Put the Start button on the other side of your apps: drag it there, or choose it in Settings › Start menu. In Islands and Base.
- When several apps have something to play, the player shows a dot for each: turn the wheel over it, drag it sideways or click a dot to go to another, and its buttons are that one's. Its card takes the light of the cover.
- Lumbi does whole jobs on your PC: it opens an app on the monitor you say, finds what you asked for in it, writes and, before it sends anything, shows you the whole text and who it is for. It uses the mouse and the keyboard where you can see it, and stops the moment you click or press a key in another window. Moving the mouse doesn't stop it.
- You can follow each step in Lumbi's panel, with its plan first, and add something or change your mind while it works. With the panel shut, the bar says which step it is on.
- Keep Lumbi out of your way: minimize its panel, or click anywhere else, and it goes on from the bar. It never opens by itself: the bar says when it needs you or has answered.
- Lumbi remembers what it has done in the chat: after muting a tab, “unmute it” is that tab, not your PC.
- Lumbi's panel is a chat. You see what you typed and what it heard you say, as you say it, with its answers and, folded in a line, the steps of each job.
- The same chat goes on when you close the panel, change to your voice or restart your PC, and Lumbi knows what was said in it, until you press “New chat”. “Chats” has the ones before: open one to go on with it, or delete one or all.
- Your chats are kept on your PC. If you chose an AI, the chat you have open goes to it with each order.
- In Settings › Lumbi you can let it work without asking at each step. It always asks before sending, buying, deleting, installing or signing in, and it never pays nor writes a password.
- Edit your passwords where you see them: press the pencil on an entry, or E, change what you want and press Save. Names, users, passwords, codes, websites, notes, fields of your own, cards and identities, all in the same place. If you leave with something not saved, it asks first.
- Add a login, a card, an identity or a note with the + beside the search. If you searched for something you don't have, it starts with that name, and with a strong password ready to use.
- Put your passwords in order: favourites, folders you can create and rename, and the bin, with Undo. Nothing is ever deleted for good from lumbak.
- If an entry was changed on another device while you were editing it, nothing is overwritten: you see both and choose. And if there is no connection, what you wrote stays there to try again.
- Sign in to Bitwarden, or to your own Vaultwarden, with your company's account, such as Microsoft's (SSO): write your e-mail, sign in on your company's page in the browser, and then write your master password. lumbak goes to that page by itself if your company is set up for it, and if not you choose it.
- Talk with Lumbi: press its microphone once, or say “Hey Lumbi”, and the conversation stays open. It answers in writing, and aloud if you like, does things meanwhile, and you can cut in. Say “goodbye” to end it.
- With a Google, OpenAI or xAI key you talk with their own voice. With any other AI, Lumbi writes down what you say and, if you turn it on in its settings, a voice of Windows reads the answer.
- Settings › Lumbi says who hears you, where your voice goes and whether it costs, and lets you choose another. Lumbi asks before it sends your voice to anybody the first time.
- Lumbi hears you with your own PC: free, with no account, and your voice never leaves it. Download it once (35 MB) in Settings › Lumbi, “How it hears you”. The words show up while you speak, and it only takes memory while you talk.
- A button mutes the microphone without ending the conversation.
- The Windows Vista look: a low bar of black glass, the round Start button standing out of it, a button with its title for each window, the small icons beside Start, and Vista's Start menu, clock, previews and Alt + Tab. Choose it in Settings, under Style.
- Windows' own Start and search can rest while you use lumbak's: they give back the memory they hold, some 200 MB. Turn it on in Settings › Performance.
- Sign in to Antigravity from lumbak, in your browser, with several accounts if you like, each with its name: it needs Antigravity's official command line. The account Antigravity has on this PC isn't touched, and can still be added.
- lumbak speaks fourteen more languages: Catalan, French, German, Italian, Dutch, Polish, Czech, Russian, Ukrainian, Turkish, Japanese, Korean and Chinese, simplified and traditional. They are a first translation: tell us what sounds wrong. Lumbi still hears and answers orders in English and Spanish.
- With several monitors, new notifications come out only on the main one. Choose another, or all of them, in Settings › Notifications.

### Improved

- The search of the passwords finds words in any order, looks in your folders and the names of your fields too, says where it found it, and forgives one wrong letter.
- What you say to Lumbi is written down by your AI's own speech recognition, or by your PC. Windows' old one is left for its name and for short orders.
- If you close the passwords halfway through signing in, to look for a code or because the browser took over, they open again at the same step, with your server and your e-mail there. The Passwords button shows that you left it half done.
- An account that can't be opened with a master password says why, instead of only failing.
- lumbak looks for a new version each time it starts, and every few hours after that.
- Settings › System begins with the updates: whether lumbak is looking, downloading, up to date or has a new version ready, which now stands out in your accent colour, with what's new one click away.
- While a new version waits, there is a row to update in the quick settings, a dot on the settings button and on System, and a line in the taskbar's right-click menu, in every look. As before, nothing is updated until you say so.
- Lumbi lets you choose only the AIs you have connected. The others come last, each with the way to connect it, and if yours isn't connected any more, Lumbi says so and takes you there.
- Lumbi uses Antigravity with a sign-in of its own: press “Sign in with Google” in Settings › Lumbi, once, and Antigravity thinks for Lumbi from then on. The account your PC already has isn't touched, and Settings › AI accounts says which one it is.
- Gemini's command line is no longer among the AIs you can add: Google has moved its personal accounts to Antigravity. Gemini with a key is still there.
- Right-click an e-mail in the quick settings to open it, mark it as read or unread, archive it, delete it or go to its mailbox.
- Answer a notification with no click, in the notifications or the calendar: point at it, write, and press Enter. If you go to another one, it opens too, and what you had written in the first is still there.
- The small screens of the styles, in Settings and in the welcome, have a desktop that moves, and those of the menus a soft light of your accent colour.
- A folder of the Start menu opens as a card over it, with its name and big icons, and none of your pins moves. Click its name to change it, and anywhere outside to close it.

### Fixed

- An app opened from the taskbar or the Start menu starts in its own folder, as from Explorer: some games, such as Bannerlord, need it.
- The settings button of the notifications opens the page of the notifications, and not only the settings.
- Turning Lumbi on in its settings no longer leaves the page looking for your AIs until you leave it and come back.
- In Lumbi's panel, what you point at lights up; and in the list of chats, a mark and its words say which one is open.
- With a proxy in Windows whose list of exceptions had an address such as ::1, nothing of lumbak could reach the network: updates, the weather, the AIs. It goes out again.
- Going from one notification to the next no longer moves the list: the one you point at stays where it is, and those you were on fold once you leave.
- With two notifications of the same app, writing in one no longer keeps the other from opening.
- The title of the passwords is no longer cut when you unpin them while they are seen bigger, and their buttons are in their place from the start.
- The first of your AI accounts no longer has a hole between its buttons.
- After Lumbi answers you can go on typing: the box no longer loses the keyboard, nor what you wrote meanwhile.
- The arrows that go from one mail to another no longer leave a hole beside them when there is nowhere to go.

## 2.2.0

### New

- Your Bitwarden in the quick settings: search it, copy a user, a password or a code, make new passwords, and open it with your master password or with Windows Hello. It only reads: lumbak never changes your vault. The Passwords button is among those you can add to the panel, and Settings says when it locks by itself.
- The Passwords button has a small padlock: closed while your vaults are locked, and open once one is open.
- A right click on an entry of the passwords copies its user, its password, its code or any other thing it has, or opens its website.
- The passwords make what you need: a password as long as you like and of what you choose, a phrase of words, or a username, with how strong it is and each kind of character in its colour. What you chose is there the next time.
- The passwords can be seen bigger, with the arrow at the top right: your folders, organisations, favourites and kinds at the left, each with how many it has, the list in the middle, and the entry beside it.
- The passwords can be kept on the screen, with the pin at the top right: a card you drag where you like, that comes back there the next time, and still locks after its time.
- A task view of lumbak's own for Win+Tab: every window flies from where it is to its place, each on its monitor, and back when you choose one. Type to find a window, close it with its X or the middle button, and see all your desktops in small at the bottom, to go to one, close it or make another. If you prefer Windows' own, change it in the settings, under Alt + Tab.
- New mail tells of itself: a message that comes to one of your mailboxes is a notification with who it is from and what about, and stays in the list until you read it or put it away. Click it to open the message; mark it as read, archive it or delete it from its buttons. You can turn it off in Settings › Notifications.
- The code to sign in that comes in an e-mail is shown big on the bar as soon as it arrives, with a button to copy it. lumbak reads the text of that new message only to look for the code, and keeps nothing of it. You can turn it off in Settings › Notifications.
- An open message can be marked as read or unread, archived or moved to the bin without leaving the mail.
- You can have more than one account of each AI, each with a name of your own, such as Work. Claude's is the one Claude Code has on this PC, or another you sign in to in your browser. They have a page of their own in the settings, AI accounts, there with the AI usage widget off too, for the quick settings and Lumbi to use them.
- Eleven more templates for the Start menu, and each brings its own width: from a narrow column to one as wide as the screen lets it.
- The pinned apps of the Start menu can be put in order by dragging them.
- Folders of apps in the Start menu, in lumbak's own and in the Windows 10 and 8.1 ones: hold a pinned app over another for a moment. The folder opens in place, and its name and its apps are changed there too.
- Folders of apps in the Windows 10, 8.1 and 7 looks too: drop an app on another on the taskbar, and open, rename and undo the folder there as in lumbak's own looks.
- The apps you have pinned to Windows' taskbar come to lumbak's, in the same order: by themselves the first time you open lumbak, or with the button in Settings › Bar and apps. Nothing of what you have pinned here is lost.
- Files and folders can be pinned to the taskbar: drag them there, or right-click them in the search of the Start menu. A file can be pinned to Start too.
- Your configuration can be exported to a file and imported, on this PC or another, in Settings, under System: the options, what is pinned and the icons, never accounts or passwords. An import can be undone.
- Any button of the quick settings can have a keyboard shortcut that works from any program, such as Ctrl+Alt+M for the mail: right-click the button, or click it while you edit the panel, and press the keys.
- The icons of the notification area can be hidden for good: press the pencil at the top of the arrow's panel and click those you don't want to see. They are gone from there and from the bar, until you bring them back the same way.
- How blurred what is behind the bar and its panels looks can be chosen, in Settings, under Colors.

### Improved

- Claude's usage is now asked of Claude Code itself: lumbak no longer reads its sign-in. It needs Claude Code 2.1.169 or newer, or Claude's desktop app.
- The wheel over the main pill turns the volume of the app that plays what it says, and the pill stays as long as it was.
- A right click between the pills of the taskbar opens the taskbar's menu, not the desktop's.
- An app that leaves the taskbar shrinks away.
- New mail comes with the mark of its provider, such as Gmail, Outlook, iCloud or Yahoo, on the bar and in the notifications, and each mailbox has its own in the list of mailboxes. One of another domain has an envelope.
- What you keep on the screen with the pin, such as the big music player, leaves the bar in one clean movement and goes back pressed together into its pill.
- The page of colors in the settings is in parts: background, color, and shape and font.
- Editing the Start menu has the templates always in sight, beside the blocks to add, which are square and in one row with pages. Undo shows only when there is something to undo, also with Ctrl+Z, and still works after you have left the edition.
- A day of the calendar with something on it says what when you rest the pointer on it.
- With the clock and the tray joined, you can still choose whether the calendar is in the main pill or with the clock.
- Editing the quick settings keeps the sliders in their place, has the theme at hand next to Done, and shows the buttons to add in one row, with pages you turn with the wheel.
- What is longer than its place fades softly at the edge, instead of being cut: in the quick settings (the mail, the sound, the notes), the Start menu and the settings.
- E-mails whose lines were cut by whoever sent them are shown in whole paragraphs.
- Editing the Start menu looks like editing the quick settings: the blocks to add are boxes with their icon, and the templates turn one by one and show on the menu at once.
- With liquid glass, notifications, panels and Alt + Tab open and close smoothly on fast monitors.
- Liquid glass is clearer: what is behind it is seen bent and with its colours parted all the way to a thin line of light, where there was a flat grey band over light windows.
- The color picker turns the pointer into a cross and shows, beside it, the pixels around enlarged and the code of the one you point at. The arrow keys move it pixel by pixel, and Esc leaves it.
- The buttons with only an icon say what they are for when you rest on them, also in the quick settings, the mail and the Start menu.
- Clicking an app whose preview is out leaves the preview there, instead of putting the app's name in its place, and the preview shows the whole window when it comes back from being minimized.
- lumbak's own notifications (a timer, a reminder, a colour copied) show its logo.
- In the list of notifications, a card opens almost at once when you point at it, and only that one. Those of one app are a small stack, with how many there are and an arrow on the card itself.
- Codes to sign in are found in many more notifications, in English, Spanish and Portuguese, and fewer numbers that aren't one are taken for a code. A code comes before other notifications, stays for 30 seconds, and leaves once you have copied it.
- A code copied from a notification stays out of Windows' clipboard history and of your other PCs, and is cleared from the clipboard after 30 seconds.

### Fixed

- A panel opened and closed in a hurry turns around from where it is, without a jump, also with the PC busy.
- The words over the volume on the bar follow the wheel as you turn it, instead of staying at the level it had.
- In a narrow music block of the Start menu, the times no longer run into the buttons.
- What a page calls its video can be a whole post, with several lines (on X, for one): it is now one line in the main pill, the player and the previews.
- With liquid glass, menus, panels and notifications keep their edge and their shadow as they close, instead of losing them at once.
- Moving the mouse fast over the notifications no longer leaves several open, nor makes them jump.
- With several monitors, liquid glass shows the wallpaper behind it as it is, no longer stretched.

## 2.1.1

### Improved

- lumbak uses less memory: what a panel, a menu or the settings needed goes back to Windows a few seconds after they close, instead of staying with lumbak for the rest of the day.
- Lumbi's eyes follow your pointer as it moves, on the taskbar and in what is new, instead of waiting for it to stop.
- Pinning the big player to the screen, and putting it back, is a quick fade like that of any panel, with no drop and no trip across the screen.
- The guard that brings Windows' taskbar back if lumbak fails now runs under lumbak, instead of as a program of its own.

## 2.1.0

### New

- The Start menu finds your files and folders too, as you type, with the folder each one is in. It asks the index Windows keeps, so there is nothing else running.
- It also finds the settings inside each page of Windows' settings (“Add or remove programs”, “Change the pointer speed”), and those of the Control Panel and Windows Security, not only whole pages.
- As you search in the Start menu, the chosen result is told beside the list: its icon big, where it is, and what you can do with it, such as open its location, pin it or run it as administrator. Tab or the right arrow goes there. The menu has to be wide enough: from its own button it is, and in the main pill once it has blocks.
- Type > before your words in the Start menu to look for them inside your files.
- Right-click a file or a folder in the Start menu (or press the menu key) to open it with another program, open its location, copy it or its path, or see its properties. A program found this way can be run as administrator or pinned, and a folder pinned to Start.
- Add your own folders to the search, or a whole drive: lumbak keeps a list of what is in them, always up to date and out of memory. Choose there too which folders are never searched, whether hidden files are found, and whether Windows' index is used: Settings > Start menu > Search.
- New widget, Lumbi (alpha: it can get things wrong, above all by voice): tell your PC what to do, in English or Spanish. Type it, click the microphone and say it, or turn on “Hey Lumbi” to call it at any time. What it hears stays on your PC. Open or close an app, the volume, the music, the brightness, Wi-Fi, a timer, a search. Esc or Stop ends it at once.
- Lumbi can also use your AI for what it doesn't know by itself: Claude, Codex, Antigravity, OpenCode and others with the plan you have, by their own program; OpenAI, Anthropic, Gemini, OpenRouter and more with a key; or Ollama and LM Studio on your PC. You choose which, and its model, in Settings › Lumbi. It asks before anything that matters. If you let it, it can see the window in front and use it for you: touch the mouse or the keyboard and it pauses.
- Lumbi is alive on the taskbar: its eyes follow your pointer, it blinks, dozes off when nobody is there, and has a move for thinking, working, asking and finishing. A red light on it shows that the microphone is open.
- When Lumbi uses your PC you see where: its own pointer comes out of the taskbar, goes to what it is about to click or type in, and goes back when it is done.
- Lumbi has its own page in Settings: how you call it, its microphone and its AI.
- Choose how much effort Lumbi's AI puts in, beside its model, and which microphone Lumbi hears you by: Settings › Lumbi.
- Turn “Hey Lumbi” on and off from Lumbi's own panel, or by right-clicking Lumbi. Off, the microphone closes at once.
- Ask Lumbi “what can you do?” and it tells you, with examples.
- Each value of the system widget can be on the bar, or only in the panel a click opens.
- Choose the background color of the taskbar, its panels and its menus, and how much shows through: Settings > Colors.
- Move each pill to the left, the middle or the right of the taskbar by dragging it, at any time. To keep them where they are, right-click the taskbar and choose Lock the taskbar (also in Settings > Bar and apps).
- The Start menu in the main pill can open in the middle of the screen too: it comes out of the pill, which stays where it is, joined to it. Settings > Start menu > Where it opens.
- The Start button can have any picture of your PC, and any colour: Settings > Start menu.
- Right-click the recycle bin, in the Start menu or on the taskbar, to empty it.
- The network, Bluetooth, sound and power of the quick settings open inside the same panel, each with its own page, in cards, and an arrow to go back. Esc, Backspace and the mouse's back button go back too.
- A volume mixer in the quick settings: a slider for each app, under the outputs in Sound.
- A calculator in the quick settings: click its keys or type, and the result is there as you go. Enter for the answer, Ctrl + C to copy it. Add its button with the pencil or in Settings > Clock and tray.
- A calendar in the quick settings: the month with a dot under each day that has something, what there is on the day you choose, and your to-do list. Write what you have as you would say it (“Dentist tomorrow 15:00”) and it goes to its day, with a reminder if you want one. The reminders of your notes show there too. Add it with the pencil of the quick settings, or click any day of any month in lumbak.
- Every month in lumbak marks the days that have something, with the weekends a bit dimmer.
- Notes in the quick settings: notebooks, a search in all of them, checklists that show how much is done, and "Remind me", which brings a card out of the main pill when it is time. They are saved as you write, on your PC only, and a deleted one can be undone for a few seconds. Add its button with the pencil or in Settings > Clock and tray.
- System, AI usage and Peripherals can be buttons of the quick settings: each opens that widget's panel, also with the widget off the taskbar. Add them with the pencil or in Settings > Clock and tray.
- Antigravity in the AI usage widget: the 5-hour and weekly limits of Gemini and of Claude/GPT, with the sign-in Antigravity keeps on your PC. It lasts an hour: open Antigravity to renew it.
- Your mail in the quick settings: the last messages of all your mailboxes, by day, and how many are unread. Gmail, iCloud, Yahoo and others, or your own domain; Outlook can't be added yet. Click a message to read its text right there, with the next and the previous one at hand and a key to open the mailbox in the browser. lumbak only reads: it marks nothing as read, loads no pictures and opens no links of a message, and the password stays in Windows. Add the Mail button with the pencil.
- Themes for the quick settings: ten of them besides lumbak's own, each with its colors and its own way to place the buttons and the sliders: a starry night, a forest, a sunset, neon in the rain… Pick one in the panel itself, with its pencil: go from one to the next, and change its color and how dark it is.
- Edit the quick settings in place: the pencil lets you add, remove and drag the buttons.
- Any button of the quick settings can be wide or small: with the pencil, drag it up among the wide ones or down among the small, or use the arrows of its row in Settings > Clock and tray. A wide one also says something of use under its name, more or less by the room it has: how busy the PC is, what is left of your AI plans, your peripherals' batteries, the network's signal, unread messages, the next reminder…
- Apps show their unread messages on the taskbar, how far a download or a copy has got, and light up in orange when they need you, in each look's own way.
- Build your own Start menu: its pencil turns it into blocks (your pins, the calendar, music, the volume mixer, a timer, a to-do list, system load and more) to add, drag and resize.
- Templates for the Start menu, each with a small picture: My day, Work, Focus, Leisure, My PC, Development and more. Press the menu's pencil, then Templates. The one you make by hand is kept as Mine.
- Make the Start menu of blocks wider or narrower: press its pencil and drag its side, or set the width in Settings > Start menu. Each width remembers how you arranged it.
- New widget, Calls: during a call it shows the app and keys to mute your microphone or the sound, and how long it has lasted when you point at it. In Discord the keys are Discord's own mute and deafen, and its icon has a green ring while you speak; the call ends here as soon as it does there, and muting or deafening in Discord shows here at once. When someone calls, answer or decline from the bar. Turn it on in Settings > Widgets.
- Click the music in the main pill's panel for a big player: its cover, the time left, shuffle and repeat, the app's own volume and where the sound goes. Each button says what it does when you point at it.
- Like the song from the main pill's panel and the big player: a heart beside previous, play and next.
- The buttons that apps put under their preview are there, as in Windows: like and skip in Spotify, or camera, mute and hang up in Discord, beside the app's volume.
- The song's lyrics in that player, line by line as it is sung; click a line to go there. They come from LRCLIB, which gets the title, artist and length only while you look at them.
- **Pin the big player to the screen**: the button in its top right corner lifts it off the taskbar like a drop of water. It stays on top while you do other things, so you can follow the lyrics or change songs; drag it wherever you like, on any monitor. The same button puts it back.
- Alt + Tab has a new look, Carousel: your windows in depth, the chosen one big in front and the others behind it at its sides. Choose it in Settings > Alt + Tab.
- A notification grows out of the main pill as a card, with its buttons, a box to reply and a ring around its X that shows how long it stays. A call stays until it is answered.
- Notifications over full-screen apps: only the card comes up, in the middle of the edge the taskbar is at, and goes by itself. Point at it and the taskbar comes too. None comes while you have Do not disturb on. To turn the cards off: Settings > Taskbar > Main pill.
- A sign-in code in a notification is shown big: one click copies it.
- Turn the wheel over an app on the taskbar and the main pill shows its volume. In the Start menu's volume mixer, it changes the app under the pointer.
- After Windows restarts, the main pill can offer to open again the apps you had open, each window where it was. Off to begin with: Settings > System > When the PC starts. Only which apps and where their windows were is saved, on this PC.
- Work with the windows of programs opened as administrator: minimize, open and close them from the bar, and use the Windows key over them. Turn it on in Settings > System; Windows asks you once. The first time something can't be done because of it, lumbak tells you.
- The notifications can leave the main pill: for a pill of their own, there only while there are any, or for the clock (Settings > Notifications).
- The system widget's panel, and its block in the Start menu, say how hot the graphics card and the SSDs are, in °C or in °F as your region does. It turns amber when the part itself says that it is too much. Not the processor: Windows doesn't tell it to an app without administrator rights.
- Join the clock and the tray in one pill (Settings > Clock and tray): one click opens the quick settings with the calendar under them. The calendar folds to a line with today's date, and stays as you leave it: in the clock's own panel too.
- Do not disturb from the notifications: the moon over them turns it on and off, the same as the quick settings' button.
- Right-click a notification to turn off all the ones from that app, to open Windows' notification settings, or to clear it. Turned off by mistake? Undo is right there.
- The notifications of one app are now together, with the newest in front. Click "+3 notifications" to see the rest, and again in the same place to fold them.
- See at a glance that you have notifications: the icons of the last two apps and how many there are, at the end of the main pill, in their own pill or beside the time. The number turns gray once you have seen them.
- Two more blocks for the Start menu: Folders (Desktop, Documents, Downloads and the rest) and Recent files, the last ones you opened and when. The menu's pencil adds them.
- Search the settings: type in the box over the pages (or just start typing) and one click takes you to the option, lit up in its page.
- Restart lumbak with one click: Settings > System.
- This window: what stands out of each version, once, after it is installed, and all that changed. Again in Settings > System > What's new.

### Improved

- The liquid look opens its menus and panels smoothly, also a big Start menu, and uses less of the processor.
- The pills are narrower: less empty room at their ends. So are the panels at their foot: they no longer leave a strip as high as the pill they grew from.
- The pages of the quick settings have a soft light of your accent color in their first card.
- lumbak is written in a new font, Inter, clearer and more modern. To go back to Windows' own: Settings > Colors > Font.
- The settings are easier to find your way in: notifications, and the clock with the tray, have pages of their own, colors are together, and each option is where you would look for it.
- Updates are only installed when you say so: the main pill tells you once that there is a new version, with Update and Later, and the button stays in Settings > System.
- The taskbar is away for far less time while it updates.
- If an option makes lumbak fail on your PC, it is undone by itself, the taskbar comes back, and it tells you.
- Lumbi's box works like any other: select with the mouse or with Shift, and copy, cut and paste. Its answer has a key to copy it; Ctrl + C with nothing selected does the same.
- When a notification shrinks into the pill, or grows out of it, its picture, title and text travel to their new place instead of vanishing and showing up again.
- The welcome tour and the move from your old bar are far more animated. Lumbak looks at your pointer, reacts to what you choose and to a click, dozes off if you leave it alone, and jumps onto your taskbar at the end. You can skip straight to the offer to bring your settings.
- The main pill opens up as the pinned player comes back into it, and draws in as it leaves.
- Joining the clock and the tray (Settings > Clock and tray) runs the two pills together like drops of water, and separating them stretches the pill until it parts in two.
- The song on the main pill takes one line, the artist beside the title, with simpler waves in the color of its cover.
- Each notification has a soft tint of its app's color.
- The notifications look like a phone's: bigger cards with the app's icon and when each one came, and over them the day, how many there are and buttons to clear them, open their settings and turn on Do not disturb. Rest the pointer on one and it opens by itself, with all of its text, its buttons and the box to reply; it folds again as you leave.
- **Alt + Tab** is smoother with liquid glass, above all the carousel, and only the window you are on shows its X.
- Liquid glass is much lighter: Windows alone draws it, without the graphics card's driver in lumbak. Its panels close without a bright frame.
- Liquid glass glows with what is behind it: its edge splits the colors, like real glass, and lights up with them. It can also shine where you point: Settings > Colors > Light that follows the mouse.
- The icons' background takes any color, as their border does.
- The calendar can open from the clock instead of the main pill (Settings > Clock and tray).
- Turn the wheel over an app whose previews are open to change its volume, as over the previews themselves. The main pill shows the level.
- The taskbar stays still while you turn an app's volume: the main pill keeps its width, and the wheel stays on that app until you stop.
- Drag a file over an app with several windows to see their previews, and over one of those to bring that window.
- A notification on the main pill stays while the pointer is on it.
- An app you open from the taskbar shows a ring over its icon until its window comes.
- A click on an app with several windows always goes to the next one.
- Pausing a timer and changing an option in Settings fade only what changes, without a blink.
- Settings explains each option in plainer words.
- Alt + the key above Tab is no longer taken: it is yours again.
- Apps that don't set a badge, or not always, as Discord, have one too: how many of their notifications came since you last opened them.
- Lumbi goes on with its panel shut, and says beside it on the taskbar what it is doing: listening, thinking, or the step it is at. Called by voice, its panel opens only if it asks something or has more to tell. Esc still stops it.

### Fixed

- The taskbar no longer disappears for good: it is not closed by programs that close everything to free memory, nor by installers, it starts again if it ever stops answering, and it goes on trying if it fails.
- The tray icons no longer go missing when lumbak restarts after a failure, nor when Windows is slow to start.
- Joining the clock and the tray no longer takes the taskbar down on PCs that can't show its effect.
- With Windows' animations turned off, joining or parting the clock and the tray no longer leaves the taskbar, or that pill, empty.
- With a Start menu of blocks in the main pill, the buttons of the notifications, the calendar and the player light up under the pointer again.
- The light under the calendar's month is as long as its name.
- What you are writing in a notification is no longer lost when the same person sends another message: the message changes, and your answer stays.
- The taskbar comes back by itself when a monitor that was off or unplugged returns.
- What is new shows as soon as lumbak updates, before anything else, also with something full screen on another monitor.
- Going from the panel of one widget to another's no longer leaves their buttons on top of each other.
- Lumbi no longer stops Antigravity and other AI programs just for asking to use a tool of their own: it says no, and they go on with Lumbi's. When something fails, it says what to do next.
- The settings window no longer flashes on an HDR monitor as it closes.
- With the pointer on a notification, only that monitor shows it big. The others tell of it in their pill, and show it again when you leave it.
- The big player no longer flickers as it goes back into the taskbar.
- A game that changes the resolution no longer closes the taskbar. And if anything ever does, it comes back by itself in a few seconds.
- lumbak and its panels are always over your windows: after a full-screen game they could stay behind them.
- The volume shows once: Windows' own icon no longer comes in among the tray's, and its sign no longer comes up over the main pill when you use the volume keys.
- The buttons Spotify puts under its preview show their pictures, and its like is a heart.
- A quick press on Discord's mute and deafen buttons is never lost.
- The lyrics fade evenly at both ends on a screen with HDR.
- The Start menu closes with its animation instead of vanishing.
- A second click on the same spot always closes the panel the first one opened. It could land on a button of that panel instead.
- Lumbi's name no longer comes up over its own open panel.
- With the clock and the tray joined, the notifications can be with the clock too: their icons are beside the time, and a click on them, or Win + N, opens them.

## 2026-12-27

### New

- **lumbak 2**: rebuilt from scratch. It is one small file, uses about half the memory, starts at once, and everything in it moves smoothly.
- **Looks**: Islands (floating pills), Base (one bar against the edge), and Windows 10, 8.1 and 7, each with its own Start menu, tray and panels. Glass or liquid glass.
- **The main pill** shows what's playing with its cover, your notifications (reply from there) and the calendar. Win + N opens it, and Win + A the quick settings.
- **Alt + Tab**: live pictures, icons or a list. Type to find a window; Delete or its X closes it.
- **Widgets**: system load, AI usage, and your peripherals' battery.

### Improved

- lumbak updates itself to this version and offers to bring your settings and pins over. What you don't bring is not kept.
- Some designs, widgets and options of the version before are not in this one yet.

## 2026-12-25

### New

- **Real glass**: the bar shows the windows that are behind it, blurred as much as you like, instead of a picture of the wallpaper. The blur needs Windows 11; on Windows 10 it's still the wallpaper's.
- **Liquid effect**: the bar's edges bend what's behind and catch the light, like a drop. It comes with the Liquid Glass style and template, and any other can have it in Settings > Appearance > Adjust this style.

### Improved

- lumbak uses **about a third of the processor it did** when nothing happens, and much less while windows move behind the glass or the player's waves dance to your music.
- **Menus, Start, folders, previews and panels** open and close more smoothly, and menus and previews now fade out instead of vanishing. With Windows' animation effects off, they open at once.
- **Alt + Tab, Start, the notifications and the widgets' panels** move at your display's full rate until they arrive, and until they're gone: some stopped halfway and finished in jumps.
- The magnifier answers the pointer sooner, a bar that hides by itself comes back landing softly, and Start scrolls evenly even when the PC is busy.
- The **liquid effect** now really bends what's behind the bar, like a thick piece of glass: the edges mirror and stretch it, with a hint of color. The white line around is gone, and so is its frost, unless you add some.
- On a small screen, a bar with bubbles that don't fit moves as a whole: turn the wheel over it, or click the end that's cut off. What runs past the edge fades out.
- Tray icons take the middle click, and the apps that show a panel of their own when you point at their icon can do it.

### Fixed

- Windows shuts down, restarts and signs out without waiting for lumbak: it no longer says that lumbak prevents it.
- With the liquid effect on, windows behind the bar no longer blink, and the rest of the screen moves as smoothly as without it.
- When Windows leaves the bar behind another window, it comes back to the front by itself, and Start and Alt + Tab no longer open behind the apps.
- lumbak's Alt + Tab no longer turns on Windows' Do not disturb while it's open: Windows took the dimmed screen for a full-screen app.
- The tray icons of apps that add theirs only once, such as NVIDIA's, are still there after lumbak updates or restarts.
- An app's progress no longer shows up as a red number over its icon.
- Programs and scripts that ask the taskbar for something, such as minimizing every window or opening Run, get it.

## 2026-12-24

### New

- **Shift + Enter in lumbak's Start menus** opens the app as administrator.

### Improved

- Win + 1, Win + 2... can be turned off in Settings > Taskbar > Keyboard: they go back to opening what's pinned to the Windows taskbar.
- Start opens with its icons already there. lumbak gets them ready in the background when it starts, so the first time is as quick as the rest.
- Start's icons are sharp when the bar's are small, most of all in the full screen one.
- Templates: fewer and better, 37 instead of 79. The ones that only changed the color are gone. macOS, Liquid glass, KDE, Studio, Arena and Dracula are new designs, and most of the others are cleaner, without the shine along the top.
- Windows 11, design and template: the tray and the clock are at the right end of the bar, with your apps still in the middle, as in Windows.

### Fixed

- The Windows key opens lumbak's Start, not Windows', while an app running as administrator is in front, on the latest Windows 11 too.
- On a light bar, the tray's icons are dark instead of white, so they can be seen.

## 2026-12-23

### New

- **Your own Alt + Tab.** Turn it on in Settings > Alt + Tab: live thumbnails, big icons or a list, in the size you like. Type to find a window without letting go of Alt, close one with Delete, or use Alt and the key above Tab to go only through the windows of one app. The keys are written along its bottom; you can hide them. It appears in the center, at the top or at the bottom of the screen; with the Islands design it pours out of the island with your apps, as Start does.
- **Open panels only on click.** One switch in Settings > Widgets makes every widget and tray icon open its panel when you click it, not when you pass over it. It stays open until you click again, click elsewhere or press Escape. Turn it off and each one goes back to its own way.
- **Islands, a new bar design.** Start, your apps, the tray and each widget sit on islands of their own. Click a widget and its island grows into its panel while the others make room. Pick it in Settings > Taskbar; go back to another design and your widgets are where you had them. Settings > Templates has two ready-made ones.
- **Move things on the bar by dragging them.** There's no arranging mode any more: press a widget or an island, drag it, and the bar shows where it will go. Drop it on another to group them. To keep everything in place, right-click the bar and choose Lock the bar.
- **Start pours out of its island.** In Islands, lumbak's Start menus rise from the island their button is on and stay joined to it, while the rest of the bar stays where it is. So do Search and the Dashboard.
- **A date and time panel worth opening.** The time in big, the whole date and a calendar you can turn month by month, with the wheel too. Press a day to see how far it is and its week.
- **Thinner bars.** Settings > Taskbar > Bar height now goes below what the icons need, and in a thin bar the widgets put what they say on one line.
- **Three new Start menus.** Quick search, a box in the middle of the screen to type and go; Dashboard, your apps with the clock, the calendar, your folders and recent files; and Side panel, all your apps from A to Z down one side of the screen.
- **A Start menu you put together: Blocks.** Your pinned apps, the most used, recent files, folders and the panels of your widgets, each in a block. Press the pencil to pick one of six templates, or drag the blocks where you want, pull a corner to resize them, take them out or add others; what's inside fills the block. Pick it in Settings > Start.
- **See what's new in motion.** This update opens with a presentation of its own: the Islands, the Start menus, Alt + Tab and the templates at work over your wallpaper. Play it again from Settings > General > What's new.
- **AI usage: 46 providers.** Plans, APIs and balances, with a search to find yours.
- **Sign in to AI providers from lumbak.** It opens the provider's page and, for those that need one, installs its command-line app.
- **Several accounts of the same AI provider.** Each row shows its account and plan, and you can switch account or sign out there.
- **Change the account Claude Code or Codex uses, in one click.** When one runs out, pick another in the AI usage panel, which shows how much of each is used, and it's the one used in the terminal, VS Code and the rest of your PC. Your settings, history and projects stay as they are.
- **Window previews inside folders.** Point at an open app in a folder's panel to see its windows, as on the bar.
- **Drag apps out of a folder.** In a folder that opens as a panel, drag an app onto the bar, into another folder, or to another place in the panel.
- **The bar can hide by itself.** Settings > Taskbar > Automatically hide the bar: it leaves the screen when you leave it, and comes back when you take the pointer to its edge. It can come over full screen apps too, such as a video or the browser with F11.
- **Win + 1, Win + 2...** open the first app on lumbak's bar, the second, and so on, up to Win + 0 for the tenth. Until now they opened what was pinned to the Windows taskbar.
- **Battery of many more peripherals.** More mice, keyboards, headsets and controllers, including Sony, Nintendo, 8BitDo and HORI controllers over Bluetooth.

### Improved

- Islands: an island melts into its panel and springs open, instead of the panel appearing above it. One wider than its panel shrinks to it, and a click where the island was closes it.
- AI usage panel: each limit says how much is left, whether you're on track or when it runs out, and when it resets. Pick bars or big rings; the options that only added noise are gone.
- Islands: the notifications panel, folders, the hidden icons and the panels of the tray's icons rise from the island you click and stay joined to it, as Start does.
- Islands: Start, Alt + Tab and every panel that rises from an island move at the full rate of fast displays (144 Hz, 240 Hz).
- Moving things on the bar: the bar makes room as you drag, as if you had dropped it there, and what you're holding floats beside the bar so it never covers anything.
- Every widget and the tray use the same size of text and icons by default, whatever the bar's height. Sizes you set yourself stay.
- Islands: Show desktop by itself is just its line, without an island behind it.
- AI usage and System draw their rings the same size on the bar.
- Window thumbnails stand clear of the bar at any height, so moving up a little no longer lands on them.
- AI usage: a one-line format, with a small ring and the percentage of each provider.
- System: on one line, each name goes beside its ring or graph. CPU usage per core can be small rings, bars, dots or columns, or the busiest core's number or history.
- Islands and the bar's glass fill their whole shape on screens scaled to 125 % or 150 %.
- Islands: the bar shapes that don't go with the design (full width and edge to edge) can't be picked while it's on, instead of turning it off.
- With the bar on top, the dots of the open apps are under their icons.
- Quick search keeps its size while you type.
- Every widget keeps its text and icons inside the bar at any height, on one line when it's thin.
- Taking a widget off the bar shrinks it away while the others close the gap.
- Settings: Widgets is now under Personalization, and Notifications and Alt + Tab under System, as in Windows.
- System: Style per metric lists only the metrics you give a style of their own; add them one by one.
- AI usage: percentage used or remaining is now one choice for all your providers.
- Editing a widget in Islands shows it on the bar, and its panel only while you're in the Panel tab.
- Settings: Line after Start is now with the bar's options.
- One peripheral that doesn't answer no longer delays the battery of the others.
- AI usage: limits have room for their full name, and the panel's two columns are filled evenly.
- Settings: editing a widget, a tray icon, an app icon or a folder shows only its own preview, and you can fold it away to leave more room on a small screen.
- Antigravity: limits are listed by group of models, and the newest Gemini models are no longer missing for some accounts.
- Window thumbnails look like the other panels and follow their opacity.
- Folders that open as a panel show a mark for each window of an app, and a click on the app in front goes on to its next window.
- Dropping an app on a folder that opens as a panel works however long you hold it there.
- Win + N opens lumbak's notifications panel, when that's the one you use, instead of Windows'.
- Four bar designs instead of five: Bar (attached to the edge), Dock, Minimal and Islands. The two attached ones were nearly the same.
- A row of options that doesn't fit whole, as in the bar's widget editor, is now a list to pick from.
- Start and the notifications panel open again if you click while they're still closing.
- Optimizer: when you use lumbak's Start and notifications, Windows' own are put to sleep, without taking RAM or CPU. They wake up by themselves if something opens them.
- The music waves and the rings on the bar take less CPU, and look the same.
- Settings: every option has an icon, so it's quicker to find.
- Settings: an option that can't be changed says why in amber.
- Version numbers tell stable from preview: `0.5.0` is a stable release and `0.5.0-nightly.356` a preview of it.
- Signing in to an AI provider: a code from another page is explained instead of showing a technical error.

### Fixed

- After signing in, lumbak waits until the desktop is there before it takes the taskbar's place, and starts Explorer if it isn't running. On some PCs the screen stayed black with only the bar on it.
- An open menu no longer stays where the bar was when you move the bar to another edge.
- Antigravity could go back to an earlier account about an hour after you switched.
- The bar no longer freezes while an app takes long to open (for example, when it updates itself first): its icon shows that it's loading.
- The hidden icons close when you open another panel, such as the sound's, instead of staying behind it.
- Islands: a click anywhere on an island with a single icon, such as the bell alone, counts, not only one on the icon.
- An app no longer stays marked as open in a folder after you close it from its preview.
- Icons in the notification area, Steam's above all, no longer go and come back: lumbak was asking every app for its icon again and again.
- Islands: a panel going back into its island no longer leaves a square outline around it.
- lumbak's Start always takes what you type. Sometimes it opened without the keyboard, and clicking its search box did nothing.
- The wheel and the scroll bar no longer stop working in the widget editor after a screenshot or another shortcut.
