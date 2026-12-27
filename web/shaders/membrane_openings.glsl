uniform int openingCount;
uniform vec3 openings[32];
float membraneCoverage(vec3 position){
    if(openingCount==0)return 1.;
    vec3 radial=normalize(position);
    float coverage=1.;
    for(int i=0;i<openingCount;i++){
        float distanceNm=length(radial*length(openings[i])-openings[i]);
        coverage=min(coverage,smoothstep(48.,66.,distanceNm));
    }
    return coverage;
}
