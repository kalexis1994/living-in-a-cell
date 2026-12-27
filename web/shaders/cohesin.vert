#version 300 es
precision highp float;
layout(location=0) in vec4 sphere;
layout(location=1) in vec3 tint;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float horizon;
flat out vec3 center;
flat out float radius;
flat out vec3 color;
out vec3 direction;
#include "molecular_projection.glsl"
void main(){
    projectAtom(sphere);
    color=tint;
}
