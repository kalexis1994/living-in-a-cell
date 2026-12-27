import {translate} from "./localization.js";
import {cameraLens,compileProgram, sphereBatch} from "./renderer.js";

// A segment always retains its original atom interval. Visibility never changes IDs.
function visible(bounds,view,aspect,focal) {
    const [x,y,z,radius] = bounds;
    const transformed = row => view[row]*x+view[row+4]*y+view[row+8]*z+view[row+12];
    const depth = -transformed(2);
    const inside = (coordinate,slope) => Math.abs(coordinate)<=depth*slope+radius*Math.hypot(1,slope);
    return depth+radius>0 && inside(transformed(0),aspect/focal) && inside(transformed(1),1/focal);
}

function bindTexture(gl,unit) {
    gl.activeTexture(gl.TEXTURE0+unit);
    gl.bindTexture(gl.TEXTURE_2D,gl.createTexture());
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
}

export async function molecularRenderer(canvas, dna, spheres) {
    const gl = canvas.getContext("webgl2", {antialias:true});
    if (!gl) throw Error(translate("This scene requires WebGL2."));
    const lens=await cameraLens(gl);
    const atoms = await compileProgram(gl,"atom");
    const atomCount = spheres.length/7;
    const neighborCount = dna.neighbor_count();
    const rows = Math.ceil(atomCount/16);
    const indices = new Uint32Array(rows*16*neighborCount);
    indices.set(dna.neighbor_indices());
    bindTexture(gl,0);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.R32UI,16*neighborCount,rows,0,gl.RED_INTEGER,gl.UNSIGNED_INT,indices);
    bindTexture(gl,1);
    const coordinates = new Float32Array(Math.ceil(atomCount/128)*128*4);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,128,coordinates.length/512,0,gl.RGBA,gl.FLOAT,null);
    gl.enable(gl.DEPTH_TEST);
    gl.useProgram(atoms.program);
    const uniform = name => gl.getUniformLocation(atoms.program,name);
    gl.uniform1i(uniform("positions"),1);
    gl.uniform1i(uniform("neighborCount"),neighborCount);
    const firstAtom = uniform("firstAtom");
    const focalLength = uniform("focal");
    const selection = uniform("selected");
    const focalPixels = uniform("focalPixels");
    const shadows = uniform("contrast");
    const inFluid = uniform("inFluid");
    let bounds = dna.segment_bounds();
    const batches = Array.from({length:bounds.length/6},(_,index)=>{
        const [, , , , start,end] = bounds.subarray(index*6);
        return sphereBatch(gl,spheres.subarray(start*7,end*7));
    });
    let lastSelection;
    return (view,focal,selected,contrast,scope,moved,overlay=false) => {
        const ratio = Math.min(devicePixelRatio,2);
        const width = Math.round(canvas.clientWidth*ratio);
        const height = Math.round(canvas.clientHeight*ratio);
        if (canvas.width !== width || canvas.height !== height) {
            canvas.width = width;
            canvas.height = height;
        }
        gl.viewport(0,0,width,height);
        if (!overlay) lens.begin();
        if (!overlay) gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
        atoms.activate(view,width/height);
        gl.uniform1f(focalLength,focal);
        gl.uniform1f(focalPixels,height*focal/2);
        gl.uniform1i(selection,selected);
        gl.uniform1f(shadows,contrast);
        gl.uniform1i(inFluid,overlay);
        const key = selected + scope;
        if (moved) bounds = dna.segment_bounds();
        let firstRow = Infinity;
        let endRow = 0;
        batches.forEach((draw,index)=>{
            if (key===lastSelection && !(moved && dna.updated_segment(index))) return;
            const start = bounds[index*6+4];
            const end = bounds[index*6+5];
            const data = dna.segment_data(index,selected,scope);
            spheres.set(data,start*7);
            draw.upload(data);
            for (let id=start;id<end;id++) {
                for (let channel=0;channel<4;channel++) coordinates[4*id+channel]=spheres[7*id+channel];
            }
            firstRow=Math.min(firstRow,Math.floor(start/128));
            endRow=Math.max(endRow,Math.ceil(end/128));
        });
        if (endRow>firstRow) gl.texSubImage2D(gl.TEXTURE_2D,0,0,firstRow,128,endRow-firstRow,
            gl.RGBA,gl.FLOAT,coordinates.subarray(firstRow*512,endRow*512));
        lastSelection=key;
        batches.forEach((draw,index)=>{
            const segment=bounds.subarray(index*6,index*6+6);
            if (!visible(segment,view,width/height,focal)) return;
            gl.uniform1i(firstAtom,segment[4]);
            draw();
        });
        if (!overlay) lens.present();
    };
}
// Intersect the same spheres as the fragment shader, nearest visible surface first.
export function pickAtom(spheres,view,x,y,focal) {
    const direction = [(2*x-innerWidth)/innerHeight,(innerHeight-2*y)/innerHeight,-focal];
    const length = Math.hypot(...direction);
    const ray = direction.map(value=>value/length);
    let closest = Infinity;
    let result = -1;
    for (let offset=0;offset<spheres.length;offset+=7) {
        const center = [0,1,2].map(row=>view[row]*spheres[offset]+view[row+4]*spheres[offset+1]+
            view[row+8]*spheres[offset+2]+view[row+12]);
        const along = center.reduce((sum,value,index)=>sum+value*ray[index],0);
        const delta = spheres[offset+3]**2 - center.reduce((sum,value,index)=>sum+(value-along*ray[index])**2,0);
        if (delta<0) continue;
        const distance = along-Math.sqrt(delta);
        if (distance>0.005 && distance<closest) {
            closest = distance;
            result = offset/7;
        }
    }
    return result;
}




