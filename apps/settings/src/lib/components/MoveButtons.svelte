<script lang="ts">
  // Up / down arrows that reorder an item in a list (its first can't go up, its last can't go
  // down). The labels are the buttons' tooltips and accessible names.
  let {
    first = false,
    last = false,
    onup,
    ondown,
    upLabel,
    downLabel,
  }: { first?: boolean; last?: boolean; onup: () => void; ondown: () => void; upLabel: string; downLabel: string } = $props();
</script>

<span class="moves">
  <button title={upLabel} aria-label={upLabel} disabled={first} onclick={onup}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 15l6-6 6 6" /></svg>
  </button>
  <button title={downLabel} aria-label={downLabel} disabled={last} onclick={ondown}>
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 9l6 6 6-6" /></svg>
  </button>
</span>

<style>
  .moves {
    display: inline-flex;
    gap: 4px;
  }
  button {
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 1px solid transparent;
    border-radius: 7px;
    background: none;
    color: var(--text-2);
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      color 0.15s ease-out;
  }
  button:hover:not(:disabled) {
    background: rgb(255 255 255 / 0.08);
    color: var(--text);
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
  }
  svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
