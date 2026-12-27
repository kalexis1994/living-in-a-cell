#version 300 es
precision highp float;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
in vec3 direction;
out vec4 pixel;
uniform bool silhouettePass;
#include "fluid.glsl"
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.)discard;
    float distanceToEye=along-sqrt(delta);
    if(distanceToEye<.005 || distanceToEye>=fluidLimit)discard;
    if(silhouettePass){
        float opacity=smoothstep(8.,75.,distanceToEye)*(1.-smoothstep(70.,fluidLimit,distanceToEye));
        // A grazing ray crosses less material than a ray through the center.
        float chordFraction=clamp(sqrt(delta)/radius,0.,1.);
        pixel=vec4(0.,0.,.68*opacity*chordFraction,0.);
        return;
    }
    vec3 point=distanceToEye*ray;
    gl_FragDepth=log2(1.-point.z)/17.;
    vec3 normal=(point-center)/radius;
    vec3 light=normalize(vec3(-.5,.75,.65));
    float specular=pow(max(0.,dot(normal,normalize(light-ray))),25.);
    float rim=pow(max(0.,1.+dot(ray,normal)),2.);
    vec3 lit=color*(.38+.75*max(0.,dot(normal,light)))+specular*.32+rim*color*.38;
    vec4 surface=immersedSurface(lit,point);
    pixel=vec4(surface.rgb*surface.a,surface.a);
}
