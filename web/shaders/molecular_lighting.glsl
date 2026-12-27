uniform float horizon;
uniform vec3 lamp;


uniform bool softRelief;
uniform bool lipidPass;

// Wrap the diffuse lobe to reduce contrast at CPK contacts. Neither
// the intersection point nor the fragment depth is modified.
float diffuseResponse(float cosine){
    return softRelief ? max(0.,(cosine+.85)/1.85) : max(0.,cosine);
}

vec4 molecularLight(vec3 point,vec3 ray,vec3 normal,vec3 color,float distanceToEye){
    float rim=pow(max(0.,1.+dot(ray,normal)),2.);
    vec3 lit;
    if(lamp.z>0.){
        // A small offset above the lens gives the illuminated spheres relief.
        vec3 toLight=vec3(-.38,.62,.08)-point;
        float rangeSquared=dot(toLight,toLight);
        vec3 light=normalize(toLight);
        float beam=beamStrength(-ray.z);
        float attenuation=1./(1.+rangeSquared/(110.+1.4*visibilityRange()));
        float power=lamp.z*beam*attenuation;
        float diffuse=diffuseResponse(dot(light,normal));
        float shine=pow(max(0.,dot(normal,normalize(light-ray))),softRelief?14.:42.);
        vec3 ambient=color*vec3(.044,.064,.086)*(1.+.55*normal.y);
        vec3 reflected=softRelief
            ? color*(.28+1.08*diffuse)+.135*shine+.025*rim*color
            : color*(.19+1.43*diffuse)+.49*shine+.09*rim*color;
        lit=ambient+reflected*power*vec3(.96,1.,1.04);
        // Roll off bright highlights as the camera approaches a surface.
        vec3 peak=max(lit-.78,0.);
        lit=min(lit,vec3(.78))+peak/(1.+peak/.22);
    }else{
        vec3 light=normalize(vec3(-.5,.75,.65));
        float specular=pow(max(0.,dot(normal,normalize(light-ray))),25.);
        lit=color*(.38+.75*diffuseResponse(dot(normal,light)))
            +specular*(softRelief?.10:.32)+rim*color*(softRelief?.08:.38);
    }
    float transmission=detailTransmission(distanceToEye,horizon);
    lit=scatterColor(lit,distanceToEye);
    return vec4(lit*transmission,transmission);
}
