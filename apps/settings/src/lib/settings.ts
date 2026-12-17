// Settings live in %APPDATA%\lumbak\settings.json: the Settings process reads and writes it
// (fetchSettings / saveSettings, through Tauri commands) and the native dock follows it live.
import { invoke } from "@tauri-apps/api/core";
import { STYLES, type Glass, type StyleName } from "./glass";

import type { WidgetInstance } from "./widgets/types";
import type { StartIcon } from "./start-icons";
import { errorText, newWidget, optionErrors, widgetDef } from "./widgets";

export type Settings = {
  style: StyleName | "custom";
  glass: Glass;
  iconSize: number; // px
  /** The bar's thickness (a vertical bar's width), px: 0 (or less than the icons need) is as thick
   *  as its icons need. Thicker, icons and widgets keep their size, centred (the dock's `bar_size`). */
  barSize: number;
  magnify: boolean;
  magnifyScale: number; // 1.2 – 2
  position: "bottom" | "top" | "left" | "right";
  fullWidth: boolean;
  /** Where the main bar sits (Windows' taskbar alignment). Full width / attached bar: "left" puts
   *  Start and apps at the left edge, the tray at the right ("right" is centred). Spread: next to the
   *  bubbles at that edge instead of centred (the dock's "Organizar la barra" moves it). */
  align: "center" | "left" | "right";
  floating: boolean; // a gap around the bar; off: flush with the screen edge like a taskbar
  spread: boolean; // full-width strip, bubbles pushed to the edges, the main bar centred on screen (unless `align`)
  perMonitor: boolean; // each dock lists only the windows on its own monitor
  monitors: "all" | "primary"; // which screens get a dock
  previews: boolean; // hovering an open app shows its windows' thumbnails
  previewDelay: number; // ms of hover before they show
  peek: boolean; // hovering a thumbnail shows that window full size
  previewMedia: boolean; // thumbnails of an app playing something end in previous / play-pause / next
  previewVolume: boolean; // ...and of an app with sound, in its volume slider
  hoverLabel: boolean; // hovering a tile shows its name
  /** Without the magnifier: a backdrop gliding between tiles, or the tile lit as a Windows 7 button. */
  hoverStyle: "slide" | "button";
  /** Open apps: dots under the icon, or a Windows 7 button frame. */
  indicator: "dots" | "button" | "line" | "flat";
  showDesktop: boolean; // a "show desktop" strip at the screen's right end
  /** Per app (its dock key): a name and icon of the user's own, and effects drawn on the icon. */
  appLooks: Record<string, AppLook>;
  menuEndTask: boolean; // app menu: "End task"
  menuProperties: boolean; // app menu: "Properties"
  /** Folders of pinned apps on the bar (`Folder`); where each sits is `folder:<id>` in the dock's layout. */
  folders: Folder[];
  /** A closed folder's look (a folder can have its own: `Folder.look`). */
  folderLook: FolderLook;
  folderCount: boolean; // a closed folder shows how many apps it holds
  /** Where a folder opens: its apps slide out on the bar, or a grid over it. */
  folderOpen: "bar" | "panel";
  folderHover: boolean; // resting the pointer on a folder opens it
  folderSingle: boolean; // opening a folder closes the others
  folderCloseOnLaunch: boolean; // starting an app from a folder closes it
  /** A folder's running apps: they stay inside (the folder shows their dots), or get their own tile after it. */
  folderRunning: "inside" | "out";
  mediaSpace: boolean; // Space plays or pauses the player under the pointer
  mediaWheel: boolean; // the wheel on a preview or the media widget sets that app's volume
  /** Notification area: lumbak's look, Windows 7's (its sizes and white panel), Windows 8.1's
   *  ("win8": flat hover, a triangle for the arrow, the panel in the bar's colour) or Windows 10's
   *  (flat, the panel on the bar). */
  trayStyle: "modern" | "win7" | "win8" | "win10";
  /** Tray icons' size in px (bar and menu), 0: the style's own. */
  trayIconSize: number;
  /** Columns of the hidden-icons menu, 0: the style's own. */
  trayCols: number;
  /** What marks the hovered tray icon. */
  trayHover: "soft" | "square" | "circle" | "none";
  /** Tray icons can be dragged (pin, reorder) and the arrow slid. */
  trayMovable: boolean;
  /** Windows' own icons (volume, network, power, hardware) and lumbak's status icons (mic, awake):
   *  shown or hidden, what a click and the pointer resting on them do, and their options (their
   *  look among them, wherever they are: `TRAY_ICONS`). */
  traySystem: Record<string, SysIcon>;
  splitStart: boolean; // the Start button in its own bubble
  startSeparator: boolean; // line between Start and the apps (when not split)
  startFrequent: boolean; // lumbak's Start menus show the most used apps
  startRecent: boolean; // lumbak's Start menus show the apps added lately
  /** Start's search: files and folders from Windows' index. */
  searchIndex: boolean;
  /** Start's search: folders lumbak reads itself, names or paths it leaves out (`*` for anything),
   *  hidden and system files too. */
  searchFolders: string[];
  searchExclude: string[];
  searchHidden: boolean;
  /** Start's search: a query starting with `searchPrefix` looks inside files (text files up to
   *  `searchContentMb` MB in lumbak's folders, anything Windows' index read). */
  searchContent: boolean;
  searchPrefix: string;
  searchContentMb: number;
  /** Debloat, while lumbak runs: Windows' Start (when lumbak's replaces it), search, widgets and
   *  Copilot in efficiency mode; Bing out of Windows' search (put back when lumbak quits). */
  debloatStart: boolean;
  debloatSearch: boolean;
  debloatWidgets: boolean;
  debloatCopilot: boolean;
  debloatBing: boolean;
  /** The welcome was shown (Welcome.svelte); a settings file from before it: true. */
  onboarded: boolean;
  /** The newest news (news.json) told of; Debloat's savings told once (the dock: intro.rs). */
  newsSeen: string;
  savingsTold: boolean;
  splitTray: boolean; // tray icons + clock in their own bubble
  startIcon: StartIcon;
  /** data: URL of the user's own Start image (startIcon "custom"). */
  startImage: string;
  /** "auto" (dock text color), "accent" or a hex color; SVG icons only. */
  startColor: string;
  /** What the Start button opens: Windows' Start or one of lumbak's own menus. */
  startMenu: "windows" | "classic" | "grid" | "full" | "win8" | "win10";
  /** Where lumbak's Start menu opens; "": the menu's own place (the grid centred, the others on the button). */
  startPosition: "" | "button" | "left" | "center" | "right";
  /** What a click on the clock or the notifications bell opens: Windows' panel or lumbak's own. */
  notifyPanel: "windows" | "lumbak";
  /** lumbak's panel shows the month under the notifications. */
  notifyCalendar: boolean;
  /** lumbak's panel: the screen side it sits on. */
  notifySide: "right" | "left";
  /** lumbak's panel comes in from the bar or from the screen's side. */
  notifyFrom: "bar" | "edge";
  /** lumbak's panel's look: floating cards, Windows 7's clock flyout (the calendar only; the bell
   *  opens Windows' center), Windows 8.1's (the same, flat) or Windows 10's Action Center (against
   *  the screen's edge, its whole height, square). "win8" also gives every menu and hover panel
   *  Windows 8.1's flat look (the dock's ui.rs `flat`). */
  notifyStyle: "modern" | "win7" | "win8" | "win10";
  /** lumbak's banners' look: cards in `notifyCorner`, Windows 7's balloons over the tray, or
   *  Windows 8.1's toast (385 x 90, flat, always the screen's top right). */
  notifyBannerStyle: "modern" | "win7" | "win8";
  /** Windows 10's quick actions in its panel, in order (the dock's popups/notify.rs `ACTIONS` ids). */
  notifyActions: string[];
  /** Who shows a notification as it arrives: Windows' banners or lumbak's (Windows' go off meanwhile). */
  notifyBanners: "windows" | "lumbak";
  /** The screen corner lumbak's banners come up in. */
  notifyCorner: "bottom-right" | "bottom-left" | "top-right" | "top-left";
  /** The notification sound while lumbak runs: "" Windows' choice, "none", or a .wav file. */
  notifySound: string;
  /** The charms bar (Windows 8.1's side bar): Win+C opens it. */
  charms: boolean;
  osdVolume: boolean; // the volume keys show lumbak's indicator over the bar (Windows' no longer shows)
  osdMic: boolean; // ...the microphone muted or unmuted
  osdToggles: boolean; // ...Wi-Fi, Bluetooth, Keep awake, dark mode, desktop icons turned on or off from the bar
  /** Which charms it shows, in Windows' order (the dock's popups/charms.rs `CHARMS` ids). */
  charmsItems: string[];
  /** How opaque menus and panels are (0.8–1: there's no blur behind them). */
  panelOpacity: number;
  /** "auto" follows Windows. */
  lang: "auto" | "en" | "es";
  /** Updates offered: preview builds too, or stable releases only. */
  updates: "all" | "stable";
  widgets: WidgetInstance[];
  /** Order of the bubbles around the bar: "start", "main", "tray", "w:<widget id>". */
  bubbleOrder: string[];
  radius: number; // px
  accent: string;
  /** Settings format; core::settings::parse migrates older files. */
  schema: number;
};

