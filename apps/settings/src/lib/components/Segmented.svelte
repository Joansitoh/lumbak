<script lang="ts" generics="T extends string | number">
  let {
    value = $bindable(),
    options,
  }: { value: T; options: { value: T; label: string; disabled?: boolean; why?: string }[] } = $props();

  const index = $derived(options.findIndex((o) => o.value === value));
</script>

<!-- Equal-width cells, so the indicator slides with pure CSS (no measuring). -->
<div class="seg" role="radiogroup" style:--n={options.length} style:--i={index}>
  <span class="pill" class:hidden={index < 0} aria-hidden="true"></span>
  {#each options as o (o.value)}
    <button role="radio" aria-checked={value === o.value} class:on={value === o.value} disabled={o.disabled} title={o.disabled ? o.why : undefined} onclick={() => (value = o.value)}>
      {o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    position: relative;
    display: inline-grid;
    grid-auto-flow: column;
    grid-auto-columns: 1fr;
    padding: 3px;
    border-radius: 9px;
    background: rgb(0 0 0 / 0.25);
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.06);
  }
  .pill {
    position: absolute;
    top: 3px;
    bottom: 3px;
    left: 3px;
    width: calc((100% - 6px) / var(--n));
    translate: calc(var(--i) * 100%) 0;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.15);
    box-shadow:
      0 1px 3px rgb(0 0 0 / 0.3),
      inset 0 1px 0 rgb(255 255 255 / 0.08);
    transition: translate 0.25s cubic-bezier(0.3, 1.2, 0.5, 1);
  }
  .hidden {
    opacity: 0;
  }
  button {
    position: relative;
    padding: 5px 14px;
    border: 0;
    border-radius: 6px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    white-space: nowrap;
    opacity: 0.65;
    cursor: pointer;
    transition: opacity 0.15s ease-out;
  }
  button:hover,
  button.on {
    opacity: 1;
  }
  button:disabled {
    opacity: 0.3;
    cursor: not-allowed;
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -1px;
  }
</style>
