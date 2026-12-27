import {worldSeed as seed,withWorldSeed} from "./world_seed.js";
import {translate, locale} from "./localization.js";
import {chromatinColors} from "./chromatin_colors.js";
import {ThermalComparison,comparisonTable,regions,fps,rms} from "./thermal_comparison.js";
import {liquidRenderer} from "./liquid_renderer.js";
import initialize,{Explorer,ChromatinArm} from "./pkg/living_in_a_cell.js";
import {compileProgram} from "./renderer.js";

const element=id=>document.getElementById(id);
const canvas=document.querySelector("canvas");
const status=document.querySelector("output");
async function start(){
    await initialize();
    const pdb=await (await fetch("structures/1KX5.pdb")).text();
    const input=element("worldSeed");
    input.value=seed;
    element("seedForm").onsubmit=event=>{
        event.preventDefault();
        location.assign(withWorldSeed(location.href,input.valueAsNumber));
    };
    const liveArm=new ChromatinArm(pdb,seed),liveCamera=new Explorer();
    const position=element("position");
    position.min=-liveArm.focus_index();
    position.max=liveArm.count()-1-liveArm.focus_index();
    position.value=0;
    let arm=liveArm,camera=liveCamera,comparison=null,latestReport;
    const dialog=document.querySelector("dialog");
    let paused=false,recent=[],lastHud=0;
    const enabled=()=>element("enabled").checked;
    const temperature=()=>Number(element("temperature").value);
    const gl=canvas.getContext("webgl2",{antialias:false});
    const shader=await compileProgram(gl,"chromatin");
    const liquid=await liquidRenderer(gl,arm);
    gl.useProgram(shader.program);
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.DITHER);
    const uniforms=Object.fromEntries(["softRelief","lamp","blockSize","focus","horizon","displayMode"]
        .map(key=>[key,gl.getUniformLocation(shader.program,key)]));
    gl.uniform1f(gl.getUniformLocation(shader.program,"focal"),1.35);
    gl.uniform1i(uniforms.focus,arm.focus_index());
    const blockSize=arm.block_size();
    gl.uniform1i(uniforms.blockSize,blockSize);
    gl.uniform1i(gl.getUniformLocation(shader.program,"thermalModes"),0);
    const template=arm.template();
    const colors=chromatinColors(gl,shader.program);
    const height=Math.ceil(template.length/1024);
    const padded=new Float32Array(height*1024);
    padded.set(template);
    const texture=gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,256,height,0,gl.RGBA,gl.FLOAT,padded);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    // Only upload displacement rows for blocks within the local solver.
    const motionTexture=gl.createTexture();
    gl.uniform1i(gl.getUniformLocation(shader.program,"atomicOffsets"),4);
    let capacity=0;
    function uploadMotion(data){
        gl.activeTexture(gl.TEXTURE4);
        gl.bindTexture(gl.TEXTURE_2D,motionTexture);
        const rows=data.length/(blockSize*4);
        if(!capacity || rows>capacity){
            capacity=Math.max(1,rows*2);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,blockSize,capacity,0,gl.RGBA,gl.FLOAT,null);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
        }
        if(rows)gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,blockSize,rows,gl.RGBA,gl.FLOAT,data);
        gl.activeTexture(gl.TEXTURE0);
    }
    const atomBuffer=gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER,atomBuffer);
    for(const [channel,size] of [4,4,4].entries()){
        gl.enableVertexAttribArray(channel);
        gl.vertexAttribPointer(channel,size,gl.FLOAT,false,48,channel*16);
        gl.vertexAttribDivisor(channel,blockSize);
    }
    const held=new Set();
    let blocks,horizon,dirty=true;
    const isolated=()=>!comparison && element("isolated").checked;
    const offset=()=>Number(element("position").value);
    const boost=()=>held.has("ShiftLeft")||held.has("ShiftRight");
    element("display").onchange=()=>{dirty=true;};
    const lighting=element("lighting");
    lighting.onchange=()=>{element("powerLabel").style.display=lighting.value==="camera"?"flex":"none";};
    lighting.onchange();
    function draw(){
        // Common inner and outer cone cosines for surfaces and fluid scattering.
        const lamp=[.965,.735,lighting.value==="camera"?Number(element("power").value)/100:0];
        const view=camera.world_view();
        if(dirty){
            horizon=arm.fog_horizon();
            const poses=arm.placements(camera,isolated(),canvas.width/canvas.height);
            const samples=arm.fiber_density(camera,isolated(),canvas.width/canvas.height,element("display").value==="1");
            liquid.updateFiber(view,samples);
            uploadMotion(arm.atomic_offsets());
            gl.bindBuffer(gl.ARRAY_BUFFER,atomBuffer);
            blocks=poses.length/12;
            gl.bufferData(gl.ARRAY_BUFFER,poses,gl.DYNAMIC_DRAW);
            dirty=false;
        }
        const {width,height}=canvas;
        if(blocks===0){
            liquid.finish(view,isolated(),true,lamp);
            return;
        }
        gl.bindFramebuffer(gl.FRAMEBUFFER,liquid.target);
        gl.viewport(0,0,width,height);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        shader.activate(view,width/height);
        colors.apply();
        gl.uniform1i(uniforms.softRelief,element("relief").value==="soft");
        gl.uniform3fv(uniforms.lamp,lamp);
        gl.uniform1i(uniforms.displayMode,Number(element("display").value));
        gl.uniform1f(uniforms.horizon,horizon);

        gl.bindTexture(gl.TEXTURE_2D,texture);
        if(blocks)gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,blocks*blockSize);
        liquid.finish(view,isolated(),false,lamp);
    }
    function station(distance){
        recent=[];
        element("linkerInfo").hidden=true;
        element("peeling").hidden=true;
        if(distance===0)arm.focus(camera,false);
        else arm.locate(camera,distance===13?offset():0,distance);
        element("number").textContent=arm.focus_index()+offset()+1;
        element("back").disabled=offset()===Number(position.min);
        element("next").disabled=offset()===Number(position.max);
        element("linker").disabled=element("next").disabled;
        camera.automatic_speed();
        camera.adjust_speed(0);
        dirty=true;
    }
    function moveIndex(value){
        element("position").value=value;
        element("isolated").checked=false;
        station(13);
    }
    const landmarks={
        pEnd:0,
        pArm:Math.floor(arm.centromere_index()/2),
        centromere:arm.centromere_index(),
        qArm:Math.floor((arm.centromere_index()+arm.count())/2),
        qEnd:arm.count()-1
    };
    for(const [name,index] of Object.entries(landmarks)){
        element(name).onclick=()=>moveIndex(index-arm.focus_index());
    }
    element("arm").onclick=()=>{element("isolated").checked=false;station(0);};
    element("loop").onclick=()=>{element("isolated").checked=false;element("position").value=0;station(24);};
    const spontaneous=()=>element("spontaneous").checked;
    const loadHistory=[];
    liveArm.set_spontaneous(spontaneous());
    let previousSelection;
    function showLocalExits(selected){
        const rows=arm.active_exits();
        const list=element("exitList");
        element("exitCount").textContent=rows.length/3;
        for(let i=0;i<rows.length;i+=3){
            const index=rows[i];
            let button=list.children[i/3];
            if(!button){
                button=document.createElement("button");
                button.className="exitRow";
                button.innerHTML='<b></b><span class="release"></span><span class="load"></span>';
                button.onclick=()=>{
                    arm.select_exit(Number(button.dataset.index));
                    loadHistory.length=0;
                    element("exitView").click();
                };
                list.append(button);
            }
            button.dataset.index=index;
            button.setAttribute("aria-pressed",String(index===selected));
            const [id,pairs,load]=button.children;
            id.textContent=index+1;
            pairs.textContent=Math.floor(rows[i+1]);
            load.textContent=rows[i+2].toFixed(2);
            pairs.style.setProperty("--amount",rows[i+1]/30*100+"%");
            load.style.setProperty("--amount",Math.min(1,rows[i+2])*100+"%");
        }
        while(list.children.length>rows.length/3)list.lastChild.remove();
        if(previousSelection!==selected && rows.length){
            const current=list.querySelector('[aria-pressed="true"]');
            if(current){
                list.scrollTop=current.getBoundingClientRect().top-list.getBoundingClientRect().top+list.scrollTop-(list.clientHeight-current.offsetHeight)/2;
                previousSelection=selected;
            }
        }
    }
    element("spontaneous").onchange=()=>{
        element("manualRelease").hidden=spontaneous();
        element("localExits").hidden=!spontaneous();
        if(spontaneous())arm.set_spontaneous(true);
        else releasePairs(Math.round(arm.breathing_metrics(camera)[4]));
    };
    element("exitView").onclick=()=>{
        const selected=arm.breathing_metrics(camera)[8];
        element("position").value=selected-arm.focus_index();
        element("number").textContent=selected+1;
        arm.locate_breathing(camera);
        camera.automatic_speed();
        camera.adjust_speed(0);
        dirty=true;
    };
    element("neighborView").onclick=()=>{
        arm.locate_neighbors(camera);
        camera.automatic_speed();
        camera.adjust_speed(0);
        dirty=true;
    };
    function releasePairs(count){
        element("release").value=count;
        element("releaseValue").textContent=count;
        arm.set_unwrapping(count);
    }
    element("release").oninput=event=>releasePairs(Number(event.target.value));
    element("rewrap").onclick=()=>releasePairs(0);
    element("unwrap").onclick=()=>releasePairs(30);
    element("breathing").onclick=()=>{
        element("position").value=0;
        element("display").value="0";
        element("isolated").checked=false;
        station(13);
        arm.select_exit(arm.focus_index());
        loadHistory.length=0;
        element("exitView").click();
        previousSelection=undefined;
        element("peeling").hidden=false;
        element("peeling").scrollIntoView({block:"nearest"});
    };
    element("linker").onclick=()=>{
        element("isolated").checked=false;
        station(13);
        arm.locate_linker(camera,offset());
        element("linkerInfo").hidden=false;
        camera.automatic_speed();
        camera.adjust_speed(0);
    };
    element("tail").onclick=()=>{
        element("isolated").checked=true;
        element("position").value=0;
        element("display").value="0";
        station(13);
        arm.locate_tail(camera);
        camera.automatic_speed();
        camera.adjust_speed(0);
    };
    element("run").onclick=()=>station(13);
    element("position").oninput=()=>moveIndex(offset());
    element("back").onclick=()=>moveIndex(offset()-1);
    element("next").onclick=()=>moveIndex(offset()+1);
    element("isolated").onchange=()=>{element("position").value=0;station(13);};
    element("exposed").onclick=()=>moveIndex(regions[0].offset);
    element("compactRegion").onclick=()=>moveIndex(regions[1].offset);
    element("count").textContent=arm.count().toLocaleString(locale);
    element("hide").onclick=()=>document.body.classList.toggle("compact");
    window.onresize=()=>{
        if(comparison)finish(false);
        dirty=true;
        const ratio=Math.min(devicePixelRatio,2);
        canvas.width=Math.round(innerWidth*ratio);
        canvas.height=Math.round(innerHeight*ratio);
        liquid.resize(canvas.width,canvas.height);
    };
    window.onkeydown=event=>{
        if(event.target===input)return;
        if(event.ctrlKey||event.altKey||event.metaKey||dialog.open)return;
        if(comparison){if(event.code==="Escape")finish(false);return;}
        if(event.code==="Space" || event.code==="KeyT"){
            event.preventDefault();
            if(!event.repeat)element(event.code==="Space"?"pause":"enabled").click();
            return;
        }
        if(event.code==="KeyC"){
            event.preventDefault();
            if(!event.repeat)colors.cycle(event.shiftKey?-1:1);
            return;
        }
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
        if(!comparison && !document.pointerLockElement)await canvas.requestPointerLock();
    };
    document.onmousemove=event=>{
        if(comparison || document.pointerLockElement!==canvas)return;
        camera.rotate(event.movementX,event.movementY);
        dirty=true;
    };
    canvas.onwheel=event=>{
        event.preventDefault();
        if(!comparison)camera.adjust_speed(-(event.deltaY||event.deltaX)*[1,16,innerHeight][event.deltaMode]/120);
    };
    const axis=(a,b)=>Number(held.has(a))-Number(held.has(b));
    element("temperature").oninput=()=>element("kelvin").textContent=temperature()+" K";
    function setPause(value){
        paused=value;
        element("pause").textContent=paused?translate("Resume · Space"):translate("Pause · Space");
    }
    element("pause").onclick=()=>setPause(!paused);
    element("enabled").onchange=()=>{
        if(!enabled())arm.reset_thermal();
        setPause(false);
        element("pause").disabled=!enabled();
        recent=[];
        dirty=true;
    };
    function testing(value){
        document.body.classList.toggle("testing",value);
        for(const control of document.querySelectorAll("#thermal input,#thermal select,#thermal button:not(#cancel),#hide"))control.disabled=value;
        element("pause").disabled=value||!enabled();
        element("compare").hidden=value;
        element("cancel").hidden=!value;
        held.clear();
        dirty=true;
        recent=[];
    }
    element("compare").onclick=()=>{
        comparison=new ThermalComparison(pdb,temperature(),seed);
        arm=comparison.arm;
        camera=comparison.camera;
        testing(true);
    };
    function finish(success){
        if(success){
            latestReport=comparison.report(canvas.width,canvas.height);
            element("report").innerHTML=comparisonTable(latestReport);
            dialog.showModal();
        }
        comparison.free();
        arm=liveArm;camera=liveCamera;
        comparison=null;
        element("progress").textContent="";
        testing(false);
    }
    document.onvisibilitychange=()=>{if(document.hidden && comparison)finish(false);};
    element("cancel").onclick=()=>finish(false);
    element("close").onclick=()=>dialog.close();
    element("export").onclick=()=>{
        const link=document.createElement("a");
        link.href=URL.createObjectURL(new Blob([JSON.stringify(latestReport)],{type:"application/json"}));
        link.download="living-in-a-cell-thermal.json";
        link.click();
        setTimeout(()=>URL.revokeObjectURL(link.href),10000);
    };
    function hud(row){
        const elapsed=recent.reduce((total,sample)=>total+sample.interval,0);
        element("fps").textContent=fps(recent).toFixed(1)+" FPS";
        const cost=recent.reduce((total,sample)=>total+sample.physicsMs,0)/recent.length;
        element("thermalCost").textContent=cost.toFixed(2)+" ms";
        element("atoms").textContent=arm.active_atoms().toLocaleString(locale);
        element("active").textContent=row.active;
        element("rms").textContent=rms(recent).toFixed(3)+" nm";
        element("trace").setAttribute("d",recent.map((sample,i)=>(i?"L":"M")+((120-recent.length+i)*1.74)+" "+(45-44*Math.min(1,sample.displacement))).join(" "));
        if(!comparison && !element("peeling").hidden){
            const [shift,bound,total,near,front,load,previous,next,selected]=arm.breathing_metrics(camera);
            element("exitId").textContent=selected+1;
            if(spontaneous())showLocalExits(selected);
            element("released").textContent=Math.floor(front)+" / 30";
            element("load").textContent=load.toFixed(2);
            element("neighbors").textContent=previous.toFixed(2)+" · "+next.toFixed(2)+" nm";
            if(near && !paused && (enabled() || !spontaneous())){
                loadHistory.push([front/30,load]);
                if(loadHistory.length>60)loadHistory.shift();
                for(const [index,id] of ["releaseTrace","loadTrace"].entries()){
                    const path=loadHistory.map((sample,i)=>(i?"L":"M")+((60-loadHistory.length+i)*3.5)+" "+(44-42*Math.min(1,sample[index])));
                    element(id).setAttribute("d",path.join(" "));
                }
            }
            element("contacts").textContent=bound+" / "+total;
            element("exitShift").textContent=shift.toFixed(2)+" nm";
            element("peelHint").textContent=!near?translate("Return to the exposed loop to resume."):paused?translate("Paused"):
                !spontaneous()?translate("Manual model. Both DNA strands stay paired."):
                !enabled()?translate("Press T to resume thermal motion."):
                translate("Illustrative model. Neighbor shifts include thermal noise.");
        }
        if(!comparison && !element("linkerInfo").hidden){
            const [pairs,twist,spacing]=arm.linker_metrics(offset());
            element("linkerPairs").textContent=pairs;
            element("linkerTwist").textContent=twist.toLocaleString(locale,{minimumFractionDigits:1,maximumFractionDigits:1})+"°";
            element("linkerSpacing").textContent=spacing.toLocaleString(locale,{minimumFractionDigits:3,maximumFractionDigits:3})+" nm";
        }
        const current=comparison?.trial.offset??offset();
        const region=current>=-65 && current<=66?translate("Loop"):translate("Compact");
        element("track").textContent="RMS · "+region;
        element("motionStatus").textContent=!row.enabled?translate("Physics off"):paused&&!comparison?translate("Paused"):!row.active?translate("Outside active range. Choose Loop or Compact."):translate("Center ")+(arm.focus_index()+current+1)+translate(" · last ")+(elapsed/1000).toFixed(1)+translate(" s · scale 0–1 nm");
        element("speed").textContent=camera.effective_speed(boost()).toFixed(2)+" nm/s · "+lighting.selectedOptions[0].text+" · L";
    }
    let previous=performance.now();
    function frame(time){
        requestAnimationFrame(frame);
        const interval=Math.max(.01,time-previous);
        previous=time;
        if(dialog.open)return;
        if(comparison){
            if(!comparison.next(interval)){finish(true);return;}
            if(comparison.index===-12)recent=[];
        }
        const start=performance.now();
        const seconds=Math.min(.05,interval/1000);
        if(comparison){
            comparison.move();
            dirty=true;
        }else if(held.size){
            camera.move_camera(axis("KeyD","KeyA"),axis("KeyE","KeyQ"),axis("KeyW","KeyS"),seconds,boost());
            dirty=true;
        }
        const running=comparison?.trial.enabled??enabled();
        const step=comparison?(comparison.index<0?0:1/60):seconds*Number(element("rate").value);
        const simulate=running && (comparison || !paused);
        const before=performance.now();
        if(!comparison && !paused && arm.advance_unwrapping(camera,step,running))dirty=true;
        if(simulate && arm.advance_thermal(camera,step,temperature()))dirty=true;
        const physicsMs=simulate?performance.now()-before:0;
        draw();
        const row={interval,physicsMs,cpuMs:performance.now()-start,enabled:running,
            displacement:arm.displacement(comparison?.trial.offset??offset()),active:simulate?arm.active_cores():0};
        if(comparison){
            comparison.record(row);
            element("progress").textContent=comparison.progress();
        }
        recent.push(row);
        if(recent.length>120)recent.shift();
        if(time-lastHud>170 && recent.length>1){hud(row);lastHud=time;}
    }
    function openRegion(){
        if(comparison)finish(false);
        if(Object.hasOwn(landmarks,location.hash.slice(1)))element(location.hash.slice(1)).click();
        else if(location.hash==="#breathing")element("breathing").click();
        else if(location.hash==="#linker")element("linker").click();
        else if(["#tail","#cola"].includes(location.hash))element("tail").click();
        else if(["#loop","#bucle"].includes(location.hash))moveIndex(regions[0].offset);
        else if(["#compact","#compacta"].includes(location.hash))moveIndex(regions[1].offset);
        else station(0);
    }
    window.onhashchange=openRegion;
    window.onresize();
    openRegion();
    status.hidden=true;
    requestAnimationFrame(frame);
}
start().catch(error=>{status.textContent=String(error);console.error(error);});
