// Designs ("templates"): layout only for lumbak's own (never the glass or the accent); the Windows
// natives (`native`) also set the style, to look like that Windows. Each is one fixed set of
// settings; the active one is whichever template's `match` keys equal the current settings.
import { parseSettings, type Settings } from "./settings";
import { newWidget } from "./widgets";
import { STYLES } from "./glass";
import type { ClockOpts } from "./widgets/clock";

type Patch = Partial<Settings>;
/** `match`: the few shape keys that identify the template, so tweaking icon size or radius keeps it selected. */
export type Template = { id: string; native?: boolean; match: Patch; set: Patch; clock: Partial<ClockOpts> };

// Every template: no bubbles apart, Start where its menu puts it, the bar as thick as its icons.
const solo = { spread: false, splitStart: false, splitTray: false, startPosition: "", barSize: 0 } satisfies Patch;

// How tiles react and show open apps: lumbak's own, or Windows 7's taskbar buttons.
const modern = { hoverLabel: true, hoverStyle: "slide", indicator: "dots", showDesktop: false, trayStyle: "modern" } satisfies Patch;
const aero = { hoverLabel: false, hoverStyle: "button", indicator: "button", showDesktop: true, trayStyle: "win7", previews: true, previewDelay: 400 } satisfies Patch;

// Windows 8.1's taskbar buttons: a flat box on open apps (no Aero glow), the button lit when pointed at,
// no hover labels (it shows thumbnails instead), "show desktop" invisible (a click zone only).
// 8.1: taskbar §4.1-4.3, §5, §12, §13.2.
const metro = { hoverLabel: false, hoverStyle: "button", indicator: "flat", showDesktop: true, trayStyle: "win8", previews: true, previewDelay: 400 } satisfies Patch;

const flat = { position: "bottom", floating: false, fullWidth: true, ...solo, magnify: false, iconSize: 24, radius: 0, startSeparator: false } satisfies Patch;

