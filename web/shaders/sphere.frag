#version 300 es
precision highp float;
in vec2 local;
in vec3 color;
in float distanceToEye;
in float radius;
out vec4 pixel;
void main(){
    float squared=dot(local,local);
    if(squared>1.) discard;
    vec3 normal=vec3(local,sqrt(1.-squared));
    float depth=distanceToEye-radius*normal.z;
    if(depth<0.05) discard;
    gl_FragDepth=1.-0.05/depth;
    vec3 light=normalize(vec3(-0.5,0.8,0.55));
    float diffuse=max(0.,dot(normal,light));
    float specular=pow(max(0.,dot(normal,normalize(light+vec3(0,0,1)))),24.);
    float edge=pow(1.-normal.z,2.);
    vec3 lit=color*(0.43+0.75*diffuse)+0.45*specular+edge*color*0.72;
    float fog=exp(-0.038*max(depth-9.,0.));
    pixel=vec4(mix(vec3(0.045,0.068,0.139),lit,fog),1.);
}

