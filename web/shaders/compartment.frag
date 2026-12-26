#version 300 es
precision highp float;
in vec3 point;
in vec3 surfaceNormal;
in vec3 local;
uniform bool inside;
uniform vec3 tint;
uniform float radius;
out vec4 pixel;
float hash(vec3 p){
    p=fract(p*.1031);
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
float noise(vec3 p){
    vec3 cell=floor(p), f=fract(p);
    f=f*f*(3.-2.*f);
    vec3 x=vec3(1,0,0), y=x.zxy, z=x.yzx;
    return mix(mix(mix(hash(cell),hash(cell+x),f.x),mix(hash(cell+y),hash(cell+x+y),f.x),f.y),
        mix(mix(hash(cell+z),hash(cell+x+z),f.x),mix(hash(cell+y+z),hash(cell+x+y+z),f.x),f.y),f.z);
}
void main(){
    vec3 direction=normalize(point);
    vec3 normal=normalize(surfaceNormal);
    if((dot(normal,direction)>0.)!=inside)discard;
    float distanceToEye=length(point);
    float grain=noise(local*36.)*.54+noise(local*107.)*.32+noise(local*260.)*.14;
    float rim=pow(1.-abs(dot(normal,direction)),2.1);
    float shine=pow(max(0.,dot(normal,normalize(vec3(-.46,.62,.82)))),16.);
    float alpha=clamp(.13+.22*grain+.72*rim+.26*shine,0.,1.);
    pixel=vec4(tint*(.32+grain*.9+rim*.48)+shine*.31,(inside?.12:alpha)*smoothstep(0.,.08,distanceToEye/radius));
    gl_FragDepth=log2(1.-point.z)/17.;
}


