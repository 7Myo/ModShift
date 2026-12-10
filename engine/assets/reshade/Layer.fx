#ifndef LAYER_SOURCE
#define LAYER_SOURCE "Layer.png"
#endif
texture Scene : COLOR;
sampler SceneSampler { Texture = Scene; };
texture LayerTexture < source = LAYER_SOURCE; > { Width = 1280; Height = 720; Format = RGBA8; };
sampler LayerSampler { Texture = LayerTexture; };
void FullscreenVS(uint id : SV_VertexID, out float4 position : SV_Position, out float2 uv : TEXCOORD)
{
    uv = float2((id << 1) & 2, id & 2);
    position = float4(uv * float2(2, -2) + float2(-1, 1), 0, 1);
}
float4 LayerPS(float4 position : SV_Position, float2 uv : TEXCOORD) : SV_Target
{
    float4 scene = tex2D(SceneSampler, uv);
    float4 layer = tex2D(LayerSampler, uv);
    return float4(lerp(scene.rgb, layer.rgb, layer.a), scene.a);
}
technique Layer
{
    pass
    {
        VertexShader = FullscreenVS;
        PixelShader = LayerPS;
    }
}
