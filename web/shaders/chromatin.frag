#version 300 es
precision highp float;
precision highp int;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
in vec3 direction;
out vec4 pixel;
uniform float horizon;
uniform vec3 lamp;

uniform bool picking;

flat in int atom;
flat in int core;
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.)discard;
    float distanceToEye=along-sqrt(delta);
    if(distanceToEye<.005 || distanceToEye>=horizon)discard;
    vec3 point=distanceToEye*ray;
    gl_FragDepth=log2(1.-point.z)/17.;
    if(picking){
        int key=(core+1)*32768+atom+1;
        pixel=vec4(key&255,(key>>8)&255,(key>>16)&255,(key>>24)&255)/255.;
        return;
    }
    vec3 normal=(point-center)/radius;
    float rim=pow(max(0.,1.+dot(ray,normal)),2.);
    vec3 lit;
    if(lamp.z>0.){
        // A small offset above the lens gives the illuminated spheres relief.
        vec3 toLight=vec3(-.38,.62,.08)-point;
        float rangeSquared=dot(toLight,toLight);
        vec3 light=normalize(toLight);
        float beam=smoothstep(lamp.y,lamp.x,-ray.z);
        float attenuation=1./(1.+rangeSquared/225.);
        float power=lamp.z*beam*attenuation;
        float diffuse=max(0.,dot(light,normal));
        float shine=pow(max(0.,dot(normal,normalize(light-ray))),42.);
        vec3 ambient=color*vec3(.044,.064,.086)*(1.+.55*normal.y);
        vec3 reflected=color*(.19+1.43*diffuse)+.49*shine+.09*rim*color;
        lit=ambient+reflected*power*vec3(.96,1.,1.04);
        // Roll off bright highlights as the camera approaches a surface.
        vec3 peak=max(lit-.78,0.);
        lit=min(lit,vec3(.78))+peak/(1.+peak/.22);
    }else{
        vec3 light=normalize(vec3(-.5,.75,.65));
        float specular=pow(max(0.,dot(normal,normalize(light-ray))),25.);
        lit=color*(.38+.75*max(0.,dot(normal,light)))+specular*.32+rim*color*.38;
    }
    float transmission=1.-smoothstep(7.,horizon,distanceToEye);
    pixel=vec4(lit*transmission,transmission);
}


