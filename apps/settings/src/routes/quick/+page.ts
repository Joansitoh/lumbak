import { fetchSettings } from "$lib/settings";
import { cfg } from "$lib/pages/state.svelte";
import { loadWidgets } from "$lib/widgets";

// As the Settings page: the widget types (for their options' migrations), then settings.json.
export const load = async () => {
  await loadWidgets();
  await fetchSettings(cfg);
};
