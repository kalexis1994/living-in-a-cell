#version 300 es
layout(location=0) in vec4 sphere;
layout(location=1) in vec3 tint;
uniform mat4 view;
uniform float aspect;
out vec2 local;
out vec3 color;
out float distanceToEye;
out float radius;
void main(){
    vec3 center=(view*vec4(sphere.xyz,1.)).xyz;
    distanceToEye=-center.z;
    radius=sphere.w;
    local=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 plane=center.xy+local*radius;
    gl_Position=vec4(plane*vec2(1.85/aspect,1.85),0.,distanceToEye);
    color=tint;
}
