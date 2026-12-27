import {endosomeControls} from "./endosome_controls.js";
import {worldSeed as seed,withWorldSeed} from "./world_seed.js";
import {translate, locale} from "./localization.js";
import initialize,{Explorer,NuclearGenome} from "./pkg/living_in_a_cell.js";
import {createWorldRenderer} from "./world_renderer.js";

const find=selector=>document.querySelector(selector);
const destinations=[
    ["cell",translate("Cell"),translate("Human cell"),translate("Approximate diameter of 20 µm")],
    ["nucleus",translate("Nucleus"),translate("Nucleus"),translate("The nuclear envelope separates chromatin from the cytoplasm.")],
    ["genome",translate("Chromosomes"),translate("Chromosomes"),translate("46,XX · G1 · Synthetic fold based on GRCh38 lengths.")],
    ["nucleolus",translate("Nucleolus"),translate("Nucleolus"),translate("Ribosomal subunits are assembled here.")],
    ["mitochondrion",translate("Mitochondrion"),translate("Mitochondrion"),translate("The cutaway shows folds of the inner membrane.")],
    ["endosomes",translate("Endosomes"),translate("Endosomes"),""],
    ["ribosome",translate("Ribosome"),translate("Ribosome"),translate("The amino acid chain grows as the ribosome travels along RNA.")],
    ["molecule",translate("DNA")]
];

