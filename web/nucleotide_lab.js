import "./world_seed.js";
import {translate, localizeIdentity} from "./localization.js";
import initialize,{Explorer,NucleotideScene} from "./pkg/living_in_a_cell.js";
import {nucleotideRenderer} from "./nucleotide_renderer.js";
import {percentile} from "./lab_metrics.js";

const element=id=>document.getElementById(id);
const canvas=document.querySelector("canvas");
const dialog=document.querySelector("dialog");
const names={cpk:translate("Impostors"),sdf:translate("Nucleotide SDF"),split:translate("Split view")};
const milliseconds=value=>value===null?translate("N/A"):value.toFixed(2)+" ms";
const fps=rows=>1000*rows.length/rows.reduce((sum,row)=>sum+row.interval,0);
const sequence=["cpk","sdf","sdf","cpk"];
const frames=180;

function cycle(time){
    const phase=time%6;
    return {site:Math.round(42+14*Math.min(1,phase/4.4)),drive:phase<4.4};
}
function results(rows,comparison){
    const body=["cpk","sdf"].map(id=>{
        const samples=rows.filter(row=>row.technique===id);
        return "<tr>"+[names[id],fps(samples).toFixed(1),milliseconds(percentile(samples,"gpu")),
            milliseconds(percentile(samples,"interval",.95)),milliseconds(percentile(samples,"cpu"))]
            .map(value=>"<td>"+value+"</td>").join("")+"</tr>";
    }).join("");
    return "<p>"+canvas.width+" × "+canvas.height+(translate(" · Two 180-frame cycles per technique with fixed camera and 1/30 s steps.")+"</p>")+
        ("<table><tr><th>"+translate("Technique")+"</th><th>FPS</th><th>"+translate("Median GPU")+"</th><th>"+translate("Frame p95")+"</th><th>"+translate("Physics and poses")+"</th></tr>")+body+"</table>"+
        ("<h3>"+translate("Open helix match")+"</h3><p>"+translate("Silhouette intersection over union of "))+comparison.overlap.toFixed(2)+translate(" %. Mean absolute difference of ")+comparison.meanError.toFixed(2)+(translate(" / 255 per RGB channel across molecule pixels.")+"</p>")+
        ("<p>"+translate("Fields load before measurement. Visual comparison is timed separately. Refresh rate may cap FPS. GPU shows N/A if no timer is available.")+"</p>");
}
async function start(){
    await initialize();
    const scene=new NucleotideScene(),world=new Explorer();
    const renderer=await nucleotideRenderer(canvas,scene);
    const held=new Set();
    let run=null,paused=false,elapsed=2.2,previous=performance.now(),recent=[],lastHud=0;
    const selectedTechnique=()=>element("technique").value;
    const manualSite=()=>Number(element("site").value)-1;
    function reset(){
        world.focus_pair(manualSite(),7,false);
        world.automatic_speed();
        world.adjust_speed(0);
    }
    function techniqueChanged(){
        element("split").hidden=!!run || selectedTechnique()!=="split";
        recent=[];
        lastHud=0;
    }
    function resize(){
        if(run)finish(false);
        const ratio=Math.min(2,devicePixelRatio);
        canvas.width=Math.round(innerWidth*ratio);
        canvas.height=Math.round(innerHeight*ratio);
    }
    function pause(){
        paused=!paused;
        element("pause").textContent=paused?translate("Resume · Space"):translate("Pause · Space");
    }
    function finish(success){
        run.scene?.free();
        run.world.free();
        if(success){
            element("report").innerHTML=results(run.rows,run.comparison);
            dialog.showModal();
        }
        run=null;
        element("progress").textContent="";
        element("controls").disabled=false;
        element("stop").hidden=true;
        techniqueChanged();
    }
    element("run").onclick=()=>{
        held.clear();
        renderer.clearSelection();
        element("identity").textContent="";
        run={world:new Explorer(),scene:null,round:0,index:-1,rows:[]};
        run.world.frame_dna(7,false);
        element("controls").disabled=true;
        element("stop").hidden=false;
        document.body.classList.remove("compact");
        techniqueChanged();
    };
    element("stop").onclick=()=>finish(false);
    element("close").onclick=()=>dialog.close();
    element("technique").onchange=techniqueChanged;
    element("site").oninput=()=>{
        element("motion").value="hold";
        if(paused)pause();
    };
    element("motion").onchange=()=>{if(paused)pause();};
    element("reset").onclick=reset;
    element("hide").onclick=()=>document.body.classList.toggle("compact");
    element("pause").onclick=pause;
    element("memory").textContent=(renderer.fieldBytes/1048576).toFixed(1)+" MiB";
    window.onresize=resize;
    window.onblur=()=>held.clear();
    document.onvisibilitychange=()=>{if(document.hidden && run)finish(false);};
    document.onpointerlockchange=()=>held.clear();
    window.onkeydown=event=>{
        if(dialog.open || event.ctrlKey || event.metaKey || event.altKey)return;
        if(run){if(event.code==="Escape")finish(false);return;}
        if(event.code==="Space")event.preventDefault();
        if(event.repeat)return;
        held.add(event.code);
        if(event.code==="Space")pause();
        if(event.code==="KeyR")reset();
        if(event.code==="KeyH")element("hide").click();
        if(event.code==="KeyT"){
            element("technique").value=selectedTechnique()==="sdf"?"cpk":"sdf";
            techniqueChanged();
        }
    };
    window.onkeyup=event=>held.delete(event.code);
    canvas.onclick=async()=>{
        if(run)return;
        if(!document.pointerLockElement){await canvas.requestPointerLock();return;}
        const key=renderer.pick();
        element("identity").textContent=key<0?"":localizeIdentity(scene.describe(key)).split("\n").slice(0,2).join(" · ");
    };
    document.onmousemove=event=>{
        if(!run && document.pointerLockElement===canvas)world.rotate(event.movementX,event.movementY);
    };
    canvas.onwheel=event=>{
        event.preventDefault();
        if(!run)world.adjust_speed(-(event.deltaY||event.deltaX)*[1,16,innerHeight][event.deltaMode]/120);
    };
    const axis=(a,b)=>Number(held.has(a))-Number(held.has(b));
    const boost=()=>held.has("ShiftLeft")||held.has("ShiftRight");
    function draw(model,camera,technique,step,target,interval){
        const start=performance.now();
        if(step>0)model.tick(step,target.site,target.drive,camera);
        const poses=model.poses(camera);
        const row={interval,technique,cpu:performance.now()-start,angle:model.twist(target.site),...target};
        renderer.draw(camera.world_view(),poses,row);
        return row;
    }
    function benchmark(interval){
        if(run.index>0)run.rows.at(-1).interval=interval;
        if(run.round===0 && run.index===frames){
            // Recreate an open pose between trials, before the next warm-up.
            for(let i=0;i<30;i++)run.scene.tick(1/30,49,true,run.world);
            renderer.draw(run.world.world_view(),run.scene.poses(run.world),{technique:"cpk"});
            run.comparison=renderer.compareSurfaces();
        }
        if(run.index===frames){
            run.index=-1;
            if(++run.round===sequence.length){renderer.collect();finish(true);return null;}
        }
        if(run.index===-1){
            run.scene?.free();
            run.scene=new NucleotideScene();
            recent=[];
        }
        const step=run.index++;
        const row=draw(run.scene,run.world,sequence[run.round],step<0?0:1/30,cycle(Math.max(0,step)/30),interval);
        if(step>=0)run.rows.push(row);
        element("progress").textContent=translate("Trial ")+(run.round+1)+" / 4 · "+run.index+" / "+frames;
        return row;
    }
    function navigate(interval){
        const dt=Math.min(interval/1000,.06);
        world.move_camera(axis("KeyD","KeyA"),axis("KeyE","KeyQ"),axis("KeyW","KeyS"),dt,boost());
        if(!paused && !scene.suspended())elapsed+=dt;
        const mode=element("motion").value;
        const target=mode==="auto"?cycle(elapsed):{site:manualSite(),drive:mode==="hold"};
        if(mode==="auto")element("site").value=target.site+1;
        return draw(scene,world,selectedTechnique(),paused?0:dt,target,interval);
    }
    function frame(time){
        const interval=Math.max(.01,time-previous);
        previous=time;
        if(!dialog.open){
            const row=run?benchmark(interval):navigate(interval);
            if(row){
                recent.push(row);
                if(recent.length>120)recent.shift();
                if(time-lastHud>150){
                    lastHud=time;
                    element("fps").textContent=fps(recent).toFixed(1)+" FPS";
                    element("gpu").textContent=milliseconds(percentile(recent,"gpu"));
                    element("p95").textContent=milliseconds(percentile(recent,"interval",.95));
                    element("cpu").textContent=milliseconds(percentile(recent,"cpu"));
                    element("geometry").textContent=row.technique==="cpk"?renderer.atoms+translate(" atoms"):row.technique==="sdf"?renderer.residues+" SDF":translate("Mixed");
                    element("angle").textContent=row.angle.toFixed(1)+"°";
                    element("pair").textContent=row.site+1;
                    element("state").textContent=!run && paused?translate("Paused"):!run && scene.suspended()?translate("Physics suspended by distance"):row.drive?translate("Local opening"):translate("Closing and recovery");
                    element("speed").textContent=names[row.technique]+" · "+world.effective_speed(boost()).toFixed(2)+" nm/s · "+canvas.width+" × "+canvas.height;
                }
            }
        }
        requestAnimationFrame(frame);
    }
    resize();reset();techniqueChanged();
    document.querySelector("output").hidden=true;
    requestAnimationFrame(frame);
}
start().catch(error=>{document.querySelector("output").textContent=String(error);console.error(error);});
