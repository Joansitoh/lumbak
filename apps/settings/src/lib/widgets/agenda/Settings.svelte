<script lang="ts">
  // Which calendars (each with its own setup: nothing, a private link, a Microsoft 365 sign-in),
  // a check that reads them now, and what the bar shows. The popover's options are in PopSettings.
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy } from "svelte";
  import { t } from "$lib/i18n.svelte";
  import { Button, Group, Note, Row, Segmented, Slider, Switch, TextField } from "$lib/components";
  import type { SettingsProps } from "../types";
  import { AGENDA_SOURCES, type AgendaOpts, type AgendaSource } from "./index";
  import { errorText } from "./i18n";
  import SecretField from "../shared/SecretField.svelte";
  import { enumOpts } from "../shared/util";

  let { opts }: SettingsProps<AgendaOpts> = $props();

  const on = (s: AgendaSource) => opts.sources.includes(s);
  function setOn(s: AgendaSource, v: boolean) {
    const rest = opts.sources.filter((x) => x !== s);
    opts.sources = v ? [...rest, s] : rest;
  }
  const NAMES: Record<string, string> = { outlook: "Outlook", ics: "iCal", graph: "Microsoft 365" };

  // The Microsoft 365 sign-in is a secret too: write-only, we only ever learn whether one is
  // saved. (The calendar link's is a SecretField.)
  let saved = $state<Record<string, boolean>>({});
  async function check(key: string) {
    try {
      saved[key] = await invoke<boolean>("secret_has", { key });
    } catch {
      saved[key] = false;
    }
  }
  $effect(() => {
    check("agenda_graph");
  });

  // Microsoft 365: device-code sign-in. The backend waits for it and saves the sign-in; we watch
  // for the saved secret.
  type Device = { user_code: string; url: string; message: string };
  let device = $state<Device | null>(null);
  let signErr = $state("");
  let timer: ReturnType<typeof setInterval> | undefined;
  async function signIn() {
    signErr = "";
    device = null;
    try {
      device = await invoke<Device>("agenda_graph_start", { client: opts.graphClient, tenant: opts.graphTenant });
      const until = Date.now() + 15 * 60_000;
      clearInterval(timer);
      timer = setInterval(async () => {
        await check("agenda_graph");
        if (saved.agenda_graph || Date.now() > until) {
          clearInterval(timer);
          device = null;
        }
      }, 2000);
    } catch (e) {
      signErr = t("agenda.signInFailed", { e: errorText(t, String(e)) });
    }
  }
  async function copyOpen() {
    if (!device) return;
    try {
      await navigator.clipboard.writeText(device.user_code);
    } catch {
      // no clipboard: the code is on screen
    }
    invoke("open_link", { url: device.url });
  }
  async function signOut() {
    await invoke("secret_set", { key: "agenda_graph", value: null });
    check("agenda_graph");
  }
  onDestroy(() => clearInterval(timer));

  // "Check": the calendars read now, as the dock will.
  type Result = { n: number; errors: [string, string][] };
  let testing = $state(false);
  let result = $state<Result | null>(null);
  async function test() {
    testing = true;
    result = null;
    try {
      const a = await invoke<{ meetings: unknown[]; errors: [string, string][] }>("agenda_test", {
        sources: opts.sources,
        client: opts.graphClient,
        tenant: opts.graphTenant,
      });
      result = { n: a.meetings.length, errors: a.errors };
    } catch (e) {
      result = { n: 0, errors: [["", String(e)]] };
    } finally {
      testing = false;
    }
  }
  const testHint = $derived(
    result
      ? [t("agenda.found", { n: result.n }), ...result.errors.map(([s, e]) => `${NAMES[s] ?? s}: ${errorText(t, e)}`)].join(" · ")
      : t("agenda.testHint"),
  );
  const mins = (v: number) => (v === 0 ? t("agenda.never") : `${v} min`);
</script>

