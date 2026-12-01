<script lang="ts">
  // Rendering failed somewhere no closer boundary caught (widgets have their own: WidgetSafe):
  // the error and a retry instead of a blank window.
  import type { Snippet } from "svelte";
  import Failed from "./Failed.svelte";

  let { children }: { children: Snippet } = $props();
  const text = (e: unknown) => (e instanceof Error ? `${e.name}: ${e.message}${e.stack ? "\n\n" + e.stack : ""}` : String(e));
</script>

<svelte:boundary onerror={(e) => console.error(e)}>
  {@render children()}
  {#snippet failed(error)}
    <Failed text={text(error)} />
  {/snippet}
</svelte:boundary>
