import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The instance's options (`opts`): keep it in step with options.json. Rust reads them in apps/dock/src/widgets/__kind__.rs. */
export type __Kind__Opts = { text: string };

const { defaults, migrate } = fromSchema<__Kind__Opts>(asSchema(options));

export const __kind__: WidgetDef<__Kind__Opts> = {
  type: "__kind__",
  nameKey: "__kind__.name",
  descKey: "__kind__.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="4" width="16" height="16" rx="3"/></svg>`,
  defaults,
  migrate, // fills in what an older version left out
  View,
  Settings,
  // PopSettings: options of the hover popover, if the widget has one.
};
