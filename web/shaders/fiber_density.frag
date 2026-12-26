#version 300 es
precision highp float;
in vec2 local;
flat in vec2 strength;
out vec4 pixel;
void main(){
    float r2=dot(local,local);
    float kernel=max(0.,exp(-4.*r2)-.018316);
    pixel=vec4(strength*kernel,0.,0.);
}
