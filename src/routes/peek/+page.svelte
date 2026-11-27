<script lang="ts">
  // Backdrop of the peek: dims the monitor; Rust draws the peeked window on top (DWM thumbnail).
  import { listen } from "@tauri-apps/api/event";

  let on = $state(false);
  listen("peek-on", () => {
    on = false; // restart the fade on every peek
    requestAnimationFrame(() => requestAnimationFrame(() => (on = true)));
  });
</script>

<div class:on></div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
  }
  div {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.55);
    opacity: 0;
  }
  .on {
    opacity: 1;
    transition: opacity 0.18s ease-out;
  }
</style>
