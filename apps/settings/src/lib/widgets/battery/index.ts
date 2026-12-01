import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (`traySystem.power.opts.hover`). */
export type BatteryHover = {
  status: boolean;
  bar: boolean;
  time: boolean;
  power: boolean;
  saver: boolean;
  uptime: boolean;
  mode: boolean;
  /** The programs using the most CPU now, with their icons, in `topMax` rows, `topRows` to a column
   *  (more go on in another column beside them: shared/cols.ts). */
  top: boolean;
  topMax: number;
  topRows: number;
  link: boolean;
};

/** The panel's parts, in its order (`topMax` is how many rows `top` has, `topRows` how many to a column). */
export const BATTERY_PARTS = ["status", "bar", "time", "power", "saver", "uptime", "mode", "top", "link"] as const satisfies readonly (keyof BatteryHover)[];

/** The tray battery icon's options (`traySystem.power.opts`, wherever the icon is): keep it in step
 *  with options.json. Rust reads them in apps/dock/src/widgets/battery.rs (`look`, the panel) and
 *  draws the icon in crates/core/src/shell/sysicons.rs. */
export type BatteryOpts = {
  /** With the icon: nothing, the percentage on it or beside it, or the time left beside it (the
   *  percentage while plugged in). */
  text: "none" | "inside" | "beside" | "time";
  /** "auto": green plugged in, red at `crit` % or less, amber with energy saver on, else white;
   *  "level": green, amber at `warn` % or less, red at `crit` % or less; "mono": always white. */
  colors: "auto" | "level" | "mono";
  warn: number;
  crit: number;
  hover: BatteryHover;
};

const base = fromSchema<BatteryOpts>(asSchema(options));

/** The programs' list was `hover.apps` / `appsMax`, on by default, and every save stored that
 *  default: it can't be told from a choice. It's `top` now, off for everyone until turned on
 *  (it samples the CPU while the panel is open); the old keys go. So does the old widget's click
 *  (the icon's is `traySystem.power.click`; core::settings mapped it). */
function migrate(o: unknown): BatteryOpts {
  const out = base.migrate(o);
  const hover = out.hover as Record<string, unknown>;
  delete hover.apps;
  delete hover.appsMax;
  delete (out as Record<string, unknown>).click;
  return out;
}

export const battery: WidgetDef<BatteryOpts> = {
  type: "battery",
  nameKey: "battery.name",
  descKey: "battery.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 8.5A2.5 2.5 0 0 1 5.5 6h11A2.5 2.5 0 0 1 19 8.5v7a2.5 2.5 0 0 1-2.5 2.5h-11A2.5 2.5 0 0 1 3 15.5z"/><path d="M21 10.5v3"/><path d="M11.5 8.5 9 12.5h3l-1 3.5 3-4.5h-3z"/></svg>`,
  defaults: base.defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  PopSettings,
  // battery.rs `pop`: no section on, no panel (a PC without a battery has none either).
  popEmpty: (o) => BATTERY_PARTS.every((k) => !o.hover[k]),
  sysIcon: "power",
};
