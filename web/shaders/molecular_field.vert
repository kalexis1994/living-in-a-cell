#version 300 es
precision highp float;
layout(location=0) in vec4 placement;
layout(location=1) in vec4 rotation;
uniform mat4 view;
uniform float aspect;
uniform float focal;
uniform float bound;
out vec3 ray;
flat out vec3 center;
flat out mat3 localToView;
flat out int copyId;

vec3 rotateAxis(vec3 axis){
    return axis+2.*cross(rotation.xyz,cross(rotation.xyz,axis)+rotation.w*axis);
}

void main(){
    copyId=int(placement.w);
    center=mat3(view)*placement.xyz;
    localToView=mat3(view)*mat3(rotateAxis(vec3(1,0,0)),rotateAxis(vec3(0,1,0)),rotateAxis(vec3(0,0,1)));
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/focal;
    vec2 plane=corner*scale;
    float depth=-center.z;
    if(depth>bound){
        // Tight tangent bounds of the projected enclosing sphere.
        float denominator=depth*depth-bound*bound;
        plane=(center.xy*depth+corner*bound*sqrt(center.xy*center.xy+denominator))/denominator;
    }
    ray=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}
