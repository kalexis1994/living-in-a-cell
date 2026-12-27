// Camera-to-atom distance in nm, with continuous piecewise linear weights.
float elementWeight(float d){
    return .75-.15*clamp(d-1.,0.,1.)-.25*clamp((d-2.)/2.,0.,1.)
              -.20*clamp((d-4.)/4.,0.,1.)-.15*clamp((d-8.)/7.,0.,1.);
}

void projectAtom(vec4 sphere){
    radius=sphere.w;
    center=(view*vec4(sphere.xyz,1.)).xyz;
    float depth=-center.z;
    vec2 corner=vec2(gl_VertexID%2,gl_VertexID/2)*2.-1.;
    vec2 scale=vec2(aspect,1.)/focal;
    // Reject off-screen spheres before near-plane quads can cover the screen.
    if(depth < -radius || length(center)>horizon+radius ||
       any(greaterThan(abs(center.xy),depth*scale+radius*sqrt(1.+scale*scale)))){
        gl_Position=vec4(2.,2.,2.,1.);
        return;
    }
    vec2 plane=corner*scale;
    if(depth>radius){
        float denominator=depth*depth-radius*radius;
        plane=(center.xy*depth+corner*radius*sqrt(center.xy*center.xy+denominator))/denominator;
        plane=clamp(plane,-scale,scale);
    }
    direction=vec3(plane,-1.);
    gl_Position=vec4(plane/scale,0.,1.);
}
