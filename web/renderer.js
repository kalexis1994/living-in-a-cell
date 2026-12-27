import {translate} from "./localization.js";
async function loadShader(gl, type, path, defines="") {
    const shader = gl.createShader(type);
    const response = await fetch(path,{cache:"no-store"});
    if (!response.ok) throw Error(path);
    let source=await response.text();
    for(const [include,file] of source.matchAll(/^#include "([a-z_]+\.glsl)"/gm)){
        const shared=await fetch("shaders/"+file,{cache:"no-store"});
        if(!shared.ok)throw Error("Could not load shader include "+file);
        source=source.replace(include,await shared.text());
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
    draw.upload = instances => {
        gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
        gl.bufferSubData(gl.ARRAY_BUFFER,0,instances);
    };
    return draw;
}

export async function createRenderer(canvas, scenery, nucleusRadius) {
    const gl = canvas.getContext("webgl2", {antialias:false});
    if (!gl) throw Error(translate("WebGL2 unavailable. Check graphics acceleration."));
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
    };
}

export function visibilityRange(gl){
    return gl.canvas.ownerDocument?.getElementById("visibilityRange")?.valueAsNumber??320;
}

export async function compileProgram(gl, name, vertex = name, vertexDefines="") {
    const program = gl.createProgram();
    gl.attachShader(program, await loadShader(gl, gl.VERTEX_SHADER, "shaders/" + vertex + ".vert",vertexDefines));
    gl.attachShader(program, await loadShader(gl, gl.FRAGMENT_SHADER, "shaders/" + name + ".frag"));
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




