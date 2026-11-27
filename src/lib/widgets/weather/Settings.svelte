<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t, lang } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, TextField } from "$lib/ui";
  import type { GeoPlace, SettingsProps } from "../types";
  import type { WeatherOpts } from "./index";

  let { opts }: SettingsProps<WeatherOpts> = $props();

  let query = $state("");
  let results = $state<GeoPlace[] | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let seq = 0;

  function search(q: string) {
    clearTimeout(timer);
    if (q.trim().length < 2) return (results = null);
    timer = setTimeout(async () => {
      const mine = ++seq;
      try {
        const r = await invoke<GeoPlace[]>("geocode", { query: q.trim(), lang: lang() });
        if (mine === seq) results = r ?? [];
      } catch {
        if (mine === seq) results = [];
      }
    }, 350);
  }
  $effect(() => () => clearTimeout(timer));

  function pick(p: GeoPlace) {
    opts.place = p;
    query = "";
    results = null;
  }
  const where = (p: GeoPlace) => [p.admin, p.country].filter(Boolean).join(", ");
</script>

<Group>
  <Row label={t("weather.city")} hint={opts.place ? `${opts.place.name}, ${where(opts.place)}` : undefined}>
    <TextField type="search" placeholder={t("weather.search")} bind:value={query} oninput={search} />
  </Row>
  {#if results}
    <div class="results">
      {#each results as p (`${p.lat},${p.lon}`)}
        <button onclick={() => pick(p)}><b>{p.name}</b> <span>{where(p)}</span></button>
      {:else}
        <span class="none">{t("weather.noResults")}</span>
      {/each}
    </div>
  {/if}
</Group>

<Group>
  <Row label={t("weather.units")}>
    <Segmented
      bind:value={opts.units}
      options={[
        { value: "c", label: "°C" },
        { value: "f", label: "°F" },
      ]}
    />
  </Row>
  <Row label={t("weather.format")}>
    <Segmented
      bind:value={opts.format}
      options={[
        { value: "icon", label: t("weather.icon") },
        { value: "hl", label: t("weather.hl") },
        { value: "temp", label: t("weather.temp") },
      ]}
    />
  </Row>
</Group>

<style>
  .results {
    display: flex;
    flex-direction: column;
    padding: 4px 8px 8px;
  }
  button {
    padding: 7px 8px;
    border: 0;
    border-radius: 7px;
    background: none;
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    text-align: left;
    cursor: pointer;
  }
  button:hover {
    background: rgb(255 255 255 / 0.07);
  }
  button span,
  .none {
    opacity: 0.55;
  }
  .none {
    padding: 7px 8px;
    font-size: 12.5px;
  }
</style>
