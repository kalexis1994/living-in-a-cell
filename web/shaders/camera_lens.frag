#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D scene;
uniform float strength;
out vec4 pixel;

void main(){
    vec2 size=vec2(textureSize(scene,0));
    vec2 field=2.*(uv-.5)*size/length(size);
    float r2=dot(field,field);
    float scale=clamp(min(size.x,size.y)/800.,.85,2.)*strength;
    // Approximate the focused core and the diffuse outer pupil separately.
    // Peripheral rays focus at a different axial distance even on axis.
    vec2 radius=vec2(1.35*scale)/size;
    vec3 halo=texture(scene,uv+radius).rgb+texture(scene,uv-radius).rgb
        +texture(scene,uv+vec2(radius.x,-radius.y)).rgb
        +texture(scene,uv+vec2(-radius.x,radius.y)).rgb;
    // Wavelength-dependent magnification around a fixed optical axis.
    vec2 dispersion=field*(.95+1.45*r2)*scale/size;
    vec4 center=texture(scene,uv);
    vec3 focus=vec3(texture(scene,uv+dispersion).r,center.g,texture(scene,uv-dispersion).b);
    pixel=vec4(mix(focus,halo*.25,.105+.085*r2),center.a);
}
