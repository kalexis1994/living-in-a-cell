#version 300 es
precision highp float;
precision highp sampler2D;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
flat in int atom;
in vec3 direction;
uniform mat4 view;
uniform highp usampler2D neighbors;
uniform sampler2D positions;
uniform int neighborCount;
uniform int selected;
uniform float contrast;
uniform bool inFluid;
uniform float focalPixels;
out vec4 pixel;
#include "fluid.glsl"
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.) discard;
    float distanceToEye=along-sqrt(delta);
    if(distanceToEye<0.005 || (inFluid && distanceToEye>=28.)) discard;
    vec3 point=distanceToEye*ray;
    gl_FragDepth=log2(1.-point.z)/17.;
    vec3 normal=(point-center)/radius;
    vec3 light=inFluid?normalize(cameraLampPosition-point):normalize(vec3(-0.5,0.8,0.65));
    vec3 modelPoint=transpose(mat3(view))*(point-view[3].xyz);
    vec3 modelNormal=transpose(mat3(view))*normal;
    float occlusion=0.;
    float diameterPixels=2.*radius*focalPixels/max(-center.z,0.005);
    float detail=smoothstep(9.,22.,diameterPixels);
    int samples=detail>0.?neighborCount:8;
    for(int index=0;index<samples;index++){
        int neighbor=int(texelFetch(neighbors,ivec2((atom%16)*neighborCount+index,atom/16),0).r);
        vec4 other=texelFetch(positions,ivec2(neighbor%128,neighbor/128),0);
        vec3 gap=other.xyz-modelPoint;
        float inverseDistance=inversesqrt(max(dot(gap,gap),0.0001));
        float extent=other.w*inverseDistance;
        float weight=index<8 ? mix(1.18,1.,detail) : detail;
        occlusion+=weight*extent*extent*max(0.,dot(modelNormal,gap)*inverseDistance+0.46*extent);
    }
    float visibility=0.12+0.88*exp(-contrast*occlusion);
    float diffuse=max(0.,dot(normal,light));
    float highlight=pow(max(0.,dot(normal,normalize(light-ray))),32.);
    float edge=pow(max(0.,1.+dot(normal,ray)),2.);
    vec3 illumination=color*(0.46+0.66*diffuse)+vec3(0.32)*highlight;
    illumination+=vec3(0.32,0.46,0.64)*edge;
    if(atom==selected) illumination=mix(illumination,vec3(1.,0.84,0.32),0.46+0.54*edge);
    if(inFluid)illumination=scatterColor(illumination,distanceToEye)*incidentLight(distanceToEye)*beamStrength(-ray.z);
    float transmission=inFluid?detailTransmission(distanceToEye,28.):1.;
    pixel=vec4(illumination*visibility*transmission,transmission);
}



