<script lang="ts">
  // The tray Bluetooth icon's look, in the tray and taken out onto the bar alike: nothing to choose
  // (the icon says the state by itself: off, on, a device connected). Its click and hover are the
  // Tray page editor's own; the hover panel's parts are in PopSettings.
  import type { SettingsProps } from "../types";
  import type { BluetoothOpts } from "./index";

  let props: SettingsProps<BluetoothOpts> = $props();
</script>
