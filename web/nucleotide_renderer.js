import {translate} from "./localization.js";
import {cameraLens,compileProgram} from "./renderer.js";
import {uploadField} from "./molecular_field_renderer.js";

export async function nucleotideRenderer(canvas,scene){
    const gl=canvas.getContext("webgl2",{antialias:false});
    if(!gl)throw Error(translate("WebGL2 required"));
    const response=await fetch("structures/nucleotide_fields.bin");
    const baked=await response.arrayBuffer();
    const fieldSize=scene.side()**3*6;
    if(!response.ok || baked.byteLength!==fieldSize*scene.groups())throw Error(translate("Missing precomputed fields. Run build.ps1."));
    async function program(name){
        const shader=await compileProgram(gl,name);
        const locations=new Map();
        shader.location=key=>{
            if(!locations.has(key))locations.set(key,gl.getUniformLocation(shader.program,key));
            return locations.get(key);
        };
        return shader;
    }
    const cpk=await program("fixture"),sdf=await program("molecular_field");
    const groups=[];
    let residues=0,atoms=0;
    for(let i=0;i<scene.groups();i++){
        const rows=scene.template(i), count=rows.length/8, copies=scene.copies(i);
        const textures=uploadField(gl,scene.side(),new Uint8Array(baked,i*fieldSize,fieldSize));
        const catalog=gl.createTexture();
        gl.bindTexture(gl.TEXTURE_2D,catalog);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
        gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,2,count,0,gl.RGBA,gl.FLOAT,rows);
        groups.push({...textures,catalog,copies,count,offset:residues*32});
        residues+=copies;
        atoms+=copies*count;
    }
    const optics=await cameraLens(gl);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.DITHER);
    gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER,residues*32,gl.DYNAMIC_DRAW);
    for(const channel of [0,1])gl.enableVertexAttribArray(channel);
    const timer=gl.getExtension("EXT_disjoint_timer_query_webgl2");
    const pending=[];
    let selected=-1,view,technique;
    function renderLayer(shader,picking){
        const aspect=canvas.width/canvas.height;
        shader.activate(view,aspect);
        const integer=(key,value)=>gl.uniform1i(shader.location(key),value);
        const scalar=(key,value)=>gl.uniform1f(shader.location(key),value);
        scalar("focal",Math.min(1.35,aspect*1.15));
        scalar("horizon",52);
        integer("pass",picking?2:0);
        integer("selected",selected);
        if(shader===sdf){
            integer("field",1);
            integer("serials",2);
            integer("matchCpk",1);
            scalar("bound",scene.bound());
        }else integer("exact",1);
        for(const group of groups){
            const divisor=shader===sdf?1:group.count;
            if(shader===sdf){
                gl.activeTexture(gl.TEXTURE1);
                gl.bindTexture(gl.TEXTURE_3D,group.field);
                gl.activeTexture(gl.TEXTURE2);
                gl.bindTexture(gl.TEXTURE_3D,group.serials);
                gl.activeTexture(gl.TEXTURE0);
            }else{
                integer("atomCount",group.count);
                integer("primaryCount",group.count);
                gl.bindTexture(gl.TEXTURE_2D,group.catalog);
            }
            for(const channel of [0,1]){
                gl.vertexAttribPointer(channel,4,gl.FLOAT,false,32,group.offset+16*channel);
                gl.vertexAttribDivisor(channel,divisor);
            }
            gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,group.copies*divisor);
        }
    }
    function render(picking=false){
        const {width,height}=canvas;
        gl.viewport(0,0,width,height);
        gl.clearColor(picking?0:.04,picking?0:.071,picking?0:.113,picking?0:1);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        const middle=width>>1;
        if(picking){
            gl.enable(gl.SCISSOR_TEST);
            gl.scissor(middle,height>>1,1,1);
            renderLayer(technique==="cpk"?cpk:sdf,true);
        }else if(technique==="split"){
            gl.enable(gl.SCISSOR_TEST);
            gl.scissor(0,0,middle,height);
            renderLayer(cpk,false);
            gl.scissor(middle,0,width-middle,height);
            renderLayer(sdf,false);
        }else renderLayer(technique==="cpk"?cpk:sdf,false);
        gl.disable(gl.SCISSOR_TEST);
    }
    function collect(){
        if(!timer)return;
        const disjoint=gl.getParameter(timer.GPU_DISJOINT_EXT);
        while(pending.length && (disjoint || gl.getQueryParameter(pending[0].query,gl.QUERY_RESULT_AVAILABLE))){
            const {query,row}=pending.shift();
            if(!disjoint)row.gpu=gl.getQueryParameter(query,gl.QUERY_RESULT)/1e6;
            gl.deleteQuery(query);
        }
    }
    function draw(matrix,poses,row){
        view=matrix;
        technique=row.technique;
        collect();
        gl.bufferSubData(gl.ARRAY_BUFFER,0,poses);
        const query=timer && pending.length<12?gl.createQuery():null;
        if(query)gl.beginQuery(timer.TIME_ELAPSED_EXT,query);
        optics.begin();
        render();
        optics.present();
        if(query){
            gl.endQuery(timer.TIME_ELAPSED_EXT);
            pending.push({query,row});
        }
    }
    function pick(){
        if(!view)return -1;
        render(true);
        const bytes=new Uint8Array(4);
        gl.readPixels(canvas.width>>1,canvas.height>>1,1,1,gl.RGBA,gl.UNSIGNED_BYTE,bytes);
        selected=new DataView(bytes.buffer).getUint32(0,true)||-1;
        render();
        return selected;
    }
    // Outside the timed trials, compare the same open pose without the HUD.
    function compareSurfaces(){
        const original=technique;
        const capture=mode=>{
            technique=mode;
            render();
            const pixels=new Uint8Array(canvas.width*canvas.height*4);
            gl.readPixels(0,0,canvas.width,canvas.height,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
            return pixels;
        };
        const reference=capture("cpk"),surface=capture("sdf");
        technique=original;
        render();
        let union=0,intersection=0,error=0;
        const visible=(pixels,i)=>pixels[i]!==10 || pixels[i+1]!==18 || pixels[i+2]!==29;
        for(let i=0;i<reference.length;i+=4){
            const left=visible(reference,i),right=visible(surface,i);
            if(!left && !right)continue;
            union++;
            if(left && right)intersection++;
            for(let channel=i;channel<i+3;channel++)error+=Math.abs(reference[channel]-surface[channel]);
        }
        return {overlap:100*intersection/union,meanError:error/(3*union)};
    }
    return {draw,pick,collect,compareSurfaces,clearSelection(){selected=-1;},atoms,residues,fieldBytes:baked.byteLength};
}
