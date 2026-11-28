<script lang="ts">
  // Thin horizontal meter (0–100), animated with a CSS transition.
  let { value, color, width = "100%", height = 4 }: { value: number; color: string; width?: string; height?: number } =
    $props();
</script>

<span class="bar" style:width style:height="{height}px">
  <i style:width="{Math.max(0, Math.min(100, value || 0))}%" style:background={color}></i>
</span>

<style>
  .bar {
    display: block;
    flex: none;
    border-radius: 99px;
    background: color-mix(in srgb, currentColor 16%, transparent);
    overflow: hidden;
  }
  i {
    display: block;
    height: 100%;
    border-radius: 99px;
    transition:
      width 0.7s cubic-bezier(0.2, 0.8, 0.3, 1),
      background 0.4s;
  }
</style>
