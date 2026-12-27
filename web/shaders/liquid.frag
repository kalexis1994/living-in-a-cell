#version 300 es
precision highp float;
in vec2 uv;
uniform highp sampler3D density;
uniform highp sampler2D silhouette;
uniform mat4 view;
uniform float aspect;
uniform float time;
uniform float focal;
uniform float voxelSize;
uniform vec3 volumeOrigin;
uniform bool isolated;
uniform vec3 lamp;
out vec4 pixel;
#include "fluid.glsl"
float blurredTransmission(vec2 center){
    vec2 texel=1./vec2(textureSize(silhouette,0));
    float sum=0.;
    for(int i=0;i<16;i++){
        float angle=float(i)*2.4;
        vec2 offset=vec2(cos(angle),sin(angle))*sqrt(float(i));
        vec2 layers=texture(silhouette,center+offset*texel).ba;
        sum+=(1.-.62*layers.x)*(1.-layers.y);
    }
    return sum/16.;
}
void main(){
    vec2 plane=(2.*uv-1.)*vec2(aspect,1.);
    vec2 drift=sin(plane.yx*7.3+time*.43+sin(plane*4.5-time*.23))
              +.48*sin(plane*13.2+plane.yx*5.-time*.56);
    mat3 inverseView=transpose(mat3(view));
    vec3 eye=-inverseView*view[3].xyz;
    vec3 ray=inverseView*normalize(vec3(plane+.019*drift,-focal));
    float shadow=0.;
    if(!isolated){
        // Grow the sample footprints with distance. Only the diffuse mass survives.
        float d=24.;
        for(int i=0;i<52;i++){
            float stride=9.+d*.088;
            vec3 volume=(eye+ray*d)/(vec3(textureSize(density,0))*voxelSize)+volumeOrigin;
            float lod=clamp(log2(1.+d*.0024),0.,3.5);
            float mass=0.;
            if(all(greaterThanEqual(volume,vec3(0.))) && all(lessThanEqual(volume,vec3(1.)))){
                mass=textureLod(density,volume,lod).r;
            }
            shadow+=mass*stride*shadowWeight(d);
            d+=stride;
            if(d>fluidLimit || shadow>200.)break;
        }
    }
    float glow=.48+(lamp.z>0.?0.:.20*ray.y)+.043*drift.y+.034*drift.x-.085*dot(plane,plane);
    vec3 water=mix(vec3(.025,.066,.113),vec3(.125,.31,.37),clamp(glow,0.,1.));
    water*=1.-.68*(1.-exp(-shadow*.024));
    vec2 thickness=texture(silhouette,uv+drift*vec2(.003/aspect,.003)).rg;
    float extinction=1.-exp(-3.1*thickness.r);
    float transmission=blurredTransmission(uv+drift*vec2(.004/aspect,.004));
    vec3 scatter=vec3(.135,.196,.231)*(1.-exp(-1.4*thickness.g));
    vec3 deepWater=water*(1.-.60*extinction);
    vec3 medium=deepWater+scatter;
    if(lamp.z>0.){
        float beam=lamp.z*beamStrength(focal/length(vec3(plane,focal)));
        // Unresolved local haze uses a representative path through the beam.
        float haze=scatteredLight(lampHalfRangeNm);
        medium=deepWater*(.035+.57*beam*haze)+scatter*(.012+.63*beam);
    }
    pixel=vec4(medium*transmission,1.);
}




