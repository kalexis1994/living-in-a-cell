#version 300 es
precision highp float;
precision highp int;
in vec3 ray;
flat in vec3 center;
flat in mat3 localToView;
flat in int copyId;
uniform highp sampler3D field;
uniform highp usampler3D serials;
uniform float bound;
uniform float horizon;
#include "fluid.glsl"
uniform int nearestCopy;
uniform int firstWaterSerial;
uniform int selected;
uniform int pass;
uniform bool matchCpk;
out vec4 pixel;

vec3 coordinates(vec3 position){
    return .5+position/(2.*bound);
}
float distanceAt(vec3 position){
    return textureLod(field,coordinates(position),0.).a*.8-.4;
}
vec3 gradient(vec3 point){
    float h=bound/float(textureSize(field,0).x);
    vec3 axis=vec3(h,0.,0.);
    return normalize(vec3(
        distanceAt(point+axis.xyz)-distanceAt(point-axis.xyz),
        distanceAt(point+axis.yxz)-distanceAt(point-axis.yxz),
        distanceAt(point+axis.yzx)-distanceAt(point-axis.yzx)));
}
void main(){
    vec3 direction=normalize(ray);
    float along=dot(center,direction);
    vec3 perpendicular=along*direction-center;
    float chordSquared=bound*bound-dot(perpendicular,perpendicular);
    if(chordSquared<=0.)discard;
    float reach=sqrt(chordSquared);
    float start=max(.38,along-reach);
    float end=min(horizon,along+reach);
    if(start>=end)discard;
    mat3 inverseRotation=transpose(localToView);
    vec3 origin=inverseRotation*(start*direction-center);
    vec3 localRay=inverseRotation*direction;
    float travel=0.;
    vec3 point=origin;
    bool found=false;
    for(int stepIndex=0;stepIndex<96;stepIndex++){
        float gap=distanceAt(point);
        if(abs(gap)<.003){
            found=true;
            break;
        }
        // Also advance out of solid matter when the camera starts inside.
        travel+=abs(gap)*.85;
        if(travel>=end-start)break;
        point=origin+travel*localRay;
    }
    if(!found)discard;
    float depth=start+travel;
    gl_FragDepth=-direction.z*depth/60.;
    vec3 uv=coordinates(point);
    int serial=int(textureLod(serials,uv,0.).r);
    int atomKey=copyId*1024+serial;
    if(pass==2){
        pixel=vec4(atomKey&255,(atomKey>>8)&255,(atomKey>>16)&255,(atomKey>>24)&255)/255.;
        return;
    }
    if(pass==1){
        bool water=serial>=firstWaterSerial;
        pixel=vec4(!water && copyId!=nearestCopy?1.:0.,!water && copyId==nearestCopy?1.:0.,water?1.:0.,1.);
        return;
    }
    vec3 localNormal=gradient(point);
    vec3 normal=faceforward(localToView*localNormal,direction,localToView*localNormal);
    vec3 tint=textureLod(field,uv,0.).rgb;
    float occlusion=clamp(distanceAt(point+.18*localNormal)/.18,0.,1.);
    vec3 light=normalize(vec3(-.4,.74,.65));
    float brilliance=pow(max(0.,dot(normal,normalize(light-direction))),28.);
    float rim=pow(max(0.,1.+dot(direction,normal)),2.);
    vec3 lit=tint*(.45+.64*max(0.,dot(normal,light)))+brilliance*.36+rim*vec3(.24,.32,.38);
    if(!matchCpk)lit*=mix(.62,1.,occlusion);
    lit=scatterColor(lit,depth)*incidentLight(depth);
    if(selected==atomKey)lit=vec3(1.,.88,.22);
    float transmission=detailTransmission(depth,horizon)*lightThroughFluid(depth);
    pixel=vec4(mix(vec3(.04,.071,.113),lit,transmission),1.);
}

