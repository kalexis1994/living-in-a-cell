#version 300 es
precision highp float;
in vec3 point;
in vec3 surfaceNormal;
in vec3 local;
#include "fluid.glsl"
uniform vec3 tint;
uniform float radius;
uniform float cellRadius;
uniform bool silhouettePass;
out vec4 pixel;
float hash(vec3 p){
    p=fract(p*.1031);
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
float noise(vec3 p){
    vec3 cell=floor(p), f=fract(p);
    f=f*f*(3.-2.*f);
    vec3 x=vec3(1,0,0), y=x.zxy, z=x.yzx;
    return mix(mix(mix(hash(cell),hash(cell+x),f.x),mix(hash(cell+y),hash(cell+x+y),f.x),f.y),
        mix(mix(hash(cell+z),hash(cell+x+z),f.x),mix(hash(cell+y+z),hash(cell+x+y+z),f.x),f.y),f.z);
}
void main(){
    vec3 direction=normalize(point);
    vec3 normal=normalize(surfaceNormal);
    normal=faceforward(normal,direction,normal);
    float distanceToEye=length(point);
    if(silhouettePass){
        // Both envelopes contribute to the distant silhouette of the cell.
        float reach=fluidLimit+3.8*cellRadius;
        float facing=dot(direction,surfaceNormal);
        float outer=1.-smoothstep(-.08,.12,facing);
        float opacity=(1.-smoothstep(.15*reach,reach,distanceToEye))*outer;
        opacity=max(opacity,1.-smoothstep(0.,fluidLimit,distanceToEye));
        float envelopeWeight=radius==cellRadius?smoothstep(16.,34.,distanceToEye):smoothstep(8.,145.,distanceToEye);
        pixel=vec4(0.,0.,0.,.56*opacity*envelopeWeight);
        return;
    }
    if(distanceToEye>=fluidLimit)discard;
    vec3 surface=local*radius;
    vec3 rotated=mat3(.8,.6,0.,-.48,.64,.6,.36,-.48,.8)*surface;
    float grain=noise(rotated/11.)*.33+noise(surface/3.7)*.35+noise(rotated/1.55)*.32;
    float relief=smoothstep(.25,.78,grain);
    float rim=pow(1.-abs(dot(normal,direction)),2.1);
    float shine=pow(max(0.,dot(normal,normalize(vec3(-.46,.62,.82)))),16.);
    float alpha=clamp(.29+.4*relief+.62*rim+.26*shine,0.,1.);
    pixel=immersedSurface(tint*(.33+relief*.93+rim*.48)+shine*.31,point);
    pixel.a*=alpha*smoothstep(0.,min(10.,radius*.002),distanceToEye);
    gl_FragDepth=log2(1.-point.z)/17.;
}


