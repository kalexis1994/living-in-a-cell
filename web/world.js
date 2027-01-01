import {reactionPanel} from "./reaction_panel.js";
import {touchControls} from "./touch_controls.js";
import {endosomeControls} from "./endosome_controls.js";
import {worldSeed as seed,withWorldSeed} from "./world_seed.js";
import {translate, locale} from "./localization.js";
import initialize,{Explorer,NuclearGenome,SimulationClock} from "./pkg/living_in_a_cell.js";
import {createWorldRenderer} from "./world_renderer.js";

const find=selector=>document.querySelector(selector);
const destinations=[
    ["cell",translate("Cell"),translate("Human cell"),translate("Approximate diameter of 20 µm")],
    ["cytoplasm",translate("Cytoplasm"),translate("Cytoplasm"),translate("Ubiquitin in green, calmodulin in amber, ATP in violet and glutathione in blue. Illustrative distribution.")],
    ["nucleus",translate("Nucleus"),translate("Nucleus"),translate("The nuclear envelope separates chromatin from the cytoplasm.")],
    ["genome",translate("Chromosomes"),translate("Chromosomes"),translate("46,XX · G1 · Synthetic fold based on GRCh38 lengths.")],
    ["nucleolus",translate("Nucleolus"),translate("Nucleolus"),translate("Ribosomal subunits are assembled here.")],
    ["mitochondrion",translate("Mitochondrion"),translate("Mitochondrion"),translate("Two bilayers with tubular cristae. Follow a junction into the inner membrane fold.")],
    ["endosomes",translate("Endosomes"),translate("Endosomes"),""],
    ["ribosome",translate("Ribosome"),translate("Ribosome"),translate("The amino acid chain grows as the ribosome travels along RNA.")],
    ["molecule",translate("DNA")]
];

