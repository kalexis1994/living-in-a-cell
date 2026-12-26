import {compileProgram} from "./renderer.js";

export async function liquidRenderer(gl,arm){
    const mist=await compileProgram(gl,"liquid");
    const composite=await compileProgram(gl,"liquid_composite","liquid");
    const fiber=await compileProgram(gl,"fiber_density");
    const fiberLayout=gl.createVertexArray();
    const fiberBuffer=gl.createBuffer();
    gl.bindVertexArray(fiberLayout);
    gl.bindBuffer(gl.ARRAY_BUFFER,fiberBuffer);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0,4,gl.FLOAT,false,16,0);
    gl.vertexAttribDivisor(0,1);
    gl.bindVertexArray(null);
    const screen=gl.createVertexArray();
    const density=gl.createTexture();
    gl.activeTexture(gl.TEXTURE2);
    gl.bindTexture(gl.TEXTURE_3D,density);
    gl.texImage3D(gl.TEXTURE_3D,0,gl.R8,64,128,80,0,gl.RED,gl.UNSIGNED_BYTE,arm.density());
    gl.generateMipmap(gl.TEXTURE_3D);
    gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
    for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T,gl.TEXTURE_WRAP_R]){
        gl.texParameteri(gl.TEXTURE_3D,axis,gl.CLAMP_TO_EDGE);
    }
    gl.activeTexture(gl.TEXTURE0);
    function layer(depth){
        const target=gl.createFramebuffer();
        const texture=gl.createTexture();
        const buffer=depth?gl.createRenderbuffer():null;
        function resize(width,height){
            gl.bindFramebuffer(gl.FRAMEBUFFER,target);
            gl.bindTexture(gl.TEXTURE_2D,texture);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
            for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T])gl.texParameteri(gl.TEXTURE_2D,axis,gl.CLAMP_TO_EDGE);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,width,height,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
            gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture,0);
            if(depth){
                gl.bindRenderbuffer(gl.RENDERBUFFER,buffer);
                gl.renderbufferStorage(gl.RENDERBUFFER,gl.DEPTH_COMPONENT24,width,height);
                gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,buffer);
            }
            gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        }
        return {resize,target,texture};
    }
    const background=layer(false),nearby=layer(true),silhouette=layer(false);
    let w,h;
    function resize(width,height){
        w=Math.ceil(width/6);h=Math.ceil(height/6);
        background.resize(w,h);
        silhouette.resize(w,h);
        nearby.resize(width,height);
    }
    const location=(shader,name)=>gl.getUniformLocation(shader.program,name);
    const densitySlot=location(mist,"density"),isolatedSlot=location(mist,"isolated");
    const waterSlot=location(composite,"water"),nearSlot=location(composite,"nearby");
    const emptySlot=location(composite,"emptyView");
    const drift=location(mist,"time"),flow=location(composite,"time");
    const silhouetteSlot=location(mist,"silhouette");
    const radiusSlot=location(fiber,"horizon"),atomRadiusSlot=location(fiber,"atomHorizon");

    // Accumulate optical thickness once per camera change, even if all atoms
    // are already behind the fog. Only the liquid distortion animates at rest.
    function updateFiber(view,samples){
        gl.bindFramebuffer(gl.FRAMEBUFFER,silhouette.target);
        gl.viewport(0,0,w,h);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        if(samples.length){
            gl.disable(gl.DEPTH_TEST);
            gl.enable(gl.BLEND);
            gl.blendFunc(gl.ONE,gl.ONE);
            gl.bindVertexArray(fiberLayout);
            gl.bindBuffer(gl.ARRAY_BUFFER,fiberBuffer);
            gl.bufferData(gl.ARRAY_BUFFER,samples,gl.DYNAMIC_DRAW);
            fiber.activate(view,gl.canvas.width/gl.canvas.height);
            gl.uniform1f(radiusSlot,arm.density_horizon());
            gl.uniform1f(atomRadiusSlot,arm.fog_horizon());
            gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,samples.length/4);
            gl.bindVertexArray(null);
            gl.disable(gl.BLEND);
            gl.enable(gl.DEPTH_TEST);
        }
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
    }
    const lampSlot=location(mist,"lamp");
    function finish(view,isolated,empty,lamp){
        const {width,height}=gl.canvas;
        const time=performance.now()/1000;
        gl.disable(gl.DEPTH_TEST);
        gl.bindVertexArray(screen);
        gl.bindFramebuffer(gl.FRAMEBUFFER,background.target);
        gl.viewport(0,0,w,h);
        mist.activate(view,width/height);
        gl.activeTexture(gl.TEXTURE3);
        gl.bindTexture(gl.TEXTURE_2D,silhouette.texture);
        gl.uniform1i(silhouetteSlot,3);
        gl.uniform1i(densitySlot,2);
        gl.uniform1i(isolatedSlot,isolated);
        gl.uniform1f(drift,time);
        gl.uniform3fv(lampSlot,lamp);
        gl.drawArrays(gl.TRIANGLES,0,3);
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        gl.viewport(0,0,width,height);
        composite.activate(view,width/height);
        gl.uniform1i(waterSlot,0);
        gl.uniform1i(nearSlot,1);
        gl.uniform1i(emptySlot,empty);
        gl.uniform1f(flow,time);
        gl.activeTexture(gl.TEXTURE1);
        gl.bindTexture(gl.TEXTURE_2D,nearby.texture);
        gl.activeTexture(gl.TEXTURE0);
        gl.bindTexture(gl.TEXTURE_2D,background.texture);
        gl.drawArrays(gl.TRIANGLES,0,3);
        gl.bindVertexArray(null);
        gl.enable(gl.DEPTH_TEST);
    }
    return {resize,updateFiber,finish,target:nearby.target};
}


