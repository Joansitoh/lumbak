<script lang="ts">
  // Settings preview only (the dock draws the real one). Always invented sample data: the bell as
  // the tray draws it, in the tray or taken out (shared/TrayGlyph), with 3 notifications waiting.
  // It has no panel (its hover is its tooltip): the Panel tab never asks for one.
  import type { ViewProps } from "../types";
  import type { NotificationsOpts } from "./index";
  import Pop from "../shared/Pop.svelte";
  import TrayGlyph from "../shared/TrayGlyph.svelte";

  let { opts, iconSize, trayIcon = 18, hoverPreview = false }: ViewProps<NotificationsOpts> = $props();
</script>

<Pop {iconSize} only={hoverPreview}>
  <TrayGlyph kind="notifications" size={trayIcon} {opts} />
</Pop>
