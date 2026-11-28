// WMO weather codes → kind → inline SVG (24×24) and i18n key "weather.k.<kind>".
export type Kind = "clear" | "partly" | "cloudy" | "fog" | "drizzle" | "rain" | "snow" | "storm";

export function kind(code: number): Kind {
  if (code === 0) return "clear";
  if (code <= 2) return "partly";
  if (code === 3) return "cloudy";
  if (code === 45 || code === 48) return "fog";
  if (code >= 51 && code <= 57) return "drizzle";
  if ((code >= 71 && code <= 77) || code === 85 || code === 86) return "snow";
  if (code >= 95) return "storm";
  return "rain"; // 61–67, 80–82
}

const SUN = "#ffc940";
const RAIN = "#5ab0ff";
const sun = (cx: number, cy: number, r: number, ray: number) =>
  `<circle cx="${cx}" cy="${cy}" r="${r}" fill="${SUN}"/><g stroke="${SUN}">${[0, 45, 90, 135, 180, 225, 270, 315]
    .map((a) => {
      const c = Math.cos((a * Math.PI) / 180);
      const s = Math.sin((a * Math.PI) / 180);
      const f = (n: number) => n.toFixed(2);
      return `<path d="M${f(cx + c * (r + 2))} ${f(cy + s * (r + 2))}L${f(cx + c * (r + 2 + ray))} ${f(cy + s * (r + 2 + ray))}"/>`;
    })
    .join("")}</g>`;
const MOON = (x: number, y: number, s: number) =>
  `<path transform="translate(${x} ${y}) scale(${s})" d="M20 14.5A8.5 8.5 0 1 1 9.5 4a6.8 6.8 0 0 0 10.5 10.5z"/>`;
const CLOUD = "M7 19h10a4 4 0 0 0 .6-7.95A5.5 5.5 0 0 0 7.1 11.5 3.75 3.75 0 0 0 7 19z";
const SMALL_CLOUD = "M7 20h8.5a3.5 3.5 0 0 0 .5-6.97A4.8 4.8 0 0 0 7 13.6a3.2 3.2 0 0 0 0 6.4z";
// The sun/moon behind a cloud is masked so the outline stays clean on any background.
const behind = (body: string) =>
  `<defs><mask id="wx-m"><rect width="24" height="24" fill="#fff"/><path d="${SMALL_CLOUD}" stroke="#000" stroke-width="4" fill="#000"/></mask></defs><g mask="url(#wx-m)">${body}</g><path d="${SMALL_CLOUD}"/>`;
const up = (d: string) => `<path transform="translate(0 -3)" d="${d}"/>`;

const svg = (body: string) =>
  `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round">${body}</svg>`;

/** `mono`: everything in the text color (sun disc outlined, no blue / yellow). */
export function icon(code: number, day = true, mono = false): string {
  const s = draw(code, day);
  return mono ? s.replaceAll(`fill="${SUN}"`, 'fill="none"').replaceAll(SUN, "currentColor").replaceAll(RAIN, "currentColor") : s;
}

function draw(code: number, day: boolean): string {
  switch (kind(code)) {
    case "clear":
      return svg(day ? sun(12, 12, 4.2, 2.6) : MOON(0, 0, 1));
    case "partly":
      return svg(behind(day ? sun(15.5, 8.5, 3, 1.8) : MOON(9, 1, 0.55)));
    case "cloudy":
      return svg(`<path d="${CLOUD}"/>`);
    case "fog":
      return svg(`${up(CLOUD)}<path d="M4 19.5h16M7 22h10" opacity=".7"/>`);
    case "drizzle":
      return svg(`${up(CLOUD)}<g stroke="${RAIN}" stroke-width="2.4"><path d="M8 20h0M12 21.5h0M16 20h0"/></g>`);
    case "rain":
      return svg(`${up(CLOUD)}<g stroke="${RAIN}"><path d="M8.5 18.5l-1 3M12.5 18.5l-1 3M16.5 18.5l-1 3"/></g>`);
    case "snow":
      return svg(`${up(CLOUD)}<g stroke-width="2.4"><path d="M8 19.5h0M12 21.5h0M16 19.5h0M10 22.5h0M14 22.5h0" opacity=".8"/></g>`);
    case "storm":
      return svg(`${up(CLOUD)}<path d="M12.5 16.5l-2 3.5h3l-2 3.5" stroke="${SUN}"/>`);
  }
}
