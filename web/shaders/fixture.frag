#version 300 es
precision highp float;
precision highp int;
flat in vec3 center;
flat in vec3 tint;
flat in float radius;
flat in int category;
flat in int atomKey;
flat in float coverage;
flat in int coarse;
in vec3 ray;
uniform int selected;
uniform int pass;
uniform float horizon;
#include "fluid.glsl"
uniform int technique;
uniform float splitX;
out vec4 pixel;

float analyticDepth(vec3 direction){
    float along=dot(center,direction);
    vec3 radial=along*direction-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.) return -1.;
    return along-sqrt(delta);
}

// Trace a convex sphere SDF in local radius units. The tangent plane
// bounds the next safe step even at grazing incidence.
float marchDepth(vec3 direction){
    float along=dot(center,direction);
    vec3 offset=(along*direction-center)/radius;
    float travel=-1.;
    for(int stepIndex=0;stepIndex<16;stepIndex++){
        vec3 point=offset+travel*direction;
        float distanceToCenter=length(point);
        float gap=distanceToCenter-1.;
        if(gap<=0.000001) return along+travel*radius;
        float approach=-dot(point,direction)/distanceToCenter;
        if(approach<=0.) break;
        travel+=gap/approach;
        if(travel>0.) break;
    }
    return -1.;
}

void main(){
    // Complementary, frame-independent masks. No atom ever changes position.
    if(coverage>0. && coverage<1.){
        float threshold=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
        if((threshold<coverage)!=(coarse==1))discard;
    }
    vec3 direction=normalize(ray);
    bool march=technique==1 || (technique==2 && gl_FragCoord.x>=splitX);
    float depth;
    if(march && pass!=2) depth=marchDepth(direction);
    else depth=analyticDepth(direction);
    if(depth<0.38 || depth>=horizon) discard;
    vec3 hit=depth*direction;
    gl_FragDepth=-hit.z/60.;
    if(pass==1){
        pixel=vec4(category==0?1.:0.,category==1?1.:0.,category==2?1.:0.,1.);
        return;
    }
    if(pass==2){
        pixel=vec4(atomKey&255,(atomKey>>8)&255,(atomKey>>16)&255,(atomKey>>24)&255)/255.;
        return;
    }
    vec3 normal=(hit-center)/radius;
    vec3 light=normalize(vec3(-.4,.74,.65));
    float brilliance=pow(max(0.,dot(normal,normalize(light-direction))),28.);
    float rim=pow(max(0.,1.+dot(direction,normal)),2.);
    vec3 lit=tint*(.45+.64*max(0.,dot(normal,light)))+brilliance*.36+rim*vec3(.24,.32,.38);
    // Increase optical density gradually after the clear foreground.
    float transmission=detailTransmission(depth,horizon)*lightThroughFluid(depth);
    lit=scatterColor(lit,depth)*incidentLight(depth);
    if(selected==atomKey)lit=vec3(1.,.88,.22);
    pixel=vec4(mix(vec3(.04,.071,.113),lit,transmission),1.);
}



