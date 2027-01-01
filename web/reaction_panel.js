import {translate,locale} from "./localization.js";

const path=["FMN","N3","N1b","N4","N5","N6a","N6b","N2","Q"];
const motorStages=["ADP + Pi","Synthesis","Release"];

export function reactionPanel(){
    const panel=document.querySelector("#reaction");
    const title=panel.querySelector("b"),detail=panel.querySelector("span");
    const track=document.querySelector("#reactionTrack");
    const force=panel.querySelector("#motiveForce");
    const components=panel.querySelector("#gradientParts");
    const acidity=new Intl.NumberFormat(locale,{minimumFractionDigits:2,maximumFractionDigits:2});
    force.title=translate("Proton motive force");
    const count=document.querySelector("#motorCount");
    const caption=document.querySelector("#caption");
    let mode="",last="";
    function show(text){if(caption.textContent!==text)caption.textContent=text;}
    return {
        select(station,renderer){
            mode=station==="ribbon"?"ribbon":["synthase","rotor","catalysis"].includes(station)?"motor":station==="electrons"?"electrons":"";
            renderer.selectRespiration(mode);
            document.querySelector("#motorSource").hidden=mode!=="motor" && mode!=="ribbon";
            panel.hidden=true;
            last="";
            track.replaceChildren(...(mode==="motor"?motorStages:path).map(()=>document.createElement("span")));
        },
        update(renderer){
            const data=renderer.reactionState;
            panel.hidden=!data;
            const population=renderer.motorCount;
            const estimate=population?population/2+" "+translate("modeled pairs"):"";
            if(count.textContent!==estimate)count.textContent=estimate;
            if(mode==="ribbon"){
                show(translate("Gold rotors inside ATP synthase pairs. Estimated placement and abundance per mitochondrion."));
                return;
            }
            if(renderer.complexStatus!=="ready"){
                show(translate(renderer.complexStatus==="failed"?"Structure unavailable. Retrying…":"Loading molecular structure…"));
                return;
            }
            if(!mode){
                show(translate("Human complex I · 66,789 atoms. Simulated placement in the inner membrane. Teal lipids surround the membrane arm."));
                return;
            }
            show(translate(mode==="motor"?
                "Bovine ATP synthase · slowed model. Turquoise marks H⁺, gold the rotor and released ATP. The shell is dimmed.":
                "Tunneling · slowed model. Gold marks electron occupancy. Human 5XTD with Q10 fitted from bovine 7QSK."));
            if(!data)return;
            const [,,millivolts,voltage,deltaPh]=renderer.gradient;
            const reading="Δp "+millivolts.toFixed(0)+" mV";
            const parts="Δψ "+voltage.toFixed(0)+" mV  ·  ΔpH "+acidity.format(deltaPh);
            if(force.textContent!==reading)force.textContent=reading;
            if(components.textContent!==parts)components.textContent=parts;
            const key=Array.from(data,Math.floor).join("/");
            if(key===last)return;
            last=key;
            if(mode==="electrons"){
                const [index,electron,received]=data;
                title.textContent="e⁻ "+electron+"/2   ·   "+(index===8?(received===2?"Q + 2 e⁻ + 2 H⁺ → QH₂":translate("Semiquinone")):path[index]+" → "+path[index+1]);
                detail.textContent=received===2?translate("Ubiquinol"):translate("Ubiquinone")+" · "+received+"/2 e⁻";
                Array.from(track.children).forEach((node,i)=>{
                    node.textContent=i===8 && received===2?"QH₂":path[i];
                    node.className=i===index?"current":i<index?"passed":"";
                });
            }else{
                title.textContent=translate("Rotor")+" · "+Math.floor(data[0])+"°";
                detail.textContent=Math.floor(data[1])+" H⁺   ·   "+Math.floor(data[2])+" ATP";
                Array.from(track.children).forEach((node,i)=>{
                    const phase=Math.floor(data[i+3]);
                    node.textContent="β"+(i+1)+" · "+translate(motorStages[phase]);
                    node.className=["","passed","current"][phase];
                });
            }
        }
    };
}
