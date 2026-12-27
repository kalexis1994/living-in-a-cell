import {compileProgram,visibilityRange} from "./renderer.js";

// The same camera-space pass handles instanced molecular coordinates and
// streaming density fields. Grid dimensions are in voxels, distances in nm.
export async function opticalVolumes(gl,lamp){
    const shader=await compileProgram(gl,"optical_volume","liquid");
    const slot=name=>gl.getUniformLocation(shader.program,name);
    const eye=slot("eye"),axes=slot("worldToLocal"),lens=slot("focal");
    const cascadeScale=slot("cascadeScale");
    const palette=slot("palette"),voxel=slot("voxelSize"),near=slot("nearDistance");
    const far=slot("maxDistance"),density=slot("densityScale"),channels=slot("channels");
    const layout=gl.createVertexArray(),target=gl.createFramebuffer(),texture=gl.createTexture();
    let width=0,height=0,previousView,lastReach,lastFocal,lastSurface,active=false;
    const sources=[];
    gl.useProgram(shader.program);
    gl.uniform1i(slot("populations"),11);
    gl.uniform1f(slot("lampPower"),lamp[2]);
    function add(options){
        const field={...options,grid:gl.createTexture(),ready:false};
        sources.push(field);
        previousView=null;
        return data=>{
            previousView=null;
            field.ready=!!data.length;
            if(!field.ready)return;
            gl.activeTexture(gl.TEXTURE11);
            gl.bindTexture(gl.TEXTURE_3D,field.grid);
            const formats={1:[gl.R8,gl.RED],2:[gl.RG8,gl.RG],4:[gl.RGBA8,gl.RGBA]};
            const [storage,format]=formats[field.channels];
            gl.texImage3D(gl.TEXTURE_3D,0,storage,...field.size,0,format,gl.UNSIGNED_BYTE,data);
            // Each cascade averages the same populations in world space.
            gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MAX_LEVEL,2);
            gl.generateMipmap(gl.TEXTURE_3D);
            gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
            for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T,gl.TEXTURE_WRAP_R]){
                gl.texParameteri(gl.TEXTURE_3D,axis,gl.CLAMP_TO_EDGE);
            }
            gl.activeTexture(gl.TEXTURE0);
        };
    }
    function project(view,aspect,focal,surfaceKey,drawSurface,isolated=false){
        const reach=visibilityRange(gl);
        const resized=width!==Math.ceil(gl.canvas.width/3) || height!==Math.ceil(gl.canvas.height/3);
        if(lastSurface===surfaceKey && !resized && previousView && lastReach===reach && lastFocal===focal &&
            view.every((x,i)=>x===previousView[i]))return active?texture:null;
        lastSurface=surfaceKey;
        previousView=view.slice();
        lastReach=reach;
        lastFocal=focal;
        const instances=[];
        for(const field of isolated?[]:sources){
            if(!field.ready)continue;
            const frames=field.frames(aspect,focal);
            for(let i=0;i<frames.length;i+=12){
                instances.push({field,frames,i,distance:Math.hypot(frames[i],frames[i+1],frames[i+2])});
            }
        }
        active=!!drawSurface || instances.length>0;
        if(!active)return null;
        instances.sort((a,b)=>b.distance-a.distance);
        gl.bindFramebuffer(gl.FRAMEBUFFER,target);
        if(resized){
            width=Math.ceil(gl.canvas.width/3);
            height=Math.ceil(gl.canvas.height/3);
            gl.activeTexture(gl.TEXTURE12);
            gl.bindTexture(gl.TEXTURE_2D,texture);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,width,height,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
            for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T])gl.texParameteri(gl.TEXTURE_2D,axis,gl.CLAMP_TO_EDGE);
            gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,texture,0);
        }
        gl.viewport(0,0,width,height);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT);
        gl.disable(gl.DEPTH_TEST);
        gl.enable(gl.BLEND);
        gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
        drawSurface?.();
        gl.bindVertexArray(layout);
        shader.activate(view,aspect);
        gl.uniform1f(lens,focal);
        gl.activeTexture(gl.TEXTURE11);
        for(const {field,frames,i} of instances){
            gl.bindTexture(gl.TEXTURE_3D,field.grid);
            gl.uniform4fv(channels,[1,Number(field.channels>=2),Number(field.channels===4),Number(field.channels===4)]);
            gl.uniformMatrix4x3fv(palette,false,field.palette);
            gl.uniform1f(voxel,field.voxel);
            gl.uniform1f(cascadeScale,field.cascadeScale??1);
            gl.uniform1f(near,field.near);
            gl.uniform1f(far,field.far);
            gl.uniform1f(density,field.density);
            gl.uniform3fv(eye,frames,i,3);
            gl.uniformMatrix3fv(axes,false,frames,i+3,9);
            gl.drawArrays(gl.TRIANGLES,0,3);
        }
        gl.activeTexture(gl.TEXTURE0);
        gl.disable(gl.BLEND);
        gl.enable(gl.DEPTH_TEST);
        gl.bindVertexArray(null);
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        return texture;
    }
    return {add,project};
}
