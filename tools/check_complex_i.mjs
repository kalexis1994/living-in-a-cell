// Run after rebuilding the viewer with node tools/check_complex_i.mjs.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {gunzipSync} from "node:zlib";
import init,{ComplexI,Explorer,PlasmaMembrane,WorldScenery} from "../web/pkg/living_in_a_cell.js";

const asset=path=>readFileSync(new URL("../web/"+path,import.meta.url));
await init({module_or_path:asset("pkg/living_in_a_cell_bg.wasm")});
const protein=new ComplexI(gunzipSync(asset("structures/5XTD.cif.gz")).toString());
assert.equal(protein.source_site(65596),"5XTD 65596 TA A 501 SF4 FE1");
const scenery=new WorldScenery(17);
const camera=new Explorer();
const layer=PlasmaMembrane.mitochondrial_layer(scenery,0);
const atoms=protein.instances(layer);
assert.equal(atoms.length,66789*7);
assert.ok(atoms.every(Number.isFinite));

// Check all cofactor separations against the original nm centroids in
// docs/mitochondria.md. The fixture lists source atom IDs in serial order.
const cofactors=[
    [65596,8,20.683,14.759,35.247], [65604,31,20.879,14.129,36.411],
    [65635,8,19.974,16.300,31.428], [65643,8,20.718,16.461,30.572],
    [65703,8,21.518,16.859,29.530], [65794,8,20.357,15.977,33.074],
    [65802,8,20.072,16.194,34.213], [65810,4,21.329,15.954,34.718],
    [65814,4,19.643,13.004,35.924]
];
const centers=cofactors.map(([first,count])=>{
    const point=[0,0,0];
    for(let id=first;id<first+count;id++){
        for(let axis=0;axis<3;axis++)point[axis]+=atoms[(id-1)*7+axis]/count;
    }
    return point;
});
const distance=(a,b)=>Math.hypot(...a.map((v,i)=>v-b[i]));
for(let i=0;i<centers.length;i++){
    for(let j=0;j<i;j++){
        const expected=distance(cofactors[i].slice(2),cofactors[j].slice(2));
        assert.ok(Math.abs(distance(centers[i],centers[j])-expected)<0.002);
    }
}

// Independent 1 nm bins over the actual CPK sphere coordinates. Compare
// against CPU lipid positions to include thermal and lateral displacements.
const bins=new Map();
const key=(x,y,z)=>x+32768*(y+32768*z);
for(let i=0;i<atoms.length;i+=7){
    const cell=key(Math.floor(atoms[i]),Math.floor(atoms[i+1]),Math.floor(atoms[i+2]));
    if(!bins.has(cell))bins.set(cell,[]);
    bins.get(cell).push(i);
}
function minimumGap(lipids){
    let gap=Infinity;
    for(let i=0;i<lipids.length;i+=7){
        const x=lipids[i],y=lipids[i+1],z=lipids[i+2];
        for(let a=Math.floor(x-.6);a<=Math.floor(x+.6);a++)
        for(let b=Math.floor(y-.6);b<=Math.floor(y+.6);b++)
        for(let c=Math.floor(z-.6);c<=Math.floor(z+.6);c++){
            const neighbors=bins.get(key(a,b,c));
            if(!neighbors)continue;
            for(const j of neighbors){
                const d=Math.hypot(x-atoms[j],y-atoms[j+1],z-atoms[j+2]);
                gap=Math.min(gap,d-lipids[i+3]-atoms[j+3]);
            }
        }
    }
    return gap;
}
scenery.visit_mitochondrion(camera,"interface");
const initial=layer.particles(camera,8,1.77,2.1);
assert.ok(minimumGap(initial)<0);
layer.attach_complex_i(protein);
let elapsed=8;
for(const station of ["interface","complex","matrix-arm","interface"]){
    scenery.visit_mitochondrion(camera,station);
    assert.equal(layer.mitochondrial_region(camera),"Mitochondrial matrix");
    for(const dt of [0,0.02,0.02,0.03]){
        elapsed+=dt;
        const lipids=layer.particles(camera,elapsed,1.77,2.1);
        const gap=minimumGap(lipids);
        if(station==="interface")assert.ok(Number.isFinite(gap) && gap<0.25, "Unexpected interface gap of "+gap+" nm");
        assert.ok(gap>=0,"Unexpected lipid overlap at "+station+": "+gap+" nm");
    }
}
console.log("5XTD identity, insertion, motion and re-entry passed.");
