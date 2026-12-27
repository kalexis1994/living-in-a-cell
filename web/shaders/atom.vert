#version 300 es
layout(location=0) in vec4 sphere;
layout(location=1) in vec3 tint;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform int firstAtom;
flat out vec3 center;
flat out vec3 color;
flat out float radius;
flat out int atom;
out vec3 direction;
#include "fluid.glsl"
void main(){
    center=(view*vec4(sphere.xyz,1.)).xyz;
    if(length(center)>fluidLimit+sphere.w){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    color=tint;
    radius=sphere.w;
    atom=firstAtom+gl_InstanceID;
    float depth=-center.z;
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/focal;
    vec2 plane=corner*scale;
    if(depth>radius){
        vec2 projected=center.xy/depth;
        plane=projected+corner*radius*(1.+abs(projected))/(depth-radius);
    }
    if(depth < -radius) plane=vec2(5.);
    direction=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}

