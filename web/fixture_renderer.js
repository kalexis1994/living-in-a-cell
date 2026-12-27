import {translate} from "./localization.js";
import {cameraLens,compileProgram} from "./renderer.js";
import {molecularRenderer} from "./molecular_field_renderer.js";

export async function fixtureRenderer(canvas,template) {
    const gl=canvas.getContext("webgl2",{antialias:false,alpha:true});
    if (!gl) throw Error(translate("The lab requires WebGL2"));
    const shader=await compileProgram(gl,"fixture");
    gl.useProgram(shader.program);
    const optics=await cameraLens(gl);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.DITHER);
    const uniform=name=>gl.getUniformLocation(shader.program,name);
    const countLocation=uniform("atomCount"), focalLocation=uniform("focal");
    const passLocation=uniform("pass"), selection=uniform("selected");
    const techniqueLocation=uniform("technique"), splitLocation=uniform("splitX");
    const techniqueIds={analytic:0,raymarch:1,split:2};
    let technique="analytic";
    gl.bindTexture(gl.TEXTURE_2D,gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,2,template.length/8,0,gl.RGBA,gl.FLOAT,template);
    const stride=40, bufferBytes=512*4*stride;
    const molecular=await molecularRenderer(gl,template,stride);
    let fogRange;
    const firstRow=uniform("firstRow"), dnaCount=uniform("dnaCount");
    const nearestCopy=uniform("nearestCopy"), exact=uniform("exact"), horizon=uniform("horizon");
    const primaryCount=uniform("primaryCount"),nextRow=uniform("nextRow"),nextDna=uniform("nextDna");
    const levels=[[486,80],[128,16],[32,4],[8,1]];
    gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER,bufferBytes,gl.DYNAMIC_DRAW);
    for (const channel of [0,1,2]){
        gl.enableVertexAttribArray(channel);
        
    }
    const info=gl.getExtension("WEBGL_debug_renderer_info");
    const adapter=gl.getParameter(info?info.UNMASKED_RENDERER_WEBGL:gl.RENDERER);
    const timer=gl.getExtension("EXT_disjoint_timer_query_webgl2");
    const pending=[];
    let previous=null, includeWater, view, focal, selected=-1;
    let batches=[], stats;
    function upload(data,water,range){
        fogRange=range;
        gl.useProgram(shader.program);
        gl.uniform1f(horizon,range);
        if(previous && includeWater===water && previous.length===data.length && data.every((value,i)=>value===previous[i]))return 0;
        previous=data;
        includeWater=water;
        batches=[];
        let first=0,offset=0,submitted=0,atoms=0;
        const copies=[];
        for(const [level,[dna,oxygen]] of levels.entries()){
            let end=first;
            while(data[end*10+9]===level)end++;
            const primary=dna+(water?oxygen:0);
            const [coarse,solvent]=levels[level+1]??[0,0];
            const count=primary+coarse+(water?solvent:0);
            copies.push(end-first);
            if(end>first)batches.push({first,instances:end-first,offset,dna,count,primary,coarse,parent:offset+dna+oxygen});
            submitted+=(end-first)*count;
            if(level===0)atoms=(end-first)*primary;
            offset+=dna+oxygen;
            first=end;
        }
        stats={submitted,atoms,copies,drawCalls:batches.length};
        gl.bufferSubData(gl.ARRAY_BUFFER,0,data);
        return data.byteLength;
    }
    function drawBatch({first,instances,offset,dna,count,primary=count,coarse=0,parent=0}){
        gl.uniform1i(primaryCount,primary);
        gl.uniform1i(nextRow,parent);
        gl.uniform1i(nextDna,coarse);
        gl.uniform1i(firstRow,offset);
        gl.uniform1i(dnaCount,dna);
        gl.uniform1i(countLocation,count);
        for(const channel of [0,1,2]){
            gl.vertexAttribPointer(channel,channel===2?1:4,gl.FLOAT,false,stride,first*stride+16*channel);
            gl.vertexAttribDivisor(channel,count);
        }
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,instances*count);
    }

    function render(pass,width,height){
        gl.viewport(0,0,width,height);
        gl.clearColor(pass?0:.04,pass?0:.071,pass?0:.113,pass?0:1);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        shader.activate(view,canvas.width/canvas.height);
        gl.uniform1i(selection,selected);
        gl.uniform1i(passLocation,pass);
        gl.uniform1i(techniqueLocation,techniqueIds[technique]);
        gl.uniform1f(splitLocation,width*.42);
        gl.uniform1f(focalLocation,focal);
        gl.uniform1i(nearestCopy,previous[3]??-1);
        gl.uniform1i(exact,pass===2);
        const split=technique==="split";
        const boundary=Math.round(width*.58);
        if(technique==="molecular" || split){
            gl.enable(gl.SCISSOR_TEST);
            if(pass===2)gl.scissor(width>>1,height>>1,1,1);
            else gl.scissor(split?boundary:0,0,split?width-boundary:width,height);
            if(!split || pass!==2){
                molecular.draw({water:includeWater,view,aspect:canvas.width/canvas.height,focal,pass,selected,
                    nearestCopy:previous[3]??-1,range:fogRange,count:previous.length/10});
            }
            gl.disable(gl.SCISSOR_TEST);
            if(!split)return;
            gl.useProgram(shader.program);
        }
        if(pass===2){
            // Only an explicit click resolves the original PDB geometry at every distance.
            gl.enable(gl.SCISSOR_TEST);
            gl.scissor(width>>1,height>>1,1,1);
            drawBatch({first:0,instances:previous.length/10,offset:0,dna:486,count:includeWater?566:486});
            gl.disable(gl.SCISSOR_TEST);
        }else{
            if(split){
                gl.enable(gl.SCISSOR_TEST);
                gl.scissor(0,0,boundary,height);
            }
            for(const batch of batches)drawBatch(batch);
            if(split)gl.disable(gl.SCISSOR_TEST);
        }
    }
    function draw(matrix,lens,record){
        view=matrix;focal=lens;
        technique=record.technique??"analytic";
        record.molecules=previous.length/10;
        if(technique==="molecular" || technique==="split"){
            molecular.prepare(includeWater);
            record.volumes=record.molecules;
            if(technique==="molecular"){
                record.submitted=0;
                record.atoms=0;
                record.drawCalls=1;
            }else record.drawCalls=stats.drawCalls+1;
        }else record.volumes=0;
        if(timer){
            if(gl.getParameter(timer.GPU_DISJOINT_EXT)){
                for(const entry of pending)gl.deleteQuery(entry.query);
                pending.length=0;
            }
            while(pending.length && gl.getQueryParameter(pending[0].query,gl.QUERY_RESULT_AVAILABLE)){
                const item=pending.shift();
                item.record.gpu=gl.getQueryParameter(item.query,gl.QUERY_RESULT)/1e6;
                gl.deleteQuery(item.query);
            }
        }
        const query=timer && pending.length<12?gl.createQuery():null;
        if(query)gl.beginQuery(timer.TIME_ELAPSED_EXT,query);
        optics.begin();
        render(0,canvas.width,canvas.height);
        optics.present();
        if(query){
            gl.endQuery(timer.TIME_ELAPSED_EXT);
            pending.push({query,record});
        }
    }
    // Synchronous pixel reads are reserved for explicit diagnostics outside timed frames.
    function coverage(){
        const width=Math.min(256,canvas.width);
        const height=Math.min(canvas.height,Math.round(width*canvas.height/canvas.width));
        render(1,width,height);
        const pixels=new Uint8Array(width*height*4);
        gl.readPixels(0,0,width,height,gl.RGBA,gl.UNSIGNED_BYTE,pixels);
        const counts=[0,0,0];
        for(let i=0;i<pixels.length;i+=4) for(let channel=0;channel<3;channel++)counts[channel]+=pixels[i+channel]/255;
        render(0,canvas.width,canvas.height);
        return counts.map(count=>100*count/(width*height));
    }
    function pick(){
        const bytes=new Uint8Array(4);
        render(2,canvas.width,canvas.height);
        gl.readPixels(canvas.width>>1,canvas.height>>1,1,1,gl.RGBA,gl.UNSIGNED_BYTE,bytes);
        selected=new DataView(bytes.buffer).getUint32(0,true)||-1;
        render(0,canvas.width,canvas.height);
        return selected;
    }
    return {adapter,get stats(){return stats;},upload,draw,coverage,pick,fieldStats:molecular.stats,
        get bytes(){return bufferBytes+template.byteLength+molecular.bytes;},
        reset(){previous=null;selected=-1;}};
}



