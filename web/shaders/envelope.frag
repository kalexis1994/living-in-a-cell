#version 300 es
precision highp float;
uniform float radius;
in vec3 direction;
in vec3 center;
in vec3 worldFront;
out vec4 pixel;
void main(){
    vec3 ray=normalize(direction);
    float along=dot(ray,center);
    float discriminant=radius*radius-dot(center,center)+along*along;
    if(discriminant<0.) discard;
    float offset=sqrt(discriminant);
    bool inside=length(center)<radius;
    float depth=along+(inside ? offset : -offset);
    if(depth<0.1) discard;
    vec3 normal=(depth*ray-center)/radius;
    float latitude=dot(normal,worldFront);
    if(latitude>0.83) discard;
    float rim=pow(1.-offset/radius,2.);
    float lip=exp(-100.*abs(latitude-0.83));
    float alpha=0.1+0.86*rim+0.52*lip;
    pixel=vec4(0.48+rim*0.32,0.36+rim*0.39,1.,inside ? alpha*0.35 : alpha);
    gl_FragDepth=1.-0.05/(-ray.z*depth);
}
