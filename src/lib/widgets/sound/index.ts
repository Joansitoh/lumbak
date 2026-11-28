import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";
import PopSettings from "./PopSettings.svelte";

/** Options of the hover popover (`opts.hover`); nothing here changes the card. */
export type SoundHover = {
  /** The master row: round mute button, volume slider, number (the row is gone if all three are off). */
  mute: boolean;
  slider: boolean;
  value: boolean;
  /** Output device picker. */
  devices: boolean;
  /** Microphone mute row. */
  mic: boolean;
  /** Per-app mixer: all of it, its mute buttons, its numbers, and how many apps (0 = all). */
  apps: boolean;
  appMute: boolean;
  appValue: boolean;
  appsMax: number;
  /** Scrolling over the popover changes the volume, by this many % per notch. */
  wheel: boolean;
  wheelStep: number;
};

/** Card options at the top level, popover options in `hover`. */
export type SoundOpts = {
  showValue: boolean;
  /** Microphone mute button next to the volume. */
  showMic: boolean;
  /** A volume slider in the card, and its width in px. */
  showSlider: boolean;
  sliderWidth: number;
  /** Name of the output device in the card. */
  showDevice: boolean;
  icon: "waves" | "plain" | "filled";
  /** What clicking the speaker does: mute, open the Windows volume mixer, nothing. */
  click: "mute" | "settings" | "none";
  /** Scrolling over the card changes the volume, by this many % per notch. */
  wheel: boolean;
  wheelStep: number;
  hover: SoundHover;
};

const defaults = (): SoundOpts => ({
  showValue: true,
  showMic: false,
  showSlider: false,
  sliderWidth: 80,
  showDevice: false,
  icon: "waves",
  click: "mute",
  wheel: true,
  wheelStep: 2,
  hover: {
    mute: true,
    slider: true,
    value: true,
    devices: true,
    mic: false,
    apps: true,
    appMute: true,
    appValue: true,
    appsMax: 0,
    wheel: true,
    wheelStep: 2,
  },
});

export const sound: WidgetDef<SoundOpts> = {
  type: "sound",
  nameKey: "sound.name",
  descKey: "sound.desc",
  category: "media",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/></svg>`,
  defaults,
  // No old key was a popover option: just fill what is missing (the nested `hover` merged).
  migrate(o: any): SoundOpts {
    const d = defaults();
    o ??= {};
    return { ...d, ...o, hover: { ...d.hover, ...(o.hover && typeof o.hover === "object" ? o.hover : {}) } };
  },
  View,
  Settings,
  PopSettings,
};
