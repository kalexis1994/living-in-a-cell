#version 300 es
precision highp float;
precision highp int;
layout(location=0) in vec3 origin;
layout(location=1) in mat3 orientation;
uniform highp sampler2D soluteAtoms;
uniform mat4 view;
uniform float aspect;
uniform float focal;
flat out vec3 center;
flat out vec3 color;
flat out float radius;
out vec3 direction;
void main(){
    int index=gl_InstanceID%textureSize(soluteAtoms,0).y;
    vec4 atom=texelFetch(soluteAtoms,ivec2(0,index),0);
    center=(view*vec4(origin+orientation*atom.xyz,1.)).xyz;
    radius=atom.w;
    color=texelFetch(soluteAtoms,ivec2(1,index),0).rgb;
    float depth=-center.z;
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/focal;
    vec2 plane=corner*scale;
    if(depth>radius){
        vec2 projected=center.xy/depth;
        plane=projected+corner*radius*(1.+abs(projected))/(depth-radius);
    }
    if(depth < -radius)plane=vec2(5.);
    direction=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}
