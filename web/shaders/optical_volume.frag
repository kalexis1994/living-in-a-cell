#version 300 es
precision highp float;
in vec2 uv;
out vec4 pixel;
uniform highp sampler3D populations;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform vec3 eye;
uniform mat3 worldToLocal;
uniform mat4x3 palette;
uniform float voxelSize;
uniform float cascadeScale;
uniform float lampPower;
uniform float nearDistance;
uniform float maxDistance;
uniform float densityScale;
uniform vec4 channels;
#include "fluid.glsl"

void main(){
    vec3 size=vec3(textureSize(populations,0))*voxelSize;
    vec3 direction=normalize(vec3((uv*2.-1.)*vec2(aspect,1.),-focal));
    mat3 cameraToLocal=worldToLocal*transpose(mat3(view));
    vec3 ray=cameraToLocal*direction;
    vec3 lo=(-size*.5-eye)/ray, hi=(size*.5-eye)/ray;
    vec3 entry=min(lo,hi), farFace=max(lo,hi);
    float start=max(nearDistance,max(entry.x,max(entry.y,entry.z)));
    float end=min(min(visibilityRange(),maxDistance),min(farFace.x,min(farFace.y,farFace.z)));
    if(end<=start)discard;

    // Integrate absorption and smooth self-shadowing along the ray. Each
    // sample carries its own pigment, depth and light, including thin wisps.
    float cursor=start;
    vec3 lit=vec3(0.);
    float coverage=0., transmittance=1.;
    float beam=lampPower*beamStrength(-direction.z);
    for(int i=0;i<330;i++){
        if(cursor>=end || transmittance<.012)break;
        // Interpolate adjacent density cascades before computing opacity.
        float distanceInVoxels=cursor*cascadeScale/voxelSize;
        float level=smoothstep(36.,146.,distanceInVoxels)
                   +smoothstep(146.,410.,distanceInVoxels);
        float footprint=voxelSize*exp2(level);
        float stepNm=min(.68*footprint,end-cursor);
        float d=cursor+.5*stepNm;
        cursor+=stepNm;
        vec3 address=.5+(eye+ray*d)/size;
        vec4 weights=textureLod(populations,address,level)*channels;
        float mass=dot(weights,vec4(1.));
        if(mass<.001)continue;
        float blend=smoothstep(nearDistance,nearDistance*2.,d);
        float opacity=1.-exp(-mass*densityScale*stepNm*blend);
        float weight=transmittance*opacity;
        transmittance*=1.-opacity;
        float exposure=lightThroughFluid(d)*(1.-smoothstep(.80*maxDistance,maxDistance,d));
        // The lamp and eye share a ray. The mean of the entrance and exit
        // transmissions integrates the return path within this interval.
        float returnPath=transmittance+.5*weight;
        float diffuse=.18+1.34*returnPath;
        vec3 color=volumeRadiance(palette*weights/mass,d);
        lit+=color*(beam*diffuse*weight*exposure);
        coverage+=weight*exposure;
    }
    pixel=vec4(lit,coverage);
}
