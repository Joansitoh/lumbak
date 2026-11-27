<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 100,
    step = 1,
    format = (v: number) => String(v),
    disabled = false,
    warnFrom,
  }: {
    value?: number;
    min?: number;
    max?: number;
    step?: number;
    format?: (v: number) => string;
    disabled?: boolean;
    /** Values above this are costly: a tick marks it and the track beyond it turns amber. */
    warnFrom?: number;
  } = $props();

  const pos = (v: number) => `${((v - min) / (max - min || 1)) * 100}%`;
  const fill = $derived(pos(value));
</script>

<div
  class="slider"
  class:disabled
  class:warn={warnFrom != null}
  class:over={warnFrom != null && value > warnFrom}
  style:--fill={fill}
  style:--warn-at={warnFrom != null ? pos(warnFrom) : null}
>
  <input type="range" {min} {max} {step} {disabled} bind:value />
  <output>{format(value)}</output>
</div>

<style>
  .slider {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .disabled {
    opacity: 0.4;
  }
  input {
    width: 168px;
    height: 22px;
    margin: 0;
    background: none;
    appearance: none;
    cursor: pointer;
  }
  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent) var(--fill), rgb(255 255 255 / 0.14) var(--fill));
  }
  input::-webkit-slider-thumb {
    appearance: none;
    width: 16px;
    height: 16px;
    margin-top: -6px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.4);
    transition:
      scale 0.15s ease-out,
      box-shadow 0.15s ease-out;
  }
  .warn {
    --warn-c: #ffb02e;
  }
  /* A tick across the track at the threshold (the track paints over its middle). */
  .warn input {
    background: linear-gradient(
        to right,
        transparent calc(var(--warn-at) - 1px),
        color-mix(in srgb, var(--warn-c) 70%, transparent) 0 calc(var(--warn-at) + 1px),
        transparent 0
      )
      center / 100% 10px no-repeat;
  }
  /* Filled: accent up to the threshold, amber past it. Empty: plain, then faintly amber. */
  .warn input::-webkit-slider-runnable-track {
    background: linear-gradient(
      to right,
      var(--accent) min(var(--fill), var(--warn-at)),
      var(--warn-c) 0 var(--fill),
      rgb(255 255 255 / 0.14) 0 var(--warn-at),
      color-mix(in srgb, var(--warn-c) 22%, transparent) 0
    );
  }
  .over output {
    background: color-mix(in srgb, var(--warn-c) 14%, transparent);
    color: var(--warn-c);
  }
  input:hover::-webkit-slider-thumb {
    scale: 1.12;
  }
  input:active::-webkit-slider-thumb {
    scale: 1.25;
  }
  input:focus-visible {
    outline: none;
  }
  input:focus-visible::-webkit-slider-thumb {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--accent);
  }
  output {
    min-width: 48px;
    padding: 2px 6px;
    border-radius: 6px;
    background: rgb(255 255 255 / 0.06);
    font-size: 12px;
    text-align: center;
    color: var(--text-2);
    font-variant-numeric: tabular-nums;
  }
</style>
