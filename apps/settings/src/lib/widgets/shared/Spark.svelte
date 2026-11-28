<script lang="ts">
  // Mini area chart of a rolling history: newest sample at the right edge, a short history just
  // fills less of the width. Stretches to its box.
  let {
    data,
    color,
    max = 100,
    slots = 60,
    width = "100%",
    height = 28,
  }: { data: number[]; color: string; max?: number; slots?: number; width?: string; height?: number } = $props();

  const id = $props.id();

  const points = $derived.by(() => {
    const step = 100 / (slots - 1);
    const first = 100 - (data.length - 1) * step;
    // 1px of headroom top and bottom so the line is never cut in half.
    return data.map((v, i) => [first + i * step, 29 - Math.min(Math.max(v / (max || 1), 0), 1) * 28]);
  });
  // Curves through the midpoints' controls: smooth, and never overshoots the samples.
  const line = $derived(
    points.reduce((d, [x, y], i) => {
      if (!i) return `M${x} ${y}`;
      const [px, py] = points[i - 1];
      const mx = (px + x) / 2;
      return `${d}C${mx} ${py} ${mx} ${y} ${x} ${y}`;
    }, ""),
  );
</script>

<span class="spark" style:width style:height="{height}px" style:color>
  <svg viewBox="0 0 100 30" preserveAspectRatio="none" aria-hidden="true">
    <linearGradient {id} x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="currentColor" stop-opacity="0.45" />
      <stop offset="1" stop-color="currentColor" stop-opacity="0" />
    </linearGradient>
    {#if points.length > 1}
      <path d="{line}L100 30L{points[0][0]} 30Z" fill="url(#{id})" />
      <path d={line} fill="none" stroke="currentColor" stroke-width="1.5" vector-effect="non-scaling-stroke" />
    {/if}
  </svg>
  <!-- The current value: a dot outside the stretched SVG, so it stays round. -->
  {#if points.length}<i style:top="{(points.at(-1)![1] / 30) * 100}%"></i>{/if}
</span>

<style>
  .spark {
    position: relative;
    display: block;
  }
  svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  i {
    position: absolute;
    right: 0;
    width: 4px;
    height: 4px;
    translate: 50% -50%;
    border-radius: 50%;
    background: currentColor;
    box-shadow: 0 0 6px currentColor;
  }
</style>
