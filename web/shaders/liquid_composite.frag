#version 300 es
precision highp float;
in vec2 uv;
uniform sampler2D water;
uniform sampler2D nearby;
uniform float time;
uniform bool emptyView;
uniform bool hasVolumeImage;
uniform sampler2D volumeImage;
out vec4 pixel;
void main(){
    vec3 background=texture(water,uv).rgb;
    if(hasVolumeImage){
        vec4 layer=texture(volumeImage,uv);
        background=layer.rgb+(1.-layer.a)*background;
    }
    if(emptyView){pixel=vec4(background,1.);return;}
    vec4 local=texture(nearby,uv);
    float fog=1.-local.a;
    if(fog>.02){
        vec2 flow=sin(uv.yx*29.+time*.7+sin(uv*17.-time*.55));
        vec2 pitch=vec2(1./float(textureSize(nearby,0).x),1./float(textureSize(nearby,0).y));
        vec2 shift=flow*3.5*fog*pitch;
        vec2 radius=pitch*(3.+7.*fog*fog)*fog;
        vec4 blurred=vec4(0.);
        float sum=0.;
        for(int i=0;i<6;i++){
            float angle=float(i)*2.4;
            vec2 delta=radius*vec2(cos(angle),sin(angle))*sqrt(float(i)*.34);
            vec4 sampleColor=texture(nearby,uv+shift+delta);
            float weight=1.-smoothstep(.22,.68,abs(sampleColor.a-local.a));
            blurred+=sampleColor*weight;
            sum+=weight;
        }
        local=(local+blurred)/(1.+sum);
    }
    pixel=vec4(local.rgb+(1.-local.a)*background,1.);
}
