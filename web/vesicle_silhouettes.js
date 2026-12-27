import {compileProgram} from "./renderer.js";

// Shared topology. Only the modal coefficients change between frames.
export async function vesicleSilhouettes(gl){
    const program=await compileProgram(gl,"vesicle");
    const lens=gl.getUniformLocation(program.program,"focal");
    const registered=gl.getUniformLocation(program.program,"registered");
    const layout=gl.createVertexArray();
    gl.bindVertexArray(layout);
    const rows=56,columns=2*rows;
    const directions=[],triangles=[];
    for(let row=0;row<=rows;row++){
        const angle=Math.PI*row/rows;
        for(let col=0;col<columns;col++){
            const phi=2*Math.PI*col/columns;
            directions.push(Math.sin(angle)*Math.cos(phi),Math.sin(angle)*Math.sin(phi),Math.cos(angle));
            if(row===rows)continue;
            const first=row*columns+col,next=row*columns+(col+1)%columns;
            triangles.push(first,first+columns,next,next,first+columns,next+columns);
        }
    }
    gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(directions),gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0,3,gl.FLOAT,false,12,0);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,new Uint16Array(triangles),gl.STATIC_DRAW);
    const instances=gl.createBuffer(),stride=28;
    gl.bindBuffer(gl.ARRAY_BUFFER,instances);
    for(let i=0;i<7;i++){
        gl.enableVertexAttribArray(i+1);
        gl.vertexAttribPointer(i+1,4,gl.FLOAT,false,stride*4,i*16);
        gl.vertexAttribDivisor(i+1,1);
    }
    return (field,world,view,aspect,focal,time)=>{
        const data=field.vesicle_shadows(world,time,aspect,focal);
        if(!data.length)return;
        program.activate(view,aspect);
        gl.uniform1f(lens,focal);
        gl.uniform1i(registered,field.registered());
        gl.bindVertexArray(layout);
        gl.bindBuffer(gl.ARRAY_BUFFER,instances);
        gl.bufferData(gl.ARRAY_BUFFER,data,gl.STREAM_DRAW);
        gl.drawElementsInstanced(gl.TRIANGLES,triangles.length,gl.UNSIGNED_SHORT,0,data.length/stride);
    };
}
