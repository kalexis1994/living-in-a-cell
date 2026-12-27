#version 300 es
precision highp float;
layout(location=0) in vec4 sphere;
layout(location=1) in vec3 identity;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float horizon;
uniform vec3 elementColors[17];
flat out vec3 center;
flat out float radius;
flat out vec3 color;
out vec3 direction;
#include "molecular_projection.glsl"
#include "thermal_motion.glsl"

#include "membrane_color.glsl"
#ifdef LIPID_INSTANCES
#include "lipid_instances.glsl"
void main(){
    int site=gl_InstanceID%50;
    projectAtom(lipidSphere(gl_InstanceID/50,site));
    color=membraneColor(vec3(templateSites[site*2+1].xy,0.),length(center));
}
#else
void main(){
    vec4 moved=sphere;
    vec3 chemistry=identity;
    if(gpuMotion){
        float code=mod(identity.x,256.);
        chemistry=vec3(mod(code,32.),mod(floor(code/32.),2.),floor(code/64.));
        moved.xyz+=thermalOffset(sphere.xyz,int(identity.x)/256,identity.y,identity.z);
    }
    projectAtom(moved);
    color=membraneColor(chemistry,length(center));
}
#endif