export const TEMPLATES: Template[] = [
  {
    id: "win7",
    native: true,
    match: { align: "left", floating: false, indicator: "button", startMenu: "classic" },
    // Aero: translucent blue-grey glass.
    set: { ...flat, ...aero, iconSize: 26, align: "left", startIcon: "orb", startMenu: "classic", style: "custom", glass: { ...STYLES.frosted.glass, tint: "#4a6a8f", tintAlpha: 0.45 } },
    // Time over the date, centred, plain weight.
    clock: { show: "both", dateStyle: "numeric", weekday: false, layout: "stack", align: "center", weight: "normal", scale: 1, highlight: true },
  },
  {
    id: "win81",
    native: true,
    // 8.1: its flat box on open apps (`indicator: "flat"`) and its own Start screen tell it from 7 (button) and 10 (line);
    // the others are centred. Tray style and Start icon stay free to tweak without deselecting it.
    match: { align: "left", floating: false, indicator: "flat", startMenu: "win8" },
    // 8.1: a 40 px bar = 32 px icons (30 visible) + 4 px above and below, in 60 px boxes 2 px apart (taskbar §13.2); flat,
    // square (radius 0), and the accent tinted at ~61% over the wallpaper with no blur, no sheen and no top glow (taskbar §2.2);
    // the Start button is the flat white logo (taskbar §3).
    set: { ...flat, ...metro, iconSize: 32, align: "left", startIcon: "win8", startMenu: "win8", style: "custom", glass: { ...STYLES.clear.glass, tint: "#4617b4", tintAlpha: 0.61, blur: 0, sat: 1, glow: 0, edge: 0 } },
    // 8.1: two lines, white, centred on each other (taskbar §8.1): the time over the short numeric date, at 12 px (scale 1.1).
    clock: { show: "both", dateStyle: "numeric", weekday: false, layout: "stack", align: "center", weight: "normal", scale: 1.1 },
  },
  {
    id: "win10",
    native: true,
    match: { align: "left", floating: false, indicator: "line", startMenu: "win10" },
    set: { ...flat, ...modern, trayStyle: "win10", showDesktop: true, align: "left", startIcon: "win10", startMenu: "win10", indicator: "line", hoverLabel: false, previews: true, previewDelay: 400, style: "black", glass: { ...STYLES.black.glass } },
    clock: { show: "both", dateStyle: "numeric", weekday: false, layout: "stack", align: "right", weight: "normal", scale: 1 },
  },
  {
    id: "win11",
    native: true,
    match: { align: "center", floating: false, startIcon: "win11", startMenu: "windows" },
    set: { ...flat, ...modern, align: "center", startIcon: "win11", startMenu: "windows", style: "midnight", glass: { ...STYLES.midnight.glass } },
    clock: { show: "both" },
  },
  {
    id: "dock",
    match: { align: "center", floating: true, fullWidth: false, startSeparator: true },
    set: { ...modern, position: "bottom", align: "center", floating: true, fullWidth: false, ...solo, magnify: true, iconSize: 28, radius: 22, startIcon: "grid", startSeparator: true, startMenu: "windows" },
    clock: { show: "both" },
  },
  {
    id: "bar",
    match: { align: "center", fullWidth: true, startMenu: "classic" },
    set: { ...modern, position: "bottom", align: "center", floating: false, fullWidth: true, ...solo, magnify: false, iconSize: 20, radius: 4, startIcon: "orb", startSeparator: true, startMenu: "classic" },
    clock: { show: "both", dateStyle: "numeric", weekday: false, layout: "stack", align: "right", weight: "normal", scale: 1 },
  },
  {
    id: "grid",
    match: { align: "center", fullWidth: true, startMenu: "grid" },
    set: { ...modern, position: "bottom", align: "center", floating: false, fullWidth: true, ...solo, magnify: false, iconSize: 24, radius: 0, startIcon: "grid", startSeparator: true, startMenu: "grid" },
    clock: { show: "both" },
  },
  {
    id: "minimal",
    match: { align: "center", floating: true, fullWidth: false, startSeparator: false },
    set: { ...modern, position: "bottom", align: "center", floating: true, fullWidth: false, ...solo, magnify: false, iconSize: 22, radius: 14, startIcon: "dots", startSeparator: false, startMenu: "windows" },
    clock: { show: "both" },
  },
];

const has = (s: Settings, p: Patch) => Object.entries(p).every(([k, v]) => s[k as keyof Settings] === v);
export const matches = (s: Settings, tp: Template) => has(s, tp.match);

/** The settings after applying `tp` (a new object; `s` is untouched). */
export function applyTemplate(s: Settings, tp: Template): Settings {
  const out: Settings = { ...s, ...tp.set };
  // The user's own Start image survives a design (e.g. a Windows 7 orb picture they chose).
  if (s.startIcon === "custom" && s.startImage) out.startIcon = "custom";
  out.widgets = s.widgets.map((w) => (w.type === "clock" && w.place === "tray" ? { ...w, opts: { ...w.opts, ...tp.clock } } : w));
  // A "show desktop" widget placed by the user stays the one: no strip at the bar's end as well.
  if (out.widgets.some((w) => w.type === "desktop")) out.showDesktop = false;
  return out;
}

// Full templates ("Plantillas" page): every lumbak setting at once, from the defaults: a layout
// design (`base`), then their own look, Start, notifications and widgets. Kept: language, updates,
// the dock's pins and folders, and the banners and sound (they rewrite Windows' per-app registry: holding the
// preview button mustn't flip them).
// `gaming`: listed under "For gaming". `colors`: the neon colours its card offers (the first is the
// default); the one picked becomes the accent, which lights the bar's neon and the widgets set to it.
// A widget's `group` puts it in one card with the others of that group.
type Theme = {
  id: string;
  native?: boolean;
  gaming?: boolean;
  colors?: string[];
  base: string;
  set: Patch;
  clock?: Partial<ClockOpts>;
  widgets?: { type: string; group?: string; opts?: Record<string, unknown> }[];
};

