// What +error.svelte shows when something escapes everything else (a widget can't: see
// lib/widgets/index.ts and pages/WidgetSafe.svelte). SvelteKit's default is a bare "Internal
// Error": keep the real message, so the page says what broke.
import type { HandleClientError } from "@sveltejs/kit";

export const handleError: HandleClientError = ({ error, message }) => {
  console.error(error);
  const text = error instanceof Error ? `${error.name}: ${error.message}${error.stack ? `\n\n${error.stack}` : ""}` : String(error ?? message);
  return { message: text };
};
