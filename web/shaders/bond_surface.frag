#version 300 es
precision highp float;
flat in vec3 center;
flat in float radius;
flat in vec3 halfAxis;
flat in vec3 profile;
flat in vec3 firstColor;
flat in vec3 secondColor;
in vec3 direction;
out vec4 pixel;
#include "fluid.glsl"
#include "molecular_lighting.glsl"

void main(){
    float k=profile.z;
    if(k<.000001)discard;
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 origin=ray*along-center;
    if(dot(origin,origin)>radius*radius)discard;

    // Smooth minimum of the two squared sphere fields. Solve only the
    // interior band analytically. The original CPK pass supplies both caps.
    float offset=dot(origin,halfAxis)+profile.y;
    float slope=dot(ray,halfAxis);
    float a=k-slope*slope;
    float b=k*dot(origin,ray)-offset*slope;
    float c=k*(dot(origin,origin)+dot(halfAxis,halfAxis)-profile.x-k)-offset*offset;
    float discriminant=b*b-a*c;
    if(discriminant<=0.)discard;
    float root=sqrt(discriminant);
    float travel=b<0.?c/(-b+root):(-b-root)/a;
    float coordinate=(offset+travel*slope)/k;
    if(!(abs(coordinate)<1.))discard;
    float d=along+travel;
    if(d<.005 || d>=horizon)discard;
    vec3 normal=normalize(origin+travel*ray-coordinate*halfAxis);
    vec3 pigment=mix(firstColor,secondColor,smoothstep(-1.,1.,coordinate));
    gl_FragDepth=log2(1.-ray.z*d)/17.;
    pixel=molecularLight(ray*d,ray,normal,pigment,d);
}
