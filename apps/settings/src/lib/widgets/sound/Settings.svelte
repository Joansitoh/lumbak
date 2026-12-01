<script lang="ts">
  // The tray volume icon's own options, in the tray and taken out onto the bar alike (the Tray
  // page's editor shows them; its click and hover are the editor's own): what goes beside it and
  // the wheel over it. The panel's are in PopSettings. tray.rs reads them (widgets/sound.rs `look`).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { SoundOpts } from "./index";
  import { enumOpts } from "../shared/util";

  let { opts }: SettingsProps<SoundOpts> = $props();
</script>

<Group title={t("sound.look")}>
  <Row label={t("sound.text")}>
    <Segmented bind:value={opts.text} options={enumOpts("sound", "text", ["none", "value"] as const)} />
  </Row>
  <Row label={t("sound.wheel")} hint={t("sound.wheelHint")}><Switch bind:checked={opts.wheel} /></Row>
  {#if opts.wheel}
    <Row label={t("sound.wheelStep")}>
      <Slider bind:value={opts.wheelStep} min={1} max={20} step={1} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>
