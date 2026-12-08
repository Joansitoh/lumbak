<script lang="ts">
  // The tray language indicator's panel (`traySystem.keyboard.opts.hover`), in the panel's order,
  // wherever the icon is. widgets/keyboard.rs reads them. The list of layouts is the panel itself:
  // always there, so the panel is never empty.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { KeyboardOpts } from "./index";

  let { opts }: SettingsProps<KeyboardOpts> = $props();
</script>

<Group title={t("keyboard.panel")}>
  <Row label={t("keyboard.h.keyboard")} hint={t("keyboard.h.keyboard.hint")}>
    <Switch bind:checked={opts.hover.keyboard} />
  </Row>
  <Row label={t("keyboard.h.link")}>
    <Switch bind:checked={opts.hover.link} />
  </Row>
</Group>
