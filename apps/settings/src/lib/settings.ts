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
  magnify: boolean;
  magnifyScale: number; // 1.2 – 2
  position: "bottom" | "top";
  fullWidth: boolean;
  /** Full width / attached bar: "left" puts Start and apps at the left edge, the tray at the right. */
  align: "center" | "left";
  floating: boolean; // a gap around the bar; off: flush with the screen edge like a taskbar
  spread: boolean; // full-width strip, bubbles pushed to the edges, the main bar centred on screen
  perMonitor: boolean; // each dock lists only the windows on its own monitor
  monitors: "all" | "primary"; // which screens get a dock
  previews: boolean; // hovering an open app shows its windows' thumbnails
  previewDelay: number; // ms of hover before they show
  peek: boolean; // hovering a thumbnail shows that window full size
  hoverLabel: boolean; // hovering a tile shows its name
  /** Without the magnifier: a backdrop gliding between tiles, or the tile lit as a Windows 7 button. */
  hoverStyle: "slide" | "button";
  /** Open apps: dots under the icon, or a Windows 7 button frame. */
  indicator: "dots" | "button" | "line";
  showDesktop: boolean; // a "show desktop" strip at the screen's right end
  menuEndTask: boolean; // app menu: "End task"
  menuProperties: boolean; // app menu: "Properties"
  /** Notification area: lumbak's look, or Windows 7's (its sizes and white panel). */
  trayStyle: "modern" | "win7";
  /** Tray icons' size in px (bar and menu), 0: the style's own. */
  trayIconSize: number;
  /** Columns of the hidden-icons menu, 0: the style's own. */
  trayCols: number;
  /** What marks the hovered tray icon. */
  trayHover: "soft" | "square" | "circle" | "none";
  /** Tray icons can be dragged (pin, reorder) and the arrow slid. */
  trayMovable: boolean;
  /** Windows' own icons (volume, network, power, hardware) and lumbak's status icons (mic, awake):
   *  shown or hidden, and what a click does. */
  traySystem: Record<string, SysIcon>;
  /** The battery icon's percentage: not shown, inside the battery or beside it. */
  trayBattery: "none" | "inside" | "beside";
  /** The battery's level colour: green charging / red low, by charge, or always white. */
  trayBatteryColor: "auto" | "level" | "mono";
  splitStart: boolean; // the Start button in its own bubble
  startSeparator: boolean; // line between Start and the apps (when not split)
  splitTray: boolean; // tray icons + clock in their own bubble
  startIcon: StartIcon;
  /** data: URL of the user's own Start image (startIcon "custom"). */
  startImage: string;
  /** "auto" (dock text color), "accent" or a hex color; SVG icons only. */
  startColor: string;
  /** What the Start button opens: Windows' Start or one of lumbak's own menus. */
  startMenu: "windows" | "classic" | "grid" | "full" | "win8" | "win10"; // win8: not implemented yet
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
 *  their click fixed) (crates/core/src/settings.rs `SysIcon`). `click`: flyout | settings | mute |
 *  micmute | mixer | outputs (volume) | networks | wifi | wifisettings (network) | battery | mode |
 *  awake (power) | none | custom (runs `command`). `hover`: its panel (a widget's popover: sound,
 *  network, battery), its tooltip or nothing; `pop`: that widget's options. */
export type SysIcon = { show: boolean; click: string; command: string; hover?: "panel" | "tip" | "none"; pop?: any };

/** The clock next to the tray is a regular clock widget, embedded there. */
const trayClock = (): WidgetInstance => ({ ...newWidget("clock"), id: "clock-tray", place: "tray" });

// Layout keys equal the "Dock" template (presets.ts), so a reset is that design.
export const DEFAULTS: Settings = {
  style: "glass",
  glass: { ...STYLES.glass.glass },
  iconSize: 28,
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
  hoverLabel: true,
  hoverStyle: "slide",
  indicator: "dots",
  showDesktop: false,
  menuEndTask: false,
  menuProperties: false,
  trayStyle: "modern",
  trayIconSize: 0,
  trayCols: 0,
  trayHover: "soft",
  trayMovable: true,
  traySystem: {},
  trayBattery: "none",
  trayBatteryColor: "auto",
  splitStart: false,
  startSeparator: true,
  splitTray: false,
  startIcon: "grid",
  startImage: "",
  startColor: "auto",
  startMenu: "windows",
  lang: "auto",
  updates: "all",
  widgets: [],
  bubbleOrder: [],
  radius: 22,
  accent: "#4f9dff",
  schema: 1,
};

/** null: a fresh install. Otherwise settings.json as `settings_get` parsed it (core::settings::parse
 *  already did the defaults and format migrations): only widget options are brought up to date here.
 *  One widget at a time: one whose type didn't load (or that this build doesn't know) or whose
 *  migration throws stays exactly as saved, so a save can't drop or reset it; the UI shows its
 *  error (`widgetError`). The dock skips types it doesn't know. */
export function parseSettings(saved: Settings | null): Settings {
  if (!saved) return { ...DEFAULTS, glass: { ...DEFAULTS.glass }, widgets: [trayClock()] };
  const s = { ...DEFAULTS, ...saved };
  if (Array.isArray(s.widgets)) dropRetired(s);
  if (Array.isArray(s.widgets))
    s.widgets = s.widgets.map((w) => {
      const def = widgetDef(w.type);
      if (!def) return w;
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

/** Drop retired widgets, and their bubbles from the saved order: their own card, and their group's
 *  when nobody is left in it (core::settings::parse does the same). */
function dropRetired(s: Settings) {
  const gone = s.widgets.filter((w) => RETIRED.includes(w.type));
  if (!gone.length) return;
  s.widgets = s.widgets.filter((w) => !RETIRED.includes(w.type));
  const keys = new Set(gone.flatMap((w) => [`w:${w.id}`, ...(w.group && !s.widgets.some((x) => x.group === w.group) ? [`g:${w.group}`] : [])]));
  if (Array.isArray(s.bubbleOrder)) s.bubbleOrder = s.bubbleOrder.filter((k) => !keys.has(k));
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
