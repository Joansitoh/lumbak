<script lang="ts">
  // "Filas por columna": after this many rows a panel's list goes on in a new column beside it, and
  // the panel grows wider instead of taller (apps/dock/src/widgets/cols.rs `Grid`). The one control
  // for every panel with such a list (its `<list>Rows` option in options.json); put it right under
  // that list's switch, shown only while the list is on.
  import { t } from "$lib/i18n.svelte";
  import { Row, Slider } from "$lib/components";
  import "./util"; // registers the "widget" texts

  let { value = $bindable(), min, max }: { value: number; min: number; max: number } = $props();
</script>

<Row label={t("widget.rows")} hint={t("widget.rows.hint")}>
  <Slider bind:value {min} {max} step={1} />
</Row>
