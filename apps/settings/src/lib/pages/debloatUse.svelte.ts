// Debloat's live figures (core shell/debloat.rs `usage`), shared by its page and the welcome: read
// every 3 s while one of them is open, never otherwise.
import { invoke } from "@tauri-apps/api/core";
import { cfg } from "./state.svelte";

/** One optimization's processes now, MB as Task Manager shows them: `full`, what they'd take in
 *  RAM awake ("Commit size"); `ram`, what they take now ("Memory"); `rested`: lumbak optimized them. */
export type Use = { running: boolean; rested: boolean; full: number; ram: number };

export const live = $state<{ use: Use[] }>({ use: [] });

let users = 0;
let timer: ReturnType<typeof setInterval>;
const read = () => invoke<Use[]>("debloat_usage").then((u) => (live.use = u), () => {});
/** Call from onMount: reads while mounted (returns the cleanup). */
export function watchUsage() {
  if (users++ === 0) {
    read();
    timer = setInterval(read, 3000);
  }
  return () => {
    if (--users === 0) clearInterval(timer);
  };
}

/** The four optimizations, in `usage`'s order. */
export const ROWS = [
  { key: "start", field: "debloatStart" },
  { key: "search", field: "debloatSearch" },
  { key: "widgets", field: "debloatWidgets" },
  { key: "copilot", field: "debloatCopilot" },
] as const;

/** Windows' Start is optimized only while lumbak's replaces it (else it's the one in use). */
export const offered = (i: number) => i !== 0 || cfg.startMenu !== "windows";
export const wanted = (i: number) => offered(i) && cfg[ROWS[i].field];

/** What lumbak frees now (`freed`), what those processes would take without it (`before`) and
 *  take now (`now`), and what the optimizations turned off would free (`could`). */
export function totals() {
  let freed = 0,
    before = 0,
    now = 0,
    could = 0;
  live.use.forEach((u, i) => {
    if (!u.running || !offered(i)) return;
    if (wanted(i) && u.rested) {
      freed += Math.max(0, u.full - u.ram);
      before += u.full;
      now += u.ram;
    } else if (!wanted(i)) could += u.ram;
  });
  return { freed, before, now, could };
}
