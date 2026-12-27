import {translate, locale, localizeIdentity, localizeMarkup} from "./localization.js";
import {DnaStructure} from "./pkg/living_in_a_cell.js";
import {molecularRenderer,pickAtom} from "./molecular_renderer.js";
const find = selector => document.querySelector(selector);

export async function createDnaInspector(canvas,camera,focal,reference){
    const markup=await fetch("dna_inspector.html");
    if(!markup.ok) throw Error(translate("Could not load DNA inspector."));
    const panels=new DOMParser().parseFromString(await markup.text(),"text/html");
    find("#inspection").replaceChildren(panels.querySelector("#information").content);
    find("#tools").replaceChildren(panels.querySelector("#actions").content);
    localizeMarkup(find("#inspection"));
    localizeMarkup(find("#tools"));
    const inspector=find("aside");
    let dna;
    if (reference) {
        const response = await fetch("structures/1BNA.pdb");
        if (!response.ok) throw Error(translate("Could not load 1BNA."));
        dna = new DnaStructure(await response.text());
        find("#source").textContent = "PDB · 1BNA ↗";
        find("#switch").textContent = translate("Return to model");
        find("#switch").href = "./";
        find("#measure").textContent = "5′–CGCGAATTCGCG–3′";
        find("#limitation").hidden=true;
        find("#motion").hidden = true;
        find("#dnaOverview").hidden = true;
    } else dna = DnaStructure.extended();
    const site = find("#site");
    let cursor = Number(site.value);
    let drive = false;
    let playing = false;
    const current = ()=>Math.round(cursor)-1;
    const spheres = dna.spheres();
    find("#count").textContent = (reference ? 12 : 100)+translate(" base pairs · ")+spheres.length/7+translate(" atoms");
    const draw = await molecularRenderer(canvas,dna,spheres);



    let selected = -1;
    let dirty = true;



    function select(index){
        selected = index;
        inspector.hidden = index<0;
        find("#identity").textContent = index<0 ? "" : localizeIdentity(dna.describe(index))+"\n"+translate("Pair ")+dna.pair_number(index);
        dirty = true;
    }
    function reset(axial){
        
        select(-1);
        if (reference) camera.frame_dna(axial ? 6.7 : 5.45,axial);
        else if (axial) camera.focus_pair(99,4.5,true);
        else camera.focus_pair(current(),8.4,false);
    }
    function controls(){
        find("#open").textContent = drive ? translate("Close") : translate("Open");
        find("#open").setAttribute("aria-pressed",drive);
        find("#play").textContent = playing ? translate("Ⅱ Stop") : translate("▷ Traverse");
        find("#pair").textContent = translate("Pair ")+(current()+1);
        site.value = current()+1;
    }
    find("#dnaOverview").onclick = ()=>{
        
        select(-1);
        camera.frame_dna(Math.max(20,20*focal()*innerHeight/innerWidth),false);
    };
    find("#open").onclick = ()=>{
        drive=!drive;
        playing=false;
        dirty=true;
        controls();
    };
    find("#play").onclick = ()=>{
        playing=!playing;
        if (playing) {
            if (cursor>=100) cursor=1;
            drive=true;
            dirty=true;
        }
        controls();
    };
    site.oninput = ()=>{
        cursor=Number(site.value);
        playing=false;
        controls();
        dirty=true;
    };
    controls();
    find("#reset").onclick = ()=>reset(false);
    find("#axial").onclick = ()=>reset(true);

    find("#close").onclick = ()=>select(-1);
    find("#inspection select").onchange = ()=>dirty=true;
    find("#contrast").oninput = ()=>dirty=true;


    const physics = find("#physics");
    const angle = find("#angle");
    const curve = find("#twist");
    const probe = find("#probe");
    const degrees = new Intl.NumberFormat(locale,{minimumFractionDigits:1,maximumFractionDigits:1});
    function showTorsion(){
        const left = Math.min(current(),98);
        const step = dna.step_degrees(left);
        angle.textContent = translate("Twist ")+(left+1)+"–"+(left+2)+" · "+degrees.format(step)+"°";
        const profile = dna.twist_profile();
        const ordinate = deviation=>Math.min(39,Math.max(3,12-4*deviation));
        let path = "M0 12";
        for (let index=1;index<profile.length;index++){
            const x=(profile[0]+index-0.5)*4;
            path+=" L"+x+" "+ordinate(profile[index]).toFixed(2);
        }
        curve.setAttribute("d",path+" L396 12");
        probe.setAttribute("cx",(left+0.5)*4);
        probe.setAttribute("cy",ordinate(step-360/10.5));
    }
    function update(seconds,inspecting){

        const moved = !reference && (drive || dna.active_pairs()>0 || dna.suspended()) && dna.tick(seconds,current(),drive,camera);
        if (!reference) {
            const label = dna.suspended() ? translate("Physics suspended by distance") :
                dna.active_pairs() ? translate("Local physics · ")+dna.active_pairs()+translate(" active pairs") : translate("At rest · 0 active pairs");
            if (physics.textContent!==label) physics.textContent=label;
            if (playing && !dna.suspended()){
                const before = current();

                cursor=Math.min(100,cursor+seconds*3);


                dirty=true;
                if (current()!==before) controls();
                if (cursor===100) { playing=false;drive=false;controls(); }
            }
        }

        const changed=dirty||moved;
        dirty=false;
        if(moved) pendingUpload=true;
        if (inspecting && changed && !reference) showTorsion();
        return changed;
    }
    let pendingUpload=false;
    return {
        update, reset, 
        leave(){select(-1);playing=false;controls();},
        pick(view,x,y){
            const index=pickAtom(spheres,view,x,y,focal());
            select(index);
            return index>=0;
        },
        render(view){
            draw(view,focal(),selected,Number(find("#contrast").value),find("#inspection select").value,pendingUpload,!reference);
            pendingUpload=false;
        }
    };
}





