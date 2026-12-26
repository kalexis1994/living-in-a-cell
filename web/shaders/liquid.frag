#version 300 es
precision highp float;
in vec2 uv;
uniform highp sampler3D density;
uniform highp sampler2D silhouette;
uniform mat4 view;
uniform float aspect;
uniform float time;
uniform bool isolated;
uniform vec3 lamp;
out vec4 pixel;
void main(){
    vec2 plane=(2.*uv-1.)*vec2(aspect,1.);
    vec2 drift=sin(plane.yx*7.3+time*.43+sin(plane*4.5-time*.23))
              +.48*sin(plane*13.2+plane.yx*5.-time*.56);
    mat3 inverseView=transpose(mat3(view));
    vec3 eye=-inverseView*view[3].xyz;
    vec3 ray=inverseView*normalize(vec3(plane+.019*drift,-1.35));
    float shadow=0.;
    if(!isolated){
        // Grow the sample footprints with distance. Only the diffuse mass survives.
        float d=24.;
        for(int i=0;i<52;i++){
            float stride=9.+d*.088;
            vec3 volume=(eye+ray*d)/vec3(1024.,2048.,1280.)+vec3(.5,.5,.4);
            float lod=clamp(log2(1.+d*.0024),0.,3.5);
            float mass=textureLod(density,volume,lod).r;
            shadow+=mass*stride*exp(-d*.0017);
            d+=stride;
            if(d>2450. || shadow>200.)break;
        }
    }
    float glow=.48+.20*ray.y+.043*drift.y+.034*drift.x-.085*dot(plane,plane);
    vec3 water=mix(vec3(.025,.066,.113),vec3(.125,.31,.37),clamp(glow,0.,1.));
    water*=1.-.68*(1.-exp(-shadow*.024));
    vec2 thickness=texture(silhouette,uv+drift*vec2(.003/aspect,.003)).rg;
    float extinction=1.-exp(-2.3*thickness.r);
    vec3 scatter=vec3(.105,.131,.155)*(1.-exp(-1.4*thickness.g));
    vec3 deepWater=mix(water,vec3(.013,.040,.064),.60*extinction);
    vec3 medium=deepWater+scatter;
    if(lamp.z>0.){
        float alignment=1.35/length(vec3(plane,1.35));
        float beam=smoothstep(lamp.y,lamp.x,alignment);
        float veil=lamp.z*(.18*alignment*alignment+.82*beam);
        medium=deepWater*(.11+.57*veil)+scatter*(.12+.63*beam*lamp.z);
    }
    pixel=vec4(medium,1.);
}




