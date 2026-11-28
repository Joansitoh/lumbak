<script lang="ts">
  // A number that tweens to its new value (tabular digits, so the layout doesn't jump).
  import { Tween } from "svelte/motion";
  import { cubicOut } from "svelte/easing";

  let { value, format = (v: number) => String(Math.round(v)) }: { value: number; format?: (v: number) => string } =
    $props();
  const n = Tween.of(() => value || 0, { duration: 600, easing: cubicOut });
</script>

<span style="font-variant-numeric: tabular-nums">{format(n.current)}</span>
