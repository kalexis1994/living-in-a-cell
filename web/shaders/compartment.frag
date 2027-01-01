#version 300 es
precision highp float;
in vec3 point;
in vec3 materialPosition;
in vec3 surfaceNormal;
#include "fluid.glsl"
#include "membrane_openings.glsl"
uniform float radius;
uniform float cellRadius;
out vec4 pixel;
void main(){
    float d=length(point);
    float reach=fluidLimit+3.8*cellRadius;
    float facing=dot(normalize(point),surfaceNormal);
    float outer=1.-smoothstep(-.08,.12,facing);
    float opacity=(1.-smoothstep(.15*reach,reach,d))*outer;
    opacity=max(opacity,1.-smoothstep(0.,fluidLimit,d));
    // Fade to the broad cell silhouette beyond the camera beam.
    float weight=smoothstep(16.,34.,d)*mix(.38,1.,shadowWeight(d));
    float coverage=radius==cellRadius?1.:membraneCoverage(materialPosition);
    float layerOpacity=radius==cellRadius?.56:.34;
    if(radius<0.)layerOpacity*=1.-smoothstep(0.65*visibilityRange(),visibilityRange(),d);
    pixel=coverage*vec4(0.,0.,0.,layerOpacity*opacity*weight);
}
