#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D previousOrder;
uniform bool finalOrder;
out vec4 pixel;

void main(){
    vec2 stepUV=vec2(finalOrder?3.6:1.45)/vec2(textureSize(previousOrder,0));
    vec3 incoming=vec3(0.);
    // Two bounded angular diffusion steps for indirect light only.
    for(int i=0;i<4;i++){
        float angle=float(i)*1.57079633+(finalOrder?0.:.78539816);
        vec2 delta=stepUV*vec2(cos(angle),sin(angle));
        incoming+=texture(previousOrder,uv+delta).rgb;
    }
    vec3 scattered=incoming*(1./4.)*vec3(.41,.49,.52);
    if(finalOrder)scattered+=texture(previousOrder,uv).rgb;
    pixel=vec4(scattered,1.);
}
