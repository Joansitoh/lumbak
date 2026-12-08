<script lang="ts">
  import type { HTMLButtonAttributes } from "svelte/elements";
  // `progress`: a job under way fills the button from the left (0..1), or sweeps it ("busy": its
  // length unknown); it takes no clicks meanwhile, without the disabled look.
  let {
    variant = "default",
    progress = null,
    children,
    ...rest
  }: HTMLButtonAttributes & { variant?: "default" | "accent" | "danger" | "ghost"; progress?: number | "busy" | null } = $props();
</script>

<button
  class={variant}
  class:progress={progress !== null}
  class:busy={progress === "busy"}
  style:--p={typeof progress === "number" ? `${Math.round(Math.min(1, Math.max(0, progress)) * 1000) / 10}%` : null}
  aria-busy={progress !== null || undefined}
  {...rest}
>
  {@render children?.()}
</button>

<style>
  button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 6px;
    padding: 6px 14px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(255 255 255 / 0.08);
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    font-weight: 500;
    white-space: nowrap;
    cursor: pointer;
    transition:
      background 0.15s ease-out,
      border-color 0.15s ease-out,
      scale 0.1s ease-out,
      filter 0.15s ease-out;
  }
  button:hover {
    background: rgb(255 255 255 / 0.13);
  }
  button:active {
    scale: 0.97;
  }
  button:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  button:disabled {
    opacity: 0.4;
    pointer-events: none;
  }
  .accent {
    border-color: transparent;
    background: var(--accent);
    color: var(--on-accent, #fff);
  }
  .accent:hover {
    background: var(--accent);
    filter: brightness(1.1);
  }
  .danger {
    color: #ff8a80;
  }
  .danger:hover {
    border-color: transparent;
    background: #d9433a;
    color: #fff;
  }
  .ghost {
    border-color: transparent;
    background: none;
  }
  .ghost:hover {
    background: rgb(255 255 255 / 0.08);
  }
  /* The fill under the text: the button's own colour, its unfilled part a fainter one. */
  .progress {
    position: relative;
    isolation: isolate;
    overflow: hidden;
    pointer-events: none;
    font-variant-numeric: tabular-nums;
  }
  .progress::before {
    content: "";
    position: absolute;
    inset: 0 auto 0 0;
    z-index: -1;
    width: var(--p, 0%);
    background: rgb(255 255 255 / 0.12);
    transition: width 0.2s ease-out;
  }
  .accent.progress {
    background: color-mix(in srgb, var(--accent) 35%, transparent);
    filter: none;
  }
  .accent.progress::before {
    background: var(--accent);
  }
  .busy::before {
    width: 100%;
  }
  .busy::after {
    content: "";
    position: absolute;
    inset: 0;
    z-index: -1;
    background: linear-gradient(90deg, transparent, rgb(255 255 255 / 0.22), transparent);
    translate: -100% 0;
    animation: sweep 1.3s ease-in-out infinite;
  }
  @keyframes sweep {
    to {
      translate: 100% 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .busy::after {
      animation: none;
    }
  }
</style>