/** One of Windows' tray icons, or one of lumbak's status icons (mic, awake: shown only while on,
 *  their click fixed) (crates/core/src/settings.rs `SysIcon`). `show`: shown at all (in the tray,
 *  or on the bar if taken out). `click`: flyout | settings | mute | micmute | mixer | outputs
 *  (volume) | networks | wifi | wifisettings (network) | battery | mode | awake (power) | add |
 *  bluetooth (bluetooth, whose flyout is Quick settings on its Bluetooth page) | none | custom (runs
 *  `command`) | panel (an icon with a panel: the click opens it, hovering doesn't); the notifications
 *  bell's flyout is the notification center, the keyboard layout's moves to the next layout. `hover`: its panel (its widget type's popover, `TRAY_ICONS`), its
 *  tooltip or nothing. `opts`: the `TRAY_ICONS` ones' options, as their widget type's (its look
 *  wherever it is, and its panel's in `hover`); was `pop`, before schema 2 only the panel's. */
/** An app's look on the bar (crates/core/src/settings.rs `AppLook`, drawn by shell/applook.rs).
 *  Empty: the app's own. Colours are "#rrggbb" or "accent"; sizes are px of a 64 px icon. */
export type AppLook = {
  name: string;
  image: string;
  tint: string;
  tintStrength: number;
  tintColorsOnly: boolean;
  plate: string;
  outline: string;
  outlineWidth: number;
  glow: string;
  glowSize: number;
  shadow: boolean;
  scale: number;
};
/** `appLooks`' key for the global look: every app without effects of its own takes its effects and
 *  size (never its name or image). crates/core/src/settings.rs `ALL_APPS`, the dock's `drawn_look`. */
