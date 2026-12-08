<script lang="ts">
  // The slider inside a widget's panel, as the dock's PopSlider (ui/widgets/sound.slint, Windows
  // 11's FlSlider in ui/fluent.slint): a 4 px light grey track, the accent up to the knob's centre,
  // the knob a 20 px dark ring with a 10 px accent dot, centred on a 14 px row (it overflows it by
  // 3 px each way, as the dock's), its centre 7 px in from each end. Display only (the previews are
  // static). `value` 0–1; `muted` greys it.
  let { value, muted = false }: { value: number; muted?: boolean } = $props();
</script>

<div class="track" class:muted style:--p={Math.max(0, Math.min(1, value || 0))}><i></i></div>

<style>
  .track {
    --c: var(--accent, #4f9dff);
    --t: var(--fl-track, rgb(255 255 255 / 0.545));
    position: relative;
    height: 14px;
    margin: 1px 0;
  }
  .track::before {
    content: "";
    position: absolute;
    inset: 5px 0;
    border-radius: 2px;
    background: linear-gradient(to right, var(--c) calc(7px + (100% - 14px) * var(--p)), var(--t) 0);
  }
  /* Muted: the filled part grey, the empty track at half (the dock's). */
  .muted {
    --c: var(--fl-text3, rgb(255 255 255 / 0.545));
    --t: rgb(255 255 255 / 0.27);
  }
  /* Windows 8.1's flat look (the dock's Panel.flat, fluent.css): square track, the knob a white
     bar 8 x 20 with no ring and no dot. */
  :global([data-flyout="flat"]) .track::before {
    border-radius: 0;
  }
  :global([data-flyout="flat"]) i {
    left: calc(7px + (100% - 14px) * var(--p) - 4px);
    width: 8px;
    border: 0;
    border-radius: 0;
  }
  :global([data-flyout="flat"]) i::after {
    display: none;
  }
  /* The knob: a dark ring (1 px light border) with the accent dot. */
  i {
    position: absolute;
    top: -3px;
    left: calc(7px + (100% - 14px) * var(--p) - 10px);
    box-sizing: border-box;
    width: 20px;
    height: 20px;
    border: 1px solid rgb(255 255 255 / 0.08);
    border-radius: 50%;
    background: var(--fl-knob, #454545);
  }
  i::after {
    content: "";
    position: absolute;
    top: 4px;
    left: 4px;
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: var(--c);
  }
  .muted i::after {
    background: var(--fl-text2, rgb(255 255 255 / 0.784));
  }
</style>
