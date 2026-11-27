<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/ui";
  import type { SettingsProps } from "../types";
  import type { SoundOpts } from "./index";

  let { opts }: SettingsProps<SoundOpts> = $props();
</script>

<Group>
  <Row label={t("sound.showValue")}><Switch bind:checked={opts.showValue} /></Row>
  <Row label={t("sound.showMic")} hint={t("sound.hint")}><Switch bind:checked={opts.showMic} /></Row>
</Group>
