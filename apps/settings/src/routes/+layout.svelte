<script lang="ts">
  // Rendering failed somewhere no closer boundary caught (widgets have their own: WidgetSafe):
  // the error and a retry instead of a blank window.
  import type { Snippet } from "svelte";
  import Failed from "./Failed.svelte";

  let { children }: { children: Snippet } = $props();
  const text = (e: unknown) => (e instanceof Error ? `${e.name}: ${e.message}${e.stack ? "\n\n" + e.stack : ""}` : String(e));

  // An app, not a web page: no browser menu (Back, Reload, Save as, Print…) except the text one
  // in a text field, and none of the browser's page shortcuts.
  const editable = (t: EventTarget | null) => t instanceof HTMLElement && (t.isContentEditable || !!t.closest("input, textarea"));
  function menu(e: MouseEvent) {
    if (!editable(e.target)) e.preventDefault();
  }
  function keys(e: KeyboardEvent) {
    const k = e.key.toLowerCase();
    if (e.key === "F5" || e.key === "F7" || ((e.ctrlKey || e.metaKey) && ["r", "p", "s", "u", "g", "j"].includes(k)) || (e.ctrlKey && e.shiftKey && ["i", "j", "c"].includes(k))) e.preventDefault();
  }
</script>

<svelte:window oncontextmenu={menu} onkeydown={keys} />

<svelte:boundary onerror={(e) => console.error(e)}>
  {@render children()}
  {#snippet failed(error)}
    <Failed text={text(error)} />
  {/snippet}
</svelte:boundary>
