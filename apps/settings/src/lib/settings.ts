// Settings live in %APPDATA%\lumbak\settings.json: the Settings process reads and writes it
// (fetchSettings / saveSettings, through Tauri commands) and the native dock follows it live.
import { invoke } from "@tauri-apps/api/core";
import { STYLES, type Glass, type StyleName } from "./glass";

import type { WidgetInstance } from "./widgets/types";
import type { StartIcon } from "./start-icons";
import { newWidget, widgetDef } from "./widgets";

export type Settings = {
  style: StyleName | "custom";
  glass: Glass;
  iconSize: number; // px
  magnify: boolean;
  magnifyScale: number; // 1.2 – 2
  position: "bottom" | "top";
  fullWidth: boolean;
  spread: boolean; // full-width strip, bubbles pushed to the edges, the main bar centred on screen
  perMonitor: boolean; // each dock lists only the windows on its own monitor
  previews: boolean; // hovering an open app shows its windows' thumbnails
  previewDelay: number; // ms of hover before they show
  peek: boolean; // hovering a thumbnail shows that window full size
  splitStart: boolean; // the Start button in its own bubble
  startSeparator: boolean; // line between Start and the apps (when not split)
  splitTray: boolean; // tray icons + clock in their own bubble
  startIcon: StartIcon;
  /** data: URL of the user's own Start image (startIcon "custom"). */
  startImage: string;
  /** "auto" (dock text color), "accent" or a hex color; SVG icons only. */
  startColor: string;
  /** "auto" follows Windows. */
  lang: "auto" | "en" | "es";
  /** Updates offered: nightlies too, or official releases only. */
  updates: "all" | "stable";
  widgets: WidgetInstance[];
  /** Order of the bubbles around the bar: "start", "main", "tray", "w:<widget id>". */
  bubbleOrder: string[];
  radius: number; // px
  accent: string;
  /** Settings format; see loadSettings. */
  schema: number;
};

/** The clock next to the tray is a regular clock widget, embedded there. */
const trayClock = (): WidgetInstance => ({ ...newWidget("clock"), id: "clock-tray", place: "tray" });

export const DEFAULTS: Settings = {
  style: "glass",
  glass: { ...STYLES.glass.glass },
  iconSize: 24,
  magnify: true,
  magnifyScale: 1.6,
  position: "bottom",
  fullWidth: false,
  spread: false,
  perMonitor: false,
  previews: true,
  previewDelay: 500,
  peek: true,
  splitStart: false,
  startSeparator: true,
  splitTray: false,
  startIcon: "grid",
  startImage: "",
  startColor: "auto",
  lang: "auto",
  updates: "all",
  widgets: [],
  bubbleOrder: [],
  radius: 22,
  accent: "#4f9dff",
  schema: 1,
};

/** loadSettings' rules on an already parsed value (null: a fresh install). */
export function parseSettings(saved: any): Settings {
  try {
    if (!saved) return { ...DEFAULTS, glass: { ...DEFAULTS.glass }, widgets: [trayClock()] };
    const s = { ...DEFAULTS, ...saved };
    // Before schema 1 the tray clock was fixed: it's now a widget the user can change or remove.
    if (!(saved.schema >= 1)) {
      s.widgets = [...(s.widgets ?? []), trayClock()];
      s.schema = 1;
    }
    // Older settings had only a style name: start its glass from that preset.
    if (!s.glass) s.glass = { ...(STYLES[s.style as StyleName] ?? STYLES.glass).glass };
    // The first version had a single AI widget switch.
    delete s.aiWidget;
    // Drop widgets of unknown types; bring the others' options up to date.
    s.widgets = (s.widgets as WidgetInstance[]).flatMap((w) => {
      const def = widgetDef(w.type);
      if (!def) return [];
      return [{ ...w, opts: def.migrate ? def.migrate(w.opts) : { ...def.defaults(), ...w.opts } }];
    });
    return s;
  } catch {
    return { ...DEFAULTS, widgets: [trayClock()] };
  }
}

/** Legacy: the old webview dock routes (/, menu, preview) read localStorage. The Tauri app only
 *  shows Settings now; those routes stay as the native dock's parity reference. */
export function loadSettings(): Settings {
  try {
    return parseSettings(JSON.parse(localStorage.settings ?? "null"));
  } catch {
    return parseSettings(null);
  }
}

/** What settings.json holds (last read or written): unchanged settings aren't written again. */
let saved = "";
let pending: Settings | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;

/** Patch settings.json (parsed like the dock does) into `cfg`. On the first run (no file yet) the
 *  command migrates the old webview's localStorage into settings.json / state.json, once. */
export async function fetchSettings(cfg: Settings) {
  const local = Object.fromEntries(Object.entries(localStorage));
  patch(cfg, parseSettings(await invoke("settings_get", { local })));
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
