import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (`traySystem.bluetooth.opts.hover`). */
export type BluetoothHover = {
  /** "Bluetooth", whether it's on and how many devices are connected, with an on / off switch. */
  status: boolean;
  /** The connected devices. */
  devices: boolean;
  /** The paired devices that aren't connected (off by default, as Windows' Quick settings). */
  paired: boolean;
  /** Each connected device's battery, when Windows has it (with devices or paired on). */
  battery: boolean;
  /** Device rows to a column: more go on in another column beside them (shared/cols.ts). */
  devRows: number;
  /** Link to Windows' Bluetooth & devices settings. */
  link: boolean;
};

/** The parts that make a panel, in its order (`battery` and `devRows` are details of the device rows). */
export const BLUETOOTH_PARTS = ["status", "devices", "paired", "link"] as const satisfies readonly (keyof BluetoothHover)[];

/** The tray Bluetooth icon's options (`traySystem.bluetooth.opts`, wherever the icon is): keep it in
 *  step with options.json. Rust reads them in apps/dock/src/widgets/bluetooth.rs (the panel). */
export type BluetoothOpts = {
  hover: BluetoothHover;
};

const { defaults, migrate } = fromSchema<BluetoothOpts>(asSchema(options));

export const bluetooth: WidgetDef<BluetoothOpts> = {
  type: "bluetooth",
  nameKey: "bluetooth.name",
  descKey: "bluetooth.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 7.5l10 9-5 4.5V3l5 4.5-10 9"/></svg>`,
  defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  PopSettings,
  // bluetooth.rs `pop`: no section on, no panel.
  popEmpty: (o) => BLUETOOTH_PARTS.every((k) => !o.hover[k]),
  sysIcon: "bluetooth",
};
