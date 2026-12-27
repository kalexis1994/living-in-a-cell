#version 300 es
precision highp float;
in vec3 point;
in vec3 surfaceNormal;
flat in float elevation;
uniform bool registered;
out vec4 pixel;
#include "fluid.glsl"
void main(){
    float d=length(point);
    if(d>=fluidLimit)discard;
    float facing=dot(normalize(point),normalize(surfaceNormal));
    // Cross the membrane without switching abruptly between the two faces.
    float side=facing>0.?1.-smoothstep(-3.,3.,elevation):smoothstep(-3.,3.,elevation);
    float opacity=.83*side*smoothstep(16.,32.,d)*shadowWeight(d)*smoothstep(0.,.55,abs(facing));
    pixel=vec4(0.,side*membraneScatter(d,facing),opacity,registered ? .66*opacity : 0.);
}
