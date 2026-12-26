#version 300 es
uniform mat4 view;
uniform float aspect;
out vec3 direction;
out vec3 center;
out vec3 worldFront;
void main(){
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    direction=vec3(corner*vec2(aspect,1.),-1.85);
    center=view[3].xyz;
    worldFront=view[2].xyz;
    gl_Position=vec4(corner,0.,1.);
}
