<script lang="ts">
  // Options form generated from a widget's options.json. Labels: t("<ns>.<key>"), optional hint
  // t("<ns>.<key>.hint"), enum values t("<ns>.<key>.<value>"). Lists, `any` and `hidden` fields
  // need a hand-written form.
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Select, Slider, Switch, TextField } from "$lib/components";
  import AutoSettings from "./AutoSettings.svelte";
  import type { Field, Schema } from "./schema";

  let { opts, schema, ns, only, skip, title }: { opts: any; schema: Schema; ns: string; only?: string[]; skip?: string[]; title?: string } =
    $props();

  const keep = (k: string, f: Field) => !f.hidden && (!only || only.includes(k)) && !skip?.includes(k);
  const fields = $derived(Object.entries(schema).filter(([k, f]) => keep(k, f)));
  const rows = $derived(fields.filter(([, f]) => ["bool", "string", "number", "enum"].includes(f.type)));
  const groups = $derived(fields.filter(([, f]) => f.type === "object"));

  const label = (k: string) => t(`${ns}.${k}`);
  const hint = (k: string) => {
    const h = t(`${ns}.${k}.hint`);
    return h === `${ns}.${k}.hint` ? undefined : h;
  };
  const choices = (k: string, values: string[]) =>
    values.map((v) => {
      const l = t(`${ns}.${k}.${v}`);
      return { value: v, label: l === `${ns}.${k}.${v}` ? v : l };
    });
  const unit = (f: Field) => (f.type === "number" ? (f.unit ?? "") : "");
</script>

{#if rows.length}
  <Group title={title ?? t(`${ns}.name`)}>
    {#each rows as [k, f] (k)}
      <Row label={label(k)} hint={hint(k)}>
        {#if f.type === "bool"}
          <Switch bind:checked={opts[k]} />
        {:else if f.type === "string"}
          <TextField bind:value={opts[k]} />
        {:else if f.type === "number"}
          <Slider
            bind:value={opts[k]}
            min={f.min}
            max={f.max}
            step={f.step ?? (f.int ? 1 : (f.max - f.min) / 100)}
            format={(v) => `${f.int ? Math.round(v) : +v.toFixed(2)}${unit(f)}`}
          />
        {:else if f.type === "enum"}
          {#if f.values.length <= 3}
            <Segmented bind:value={opts[k]} options={choices(k, f.values)} />
          {:else}
            <Select bind:value={opts[k]} options={choices(k, f.values)} />
          {/if}
        {/if}
      </Row>
    {/each}
  </Group>
{/if}

{#each groups as [k, f] (k)}
  {#if f.type === "object"}
    <AutoSettings opts={opts[k]} schema={f.fields} ns="{ns}.{k}" title={label(k)} />
  {/if}
{/each}
