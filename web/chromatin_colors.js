import {translate} from "./localization.js";
const molecules=[[translate("DNA"),"37c8c5"],["H2A","cc6946"],["H2B","ffb433"],["H3","cf994f"],["H4","fb788b"]];
const elements=[["C","8f9cad",6],["N","3373ff",7],["O","fa362e",8],["P","ff9117",15],["S","ffde2e",16]];
const chains=["ef9867","b499ff","f56f9f","f8d35d","a0d25c","d97fd9","fa6046","dfbc95","37d9d0","5595ff","80ebe0","96c1ff"]
    .map((hex,i)=>[i<10?String.fromCharCode(65+i):translate("Linker ")+(i===10?"A":"B"),hex]);
const motion=[["0","466bb9"],[translate("0.25"),"50dbc3"],[translate("≥ 0.5 nm"),"ff9d37"]];
const modes=[
    ["natural","Natural",molecules,translate("Element color dominates at close range.")],
    ["elements",translate("Elements · CPK"),elements,translate("Color by chemical element.")],
    ["molecules",translate("Molecules"),molecules,translate("Color by molecule type.")],
    ["chains",translate("Chains"),chains,translate("A–H are histones. I and J form the DNA of 1KX5.")],
    ["activity",translate("Activity"),motion,translate("Center displacement from rest. No transcription.")],
];

export function chromatinColors(gl,program){
    const select=document.getElementById("colorMode");
    const legend=document.getElementById("colorLegend");
    const hint=document.getElementById("colorHint");
    const location=name=>gl.getUniformLocation(program,name);
    const modeSlot=location("colorMode");
    uploadChromatinPalette(gl,program);
    for(const [key,label] of modes)select.add(new Option(label,key));
    function refresh(){
        const [,,entries,description]=modes[select.selectedIndex];
        legend.replaceChildren();
        for(const [name,hex] of entries){
            const item=document.createElement("span");
            item.style.setProperty("--swatch","#"+hex);
            item.textContent=name;
            legend.append(item);
        }
        hint.textContent=description;
        document.getElementById("colorReadout").textContent=select.selectedOptions[0].text;
    }
    select.onchange=refresh;
    refresh();
    return {
        cycle(step){
            select.selectedIndex=(select.selectedIndex+step+modes.length)%modes.length;
            refresh();
        },
        apply(){
            gl.uniform1i(modeSlot,select.selectedIndex);
        }
    };
}

export function uploadChromatinPalette(gl,program){
    const location=name=>gl.getUniformLocation(program,name);
    function upload(name,entries,size=entries.length){
        const values=new Float32Array(size*3);
        entries.forEach(([,hex,slot],i)=>{
            const rgb=parseInt(hex,16);
            values.set([(rgb>>16)/255,((rgb>>8)&255)/255,(rgb&255)/255],3*(slot??i));
        });
        gl.uniform3fv(location(name+"[0]"),values);
    }
    upload("speciesColors",molecules);
    upload("elementColors",elements,17);
    upload("chainColors",chains);
    upload("motionColors",motion);
}
