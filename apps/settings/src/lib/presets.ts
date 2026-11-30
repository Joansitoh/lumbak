// Designs ("templates"): layout only for lumbak's own (never the glass or the accent); the Windows
// natives (`native`) also set the style, to look like that Windows. Each is one fixed set of
// settings; the active one is whichever template's `match` keys equal the current settings.
import type { Settings } from "./settings";
import { STYLES } from "./glass";
import type { ClockOpts } from "./widgets/clock";

type Patch = Partial<Settings>;
/** `match`: the few shape keys that identify the template, so tweaking icon size or radius keeps it selected. */
export type Template = { id: string; native?: boolean; match: Patch; set: Patch; clock: Partial<ClockOpts> };

const solo = { spread: false, splitStart: false, splitTray: false } satisfies Patch;

// How tiles react and show open apps: lumbak's own, or Windows 7's taskbar buttons.
const modern = { hoverLabel: true, hoverStyle: "slide", indicator: "dots", showDesktop: false, trayStyle: "modern" } satisfies Patch;
const aero = { hoverLabel: false, hoverStyle: "button", indicator: "button", showDesktop: true, trayStyle: "win7", previews: true, previewDelay: 400 } satisfies Patch;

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
    id: "win10",
    native: true,
    match: { align: "left", floating: false, indicator: "line", startMenu: "win10" },
    set: { ...flat, ...modern, showDesktop: true, align: "left", startIcon: "win10", startMenu: "win10", indicator: "line", hoverLabel: false, previews: true, previewDelay: 400, style: "black", glass: { ...STYLES.black.glass } },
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
    clock: { show: "time" },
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
  return out;
}
