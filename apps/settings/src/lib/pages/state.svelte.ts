// The settings being edited, shared by every section. Mutate in place; the page saves it.
// Defaults until the settings route's load() patches in settings.json (before the page mounts).
import { invoke } from "@tauri-apps/api/core";
import { parseSettings } from "$lib/settings";

export const cfg = $state(parseSettings(null));

/** Set from a dock's menu: the widget to open on the Widgets page ("Configure…"), and the
 *  Windows icon to scroll to on the Tray page ("Customize this icon…": volume, network, power). */
export const focus = $state<{ widget: string | null; tray: string | null }>({ widget: null, tray: null });

/** Svelte transition durations: 0 when the system asks for reduced motion. */
const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
export const ms = (n: number) => (reduced ? 0 : n);

export type Update = { version: string; nightly: boolean; url: string };

/** The last update check: a newer version on the chosen channel (the sidebar card shows it). */
export const upd = $state<{ found: Update | null; checking: boolean; done: boolean; failed: boolean }>({
  found: null,
  checking: false,
  done: false,
  failed: false,
});

/** Ask GitHub Releases (crates/core/src/update.rs). A reply for a channel no longer chosen is dropped. */
export async function checkUpdates() {
  const nightly = cfg.updates !== "stable";
  upd.checking = true;
  try {
    const u = await invoke<Update | null>("update_check", { nightly });
    if (nightly === (cfg.updates !== "stable")) Object.assign(upd, { found: u, failed: false, done: true });
  } catch {
    Object.assign(upd, { failed: true, done: true });
  } finally {
    upd.checking = false;
  }
}
