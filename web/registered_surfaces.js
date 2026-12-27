import {EndosomeField} from "./pkg/living_in_a_cell.js";
import {compileProgram} from "./renderer.js";

export async function registeredSurfaces(gl){
    const program=await compileProgram(gl,"registered_surface","compartment");
    const uniform=name=>gl.getUniformLocation(program.program,name);
    const lens=uniform("focal"),tint=uniform("regionTint"),pass=uniform("shadowPass");
    let meshes;
    function upload(nuclear){
        const vertices=EndosomeField.region_mesh(nuclear);
        const layout=gl.createVertexArray();
        gl.bindVertexArray(layout);
        gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
        gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STATIC_DRAW);
        gl.enableVertexAttribArray(0);
        gl.vertexAttribPointer(0,3,gl.SHORT,false,6,0);
        return {layout,count:vertices.length/3,color:nuclear?[.54,.44,.89]:[.14,.76,.71]};
    }
    return (view,aspect,focal,shadow)=>{
        meshes??=[upload(false),upload(true)];
        program.activate(view,aspect);
        gl.uniform1f(lens,focal);
        gl.uniform1i(pass,shadow);
        for(const mesh of meshes){
            gl.uniform3fv(tint,mesh.color);
            gl.bindVertexArray(mesh.layout);
            gl.drawArrays(gl.TRIANGLES,0,mesh.count);
        }
    };
}
