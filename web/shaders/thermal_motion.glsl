// One static matrix per template site. Each column occupies one RGBA texel.
uniform highp sampler2D thermalModes;
uniform bool gpuMotion;
uniform vec3 thermalEye;
uniform float thermalTime;
uniform vec4 thermalRanges;
uniform vec3 collectivePhase;

vec3 thermalOffset(vec3 point, int site, float phase, float weight) {
    vec3 sharedOffset=vec3(0.);
    // Negative weights request the world field. Lipids already share the
    // displacement of their center, including the two ester anchors.
    if(weight<0.){
        float d=distance(point,thermalEye);
        if(d>=thermalRanges.w)return vec3(0.);
        float gain=.018+.034*smoothstep(1.,8.,d);
        sharedOffset=sin(point.yzx*vec3(.52,.63,.47)+collectivePhase)
                    *(gain*(1.-smoothstep(thermalRanges.z,thermalRanges.w,d)));
        weight=1.-smoothstep(thermalRanges.x,thermalRanges.y,d);
    }
    if(weight<=0.)return sharedOffset;
    ivec2 address=ivec2(3*(site%128),site/128);
    mat3 modes=mat3(texelFetch(thermalModes,address,0).xyz,
                    texelFetch(thermalModes,address+ivec2(1,0),0).xyz,
                    texelFetch(thermalModes,address+ivec2(2,0),0).xyz);
    vec3 wave=sin(thermalTime*vec3(43.,57.,71.)+phase*vec3(1.,3.,-7.))*.006;
    return sharedOffset+(modes*wave)*weight;
}