<Group title={t("agenda.calendars")}>
  <Note>{t("agenda.calendarsHint")}</Note>
  {#each AGENDA_SOURCES as s (s)}
    <Row label={t(`agenda.src.${s}`)} hint={t(`agenda.src.${s}.hint`)}>
      <Switch bind:checked={() => on(s), (v) => setOn(s, v)} />
    </Row>
    {#if s === "ics" && on("ics")}
      <Row label={t("agenda.icsLink")} hint={t("agenda.icsLinkHint")}>
        <SecretField
          key="agenda_ics"
          placeholder={t("agenda.icsPlaceholder")}
          savedLabel={t("agenda.saved")}
          removeLabel={t("agenda.remove")}
          saveLabel={t("agenda.save")}
        />
      </Row>
    {/if}
    {#if s === "graph" && on("graph")}
      <Row label={t("agenda.client")} hint={t("agenda.clientHint")}>
        <TextField bind:value={opts.graphClient} placeholder="00000000-0000-0000-0000-000000000000" />
      </Row>
      <Row label={t("agenda.tenant")} hint={t("agenda.tenantHint")}>
        <TextField bind:value={opts.graphTenant} placeholder="organizations" />
      </Row>
      <Row label={saved.agenda_graph ? t("agenda.signedIn") : t("agenda.signIn")} hint={device ? t("agenda.waiting") : signErr || undefined} warn={!!signErr}>
        {#if saved.agenda_graph}
          <button class="text" onclick={signOut}>{t("agenda.signOut")}</button>
        {:else if device}
          <div class="code">
            <span>{t("agenda.codeStep", { url: device.url })}</span>
            <b>{device.user_code}</b>
            <Button variant="accent" onclick={copyOpen}>{t("agenda.copyOpen")}</Button>
          </div>
        {:else}
          <Button variant="accent" disabled={!opts.graphClient.trim()} onclick={signIn}>{t("agenda.signIn")}</Button>
        {/if}
      </Row>
    {/if}
  {/each}
  {#if on("outlook") && on("graph")}
    <Note at="bottom" warn>{t("agenda.sameAccount")}</Note>
  {/if}
  <Row label={t("agenda.test")} hint={testHint} warn={!!result?.errors.length}>
    <Button onclick={test} disabled={testing || !opts.sources.length}>{testing ? t("agenda.testing") : t("agenda.test")}</Button>
  </Row>
</Group>

<Group title={t("agenda.bar")}>
  <Row label={t("agenda.ahead")}>
    <Slider bind:value={opts.ahead} min={1} max={24} step={1} format={(v) => `${v} h`} />
  </Row>
  <Row label={t("agenda.soon")} hint={t("agenda.soonHint")}>
    <Slider bind:value={opts.soon} min={0} max={60} step={5} format={mins} />
  </Row>
  <Row label={t("agenda.idle")}>
    <Segmented bind:value={opts.idle} options={enumOpts("agenda", "idle", ["free", "next", "hide"] as const)} />
  </Row>
  <Row label={t("agenda.titles")} hint={t("agenda.titlesHint")}><Switch bind:checked={opts.titles} /></Row>
  {#if opts.titles}
    <Row label={t("agenda.cleanTitles")} hint={t("agenda.cleanTitlesHint")}><Switch bind:checked={opts.cleanTitles} /></Row>
    <Row label={t("agenda.maxTitle")}>
      <Slider bind:value={opts.maxTitle} min={8} max={60} step={1} />
    </Row>
  {/if}
  {#snippet more()}
    <Row label={t("agenda.showFree")}><Switch bind:checked={opts.showFree} /></Row>
  {/snippet}
</Group>

<Group title={t("agenda.look")}>
  <Row label={t("agenda.layout")} hint={opts.layout === "time" ? t("agenda.layout.hint") : undefined}>
    <Segmented bind:value={opts.layout} options={enumOpts("agenda", "layout", ["stacked", "inline", "time"] as const)} />
  </Row>
  <Row label={t("agenda.showIcon")}><Switch bind:checked={opts.showIcon} /></Row>
  <!-- Sizes: under 12 / 9 px means automatic (agenda.rs), so the switch writes 0 and the slider
       starts where an own size starts. -->
  {#if opts.showIcon}
    <Row label={t("agenda.iconAuto")} hint={t("agenda.iconAutoHint")}>
      <Switch bind:checked={() => opts.iconSize < 12, (a) => (opts.iconSize = a ? 0 : 30)} />
    </Row>
    {#if opts.iconSize >= 12}
      <Row label={t("agenda.iconSize")}>
        <Slider bind:value={opts.iconSize} min={12} max={40} step={2} format={(v) => `${v} px`} />
      </Row>
    {/if}
  {/if}
  <Row label={t("agenda.textAuto")} hint={t("agenda.textAutoHint")}>
    <Switch bind:checked={() => opts.textSize < 9, (a) => (opts.textSize = a ? 0 : 13)} />
  </Row>
  {#if opts.textSize >= 9}
    <Row label={t("agenda.textSize")}>
      <Slider bind:value={opts.textSize} min={9} max={18} step={1} format={(v) => `${v} px`} />
    </Row>
  {/if}
  <Row label={t("agenda.progress")} hint={t("agenda.progressHint")}><Switch bind:checked={opts.progress} /></Row>
</Group>

<Group title={t("agenda.actions")}>
  <Row label={t("agenda.clickJoin")} hint={t("agenda.clickJoinHint")}><Switch bind:checked={opts.clickJoin} /></Row>
</Group>

<style>
  .code {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: flex-end;
    gap: 8px 12px;
    font-size: 12.5px;
    color: var(--text-2);
  }
  .code b {
    font-family: ui-monospace, "Cascadia Mono", Consolas, monospace;
    font-size: 15px;
    letter-spacing: 0.08em;
    color: var(--text);
  }
  button.text {
    flex: none;
    height: 28px;
    padding: 0 8px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    color: var(--accent, #4f9dff);
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  button.text:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
