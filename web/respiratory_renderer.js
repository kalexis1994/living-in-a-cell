import {AtpSynthase,ComplexI} from "./pkg/living_in_a_cell.js";
import {sphereBatch} from "./renderer.js";
import {configureMolecularMaterial} from "./nuclear_renderer.js";

const atomRange=42;
const densityRange=88;

async function loadStructure(id,Model){
    const response=await fetch("structures/"+id+".cif.gz");
    if(!response.ok)throw Error("Cannot load PDB "+id);
    const data=new Uint8Array(await response.arrayBuffer());
    const source=data[0]===31 && data[1]===139
        ?await new Response(new Blob([data]).stream().pipeThrough(new DecompressionStream("gzip"))).text()
        :new TextDecoder().decode(data);
    return new Model(source);
}

function residentModel(id,Model,redraw){
    let structure,loading,retryAt=0;
    return {
        get status(){return structure?"ready":retryAt?"failed":"loading";},
        request(){
            if(!structure && !loading && performance.now()>=retryAt){
                retryAt=0;
                loading=loadStructure(id,Model).then(model=>{
                    structure=model;
                    redraw();
                }).catch(error=>{
                    console.error(error);
                    loading=null;
                    retryAt=performance.now()+5000;
                    redraw();
                    setTimeout(redraw,5100);
                });
            }
            return structure;
        }
    };
}

export function respiratoryRenderer(gl,material,lamp,redraw){
    const enzyme=residentModel("5XTD",ComplexI,redraw);
    const motor=residentModel("6ZPO",AtpSynthase,redraw);
    const buffer=sphereBatch(gl),markers=sphereBatch(gl);
    const parts=Array.from({length:6},()=>sphereBatch(gl));
    const lens=gl.getUniformLocation(material.program,"focal");
    const highlight=gl.getUniformLocation(material.program,"highlight");
    configureMolecularMaterial(gl,material.program,atomRange,lamp);
    let complex,synthase,motorReady=false,layer,density,world,gradient,relayPhase,motorPhase;
    let showComplex=false,showMotor=false,mode="",state;
    let complexCloud,motorCloud,cloudOrigin;
    function combineClouds(){
        if(!complexCloud || !motorCloud){
            density=complexCloud ?? motorCloud;
            return;
        }
        density=new Float32Array(complexCloud.length+motorCloud.length);
        density.set(complexCloud);
        density.set(motorCloud,complexCloud.length);
    }
    const haze={
        density_samples:()=>density,
        density_horizon:()=>densityRange,
        atom_horizon:()=>atomRange
    };
    function attachComplex(){
        const atoms=complex.instances(layer);
        buffer.store(atoms);
        complexCloud=new Float32Array(4*Math.ceil(atoms.length/(32*7)));
        for(let i=0,j=0;i<atoms.length;i+=32*7,j+=4){
            complexCloud.set(atoms.subarray(i,i+3),j);
            complexCloud[j+3]=0.28;
        }
        combineClouds();
        layer.attach_complex_i(complex);
    }
    return {
        get status(){return mode==="motor"?motor.status:enzyme.status;},
        get state(){return state;},
        get motorCount(){return layer?.motor_count() ?? 0;},
        get gradient(){return gradient;},
        get active(){return showMotor || (showComplex && mode==="electrons");},
        select(next){mode=next;state=null;},
        update(nextLayer,camera,snapshot){
            world=camera;
            gradient=snapshot;
            showComplex=showMotor=false;
            state=null;
            if(layer!==nextLayer){
                complex=synthase=null;
                cloudOrigin=complexCloud=motorCloud=density=null;
                layer=nextLayer;
            }
            if(!layer)return null;
            [relayPhase,motorPhase]=gradient;
            const distance=layer.complex_distance(world);
            const motorDistance=layer.synthase_distance(world);
            if(distance<160 && !complex){
                complex=enzyme.request();
                if(complex)attachComplex();
            }
            if(motorDistance<130 && !synthase){
                synthase=motor.request();
                if(synthase){
                    if(!motorReady)parts.forEach((batch,i)=>batch.store(synthase.part(i)));
                    motorReady=true;

                    layer.attach_synthase(synthase);
                }
            }
            if(synthase && motorDistance<115){
                const eye=world.world_eye();
                if(!cloudOrigin || eye.some((value,i)=>Math.abs(value-cloudOrigin[i])>5)){
                    cloudOrigin=eye;
                    motorCloud=synthase.density_samples(layer,world);
                    combineClouds();
                }
            }
            showComplex=!!complex && distance<atomRange+24;
            showMotor=!!synthase && motorDistance<atomRange+22;
            if(mode==="electrons" && showComplex)state=complex.redox_state(relayPhase);
            if(mode==="motor" && showMotor)state=synthase.motor_state(motorPhase);
            return density && Math.min(distance,motorDistance)<densityRange+24?haze:null;
        },
        draw(view,aspect,focal){
            if(!showComplex && !showMotor)return;
            function activate(matrix,style){
                material.activate(matrix,aspect);
                gl.uniform1f(lens,focal);
                gl.uniform1i(highlight,style);
            }
            if(showComplex){
                activate(view,mode==="electrons"?1:0);
                buffer.replay();
                if(mode==="electrons"){
                    activate(view,3);
                    markers(complex.redox_sites(layer,relayPhase));
                }
            }
            if(showMotor){
                const visible=synthase.visible_motors(layer,world,aspect,focal,motorPhase);
                for(let i=0;i<visible.length;i+=2){
                    const site=visible[i],phase=visible[i+1];
                    const focus=mode==="ribbon" || (mode==="motor" && site===0);
                    parts.forEach((batch,part)=>{
                        const rotating=part===1 || part===5;
                        activate(synthase.part_view(layer,world,part,phase,site),focus?(rotating?2:1):0);
                        batch.replay();
                    });
                    activate(synthase.part_view(layer,world,0,phase,site),focus?3:0);
                    markers(synthase.substrates(phase));
                }
            }
            gl.bindVertexArray(null);
        }
    };
}
