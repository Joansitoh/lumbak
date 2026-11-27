// Liquid glass: refract the desktop wallpaper that sits behind the dock.
// One WebGL2 draw on demand (wallpaper/size/style change), zero GPU while idle.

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
};

const BASE = { refract: 26, aberration: 4, bevel: 18, glow: 1, edge: 0.22 };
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

export type Frame = {
  origin: [number, number]; // dock top-left relative to its monitor, physical px
  screen: [number, number]; // monitor size, physical px
  radius: number; // css px
  glass: Glass;
};

const VERT = `#version 300 es
void main() {
  vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2);
  gl_Position = vec4(p * 2.0 - 1.0, 0.0, 1.0);
}`;

const FRAG = `#version 300 es
precision highp float;
uniform sampler2D uTex;
uniform vec2 uImg, uScreen, uOrigin, uSize;
uniform float uRadius, uDpr, uBlur, uSat, uHasTex, uRefract, uAberr, uBevel, uGlow, uEdge;
uniform vec4 uTint;
out vec4 o;

float sdRound(vec2 p, vec2 b, float r) {
  vec2 q = abs(p) - b + r;
  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
}

// Wallpaper pixel at a screen position ("fill" fit: cover + center).
vec3 wall(vec2 px) {
  float s = max(uScreen.x / uImg.x, uScreen.y / uImg.y);
  vec2 uv = (px - (uScreen - uImg * s) * 0.5) / (uImg * s);
  return textureLod(uTex, clamp(uv, 0.0, 1.0), uBlur).rgb;
}

void main() {
  vec2 frag = vec2(gl_FragCoord.x, uSize.y - gl_FragCoord.y);
  vec2 c = uSize * 0.5, p = frag - c;
  float r = uRadius * uDpr;
  float d = sdRound(p, c, r);
  float aa = clamp(0.5 - d, 0.0, 1.0);
  if (aa <= 0.0) { o = vec4(0.0); return; }

  vec2 e = vec2(1.0, 0.0);
  vec2 n = normalize(vec2(
    sdRound(p + e.xy, c, r) - sdRound(p - e.xy, c, r),
    sdRound(p + e.yx, c, r) - sdRound(p - e.yx, c, r)) + 1e-5);

  // Bevel: 0 in the flat middle, 1 at the rim. The rim bends light like a convex lens.
  float bevel = max(uBevel, 1.0) * uDpr;
  float t = clamp(1.0 + d / bevel, 0.0, 1.0);
  float bend = t * t * t;
  vec2 at = uOrigin + frag - n * bend * uRefract * uDpr;

  // Chromatic aberration: each channel refracts a little differently.
  float ca = bend * uAberr * uDpr;
  vec3 col = uHasTex > 0.5
    ? vec3(wall(at + n * ca).r, wall(at).g, wall(at - n * ca).b)
    : vec3(0.22, 0.25, 0.32);

  float l = dot(col, vec3(0.299, 0.587, 0.114));
  col = mix(vec3(l), col, uSat);
  col = mix(col, uTint.rgb, uTint.a);

  // Light from the top: bright upper rim, faint bounce on the lower one, 1px inner edge.
  float rim = smoothstep(bevel * 0.7, 0.0, -d);
  col += rim * max(dot(n, normalize(vec2(-0.3, -1.0))), 0.0) * 0.5 * uGlow;
  col += rim * max(dot(n, normalize(vec2(0.3, 1.0))), 0.0) * 0.15 * uGlow;
  col += smoothstep(1.2 * uDpr, 0.0, abs(d + 0.8 * uDpr)) * uEdge;

  o = vec4(clamp(col, 0.0, 1.0) * aa, aa);
}`;

// One WebGL context per window, shared by every bubble: each bubble draws into it and takes the
// frame as a bitmap. A context per bubble meant a context and a full wallpaper texture per bubble.
// Lazy: the menu/preview/settings windows import this file only for the helpers above.
let gl: WebGL2RenderingContext | null = null;
let u: (name: string) => WebGLUniformLocation | null;
let img: [number, number] | null = null;
let lodShift = 0;

function context() {
  if (gl) return gl;
  const g = new OffscreenCanvas(1, 1).getContext("webgl2", { premultipliedAlpha: true, antialias: false })!;
  const sh = (type: number, src: string) => {
    const s = g.createShader(type)!;
    g.shaderSource(s, src);
    g.compileShader(s);
    if (!g.getShaderParameter(s, g.COMPILE_STATUS)) throw new Error(g.getShaderInfoLog(s)!);
    return s;
  };
  const prog = g.createProgram()!;
  g.attachShader(prog, sh(g.VERTEX_SHADER, VERT));
  g.attachShader(prog, sh(g.FRAGMENT_SHADER, FRAG));
  g.linkProgram(prog);
  g.useProgram(prog);
  u = (name) => g.getUniformLocation(prog, name);
  g.bindTexture(g.TEXTURE_2D, g.createTexture());
  return (gl = g);
}

/** `bmp` may be a downscaled copy of a `srcWidth`-wide wallpaper: blur levels stay relative to
 *  the original, so the look doesn't change. The bitmap can be closed afterwards. */
export function setWallpaper(bmp: ImageBitmap, srcWidth = bmp.width) {
  const gl = context();
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, bmp);
  gl.generateMipmap(gl.TEXTURE_2D); // mip levels = free blur
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  img = [bmp.width, bmp.height];
  lodShift = Math.log2(srcWidth / bmp.width);
}

/** A glass surface on `canvas` (sized by CSS). Draws only when `render` is called. */
export function createGlass(canvas: HTMLCanvasElement) {
  const out = canvas.getContext("bitmaprenderer")!;
  return function render(f: Frame) {
    const gl = context();
    const dpr = devicePixelRatio;
    const w = Math.round(canvas.clientWidth * dpr);
    const h = Math.round(canvas.clientHeight * dpr);
    if (!w || !h) return; // hidden bubble
    const c = gl.canvas as OffscreenCanvas;
    c.width = w;
    c.height = h;
    gl.viewport(0, 0, w, h);
    const s = f.glass;
    gl.uniform2f(u("uImg"), ...(img ?? [1, 1]));
    gl.uniform2f(u("uScreen"), ...f.screen);
    gl.uniform2f(u("uOrigin"), ...f.origin);
    gl.uniform2f(u("uSize"), w, h);
    gl.uniform1f(u("uRadius"), f.radius);
    gl.uniform1f(u("uDpr"), dpr);
    gl.uniform1f(u("uBlur"), Math.max(s.blur - lodShift, 0));
    gl.uniform1f(u("uSat"), s.sat);
    gl.uniform1f(u("uHasTex"), img ? 1 : 0);
    gl.uniform4f(u("uTint"), ...rgb(s.tint), s.tintAlpha);
    gl.uniform1f(u("uRefract"), s.refract);
    gl.uniform1f(u("uAberr"), s.aberration);
    gl.uniform1f(u("uBevel"), s.bevel);
    gl.uniform1f(u("uGlow"), s.glow);
    gl.uniform1f(u("uEdge"), s.edge);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    out.transferFromImageBitmap(c.transferToImageBitmap());
  };
}
