vec3 membraneColor(vec3 identity,float distanceNm){
    vec3 base=mix(vec3(.43,.87,.82),vec3(.34,.59,.65),identity.y);
    if(identity.z==1.)base=vec3(1.,.70,.22);
    if(identity.z==2.)base=vec3(.69,.42,.91);
    if(identity.z==3.)base=vec3(.92,.46,.76);
    return mix(base,elementColors[int(identity.x)],elementWeight(distanceNm));
}
