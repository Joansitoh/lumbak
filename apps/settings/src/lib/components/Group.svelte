<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, children }: { title?: string; children: Snippet } = $props();
</script>

<div class="wrap">
  {#if title}<h3>{title}</h3>{/if}
  <div class="group">{@render children()}</div>
</div>

<style>
  .wrap + :global(.wrap) {
    margin-top: 22px;
  }
  h3 {
    margin: 0 0 8px 4px;
    font-size: 12px;
    font-weight: 600;
    color: var(--text-2);
  }
  .group {
    border-radius: 12px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.12);
  }
</style>
