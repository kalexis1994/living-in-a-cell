// WebGL2 vertex evaluation for both atomic impostors and bond patches.
export function thermalRenderer(gl,world,source,unit,enabled){
    if(!enabled)return null;
    const data=source.thermal_modes();
    const width=128*3;
    const height=Math.ceil(data.length/(4*width));
    const padded=new Float32Array(width*height*4);
    padded.set(data);
    const texture=gl.createTexture();
    gl.activeTexture(gl.TEXTURE0+unit);
    gl.bindTexture(gl.TEXTURE_2D,texture);
    gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA32F,width,height,0,gl.RGBA,gl.FLOAT,padded);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
    gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
    gl.activeTexture(gl.TEXTURE0);
    const ranges=world.thermal_ranges();
    return program=>{
        const slot=name=>gl.getUniformLocation(program,name);
        gl.useProgram(program);
        gl.uniform1i(slot("thermalModes"),unit);
        gl.uniform1i(slot("gpuMotion"),1);
        gl.uniform4fv(slot("thermalRanges"),ranges);
        const clock=slot("thermalTime"),eye=slot("thermalEye"),phase=slot("collectivePhase");
        return time=>{
            gl.uniform1f(clock,time);
            gl.uniform3fv(eye,world.world_eye());
            gl.uniform3fv(phase,world.collective_phase(time));
        };
    };
}
