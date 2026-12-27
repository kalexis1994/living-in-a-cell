import {compileProgram} from "./renderer.js";

export function openingUniforms(gl,program){
    const count=gl.getUniformLocation(program,"openingCount");
    const centers=gl.getUniformLocation(program,"openings[0]");
    return points=>{
        gl.uniform1i(count,points?.length/3 || 0);
        if(points?.length)gl.uniform3fv(centers,points);
    };
}

export async function bilayerRenderer(gl,source){
    const [width,depth,pitch]=source.bilayer_grid();
    const density=gl.createTexture();
    gl.activeTexture(gl.TEXTURE14);
    gl.bindTexture(gl.TEXTURE_3D,density);
    gl.texImage3D(gl.TEXTURE_3D,0,gl.RGBA8,width,width,depth,0,gl.RGBA,gl.UNSIGNED_BYTE,source.bilayer_density());
    gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_WRAP_R,gl.CLAMP_TO_EDGE);
    gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MAX_LEVEL,2);
    gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
    gl.generateMipmap(gl.TEXTURE_3D);
    gl.activeTexture(gl.TEXTURE0);
    async function material(vertex){
        const shader=await compileProgram(gl,"bilayer_density",vertex);
        const slot=name=>gl.getUniformLocation(shader.program,name);
        const openings=openingUniforms(gl,shader.program);
        const lens=slot("focal");
        gl.useProgram(shader.program);
        gl.uniform1i(slot("bilayer"),14);
        gl.uniform1f(slot("pitch"),pitch);
        return (view,aspect,focal,pores)=>{
            shader.activate(view,aspect);
            gl.uniform1f(lens,focal);
            openings(pores);
        };
    }
    return {surface:await material("compartment"),vesicle:await material("vesicle")};
}
