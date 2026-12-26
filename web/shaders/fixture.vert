#version 300 es
precision highp float;
layout(location=0) in vec4 placement;
layout(location=1) in vec4 rotation;
uniform highp sampler2D catalog;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform int atomCount;
uniform int firstRow;
uniform int dnaCount;
uniform int primaryCount;
uniform int nextRow;
uniform int nextDna;
uniform int nearestCopy;
uniform bool exact;
layout(location=2) in float transition;
flat out vec3 center;
flat out vec3 tint;
flat out float radius;
flat out int atomKey;
flat out float coverage;
flat out int coarse;
flat out int category;
out vec3 ray;
void main(){
    int local=gl_InstanceID%atomCount;
    bool parent=local>=primaryCount;
    coverage=exact?0.:transition;
    coarse=parent?1:0;
    if ((parent && coverage<=0.) || (!parent && coverage>=1.)) {
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    if(parent)local-=primaryCount;
    int row=(parent?nextRow:firstRow)+local;
    vec4 sphere=texelFetch(catalog,ivec2(0,row),0);
    vec4 material=texelFetch(catalog,ivec2(1,row),0);
    vec3 rotated=sphere.xyz+2.*cross(rotation.xyz,cross(rotation.xyz,sphere.xyz)+rotation.w*sphere.xyz);
    center=mat3(view)*(placement.xyz+rotated);
    radius=sphere.w;
    tint=material.rgb;

    atomKey=int(placement.w)*1024+int(material.w);
    category=local>=(parent?nextDna:dnaCount)?2:(int(placement.w)==nearestCopy?1:0);
    float depth=-center.z;
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/focal;
    vec2 plane=corner*scale;
    if(depth>radius){
        vec2 projected=center.xy/depth;
        plane=projected+corner*radius*(1.+abs(projected))/(depth-radius);
    }
    if(depth < -radius)plane=vec2(5.);
    ray=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}



