#version 300 es
precision highp float;
in vec2 local;
flat in vec2 strength;
flat in int edgeScatter;
out vec4 pixel;
void main(){
    float r2=dot(local,local);
    float kernel=max(0.,exp(-4.*r2)-.018316);
    // Backscatter peaks around the dense center of each projected lipid site.
    float scatter=edgeScatter==1?kernel*(1.-kernel)*3.:kernel;
    pixel=vec4(strength*vec2(kernel,scatter),0.,0.);
}
