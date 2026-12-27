// Keep the same unsigned 32-bit world seed across local scene navigation.
const current=new URL(location.href);
const value=current.searchParams.get("seed");
export const worldSeed=value!==null && /^\d+$/.test(value) && Number(value)<=4294967295?Number(value):17;

export function withWorldSeed(destination,seed=worldSeed){
    const url=new URL(destination,location.href);
    url.searchParams.set("seed",String(seed));
    return url;
}

if(current.searchParams.has("seed")){
    for(const link of document.querySelectorAll('a[href]')){
        const url=new URL(link.href);
        if(url.origin===current.origin && (url.pathname.endsWith(".html") || url.pathname.endsWith("/"))){
            link.href=withWorldSeed(url);
        }
    }
}
