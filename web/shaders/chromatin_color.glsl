vec3 molecularColor(ivec3 identity,float d,int core,float amplitude){
    int chain=identity.z;
    vec3 element=elementColors[identity.x];
    if(colorMode==1)return element;
    if(colorMode==4){
        float movement=clamp(amplitude*4.,0.,2.);
        return movement<1.?mix(motionColors[0],motionColors[1],movement)
                          :mix(motionColors[1],motionColors[2],movement-1.);
    }
    // The stable template chain and core ID survive block culling.
    uint seed=uint(core)*1664525u+uint(chain)*1013904223u+17u;
    seed=(seed^(seed>>16u))*2246822519u;
    float variation=float(seed&65535u)/65535.-.5;
    vec3 base=colorMode==3?chainColors[chain]:speciesColors[identity.y];
    float gray=dot(base,vec3(.2126,.7152,.0722));
    base=clamp(mix(vec3(gray),base,1.+.14*variation)*(1.+.10*variation),0.,1.);
    if(colorMode==0)return mix(base,element,elementWeight(d));
    return base;
}
