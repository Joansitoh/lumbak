import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

/** The "show desktop" widget's options: keep it in step with options.json. Rust reads them in
 *  apps/dock/src/widgets/desktop.rs. */
export type DesktopOpts = {
  /** The bar's slim pill (as its own strip on a floating bar) or a desktop icon. */
  look: "pill" | "icon";
};

const { defaults, migrate } = fromSchema<DesktopOpts>(asSchema(options));

export const desktop: WidgetDef<DesktopOpts> = {
  type: "desktop",
  nameKey: "desktop.name",
  descKey: "desktop.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M5 4.5h14a1.5 1.5 0 0 1 1.5 1.5v9a1.5 1.5 0 0 1-1.5 1.5H5A1.5 1.5 0 0 1 3.5 15V6A1.5 1.5 0 0 1 5 4.5z M9 20h6 M12 16.5V20"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  // No PopSettings: it has no panel, only its click.
};
