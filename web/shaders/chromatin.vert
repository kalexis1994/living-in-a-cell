#version 300 es
precision highp float;
layout(location=0) in vec4 placement;
layout(location=1) in vec4 rotation;
layout(location=2) in vec4 atomRange;
uniform mat4 view;
uniform highp sampler2D atomicOffsets;
uniform highp sampler2D catalog;
uniform int blockSize;
uniform int focus;
uniform int displayMode;
uniform float aspect;
uniform float focal;
uniform float horizon;
flat out vec3 center;
flat out float radius;
flat out vec3 color;

int core;
out vec3 direction;
uniform vec3 elementColors[17];
uniform vec3 speciesColors[5];
uniform vec3 chainColors[12];
uniform vec3 motionColors[3];
uniform int colorMode;


#include "molecular_projection.glsl"
#include "thermal_motion.glsl"
#include "chromatin_color.glsl"
void main(){
    core=int(placement.w);
    int local=gl_InstanceID%blockSize;
    int atom=int(atomRange.x)+local;
    if(local>=int(atomRange.y)){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    bool exposed=core>=focus-65 && core<=focus+66;
    ivec2 address=ivec2(2*(atom%128),atom/128);
    vec4 sphere=texelFetch(catalog,address,0);
    ivec3 identity=ivec3(texelFetch(catalog,address+ivec2(1,0),0).rgb);
    if(displayMode==1 && identity.y!=0){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    vec3 position=placement.xyz+sphere.xyz+2.*cross(rotation.xyz,cross(rotation.xyz,sphere.xyz)+rotation.w*sphere.xyz);
    if(gpuMotion)position+=thermalOffset(position,atom,atomRange.z,-1.);
    else if(atomRange.z>=0.)position+=texelFetch(atomicOffsets,ivec2(local,int(atomRange.z)),0).xyz;
    projectAtom(vec4(position,sphere.w));
    color=molecularColor(identity,length(center),core,atomRange.w);
    if(exposed && displayMode==2)color=mix(color,vec3(.25,1.,.71),.58);
}
