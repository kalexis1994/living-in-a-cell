#version 300 es
precision highp float;
flat in vec3 center;
flat in vec3 color;
flat in float radius;
in vec3 direction;
out vec4 pixel;
uniform float haze;
void main(){
    vec3 ray=normalize(direction);
    float along=dot(center,ray);
    vec3 radial=along*ray-center;
    float delta=radius*radius-dot(radial,radial);
    if(delta<0.)discard;
    float distanceToEye=along-sqrt(delta);
    if(distanceToEye<.005)discard;
    vec3 point=distanceToEye*ray;
    gl_FragDepth=log2(1.-point.z)/17.;
    vec3 normal=(point-center)/radius;
    vec3 light=normalize(vec3(-.5,.75,.65));
    float specular=pow(max(0.,dot(normal,normalize(light-ray))),25.);
    float rim=pow(max(0.,1.+dot(ray,normal)),2.);
    vec3 lit=color*(.38+.75*max(0.,dot(normal,light)))+specular*.32+rim*color*.38;
    pixel=vec4(mix(vec3(.04,.08,.14),lit,exp(-distanceToEye*haze)),1.);
}

