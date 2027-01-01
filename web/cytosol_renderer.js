import {Cytosol} from "./pkg/living_in_a_cell.js";
import {compileProgram} from "./renderer.js";
import {configureMolecularMaterial} from "./nuclear_renderer.js";

async function structure(file){
    const response=await fetch("structures/"+file);
    if(!response.ok)throw Error("Cannot load structure "+file);
    return response.text();
}

// A static texture stores the heavy atoms. Only rigid transforms cross the
// WebAssembly boundary each frame, one twelve-float row per visible molecule.
function soluteBatch(gl,field,kind){
    const atoms=field.template(kind);
    const count=atoms.length/8;
    const texture=gl.createTexture();
    gl.activeTexture(gl.TEXTURE13);
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,2,count,0,gl.RGBA,gl.FLOAT,atoms);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.activeTexture(gl.TEXTURE0);
    const layout=gl.createVertexArray(),buffer=gl.createBuffer();
    gl.bindVertexArray(layout);
    gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
    for(let i=0;i<4;i++){
        gl.enableVertexAttribArray(i);
        gl.vertexAttribPointer(i,3,gl.FLOAT,false,48,12*i);
        gl.vertexAttribDivisor(i,count);
    }
    gl.bindVertexArray(null);
    return ()=>{
        const poses=field.frames(kind);
        if(!poses.length)return;
        gl.bindTexture(gl.TEXTURE_2D,texture);
        gl.bindVertexArray(layout);
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
        gl.bufferData(gl.ARRAY_BUFFER,poses,gl.STREAM_DRAW);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,count*poses.length/12);
    };
}

export function cytosolRenderer(gl,seed,scene,world,lamp,redraw){
    let field,material,lens,batches,loading,retryAt=0,visible=false;
    async function load(){
        const [ubiquitin,calmodulin,atp,glutathione,shader]=await Promise.all([
            structure("1UBQ.pdb"),structure("1CLL.pdb"),structure("ATP.sdf"),structure("GSH.sdf"),
            compileProgram(gl,"chromatin","solute")
        ]);
        const solutes=new Cytosol(seed,ubiquitin,calmodulin,atp,glutathione);
        material=shader;
        configureMolecularMaterial(gl,shader.program,solutes.atom_horizon(),lamp);
        gl.uniform1i(gl.getUniformLocation(shader.program,"soluteAtoms"),13);
        lens=gl.getUniformLocation(shader.program,"focal");
        batches=[0,1,2,3].map(kind=>soluteBatch(gl,solutes,kind));
        field=solutes;
        redraw();
    }
    return {
        update(enabled,time,aspect,focal){
            visible=false;
            if(!enabled || !scene.near_cytosol(world)){
                field?.suspend();
                return null;
            }
            if(!field){
                if(!loading && performance.now()>=retryAt){
                    loading=load().catch(error=>{
                        console.error(error);
                        loading=null;
                        retryAt=performance.now()+5000;
                        setTimeout(redraw,5100);
                    });
                }
                return null;
            }
            visible=field.update(scene,world,time,aspect,focal);
            return visible?field:null;
        },
        draw(view,aspect,focal){
            if(!visible)return;
            material.activate(view,aspect);
            gl.uniform1f(lens,focal);
            gl.activeTexture(gl.TEXTURE13);
            for(const batch of batches)batch();
            gl.activeTexture(gl.TEXTURE0);
            gl.bindVertexArray(null);
        },
        get visible(){return visible;}
    };
}
