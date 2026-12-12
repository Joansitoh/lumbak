import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (`opts.hover`), in its order. */
export type PeripheralsHover = {
  /** One row per connected device: its kind, name and, when it can be read, its battery bar and percentage. */
  devices: boolean;
  /** Link to Windows' Bluetooth & devices settings, in the footer. */
  link: boolean;
};

export const PERIPHERALS_PARTS = ["devices", "link"] as const satisfies readonly (keyof PeripheralsHover)[];

/** The instance's options (`opts`): keep it in step with options.json. Rust reads them in
 *  apps/dock/src/widgets/peripherals.rs. */
export type PeripheralsOpts = {
  /** Each device's percentage beside its glyph on the card. */
  showValue: boolean;
  /** The card only while some device is at 20 % or less (else it takes no room). */
  onlyLow: boolean;
  hover: PeripheralsHover;
};

const { defaults, migrate } = fromSchema<PeripheralsOpts>(asSchema(options));

export const peripherals: WidgetDef<PeripheralsOpts> = {
  type: "peripherals",
  nameKey: "peripherals.name",
  descKey: "peripherals.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a5 5 0 0 1 5 5v8a5 5 0 0 1-10 0V8a5 5 0 0 1 5-5z M12 7v3"/></svg>`,
  defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  PopSettings,
  // peripherals.rs `pop`: no part on, no panel.
  popEmpty: (o) => PERIPHERALS_PARTS.every((k) => !o.hover[k]),
};
