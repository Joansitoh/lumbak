import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The panel's parts (`traySystem.network.opts.hover`). */
export type NetworkHover = {
  /** The connection's name (the Wi-Fi's), its signal and whether it reaches the Internet. */
  status: boolean;
  ip: boolean;
  /** Download and upload, live while the panel is open. */
  speed: boolean;
  /** Buttons: Wi-Fi on / off, Windows' list of Wi-Fi networks (both need a Wi-Fi adapter). */
  wifi: boolean;
  networks: boolean;
  /** Link to Windows' network settings. */
  link: boolean;
};

/** The panel's parts, in its order. */
export const NETWORK_PARTS = ["status", "ip", "speed", "wifi", "networks", "link"] as const satisfies readonly (keyof NetworkHover)[];

/** The tray network icon's options (`traySystem.network.opts`, wherever the icon is): keep it in
 *  step with options.json. Rust reads them in apps/dock/src/widgets/network.rs (`look`, the panel). */
export type NetworkOpts = {
  /** Beside the icon: nothing, or the connection's name. */
  text: "none" | "name";
  hover: NetworkHover;
};

const base = fromSchema<NetworkOpts>(asSchema(options));
const { defaults } = base;

/** The old widget's click goes (the icon's is `traySystem.network.click`; core::settings mapped it). */
function migrate(o: unknown): NetworkOpts {
  const out = base.migrate(o) as Record<string, unknown>;
  delete out.click;
  return out as NetworkOpts;
}

export const network: WidgetDef<NetworkOpts> = {
  type: "network",
  nameKey: "network.name",
  descKey: "network.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M2.5 9a14 14 0 0 1 19 0"/><path d="M5.5 12.5a9.5 9.5 0 0 1 13 0"/><path d="M8.7 16a5 5 0 0 1 6.6 0"/><path d="M12 19.2h.01"/></svg>`,
  defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  PopSettings,
  // network.rs `pop`: no section on, no panel.
  popEmpty: (o) => NETWORK_PARTS.every((k) => !o.hover[k]),
  sysIcon: "network",
};
