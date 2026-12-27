#version 300 es
precision highp float;
layout(location=0) in vec4 samplePoint;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float horizon;
uniform float atomHorizon;
uniform bool lipidDensity;
#include "fluid.glsl"
out vec2 local;
flat out vec2 strength;
flat out int edgeScatter;
void main(){
    vec3 center=(view*vec4(samplePoint.xyz,1.)).xyz;
    float distanceToEye=length(center);
    float depth=-center.z;
    float fadeIn=smoothstep(atomHorizon*.46,atomHorizon*.93,distanceToEye);
    float fadeOut=1.-smoothstep(max(atomHorizon,horizon*.48),horizon,distanceToEye);
    bool core=lipidDensity && samplePoint.w<-.6;
    edgeScatter=lipidDensity && !core?1:0;
    if(lipidDensity){
        // Only the chain bundle extends through the 6 nm packing margin.
        float reach=core?horizon:horizon-6.;
        fadeIn=smoothstep(atomHorizon*.31,atomHorizon*.77,distanceToEye);
        fadeOut=1.-smoothstep(reach*.70,reach,distanceToEye);
    }
    if(depth<=0. || fadeIn*fadeOut<=0.){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    bool linker=samplePoint.w<0.;
    float spread=mix(linker?1.8:2.4,4.8,smoothstep(22.,horizon,distanceToEye));
    float weight=abs(samplePoint.w)*fadeIn*fadeOut*(linker?.60:.23);
    float scattered=lightThroughFluid(distanceToEye);
    strength=weight*vec2(1.,scattered);
    if(lipidDensity){
        // The core contributes diffuse extinction through both leaflets.
        float radius=abs(samplePoint.w);
        spread=radius*mix(1.48,1.92,smoothstep(13.,horizon,distanceToEye));
        float attenuation=fadeIn*fadeOut*radius*radius/(spread*spread);
        vec2 response=samplePoint.w>0.?vec2(1.2,.58):vec2(.34,.08);
        strength=attenuation*(core?vec2(.28,.19):response)*vec2(1.,scattered);
    }
    local=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 projected=center.xy/depth;
    vec2 extents=sqrt(1.+projected*projected)*spread/depth;
    gl_Position=vec4((projected+local*extents)*focal/vec2(aspect,1.),0.,1.);
}

