<script lang="ts">
  // The notifications bell's look, in the tray and taken out onto the bar alike (the Tray page's
  // editor shows it; its click and hover are the editor's own): the number on it, and whether it
  // shows with nothing to tell. tray.rs reads them (widgets/notifications.rs `look`).
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch } from "$lib/components";
  import type { SettingsProps } from "../types";
  import type { NotificationsOpts } from "./index";

  let { opts }: SettingsProps<NotificationsOpts> = $props();
</script>

<Group title={t("notifications.look")}>
  <Row label={t("notifications.count")} hint={t("notifications.count.hint")}>
    <Switch bind:checked={opts.count} />
  </Row>
  <Row label={t("notifications.always")} hint={t("notifications.always.hint")}>
    <Switch bind:checked={opts.always} />
  </Row>
</Group>
