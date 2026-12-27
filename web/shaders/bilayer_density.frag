#version 300 es
precision highp float;
in vec3 point;
in vec3 materialPosition;
in vec3 surfaceNormal;
uniform mat4 view;
uniform highp sampler3D bilayer;
uniform float pitch;
out vec4 pixel;
#include "fluid.glsl"
#include "membrane_openings.glsl"

// Project through a locally tangent slab. Weight three fixed material
// projections to avoid a seam when the surface turns away from an axis.
vec4 occupancy(vec3 p,float z,vec3 weights,float level){
    vec4 mass=vec4(0.);
    if(weights.x>.005)mass+=weights.x*textureLod(bilayer,vec3(p.yz,z),level);
    if(weights.y>.005)mass+=weights.y*textureLod(bilayer,vec3(p.zx,z),level);
    if(weights.z>.005)mass+=weights.z*textureLod(bilayer,vec3(p.xy,z),level);
    return mass;
}
void main(){
    float d=length(point);
    if(d<=13. || d>=visibilityRange())discard;
    float coverage=membraneCoverage(materialPosition);
    if(coverage<=0.)discard;
    vec3 ray=point/d;
    vec3 normal=normalize(surfaceNormal);
    float facing=dot(ray,normal);
    vec3 axis=transpose(mat3(view))*normal;
    vec3 weights=pow(abs(axis),vec3(6.));
    weights/=dot(weights,vec3(1.));
    vec3 slide=transpose(mat3(view))*(ray-normal*facing)/max(abs(facing),.19);
    vec3 size=vec3(textureSize(bilayer,0))*pitch;
    // Low frequency changes in material coordinates break up repeated tiles.
    vec3 anchor=materialPosition+2.4*sin(materialPosition.yzx*.061+materialPosition.zxy*.043);
    // Keep oblique rays from undersampling whole rows of head groups.
    float level=smoothstep(39.,129.,d)+smoothstep(129.,280.,d);
    level=max(level,.8*(1.-smoothstep(.08,.4,abs(facing))));
    float travel=0.;
    vec3 light=vec3(0.);
    float transmission=1.;
    for(int i=0;i<16;i++){
        float dz=min(pitch*exp2(level),size.z-travel);
        if(dz<=0. || transmission<.02)break;
        float offset=travel+.5*dz-.5*size.z;
        float z=.5+offset*sign(facing)/size.z;
        vec4 mass=occupancy((anchor+offset*slide)/size.x,z,weights,level);
        float density=dot(mass,vec4(1.));
        vec3 pigment=mass.r*vec3(.43,.87,.82)+mass.g*vec3(.30,.55,.65)
                    +mass.b*vec3(1.,.70,.22)+mass.a*vec3(.78,.44,.85);
        float opacity=1.-exp(-density*dz*1.65/max(.54,abs(facing)));
        float depthLight=.72+.65*transmission;
        light+=transmission*opacity*depthLight*pigment/max(.001,density);
        transmission*=1.-opacity;
        travel+=dz;
    }
    float exposure=coverage*smoothstep(13.,29.,d)*lightThroughFluid(d);
    exposure*=1.-.47*smoothstep(90.,230.,d);
    float beam=beamStrength(-ray.z);
    float diffuse=.71+.34*abs(dot(normal,normalize(vec3(-.38,.62,1.))));
    pixel=vec4(scatterColor(light,d)*beam*diffuse,1.-transmission)*exposure;
}
