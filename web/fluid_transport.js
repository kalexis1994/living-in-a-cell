import {compileProgram} from "./renderer.js";

// Reuse a single texture unit for depth and successive light orders.
// The molecular catalog and all instance buffers remain untouched.
export async function fluidTransport(gl,layer,configureLayers){
    const incident=await compileProgram(gl,"fluid_incident","liquid");
    const scatter=await compileProgram(gl,"fluid_scatter","liquid");
    const first=layer(false),second=layer(false);
    const unit=5;
    const configure=configureLayers(incident);
    const lens=gl.getUniformLocation(incident.program,"focal");
    const finalOrder=gl.getUniformLocation(scatter.program,"finalOrder");
    gl.useProgram(incident.program);
    gl.uniform1i(gl.getUniformLocation(incident.program,"sceneDepth"),unit);
    gl.useProgram(scatter.program);
    gl.uniform1i(gl.getUniformLocation(scatter.program,"previousOrder"),unit);
    let width,height;
    function resize(w,h){
        const divisor=Math.max(6,Math.ceil(Math.max(w,h)/384));
        width=Math.ceil(w/divisor);
        height=Math.ceil(h/divisor);
        first.resize(width,height);
        second.resize(width,height);
    }
    function pass(source,destination){
        gl.bindFramebuffer(gl.FRAMEBUFFER,destination.target);
        gl.bindTexture(gl.TEXTURE_2D,source);
        gl.drawArrays(gl.TRIANGLES,0,3);
    }
    function render(view,focal,empty,depth){
        const aspect=gl.canvas.width/gl.canvas.height;
        gl.viewport(0,0,width,height);
        gl.activeTexture(gl.TEXTURE0+unit);
        incident.activate(view,aspect);
        configure(empty);
        gl.uniform1f(lens,focal);
        pass(depth,first);
        scatter.activate(view,aspect);
        gl.uniform1i(finalOrder,false);
        pass(first.texture,second);
        gl.uniform1i(finalOrder,true);
        pass(second.texture,first);
        gl.bindTexture(gl.TEXTURE_2D,first.texture);
        gl.activeTexture(gl.TEXTURE0);
    }
    return {resize,render,unit};
}
