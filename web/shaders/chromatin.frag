#version 300 es
precision highp float;
precision highp int;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
in vec3 direction;
out vec4 pixel;
uniform int highlight;
#include "fluid.glsl"
#include "molecular_lighting.glsl"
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
    vec3 normal=(point-center)/radius;
    pixel=molecularLight(point,ray,normal,color,distanceToEye);
    // Depth bands expose the selected cofactors or rotor through the protein shell.
    if(highlight==1){
        pixel.rgb=mix(pixel.rgb,vec3(dot(pixel.rgb,vec3(.25,.55,.2))),.56)*.25;
        pixel.rgb+=color*pixel.a*(.10+.16*max(0.,dot(normal,normalize(vec3(-.3,.6,1.)))));
    }else if(highlight>=2){
        gl_FragDepth*=highlight==2?.24:.08;
        float relief=.36+.52*max(0.,dot(normal,normalize(vec3(-.3,.6,1.))))+.13*pow(1.-abs(dot(ray,normal)),2.);
        vec3 signal=color*relief+vec3(.13*pow(max(normal.z,0.),12.));
        pixel.rgb=mix(pixel.rgb,signal*pixel.a,highlight==3?.96:.71);
    }
}
