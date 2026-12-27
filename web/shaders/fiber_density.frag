#version 300 es
precision highp float;
in vec2 local;
flat in vec2 strength;
uniform bool lipidDensity;
out vec4 pixel;
void main(){
    float r2=dot(local,local);
    float kernel=max(0.,exp(-4.*r2)-.018316);
    // Backscatter peaks around the dense center of each projected lipid site.
    float scatter=lipidDensity?kernel*(1.-kernel)*3.:kernel;
    pixel=vec4(strength*vec2(kernel,scatter),0.,0.);
}
