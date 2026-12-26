import {molecular_field} from "./pkg/living_in_a_cell.js";
import {compileProgram} from "./renderer.js";

const side=144;

export async function molecularRenderer(gl,template,stride){
    const shader=await compileProgram(gl,"molecular_field");
    const uniforms=Object.fromEntries(["field","serials","pass","selected","nearestCopy","firstWaterSerial","horizon","focal","bound"]
        .map(name=>[name,gl.getUniformLocation(shader.program,name)]));
    const fields=new Map();
    const firstWater=Math.min(...Array.from({length:80},(_,i)=>template[(486+i)*8+7]));

    function prepare(water){
        if(fields.has(water))return;
        const start=performance.now();
        const bytes=molecular_field(template.subarray(0,(water?566:486)*8),side);
        const generated=performance.now();
        const {field,serials}=uploadField(gl,side,bytes);
        const stats={side,water,bytes:bytes.byteLength,buildMs:generated-start,uploadMs:performance.now()-generated};
        fields.set(water,{field,serials,stats});
    }
    function draw({water,view,aspect,focal,pass,selected,nearestCopy,range,count}){
        const {field,serials}=fields.get(water);
        shader.activate(view,aspect);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_3D,field);
        gl.activeTexture(gl.TEXTURE2);
        gl.bindTexture(gl.TEXTURE_3D,serials);
        gl.activeTexture(gl.TEXTURE0);
        gl.uniform1i(uniforms.field,1);
        gl.uniform1i(uniforms.serials,2);
        gl.uniform1i(uniforms.firstWaterSerial,firstWater);
        gl.uniform1i(uniforms.pass,pass);
        gl.uniform1i(uniforms.selected,selected);
        gl.uniform1i(uniforms.nearestCopy,nearestCopy);
        gl.uniform1f(uniforms.horizon,range);
        gl.uniform1f(uniforms.focal,focal);
        gl.uniform1f(uniforms.bound,3.3);
        for(const channel of [0,1]){
            gl.vertexAttribPointer(channel,4,gl.FLOAT,false,stride,channel*16);
            gl.vertexAttribDivisor(channel,1);
        }
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,count);
    }
    return {prepare,draw,stats:water=>fields.get(water)?.stats,get bytes(){return fields.size*side**3*6;}};
}

export function uploadField(gl,side,bytes){
    const voxels=side**3;
    function texture(unit,format,channels,type,filter,data){
        gl.activeTexture(unit);
        const handle=gl.createTexture();
        gl.bindTexture(gl.TEXTURE_3D,handle);
        for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T,gl.TEXTURE_WRAP_R]){
            gl.texParameteri(gl.TEXTURE_3D,axis,gl.CLAMP_TO_EDGE);
        }
        gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,filter);
        gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MAG_FILTER,filter);
        gl.texImage3D(gl.TEXTURE_3D,0,format,side,side,side,0,channels,type,data);
        return handle;
    }
        const field=texture(gl.TEXTURE1,gl.RGBA8,gl.RGBA,gl.UNSIGNED_BYTE,gl.LINEAR,bytes.subarray(0,4*voxels));
        const ids=new Uint16Array(bytes.buffer,bytes.byteOffset+4*voxels,voxels);
        const serials=texture(gl.TEXTURE2,gl.R16UI,gl.RED_INTEGER,gl.UNSIGNED_SHORT,gl.NEAREST,ids);
        gl.activeTexture(gl.TEXTURE0);
    return {field,serials};
}