// The gaming templates' bar: dark glass (the neon needs the dark to glow), lit by the accent.
const neonGlass = (tint: string, tintAlpha: number, neon: number) => ({ ...STYLES.black.glass, tint, tintAlpha, glow: 0.3, edge: 0, neon });
// Their widgets: the hardware as rings in the accent, the peripherals' battery, the music only while it plays.
const rigs = (show = ["cpu", "gpu"]) => ({ type: "system", group: "rig", opts: { show, format: "rings", colors: "accent", spacing: "compact", hover: { colors: "accent" } } });
const pads = (onlyLow = false) => ({ type: "peripherals", group: "rig", opts: { onlyLow } });
const music = (style: string) => ({ type: "media", opts: { idle: "hide", maxWidth: 170, viz: { on: true, style, color: "accent" } } });

export const THEMES: Theme[] = [
  { id: "win7", native: true, base: "win7", set: { accent: "#3a8ee6", notifyPanel: "lumbak", notifyStyle: "win7", notifyBannerStyle: "win7" } },
  {
    id: "win81",
    native: true,
    base: "win81",
    // 8.1: accent #4617B4, the default colour of its Start screen (design §4.4, §13). Its clock flyout (calendar and analogue
    // clock) rises from the bar over the clock, with no Action Center (flyouts §13.2). The toasts' corner (top right in 8.1)
    // and `notifyBanners` stay the user's, as in every template (applyTheme). Menus stay opaque (`panelOpacity` default 1).
    set: { accent: "#4617b4", notifyPanel: "lumbak", notifyStyle: "win8", notifyBannerStyle: "win8", notifySide: "right", notifyFrom: "bar" },
  },
  {
    id: "win10",
    native: true,
    base: "win10",
    set: { accent: "#0078d7", notifyPanel: "lumbak", notifyStyle: "win10", notifySide: "right", notifyCalendar: false },
  },
  { id: "win11", native: true, base: "win11", set: { accent: "#4cc2ff", previewDelay: 400 } },
  {
    id: "code",
    base: "win10",
    set: { style: "black", accent: "#4ec9b0", iconSize: 22, startMenu: "grid", startIcon: "grid", indicator: "line", hoverLabel: true, peek: false, previewDelay: 300, notifyPanel: "lumbak", panelOpacity: 0.92 },
    clock: { hours: "24", seconds: true, dateStyle: "numeric", weekday: false },
    widgets: [{ type: "system", opts: { show: ["cpu", "ram"], format: "text", spacing: "compact" } }, { type: "media", opts: { idle: "hide", maxWidth: 160, viz: { on: false } } }],
  },
  {
    id: "studio",
    base: "dock",
    set: { style: "clear", accent: "#ff7a59", iconSize: 34, magnifyScale: 1.8, splitStart: true, splitTray: true, startMenu: "full", notifyPanel: "lumbak" },
    widgets: [{ type: "media", opts: { format: "cover", buttons: { on: true } } }],
  },
  {
    id: "focus",
    base: "minimal",
    set: { style: "frosted", accent: "#8b9cff", iconSize: 22, hoverLabel: false, previews: false, peek: false, notifyPanel: "lumbak", notifyCalendar: false },
    clock: { show: "time", weekday: false },
  },
  // For gaming: neon bars, each with its own colours to pick from.
  {
    id: "neon",
    gaming: true,
    colors: ["#00e5ff", "#ff2bd6", "#39ff14", "#a259ff", "#ff6a00", "#ff1744"],
    base: "minimal",
    // A floating pill in black glass, its edge a neon tube; full-screen Start.
    set: { style: "custom", glass: neonGlass("#040409", 0.9, 1), iconSize: 26, radius: 18, startIcon: "grid", startMenu: "full", previews: true, peek: false, notifyPanel: "lumbak", panelOpacity: 0.94 },
    clock: { show: "time", hours: "24", weekday: false },
    widgets: [rigs(), pads(), music("bars")],
  },
  {
    id: "synthwave",
    gaming: true,
    colors: ["#ff2bd6", "#b026ff", "#ff7b00", "#00e5ff", "#ff3864", "#ffd319"],
    base: "bar",
    // An attached bar of deep violet glass with a glowing top edge, like an 80s skyline.
    set: { style: "custom", glass: neonGlass("#1a0636", 0.78, 0.85), iconSize: 24, startIcon: "grid", startMenu: "full", indicator: "line", previews: true, peek: false, notifyPanel: "lumbak" },
    clock: { show: "both", hours: "24", dateStyle: "numeric", weekday: false, layout: "stack", align: "right", weight: "normal", scale: 1 },
    widgets: [music("wave"), rigs(["cpu", "gpu", "ram"]), pads()],
  },
  {
    id: "arena",
    gaming: true,
    colors: ["#ff1744", "#ff6a00", "#ffc400", "#00e676", "#2979ff", "#d500f9"],
    base: "dock",
    // Esports: Start and the apps in one neon bubble, the tray in another, no magnifier, CPU, GPU and RAM rings.
    set: { style: "custom", glass: neonGlass("#07080f", 0.86, 0.7), iconSize: 26, radius: 12, magnify: false, splitStart: false, splitTray: true, startIcon: "grid", startMenu: "full", previews: false, peek: false },
    clock: { show: "time", hours: "24" },
    widgets: [rigs(["cpu", "gpu", "ram"]), pads()],
  },
  {
    id: "stealth",
    gaming: true,
    colors: ["#39ff14", "#00e5ff", "#ff1744", "#ffc400", "#a259ff", "#ffffff"],
    base: "minimal",
    // Almost nothing: a small black pill with a faint thread of neon; the peripherals only when one runs low.
    set: { style: "custom", glass: neonGlass("#000000", 0.95, 0.35), iconSize: 22, radius: 12, hoverLabel: false, previews: false, peek: false, startIcon: "dots", notifyPanel: "lumbak", notifyCalendar: false },
    clock: { show: "time", hours: "24", weekday: false },
    widgets: [rigs(), pads(true)],
  },
];

