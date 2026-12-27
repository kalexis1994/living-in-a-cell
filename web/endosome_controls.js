import {EndosomeField} from "./pkg/living_in_a_cell.js";
import {translate} from "./localization.js";

export function endosomeControls(camera,renderer,seed,lengthLabel,redraw,simulationTime){
    const find=selector=>document.querySelector(selector);
    const panel=find("#endosomePanel");
    const fields=new Map();
    let field,index=0,view=0,registered=false;
    function focus(nextView=view){
        view=nextView;
        for(const button of panel.querySelectorAll("[data-view]")){
            button.setAttribute("aria-pressed",String(Number(button.dataset.view)===view));
        }
        field.visit(camera,index,view,simulationTime());
        if(view>=4)index=field.nearest(camera);
        find("#vesicleIndex").textContent=(index+1)+" / "+field.count();
        redraw();
    }
    function showDistances(){
        const bins=field.distance_bins();
        const chart=find("#distanceBins");
        const reference=registered?field.reference_bins():null;
        const observed=reference?.reduce((a,b)=>a+b,0);
        const width=registered?250:1000;
        chart.replaceChildren();
        chart.classList.toggle("paired",registered);
        for(const [i,count] of bins.entries()){
            const bar=document.createElement("span");
            bar.textContent=count;
            bar.title=lengthLabel(i*width)+" – "+lengthLabel((i+1)*width)+" · "+translate("Simulated")+" "+count;
            bar.style.setProperty("--height",100*count/Math.max(1,field.count())+"%");
            if(reference){
                bar.style.setProperty("--observed",100*reference[i]/observed+"%");
                bar.title+=" · "+translate("Observed")+" "+reference[i];
            }
            chart.append(bar);
        }
        find("#distanceRange").textContent=registered?
            translate("250 nm per bin")+" · "+translate("Observed")+" "+observed:
            "0 — "+bins.length+" µm · "+translate("1 µm per bin");
    }
    function distribution(uniform){
        const key=String(registered)+"/"+uniform;
        if(!fields.has(key))fields.set(key,registered?EndosomeField.hela(seed,uniform):new EndosomeField(seed,uniform));
        field=fields.get(key);
        renderer.setEndosomes(field);
        find("#biased").setAttribute("aria-pressed",String(!uniform));
        find("#uniform").setAttribute("aria-pressed",String(uniform));
        find("#worldInfo small").textContent=(registered?"JRC_HELA-2 · cellPACK · ":"cellPACK 2.1 · ")+field.seed();
        find("#caption").textContent=translate("Deformable vesicles")+" · Ø "+lengthLabel(field.diameter())+
            " · "+field.count()+"/"+field.requested();
        find("#distributionStats").textContent=translate("Mean distance to nucleus")+" · "+lengthLabel(field.average_distance());
        showDistances();
        index=Math.min(index,Math.max(0,field.count()-1));
        focus();
    }
    function scenario(useRegion){
        registered=useRegion;
        index=0;
        view=registered?4:0;
        find("#overview").hidden=!registered;
        find("#registeredNote").hidden=!registered;
        find("#regionCredit").hidden=!registered;
        find("#syntheticNote").hidden=registered;
        find("#registered").setAttribute("aria-pressed",String(registered));
        find("#synthetic").setAttribute("aria-pressed",String(!registered));
        history.replaceState(null,"",registered?"#perinuclear":"#endosomes");
        distribution(registered);
    }
    find("#registered").onclick=()=>scenario(true);
    find("#synthetic").onclick=()=>scenario(false);
    function step(delta){
        if(!field?.count())return;
        index=(index+field.count()+delta)%field.count();
        focus(view>=4?0:view);
    }
    for(const button of panel.querySelectorAll("[data-view]")){
        button.onclick=()=>focus(Number(button.dataset.view));
    }
    find("#priorVesicle").onclick=()=>step(-1);
    find("#nextVesicle").onclick=()=>step(1);
    find("#biased").onclick=()=>distribution(false);
    find("#uniform").onclick=()=>distribution(true);
    return {
        enter(useRegion){
            panel.hidden=false;
            find("#variant").textContent=translate("Change seed");
            scenario(useRegion);
        },
        leave(){
            panel.hidden=true;
            renderer.setEndosomes(null);
            find("#variant").textContent=translate("Another cell");
            history.replaceState(null,"","#cell");
        },
        focus,step,
        label(){
            if(registered && field.outside_region(camera))return translate("Outside region")+" · R";
            const distance=renderer.elevation;
            const side=distance<0?translate("Lumen"):translate("Exterior");
            const nearest=field.nearest(camera);
            if(nearest!==index && Math.abs(distance)<50){
                index=nearest;
                find("#vesicleIndex").textContent=(index+1)+" / "+field.count();
            }
            return translate("Endosome")+" "+(nearest+1)+" · "+side+" · "+lengthLabel(Math.abs(distance));
        }
    };
}
