import {compileProgram} from "./renderer.js";
import {configureMolecularMaterial} from "./nuclear_renderer.js";

export async function bondSurfacePass(gl,horizon,lamp,lipidPass,motion){
    const material=await compileProgram(gl,"bond_surface");
    configureMolecularMaterial(gl,material.program,horizon,lamp);
    gl.uniform1i(gl.getUniformLocation(material.program,"lipidPass"),lipidPass);
    const animate=motion?.(material.program);
    const lens=gl.getUniformLocation(material.program,"focal");
    const blend=gl.getUniformLocation(material.program,"bondBlend");
    const layout=gl.createVertexArray();
    gl.bindVertexArray(layout);
    const buffer=gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
    const base=lipidPass?11:12;
    const stride=base+(motion?4:0);
    const attributes=[[0,4,0],[1,4,4],[2,2,8],[4,1,10]];
    if(!lipidPass)attributes.push([3,1,11]);
    if(motion)attributes.push([5,4,base]);
    for(const [slot,size,offset] of attributes){
        gl.enableVertexAttribArray(slot);
        gl.vertexAttribPointer(slot,size,gl.FLOAT,false,stride*4,offset*4);
        gl.vertexAttribDivisor(slot,1);
    }
    let count=0;
    return (view,aspect,focal,bonds,amount,time)=>{
        if(bonds){
            count=bonds.length/stride;
            gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
            gl.bufferData(gl.ARRAY_BUFFER,bonds,gl.STREAM_DRAW);
        }
        if(!count)return;
        material.activate(view,aspect);
        gl.uniform1f(lens,focal);
        gl.uniform1f(blend,amount);
        gl.bindVertexArray(layout);
        animate?.(time);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,count);
    };
}