async function start(){
    await initialize();
    const canvas=find("canvas");
    const camera=new Explorer();
    const reference=new URLSearchParams(window.location.search).has("reference");

    find("#variant").onclick=()=>{
        const next=new URL(window.location.href);
        next.searchParams.set("seed",String((seed+1)>>>0));
        window.location.assign(next);
    };
    const genome=reference?null:new NuclearGenome(seed,await (await fetch("structures/1KX5.pdb")).text());
    const renderer=reference?null:await createWorldRenderer(canvas,camera,seed,genome);
    const copyMenu=find("#chromosomeCopy");
    if(genome){
        for(let copy=0;copy<genome.copy_count();copy++){
            const chromosome=copy>=44?"X":Math.floor(copy/2)+1;
            copyMenu.add(new Option(chromosome+" · "+(copy%2?"B":"A"),copy));
        }
        copyMenu.onchange=()=>{
            find("#copySeed").textContent=translate("Seed ")+genome.copy_seed(Number(copyMenu.value));
        };
        copyMenu.onchange();
        find("#visitCopy").onclick=()=>visit("genome");
    }
    const surface=find("#surface");
    let comparing=false, measured=false;
    function setComparison(enabled,useMeasured=false){
        comparing=enabled;
        measured=enabled && useMeasured;
        renderer?.showMeasured(measured);
        find("#variant").textContent=translate(measured?"Change molecular seed":"Another cell");
        surface.textContent=translate(comparing?"Front view · R":"Approach membrane");
        find("#comparePatch").hidden=!comparing;
        find("#openPatch").hidden=comparing;
        find("#patchCredit").hidden=!measured;
        find("#proceduralPatch").setAttribute("aria-pressed",String(!measured));
        find("#measuredPatch").setAttribute("aria-pressed",String(measured));
        if(previousPlace==="cell" && !reference){
            find("#worldInfo small").textContent=measured?translate("Measured surface · simulated molecules")+" · "+seed:translate("MODEL ")+seed;
            history.replaceState(null,"",measured?"#hela":comparing?"#membrane":"#cell");
        }
        dirty=true;
    }
    function approachPatch(useMeasured){
        camera.visit_surface(seed,false);
        setComparison(true,useMeasured);
    }
    find("#openPatch").onclick=()=>approachPatch(true);
    find("#measuredPatch").onclick=()=>setComparison(true,true);
    find("#proceduralPatch").onclick=()=>setComparison(true,false);
    find("#profile").onclick=()=>{
        camera.visit_membrane_profile(seed);
        dirty=true;
    };
    surface.onclick=()=>{
        if(previousPlace==="cell")approachPatch(measured);
        else camera.visit_surface(seed,true);
        dirty=true;
    };
    const hint=find("#hint");
    const held=new Set();
    const boosting=()=>held.has("ShiftLeft")||held.has("ShiftRight");
    let view,inspector,loading;
    let dirty=true;
    const atomSurface=find("#atomSurface");
    const blendSlider=find("#bondBlend");
    const blendValue=find("#blendValue");
    let lastPositiveBlend=100;
    function setBondBlend(percent){
        if(percent>0)lastPositiveBlend=percent;
        blendSlider.value=String(percent);
        blendValue.textContent=percent+"%";
        blendSlider.setAttribute("aria-valuetext",blendValue.textContent);
        renderer?.setBondBlend(percent/100);
        find("#continuous").setAttribute("aria-pressed",String(percent>0));
        find("#cpk").setAttribute("aria-pressed",String(percent===0));
        dirty=true;
    }
    blendSlider.oninput=()=>setBondBlend(blendSlider.valueAsNumber);
    find("#continuous").onclick=()=>setBondBlend(lastPositiveBlend);
    find("#cpk").onclick=()=>setBondBlend(0);
    setBondBlend(100);
    let inspecting=false;
    let paused=false;
    let navigationVersion=0;
    let previousPlace="cell";

    const speed=find("#speed");
    const units=new Intl.NumberFormat(locale,{maximumSignificantDigits:3});
    function lengthLabel(nm){
        if(nm>=1000)return units.format(nm/1000)+" µm";
        return units.format(nm)+" nm";
    }
    const endosomes=reference?null:endosomeControls(camera,renderer,seed,lengthLabel,()=>dirty=true,()=>time);
    const exploringEndosomes=()=>previousPlace==="endosomes" && !inspecting;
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
        instructions=enabled?translate("Click to capture mouse · Aim and click to identify an atom"):
            translate("Wheel for speed · F to fly");
        if(!document.pointerLockElement) hint.textContent=instructions;
        dirty=true;
    }
    async function visit(id){
        const version=++navigationVersion;
        if(reference && id!=="molecule"){window.location.href=withWorldSeed("./");return;}
        if(comparing)setComparison(false);
        if(exploringEndosomes()) {
            endosomes.leave();
            previousPlace="cell";
        }
        find("#membranePanel").hidden=id!=="cell";
        if(id==="molecule"){
            if(!inspector) await loadInspector();
            if(version!==navigationVersion) return;
            showInspection(true);
            if(reference) inspector.reset(false);
        }else{
            inspector?.leave();
            previousPlace=id;
            showInspection(false);
            
            surface.hidden=!["cell","nucleus"].includes(id);
            find("#genomePanel").hidden=id!=="genome" && id!=="nucleus";
            if(id==="endosomes"){
                camera.automatic_speed();
            }else if(id==="genome"){
                genome.visit_copy(camera,Number(copyMenu.value));
            }else if(id==="mitochondrion" || id==="nucleolus"){
                renderer.scenery.visit_organelle(camera,id);
            }else{
                camera.destination(id);
            }
            const [, ,title,description]=destinations.find(entry=>entry[0]===id);
            find("#place").textContent=title;
            find("#caption").textContent=description;
            find("#worldInfo small").textContent=["cell","genome","nucleus"].includes(id)?translate("MODEL ")+seed:translate("APPROXIMATE VIEW");
            if(id==="endosomes")endosomes.enter(location.hash!=="#endosomes");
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
        if(reference){window.location.href=withWorldSeed("./");return;}
        inspector.leave();
        showInspection(false);
        find("#worldInfo").hidden=true;
    };
    find("#pause").hidden=reference;
    find("#pause").onclick=()=>{
        paused=!paused;
        find("#pause").textContent=paused?translate("▷ Resume"):translate("Ⅱ Pause");
        dirty=true;
    };
    window.onresize=()=>dirty=true;
    const initial=location.hash.slice(1);
    await visit(reference?"molecule":(initial==="perinuclear"?"endosomes":["nucleus","genome","endosomes"].includes(initial)?initial:"cell"));
    if(!reference && ["hela","membrane"].includes(initial))approachPatch(initial==="hela");

    async function fly(){
        
        
        try { await canvas.requestPointerLock(); }
        catch { hint.textContent = translate("Right-drag to look around · WASD to fly"); }
    }
    find("#flight").onclick = fly;
    document.onpointerlockchange = ()=>{
        if(document.pointerLockElement===canvas)find("#worldInfo").hidden=true;
        else if(comparing || exploringEndosomes())find("#worldInfo").hidden=false;
        document.body.classList.toggle("flying",document.pointerLockElement===canvas);
        hint.textContent = document.pointerLockElement ?
            translate("WASD Fly · Q/E Height · Wheel Speed · Shift ×3 · V Auto · Esc Exit") : instructions;
        held.clear();dirty=true;
    };
    window.onkeydown = event=>{
        if(event.target===copyMenu)return;
        if (event.ctrlKey || event.metaKey || event.altKey) return;
        held.add(event.code);
        if(event.key==="Shift")dirty=true;
        if (event.code==="KeyV") resetSpeed();
        if(event.code==="KeyB" && !atomSurface.hidden && !event.repeat)setBondBlend(blendSlider.valueAsNumber>0?0:lastPositiveBlend);
        if(event.code==="KeyM" && comparing && !event.repeat)setComparison(true,!measured);
        if(exploringEndosomes() && !event.repeat){
            if(event.code==="BracketLeft")endosomes.step(-1);
            if(event.code==="BracketRight")endosomes.step(1);
        }
        if (event.code==="KeyR") {
            
            if(inspecting)inspector.reset(false);
            else if(exploringEndosomes())endosomes.focus(0);
            else if(comparing)approachPatch(measured);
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
        if(!measured && !exploringEndosomes() && inspector && camera.distance()<200 && inspector.pick(view,innerWidth/2,innerHeight/2))showInspection(true);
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



    let previous=performance.now(),lastFluidFrame=0;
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
        if(!measured && !exploringEndosomes() && !inspector && !loading && camera.distance()<15000)loadInspector().catch(reportError);
        if(inspector && inspector.update(paused?0:seconds,inspecting))dirty=true;
        const translating=!reference && !measured && !exploringEndosomes() && camera.ribosome_distance()<1800;
        if(dirty || (!paused && (translating || renderer?.motionActive))){
            view=camera.world_view();

            if(!reference)renderer.draw(view,focal(),time,inspector);
            atomSurface.hidden=reference || inspecting || !(renderer.atomsVisible || comparing || exploringEndosomes());
            const elevation=measured?renderer.patchElevation():undefined;
            const region=exploringEndosomes()?endosomes.label():measured?(elevation===undefined?translate("Outside patch · R to return"):
                "HeLa · "+(elevation>=0?"Exterior":translate("Cytoplasm"))+" · "+units.format(elevation)+" nm"):
                reference?translate("Experimental reference"):!camera.inside_boundary(seed,false)?"Exterior":
                !camera.inside_boundary(seed,true)?translate("Cytoplasm"):translate("Nucleus");
            find("#region").textContent=(comparing && !measured?translate("Procedural")+" · ":"")+region;
            if(!reference){

                if(measured){
                    find("#place").textContent=translate("HeLa patch");
                    find("#caption").textContent=translate(elevation===undefined?"Outside the patch. Press R to return.":
                        "128 × 167.68 nm. Surface reconstructed from annotations. Lipids and proteins are simulated.");
                }else if(previousPlace==="cell"){
                    find("#place").textContent=translate(renderer.membraneActive?"Plasma membrane":"Human cell");
                    find("#caption").textContent=translate(renderer.membraneActive?
                        "DPPC in teal, cholesterol in gold and glycophorin A in violet and pink. Illustrative mixture.":
                        "Approximate diameter of 20 µm");
                }
                lastFluidFrame=now;
                if(!find("#genomePanel").hidden || !genome.resident_count()){
                    find("#localCount").textContent=translate("Local nucleosomes ")+genome.resident_count()+" / "+genome.total_count().toLocaleString(locale);
                }
            }
            if(reference && inspector)inspector.render(view);
            updateInstruments();
            dirty=false;
        }else if(!reference && !paused && now-lastFluidFrame>=1000/30){
            // Reuse the color, depth and silhouette layers while only the fluid moves.
            renderer.finish(view,focal(),time);
            lastFluidFrame=now;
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









