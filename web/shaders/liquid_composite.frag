#version 300 es
precision highp float;
in vec2 uv;
uniform float time;
uniform float focal;
uniform float aspect;
uniform highp sampler2D sceneDepth;
uniform highp sampler2DShadow blockerDepth;
#include "fluid.glsl"
uniform bool useTransport;
uniform sampler2D transport;
#include "liquid_layers.glsl"
out vec4 pixel;

// Filter depth comparisons, never the surface colors. Subtract the
// coverage of distant blockers to keep contact local to the receiver.
float contactShadow(){
    float depth=exp2(texture(sceneDepth,uv).r*17.)-1.;
    vec2 direction=.5*focal*cameraLampPosition.xy/vec2(aspect,1.)
        +cameraLampPosition.z*(uv-.5);
    float bias=.06+.008*depth;
    float coverage=0.;
    for(int i=0;i<3;i++){
        float offset=.004*exp2(float(i));
        vec2 at=uv+direction*offset;
        if(any(lessThan(at,vec2(0.))) || any(greaterThan(at,vec2(1.))))break;
        float projection=1.+offset*(depth+cameraLampPosition.z);
        vec2 limit=log2(1.+max(vec2(0.),depth-vec2(bias,1.25))/projection)/17.;
        coverage+=texture(blockerDepth,vec3(at,limit.x))-texture(blockerDepth,vec3(at,limit.y));
    }
    return coverage*(.26/3.);
}

vec3 illuminate(vec4 surface,vec3 background){
    vec3 direct=surface.rgb+(1.-surface.a)*background;
    if(!useTransport)return direct;
    vec4 field=texture(transport,uv);
    float extinction=mix(.074,.03,surface.a);
    float shadow=surface.a>.15?contactShadow()*smoothstep(.15,.85,surface.a):0.;
    return (direct-shadow*surface.rgb)*(1.-extinction)+field.rgb*.24;
}

void main(){
    vec3 background=liquidBackground(uv);
    if(emptyView){pixel=vec4(illuminate(vec4(0.),background),1.);return;}
    vec4 local=texture(nearby,uv);
    float fog=1.-local.a;
    if(fog>.02){
        vec2 flow=sin(uv.yx*29.+time*.7+sin(uv*17.-time*.55));
        vec2 pitch=vec2(1./float(textureSize(nearby,0).x),1./float(textureSize(nearby,0).y));
        vec2 shift=flow*3.5*fog*pitch;
        vec2 radius=pitch*(3.+7.*fog*fog)*fog;
        vec4 blurred=vec4(0.);
        float sum=0.;
        for(int i=0;i<6;i++){
            float angle=float(i)*2.4;
            vec2 delta=radius*vec2(cos(angle),sin(angle))*sqrt(float(i)*.34);
            vec4 sampleColor=texture(nearby,uv+shift+delta);
            float weight=1.-smoothstep(.22,.68,abs(sampleColor.a-local.a));
            blurred+=sampleColor*weight;
            sum+=weight;
        }
        local=(local+blurred)/(1.+sum);
    }
    pixel=vec4(illuminate(local,background),1.);
}
