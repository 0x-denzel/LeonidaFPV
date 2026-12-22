// The finished game picture as BT.709 video-range NV12, scaled to the recording's size.
// Drawn twice: brightness at full size, colour at half size.
Texture2D<float4> picture : register(t0);
SamplerState smooth : register(s0);
cbuffer Settings : register(b0) {
    float2 texel;   // one source pixel in uv
    float wide;     // 1: the picture is HDR10 (PQ, BT.2020)
    float taps;     // 1: shrinking by more than two, so average four spots
};

struct Out { float4 pos : SV_Position; float2 uv : TEXCOORD0; };

Out vertex(uint id : SV_VertexID) {
    Out o;
    o.uv = float2((id << 1) & 2, id & 2);
    o.pos = float4(o.uv * float2(2, -2) + float2(-1, 1), 0, 1);
    return o;
}

// HDR10 to the SDR picture a player expects: paper white (203 nits) lands near 80%, and
// brighter highlights roll off instead of clipping.
float3 to_sdr(float3 pq) {
    float3 p = pow(saturate(pq), 1.0 / 78.84375);
    float3 nits = 10000.0 * pow(max(p - 0.8359375, 0.0) / (18.8515625 - 18.6875 * p), 1.0 / 0.1593017578);
    float3 c = mul(float3x3(1.660491, -0.587641, -0.072850,
                            -0.124550, 1.132900, -0.008349,
                            -0.018151, -0.100579, 1.118730), nits / 203.0);
    c = max(c, 0.0);
    float peak = max(c.r, max(c.g, c.b));
    float shown = peak <= 0.6 ? peak : 0.6 + 0.4 * (1.0 - exp(-(peak - 0.6) / 0.4 * 0.7));
    c = saturate(c * (peak > 1e-5 ? shown / peak : 1.0));
    return c <= 0.0031308 ? c * 12.92 : 1.055 * pow(max(c, 1e-6), 1.0 / 2.4) - 0.055;
}

float3 fetch(float2 uv) {
    float3 c = picture.SampleLevel(smooth, uv, 0).rgb;
    return wide > 0.5 ? to_sdr(c) : saturate(c);
}

float3 colour(float2 uv, float spread) {
    float2 d = texel * (taps > 0.5 ? 1.0 : 0.5 * spread);
    float3 sum = fetch(uv + d);
    if (d.x > 0.0)
        sum = 0.25 * (sum + fetch(uv - d) + fetch(uv + float2(d.x, -d.y)) + fetch(uv + float2(-d.x, d.y)));
    return sum;
}
float luma(Out i) : SV_Target {
    return (16.0 + 219.0 * dot(colour(i.uv, 0.0), float3(0.2126, 0.7152, 0.0722))) / 255.0;
}

float2 chroma(Out i) : SV_Target {
    float3 c = colour(i.uv, 1.0);
    float y = dot(c, float3(0.2126, 0.7152, 0.0722));
    return (128.0 + 224.0 * float2((c.b - y) / 1.8556, (c.r - y) / 1.5748)) / 255.0;
}
