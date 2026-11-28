<script lang="ts" generics="K extends string">
  // A picker with an order: the switched-on rows come first, in display order (arrows move them).
  import { Row, Switch } from "$lib/components";
  import { t } from "$lib/i18n.svelte";

  let {
    list = $bindable(),
    all,
    label,
    why = () => null,
  }: { list: K[]; all: readonly K[]; label: (k: K) => string; why?: (k: K) => string | null } = $props();

  const rows = $derived([...list, ...all.filter((k) => !list.includes(k))]);
  const move = (k: K, d: number) => {
    const i = list.indexOf(k);
    const j = i + d;
    if (j < 0 || j >= list.length) return;
    const next = [...list];
    [next[i], next[j]] = [next[j], next[i]];
    list = next;
  };
</script>

{#each rows as k (k)}
  {@const on = list.includes(k)}
  {@const reason = why(k)}
  <Row label={label(k)} hint={reason ?? undefined} disabled={!!reason}>
    <span class="end">
      {#if on}
        <button class="arrow" title={t("system.up")} disabled={list.indexOf(k) === 0} onclick={() => move(k, -1)}>↑</button>
        <button class="arrow" title={t("system.down")} disabled={list.indexOf(k) === list.length - 1} onclick={() => move(k, 1)}>↓</button>
      {/if}
      <Switch bind:checked={() => on, (v) => (list = v ? [...list.filter((x) => x !== k), k] : list.filter((x) => x !== k))} disabled={!!reason} />
    </span>
  </Row>
{/each}

<style>
  .end {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }
  .arrow {
    width: 26px;
    height: 26px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .arrow:disabled {
    opacity: 0.3;
    cursor: default;
  }
</style>
