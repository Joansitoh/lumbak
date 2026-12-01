<script lang="ts">
  // The providers (with their admin keys) and the widget on the bar; the panel's options are in
  // PopSettings. Dependent rows show right under their switch, only while it makes them mean
  // something.
  import { t } from "$lib/i18n.svelte";
  import { Group, MoveButtons, Row, Switch, Segmented, Select, Slider } from "$lib/components";
  import type { AiSource, SettingsProps } from "../types";
  import type { AiOpts } from "./index";
  import { logoSvg } from "./logos";
  import SecretField from "../shared/SecretField.svelte";

  let { opts }: SettingsProps<AiOpts> = $props();

  const SOURCES: AiSource[] = ["claude_cli", "claude_local", "codex_local", "cursor", "antigravity", "anthropic_admin", "openai_admin"];
  const ADMIN: AiSource[] = ["anthropic_admin", "openai_admin"];
  // Grouped (plans / API spend), each with its logo and what it reads.
  const sourceOpts = $derived(
    SOURCES.map((s) => ({
      value: s,
      label: t(`ai.src.${s}`),
      hint: t(`ai.hint.${s}`),
      icon: logoSvg(s),
      group: t(ADMIN.includes(s) ? "ai.grp.api" : "ai.grp.plans"),
    })),
  );

  // Which providers the widget shows (the panel has its own list).
  const shownHere = (src: AiSource) => !opts.hide.includes(src);
  function setShown(src: AiSource, on: boolean) {
    const i = opts.hide.indexOf(src);
    if (on && i >= 0) opts.hide.splice(i, 1);
    else if (!on && i < 0) opts.hide.push(src);
  }

  function move(i: number, d: number) {
    const s = opts.sources;
    [s[i], s[i + d]] = [s[i + d], s[i]];
  }
  const add = () => opts.sources.push(SOURCES.find((s) => !opts.sources.includes(s)) ?? "claude_cli");
</script>

<Group title={t("ai.providers")}>
  {#each opts.sources as src, i (i)}
    <!-- The provider (picker with its logo) on the left, its order / removal on the right. -->
    <div class="prov">
      <Select bind:value={opts.sources[i]} options={sourceOpts} />
      <span class="vis" title={t("ai.showInCard")}>
        <Switch bind:checked={() => shownHere(src), (v) => setShown(src, v)} />
        <small>{t("ai.inCard")}</small>
      </span>
      <span class="end">
        <MoveButtons
          first={i === 0}
          last={i === opts.sources.length - 1}
          onup={() => move(i, -1)}
          ondown={() => move(i, 1)}
          upLabel={t("ai.up")}
          downLabel={t("ai.down")}
        />
        <button class="icon" title={t("ai.remove")} aria-label={t("ai.remove")} onclick={() => opts.sources.splice(i, 1)}>
          <svg viewBox="0 0 24 24"><path d="M6 6l12 12M18 6L6 18" /></svg>
        </button>
      </span>
    </div>
    {#if ADMIN.includes(src)}
      <Row label={t("ai.adminKey")} hint={t("ai.keyHint")}>
        <SecretField
          key={src}
          placeholder={t("ai.keyPlaceholder")}
          savedLabel={t("ai.keySaved")}
          removeLabel={t("ai.removeKey")}
          saveLabel={t("ai.save")}
        />
      </Row>
    {/if}
  {/each}
  <div class="prov">
    <button class="text" onclick={add}>＋ {t("ai.add")}</button>
  </div>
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
  <Row label={t("ai.meters")} hint={t("ai.cardMetersHint")}>
    <Segmented
      bind:value={opts.meters}
      options={[
        { value: "all", label: t("ai.mAll") },
        { value: "first", label: t("ai.mFirst") },
        { value: "second", label: t("ai.mSecond") },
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
  <Row label={t("ai.showPct")}><Switch bind:checked={opts.showPct} /></Row>
  {#snippet more()}
    <Row label={t("ai.showLogo")}><Switch bind:checked={opts.showLogo} /></Row>
    <Row label={t("ai.showNames")}><Switch bind:checked={opts.showNames} /></Row>
  {/snippet}
</Group>

<Group title={t("ai.reset")}>
  <Row label={t("ai.showReset")}><Switch bind:checked={opts.showReset} /></Row>
  {#if opts.showReset}
    <Row label={t("ai.resetStyle")}>
      <Segmented
        bind:value={opts.resetStyle}
        options={[
          { value: "relative", label: t("ai.relative") },
          { value: "absolute", label: t("ai.absolute") },
        ]}
      />
    </Row>
  {/if}
</Group>

<Group title={t("ai.colors")}>
  <Row label={t("ai.color")} hint={t("ai.colorHint")}>
    <Segmented
      bind:value={opts.color}
      options={[
        { value: "threshold", label: t("ai.cThreshold") },
        { value: "accent", label: t("ai.cAccent") },
        { value: "provider", label: t("ai.cProvider") },
      ]}
    />
  </Row>
  {#if opts.color === "threshold"}
    <Row label={t("ai.warnAt")}>
      <Slider bind:value={opts.warnAt} min={0} max={100} step={5} format={(v) => `${v}%`} />
    </Row>
    <Row label={t("ai.critAt")}>
      <Slider bind:value={opts.critAt} min={0} max={100} step={5} format={(v) => `${v}%`} />
    </Row>
  {/if}
</Group>

<style>
  .prov {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 12px 10px 16px;
  }
  .prov + :global(*),
  :global(.row) + .prov {
    border-top: 1px solid var(--line);
  }
  /* The picker takes the room; long names elide inside it. */
  .prov > :global(.sel) {
    flex: 0 1 260px;
    min-width: 0;
  }
  .vis {
    flex: none;
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .vis small {
    color: var(--text-3);
    font-size: 12px;
  }
  .end {
    display: flex;
    gap: 4px;
    margin-left: auto;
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
  button.text {
    color: var(--accent, #4f9dff);
  }
  /* Remove: drawn like MoveButtons' arrows beside it. */
  button.icon {
    display: grid;
    place-items: center;
    width: 28px;
    padding: 0;
    border-color: transparent;
    background: none;
    color: var(--text-2);
  }
  button.icon:hover {
    background: rgb(255 255 255 / 0.08);
    color: var(--text);
  }
  button.icon svg {
    width: 15px;
    height: 15px;
    fill: none;
    stroke: currentColor;
    stroke-width: 2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
