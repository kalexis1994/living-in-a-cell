import {compileProgram} from "./renderer.js";
import {configureMolecularMaterial} from "./nuclear_renderer.js";

// Frame, orientation, shared drift and solved tail sites. No GPU readback.
const texelsPerLipid=34;
const batchWidth=16;
const textureWidth=texelsPerLipid*batchWidth;
const textureUnit=13;

export async function lipidInstances(gl,source,lamp,motion){
    const template=source.lipid_template();
    const edges=source.lipid_edges();
    const texture=gl.createTexture(),layout=gl.createVertexArray();
    let capacity=0;

    async function pass(fragment,vertex){
        const shader=await compileProgram(gl,fragment,vertex,"#define LIPID_INSTANCES");
        const slot=name=>gl.getUniformLocation(shader.program,name);
        configureMolecularMaterial(gl,shader.program,source.atom_horizon(),lamp);
        gl.uniform1i(slot("lipidPass"),1);
        gl.uniform1i(slot("lipidFrames"),textureUnit);
        gl.uniform1i(slot("batchWidth"),batchWidth);
        gl.uniform4fv(slot("templateSites[0]"),template);
        const bonds=fragment==="bond_surface";
        if(bonds){
            gl.uniform3fv(slot("edges[0]"),edges);
            gl.uniform1i(slot("edgeCount"),edges.length/3);
        }
        const lens=slot("focal"),blend=slot("bondBlend");
        const animate=motion(shader.program);
        const count=bonds?edges.length/3:template.length/8;
        return (size,view,aspect,focal,time,amount)=>{
            shader.activate(view,aspect);
            gl.uniform1f(lens,focal);
            if(bonds)gl.uniform1f(blend,amount);
            animate(time);
            gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,size*count);
        };
    }
    const atoms=await pass("chromatin","phospholipid");
    const bonds=await pass("bond_surface","bond_surface");
    return (data,bonded,...args)=>{
        if(!data.length)return;
        const count=data.length/(4*texelsPerLipid);
        const rows=Math.floor(count/batchWidth);
        gl.activeTexture(gl.TEXTURE0+textureUnit);
        gl.bindTexture(gl.TEXTURE_2D,texture);
        if(capacity<Math.ceil(count/batchWidth)){
            capacity=Math.max(64,2**Math.ceil(Math.log2(count/batchWidth)));
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,textureWidth,capacity,0,gl.RGBA,gl.FLOAT,null);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
        }
        if(rows)gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,textureWidth,rows,gl.RGBA,gl.FLOAT,data);
        if(count%batchWidth)gl.texSubImage2D(gl.TEXTURE_2D,0,0,rows,
            count%batchWidth*texelsPerLipid,1,gl.RGBA,gl.FLOAT,data,rows*textureWidth*4);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindVertexArray(layout);
        atoms(count,...args);
        if(bonded)bonds(count,...args);
    };
}
