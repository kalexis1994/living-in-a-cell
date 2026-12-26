import initialize,{Explorer,detail_catalog,DnaStructure,ProceduralGrid} from "./pkg/living_in_a_cell.js";
import {fixtureRenderer} from "./fixture_renderer.js";
import {summarize,percentile,report} from "./lab_metrics.js";

const element=id=>document.getElementById(id);
const number=new Intl.NumberFormat("es-ES");
const now=()=>performance.now();
const sides=[8,16,32], seed=17, frames=72;
const techniques=["analytic","raymarch","molecular"];
const repetitions=3, totalTrials=sides.length*techniques.length*repetitions;
const techniqueName=id=>element("technique").querySelector('[value="'+id+'"]').textContent;
const labels={submitted:"Esferas enviadas",volumes:"Volúmenes SDF",lod:"Copias LOD 0–3",cached:"ADN residente¹",regions:"Regiones / 512",evicted:"Expulsiones",interval:"p95 del cuadro",generate:"Generar",plan:"Localizar",select:"Seleccionar",upload:"Transferir",draw:"Enviar dibujo",gpu:"GPU",memory:"Datos de regiones",gpuBytes:"Buffers + textura"};
const descriptions={implicit:"Plantilla 1BNA de 486 átomos. Cuatro copias por región de 16 nm.",water:"En cian, los 80 oxígenos de agua de 1BNA por copia. No simula el solvente completo.",isolated:"Solo la copia más cercana dentro del campo visual."};
const canvas=document.querySelector("canvas");
const status=document.querySelector("output");
const dialog=document.querySelector("dialog");
const option=id=>element(id).value;
const value=id=>Number(option(id));
function dimensions(){
    const ratio=Math.min(devicePixelRatio,2);
    canvas.width=Math.round(innerWidth*ratio);
    canvas.height=Math.round(innerHeight*ratio);
}
async function start(){
    const wasm=await initialize();
    const response=await fetch("structures/1BNA.pdb");
    if(!response.ok)throw Error("Falta la plantilla 1BNA");
    const pdb=await response.text();
    const template=DnaStructure.load_fixture(pdb);
    const dna=new DnaStructure(pdb);
    const serials=Array.from({length:566},(_,i)=>template[i*8+7]);
    const renderer=await fixtureRenderer(canvas,detail_catalog(template));
    const world=new Explorer();
    let grid,run,lastReport;
    let recent=[],previous=now(),lastHud=0;
    const held=new Set();
    dimensions();
    const focal=()=>Math.min(1.35,canvas.width/canvas.height*1.15);
    const speed=()=>world.effective_speed(held.has("ShiftLeft")||held.has("ShiftRight"));
    function reset(){
        grid.route(world,0);
        world.automatic_speed();
        world.adjust_speed(0);
        held.clear();
        renderer.reset();
        element("identity").textContent="";
    }
    function resizeGrid(side){
        grid?.free();
        grid=new ProceduralGrid(side,seed);
        grid.constrain(world);
        element("population").textContent=number.format(grid.potential());
        recent=[];
        renderer.reset();
        element("identity").textContent="";
    }
    resizeGrid(value("volume"));
    reset();
    element("volume").onchange=()=>resizeGrid(value("volume"));
    element("reset").onclick=reset;
    element("mode").onchange=()=>{
        element("description").textContent=descriptions[option("mode")];
        renderer.reset();element("identity").textContent="";
    };
    element("mode").onchange();
    function updateTechnique(){
        element("split").hidden=option("technique")!=="split" || !!run;
        recent=[];
        lastHud=0;
    }
    element("technique").onchange=updateTechnique;
    updateTechnique();
    element("device").textContent="¹ Copias lógicas con plantilla compartida · "+renderer.adapter;
    element("metrics").innerHTML=Object.entries(labels).map(([id,name])=>"<div><dt>"+name+"</dt><dd id='metric-"+id+"'>—</dd></div>").join("");
    const toggle=()=>document.body.classList.toggle("compact");
    element("hide").onclick=toggle;
    window.onresize=()=>{if(run)finish(false);dimensions();};
    window.onkeydown=event=>{
        if(event.altKey||event.metaKey||event.ctrlKey||dialog.open)return;
        if(event.code==="Escape"&&run)finish(false);
        if(run)return;
        if(event.code==="KeyT"){
            event.preventDefault();
            if(!event.repeat){
                element("technique").value=techniques[(techniques.indexOf(option("technique"))+1)%techniques.length];
                updateTechnique();
            }
            return;
        }
        held.add(event.code);
        if(!event.repeat && event.code==="KeyR")reset();
        if(!event.repeat && event.code==="KeyH")toggle();
    };
    window.onkeyup=event=>held.delete(event.code);
    window.onblur=()=>held.clear();
    document.onvisibilitychange=()=>{if(document.hidden && run)finish(false);};
    document.onpointerlockchange=()=>{
        held.clear();
        element("hint").textContent=document.pointerLockElement?
            "Clic para identificar · H oculta paneles · R reinicia · Esc libera el ratón":
            "Clic para volar · WASD + Q/E · Rueda para velocidad · Shift ×3 · Esc libera el ratón";
    };
    canvas.onclick=async()=>{
        if(run||!recent.length)return;
        if(!document.pointerLockElement){
            try{await canvas.requestPointerLock();}catch{element("hint").textContent="Haz clic de nuevo para activar el ratón.";}
            return;
        }
        const key=renderer.pick();
        const index=serials.indexOf(key%1024);
        const name=index<486 && index>=0?dna.describe(index).split("\n").slice(0,2).join(" · "):"Oxígeno de agua";
        element("identity").textContent=key<0?"":"Semilla "+seed+" · Copia "+Math.floor(key/1024)+" · "+name+" · Serie "+key%1024;
    };
    document.onmousemove=event=>{
        if(document.pointerLockElement===canvas && !run)world.rotate(event.movementX,event.movementY);
    };
    canvas.onwheel=event=>{
        event.preventDefault();
        if(!run)world.adjust_speed(-(event.deltaY||event.deltaX)*[1,16,innerHeight][event.deltaMode]/120);
    };
    const axis=(positive,negative)=>Number(held.has(positive))-Number(held.has(negative));
    function render(mode,budget,interval,technique=run?.technique??option("technique")){
        const water=mode==="water";
        const aspect=canvas.width/canvas.height;
        const lens=focal();
        const view=world.world_view();
        const start=now();
        grid.set_focal_pixels(canvas.height*lens/2);
        grid.plan(world,aspect,lens);
        const planned=now();
        grid.materialize();
        const generated=now();
        const data=grid.select(world,aspect,lens,budget,water,mode==="isolated");
        const selected=now();
        const bytes=renderer.upload(data,water,grid.fog_horizon());
        const uploaded=now();
        const row={technique,interval,plan:planned-start,generate:generated-planned,select:selected-generated,upload:uploaded-selected,bytes,
            ...renderer.stats,cached:grid.resident()*1944,regions:grid.resident(),evicted:grid.evictions(),
            payload:grid.region_bytes(),generated:grid.generated(),wasm:wasm.memory.buffer.byteLength};
        const drawStart=now();
        renderer.draw(view,lens,row);
        row.draw=now()-drawStart;
        row.cpu=now()-start;
        return row;
    }
    function hud(row){
        const elapsed=recent.reduce((total,sample)=>total+sample.interval,0);
        element("fps").textContent=(recent.length*1000/elapsed).toFixed(1)+" FPS";
        element("graph").setAttribute("d",recent.slice(-100).map((sample,i)=>(i?"L":"M")+i*2.08+" "+(37-Math.min(36,sample.interval*.45))).join(" "));
        const metric=(id,text)=>element("metric-"+id).textContent=text;
        for(const id of ["submitted","cached","regions","evicted"])metric(id,number.format(row[id]));
        for(const id of ["interval","generate","plan","select","upload","draw","gpu"]){
            const measurement=percentile(recent,id,id==="interval"?.95:.5);
            metric(id,measurement===null?"N/D":measurement===0?"< 0,10 ms":measurement.toFixed(2)+" ms");
        }
        metric("lod",row.technique==="molecular"?"—":row.copies.join(" / "));
        metric("volumes",number.format(row.volumes));
        metric("memory",(row.payload/1024).toFixed(1)+" KiB");
        metric("gpuBytes",(renderer.bytes/1048576).toFixed(2)+" MiB");
        element("speed").textContent=techniqueName(row.technique)+" · T alterna · "+speed().toFixed(2)+" nm/s · "+canvas.width+" × "+canvas.height+" · "+row.drawCalls+(row.drawCalls===1?" llamada":" llamadas");
    }

    function begin(){
        const coverage=[];
        const budget=value("budget");
        const originalSide=value("volume");
        resizeGrid(32);reset();
        for(const technique of techniques){
            render(option("mode"),budget,0,technique);
            coverage.push({name:techniqueName(technique),percent:renderer.coverage()});
        }
        run={originalSide,budget,mode:option("mode"),coverage,round:0,step:-2,trials:[]};
        updateTechnique();
        document.body.classList.remove("compact");
        element("options").disabled=true;
        element("hide").disabled=true;
        element("stop").hidden=false;
        element("results").hidden=true;
    }
    function benchmark(interval){
        const pair=Math.floor(run.round/techniques.length);
        const side=sides[pair%sides.length];
        if(run.step===-2){
            const repeat=Math.floor(pair/sides.length)+1;
            run.technique=techniques[(run.round+repeat-1)%techniques.length];
            resizeGrid(side);
            grid.route(world,0);
            const trial={side,repeat,technique:run.technique,rows:[]};
            run.trials.push(trial);
            trial.cold=render(run.mode,run.budget,0);
            run.step++;
            return trial.cold;
        }
        const trial=run.trials.at(-1);
        if(run.step===-1){
            trial.cold.interval=interval;
            run.step++;
            return render(run.mode,run.budget,interval);
        }
        if(run.step>0)trial.rows.at(-1).interval=interval;
        if(run.step===frames){
            run.step=-2;
            if(++run.round===totalTrials){finish(true);return trial.rows.at(-1);}
            return benchmark(0);
        }
        grid.route(world,run.step/(frames-1));
        const row=render(run.mode,run.budget,interval);
        trial.rows.push(row);
        run.step++;
        element("progress").textContent="Prueba "+(run.round+1)+" de "+totalTrials+" · "+techniqueName(run.technique)+" · "+side+"³ · "+run.step+" / "+frames;
        return row;
    }
    function finish(success){
        const completed=run;
        run=null;
        updateTechnique();
        if(success){
            const worlds=sides.flatMap(side=>techniques.map(technique=>{
                const samples=completed.trials.filter(t=>t.side===side && t.technique===technique).flatMap(t=>t.rows);
                return {side,technique,name:techniqueName(technique),stats:summarize(samples)};
            }));
            lastReport={adapter:renderer.adapter,userAgent:navigator.userAgent,width:canvas.width,height:canvas.height,seed,frames,
                field:renderer.fieldStats(completed.mode==="water"),
                budget:completed.budget,mode:completed.mode,coverage:completed.coverage,worlds,trials:completed.trials,
                gpuResources:renderer.bytes,physicsActive:0,drawCalls:Math.max(...worlds.map(world=>world.stats.drawCalls.peak))};
            element("report").innerHTML=report(lastReport);
            dialog.showModal();
        }
        element("progress").textContent="";
        element("options").disabled=false;
        element("hide").disabled=false;
        element("stop").hidden=true;
        element("results").hidden=!lastReport;
        resizeGrid(completed.originalSide);reset();
    }
    element("run").onclick=begin;
    element("stop").onclick=()=>finish(false);
    element("results").onclick=()=>dialog.showModal();
    element("close").onclick=()=>dialog.close();
    element("export").onclick=()=>{
        const link=document.createElement("a");
        link.href=URL.createObjectURL(new Blob([JSON.stringify(lastReport)],{type:"application/json"}));
        link.download="living-in-a-cell-benchmark.json";
        link.click();setTimeout(()=>URL.revokeObjectURL(link.href),10000);
    };
    function frame(timestamp){
        const interval=Math.max(.01,timestamp-previous);
        previous=timestamp;
        if(!dialog.open){
            let row;
            if(run) row=benchmark(interval);
            else{
                if(held.size){
                    world.move_camera(axis("KeyD","KeyA"),axis("KeyE","KeyQ"),axis("KeyW","KeyS"),Math.min(interval/1000,.06),held.has("ShiftLeft")||held.has("ShiftRight"));
                    grid.constrain(world);
                }
                row=render(option("mode"),value("budget"),interval);
            }
            recent.push(row);
            if(recent.length>120)recent.shift();
            if(timestamp-lastHud>240 && recent.length>1){hud(row);lastHud=timestamp;}
        }
        requestAnimationFrame(frame);
    }
    status.hidden=true;
    requestAnimationFrame(frame);
}
start().catch(error=>{status.hidden=false;status.textContent=String(error);console.error(error);});



