// Folders of pinned apps (settings `folders`): what the Folders page and the dock's preview share.
import { invoke } from "@tauri-apps/api/core";
import { lookIcon, shownLook } from "./AppLookEditor.svelte";
import { cfg } from "./state.svelte";
import { ALL_APPS, type Folder } from "$lib/settings";

/** The folders open in the preview above the page (DockPreview, not its mini cards): a click on
 *  one, or the Folders page opening the one being edited. Demo folders' ids are `DEMO`'s. */
export const fopen = $state<{ ids: string[] }>({ ids: [] });

/** Open or close `id` in the preview; opening one closes the others unless `folderSingle` is off. */
export function toggleFolder(id: string, on = !fopen.ids.includes(id)) {
  if (!on) fopen.ids = fopen.ids.filter((x) => x !== id);
  else if (!fopen.ids.includes(id)) fopen.ids = cfg.folderSingle ? [id] : [...fopen.ids, id];
}

/** The demo folders the preview shows on the Folders page while the user has none (invented apps:
 *  the preview's coloured tiles). */
export const DEMO = ["demo-a", "demo-b"] as const;

/** The CSS colour a folder's `color` stands for; "" (the bar's glass) gives "". */
export const folderColor = (c: string, accent: string) => (c === "accent" ? accent : c.startsWith("#") ? c : "");

const drawn = new Map<string, string>();
/** An emoji drawn as the dock wants a folder's icon: a 128 × 128 PNG data URL (its software renderer
 *  can't draw colour emoji; it decodes PNG only). Each drawn once. */
export function emojiIcon(emoji: string): string {
  const had = drawn.get(emoji);
  if (had) return had;
  const c = document.createElement("canvas");
  c.width = c.height = 128;
  const g = c.getContext("2d")!;
  g.font = '100px "Segoe UI Emoji", "Segoe UI Symbol", sans-serif';
  g.textAlign = "center";
  g.textBaseline = "middle";
  // Segoe UI Emoji sits a little high in its em box: nudged down to look centred.
  g.fillText(emoji, 64, 72);
  const url = c.toDataURL("image/png");
  drawn.set(emoji, url);
  return url;
}

/** Put `app` in folder `id` (at the end), taking it out of any other: an app is in one folder at most. */
export function addToFolder(id: string, app: string) {
  const same = (k: string) => k.toLowerCase() === app.toLowerCase();
  cfg.folders = cfg.folders.map((f) => {
    const apps = f.apps.filter((k) => !same(k));
    return f.id === id ? { ...f, apps: [...apps, app] } : apps.length === f.apps.length ? f : { ...f, apps };
  });
}

/** The folder holding `app`, if any. */
export const folderOf = (app: string): Folder | undefined => cfg.folders.find((f) => f.apps.some((k) => k.toLowerCase() === app.toLowerCase()));

/** Apps' icons as the bar draws them (their own look if they have one), fetched once each: ask
 *  with `wantIcons` from an effect, read `appIcons[key]` (null until it comes). */
export const appIcons = $state<Record<string, string | null>>({});
export function wantIcons(keys: string[]) {
  for (const k of keys) {
    if (k in appIcons) continue;
    appIcons[k] = null;
    const look = cfg.appLooks[k] || cfg.appLooks[ALL_APPS] ? shownLook(k) : null;
    (look ? lookIcon(k, look, cfg.accent) : invoke<string | null>("app_icon", { app: k }).catch(() => null)).then((u) => (appIcons[k] = u));
  }
}
