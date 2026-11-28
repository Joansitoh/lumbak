<script lang="ts">
  import { STYLES, type StyleName } from "$lib/glass";
  import { t } from "$lib/i18n.svelte";
  import { withStyle } from "$lib/settings";
  import { Group, Row, Slider, ColorPicker } from "$lib/components";
  import Icon from "./Icon.svelte";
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
  // Glass sliders: [key, min, max, step, unit, has a hint]
  const KNOBS = [
    ["tintAlpha", 0, 1, 0.01, "%", true],
    ["blur", 0, 6, 0.1, "", false],
    ["sat", 0, 2, 0.05, "%", true],
    ["refract", 0, 60, 1, "px", true],
    ["aberration", 0, 12, 0.5, "px", true],
    ["bevel", 2, 40, 1, "px", false],
    ["glow", 0, 1.5, 0.05, "%", true],
    ["edge", 0, 1, 0.02, "%", true],
  ] as const;
  const fmt = (unit: string) => (v: number) =>
    unit === "%" ? `${Math.round(v * 100)}%` : `${+v.toFixed(1)}${unit ? " " + unit : ""}`;
  const styles = Object.keys(STYLES) as StyleName[];
</script>

<Group title={t("app.look.style")}>
  <div class="styles">
    {#each styles as s}
      <button class="style" class:on={cfg.style === s} onclick={() => Object.assign(cfg, withStyle(cfg, s))}>
        <span class="wall"><span class="mini" style:background={PREVIEW[s]}></span></span>
        <span class="name">
          {t(`app.style.${s}`)}
          {#if cfg.style === s}<Icon name="check" size={14} stroke={2.4} />{/if}
        </span>
      </button>
    {/each}
  </div>
</Group>

<Group title={cfg.style === "custom" ? `${t("app.look.glass")} · ${t("app.look.custom")}` : t("app.look.glass")}>
  <!-- Any input in here (sliders, color) turns the style into "custom". -->
  <div oninput={() => (cfg.style = "custom")}>
    <Row label={t("app.look.tint")} hint={t("app.look.glassHint")}>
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
</Group>

<Group>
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
</Group>

<style>
  .styles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(130px, 1fr));
    gap: 10px;
    padding: 12px;
  }
  .style {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 6px 6px 8px;
    border: 1px solid var(--line);
    border-radius: 12px;
    background: rgb(255 255 255 / 0.03);
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition:
      border-color 0.15s ease-out,
      background 0.15s ease-out,
      box-shadow 0.2s ease-out,
      translate 0.2s ease-out;
  }
  .style:hover {
    background: rgb(255 255 255 / 0.07);
    translate: 0 -1px;
  }
  .style.on {
    border-color: var(--accent);
    box-shadow: 0 0 0 1px var(--accent);
  }
  .style:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  /* A tiny wallpaper with a tiny dock on it. */
  .wall {
    display: grid;
    place-items: end center;
    height: 58px;
    border-radius: 8px;
    background:
      radial-gradient(circle at 30% 20%, #ff8a5c, transparent 55%),
      radial-gradient(circle at 80% 70%, #5c7cff, transparent 50%),
      #2b3350;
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
  .style:hover .mini {
    scale: 1.06;
  }
  .name {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    font-size: 12.5px;
  }
  .name :global(svg) {
    color: var(--accent);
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