export const ALL_APPS = "*";
export const LOOK_DEFAULT: AppLook = { name: "", image: "", tint: "", tintStrength: 1, tintColorsOnly: false, plate: "", outline: "", outlineWidth: 3, glow: "", glowSize: 8, shadow: false, scale: 1 };

export type FolderLook = "grid" | "stack" | "fan" | "icon";
/** A folder of pinned apps on the bar (crates/core/src/settings.rs `Folder`). Its apps are pinned by
 *  being in it; an app is in one folder at most. */
export type Folder = {
  /** Stable, made once ("f" + Date.now() in base 36): the layout's `folder:<id>`. */
  id: string;
  name: string;
  /** App keys, as the bar's (`shell:AppsFolder\<AUMID>` or the exe path), in order. */
  apps: string[];
  /** "" the bar's glass | "accent" | "#rrggbb". */
  color: string;
  /** "" none | a data:image/png URL (shown by the "icon" look): an emoji is drawn to one by Settings (the dock decodes PNG only). */
  icon: string;
  /** "" follows `folderLook`. */
  look: FolderLook | "";
};
export const newFolderId = () => "f" + Date.now().toString(36);

export type SysIcon ={ show: boolean; click: string; command: string; hover?: "panel" | "tip" | "none"; opts?: any };

