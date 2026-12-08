import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";
import { asSchema, fromSchema } from "../shared/schema";
import options from "./options.json";

// Keep these types in step with options.json (Rust reads it in apps/dock/src/widgets/sound.rs).

/** Options of the hover popover (`opts.hover`); nothing here changes the icon. */
export type SoundHover = {
  /** The header: the output device in use (when there is no output dropdown). */
  head: boolean;
  /** The master block: clicking its speaker mutes, its slider, its number (the block is gone if all three are off). */
  mute: boolean;
  slider: boolean;
  value: boolean;
  /** The outputs in a dropdown at the top (only with more than one). */
  devices: boolean;
  /** Microphone switch row. */
  mic: boolean;
  /** Per-app mixer: all of it, clicking an app's icon mutes it, its numbers, how many apps (0 = all)
   *  and how many in view (the rest scroll). */
  apps: boolean;
  appMute: boolean;
  appValue: boolean;
  appsMax: number;
  appsRows: number;
  /** Scrolling over the popover changes the volume, by this many % per notch. */
  wheel: boolean;
  wheelStep: number;
  /** The footer's link to Windows' volume settings. */
  link: boolean;
};

/** The tray volume icon's options (`traySystem.volume.opts`, wherever the icon is): its own at the
 *  top level, the popover's in `hover`. */
export type SoundOpts = {
  /** Beside the icon: nothing, or the volume. */
  text: "none" | "value";
  /** Scrolling over the icon changes the volume, by this many % per notch. */
  wheel: boolean;
  wheelStep: number;
  hover: SoundHover;
};

const base = fromSchema<SoundOpts>(asSchema(options));
const { defaults } = base;

/** The old widget's card options go (core::settings mapped what the icon keeps: the percentage as
 *  `text`, the click and the panel switch into `traySystem.volume`). */
const OLD = ["pop", "showValue", "showMic", "showSlider", "sliderWidth", "showDevice", "icon", "click"];
function migrate(o: unknown): SoundOpts {
  const out = base.migrate(o) as Record<string, unknown>;
  for (const k of OLD) delete out[k];
  return out as SoundOpts;
}

export const sound: WidgetDef<SoundOpts> = {
  type: "sound",
  nameKey: "sound.name",
  descKey: "sound.desc",
  category: "media",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/></svg>`,
  defaults,
  migrate,
  View,
  Settings,
  PopSettings,
  // sound.rs `pop` (`geo` gives no height): no part on, no panel.
  popEmpty: ({ hover: h }) => !(h.head || h.mute || h.slider || h.value || h.devices || h.mic || h.apps || h.link),
  sysIcon: "volume",
};
