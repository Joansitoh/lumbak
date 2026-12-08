import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (`traySystem.keyboard.opts.hover`); the list of layouts is always there. */
export type KeyboardHover = {
  /** Each layout's keyboard under its language ("Estados Unidos-Internacional"). */
  keyboard: boolean;
  /** Link to Windows' Language & region settings, in the footer. */
  link: boolean;
};

/** The tray language indicator's options (`traySystem.keyboard.opts`, wherever the icon is): keep
 *  it in step with options.json. Rust reads them in apps/dock/src/widgets/keyboard.rs (the panel,
 *  and `label` for the icon's text). */
export type KeyboardOpts = {
  /** The user's own text for a layout, by its id (the HKL in hex: core's `keyboard::Layout::id`);
   *  missing or blank: Windows' code, with the keyboard under it when a language has several. */
  labels: Record<string, string>;
  hover: KeyboardHover;
};

/** An installed layout, as Settings' backend lists them (`keyboard_layouts`, core's
 *  `keyboard::Layout`). */
export type KbdLayout = { id: string; code: string; tag: string; name: string; keyboard: string };

/** The longest text of the user's own (the icon stays about as wide as Windows' codes). */
export const LABEL_MAX = 5;

const { defaults, migrate } = fromSchema<KeyboardOpts>(asSchema(options));

export const keyboard: WidgetDef<KeyboardOpts> = {
  type: "keyboard",
  nameKey: "keyboard.name",
  descKey: "keyboard.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7.5h18v9H3z M6.5 10.5h.01 M9.5 10.5h.01 M12.5 10.5h.01 M15.5 10.5h.01 M17.5 13.5h.01 M7 13.5h8"/></svg>`,
  defaults,
  // Fills in what an older version left out; `labels` must be an object of strings.
  migrate: (o) => {
    const m = migrate(o);
    const l = m.labels;
    m.labels = l && typeof l === "object" && !Array.isArray(l) ? Object.fromEntries(Object.entries(l).filter(([, v]) => typeof v === "string")) : {};
    return m;
  },
  View,
  Settings,
  PopSettings,
  sysIcon: "keyboard",
};
