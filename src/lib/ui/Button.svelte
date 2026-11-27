<script lang="ts">
  import type { HTMLButtonAttributes } from "svelte/elements";
  let {
    variant = "default",
    children,
    ...rest
  }: HTMLButtonAttributes & { variant?: "default" | "accent" | "danger" | "ghost" } = $props();
</script>

<button class={variant} {...rest}>{@render children?.()}</button>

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
</style>
