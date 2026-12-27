uniform sampler2D water;
uniform sampler2D nearby;
uniform bool emptyView;
uniform bool hasVolumeImage;
uniform sampler2D volumeImage;
uniform sampler2D fiberImage;
uniform bool hasFiber;

vec3 liquidBackground(vec2 uv){
    vec3 background=texture(water,uv).rgb;
    if(hasVolumeImage){
        vec4 layer=texture(volumeImage,uv);
        background=layer.rgb+(1.-layer.a)*background;
    }
    if(hasFiber){
        vec2 fiber=texture(fiberImage,uv).rg;
        float opacity=.68*(1.-exp(-2.4*fiber.r));
        vec3 reflected=vec3(.075,.205,.235)*fiber.g;
        background=background*(1.-opacity)+reflected;
    }
    return background;
}
