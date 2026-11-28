<script lang="ts">
  // Progress ring (0–100) that tweens to its value; optional content in the middle.
  import type { Snippet } from "svelte";
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";

  let {
    value,
    size,
    stroke = 3,
    color,
    dim = false,
    children,
  }: { value: number; size: number; stroke?: number; color: string; dim?: boolean; children?: Snippet } = $props();

  const p = Tween.of(() => Math.max(0, Math.min(100, value || 0)), { duration: 700, easing: cubicOut });
  const r = $derived((size - stroke) / 2);
  const c = $derived(2 * Math.PI * r);
</script>

<span class="ring" class:dim style:width="{size}px" style:height="{size}px">
  <svg viewBox="0 0 {size} {size}" aria-hidden="true">
    <circle cx={size / 2} cy={size / 2} {r} stroke-width={stroke} class="track" />
    <circle
      cx={size / 2}
      cy={size / 2}
      {r}
      stroke-width={stroke}
      stroke={color}
      stroke-dasharray="{(p.current / 100) * c} {c}"
      stroke-linecap={p.current > 0.5 ? "round" : "butt"}
      transform="rotate(-90 {size / 2} {size / 2})"
    />
  </svg>
  {#if children}<span class="mid">{@render children()}</span>{/if}
</span>

<style>
  .ring {
    position: relative;
    display: inline-grid;
    place-items: center;
    flex: none;
  }
  svg {
    position: absolute;
    inset: 0;
    overflow: visible;
  }
  circle {
    fill: none;
    transition: stroke 0.4s;
  }
  .track {
    stroke: color-mix(in srgb, currentColor 22%, transparent);
  }
  .dim {
    opacity: 0.35;
  }
  .mid {
    position: relative;
    display: grid;
    place-items: center;
  }
</style>
