// The pilot's own OSD (pilot_osd.h), painted on the processor, laid over the whole picture.
Texture2D<float4> sheet : register(t0); // premultiplied
SamplerState bilinear : register(s0);
cbuffer Page : register(b0) { float white; }; // the code for white: 1, less when HDR
struct Corner { float4 position : SV_Position; float2 uv : TEXCOORD0; };
Corner panelcorner(uint i : SV_VertexID) { // one triangle, larger than the screen
    Corner c;
    c.uv = float2(i==1 ? 2 : 0, i==2 ? 2 : 0);
    c.position = float4(c.uv*float2(2,-2)+float2(-1,1),0,1);
    return c;
}
float4 panelcolour(Corner c) : SV_Target {
    float4 ink = sheet.Sample(bilinear,c.uv);
    return float4(ink.rgb*white,ink.a);
}
