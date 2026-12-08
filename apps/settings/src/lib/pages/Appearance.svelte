<script lang="ts">
  import { STYLES, type Glass, type StyleName } from "$lib/glass";
  import { t } from "$lib/i18n.svelte";
  import { withStyle } from "$lib/settings";
  import { Group, Row, Slider, ColorPicker } from "$lib/components";
  import Card from "./Card.svelte";
  import { cfg } from "./state.svelte";

  const ACCENTS = ["#4f9dff", "#a970ff", "#ff5fa2", "#ff6b4a", "#ffb02e", "#3ecf6e", "#2ec4d6", "#9aa3b2"];
  // Swatch gradients that hint at each style.
  const PREVIEW: Record<StyleName, string> = {
    glass: "linear-gradient(135deg, rgb(255 255 255 / .35), rgb(255 255 255 / .08))",
    clear: "linear-gradient(135deg, rgb(255 255 255 / .18), rgb(255 255 255 / .02))",
    frosted: "linear-gradient(135deg, rgb(220 228 245 / .55), rgb(200 210 235 / .3))",
    midnight: "linear-gradient(135deg, #1b2440, #0a0f1f)",
    black: "linear-gradient(135deg, #1a1a1c, #050506)",
    white: "linear-gradient(135deg, #ffffff, #e9ebf0)",
  };
  // Glass sliders: [key, min, max, step, unit, has a hint]. refract / aberration / bevel stay in
  // the settings file (old files load) but the native dock doesn't draw them, so no slider.
  const KNOBS = [
    ["tintAlpha", 0, 1, 0.01, "%", true],
    ["blur", 0, 6, 0.1, "", false],
    ["sat", 0, 2, 0.05, "%", false],
    ["glow", 0, 1.5, 0.05, "%", true],
    ["edge", 0, 1, 0.02, "%", true],
    ["neon", 0, 1, 0.05, "%", true],
  ] as const;
  const fmt = (unit: string) => (v: number) =>
    unit === "%" ? `${Math.round(v * 100)}%` : `${+v.toFixed(1)}${unit ? " " + unit : ""}`;
  const styles = Object.keys(STYLES) as StyleName[];

  // Material chip, read off the glass itself.
  const material = (g: Glass) => (g.tintAlpha >= 0.55 ? "solid" : g.tintAlpha < 0.02 ? "clear" : "glass");

</script>

<Group title={cfg.style === "custom" ? `${t("app.look.style")} · ${t("app.look.custom")}` : t("app.look.style")} moreLabel={t("app.look.tune")}>
  <div class="cards">
    {#each styles as s}
      <Card on={cfg.style === s} name={t(`app.style.${s}`)} onclick={() => Object.assign(cfg, withStyle(cfg, s))}>
        <span class="mini" style:background={PREVIEW[s]}></span>
        {#snippet tags()}<span class="tag">{t(`app.mat.${material(STYLES[s].glass)}`)}</span>{/snippet}
      </Card>
    {/each}
  </div>
  <Row label={t("app.look.accent")} hint={t("app.look.accentHint")}>
    <div class="accents" role="radiogroup">
      {#each ACCENTS as a}
        <button
          class="swatch"
          role="radio"
          aria-checked={cfg.accent === a}
          class:on={cfg.accent === a}
          style:background={a}
          aria-label={a}
          onclick={() => (cfg.accent = a)}
        ></button>
      {/each}
      <div class="swatch rainbow" class:on={!ACCENTS.includes(cfg.accent)} title={t("app.look.otherColor")}>
        <ColorPicker bind:value={cfg.accent} />
      </div>
    </div>
  </Row>
  {#snippet more()}
    <!-- Any input in here (sliders, color) turns the style into "custom". -->
    <div oninput={() => (cfg.style = "custom")}>
      <p class="lead">{t("app.look.tuneHint")}</p>
      <Row label={t("app.look.tint")}>
        <div class="swatch" style:background={cfg.glass.tint} title={t("app.look.tint")}>
          <ColorPicker bind:value={cfg.glass.tint} />
        </div>
      </Row>
      {#each KNOBS as [key, min, max, step, unit, hint]}
        <Row label={t(`app.knob.${key}`)} hint={hint ? t(`app.knob.${key}.hint`) : undefined}>
          <Slider bind:value={cfg.glass[key]} {min} {max} {step} format={fmt(unit)} />
        </Row>
      {/each}
    </div>
  {/snippet}
</Group>

<!-- Not the bar's glass: its own group (changing it keeps the style). -->
<Group title={t("app.look.panels")}>
  <Row label={t("app.look.panelOpacity")} hint={t("app.look.panelOpacity.hint")}>
    <Slider bind:value={cfg.panelOpacity} min={0.8} max={1} step={0.01} format={fmt("%")} />
  </Row>
</Group>

<style>
  .lead {
    margin: 0;
    padding: 10px 16px 0;
    font-size: 12px;
    line-height: 1.35;
    color: var(--text-2);
  }
  .mini {
    width: 68%;
    height: 14px;
    margin-bottom: 8px;
    border-radius: 6px;
    border: 1px solid rgb(255 255 255 / 0.35);
    backdrop-filter: blur(4px);
    transition: scale 0.2s ease-out;
  }

  .accents {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .swatch {
    position: relative;
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.2);
    cursor: pointer;
    transition:
      scale 0.15s ease-out,
      box-shadow 0.15s ease-out;
  }
  .swatch:hover {
    scale: 1.12;
  }
  .swatch.on {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px #fff;
  }
  .swatch:focus-visible,
  .swatch:has(:global(.sw:focus-visible)) {
    outline: 2px solid var(--accent);
    outline-offset: 4px;
  }
  .rainbow {
    background: conic-gradient(#f44, #fd4, #4f6, #4df, #46f, #f4d, #f44);
  }
  /* The picker's own swatch becomes an invisible hit area over the circle. */
  .swatch :global(.sw) {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    opacity: 0;
    border-radius: 50%;
  }
</style>
