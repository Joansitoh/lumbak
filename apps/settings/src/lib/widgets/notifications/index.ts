import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The notifications bell's options (`traySystem.notifications.opts`, wherever it is): keep it in
 *  step with options.json. Rust reads them in apps/dock/src/widgets/notifications.rs (`look`). */
export type NotificationsOpts = {
  /** How many notifications wait, written on the bell. */
  count: boolean;
  /** Shown with no notifications and Do not disturb off too, as Windows 11 does. */
  always: boolean;
};

const { defaults, migrate } = fromSchema<NotificationsOpts>(asSchema(options));

export const notifications: WidgetDef<NotificationsOpts> = {
  type: "notifications",
  nameKey: "notifications.name",
  descKey: "notifications.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M6 16.5V11a6 6 0 0 1 12 0v5.5l1.5 1.5h-15z M10 20.5a2 2 0 0 0 4 0"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  // No PopSettings: the bell has no panel (its hover is its tooltip; TrayIconEditor `nopanel`).
  sysIcon: "notifications",
};
