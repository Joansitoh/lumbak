import { fetchSettings } from "$lib/settings";
import { cfg } from "$lib/settings-app/state.svelte";

// settings.json before the page mounts, so its save effect never writes the defaults over it.
export const load = () => fetchSettings(cfg);
