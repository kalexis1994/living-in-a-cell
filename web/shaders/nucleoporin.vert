#version 300 es
precision highp float;
layout(location=0) in vec4 sphere;
layout(location=1) in vec3 identity;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float horizon;
uniform vec3 elementColors[17];
uniform vec3 poreOffsets[192];
flat out vec3 center;
flat out float radius;
flat out vec3 color;
out vec3 direction;
#include "molecular_projection.glsl"

void main(){
    // The angular coordinate wraps around eight spokes. The fractional
    // entity field encodes height relative to the two membrane midplanes.
    int base=int(identity.z)/8*24;
    int spoke=int(identity.z)%8;
    int next=(spoke+1)%8;
    float t=fract(identity.z);
    float height=(fract(identity.y)-.5)*4.;
    int face=base+(height<0.?0:16);
    vec3 waist=mix(poreOffsets[base+8+spoke],poreOffsets[base+8+next],t);
    vec3 ring=mix(poreOffsets[face+spoke],poreOffsets[face+next],t);
    projectAtom(vec4(sphere.xyz+mix(waist,ring,abs(height)),sphere.w));
    int entity=int(identity.y);
    vec3 pigment=vec3(.69,.52,.91);
    if(entity==2 || entity==8) pigment=vec3(.98,.56,.29);
    else if(entity>=10 && entity<=12) pigment=vec3(.43,.72,.99);
    else if(entity>=13 && entity<=21) pigment=vec3(.86,.48,.69);
    else if(entity==1 || entity>=22) pigment=vec3(.98,.74,.47);
    pigment*=.87+.16*fract(float(entity)*.618);
    color=mix(pigment,elementColors[int(identity.x)],elementWeight(length(center)));
}
