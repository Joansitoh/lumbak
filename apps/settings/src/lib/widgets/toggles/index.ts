import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";
import { TOGGLES, type ToggleId } from "./icons";

/** The instance's options (`opts`): keep it in step with options.json. Rust reads them in apps/dock/src/widgets/toggles.rs. */
export type TogglesOpts = {
  /** Switches on the bar, in order. */
  items: ToggleId[];
  /** Those of `items` shown only while on (a muted microphone, keep awake...). */
  onlyActive: ToggleId[];
  /** Switches in the hover panel (always in the standard order, `TOGGLES`). */
  panel: ToggleId[];
  /** The bar's icons, px; 0: the tray's icon size (its buttons match the tray's). */
  iconSize: number;
  /** Keep awake holds the screen on too. */
  screen: boolean;
};

const { defaults, migrate: normalize } = fromSchema<TogglesOpts>(asSchema(options));
const known = (l: unknown) => (Array.isArray(l) ? l.filter((x): x is ToggleId => (TOGGLES as readonly string[]).includes(x)) : []);

export const toggles: WidgetDef<TogglesOpts> = {
  type: "toggles",
  nameKey: "toggles.name",
  descKey: "toggles.desc",
  category: "system",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M7 7.5h10a4.5 4.5 0 0 1 0 9H7a4.5 4.5 0 0 1 0-9z"/><circle cx="16.5" cy="12" r="2"/></svg>`,
  defaults,
  migrate(o: any): TogglesOpts {
    const n = normalize(o);
    const ids = (l: unknown) => [...new Set(known(l))];
    return { ...n, items: ids(n.items), onlyActive: ids(n.onlyActive), panel: ids(n.panel) };
  },
  View,
  Settings,
  PopSettings,
};
