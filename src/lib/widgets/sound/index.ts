import "./i18n";
import type { WidgetDef } from "../types";
import View from "./View.svelte";
import Settings from "./Settings.svelte";

export type SoundOpts = {
  showValue: boolean;
  /** Microphone mute button next to the volume. */
  showMic: boolean;
};

const defaults = (): SoundOpts => ({ showValue: true, showMic: false });

export const sound: WidgetDef<SoundOpts> = {
  type: "sound",
  nameKey: "sound.name",
  descKey: "sound.desc",
  category: "media",
  icon: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9.5h3.5L12 5.5v13l-4.5-4H4z"/><path d="M15.5 9a4.5 4.5 0 0 1 0 6M18 6.5a8 8 0 0 1 0 11"/></svg>`,
  defaults,
  migrate: (o) => ({ ...defaults(), ...o }),
  View,
  Settings,
};
