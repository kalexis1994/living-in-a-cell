// Nanometers from the eye, independent of destination and compartment.
// Fine surface detail fades before diffuse optical mass.
const float fluidLimit=2450.;
float detailTransmission(float distanceNm,float horizon){
    return 1.-smoothstep(7.,horizon,distanceNm);
}
float shadowWeight(float distanceNm){
    return exp(-distanceNm*.0017)*(1.-smoothstep(1600.,fluidLimit,distanceNm));
}
vec4 immersedSurface(vec3 lit,vec3 point){
    float distanceNm=length(point);
    float shadow=shadowWeight(distanceNm);
    float detail=detailTransmission(distanceNm,28.);
    float scatter=1.-smoothstep(16.,112.,distanceNm);
    float beam=smoothstep(.735,.965,-point.z/max(distanceNm,.001));
    vec3 diffuse=vec3(.003,.009,.015)+scatter*(.07+.28*beam)*lit;
    vec3 light=mix(diffuse,lit*mix(.19,1.,beam),detail);
    return vec4(light,mix(.53*shadow,1.,detail));
}
