// The settings being edited, shared by every section. Mutate in place; the page saves it.
import { loadSettings } from "$lib/settings";

export const cfg = $state(loadSettings());

/** Widget card to open (and scroll to) on the Widgets page: set from a dock's "Configure…". */
export const focus = $state<{ widget: string | null }>({ widget: null });

/** Svelte transition durations: 0 when the system asks for reduced motion. */
const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
export const ms = (n: number) => (reduced ? 0 : n);
