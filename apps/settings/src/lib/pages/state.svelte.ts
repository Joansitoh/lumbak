// The settings being edited, shared by every section. Mutate in place; the page saves it.
// Defaults until the settings route's load() patches in settings.json (before the page mounts).
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { pushState, replaceState } from "$app/navigation";
import { page } from "$app/state";
import { t } from "$lib/i18n.svelte";
import { rgb } from "$lib/glass";
import { flushSettings, parseSettings } from "$lib/settings";

export const cfg = $state(parseSettings(null));

/** Set from a dock's menu: the widget to open on the Widgets page ("Configure…"), and the
 *  Windows icon to scroll to on the Tray page ("Customize this icon…": volume, network, power), and
 *  the app whose icon and name to edit on the Dock page ("Customize icon and name…": its app key). */
export const focus = $state<{ widget: string | null; tray: string | null; app: string | null }>({ widget: null, tray: null, app: null });

/** A sheet over the whole window: the first-time welcome or the news (`--settings welcome|news`,
 *  the dock's notifications: apps/dock/src/intro.rs; General reopens them). */
export const sheet = $state<{ open: "welcome" | "news" | null }>({ open: null });

/** Back and forward as in any Windows app (the mouse's side buttons, Alt+← / Alt+→): each page,
 *  and each view opened in one, is a history entry (SvelteKit's shallow routing). `page`: an
 *  index into the settings route's SECTIONS; `view`: "gallery", "widget:<id>", "tray:<key>" or "app:<app key>". */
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

/** Text on accent-coloured buttons (`--on-accent`): dark on light accents. */
export function onAccent() {
  const [r, g, b] = rgb(cfg.accent);
  return 0.299 * r + 0.587 * g + 0.114 * b > 0.62 ? "#15161a" : "#fff";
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

/**
 * An update or a reinstall under way (the sidebar's card, General's Reinstall): which button asked
 * for it, the download's share (0..1; null while the size is unknown), then the installer running.
 * It runs with no window and closes Settings; Settings opens again on the new version. Failed: the
 * download or the installer stopped, this window is still here to say so.
 */
export const inst = $state<{ who: "update" | "reinstall" | null; phase: "idle" | "download" | "install" | "failed"; p: number | null }>({
  who: null,
  phase: "idle",
  p: null,
});

/** `cmd` ("update_install" / "reinstall", adapter.rs) with its args, following "update-progress". */
export async function runInstall(who: "update" | "reinstall", cmd: string, args: Record<string, unknown>) {
  if (inst.phase === "download" || inst.phase === "install") return;
  Object.assign(inst, { who, phase: "download", p: 0 });
  await flushSettings();
  const un = await listen<{ done: number; total: number | null; installing: boolean }>("update-progress", ({ payload: e }) => {
    if (e.installing) Object.assign(inst, { phase: "install", p: null });
    else inst.p = e.total ? Math.min(1, e.done / e.total) : null;
  });
  try {
    await invoke(cmd, args);
  } catch {
    Object.assign(inst, { phase: "failed", p: null });
  } finally {
    un();
  }
}

/** A button's fill (Button `progress`) and text while `who`'s install runs; null: not running. */
export function installLook(who: "update" | "reinstall"): { progress: number | "busy"; label: string } | null {
  if (inst.who !== who) return null;
  if (inst.phase === "download")
    return inst.p === null
      ? { progress: "busy", label: t("app.update.busy") }
      : { progress: inst.p, label: t("app.update.busyPct", { p: Math.round(inst.p * 100) }) };
  if (inst.phase === "install") return { progress: "busy", label: t("app.update.installing") };
  return null;
}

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
