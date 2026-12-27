import spanish from "./locales/es.js";

const preference="living-in-a-cell.language";
const language=globalThis.localStorage?.getItem(preference)==="en"?"en":"es";
export const locale=language==="es"?"es-ES":"en-US";

export function translate(message){
    return language==="es" && Object.hasOwn(spanish,message)?spanish[message]:message;
}

// Only replace vocabulary from the two Rust description formats. PDB atom
// names, chain letters, residue numbers and serials remain unchanged.
export function localizeIdentity(description){
    return description.replace(/\b(?:Generated linker DNA|Nitrogenous base|Carbon|Oxygen|Nitrogen|Phosphorus|Adenine|Cytosine|Guanine|Thymine|Phosphate|Deoxyribose|Chain|Radius|serial|pair|chain)\b/g,translate);
}

export function localizeMarkup(root){
    if(language==="en")return;
    const walker=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);
    while(walker.nextNode()){
        const node=walker.currentNode;
        if(node.parentElement?.matches("style,script"))continue;
        const source=node.data.trim();
        if(source && Object.hasOwn(spanish,source))node.data=node.data.replace(source,translate(source));
    }
    for(const attribute of ["aria-label","title"]){
        for(const element of root.querySelectorAll("["+attribute+"]")){
            element.setAttribute(attribute,translate(element.getAttribute(attribute)));
        }
    }
}

if(typeof document!=="undefined"){
    document.documentElement.lang=language;
    localizeMarkup(document);
    const selector=document.getElementById("language");
    if(selector){
        selector.value=language;
        selector.onchange=()=>{
            localStorage.setItem(preference,selector.value);
            location.reload();
        };
    }
}
