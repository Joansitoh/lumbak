<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Switch, Segmented, Select, TextField } from "$lib/ui";
  import type { AiSource, SettingsProps } from "../types";
  import type { AiOpts } from "./index";
  import Logo from "./Logo.svelte";

  let { opts }: SettingsProps<AiOpts> = $props();

  const SOURCES: AiSource[] = ["claude_cli", "claude_local", "codex_local", "cursor", "antigravity", "anthropic_admin", "openai_admin"];
  const ADMIN: AiSource[] = ["anthropic_admin", "openai_admin"];
  const sourceOpts = $derived(SOURCES.map((s) => ({ value: s, label: t(`ai.src.${s}`) })));

  // Admin keys: write-only. We only ever learn whether one is saved.
  let saved = $state<Record<string, boolean>>({});
  let draft = $state<Record<string, string>>({});
  async function check(key: string) {
    try {
      saved[key] = await invoke<boolean>("secret_has", { key });
    } catch {
      saved[key] = false;
    }
  }
  $effect(() => {
    for (const s of opts.sources) if (ADMIN.includes(s) && !(s in saved)) check(s);
  });
  async function setKey(key: string, value: string | null) {
    try {
      await invoke("secret_set", { key, value });
    } finally {
      draft[key] = "";
      check(key);
    }
  }

  function move(i: number, d: number) {
    const s = opts.sources;
    [s[i], s[i + d]] = [s[i + d], s[i]];
  }
  const add = () => opts.sources.push(SOURCES.find((s) => !opts.sources.includes(s)) ?? "claude_cli");
</script>

<Group title={t("ai.providers")}>
  {#each opts.sources as src, i (i)}
    <Row label={t("ai.provider", { n: i + 1 })}>
      <div class="ctl">
        <span class="logo"><Logo source={src} size="16px" /></span>
        <Select bind:value={opts.sources[i]} options={sourceOpts} />
        <button title={t("ai.up")} aria-label={t("ai.up")} disabled={i === 0} onclick={() => move(i, -1)}>↑</button>
        <button title={t("ai.down")} aria-label={t("ai.down")} disabled={i === opts.sources.length - 1} onclick={() => move(i, 1)}>↓</button>
        <button title={t("ai.remove")} aria-label={t("ai.remove")} onclick={() => opts.sources.splice(i, 1)}>✕</button>
      </div>
    </Row>
    {#if ADMIN.includes(src)}
      <Row label={t("ai.adminKey")} hint={t("ai.keyHint")}>
        {#if saved[src]}
          <div class="ctl">
            <span class="ok">{t("ai.keySaved")}</span>
            <button class="text" onclick={() => setKey(src, null)}>{t("ai.removeKey")}</button>
          </div>
        {:else}
          <div class="ctl">
            <TextField type="password" placeholder={t("ai.keyPlaceholder")} bind:value={() => draft[src] ?? "", (v) => (draft[src] = v)} />
            <button class="text" disabled={!draft[src]?.trim()} onclick={() => setKey(src, draft[src].trim())}>{t("ai.save")}</button>
          </div>
        {/if}
      </Row>
    {/if}
  {/each}
  <Row label="">
    <button class="text" onclick={add}>＋ {t("ai.add")}</button>
  </Row>
</Group>

<Group title={t("ai.display")}>
  <Row label={t("ai.format")}>
    <Segmented
      bind:value={opts.format}
      options={[
        { value: "rings", label: t("ai.rings") },
        { value: "bars", label: t("ai.bars") },
        { value: "compact", label: t("ai.compact") },
        { value: "minimal", label: t("ai.minimal") },
      ]}
    />
  </Row>
  <Row label={t("ai.emphasis")}>
    <Segmented
      bind:value={opts.emphasis}
      options={[
        { value: "used", label: t("ai.used") },
        { value: "remaining", label: t("ai.remaining") },
      ]}
    />
  </Row>
  <Row label={t("ai.showNames")}><Switch bind:checked={opts.showNames} /></Row>
  <Row label={t("ai.showReset")}><Switch bind:checked={opts.showReset} /></Row>
</Group>

<style>
  .logo {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    flex: none;
    border-radius: 7px;
    background: rgb(255 255 255 / 0.07);
    color: var(--text);
  }
  .ctl {
    display: flex;
    align-items: center;
    gap: 6px;
    flex: 1 1 260px;
    min-width: 0;
    justify-content: flex-end;
  }
  /* The dropdown takes the room left by the buttons (and wraps to its own line before getting tiny). */
  .ctl :global(select) {
    flex: 1 1 160px;
    min-width: 0;
    max-width: 300px;
  }
  button {
    flex: none;
    min-width: 28px;
    height: 28px;
    padding: 0 8px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 7px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
    font: inherit;
    font-size: 12.5px;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  button.text {
    color: var(--accent, #4f9dff);
  }
  .ok {
    color: #5fd28a;
    font-size: 12.5px;
  }
</style>
