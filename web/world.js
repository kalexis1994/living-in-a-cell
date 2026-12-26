import initialize,{Explorer} from "./pkg/living_in_a_cell.js";
import {createWorldRenderer} from "./world_renderer.js";

const find=selector=>document.querySelector(selector);
const destinations=[
    ["cell","Célula","Célula humana","Diámetro aproximado de 20 µm"],
    ["nucleus","Núcleo","Núcleo","La envoltura nuclear separa la cromatina del citoplasma."],
    ["nucleolus","Nucléolo","Nucléolo","Aquí se ensamblan las subunidades de los ribosomas."],
    ["mitochondrion","Mitocondria","Mitocondria","La vista en corte muestra los pliegues de la membrana interna."],
    ["ribosome","Ribosoma","Ribosoma","La cadena de aminoácidos crece a medida que el ribosoma recorre el ARN."],
    ["molecule","ADN"]
];

async function start(){
    await initialize();
    const canvas=find("canvas");
    const camera=new Explorer();
    const reference=new URLSearchParams(window.location.search).has("reference");
    const seed=Number(new URLSearchParams(window.location.search).get("seed")??17)>>>0;
    find("#variant").onclick=()=>{
        const next=new URL(window.location.href);
        next.searchParams.set("seed",String((seed+1)>>>0));
        window.location.assign(next);
    };
    const drawWorld=reference?null:await createWorldRenderer(canvas,camera,seed);
    const hint=find("#hint");
    const held=new Set();
    const boosting=()=>held.has("ShiftLeft")||held.has("ShiftRight");
    let view,inspector,loading;
    let dirty=true;
    let inspecting=false;
    let paused=false;
    let navigationVersion=0;
    let previousPlace="cell";

    const speed=find("#speed");
    const units=new Intl.NumberFormat("es",{maximumSignificantDigits:3});
    function lengthLabel(nm){
        if(nm>=1000)return units.format(nm/1000)+" µm";
        return units.format(nm)+" nm";
    }
    function resetSpeed(){
        camera.automatic_speed();
        dirty=true;
    }
    speed.onclick=resetSpeed;
    function updateInstruments(){
        speed.textContent=(camera.speed_is_manual()?"Manual":"Auto")+" · "+lengthLabel(camera.effective_speed(boosting()))+"/s"+(boosting()?" ×3":"");
    }
    let time=8;
    let instructions;
    const focal=()=>Math.min(2.1,1.5*innerWidth/innerHeight);
    async function loadInspector(){
        if (!loading) loading=import("./molecule.js").then(module=>module.createDnaInspector(canvas,camera,focal,reference));
        inspector=await loading;
        dirty=true;
    }
    function showInspection(enabled){
        inspecting=enabled;
        for(const id of ["#inspection","#tools","#back"]) find(id).hidden=!enabled;
        for(const id of ["#worldInfo","#places"]) find(id).hidden=enabled;
        instructions=enabled?"Clic para capturar el ratón · Apunta y haz clic para identificar un átomo":
            "Rueda para acercarte · Mayús + rueda para ajustar la velocidad · F para volar";
        if(!document.pointerLockElement) hint.textContent=instructions;
        dirty=true;
    }
    async function visit(id){
        const version=++navigationVersion;
        if(reference && id!=="molecule"){window.location.href="./";return;}
        if(id==="molecule"){
            if(!inspector) await loadInspector();
            if(version!==navigationVersion) return;
            showInspection(true);
            if(reference) inspector.reset(false);
        }else{
            inspector?.leave();
            previousPlace=id;
            showInspection(false);
            
            camera.destination(id);
            const [, ,title,description]=destinations.find(entry=>entry[0]===id);
            find("#place").textContent=title;
            find("#caption").textContent=description;
            find("#worldInfo small").textContent=id==="cell"?"MODELO "+seed:"VISTA APROXIMADA";
            for(const button of find("#places").children)button.setAttribute("aria-pressed",button.dataset.id===id);
        }
    }
    for(const [id,name] of destinations){
        const button=document.createElement("button");
        button.dataset.id=id;
        button.textContent=name;
        button.onclick=()=>visit(id).catch(reportError);
        find("#places").append(button);
    }
    find("#back").onclick=()=>{
        if(reference){window.location.href="./";return;}
        inspector.leave();
        showInspection(false);
        find("#worldInfo").hidden=true;
    };
    find("#pause").hidden=reference;
    find("#pause").onclick=()=>{
        paused=!paused;
        find("#pause").textContent=paused?"▷ Reanudar":"Ⅱ Pausar";
        dirty=true;
    };
    window.onresize=()=>dirty=true;
    await visit(reference?"molecule":"cell");

    async function fly(){
        
        
        try { await canvas.requestPointerLock(); }
        catch { hint.textContent = "Usa el botón derecho y arrastra para mirar · WASD para volar"; }
    }
    find("#flight").onclick = fly;
    document.onpointerlockchange = ()=>{
        if(document.pointerLockElement===canvas)find("#worldInfo").hidden=true;
        document.body.classList.toggle("flying",document.pointerLockElement===canvas);
        hint.textContent = document.pointerLockElement ?
            "WASD Volar · Q/E Altura · Rueda Velocidad · Shift ×3 · V Auto · Esc Salir" : instructions;
        held.clear();dirty=true;
    };
    window.onkeydown = event=>{
        if (event.ctrlKey || event.metaKey || event.altKey) return;
        held.add(event.code);
        if(event.key==="Shift")dirty=true;
        if (event.code==="KeyV") resetSpeed();
        if (event.code==="KeyR") {
            
            if(inspecting)inspector.reset(false);
            else visit(previousPlace);
        }
        if (event.code==="KeyF" && !event.repeat && !document.pointerLockElement) fly();
    };
    window.onkeyup = event=>{
        held.delete(event.code);
        if(event.key==="Shift")dirty=true;
    };
    window.onblur = ()=>{held.clear();dirty=true;};
    canvas.onclick=()=>{
        if(document.pointerLockElement!==canvas){fly();return;}
        if(inspector && camera.distance()<200 && inspector.pick(view,innerWidth/2,innerHeight/2))showInspection(true);
    };
    canvas.oncontextmenu = event=>event.preventDefault();
    canvas.onmousemove=event=>{
        if (!document.pointerLockElement && event.buttons===2){
            camera.rotate(event.movementX,event.movementY);
            dirty=true;
        }
    };
    document.onmousemove = event=>{
        if (!document.pointerLockElement) return;
        camera.rotate(event.movementX,event.movementY);
        dirty = true;
    };
    canvas.onwheel = event=>{
        event.preventDefault();
        const pixels=(event.deltaY||event.deltaX)*[1,16,innerHeight][event.deltaMode];
        camera.adjust_speed(-pixels/120);
        dirty=true;
    };
    const axis = (positive,negative)=>Number(held.has(positive))-Number(held.has(negative));



    let previous=performance.now();
    function frame(now){
        const seconds=Math.max(0,Math.min(0.06,(now-previous)/1000));
        previous=now;
        const axes=[axis("KeyD","KeyA"),axis("KeyE","KeyQ"),axis("KeyW","KeyS")];
        if(axes.some(Boolean)){
            dirty=true;
            
            if(!inspecting) find("#worldInfo").hidden=true;
            camera.move_camera(...axes,seconds,boosting());
        }
        if(!paused)time+=seconds;
        // Load while the fragment still subtends only a few pixels.
        if(!inspector && !loading && camera.distance()<15000)loadInspector().catch(reportError);
        if(inspector && inspector.update(paused?0:seconds,inspecting))dirty=true;
        const translating=!reference && camera.ribosome_distance()<1800;
        if(dirty || (translating&&!paused)){
            view=camera.world_view();

            const region=reference?"Referencia experimental":!camera.inside_boundary(seed,false)?"Exterior":
                !camera.inside_boundary(seed,true)?"Citoplasma":"Núcleo";
            find("#region").textContent=region;
            if(!reference) drawWorld(view,focal(),time);
            if(inspector)inspector.render(view);
            updateInstruments();
            dirty=false;
        }
        requestAnimationFrame(frame);
    }
    find("output").hidden=true;
    frame(previous);
}
function reportError(error){
    find("output").hidden=false;
    find("output").textContent=String(error);
}
start().catch(reportError);