/** Windows' tray icons that can be taken out of the tray onto the bar, and the widget type that
 *  places them there and draws their panel (crates/core/src/settings.rs `TRAY_ICONS`). Taken out,
 *  the icon is an instance of that type in `widgets` (one at most), which holds only where it is;
 *  its options stay in `traySystem` and it looks the same in both places. Bluetooth and the
 *  notifications bell and the input language indicator are lumbak's drawings of Windows 11's own
 *  (the bell's type has no panel). */
export const TRAY_ICONS = { volume: "sound", network: "network", power: "battery", bluetooth: "bluetooth", notifications: "notifications", keyboard: "keyboard" } as const;
export type TrayIconName = keyof typeof TRAY_ICONS;

/** The tray icon a widget type is (undefined: a widget of its own). */
export const iconOf = (type: string) => (Object.keys(TRAY_ICONS) as TrayIconName[]).find((k) => TRAY_ICONS[k] === type);

/** Tray icon `k` taken out onto the bar: its widget instance (undefined: in the tray). */
export const takenOut = (s: { widgets: WidgetInstance[] }, k: string) =>
  k in TRAY_ICONS ? s.widgets.find((w) => w.type === TRAY_ICONS[k as TrayIconName]) : undefined;

/** Take tray icon `k` out onto the bar (core::settings `take_out`): a bubble of its own beside
 *  the tray (before its own bubble when the saved order has one, else right after the main bar,
 *  where the dock puts a new bubble anyway). */
export function takeOut(s: Settings, k: TrayIconName) {
  if (takenOut(s, k)) return;
  const w: WidgetInstance = { ...newWidget(TRAY_ICONS[k]), place: "bubble", opts: {} };
  const o = s.bubbleOrder;
  const at = o.includes("tray") ? o.indexOf("tray") : o.includes("main") ? o.indexOf("main") + 1 : -1;
  if (at >= 0) s.bubbleOrder = [...o.slice(0, at), `w:${w.id}`, ...o.slice(at)];
  s.widgets.push(w);
}

/** Put tray icon `k` back in the tray (core::settings `put_back`): its widget goes, with its bubble. */
export function putBack(s: Settings, k: TrayIconName) {
  const gone = s.widgets.filter((w) => w.type === TRAY_ICONS[k]);
  if (!gone.length) return;
  s.widgets = s.widgets.filter((w) => w.type !== TRAY_ICONS[k]);
  forgetCards(s, gone);
}

/** The clock next to the tray is a regular clock widget, embedded there. */
const trayClock = (): WidgetInstance => ({ ...newWidget("clock"), id: "clock-tray", place: "tray" });

/** The bar's thickness from its icons: the icon plus the dock's `vpad` either side (apps/dock/src/bar/dock.rs
 *  `icon_thickness`). `barSize` only counts above it. */
export function iconThickness(s: Settings): number {
  const vpad: Record<string, number> = { button: 7, line: 8, flat: 4 };
  return s.iconSize + 2 * (vpad[s.indicator] ?? 12);
}

