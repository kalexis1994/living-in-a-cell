// All fluid paths are measured in nanometers. Visibility is independent
// of the local geometry and simulation budgets.
uniform float fluidReach;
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
float beamStrength(float alignment){
    return .38+.62*smoothstep(.52,.99,alignment);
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
    return mix(pigment,gray*vec3(.65,.89,1.06),1.-exp(-1.15*opticalDepth(d)));
}
float membraneScatter(float d,float facing){
    return smoothstep(14.,33.,d)*lightThroughFluid(d)*(.23+.19*(1.-abs(facing)));
}
vec4 immersedSurface(vec3 lit,vec3 point){
    float d=length(point);
    float detail=detailTransmission(d,28.);
    float beam=beamStrength(-point.z/max(d,.001));
    vec3 diffuse=vec3(.003,.009,.015)+lightThroughFluid(d)*.6*beam*scatterColor(lit,d);
    return vec4(mix(diffuse,lit*beam,detail),mix(.53*shadowWeight(d),1.,detail));
}