/** The settings after `th`: the defaults (a fresh install's), its design, then its own keys;
 *  `color`, one of its `colors` (or any), as the accent. */
export function applyTheme(s: Settings, th: Theme, color?: string): Settings {
  const fresh = parseSettings(null);
  // The bar's folders are pins (their apps are pinned by being in them): kept, as the dock's pins are.
  let out: Settings = { ...fresh, lang: s.lang, updates: s.updates, startImage: s.startImage, notifyBanners: s.notifyBanners, notifyCorner: s.notifyCorner, notifySound: s.notifySound, folders: s.folders };
  const tp = TEMPLATES.find((t) => t.id === th.base);
  if (tp) out = applyTemplate(out, tp);
  out = { ...out, ...th.set };
  if (th.set.style && th.set.style !== "custom") out.glass = { ...STYLES[th.set.style].glass };
  if (th.set.glass) out.glass = { ...th.set.glass };
  const accent = color ?? th.colors?.[0];
  if (accent) out.accent = accent;
  out.widgets = [
    ...out.widgets.map((w) => (w.type === "clock" && th.clock ? { ...w, opts: { ...w.opts, ...th.clock } } : w)),
    // Fixed ids: the same template gives the same widgets (no new bubble each time it's previewed).
    ...(th.widgets ?? []).map(({ type, group, opts }) => {
      const w = newWidget(type);
      return { ...w, id: `${type}-${th.id}`, ...(group ? { group: `${group}-${th.id}` } : {}), opts: deep(w.opts, opts ?? {}) };
    }),
  ];
  return out;
}

/** `b` over `a`, objects merged key by key (a widget's nested options keep their other defaults). */
function deep(a: any, b: any): any {
  if (!a || typeof a !== "object" || Array.isArray(a) || !b || typeof b !== "object" || Array.isArray(b)) return b;
  return Object.fromEntries([...new Set([...Object.keys(a), ...Object.keys(b)])].map((k) => [k, k in b ? deep(a[k], b[k]) : a[k]]));
}
