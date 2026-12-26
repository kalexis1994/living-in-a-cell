import {compileProgram,sphereBatch} from "./renderer.js";

export async function createWorldRenderer(canvas,world,seed){
    const gl=canvas.getContext("webgl2",{antialias:true});
    if(!gl) throw Error("WebGL2 no está disponible");
    const particles=await compileProgram(gl,"landmark","atom");
    const shell=await compileProgram(gl,"compartment");
    const drawScene=sphereBatch(gl,world.world_scenery(seed));
    const drawTranslation=sphereBatch(gl);
    const haze=gl.getUniformLocation(particles.program,"haze");
    const particleLens=gl.getUniformLocation(particles.program,"focal");
    const shellLens=gl.getUniformLocation(shell.program,"focal");
    const radius=gl.getUniformLocation(shell.program,"radius");
    const color=gl.getUniformLocation(shell.program,"tint");
    gl.enable(gl.DEPTH_TEST);
    gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
    const inside=gl.getUniformLocation(shell.program,"inside");
    function surface(nuclear,size,tint){
        const layout=gl.createVertexArray();
        gl.bindVertexArray(layout);
        gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
        const vertices=world.surface(seed,nuclear);
        gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STATIC_DRAW);
        for(const index of [0,1]){
            gl.enableVertexAttribArray(index);
            gl.vertexAttribPointer(index,3,gl.FLOAT,false,24,index*12);
        }
        return ()=>{
            gl.bindVertexArray(layout);
            gl.uniform1i(inside,world.inside_boundary(seed,nuclear));
            gl.uniform1f(radius,size);
            gl.uniform3fv(color,tint);
            gl.drawArrays(gl.TRIANGLE_STRIP,0,vertices.length/6);
        };
    }
    const nuclearEnvelope=surface(true,world.nuclear_radius(),[.46,.36,.86]);
    const plasmaMembrane=surface(false,world.cell_radius(),[.22,.72,.77]);
    return (view,focal,time)=>{
        const ratio=Math.min(devicePixelRatio,2);
        const width=Math.round(canvas.clientWidth*ratio);
        const height=Math.round(canvas.clientHeight*ratio);
        if(canvas.width!==width || canvas.height!==height){
            canvas.width=width;
            canvas.height=height;
        }
        gl.viewport(0,0,width,height);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        particles.activate(view,width/height);
        gl.uniform1f(particleLens,focal);
        const nearFeature = Math.min(world.distance(),world.ribosome_distance());
        gl.uniform1f(haze,Math.min(.0013,.39/Math.max(1,nearFeature)));
        drawScene();
        if(world.ribosome_distance()<1800) drawTranslation(world.translation(time));
        shell.activate(view,width/height);
        gl.uniform1f(shellLens,focal);
        gl.bindVertexArray(null);
        gl.enable(gl.BLEND);
        gl.depthMask(false);
        nuclearEnvelope();
        plasmaMembrane();
        gl.depthMask(true);
        gl.disable(gl.BLEND);
    };
}



