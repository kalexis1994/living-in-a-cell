import {liquidRenderer} from "./liquid_renderer.js";
import initialize,{Explorer,ChromatinArm} from "./pkg/living_in_a_cell.js";
import {compileProgram} from "./renderer.js";

const element=id=>document.getElementById(id);
const canvas=document.querySelector("canvas");
const status=document.querySelector("output");
async function start(){
    await initialize();
    const arm=new ChromatinArm(await (await fetch("structures/1KX5.pdb")).text());
    const camera=new Explorer();
    const gl=canvas.getContext("webgl2",{antialias:false});
    const shader=await compileProgram(gl,"chromatin");
    const liquid=await liquidRenderer(gl,arm);
    gl.useProgram(shader.program);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.DITHER);
    const uniforms=Object.fromEntries(["lamp","blockSize","focus","horizon","picking","displayMode"]
        .map(key=>[key,gl.getUniformLocation(shader.program,key)]));
    gl.uniform1i(uniforms.focus,arm.focus_index());
    const blockSize=arm.block_size();
    gl.uniform1i(uniforms.blockSize,blockSize);
    const template=arm.template();
    const height=Math.ceil(template.length/1024);
    const padded=new Float32Array(height*1024);
    padded.set(template);
    const texture=gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,256,height,0,gl.RGBA,gl.FLOAT,padded);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    const atomBuffer=gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER,atomBuffer);
    for(const [channel,size] of [4,4,2].entries()){
        gl.enableVertexAttribArray(channel);
        gl.vertexAttribPointer(channel,size,gl.FLOAT,false,40,channel*16);
        gl.vertexAttribDivisor(channel,blockSize);
    }
    const held=new Set();
    let blocks,horizon,dirty=true;
    const isolated=()=>element("isolated").checked;
    const offset=()=>Number(element("position").value);
    const boost=()=>held.has("ShiftLeft")||held.has("ShiftRight");
    element("display").onchange=()=>{dirty=true;};
    const lighting=element("lighting");
    lighting.onchange=()=>{element("powerLabel").style.display=lighting.value==="camera"?"flex":"none";};
    lighting.onchange();
    function draw(picking=false){
        // Common inner and outer cone cosines for surfaces and fluid scattering.
        const lamp=[.965,.735,lighting.value==="camera"?Number(element("power").value)/100:0];
        const view=camera.world_view();
        if(dirty){
            horizon=arm.fog_horizon();
            const poses=arm.placements(camera,isolated(),canvas.width/canvas.height);
            const samples=arm.fiber_density(camera,isolated(),canvas.width/canvas.height,element("display").value==="1");
            liquid.updateFiber(view,samples);
            gl.bindBuffer(gl.ARRAY_BUFFER,atomBuffer);
            blocks=poses.length/10;
            gl.bufferData(gl.ARRAY_BUFFER,poses,gl.DYNAMIC_DRAW);
            dirty=false;
        }
        const {width,height}=canvas;
        if(!picking && blocks===0){
            liquid.finish(view,isolated(),true,lamp);
            return;
        }
        gl.bindFramebuffer(gl.FRAMEBUFFER,picking?null:liquid.target);
        gl.viewport(0,0,width,height);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        shader.activate(view,width/height);
        gl.uniform3fv(uniforms.lamp,lamp);
        gl.uniform1i(uniforms.picking,picking);
        gl.uniform1i(uniforms.displayMode,Number(element("display").value));
        gl.uniform1f(uniforms.horizon,horizon);
        if(picking){
            gl.enable(gl.SCISSOR_TEST);
            gl.scissor(width>>1,height>>1,1,1);
        }
        gl.bindTexture(gl.TEXTURE_2D,texture);
        if(blocks)gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,blocks*blockSize);
        gl.disable(gl.SCISSOR_TEST);
        if(!picking)liquid.finish(view,isolated(),false,lamp);
    }
    function station(distance){
        if(distance===0)arm.focus(camera,false);
        else arm.locate(camera,distance===13?offset():0,distance);
        element("number").textContent=arm.focus_index()+offset()+1;
        element("identity").textContent="";
        camera.automatic_speed();
        camera.adjust_speed(0);
        dirty=true;
    }
    function moveIndex(value){
        element("position").value=value;
        element("isolated").checked=false;
        station(13);
    }
    element("arm").onclick=()=>{element("isolated").checked=false;station(0);};
    element("loop").onclick=()=>{element("isolated").checked=false;element("position").value=0;station(24);};
    element("run").onclick=()=>station(13);
    element("position").oninput=()=>moveIndex(offset());
    element("back").onclick=()=>moveIndex(offset()-1);
    element("next").onclick=()=>moveIndex(offset()+1);
    element("isolated").onchange=()=>{element("position").value=0;station(13);};
    element("count").textContent=arm.count().toLocaleString("es-ES");
    element("hide").onclick=()=>document.body.classList.toggle("compact");
    window.onresize=()=>{
        dirty=true;
        const ratio=Math.min(devicePixelRatio,2);
        canvas.width=Math.round(innerWidth*ratio);
        canvas.height=Math.round(innerHeight*ratio);
        liquid.resize(canvas.width,canvas.height);
    };
    window.onkeydown=event=>{
        if(event.ctrlKey||event.altKey||event.metaKey)return;
        if(event.code==="KeyL"){
            event.preventDefault();
            if(!event.repeat){
                lighting.value=lighting.value==="camera"?"ambient":"camera";
                lighting.onchange();
            }
            return;
        }
        held.add(event.code);
        if(!event.repeat && event.code==="KeyH")element("hide").click();
    };
    window.onkeyup=event=>held.delete(event.code);
    document.onpointerlockchange=window.onblur=()=>held.clear();
    canvas.onclick=async()=>{
        if(!document.pointerLockElement){await canvas.requestPointerLock();return;}
        draw(true);
        const bytes=new Uint8Array(4);
        gl.readPixels(canvas.width>>1,canvas.height>>1,1,1,gl.RGBA,gl.UNSIGNED_BYTE,bytes);
        const key=new DataView(bytes.buffer).getUint32(0,true);
        const index=key%32768;
        element("identity").textContent=key?"Nucleosoma "+Math.floor(key/32768)+(index?" · "+arm.describe(index-1):""):"";
        draw();
    };
    document.onmousemove=event=>{
        if(document.pointerLockElement===canvas){
            camera.rotate(event.movementX,event.movementY);
            dirty=true;
        }
    };
    canvas.onwheel=event=>{
        event.preventDefault();
        camera.adjust_speed(-event.deltaY*[1,16,innerHeight][event.deltaMode]/120);
    };
    const axis=(a,b)=>Number(held.has(a))-Number(held.has(b));
    let previous=performance.now();
    function frame(time){
        if(held.size){
            camera.move_camera(axis("KeyD","KeyA"),axis("KeyE","KeyQ"),axis("KeyW","KeyS"),Math.min(.06,(time-previous)/1000),boost());
            dirty=true;
        }
        previous=time;
        draw();
        const speed=camera.effective_speed(boost()).toFixed(2)+" nm/s · "+lighting.selectedOptions[0].text+" · L";
        if(element("speed").textContent!==speed)element("speed").textContent=speed;
        requestAnimationFrame(frame);
    }
    window.onresize();
    station(0);
    status.hidden=true;
    requestAnimationFrame(frame);
}
start().catch(error=>{status.textContent=String(error);console.error(error);});







