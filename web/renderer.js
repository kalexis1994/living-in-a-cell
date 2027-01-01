import {translate} from "./localization.js";
// Pages embeds the small shader library. Development and standalone labs
// can still read individual files directly from the source tree.
const shaderSources=JSON.parse(document.getElementById("shaderSources")?.textContent??"{}");
async function shaderSource(path){
    if(Object.hasOwn(shaderSources,path))return shaderSources[path];
    const response=await fetch(path);
    if(!response.ok)throw Error("Cannot load shader "+path);
    return response.text();
}

async function loadShader(gl, type, path, defines="") {
    const shader = gl.createShader(type);
    let source=await shaderSource(path);
    for(const [include,file] of source.matchAll(/^#include "([a-z_]+\.glsl)"/gm)){
        source=source.replace(include,await shaderSource("shaders/"+file));
    }
    if(defines)source=source.replace("#version 300 es","#version 300 es\n"+defines);
    gl.shaderSource(shader,source);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(shader));
    return shader;
}

export function sphereBatch(gl, data) {
    const layout = gl.createVertexArray();
    const buffer = gl.createBuffer();
    gl.bindVertexArray(layout);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    if (data) gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    const floatsPerSphere = 7;
    for (const [location, size, offset] of [[0,4,0],[1,3,4]]) {
        gl.enableVertexAttribArray(location);
        gl.vertexAttribPointer(location, size, gl.FLOAT, false, floatsPerSphere*4, offset*4);
        gl.vertexAttribDivisor(location, 1);
    }
    let instanceCount = data ? data.length / floatsPerSphere : 0;
    function drawBuffered() {
        if (!instanceCount) return;
        gl.bindVertexArray(layout);
        gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, instanceCount);
    }
    function draw(instances = data) {
        instanceCount = instances.length / floatsPerSphere;
        if (instances !== data) {
            gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
            gl.bufferData(gl.ARRAY_BUFFER, instances, gl.DYNAMIC_DRAW);
        }
        drawBuffered();
    }
    draw.replay = drawBuffered;
    draw.store = instances => {
        instanceCount = instances.length / floatsPerSphere;
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
        gl.bufferData(gl.ARRAY_BUFFER,instances,gl.STATIC_DRAW);
    };
    draw.upload = instances => {
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferSubData(gl.ARRAY_BUFFER,0,instances);
    };
    return draw;
}

export async function createRenderer(canvas, scenery, nucleusRadius) {
    const gl = canvas.getContext("webgl2", {antialias:false});
    if (!gl) throw Error(translate("WebGL2 unavailable. Check graphics acceleration."));
    const lens = await cameraLens(gl);
    const spheres = await compileProgram(gl, "sphere");
    const envelope = await compileProgram(gl, "envelope");
    gl.useProgram(envelope.program);
    gl.uniform1f(gl.getUniformLocation(envelope.program, "radius"), nucleusRadius);
    gl.enable(gl.DEPTH_TEST);
    gl.blendFuncSeparate(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA, gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    const drawScenery = sphereBatch(gl, scenery);
    const drawActivity = sphereBatch(gl);
    return (view, activity) => {
        const ratio = Math.min(devicePixelRatio, 1.5);
        const width = Math.round(canvas.clientWidth*ratio);
        const height = Math.round(canvas.clientHeight*ratio);
        if (canvas.width !== width || canvas.height !== height) {
            canvas.width = width;
            canvas.height = height;
        }
        lens.begin();
        gl.viewport(0,0,width,height);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
        spheres.activate(view, width/height);
        drawScenery();
        drawActivity(activity);
        envelope.activate(view, width/height);
        gl.bindVertexArray(null);
        gl.enable(gl.BLEND);
        gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
        gl.disable(gl.BLEND);
        lens.present();
    };
}

export function visibilityRange(gl){
    return gl.canvas.ownerDocument?.getElementById("visibilityRange")?.valueAsNumber??320;
}

export async function compileProgram(gl, name, vertex = name, vertexDefines="") {
    const program = gl.createProgram();
    const shaders=await Promise.all([
        loadShader(gl,gl.VERTEX_SHADER,"shaders/"+vertex+".vert",vertexDefines),
        loadShader(gl,gl.FRAGMENT_SHADER,"shaders/"+name+".frag")
    ]);
    for(const shader of shaders)gl.attachShader(program,shader);
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
    const reach = gl.getUniformLocation(program,"fluidReach");
    const viewLocation = gl.getUniformLocation(program, "view");
    const aspectLocation = gl.getUniformLocation(program, "aspect");
    function activate(view, aspect) {
        gl.useProgram(program);
        if(reach)gl.uniform1f(reach,visibilityRange(gl));
        gl.uniformMatrix4fv(viewLocation,false,view);
        gl.uniform1f(aspectLocation,aspect);
    }
    return {program, activate};
}





// The camera owns a single image after all scene layers have been combined.
// The final pass never touches DOM overlays, picking or diagnostic buffers.
export async function cameraLens(gl,{depth=true}={}){
    const requested=new URLSearchParams(location.search).get("lens");
    const strength=requested===null || !Number.isFinite(Number(requested))
        ? 1 : Math.min(2,Math.max(0,Number(requested)));
    if(!strength)return {begin(){gl.bindFramebuffer(gl.FRAMEBUFFER,null);},present(){}};
    const {program}=await compileProgram(gl,"camera_lens","liquid");
    const frame=gl.createFramebuffer();
    const image=gl.createTexture();
    const depthBuffer=depth?gl.createRenderbuffer():null;
    const imageUnit=15;
    gl.useProgram(program);
    gl.uniform1i(gl.getUniformLocation(program,"scene"),imageUnit);
    gl.uniform1f(gl.getUniformLocation(program,"strength"),strength);
    let width=0,height=0;
    function begin(){
        gl.bindFramebuffer(gl.FRAMEBUFFER,frame);
        if(width===gl.drawingBufferWidth && height===gl.drawingBufferHeight)return;
        width=gl.drawingBufferWidth;
        height=gl.drawingBufferHeight;
        const previous=gl.getParameter(gl.ACTIVE_TEXTURE);
        gl.activeTexture(gl.TEXTURE0+imageUnit);
        gl.bindTexture(gl.TEXTURE_2D,image);
        gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,width,height,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
        gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
        for(const axis of [gl.TEXTURE_WRAP_S,gl.TEXTURE_WRAP_T]){
            gl.texParameteri(gl.TEXTURE_2D,axis,gl.CLAMP_TO_EDGE);
        }
        gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,image,0);
        if(depthBuffer){
            gl.bindRenderbuffer(gl.RENDERBUFFER,depthBuffer);
            gl.renderbufferStorage(gl.RENDERBUFFER,gl.DEPTH_COMPONENT24,width,height);
            gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,depthBuffer);
        }
        gl.activeTexture(previous);
    }
    function present(){
        gl.bindFramebuffer(gl.FRAMEBUFFER,null);
        if(depth)gl.disable(gl.DEPTH_TEST);
        gl.useProgram(program);
        gl.drawArrays(gl.TRIANGLES,0,3);
        if(depth)gl.enable(gl.DEPTH_TEST);
    }
    return {begin,present};
}
