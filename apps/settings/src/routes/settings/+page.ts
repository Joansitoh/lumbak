import { fetchSettings } from "$lib/settings";
import { cfg } from "$lib/pages/state.svelte";
import { loadWidgets } from "$lib/widgets";

// settings.json before the page mounts, so its save effect never writes the defaults over it.
// The widget types first (each on its own: one that fails is shown as failed, the rest work),
// for their options' migrations.
export const load = async () => {
  await loadWidgets();
  await fetchSettings(cfg);
};