// Layout keys equal the "Dock" template (presets.ts), so a reset is that design.
export const DEFAULTS: Settings = {
  style: "glass",
  glass: { ...STYLES.glass.glass },
  iconSize: 28,
  barSize: 0,
  magnify: true,
  magnifyScale: 1.6,
  position: "bottom",
  fullWidth: false,
  align: "center",
  floating: true,
  spread: false,
  perMonitor: false,
  monitors: "all",
  previews: true,
  previewDelay: 500,
  peek: true,
  previewMedia: true,
  previewVolume: true,
  hoverLabel: true,
  hoverStyle: "slide",
  indicator: "dots",
  showDesktop: false,
  appLooks: {},
  menuEndTask: false,
  menuProperties: false,
  folders: [],
  folderLook: "grid",
  folderCount: false,
  folderOpen: "bar",
  folderHover: false,
  folderSingle: true,
  folderCloseOnLaunch: false,
  folderRunning: "inside",
  mediaSpace: true,
  mediaWheel: true,
  trayStyle: "modern",
  trayIconSize: 0,
  trayCols: 0,
  trayHover: "soft",
  trayMovable: true,
  traySystem: {},
  splitStart: false,
  startSeparator: true,
  startFrequent: true,
  startRecent: true,
  searchIndex: true,
  searchFolders: [],
  searchExclude: ["node_modules", ".git", ".svn", ".hg", "__pycache__", ".venv", ".cache", ".gradle", ".vs", ".idea", "AppData", "$RECYCLE.BIN", "System Volume Information"],
  searchHidden: false,
  searchContent: true,
  searchPrefix: ">",
  searchContentMb: 10,
  debloatStart: true,
  debloatSearch: true,
  debloatWidgets: true,
  debloatCopilot: true,
  debloatBing: false,
  onboarded: false,
  newsSeen: "",
  savingsTold: false,
  splitTray: false,
  startIcon: "grid",
  startImage: "",
  startColor: "auto",
  startMenu: "windows",
  startPosition: "",
  notifyPanel: "windows",
  notifyCalendar: true,
  notifySide: "right",
  notifyFrom: "bar",
  notifyStyle: "modern",
  notifyBannerStyle: "modern",
  notifyActions: ["network", "focus", "settings", "project", "connect", "bluetooth", "vpn", "location"],
  notifyBanners: "windows",
  notifyCorner: "bottom-right",
  notifySound: "",
  charms: false,
  osdVolume: true,
  osdMic: true,
  osdToggles: true,
  charmsItems: ["search", "start", "devices", "settings"],
  panelOpacity: 1,
  lang: "auto",
  updates: "all",
  widgets: [],
  bubbleOrder: [],
  radius: 22,
  accent: "#4f9dff",
  schema: 3,
};

/** null: a fresh install. Otherwise settings.json as `settings_get` parsed it (core::settings::parse
 *  already did the defaults and format migrations): only widget options are brought up to date here
 *  (and the format, for settings read elsewhere: a saved setup's). A tray icon taken out keeps empty
 *  options: they're its `traySystem` entry's (TrayIconEditor brings those up to date). One widget
 *  at a time: one whose type didn't load (or that this build doesn't know) or whose migration
 *  throws stays exactly as saved, so a save can't drop or reset it; the UI shows its error
 *  (`widgetError`). The dock skips types it doesn't know. */
