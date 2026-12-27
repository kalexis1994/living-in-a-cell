#version 300 es
layout(location=0) in vec3 position;
layout(location=1) in vec3 localNormal;
uniform mat4 view;
uniform float aspect;
uniform float focal;
out vec3 point;
out vec3 materialPosition;
out vec3 surfaceNormal;

void main(){
    materialPosition=position;
    point=(view*vec4(position,1.)).xyz;
    surfaceNormal=mat3(view)*localNormal;

    gl_Position=vec4(point.xy*vec2(focal/aspect,focal),0.,-point.z);
}
