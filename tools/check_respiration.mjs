import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {gunzipSync} from "node:zlib";
import init,{AtpSynthase,ComplexI,Explorer,PlasmaMembrane,WorldScenery} from "../web/pkg/living_in_a_cell.js";

const asset=path=>readFileSync(new URL("../web/"+path,import.meta.url));
const structure=id=>gunzipSync(asset("structures/"+id+".cif.gz")).toString();
await init({module_or_path:asset("pkg/living_in_a_cell_bg.wasm")});
const scenery=new WorldScenery(17);
const camera=new Explorer();
const layer=PlasmaMembrane.mitochondrial_layer(scenery,0);
const enzyme=new ComplexI(structure("5XTD"));
const motor=new AtpSynthase(structure("6ZPO"));
layer.attach_complex_i(enzyme);
layer.attach_synthase(motor);
scenery.visit_mitochondrion(camera,"electrons");
const initial=enzyme.redox_sites(layer,0);
assert.equal(initial.length,146*7);
for(let step=0;step<20;step++){
    const time=(step+0.5)*0.95;
    const carrier=Math.min(8,step%10);
    const delivered=Math.floor(step/10);
    assert.deepEqual([...enzyme.redox_state(time)],[carrier,1+delivered,delivered+Number(carrier===8)]);
    const sites=enzyme.redox_sites(layer,time);
    assert.ok(sites.every((v,i)=>Number.isFinite(v) && (i%7>=4 || v===initial[i])));
    if(step===1)assert.notDeepEqual(sites,initial);
}
assert.deepEqual(enzyme.redox_sites(layer,19),initial);
scenery.visit_mitochondrion(camera,"synthase");
const view=(part,time)=>motor.part_view(layer,camera,part,time,0);
const start=view(1,0);
const visible=motor.visible_motors(layer,camera,1.6,2.1,0);
assert.ok(visible.length>=4 && visible.length<layer.motor_count()*2);
assert.equal(visible[0],0);
assert.ok(visible[3]>0);
console.log(layer.motor_count(),"ATP synthases,",visible.length/2,"in the frustum");
const cloud=motor.density_samples(layer,camera);
assert.ok(cloud.length>0 && cloud.length%4===0 && cloud.every(Number.isFinite));
assert.deepEqual(view(5,0),view(5,0.2));
assert.notDeepEqual(view(5,1),view(1,1));
assert.deepEqual(view(0,0),view(0,3));
assert.notDeepEqual(view(1,3),start);
assert.deepEqual(view(1,12),start);
assert.deepEqual([...motor.motor_state(12).slice(0,3)],[0,8,3]);
for(let i=0;i<6;i++){
    const atoms=motor.part(i);
    assert.ok(atoms.length>0 && atoms.every(Number.isFinite));
}
for(let i=0;i<120;i++){
    const atoms=motor.substrates(i/10);
    assert.ok(atoms.length>=71*7 && atoms.every(Number.isFinite));
}
for(const station of ["rotor","catalysis","outer","synthase"]){
    scenery.visit_mitochondrion(camera,station);
}
assert.deepEqual(view(1,12),start);
assert.deepEqual(motor.substrates(12),motor.substrates(0));
console.log("Electron relay, rotor, product counts and re-entry passed.");