export function parseSettings(saved: Settings | null): Settings {
  if (!saved) return { ...DEFAULTS, glass: { ...DEFAULTS.glass }, widgets: [trayClock()] };
  const s = { ...DEFAULTS, ...saved };
  if (saved.onboarded === undefined) s.onboarded = true; // installed before the welcome existed
  if (Array.isArray(s.widgets)) dropRetired(s);
  if (Array.isArray(s.widgets) && !((saved.schema ?? 0) >= 2)) takeOutWidgets(s, saved);
  if (Array.isArray(s.widgets)) onePerIcon(s);
  // Schema 3: an app started from a folder leaves it open (on by default for its first hours).
  if (!((saved.schema ?? 0) >= 3)) s.folderCloseOnLaunch = false;
  s.schema = Math.max(s.schema ?? 0, DEFAULTS.schema);
  if (Array.isArray(s.widgets))
    s.widgets = s.widgets.map((w) => {
      const def = widgetDef(w.type);
      // A tray icon taken out: its options are its `traySystem` entry's.
      if (!def || def.sysIcon) return w;
      try {
        return { ...w, opts: def.migrate ? def.migrate(w.opts) : { ...def.defaults(), ...w.opts } };
      } catch (e) {
        optionErrors[w.id] = errorText(e);
        console.error(`widget ${w.id}: options didn't migrate`, e);
        return w;
      }
    });
  return s;
}

/** Widget types lumbak no longer has, dropped on load (unlike unknown ones, which are kept and shown
 *  with an error: they may come from a newer lumbak). "toggles": its switches moved to the bar's
 *  menu (dark mode, desktop icons, keep awake) and to the tray's status icons. */
const RETIRED = ["toggles"];

/** Drop retired widgets, and their bubbles from the saved order (core::settings::parse does the same). */
function dropRetired(s: Settings) {
  const gone = s.widgets.filter((w) => RETIRED.includes(w.type));
  if (!gone.length) return;
  s.widgets = s.widgets.filter((w) => !RETIRED.includes(w.type));
  forgetCards(s, gone);
}

/** The bubbles of widgets that are gone leave the saved order: their own card, and their group's
 *  when nobody is left in it (core::settings `forget_cards`). */
function forgetCards(s: Settings, gone: WidgetInstance[]) {
  const keys = new Set(gone.flatMap((w) => [`w:${w.id}`, ...(w.group && !s.widgets.some((x) => x.group === w.group) ? [`g:${w.group}`] : [])]));
  if (Array.isArray(s.bubbleOrder)) s.bubbleOrder = s.bubbleOrder.filter((k) => !keys.has(k));
}

/** One widget per tray icon at most (it is the icon on the bar): the first stays (core::settings
 *  `one_per_icon`). */
function onePerIcon(s: Settings) {
  const seen = new Set<string>();
  const gone = s.widgets.filter((w) => {
    if (!iconOf(w.type)) return false;
    if (seen.has(w.type)) return true;
    seen.add(w.type);
    return false;
  });
  if (!gone.length) return;
  s.widgets = s.widgets.filter((w) => !gone.includes(w));
  forgetCards(s, gone);
}

/** Schema 2 (core::settings `take_out_widgets`, which already ran on what `settings_get` returns:
 *  this is for settings read elsewhere, a saved setup's). The first sound / network / battery widget
 *  becomes its tray icon taken out (shown, with the widget's look, panel and click), its own
 *  options emptied; with none, the icon keeps only its panel from the old `pop`, and the battery's
 *  look comes from `trayBattery` / `trayBatteryColor`. */
function takeOutWidgets(s: Settings, saved: Record<string, any>) {
  s.widgets = s.widgets.map((w) => ({ ...w }));
  const tray: Record<string, SysIcon> = { ...s.traySystem };
  // Only those that were widgets before schema 2 (core::settings `SCHEMA2_ICONS`).
  for (const k of ["volume", "network", "power"] as const) {
    const type = TRAY_ICONS[k];
    const { pop, ...icon } = { show: true, click: "flyout", command: "", hover: "panel" as SysIcon["hover"], ...(tray[k] as Partial<SysIcon> | undefined) } as SysIcon & { pop?: any };
    const old = icon.opts ?? pop ?? {};
    const w = s.widgets.find((x) => x.type === type);
    if (w) {
      const o = w.opts ?? {};
      w.opts = {};
      Object.assign(icon, { show: true, click: widgetClick(type, o.click), hover: o.pop === false ? "none" : "panel", opts: widgetOpts(type, o) });
    } else {
      const opts: Record<string, unknown> = old.hover ? { hover: old.hover } : {};
      if (k === "power" && ["inside", "beside"].includes(saved.trayBattery)) opts.text = saved.trayBattery;
      if (k === "power" && ["level", "mono"].includes(saved.trayBatteryColor)) opts.colors = saved.trayBatteryColor;
      icon.opts = opts;
    }
    tray[k] = icon;
  }
  s.traySystem = tray;
  for (const key of ["trayBattery", "trayBatteryColor"]) delete (s as Record<string, unknown>)[key];
}

