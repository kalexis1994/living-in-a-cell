import {compileProgram} from "./renderer.js";
import {uploadChromatinPalette} from "./chromatin_colors.js";

export function configureMolecularMaterial(gl,program,horizon,lamp){
    gl.useProgram(program);
    uploadChromatinPalette(gl,program);
    // An inactive float sampler must still reference a compatible texture.
    // Unit zero can hold the inspector's integer volume.
    gl.uniform1i(gl.getUniformLocation(program,"thermalModes"),6);
    gl.uniform1i(gl.getUniformLocation(program,"softRelief"),1);
    gl.uniform1f(gl.getUniformLocation(program,"horizon"),horizon);
    gl.uniform3fv(gl.getUniformLocation(program,"lamp"),lamp);
}

export async function nuclearRenderer(gl,genome,lamp,motion){
    const molecular=await compileProgram(gl,"chromatin");
    const slot=(shader,name)=>gl.getUniformLocation(shader.program,name);
    const lens=slot(molecular,"focal");
    configureMolecularMaterial(gl,molecular.program,genome.fog_horizon(),lamp);
    const animate=motion?.(molecular.program);
    genome.set_gpu_motion(!!motion);
    const blockSize=genome.block_size();
    gl.uniform1i(slot(molecular,"blockSize"),blockSize);
    // Reserve units 0 and 1 for the DNA inspector, including its incremental uploads.
    gl.activeTexture(gl.TEXTURE6);
    gl.bindTexture(gl.TEXTURE_2D,gl.createTexture());
    const template=genome.template();
    const height=Math.ceil(template.length/1024);
    const padded=new Float32Array(1024*height);
    padded.set(template);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,256,height,0,gl.RGBA,gl.FLOAT,padded);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.uniform1i(slot(molecular,"catalog"),6);
    const offsetsTexture=gl.createTexture();
    gl.activeTexture(gl.TEXTURE11);
    gl.bindTexture(gl.TEXTURE_2D,offsetsTexture);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.uniform1i(slot(molecular,"atomicOffsets"),motion?6:11);
    let capacity=0;
    let vibrating=false;
    function uploadOffsets(offsets){
        const rows=offsets.length/(4*blockSize);
        vibrating=rows>0;
        if(!vibrating && capacity)return;
        gl.activeTexture(gl.TEXTURE11);
        gl.bindTexture(gl.TEXTURE_2D,offsetsTexture);
        if(!capacity || rows>capacity){
            capacity=Math.max(1,rows,capacity*2);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,blockSize,capacity,0,gl.RGBA,gl.FLOAT,null);
        }
        if(rows)gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,blockSize,rows,gl.RGBA,gl.FLOAT,offsets);
        gl.activeTexture(gl.TEXTURE0);
    }
    gl.activeTexture(gl.TEXTURE0);
    const layout=gl.createVertexArray();
    gl.bindVertexArray(layout);
    const buffer=gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
    for(let channel=0;channel<3;channel++){
        gl.enableVertexAttribArray(channel);
        gl.vertexAttribPointer(channel,4,gl.FLOAT,false,48,channel*16);
        gl.vertexAttribDivisor(channel,blockSize);
    }
    gl.bindVertexArray(null);
    let count=0,previousView,previousAspect,previousFocal,previousContinuous;
    let refreshed=false;
    return {
        get refreshed(){return refreshed;},
        get vibrating(){return vibrating;},
        molecules(camera,view,aspect,focal,continuous,time,looping){
            // A local loop moves placements even while the camera is stationary.
            refreshed=looping || !motion || aspect!==previousAspect || focal!==previousFocal ||
                continuous!==previousContinuous || !previousView ||
                view.some((value,i)=>value!==previousView[i]);
            if(refreshed){
                previousView=view.slice();
                previousAspect=aspect;
                previousFocal=focal;
                previousContinuous=continuous;
                if(!motion)genome.set_time(time);
                genome.set_continuous_surface(continuous);
                const rows=genome.placements(camera,aspect,focal);
                count=rows.length/12*blockSize;
                if(motion)vibrating=count>0;
                else uploadOffsets(genome.atomic_offsets());
                gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
                gl.bufferData(gl.ARRAY_BUFFER,rows,gl.DYNAMIC_DRAW);
            }
            if(!count)return false;
            molecular.activate(view,aspect);
            animate?.(time);
            gl.uniform1f(lens,focal);
            gl.bindVertexArray(layout);
            gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,count);
            gl.bindVertexArray(null);
            return true;
        }
    };
}
