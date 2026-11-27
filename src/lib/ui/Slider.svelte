<script lang="ts">
  let {
    value = $bindable(0),
    min = 0,
    max = 100,
    step = 1,
    format = (v: number) => String(v),
    disabled = false,
  }: { value?: number; min?: number; max?: number; step?: number; format?: (v: number) => string; disabled?: boolean } =
    $props();

  const fill = $derived(`${((value - min) / (max - min || 1)) * 100}%`);
</script>

<div class="slider" class:disabled style:--fill={fill}>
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
