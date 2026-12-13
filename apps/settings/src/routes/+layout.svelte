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

<!-- Both windows' (Settings and the quick widget editor) colours, type and scrollbars. -->
<style>
  :global(:root) {
    --bg: #1c1d22;
    --surface: rgb(255 255 255 / 0.045);
    --line: rgb(255 255 255 / 0.075);
    --text: #f2f3f6;
    --text-2: rgb(242 243 246 / 0.62);
    --text-3: rgb(242 243 246 / 0.4);
    --display: "Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif;
    color-scheme: dark;
  }
  :global(html, body) {
    margin: 0;
    height: 100%;
    background: var(--bg);
    color: var(--text);
    font: 13px/1.4 "Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif;
    user-select: none;
    -webkit-font-smoothing: antialiased;
  }
  :global(::-webkit-scrollbar) {
    width: 10px;
  }
  :global(::-webkit-scrollbar-thumb) {
    border: 3px solid transparent;
    border-radius: 5px;
    background: rgb(255 255 255 / 0.14) padding-box;
  }
  :global(::-webkit-scrollbar-thumb:hover) {
    background-color: rgb(255 255 255 / 0.24);
  }
  @media (prefers-reduced-motion: reduce) {
    :global(*, *::before, *::after) {
      transition-duration: 0s !important;
      animation-duration: 0s !important;
    }
  }
</style>
