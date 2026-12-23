# Changelog

What changes for the people who use lumbak, newest first. A release's notes are the lines added here
since the release before it ([how](CONTRIBUTING.md#versions-and-releases)).

## 2026-12-23

### New

- **Open panels only on click.** One switch in Settings > Widgets makes every widget and tray icon open its panel when you click it, not when you pass over it. It stays open until you click again, click elsewhere or press Escape. Turn it off and each one goes back to its own way.
- **Islands, a new bar design.** Start, your apps, the tray and each widget sit on islands of their own. Click a widget and its island grows into its panel while the others make room. Pick it in Settings > Bar; go back to another design and your widgets are where you had them.
- **Three new Start menus.** Quick search, a box in the middle of the screen to type and go; Dashboard, your apps with the clock, the calendar, your folders and recent files; and Side panel, all your apps from A to Z down one side of the screen.
- **AI usage: 46 providers.** Plans, APIs and balances, with a search to find yours.
- **Sign in to AI providers from lumbak.** It opens the provider's page and, for those that need one, installs its command-line app.
- **Several accounts of the same AI provider.** Each row shows its account and plan, and you can switch account or sign out there.
- **Change the account Claude Code or Codex uses, in one click.** When one runs out, pick another in the AI usage panel, which shows how much of each is used, and it's the one used in the terminal, VS Code and the rest of your PC. Your settings, history and projects stay as they are.
- **Window previews inside folders.** Point at an open app in a folder's panel to see its windows, as on the bar.
- **Drag apps out of a folder.** In a folder that opens as a panel, drag an app onto the bar, into another folder, or to another place in the panel.
- **Battery of many more peripherals.** More mice, keyboards, headsets and controllers, including Sony, Nintendo, 8BitDo and HORI controllers over Bluetooth.

### Improved

- One peripheral that doesn't answer no longer delays the battery of the others.
- AI usage: limits have room for their full name, and the panel's two columns are filled evenly.
- Settings: editing a widget, a tray icon, an app icon or a folder shows only its own preview, and you can fold it away to leave more room on a small screen.
- Antigravity: limits are listed by group of models, and the newest Gemini models are no longer missing for some accounts.
- Window thumbnails look like the other panels and follow their opacity.
- Folders that open as a panel show a mark for each window of an app, and a click on the app in front goes on to its next window.
- Dropping an app on a folder that opens as a panel works however long you hold it there.
- Settings: every option has an icon, so it's quicker to find.
- Settings: an option that can't be changed says why in amber.
- Version numbers tell stable from preview: `0.5.0` is a stable release and `0.5.0-nightly.356` a preview of it.
- Signing in to an AI provider: a code from another page is explained instead of showing a technical error.

### Fixed

- Antigravity could go back to an earlier account about an hour after you switched.
- The bar no longer freezes while an app takes long to open (for example, when it updates itself first): its icon shows that it's loading.
- An app no longer stays marked as open in a folder after you close it from its preview.
