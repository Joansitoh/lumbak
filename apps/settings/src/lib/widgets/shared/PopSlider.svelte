<script lang="ts">
  // The slider inside a widget's panel, as the dock's PopSlider (ui/widgets/sound.slint): a 4 px
  // track, the accent up to the centre of a 14 px white knob, in a 16 px row. Display only (the
  // previews are static). `value` 0–1; `muted` dims it.
  let { value, muted = false }: { value: number; muted?: boolean } = $props();
</script>

<div class="track" class:muted style:--p={Math.max(0, Math.min(1, value || 0))}></div>

<style>
  .track {
    position: relative;
    height: 14px;
    margin: 1px 0;
  }
  .track::before {
    content: "";
    position: absolute;
    inset: 5px 0;
    border-radius: 2px;
    background: linear-gradient(to right, var(--accent, #4f9dff) calc(7px + (100% - 14px) * var(--p)), rgb(255 255 255 / 0.1) 0);
  }
  .track::after {
    content: "";
    position: absolute;
    top: 0;
    left: calc((100% - 14px) * var(--p));
    width: 14px;
    height: 14px;
    border-radius: 50%;
    background: #fff;
  }
  .muted {
    opacity: 0.4;
  }
</style>