/** A widget's click as its tray icon's (core::settings `widget_click`). */
function widgetClick(type: string, c: unknown): string {
  if (type === "sound") return c === "settings" ? "mixer" : c === "none" ? "none" : "mute";
  if (type === "battery" && c === "settings") return "battery";
  if (type === "battery" && c === "mode") return "mode";
  if (type === "network" && (c === "networks" || c === "settings")) return c;
  return c === "none" ? "none" : "flyout";
}

/** A widget's options as its tray icon's (core::settings `widget_opts`): its panel, and what of
 *  its card the icon has (the percentage, the network's name, the battery's look, the wheel). */
function widgetOpts(type: string, o: Record<string, any>): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  const keep = (...ks: string[]) => ks.forEach((k) => k in o && (out[k] = o[k]));
  keep("hover");
  if (type === "sound") {
    out.text = o.showValue === false ? "none" : "value";
    keep("wheel", "wheelStep");
  } else if (type === "network") out.text = o.text === "none" ? "none" : "name";
  else if (type === "battery") {
    out.text = o.text === "time" ? "time" : o.text === "none" ? "none" : "beside";
    out.colors = o.colors === "mono" ? "mono" : "auto";
    keep("warn", "crit");
  }
  return out;
}

/** What settings.json holds (last read or written): unchanged settings aren't written again. */
let saved = "";
let pending: Settings | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;

/** Patch settings.json (parsed like the dock does) into `cfg`. */
export async function fetchSettings(cfg: Settings) {
  patch(cfg, parseSettings(await invoke<Settings>("settings_get")));
  // As cfg serializes (its key order), so opening Settings never rewrites the file.
  saved = JSON.stringify(cfg);
}

/** Debounced (120 ms trailing): dragging a slider writes once it pauses, not 60 times a second. */
export function saveSettings(s: Settings) {
  pending = s;
  clearTimeout(timer);
  timer = setTimeout(flushSettings, 120);
}

/** Write a pending save now (the window is closing). */
export async function flushSettings() {
  clearTimeout(timer);
  const s = pending;
  pending = null;
  const json = JSON.stringify(s);
  if (!s || json === saved) return;
  saved = json;
  await invoke("settings_save", { settings: s }).catch((e) => {
    saved = "";
    console.error("settings_save", e);
  });
}

const isObj = (v: unknown): v is Record<string, unknown> => !!v && typeof v === "object";
/** Copy `src` into the reactive `dst`, writing only what differs. Replacing the whole object made
 *  everything that reads it re-run on every change (widgets refetched and blanked, the bar re-laid
 *  out): with this, dragging a color only touches that color. */
export function patch(dst: Record<string, any>, src: Record<string, any>) {
  for (const k of Object.keys(dst)) if (!(k in src)) delete dst[k];
  for (const [k, v] of Object.entries(src)) {
    const old = dst[k];
    if (old === v) continue;
    const same = isObj(old) && isObj(v) && Array.isArray(old) === Array.isArray(v);
    // Arrays that grew or shrank are swapped whole: patching by index would shift every item.
    if (same && (!Array.isArray(v) || v.length === dst[k].length)) patch(old, v);
    else dst[k] = v;
  }
}

/** Pick a preset: copies its glass values, which the user can then tweak. */
export const withStyle = (s: Settings, style: StyleName): Settings => ({ ...s, style, glass: { ...STYLES[style].glass } });
