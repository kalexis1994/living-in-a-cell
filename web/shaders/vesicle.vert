#version 300 es
layout(location=0) in vec3 radial;
layout(location=1) in vec4 sphere;
layout(location=2) in vec4 firstAxis;
layout(location=3) in vec4 secondAxis;
layout(location=4) in vec4 firstWave;
layout(location=5) in vec4 secondWave;
layout(location=6) in vec4 thirdWave;
layout(location=7) in vec4 amplitudes;
uniform mat4 view;
uniform float focal;
uniform float aspect;
out vec3 materialPosition;
out vec3 point;
out vec3 surfaceNormal;
flat out float elevation;
void main(){
    // Evaluate the Rust midplane parameters on a reusable unit sphere.
    float a=dot(radial,firstAxis.xyz);
    float b=dot(radial,secondAxis.xyz);
    float shape=firstAxis.w+secondAxis.w*radial.z;
    float extent=sphere.w*(1.+shape*(a*a-b*b));
    vec3 gradient=2.*shape*(a*firstAxis.xyz-b*secondAxis.xyz);
    gradient.z+=secondAxis.w*(a*a-b*b);
    gradient*=sphere.w;
    vec4 waves[3]=vec4[3](firstWave,secondWave,thirdWave);
    for(int i=0;i<3;i++){
        float angle=dot(radial,waves[i].xyz)+waves[i].w;
        extent+=amplitudes[i]*sin(angle);
        gradient+=amplitudes[i]*cos(angle)*waves[i].xyz;
    }
    materialPosition=sphere.xyz+radial*sphere.w;
    point=(view*vec4(sphere.xyz+extent*radial,1.)).xyz;
    surfaceNormal=mat3(view)*normalize(radial*(extent+dot(radial,gradient))-gradient);
    elevation=amplitudes.w;
    gl_Position=vec4(point.xy*vec2(focal/aspect,focal),0.,-point.z);
}
