#version 300 es
precision highp float;
in vec2 uv;
uniform highp sampler2D sceneDepth;
uniform float aspect;
uniform float focal;
#include "fluid.glsl"
#include "liquid_layers.glsl"
out vec4 pixel;

float axialDepth(vec2 at){
    return exp2(texture(sceneDepth,at).r*17.)-1.;
}

// Follow the projected lamp ray in inverse depth. For each blocker find
// where its shadow begins along the viewing ray. Integrate the remaining
// column separately from the shadow at the receiving surface.
float columnOcclusion(float receiver){
    vec2 towardsLamp=.5*focal*cameraLampPosition.xy/vec2(aspect,1.)
        +cameraLampPosition.z*(uv-.5);
    float column=0.;
    float stepSize=.004;
    for(int i=0;i<4;i++){
        vec2 at=uv+towardsLamp*stepSize;
        if(any(lessThan(at,vec2(0.))) || any(greaterThan(at,vec2(1.))))break;
        float hit=axialDepth(at);
        float gap=receiver-hit*(1.+stepSize*(receiver+cameraLampPosition.z));
        if(gap>0.){
            float opacity=texture(nearby,at).a;
            float bias=.045+.006*hit;
            float blocked=opacity*smoothstep(bias,3.*bias,gap);
            float fraction=gap/max(.001,receiver*(1.-stepSize*hit));
            column=max(column,blocked*clamp(fraction,0.,1.));
        }
        stepSize*=2.4;
    }
    return column;
}

void main(){
    vec4 front=emptyView?vec4(0.):texture(nearby,uv);
    vec3 background=liquidBackground(uv);
    vec2 slope=(uv*2.-1.)*vec2(aspect,1.)/focal;
    float axialLimit=.55*visibilityRange()/length(vec3(slope,1.));
    float depth=emptyView?axialLimit:min(axialLimit,axialDepth(uv));
    float shadow=emptyView?0.:columnOcclusion(depth);
    // Only diffuse light carries the column shadow through the fluid.
    vec3 lit=front.rgb+(1.-front.a)*background*(1.-.35*shadow);
    float scatter=mix(.87,.32+.38*smoothstep(0.,28.,depth),front.a);
    pixel=vec4(lit*scatter,1.);
}
