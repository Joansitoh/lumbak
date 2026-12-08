// Glass settings: styles and colour helpers (the dock draws the glass natively, apps/dock/src/bar/glass.rs).

/** Every knob of the glass. Styles are just starting points for these. */
export type Glass = {
  tint: string; // hex
  tintAlpha: number; // 0–1
  blur: number; // mip level, 0–6
  sat: number; // 0–2
  refract: number; // rim refraction, css px
  aberration: number; // rim colour split, css px
  bevel: number; // rim width, css px
  glow: number; // top-lit rim highlight ("inner glow"), 0–1.5
  edge: number; // 1px inner edge line, 0–1
  neon: number; // the edge lit in the accent, glowing out around the bar, 0–1 (0: off)
};

const BASE = { refract: 26, aberration: 4, bevel: 18, glow: 1, edge: 0.22, neon: 0 };
export const STYLES = {
  glass: { name: "Liquid Glass", glass: { ...BASE, tint: "#ffffff", tintAlpha: 0.04, blur: 1.2, sat: 1.4 } },
  clear: { name: "Clear", glass: { ...BASE, tint: "#ffffff", tintAlpha: 0, blur: 0, sat: 1.15 } },
  frosted: { name: "Frosted", glass: { ...BASE, tint: "#d9e0f2", tintAlpha: 0.18, blur: 4.5, sat: 1.5 } },
  midnight: { name: "Midnight", glass: { ...BASE, tint: "#080d1f", tintAlpha: 0.6, blur: 3.2, sat: 1.2 } },
  black: { name: "Black", glass: { ...BASE, tint: "#050508", tintAlpha: 0.88, blur: 3.5, sat: 1, glow: 0.5 } },
  white: { name: "White", glass: { ...BASE, tint: "#f7f7fa", tintAlpha: 0.62, blur: 3.2, sat: 1.1 } },
} satisfies Record<string, { name: string; glass: Glass }>;
export type StyleName = keyof typeof STYLES;

export const rgb = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16) / 255) as [number, number, number];
/** Dark text on a light, opaque-ish tint. */
export const isLight = (g: Glass) => {
  const [r, gr, b] = rgb(g.tint);
  return (0.299 * r + 0.587 * gr + 0.114 * b) * g.tintAlpha > 0.4;
};
