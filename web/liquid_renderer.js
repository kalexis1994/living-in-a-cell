import {fluidTransport} from "./fluid_transport.js";
import {cameraLens,compileProgram} from "./renderer.js";

export async function liquidRenderer(gl,source,volume={size:[160,160,128],origin:[.2,.5,.5],voxel:16}){
    // Keep the DNA inspector's integer and floating point textures on units 0 and 1.
    const lens=await cameraLens(gl,{depth:false});
    const waterUnit=7,geometryUnit=8;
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
    gl.texImage3D(gl.TEXTURE_3D,0,gl.R8,...volume.size,0,gl.RED,gl.UNSIGNED_BYTE,source.density());
    gl.generateMipmap(gl.TEXTURE_3D);
    gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
    for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T,gl.TEXTURE_WRAP_R]){
        gl.texParameteri(gl.TEXTURE_3D,axis,gl.CLAMP_TO_EDGE);
    }
    gl.activeTexture(gl.TEXTURE0);
    function layer(depth){
        const target=gl.createFramebuffer();
        const texture=gl.createTexture();
        const depthTexture=depth?gl.createTexture():null;
        function resize(width,height){
            gl.activeTexture(gl.TEXTURE7);
            gl.bindFramebuffer(gl.FRAMEBUFFER,target);
            gl.bindTexture(gl.TEXTURE_2D,texture);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
            for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T])gl.texParameteri(gl.TEXTURE_2D,axis,gl.CLAMP_TO_EDGE);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,width,height,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
            gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture,0);
            if(depth){
                gl.bindTexture(gl.TEXTURE_2D,depthTexture);
                gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
                gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
                gl.texImage2D(gl.TEXTURE_2D,0,gl.DEPTH_COMPONENT24,width,height,0,
                    gl.DEPTH_COMPONENT,gl.UNSIGNED_INT,null);
                gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.TEXTURE_2D,depthTexture,0);
            }
            gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        }
        return {resize,target,texture,depthTexture};
    }
    const background=layer(false),nearby=layer(true),silhouette=layer(false);
    // In the cell, project the local chain in front of the distant volume.
    const foreground=volume.separateFiber?layer(false):null;
    let hasFiber=false;
    let w,h;
    function resize(width,height){
        w=Math.ceil(width/6);h=Math.ceil(height/6);
        background.resize(w,h);
        silhouette.resize(w,h);
        foreground?.resize(w*2,h*2);
        nearby.resize(width,height);
        transport?.resize(width,height);
        gl.activeTexture(gl.TEXTURE0);
    }
    const location=(shader,name)=>gl.getUniformLocation(shader.program,name);
    gl.useProgram(mist.program);
    gl.uniform3fv(location(mist,"volumeOrigin"),volume.origin);
    gl.uniform1f(location(mist,"voxelSize"),volume.voxel);
    const mistLens=location(mist,"focal"),fiberLens=location(fiber,"focal");
    const densitySlot=location(mist,"density"),isolatedSlot=location(mist,"isolated");
    let volumeImage=null;
    function configureLayers(shader){
        const emptySlot=location(shader,"emptyView");
        const volumeSlot=location(shader,"hasVolumeImage");
        const fiberSlot=location(shader,"hasFiber");
        gl.useProgram(shader.program);
        gl.uniform1i(location(shader,"water"),waterUnit);
        gl.uniform1i(location(shader,"nearby"),geometryUnit);
        gl.uniform1i(location(shader,"fiberImage"),3);
        gl.uniform1i(location(shader,"volumeImage"),12);
        return empty=>{
            gl.uniform1i(emptySlot,empty);
            gl.uniform1i(volumeSlot,!!volumeImage);
            gl.uniform1i(fiberSlot,hasFiber);
        };
    }
    const transport=new URLSearchParams(window.location.search).get("transport")==="off"
        ? null : await fluidTransport(gl,layer,configureLayers);
    const configureComposite=configureLayers(composite);
    const useTransport=location(composite,"useTransport");
    gl.uniform1i(location(composite,"transport"),transport?.unit??waterUnit);
    const compositeLens=location(composite,"focal");
    // Read the receiver depth directly and filter blocker comparisons on the same texture.
    const contactSampler=gl.createSampler();
    gl.samplerParameteri(contactSampler,gl.TEXTURE_COMPARE_MODE,gl.COMPARE_REF_TO_TEXTURE);
    gl.samplerParameteri(contactSampler,gl.TEXTURE_COMPARE_FUNC,gl.GREATER);
    gl.samplerParameteri(contactSampler,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
    gl.samplerParameteri(contactSampler,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
    gl.uniform1i(location(composite,"sceneDepth"),13);
    gl.uniform1i(location(composite,"blockerDepth"),2);
    const drift=location(mist,"time"),flow=location(composite,"time");
    const silhouetteSlot=location(mist,"silhouette");
    const radiusSlot=location(fiber,"horizon"),atomRadiusSlot=location(fiber,"atomHorizon");

    const fiberPass=location(fiber,"foregroundFiber");
    const lipidSlot=location(fiber,"lipidDensity");
    // Project molecular sites into the same optical thickness buffer.
    function updateFiber(view,samples,focal=1.35,drawSilhouettes,membranes=[],projection=null,proteins=null,complexDensity=null){
        volumeImage=projection;
        gl.bindFramebuffer(gl.FRAMEBUFFER,silhouette.target);
        gl.viewport(0,0,w,h);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        function accumulate(sites,horizon,atomHorizon,lipidDensity){
            if(!sites.length)return;
            gl.disable(gl.DEPTH_TEST);
            gl.enable(gl.BLEND);
            gl.blendFunc(gl.ONE,gl.ONE);
            gl.bindVertexArray(fiberLayout);
            gl.bindBuffer(gl.ARRAY_BUFFER,fiberBuffer);
            gl.bufferData(gl.ARRAY_BUFFER,sites,gl.DYNAMIC_DRAW);
            fiber.activate(view,gl.canvas.width/gl.canvas.height);
            gl.uniform1f(fiberLens,focal);
            gl.uniform1f(radiusSlot,horizon);
            gl.uniform1f(atomRadiusSlot,atomHorizon);
            gl.uniform1i(lipidSlot,lipidDensity);
            gl.uniform1i(fiberPass,hasFiber && !lipidDensity);
            gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,4,sites.length/4);
            gl.bindVertexArray(null);
            gl.disable(gl.BLEND);
            gl.enable(gl.DEPTH_TEST);
        }
        hasFiber=!!foreground && (samples.length>0 || !!proteins || !!complexDensity);
        if(hasFiber){
            gl.bindFramebuffer(gl.FRAMEBUFFER,foreground.target);
            gl.viewport(0,0,w*2,h*2);
            gl.clear(gl.COLOR_BUFFER_BIT);
        }
        accumulate(samples,source.density_horizon(),source.fog_horizon(),false);
        for(const field of [proteins,complexDensity]){
            if(field)accumulate(field.density_samples(),field.density_horizon(),field.atom_horizon(),false);
        }
        if(hasFiber){
            gl.bindFramebuffer(gl.FRAMEBUFFER,silhouette.target);
            gl.viewport(0,0,w,h);
        }

        for(const membrane of membranes)accumulate(membrane.density_samples(),membrane.density_horizon(),membrane.atom_horizon(),true);
        if(drawSilhouettes){
            // Blue accumulates particle coverage, alpha accumulates membranes.
            // Each channel stores 1 - product(1 - opacity) independently.
            gl.disable(gl.DEPTH_TEST);
            gl.enable(gl.BLEND);
            gl.blendFuncSeparate(gl.ONE,gl.ONE_MINUS_SRC_COLOR,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
            drawSilhouettes();
            gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
            gl.disable(gl.BLEND);
            gl.enable(gl.DEPTH_TEST);
        }
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
    }
    const lampSlot=location(mist,"lamp");
    function finish(view,isolated,empty,lamp,focal=1.35,time=performance.now()/1000){
        const {width,height}=gl.canvas;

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
        gl.uniform1f(mistLens,focal);
        gl.uniform3fv(lampSlot,lamp);
        gl.drawArrays(gl.TRIANGLES,0,3);
        gl.bindTexture(gl.TEXTURE_2D,hasFiber?foreground.texture:silhouette.texture);
        gl.activeTexture(gl.TEXTURE12);
        gl.bindTexture(gl.TEXTURE_2D,volumeImage??background.texture);
        gl.activeTexture(gl.TEXTURE0+geometryUnit);
        gl.bindTexture(gl.TEXTURE_2D,nearby.texture);
        gl.activeTexture(gl.TEXTURE0+waterUnit);
        gl.bindTexture(gl.TEXTURE_2D,background.texture);
        gl.activeTexture(gl.TEXTURE0);
        const illuminated=!!transport && lamp[2]>0;
        if(illuminated)transport.render(view,focal,empty,nearby.depthTexture);
        gl.activeTexture(gl.TEXTURE13);
        gl.bindTexture(gl.TEXTURE_2D,nearby.depthTexture);
        gl.activeTexture(gl.TEXTURE2);
        gl.bindTexture(gl.TEXTURE_2D,nearby.depthTexture);
        gl.bindSampler(2,contactSampler);
        gl.activeTexture(gl.TEXTURE0);
        lens.begin();
        gl.viewport(0,0,width,height);
        composite.activate(view,width/height);
        configureComposite(empty);
        gl.uniform1f(compositeLens,focal);
        gl.uniform1i(useTransport,illuminated);
        gl.uniform1f(flow,time);
        gl.drawArrays(gl.TRIANGLES,0,3);
        gl.bindSampler(2,null);
        lens.present();
        gl.bindVertexArray(null);
        gl.enable(gl.DEPTH_TEST);
    }
    return {resize,updateFiber,finish,target:nearby.target};
}


