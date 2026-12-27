#version 300 es
precision highp float;
precision highp int;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
in vec3 direction;
out vec4 pixel;
#include "fluid.glsl"
#include "molecular_lighting.glsl"
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.)discard;
    float distanceToEye=along-sqrt(delta);
    if(distanceToEye<.005 || distanceToEye>=horizon)discard;
    vec3 point=distanceToEye*ray;
    gl_FragDepth=log2(1.-point.z)/17.;
    vec3 normal=(point-center)/radius;
    pixel=molecularLight(point,ray,normal,color,distanceToEye);
}
