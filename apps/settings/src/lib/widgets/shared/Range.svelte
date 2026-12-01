<script lang="ts">
  // The slider ON THE BAR (the sound card's volume slider): a 6 px track that fills with the accent
  // and a 12 px knob. Panels use PopSlider.svelte, the dock's PopSlider.
  let {
    value,
    label,
    muted = false,
    onchange,
  }: { value: number; label: string; muted?: boolean; onchange?: (v: number) => void } = $props();
</script>

<input
  type="range"
  min="0"
  max="100"
  aria-label={label}
  class:muted
  value={Math.round(value * 100)}
  style:--p={value}
  oninput={(e) => onchange?.(+e.currentTarget.value / 100)}
/>

<style>
  input {
    width: 100%;
    height: 14px;
    margin: 0;
    appearance: none;
    background: none;
  }
  input::-webkit-slider-runnable-track {
    height: 6px;
    border-radius: 3px;
    /* The fill ends under the thumb's centre, not at the raw percentage. */
    background: linear-gradient(
      to right,
      var(--accent, #4f9dff) calc(6px + (100% - 12px) * var(--p)),
      rgb(255 255 255 / 0.12) 0
    );
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 12px;
    height: 12px;
    margin-top: -3px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.5);
    transition: scale 0.12s;
  }
  input:hover::-webkit-slider-thumb {
    scale: 1.2;
  }
  .muted {
    opacity: 0.4;
  }
</style>