async function start(){
    await initialize();
    const canvas=find("canvas");
    const camera=new Explorer();
    const clock=new SimulationClock();
    const reference=new URLSearchParams(window.location.search).has("reference");

    find("#variant").onclick=()=>{
        const next=new URL(window.location.href);
        next.searchParams.set("seed",String((seed+1)>>>0));
        window.location.assign(next);
    };
    const genome=reference?null:NuclearGenome.overview(seed);
    const renderer=reference?null:await createWorldRenderer(canvas,camera,seed,genome,()=>dirty=true);
    const copyMenu=find("#chromosomeCopy");
    const foldVisits=Array.from(document.querySelectorAll("[data-fold]"));
    const foldLabels=foldVisits.map(button=>button.textContent);
    if(genome){
        for(const button of foldVisits)button.onclick=()=>visit("genome",Number(button.dataset.fold)).catch(reportError);
        for(let copy=0;copy<genome.copy_count();copy++){
            const chromosome=copy>=44?"X":Math.floor(copy/2)+1;
            copyMenu.add(new Option(chromosome+" · "+(copy%2?"B":"A"),copy));
        }
        copyMenu.onchange=()=>{
            find("#copySeed").textContent=translate("Seed ")+genome.copy_seed(Number(copyMenu.value));
        };
        copyMenu.onchange();
        const controls=[find("#loopViscosity"),find("#assemblyViscosity")];
        for(const control of controls)control.oninput=event=>{
            const value=event.target.valueAsNumber;
            genome.set_loop_viscosity(value);
            for(const input of controls)input.value=value;
            find("#assemblyValue").textContent=find("#viscosityValue").textContent=units.format(value)+"×";
        };
        find("#visitAssembly").onclick=()=>visit("genome",4).catch(reportError);
        find("#resetAssembly").onclick=()=>{
            genome.reset_assembly();
            dirty=true;
        };
        find("#visitLoop").onclick=()=>visit("genome",3).catch(reportError);
        find("#visitCopy").onclick=()=>visit("genome").catch(reportError);
    }
    const surface=find("#surface");
    let comparing=false, measured=false;
    function setComparison(enabled,useMeasured=false){
        comparing=enabled;
        measured=enabled && useMeasured;
        renderer?.showMeasured(measured);
        find("#variant").textContent=translate(measured?"Change molecular seed":"Another cell");
        surface.textContent=translate(comparing?(touch.enabled?"Front view":"Front view · R"):"Approach membrane");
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
    function showBilayerOverview(){
        camera.visit_bilayer_overview(seed);
        if(!measured)history.replaceState(null,"","#bilayer");
        dirty=true;
    }
    find("#bilayerOverview").onclick=showBilayerOverview;
    find("#profile").onclick=()=>{
        camera.visit_membrane_profile(seed);
        if(!measured)history.replaceState(null,"","#membrane");
        dirty=true;
    };
    const envelopeRegions={outer:"Outer membrane",inner:"Inner membrane",gap:"Perinuclear space",pore:"Nuclear pore"};
    const envelopeCaption="Two bilayers, 35 nm between midplanes. Illustrative lipids and pore geometry.";
    async function approachEnvelope(view){
        const complex=["overview","channel","pore","cytoplasmic","nucleoplasmic"].includes(view);
        const version=++navigationVersion;
        if(complex){
            find("#caption").textContent=translate("Loading PDB 7R5J…");
            await renderer.loadPore();
            if(version!==navigationVersion)return;
        }
        camera.visit_envelope(seed,view);
        find("#genomePanel").hidden=true;
        for(const button of document.querySelectorAll("[data-envelope]")){
            button.setAttribute("aria-pressed",String(button.dataset.envelope===view));
        }
        find("#place").textContent=translate(complex?"Nuclear pore complex":"Nuclear envelope");
        find("#caption").textContent=translate(complex?"Human scaffold from PDB 7R5J. Integrative model with simulated lipids.":envelopeCaption);
        dirty=true;
    }
    for(const button of document.querySelectorAll("[data-envelope]")){
        button.onclick=()=>approachEnvelope(button.dataset.envelope).catch(reportError);
    }
    surface.onclick=()=>{
        if(previousPlace==="cell")approachPatch(measured);
        else approachEnvelope("outer");
        dirty=true;
    };
    const hint=find("#hint");
    const held=new Set();
    let view,inspector,loading;
    let dirty=true;
    const touch=touchControls(canvas,camera,()=>dirty=true);
    const boosting=()=>touch.boosting || held.has("ShiftLeft")||held.has("ShiftRight");
    const visibility=find("#visibilityRange");
    find("#visibilityControl").hidden=reference;
    visibility.oninput=()=>{
        find("#visibilityValue").textContent=visibility.value+" nm";
        dirty=true;
    };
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
    const clockFormat=new Intl.NumberFormat(locale,{minimumFractionDigits:1,maximumFractionDigits:1});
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
        loading??=import("./molecule.js").then(module=>module.createDnaInspector(canvas,camera,focal,reference))
            .catch(error=>{loading=null;throw error;});
        inspector=await loading;
        dirty=true;
    }
    function showInspection(enabled){
        inspecting=enabled;
        for(const id of ["#inspection","#tools","#back"]) find(id).hidden=!enabled;
        find("#worldInfo").hidden=enabled;
        find("#places").hidden=enabled && !touch.enabled;
        instructions=enabled?translate("Click to capture mouse · Aim and click to identify an atom"):
            translate("Wheel for speed · F to fly");
        if(!document.pointerLockElement) hint.textContent=instructions;
        dirty=true;
    }
    const mitochondrialStops=document.querySelectorAll("[data-mito]");
    const reaction=reactionPanel();
    const activity=find("#respiratoryActivity");
    activity.oninput=()=>{
        find("#activityValue").textContent=activity.value+"%";
        dirty=true;
    };
    let complexSelected=false;
    function visitMitochondrion(station){
        complexSelected=["complex","interface","matrix-arm","electrons","ribbon","synthase","rotor","catalysis"].includes(station);
        reaction.select(station,renderer);
        if(!complexSelected)find("#caption").textContent=destinations.find(item=>item[0]==="mitochondrion")[3];
        renderer.scenery.visit_mitochondrion(camera,station);
        for(const button of mitochondrialStops)button.setAttribute("aria-pressed",button.dataset.mito===station);
        dirty=true;
    }
    for(const button of mitochondrialStops)button.onclick=()=>visitMitochondrion(button.dataset.mito);
    async function visit(id,fold){
        const version=++navigationVersion;
        if(!reference && id==="genome" && !renderer.chromatinReady){
            find("#caption").textContent=translate("Loading 1KX5 structure…");
            try{
                await renderer.loadChromatin();
            }catch(error){
                if(version!==navigationVersion)return;
                console.error(error);
                find("#caption").textContent=translate("Could not load 1KX5. Select Chromosomes to retry.");
                return;
            }
            if(version!==navigationVersion)return;
        }
        if(reference && id!=="molecule"){window.location.href=withWorldSeed("./");return;}
        if(comparing)setComparison(false);
        if(exploringEndosomes()) {
            endosomes.leave();
            previousPlace="cell";
        }
        find("#membranePanel").hidden=id!=="cell";
        find("#mitochondrialPanel").hidden=id!=="mitochondrion";
        if(renderer && id!=="mitochondrion")reaction.select("",renderer);
        find("#envelopePanel").hidden=id!=="nucleus";
        for(const button of document.querySelectorAll("[data-envelope]"))button.removeAttribute("aria-pressed");
        if(id==="molecule"){
            if(!inspector) await loadInspector();
            if(version!==navigationVersion) return;
            showInspection(true);
            if(reference) inspector.reset(false);
        }else{
            inspector?.leave();
            previousPlace=id;
            showInspection(false);
            
            surface.hidden=id!=="cell";
            find("#genomePanel").hidden=id!=="genome" && id!=="nucleus";
            if(id==="endosomes"){
                camera.automatic_speed();
            }else if(id==="genome"){
                if(fold===undefined)genome.visit_copy(camera,Number(copyMenu.value));
                else if(fold===5)genome.visit_territory(camera,Number(copyMenu.value));
                else if(fold===4)genome.visit_assembly(camera);
                else if(fold===3)genome.visit_loop(camera,Number(copyMenu.value));
                else genome.visit_fold(camera,Number(copyMenu.value),fold);
            }else if(id==="mitochondrion"){
                visitMitochondrion("outer");
            }else if(id==="nucleolus"){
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
        find("#worldInfo").hidden=!touch.enabled;
    };
    find("#pause").hidden=reference;
    find("#pause").onclick=()=>{
        paused=!paused;
        clock.set_paused(paused);
        previous=performance.now();
        find("#pause").textContent=paused?translate("▷ Resume"):translate("Ⅱ Pause");
        dirty=true;
    };
    window.onresize=()=>dirty=true;
    const initial=location.hash.slice(1);
    const initialFold=["open","compact","transition","loop","assembly","territory"].indexOf(new URLSearchParams(location.search).get("fold"));
    const respiratoryLinks=new Map([["complex-i","complex"],["electrons","electrons"],["atp-synthase","synthase"],["atp-rows","ribbon"],["rotor","rotor"],["atp-release","catalysis"]]);
    const destination=respiratoryLinks.has(initial) && !reference?"mitochondrion":reference?"molecule":["envelope","pore","nuclear-bilayer"].includes(initial)?"nucleus":(initial==="perinuclear"?"endosomes":["nucleus","genome","cytoplasm","endosomes","mitochondrion"].includes(initial)?initial:"cell");
    // Keep the camera available while a deep link fetches optional structures.
    if(destination==="genome"){
        await visit("cell");
        visit(destination,initialFold>=0?initialFold:undefined).catch(reportError);
    }else await visit(destination);
    if(!reference && respiratoryLinks.has(initial))visitMitochondrion(respiratoryLinks.get(initial));
    if(!reference && initial==="envelope")await approachEnvelope("outer");
    if(!reference && initial==="bilayer"){
        approachPatch(false);
        showBilayerOverview();
    }
    if(!reference && initial==="nuclear-bilayer")await approachEnvelope("bilayer");
    if(!reference && initial==="pore")approachEnvelope("overview").catch(reportError);
    if(!reference && ["hela","membrane"].includes(initial))approachPatch(initial==="hela");

    async function fly(){
        if(touch.enabled)return;
        
        
        try { await canvas.requestPointerLock(); }
        catch { hint.textContent = translate("Right-drag to look around · WASD to fly"); }
    }
    find("#flight").onclick = fly;
    document.onpointerlockchange = ()=>{
        if(document.pointerLockElement===canvas)find("#worldInfo").hidden=true;
        else if(comparing || exploringEndosomes() || ["genome","nucleus","cytoplasm","mitochondrion"].includes(previousPlace))find("#worldInfo").hidden=false;
        document.body.classList.toggle("flying",document.pointerLockElement===canvas);
        hint.textContent = document.pointerLockElement ?
            translate("WASD Fly · Q/E Height · Wheel Speed · Shift ×3 · V Auto · Esc Exit") : instructions;
        held.clear();dirty=true;
    };
    window.onkeydown = event=>{
        if(event.code==="Escape" && touch.enabled)touch.close();
        if(event.code==="Escape" && document.pointerLockElement===canvas){
            document.exitPointerLock();
            return;
        }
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
        if(touch.enabled)return;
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
    document.addEventListener("visibilitychange",()=>{
        previous=performance.now();
        held.clear();
        dirty=true;
    });
    function frame(now){
        const elapsed=document.hidden?0:Math.max(0,(now-previous)/1000);
        const seconds=Math.min(.06,elapsed);
        previous=Math.max(previous,now);
        if(genome && !paused && !document.hidden){
            const deadline=performance.now()+2;
            let pending=genome.advance_processes(clock,elapsed);
            while(pending && performance.now()<deadline)pending=genome.advance_processes(clock,0);
            renderer.scenery.advance_respiration(clock,activity.valueAsNumber/100);
            time=8+clock.seconds();
        }
        const [right,up,forward]=touch.axes;
        const axes=[axis("KeyD","KeyA")+right,axis("KeyE","KeyQ")+up,axis("KeyW","KeyS")+forward];
        if(axes.some(Boolean)){
            dirty=true;
            
            if(!inspecting && !touch.enabled) find("#worldInfo").hidden=true;
            camera.move_camera(...axes,seconds,boosting());
        }

        // Load while the fragment still subtends only a few pixels.
        if(!measured && !exploringEndosomes() && !inspector && !loading && camera.distance()<3600)loadInspector().catch(reportError);
        if(inspector && inspector.update(paused?0:seconds,inspecting))dirty=true;
        const translating=!reference && !measured && !exploringEndosomes() && camera.ribosome_distance()<1800;
        if(dirty || (!paused && (translating || renderer?.motionActive))){
            view=camera.world_view();

            if(!reference)renderer.draw(view,focal(),time,inspector,paused?0:seconds);
            find("#assemblyPanel").hidden=!renderer?.assembling;
            if(renderer?.assembling){
                const [bound,wrapped]=genome.assembly_status();
                const stage=bound===0?"H3–H4 capture":wrapped===147?"Nucleosome assembled":
                    bound===6?"Hexasome":bound<8?"H2A–H2B recruitment":"DNA wrapping";
                find("#assemblyStage").textContent=translate(stage);
                find("#boundHistones").textContent=bound+" / 8";
                find("#wrappedPairs").textContent=wrapped+" / 147";
                find("#assemblyProgress").value=wrapped;
            }
            find("#loopPanel").hidden=!renderer?.looping;
            if(renderer?.looping){
                const [phase,progress,span,load,cycles,molecule,free,capacity,waiting]=genome.loop_status();
                find("#loopCycle").textContent=String(1+cycles);
                find("#cellTime").textContent=clockFormat.format(clock.seconds())+" s";
                find("#loopPhase").textContent=translate(["Loading cohesin","Extruding","Holding","Relaxing","Detaching","Recovering","Awaiting cohesin"][phase]);
                find("#loopMolecule").textContent=molecule ? "#"+molecule : "—";
                find("#loopFree").textContent=free+" / "+capacity;
                find("#loopWaiting").textContent=String(waiting);
                find("#loopLoad").textContent=Math.round(load*100)+"%";
                find("#loopProgress").value=progress;
                find("#loopSpan").textContent=lengthLabel(span);
            }
            atomSurface.hidden=reference || inspecting || !(renderer.atomsVisible || comparing || exploringEndosomes());
            const elevation=measured?renderer.patchElevation():undefined;
            const region=exploringEndosomes()?endosomes.label():measured?(elevation===undefined?translate("Outside patch · R to return"):
                "HeLa · "+(elevation>=0?"Exterior":translate("Cytoplasm"))+" · "+units.format(elevation)+" nm"):
                reference?translate("Experimental reference"):!camera.inside_boundary(seed,false)?"Exterior":
                renderer.mitochondrialRegion?translate(renderer.mitochondrialRegion):
                renderer.envelopeRegion?translate(envelopeRegions[renderer.envelopeRegion]):
                !camera.inside_boundary(seed,true)?translate("Cytoplasm"):translate("Nucleus");
            const fold=!reference && previousPlace==="genome"?genome.nearby_fold(camera):-1;
            find("#region").textContent=(comparing && !measured?translate("Procedural")+" · ":"")+region+
                (fold>=0?" · "+foldLabels[fold]:"");
            if(!reference){

                if(previousPlace==="mitochondrion" && complexSelected){
                    reaction.update(renderer);
                }else if(measured){
                    find("#place").textContent=translate("HeLa patch");
                    find("#caption").textContent=translate(elevation===undefined?"Outside the patch. Press R to return.":
                        "128 × 167.68 nm. Surface reconstructed from annotations. Lipids and proteins are simulated.");
                }else if(previousPlace==="cell" && renderer.nearEnvelope){
                    find("#place").textContent=translate("Nuclear envelope");
                    find("#caption").textContent=translate(envelopeCaption);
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









