// One instance contains a frame, common drift and the 30 solved carbons.
uniform highp sampler2D lipidFrames;
uniform vec4 templateSites[100];
uniform int batchWidth;

vec4 frameValue(int lipid,int index){
    return texelFetch(lipidFrames,ivec2((lipid%batchWidth)*34+index,lipid/batchWidth),0);
}
vec3 lipidPoint(int lipid,int site,vec3 origin){
    int carbon=int(templateSites[site*2+1].w);
    if(carbon!=0)return frameValue(lipid,carbon).xyz;
    vec3 up=frameValue(lipid,1).xyz;
    vec3 tangent=frameValue(lipid,2).xyz;
    vec3 p=templateSites[site*2].xyz;
    return origin+tangent*p.x+cross(up,tangent)*p.y+up*p.z;
}
vec4 lipidSphere(int lipid,int site){
    vec4 frame=frameValue(lipid,0);
    vec3 point=lipidPoint(lipid,site,frame.xyz);
    int mode=int(templateSites[site*2+1].z);
    // Ester oxygens share the displacement of their glycerol anchors.
    vec3 anchor=mode==site?point:lipidPoint(lipid,mode,frame.xyz);
    float weight=1.-smoothstep(thermalRanges.x,thermalRanges.y,distance(anchor,thermalEye));
    vec3 drift=frameValue(lipid,3).xyz;
    return vec4(point+drift+thermalOffset(point,mode,frame.w,weight),templateSites[site*2].w);
}
