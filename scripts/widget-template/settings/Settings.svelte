<script lang="ts">
  // The options form, generated from options.json. Replace it with a hand-written form
  // (Group / Row / Switch...) when you need something custom.
  import AutoSettings from "../shared/AutoSettings.svelte";
  import { asSchema } from "../shared/schema";
  import type { SettingsProps } from "../types";
  import type { __Kind__Opts } from "./index";
  import options from "./options.json";

  let { opts }: SettingsProps<__Kind__Opts> = $props();
</script>

<AutoSettings {opts} schema={asSchema(options)} ns="__kind__" />
