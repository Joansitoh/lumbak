// The liquid look: frosted glass with a rounded edge. What is behind is blurred first, always, and seen
// through the glass: straight in the middle, bent where the edge curves down. Then its light is held
// within what text can be read over, the tint goes on, and light catches the edge.
//
// Three small programs: `shrink` makes the blurred pictures, `ps` draws the glasses from them, and
// `shade` draws the shadow under one, once.
Texture2D behind : register(t0);  // shrink: what to make smaller. ps: a third of the size, lightly blurred
Texture2D deeper : register(t1);  // ps: a twelfth, blurred a lot
SamplerState near : register(s0);
cbuffer Scene : register(b0) {
    float4 copy;    // size of the picture of what's behind; nothing; how many glasses
    float4 target;  // size of what is drawn; nothing; px per logical one
    float4 starts;  // the px of the monitor each of them starts at
    float4 panes[96]; // three each: x y w h, in px of the monitor | radius | tint
};
struct V { float4 at : SV_Position; float2 p : P; nointerpolation float4 box : B; nointerpolation float2 more : M; nointerpolation float4 tint : T; };

/* ---- the blurred pictures ---- */

struct F { float4 at : SV_Position; float2 uv : P; };

F all(uint i : SV_VertexID) {
    F o; o.uv = float2(i & 1, i >> 1);
    o.at = float4(o.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}

// Each px from the three by three it covers and touches, weighed: smaller and blurred in one go.
float4 shrink(F i) : SV_Target {
    float2 one = float2(ddx(i.uv.x), ddy(i.uv.y)) / 2;
    float4 c = 0;
    [unroll] for (int n = 0; n < 36; n++) {
        float2 at = float2(n % 6, n / 6) - 2.5;
        float w = exp(-dot(at, at) / 3.2);
        c += float4(behind.SampleLevel(near, i.uv + at * one, 0).rgb, 1) * w;
    }
    return float4(c.rgb / c.a, 1);
}

// Up again without squares showing: a cubic B-spline, in four reads.
float3 soft(Texture2D from, float2 uv) {
    float2 size; from.GetDimensions(size.x, size.y);
    float2 p = uv * size - 0.5, f = frac(p); p -= f;
    float2 f2 = f * f, f3 = f2 * f;
    float2 w0 = (1 - f) * (1 - f) * (1 - f) / 6, w1 = (4 - 6 * f2 + 3 * f3) / 6, w3 = f3 / 6, w2 = 1 - w0 - w1 - w3;
    float2 g0 = w0 + w1, g1 = w2 + w3;
    float2 a = (p - 0.5 + w1 / g0) / size, b = (p + 1.5 + w3 / g1) / size;
    return g0.y * (g0.x * from.SampleLevel(near, a, 0).rgb + g1.x * from.SampleLevel(near, float2(b.x, a.y), 0).rgb)
         + g1.y * (g0.x * from.SampleLevel(near, float2(a.x, b.y), 0).rgb + g1.x * from.SampleLevel(near, b, 0).rgb);
}

/* ---- the glasses ---- */

V vs(uint i : SV_VertexID, uint n : SV_InstanceID) {
    uint glasses = copy.w, one = n % glasses;
    float around = n < glasses ? 1 : 0;
    V o; o.box = panes[one * 3]; o.more = float2(panes[one * 3 + 1].x, around); o.tint = panes[one * 3 + 2];
    float pad = 32 * target.w * around;
    o.p = lerp(o.box.xy - pad, o.box.xy + o.box.zw + pad, float2(i & 1, i >> 1));
    o.at = float4((o.p - starts.zw) / target.xy * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}

// The compositor cuts it to the glass's shape, and may be a frame ahead: so there is some around it too,
// drawn first, for a neighbour's own to go over. Its own stops at its shape: over the corners of its box is that
// neighbour, when one pill is dragged over another.
float4 ps(V i) : SV_Target {
    float2 half_ = i.box.zw / 2, p = i.p - i.box.xy - half_;
    float least = min(i.box.z, i.box.w), r = min(i.more.x, least / 2), one = target.w;
    float2 k = abs(p) - half_ + r;
    float d = r - length(max(k, 0)) - min(max(k.x, k.y), 0); // in from the edge
    if (i.more.y > 0 ? d > 1 : d < -1) discard;

    // The way out: rounder than the box, so a square corner doesn't fold the picture.
    float round = min(max(r * 1.5, 0.36 * least), least / 2);
    float2 q = abs(p) - half_ + round;
    float2 n = sign(p) * (min(q.x, q.y) > 0 ? normalize(q) : q.x > q.y ? float2(1, 0) : float2(0, 1));

    // How big it is, 0 a pill and 1 a panel: a big one is thicker, so it bends and blurs more.
    float big = smoothstep(48 * one, 240 * one, least);

    // The edge is a quarter of a circle: flat where it meets the middle, steep at the rim, which looks further in.
    float band = min(0.4 * least, lerp(16, 26, big) * one), bend = min(0.55 * least, lerp(22, 44, big) * one);
    // (What is around it is as the inside, mirrored: seen for a frame when the glass is ahead, it is no bright frame.)
    float t = saturate(1 - abs(d) / band);
    float2 uv = (i.p - n * bend * (1 - sqrt(1 - t * t)) - starts.xy) / copy.xy;
    float3 c = lerp(soft(behind, uv), soft(deeper, uv), lerp(0.12, 0.9, big));

    // Colours a little richer; black lifted and white brought down, for what is written over it.
    c = lerp(dot(c, float3(0.2126, 0.7152, 0.0722)), c, 1.45);
    c = saturate(c) * lerp(0.7, 0.62, big) + 0.07;
    c = lerp(c, i.tint.rgb, i.tint.a);

    // The light comes from the top left, and out at the bottom right: a thin line, and a wider, faint glow
    // on the curve. It is the colour of what is there, brighter.
    float in_ = abs(d) / one, lit = pow(abs(dot(n, float2(0.7071, 0.7071))), 1.5);
    float rim = exp(-in_ * in_ / 1.4) * (0.3 + 0.7 * lit), glow = t * t * (0.25 + 0.75 * lit);
    c *= 1 - 0.15 * exp(-in_ / 4) * (1 - lit); // where no light comes, the edge is darker: it has a side
    c += (c * 0.9 + 0.32) * rim + (c * 0.45 + 0.05) * glow * 0.4;
    return float4(saturate(c), 1);
}

/* ---- the shadow ---- */

// Under a glass with corners of 20, in a square just big enough for it. (`panes` is not there: fixed numbers.)
float4 shade(F i) : SV_Target {
    float2 k = max(abs(i.uv - 0.5) * 89 - 0.5, 0);
    float d = saturate((length(k) - 12) / 32); // from inside the glass to where nothing is left
    return float4(0, 0, 0, 0.27 * (1 - d) * (1 - d));
}
