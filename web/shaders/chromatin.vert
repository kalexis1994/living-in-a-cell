#version 300 es
precision highp float;
layout(location=0) in vec4 placement;
layout(location=1) in vec4 rotation;
layout(location=2) in vec2 atomRange;
uniform mat4 view;
uniform highp sampler2D catalog;
uniform int blockSize;
uniform int focus;
uniform int displayMode;
uniform float aspect;
uniform float horizon;
flat out vec3 center;
flat out float radius;
flat out vec3 color;
flat out int atom;
flat out int core;
out vec3 direction;
void main(){
    core=int(placement.w);
    int local=gl_InstanceID%blockSize;
    atom=int(atomRange.x)+local;
    bool histone=atom>=6021 && atom<13607;
    if(local>=int(atomRange.y) || (displayMode==1 && histone)){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    bool exposed=core>=focus-65 && core<=focus+66;
    ivec2 address=ivec2(2*(atom%128),atom/128);
    vec4 sphere=texelFetch(catalog,address,0);
    color=texelFetch(catalog,address+ivec2(1,0),0).rgb;
    vec3 position=placement.xyz+sphere.xyz+2.*cross(rotation.xyz,cross(rotation.xyz,sphere.xyz)+rotation.w*sphere.xyz);
    radius=sphere.w;
    if(exposed && displayMode==2)color=mix(color,vec3(.25,1.,.71),.58);
    center=(view*vec4(position,1.)).xyz;
    float depth=-center.z;
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/1.35;
    // Reject off-screen spheres before near-plane quads can cover the screen.
    if(depth < -radius || length(center)>horizon+radius ||
       any(greaterThan(abs(center.xy),depth*scale+radius*sqrt(1.+scale*scale)))){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    vec2 plane=corner*scale;
    if(depth>radius){
        float denominator=depth*depth-radius*radius;
        plane=(center.xy*depth+corner*radius*sqrt(center.xy*center.xy+denominator))/denominator;
        plane=clamp(plane,-scale,scale);
    }
    direction=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}




