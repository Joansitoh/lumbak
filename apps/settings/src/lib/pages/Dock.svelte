<script lang="ts">
  import { t } from "$lib/i18n.svelte";
  import { Group, Row, Segmented, Slider, Switch, ColorPicker } from "$lib/components";
  import { cfg } from "./state.svelte";
  import { START_ICONS, imageToIcon, startColor, type StartIcon } from "$lib/start-icons";

  const ICONS: StartIcon[] = [...(Object.keys(START_ICONS) as StartIcon[]), "lumbak", "custom"];
  let picker: HTMLInputElement;

  async function pick() {
    const f = picker.files?.[0];
    picker.value = "";
    if (!f) return;
    try {
      cfg.startImage = await imageToIcon(f);
      cfg.startIcon = "custom";
    } catch {}
  }

  const px = (v: number) => `${v} px`;
</script>

<Group title={t("app.dock.layout")}>
  <Row label={t("app.dock.position")}>
    <Segmented
      bind:value={cfg.position}
      options={[
        { value: "bottom", label: t("app.dock.bottom") },
        { value: "top", label: t("app.dock.top") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.shape")}>
    <Segmented
      bind:value={() => (cfg.spread ? "spread" : cfg.fullWidth ? "full" : "pill"),
      (v) => {
        cfg.fullWidth = v === "full";
        cfg.spread = v === "spread";
      }}
      options={[
        { value: "pill", label: t("app.dock.pill") },
        { value: "full", label: t("app.dock.full") },
        { value: "spread", label: t("app.dock.spread") },
      ]}
    />
  </Row>
  <Row label={t("app.dock.iconSize")}>
    <Slider bind:value={cfg.iconSize} min={18} max={64} step={2} format={px} />
  </Row>
  <Row label={t("app.dock.radius")}>
    <Slider bind:value={cfg.radius} min={0} max={32} format={px} />
  </Row>
</Group>

<Group title={t("app.dock.start")}>
  <Row label={t("app.dock.startIcon")} hint={t("app.dock.startIcon.hint")}>
    <div class="icons" role="radiogroup">
      {#each ICONS as icon (icon)}
        <button
          role="radio"
          aria-checked={cfg.startIcon === icon}
          class:on={cfg.startIcon === icon}
          title={t(`app.dock.startIcon.${icon}`)}
          onclick={() => (icon === "custom" && !cfg.startImage ? picker.click() : (cfg.startIcon = icon))}
        >
          {#if icon === "lumbak"}<img src="/logo.svg" alt="" />
          {:else if icon === "custom"}
            {#if cfg.startImage}<img src={cfg.startImage} alt="" />
            {:else}<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14" /></svg>{/if}
          {:else}
            <svg viewBox="0 0 24 24" style:color={startColor(cfg.startColor, cfg.accent)} fill="currentColor">{@html START_ICONS[icon]}</svg>
          {/if}
        </button>
      {/each}
    </div>
  </Row>
  <Row label={t("app.dock.startImage")} hint={t("app.dock.startImage.hint")}>
    <button class="file" onclick={() => picker.click()}>{t("app.dock.startImage.pick")}</button>
    <input bind:this={picker} type="file" accept="image/*" hidden onchange={pick} />
  </Row>
  <Row label={t("app.dock.startColor")} disabled={cfg.startIcon === "lumbak" || cfg.startIcon === "custom"}>
    <div class="color">
      <Segmented
        bind:value={() => (["auto", "accent"].includes(cfg.startColor) ? cfg.startColor : "custom"),
          (v) => (cfg.startColor = v === "custom" ? "#0078d4" : v)}
        options={[
          { value: "auto", label: t("app.dock.startColor.auto") },
          { value: "accent", label: t("app.dock.startColor.accent") },
          { value: "custom", label: t("app.dock.startColor.custom") },
        ]}
      />
      {#if cfg.startColor.startsWith("#")}<ColorPicker bind:value={cfg.startColor} />{/if}
    </div>
  </Row>
</Group>

<Group title={t("app.dock.bubbles")}>
  <Row label={t("app.dock.splitStart")} hint={t("app.dock.splitStart.hint")}>
    <Switch bind:checked={cfg.splitStart} />
  </Row>
  <Row label={t("app.dock.startSeparator")} disabled={cfg.splitStart}>
    <Switch bind:checked={cfg.startSeparator} />
  </Row>
  <Row label={t("app.dock.splitTray")} hint={t("app.dock.splitTray.hint")}>
    <Switch bind:checked={cfg.splitTray} />
  </Row>
</Group>

<Group title={t("app.dock.behavior")}>
  <Row label={t("app.dock.magnify")} hint={t("app.dock.magnify.hint")}>
    <Switch bind:checked={cfg.magnify} />
  </Row>
  <Row label={t("app.dock.magnifyScale")} disabled={!cfg.magnify}>
    <Slider
      bind:value={cfg.magnifyScale}
      min={1.2}
      max={2}
      step={0.05}
      format={(v) => `${Math.round(v * 100)}%`}
      disabled={!cfg.magnify}
    />
  </Row>
  <Row label={t("app.dock.perMonitor")} hint={t("app.dock.perMonitor.hint")}>
    <Switch bind:checked={cfg.perMonitor} />
  </Row>
</Group>

<Group title={t("app.dock.windows")}>
  <Row label={t("app.dock.previews")} hint={t("app.dock.previews.hint")}>
    <Switch bind:checked={cfg.previews} />
  </Row>
  <Row label={t("app.dock.previewDelay")} disabled={!cfg.previews}>
    <Slider bind:value={cfg.previewDelay} min={0} max={1500} step={50} format={(v) => `${v} ms`} disabled={!cfg.previews} />
  </Row>
  <Row label={t("app.dock.peek")} hint={t("app.dock.peek.hint")} disabled={!cfg.previews}>
    <Switch bind:checked={cfg.peek} disabled={!cfg.previews} />
  </Row>
</Group>

<style>
  .icons {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .icons button {
    display: grid;
    place-items: center;
    width: 38px;
    height: 38px;
    padding: 0;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 10px;
    background: rgb(255 255 255 / 0.05);
    color: #fff;
    transition:
      border-color 0.15s,
      background 0.15s;
  }
  .icons button:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .icons button.on {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .icons svg,
  .icons img {
    width: 22px;
    height: 22px;
    object-fit: contain;
  }
  .file {
    padding: 6px 12px;
    border: 1px solid rgb(255 255 255 / 0.1);
    border-radius: 8px;
    background: rgb(255 255 255 / 0.06);
    color: inherit;
  }
  .file:hover {
    background: rgb(255 255 255 / 0.1);
  }
  .color {
    display: flex;
    align-items: center;
    gap: 8px;
  }
</style>
