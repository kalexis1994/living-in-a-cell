import {NuclearPore} from "./pkg/living_in_a_cell.js";
import {compileProgram,sphereBatch} from "./renderer.js";
import {configureMolecularMaterial} from "./nuclear_renderer.js";

export async function createPoreRenderer(gl,seed,layers,lamp,redraw,volumes,world){
    const material=await compileProgram(gl,"chromatin","nucleoporin");

    const lens=gl.getUniformLocation(material.program,"focal");
    const spheres=sphereBatch(gl);
    const motion=gl.getUniformLocation(material.program,"poreOffsets[0]");
    let offsets;
    let scaffold,loading,lastView,lastAspect,lastFocal,batch,visible=false;
    async function load(){
        const response=await fetch("structures/7R5J.bin");
        if(!response.ok)throw Error("Cannot load PDB 7R5J");
        scaffold=new NuclearPore(seed,new Uint8Array(await response.arrayBuffer()));
        const width=scaffold.optical_width();
        const upload=volumes.add({
            size:[width,width,width/2],channels:4,voxel:scaffold.voxel_size_nm(),near:5,far:scaffold.sight_range(),density:1.05,
            palette:[.69,.52,.91,.98,.65,.36,.43,.72,.99,.86,.48,.69],
            frames:(aspect,focal)=>scaffold.optical_frames(world,aspect,focal)
        });
        upload(scaffold.optical_volume());
        for(const layer of layers)layer.attach_scaffold(scaffold);
        configureMolecularMaterial(gl,material.program,scaffold.atom_horizon(),lamp);
        redraw();
    }
    function ensureLoaded(){
        return loading??=load().catch(error=>{
            loading=null;
            throw error;
        });
    }
    function update(world,view,aspect,focal,time){
        if(!scaffold){
            if(!loading)ensureLoaded().catch(console.error);
            return null;
        }
        offsets=scaffold.advance(world,time);
        if(!lastView || lastAspect!==aspect || lastFocal!==focal || view.some((x,i)=>x!==lastView[i])){
            batch=scaffold.particles(world,aspect,focal);
            visible=batch.length>0;
            lastView=view.slice();
            lastAspect=aspect;
            lastFocal=focal;
        }
        return scaffold;
    }
    function draw(view,aspect,focal){
        if(!visible)return;
        material.activate(view,aspect);
        gl.uniform1f(lens,focal);
        gl.uniform3fv(motion,offsets);
        if(batch)spheres(batch);
        else spheres.replay();
        batch=null;
    }
    return {ensureLoaded,update,draw,get visible(){return visible;}};
}
