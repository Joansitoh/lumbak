<script lang="ts">
  // A widget's own UI (its preview, its options tabs), fenced: if it throws while rendering, only
  // this box shows the error, the rest of Settings keeps working. `compact`: previews, its icon with
  // a warning dot (the error in the tooltip). Loading errors: widgets/index.ts.
  import type { Snippet } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { errorText } from "$lib/widgets";

  let { children, name, icon = "", compact = false }: { children: Snippet; name: string; icon?: string; compact?: boolean } = $props();
</script>

<svelte:boundary onerror={(e) => console.error(`widget ${name}`, e)}>
  {@render children()}
  {#snippet failed(error, reset)}
    {#if compact}
      <span class="mini" title="{t('app.widgets.failed')}: {errorText(error)}">{@html icon}<i>!</i></span>
    {:else}
      <div class="failed" role="alert">
        <b>{t("app.widgets.failed")}</b>
        <code>{errorText(error)}</code>
        <p>{t("app.widgets.failed.hint")}</p>
        <button onclick={reset}>{t("app.widgets.retry")}</button>
      </div>
    {/if}
  {/snippet}
</svelte:boundary>

<style>
  .mini {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: var(--i, 26px);
    height: var(--i, 26px);
  }
  .mini :global(svg) {
    width: 70%;
    height: 70%;
  }
  .mini i {
    position: absolute;
    right: -2px;
    bottom: -2px;
    display: grid;
    place-items: center;
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background: #e5534b;
    color: #fff;
    font: 700 9px/1 system-ui;
    font-style: normal;
  }
  .failed {
    display: grid;
    gap: 6px;
    justify-items: start;
    margin: 12px 0;
    padding: 12px 14px;
    border-radius: 12px;
    border: 1px solid color-mix(in srgb, #e5534b 45%, transparent);
    background: color-mix(in srgb, #e5534b 10%, transparent);
  }
  .failed code {
    font-size: 12px;
    opacity: 0.85;
    white-space: pre-wrap;
    word-break: break-word;
  }
  .failed p {
    margin: 0;
    font-size: 12px;
    opacity: 0.75;
  }
  .failed button {
    padding: 4px 12px;
    border-radius: 8px;
    border: 1px solid currentColor;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 12px;
    cursor: pointer;
  }
</style>
