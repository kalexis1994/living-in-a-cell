#version 300 es
precision highp float;
#ifndef LIPID_INSTANCES
layout(location=0) in vec4 first;
layout(location=1) in vec4 second;
layout(location=2) in vec2 identities;
layout(location=3) in float coreId;
layout(location=4) in float bondClass;
layout(location=5) in vec4 motionSites;
#else
const float coreId=0.;
uniform vec3 edges[50];
uniform int edgeCount;
#endif
// Single, double, triple, aromatic. These weights are artistic controls.
const float smoothingWeights[4]=float[4](0.65,0.85,1.0,0.80);
uniform vec3 speciesColors[5];
uniform vec3 chainColors[12];
uniform vec3 motionColors[3];
uniform int colorMode;
uniform bool lipidPass;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float bondBlend;
uniform float horizon;
uniform vec3 elementColors[17];
flat out vec3 center;
flat out float radius;
flat out vec3 halfAxis;
flat out vec3 profile;
flat out vec3 firstColor;
flat out vec3 secondColor;
out vec3 direction;
#include "molecular_projection.glsl"
#include "thermal_motion.glsl"
#include "membrane_color.glsl"

#include "chromatin_color.glsl"
vec3 endpointColor(float code,float d){
    float element=mod(code,32.);
    if(lipidPass)return membraneColor(vec3(element,mod(floor(code/32.),2.),floor(code/64.)),d);
    ivec3 identity=ivec3(element,mod(floor(code/32.),8.),floor(code/256.));
    return molecularColor(identity,d,int(coreId),0.);
}
#ifdef LIPID_INSTANCES
#include "lipid_instances.glsl"
#endif
void main(){
#ifdef LIPID_INSTANCES
    vec3 edge=edges[gl_InstanceID%edgeCount];
    int lipid=gl_InstanceID/edgeCount;
    vec4 first=lipidSphere(lipid,int(edge.x));
    vec4 second=lipidSphere(lipid,int(edge.y));
    vec2 identities=vec2(dot(templateSites[int(edge.x)*2+1].xy,vec2(1.,32.)),
                         dot(templateSites[int(edge.y)*2+1].xy,vec2(1.,32.)));
    float bondClass=edge.z;
    vec3 a=first.xyz;
    vec3 b=second.xyz;
#else
    vec3 a=first.xyz;
    vec3 b=second.xyz;
    if(gpuMotion){
        // Bond patches end at 14 nm, inside the full atomic response.
        float weight=lipidPass && identities.x<128.?1.:-1.;
        a+=thermalOffset(a,int(motionSites.x),motionSites.z,weight);
        b+=thermalOffset(b,int(motionSites.y),motionSites.w,weight);
    }
#endif
    halfAxis=mat3(view)*((b-a)*.5);
    float halfLength=length(halfAxis);
    projectAtom(vec4((a+b)*.5,max(first.w,second.w)+halfLength));
    float d=length(center);
    float smoothing=bondBlend*smoothingWeights[int(bondClass)-1];
    float k=smoothing*min(.009,1.32*halfLength*halfLength)*(1.-smoothstep(8.,14.,d));
    profile=vec3(.5*(first.w*first.w+second.w*second.w),
                 .25*(second.w*second.w-first.w*first.w),k);
    firstColor=endpointColor(identities.x,length(center-halfAxis));
    secondColor=endpointColor(identities.y,length(center+halfAxis));
}
