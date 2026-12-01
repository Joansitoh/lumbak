// Hover panels that grow wide instead of tall: the dock's rule (apps/dock/src/widgets/cols.rs,
// drawn with ui/widgets/cols.slint) for Settings' previews, so they lay out as the dock does. Keep
// the numbers in step with cols.rs.
// - A long list goes on in a new column after `per` rows (`grid`, the panel's "Filas por columna"),
//   its columns as wide as one row and COL_GAP apart (`gridStyle` lays it out in CSS).
// - A panel whose sections, stacked, would be taller than MAX_H flows them into two columns: the
//   first ones on the left, the rest on the right, split where the taller column is the shortest
//   (`flow`; PopCols.svelte draws it). A section narrower than its column stretches to it.

/** Space between a panel's columns, and between a list's (cols.rs `COL_GAP`). */
export const COL_GAP = 20;

/** The tallest a panel's content may be before its sections flow into two columns (cols.rs `MAX_H`):
 *  a fixed number, so the preview lays out as the dock does on any screen. */
export const MAX_H = 440;

/** A list in columns: `rows` to a column (the last may have fewer), top to bottom, then left to right. */
export type Grid = { cols: number; rows: number };

/** `n` items, at most `per` rows to a column (0: all in one). */
export function grid(n: number, per: number): Grid {
  if (n <= 0) return { cols: 0, rows: 0 };
  const rows = per > 0 ? Math.min(per, n) : n;
  return { cols: Math.ceil(n / rows), rows };
}

/** The list's width with columns `colW` wide. */
export function gridWidth(g: Grid, colW: number): number {
  const c = Math.max(1, g.cols);
  return c * colW + (c - 1) * COL_GAP;
}

/** Inline style for a CSS grid that lays a list out as the dock does: columns `colW` wide, `rowGap`
 *  between the rows of a column. */
export function gridStyle(g: Grid, colW: number, rowGap = 0): string {
  return [
    "display: grid",
    "grid-auto-flow: column",
    `grid-template-rows: repeat(${Math.max(1, g.rows)}, auto)`,
    `grid-template-columns: repeat(${Math.max(1, g.cols)}, ${colW}px)`,
    `column-gap: ${COL_GAP}px`,
    `row-gap: ${rowGap}px`,
    "align-content: start",
  ].join("; ");
}

/** A panel's section: its natural width and height (0: not shown), and the space above it when
 *  another section is above it in its column. */
export type Sec = { w: number; h: number; sep: number };

/** A section, shown or not. */
export const sec = (on: boolean, w: number, h: number, sep: number): Sec => ({ w, h: on ? Math.max(0, h) : 0, sep });

/** The panel laid out: its columns (each as wide as its widest section, with its sections' indices
 *  in order) and the content's size. */
export type Flow = { cols: { w: number; secs: number[] }[]; w: number; h: number; split: boolean };

/** cols.rs `flow`: the sections top to bottom, or in two columns if that's taller than `maxH`. */
export function flow(secs: Sec[], maxH = MAX_H): Flow {
  const vis = secs.flatMap((s, i) => (s.h > 0 ? [i] : []));
  const n = vis.length;
  const stack = (a: number, b: number) => vis.slice(a, b).reduce((sum, i, k) => sum + secs[i].h + (k > 0 ? secs[i].sep : 0), 0);
  let left = n;
  if (n >= 2 && stack(0, n) > maxH) {
    const taller = (k: number) => Math.max(stack(0, k), stack(k, n));
    left = 1;
    for (let k = 2; k < n; k++) if (taller(k) < taller(left)) left = k;
  }
  const cols = [vis.slice(0, left), vis.slice(left)]
    .filter((c) => c.length)
    .map((c) => ({ w: Math.max(...c.map((i) => secs[i].w)), secs: c }));
  const w = cols.reduce((sum, c) => sum + c.w, 0) + Math.max(0, cols.length - 1) * COL_GAP;
  return { cols, w, h: Math.max(0, ...cols.map((c) => stack(vis.indexOf(c.secs[0]), vis.indexOf(c.secs[0]) + c.secs.length))), split: left < n };
}
