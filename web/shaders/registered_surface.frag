#version 300 es
precision highp float;
in vec3 point;
uniform vec3 regionTint;
uniform bool shadowPass;
out vec4 pixel;
#include "fluid.glsl"
void main(){
    vec3 normal=normalize(cross(dFdx(point),dFdy(point)));
    float d=length(point);
    if(d>=fluidLimit)discard;
    float facing=abs(dot(normal,normalize(point)));
    if(shadowPass){
        pixel=vec4(0.,membraneScatter(d,facing),0.,(.64-.24*facing)*shadowWeight(d));
        return;
    }
    float light=.22+.65*abs(dot(normal,normalize(vec3(.3,.62,.8))));
    float transmission=shadowWeight(d);
    float beam=beamStrength(-point.z/d);
    vec3 diffuse=scatterColor(regionTint,d)*light*(.07+.65*beam*lightThroughFluid(d))*transmission;
    pixel=vec4(diffuse,transmission*.64);
    gl_FragDepth=log2(1.-point.z)/17.;
}
