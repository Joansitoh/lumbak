// The settings being edited, shared by every section. Mutate in place; the page saves it.
// Defaults until the settings route's load() patches in settings.json (before the page mounts).
import { invoke } from "@tauri-apps/api/core";
import { pushState, replaceState } from "$app/navigation";
import { page } from "$app/state";
import { parseSettings } from "$lib/settings";

export const cfg = $state(parseSettings(null));

/** Set from a dock's menu: the widget to open on the Widgets page ("Configure…"), and the
 *  Windows icon to scroll to on the Tray page ("Customize this icon…": volume, network, power). */
export const focus = $state<{ widget: string | null; tray: string | null }>({ widget: null, tray: null });

/** Back and forward as in any Windows app (the mouse's side buttons, Alt+← / Alt+→): each page,
 *  and each view opened in one, is a history entry (SvelteKit's shallow routing). `page`: an
 *  index into the settings route's SECTIONS; `view`: "gallery", "widget:<id>" or "tray:<key>". */
export const nav = {
  get page() {
    return page.state.page ?? 0;
  },
  get view() {
    return page.state.view ?? null;
  },
};
export function navigate(to: number, view: string | null = null) {
  if (to !== nav.page || view !== nav.view) pushState("", { page: to, view });
}
/** Swap the open view for another, in place in history. */
export function replaceView(view: string) {
  replaceState("", { page: nav.page, view });
}
/** Leave the open view: back to the entry it was opened from (forward opens it again). */
export function closeView() {
  if (nav.view) history.back();
}

/** The tray's icon size in px: its own, else the style's (Windows 7 16, the rest 18), as the dock
 *  draws it (apps/dock/src/tray.rs). For widget previews that follow it (`ViewProps.trayIcon`). */
export const trayIcon = () => (cfg.trayIconSize > 0 ? Math.max(12, cfg.trayIconSize) : cfg.trayStyle !== "modern" ? 16 : 18);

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
