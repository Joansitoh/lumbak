<script lang="ts">
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n.svelte";
  // `more`: rows tucked behind a "More options" disclosure at the bottom (`moreLabel` renames it).
  let { title, moreLabel, children, more }: { title?: string; moreLabel?: string; children: Snippet; more?: Snippet } = $props();
</script>

<div class="wrap">
  {#if title}<h3>{title}</h3>{/if}
  <div class="group">
    {@render children()}
    {#if more}
      <details class="more">
        <summary>
          {moreLabel ?? t("app.more")}
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            ><path d="M6 9l6 6 6-6" /></svg
          >
        </summary>
        {@render more()}
      </details>
    {/if}
  </div>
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
  .more {
    border-top: 1px solid var(--line);
  }
  summary {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 44px;
    padding: 10px 16px;
    box-sizing: border-box;
    list-style: none;
    color: var(--text-2);
    cursor: pointer;
    transition: color 0.15s ease-out;
  }
  summary::-webkit-details-marker {
    display: none;
  }
  summary:hover {
    color: var(--text);
  }
  summary:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: 12px;
  }
  .more[open] > summary {
    border-bottom: 1px solid var(--line);
  }
  summary svg {
    width: 16px;
    height: 16px;
    transition: rotate 0.2s ease-out;
  }
  .more[open] > summary svg {
    rotate: 180deg;
  }
</style>
