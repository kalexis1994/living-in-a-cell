#version 300 es
precision highp float;
flat in vec3 center;
flat in float radius;
in vec3 direction;
uniform bool registered;
out vec4 pixel;
#include "fluid.glsl"
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<=0.)discard;
    float halfChord=sqrt(delta);
    float distanceNm=along-halfChord;
    if(distanceNm<=0.)distanceNm=along+halfChord;
    if(distanceNm<=0. || distanceNm>=fluidLimit)discard;
    // The molecular density pass takes over inside the local streaming horizon.
    float fade=smoothstep(16.,32.,distanceNm)*shadowWeight(distanceNm);
    float opacity=.83*fade*smoothstep(0.,.55,halfChord/radius);
    pixel=vec4(0.,membraneScatter(distanceNm,halfChord/radius),opacity,registered ? .66*opacity : 0.);
}
