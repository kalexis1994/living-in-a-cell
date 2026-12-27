// All fluid paths are measured in nanometers. Visibility is independent
// of the local geometry and simulation budgets.
uniform float fluidReach;
const vec3 cameraLampPosition=vec3(-.38,.62,.08);
// Geometric half intensity before medium absorption, independent of the visibility control.
const float lampHalfRangeNm=15.;
const float saturationHalfRangeNm=45.;
const float fluidLimit=2450.;
float visibilityRange(){
    return fluidReach>0.?fluidReach:320.;
}
float opticalDepth(float d){
    return max(d-4.,0.)/(visibilityRange()-4.);
}
float lightThroughFluid(float d){
    float path=opticalDepth(d);
    return exp(-1.28*path)*(1.-smoothstep(.78,1.,path));
}
// Camera-space cone shared by molecular surfaces, fluid and volume samples.
// Keep absorption independent of illumination so unlit matter still occludes.
float beamStrength(float alignment){
    float cone=smoothstep(.78,.978,alignment);
    return cone*mix(.48,1.,cone);
}
float lampFalloff(float distanceNm){
    float range=distanceNm/lampHalfRangeNm;
    return 1./(1.+range*range);
}
// Surfaces and volumes already include the return path in their coverage.
float incidentLight(float distanceNm){
    return lampFalloff(distanceNm)*lightThroughFluid(distanceNm);
}
float scatteredLight(float distanceNm){
    return incidentLight(distanceNm)*lightThroughFluid(distanceNm);
}
float detailTransmission(float d,float horizon){
    float travel=opticalDepth(d);
    return exp(-1.8*travel)*(1.-smoothstep(.46*horizon,horizon,d));
}
float shadowWeight(float d){
    return exp(-.48*opticalDepth(d))*(1.-smoothstep(1600.,fluidLimit,d));
}
vec3 scatterColor(vec3 pigment,float d){
    float gray=dot(pigment,vec3(.2126,.7152,.0722));
    float range=d/saturationHalfRangeNm;
    float saturation=1./(1.+range*range);
    return mix(vec3(gray),pigment,saturation);
}
// A weak, cool diffuse response keeps unresolved material legible in the haze.
// The volume integrator applies the return transmission and beam mask.
vec3 volumeRadiance(vec3 pigment,float d){
    vec3 fill=vec3(.095,.15,.18)*smoothstep(12.,48.,d);
    return scatterColor(pigment,d)*(incidentLight(d)+fill);
}
float membraneScatter(float d,float facing){
    return smoothstep(14.,33.,d)*scatteredLight(d)*(.23+.19*(1.-abs(facing)));
}
vec4 immersedSurface(vec3 lit,vec3 point){
    float d=length(point);
    float detail=detailTransmission(d,28.);
    float beam=beamStrength(-point.z/max(d,.001));
    vec3 direct=scatterColor(lit,d)*beam*incidentLight(d);
    vec3 diffuse=vec3(.001,.002,.003)+direct*.6*lightThroughFluid(d);
    return vec4(mix(diffuse,direct,detail),mix(.53*shadowWeight(d),1.,detail));
}
