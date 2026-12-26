#version 300 es
precision highp float;
layout(location=0) in vec4 samplePoint;
uniform mat4 view;
uniform float aspect;
uniform float horizon;
uniform float atomHorizon;
out vec2 local;
flat out vec2 strength;
void main(){
    vec3 center=(view*vec4(samplePoint.xyz,1.)).xyz;
    float distanceToEye=length(center);
    float depth=-center.z;
    float fadeIn=smoothstep(atomHorizon*.46,atomHorizon*.93,distanceToEye);
    float fadeOut=1.-smoothstep(horizon*.48,horizon,distanceToEye);
    if(depth<=0. || fadeIn*fadeOut<=0.){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    bool linker=samplePoint.w<0.;
    float spread=mix(linker?1.8:2.4,4.8,smoothstep(22.,horizon,distanceToEye));
    float weight=abs(samplePoint.w)*fadeIn*fadeOut*(linker?.60:.23);
    float scattered=1.-smoothstep(21.,85.,distanceToEye);
    strength=weight*vec2(1.,scattered);
    local=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 projected=center.xy/depth;
    vec2 extents=sqrt(1.+projected*projected)*spread/depth;
    gl_Position=vec4((projected+local*extents)*1.35/vec2(aspect,1.),0.,1.);
}

