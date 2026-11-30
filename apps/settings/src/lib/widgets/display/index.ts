import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/display.rs).

/** Options of the hover popover (`opts.hover`). It has one section per monitor with its
 *  brightness; each switch here adds a control, shown only on the monitors that support it. */
export type DisplayHover = {
  contrast: boolean;
  /** The monitor's own speakers (volume and mute). */
  volume: boolean;
  /** Input source picker (DisplayPort, HDMI, USB-C...). */
  input: boolean;
  /** Refresh rate picker. */
  refresh: boolean;
  /** HDR on / off. */
  hdr: boolean;
  /** Color presets (sRGB, 6500K, user modes...). */
  preset: boolean;
  /** A button that puts the monitor to sleep. */
  power: boolean;
  /** Scrolling over a monitor changes its brightness. */
  wheel: boolean;
};

/** Card options at the top level, popover options in `hover`. */
export type DisplayOpts = {
  /** The hover popover (off by default; the dock reads it for every widget type). */
  pop: boolean;
  showValue: boolean;
  /** Highlight pill when the pointer is over the card (off by default). */
  highlight: boolean;
  /** Scrolling over the card changes the brightness, by this many % per notch... */
  wheel: boolean;
  wheelStep: number;
  /** What a click on the card does: open Windows' display settings, or nothing. */
  click: "settings" | "none";
  /** ...of every monitor (false: only the main one). */
  wheelAll: boolean;
  hover: DisplayHover;
};

const { defaults, migrate } = fromSchema<DisplayOpts>(asSchema(options));

export const display: WidgetDef<DisplayOpts> = {
  type: "display",
  nameKey: "display.name",
  descKey: "display.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3.75"/><path d="M12 3v1.5M12 19.5V21M3 12h1.5M19.5 12H21M5.64 5.64l1.06 1.06M17.3 17.3l1.06 1.06M5.64 18.36l1.06-1.06M17.3 6.7l1.06-1.06"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  PopSettings,
};
