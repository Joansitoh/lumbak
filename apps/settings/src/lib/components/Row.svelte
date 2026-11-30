<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  let { label, hint, disabled = false, children }: { label: string; hint?: string; disabled?: boolean; children?: Snippet } =
    $props();
</script>

<div class="row" class:disabled>
  <div class="text">
    <span>{label}</span>
    <!-- A changed hint (confirmations, results) fades in instead of snapping. -->
    {#if hint}{#key hint}<small in:fade={{ duration: 180 }}>{hint}</small>{/key}{/if}
  </div>
  {@render children?.()}
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 8px 20px;
    min-height: 48px;
    padding: 10px 16px;
    box-sizing: border-box;
    transition: opacity 0.2s ease-out;
  }
  .row + :global(.row) {
    border-top: 1px solid var(--line);
  }
  .disabled {
    opacity: 0.45;
    pointer-events: none;
  }
  .text {
    flex: 1 1 180px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }
  small {
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
</style>
