import {thermalRenderer} from "./thermal_renderer.js";
import {bondSurfacePass} from "./bond_surface_pass.js";
import {vesicleSilhouettes} from "./vesicle_silhouettes.js";
import {registeredSurfaces} from "./registered_surfaces.js";
import {PlasmaMembrane,WorldScenery} from "./pkg/living_in_a_cell.js";
import {liquidRenderer} from "./liquid_renderer.js";
import {configureMolecularMaterial,nuclearRenderer} from "./nuclear_renderer.js";
import {translate} from "./localization.js";
import {compileProgram,sphereBatch} from "./renderer.js";

export async function createWorldRenderer(canvas,world,seed,genome){
    const gl=canvas.getContext("webgl2",{antialias:true});
    if(!gl) throw Error(translate("WebGL2 unavailable"));
    const particles=await compileProgram(gl,"landmark","atom");
    const shell=await compileProgram(gl,"compartment");
    const lamp=[.965,.735,1.25];
    // The membrane still streams moving leaflet sites every frame. Keep its
    // faster CPU path by default and allow either backend for comparisons.
    const backend=new URLSearchParams(location.search).get("thermal");
    const genomeMotion=thermalRenderer(gl,world,genome,9,backend!=="cpu");
    const chromatin=await nuclearRenderer(gl,genome,lamp,genomeMotion);
    const liquid=await liquidRenderer(gl,genome,{
        size:[64,64,64],origin:[.5,.5,.5],voxel:genome.volume_width()/64
    });
    const scenery=new WorldScenery(seed);
    const procedural=new PlasmaMembrane(seed);
    const membraneMotion=thermalRenderer(gl,world,procedural,10,backend==="gpu");
    let membrane=procedural;
    let measured,drawPatch;
    function showMeasured(enabled){
        if(enabled && !measured){
            measured=new PlasmaMembrane(seed);
            drawPatch=surface(false,world.cell_radius(),[.22,.72,.77],measured.load_hela_patch());
        }
        membrane=enabled?measured:procedural;
    }
    const drawRegion=await registeredSurfaces(gl);
    const drawVesicleSurfaces=await vesicleSilhouettes(gl);
    const vesicleShadow=await compileProgram(gl,"endosome","atom");
    const vesicleLens=gl.getUniformLocation(vesicleShadow.program,"focal");
    const registeredSlot=gl.getUniformLocation(vesicleShadow.program,"registered");
    const drawVesicles=sphereBatch(gl);
    let field,vesicleMembrane,shells,elevation;
    function setEndosomes(next){
        field=next;
        if(field){
            vesicleMembrane??=new PlasmaMembrane(seed);
            membrane=vesicleMembrane;
            shells=field.container_shadows();
        }else{
            membrane=procedural;
        }
    }
    const drawNuclearBonds=await bondSurfacePass(gl,genome.fog_horizon(),lamp,false,genomeMotion);
    let nuclearAtoms=false;
    const drawLipids=sphereBatch(gl);
    const drawBonds=await bondSurfacePass(gl,membrane.atom_horizon(),lamp,true,membraneMotion);
    let bondBlend=1;
    const lipidMaterial=await compileProgram(gl,"chromatin","phospholipid");
    const lipidLens=gl.getUniformLocation(lipidMaterial.program,"focal");
    configureMolecularMaterial(gl,lipidMaterial.program,membrane.atom_horizon(),lamp);
    gl.uniform1i(gl.getUniformLocation(lipidMaterial.program,"lipidPass"),1);
    const animateLipids=membraneMotion?.(lipidMaterial.program);
    let membraneActive=false;
    const drawScene=sphereBatch(gl);
    const drawTranslation=sphereBatch(gl);

    const particleLens=gl.getUniformLocation(particles.program,"focal");
    const shellLens=gl.getUniformLocation(shell.program,"focal");
    const shellShadow=gl.getUniformLocation(shell.program,"silhouettePass");
    gl.useProgram(shell.program);
    gl.uniform1f(gl.getUniformLocation(shell.program,"cellRadius"),world.cell_radius());
    const particleShadow=gl.getUniformLocation(particles.program,"silhouettePass");
    const radius=gl.getUniformLocation(shell.program,"radius");
    const color=gl.getUniformLocation(shell.program,"tint");
    gl.enable(gl.DEPTH_TEST);
    gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);

    function surface(nuclear,size,tint,vertices=world.surface(seed,nuclear)){
        const layout=gl.createVertexArray();
        gl.bindVertexArray(layout);
        gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
        gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STATIC_DRAW);
        for(const index of [0,1]){
            gl.enableVertexAttribArray(index);
            gl.vertexAttribPointer(index,3,gl.FLOAT,false,24,index*12);
        }
        return (shadow=false)=>{
            if(!shadow && !scenery.surface_visible(world,nuclear))return;
            gl.bindVertexArray(layout);

            gl.uniform1f(radius,size);
            gl.uniform3fv(color,tint);
            gl.drawArrays(gl.TRIANGLE_STRIP,0,vertices.length/6);
        };
    }
    const nuclearEnvelope=surface(true,world.nuclear_radius(),[.46,.36,.86]);
    const plasmaMembrane=surface(false,world.cell_radius(),[.22,.72,.77]);
    let initialized=false;
    function finish(view,focal,time){
        liquid.finish(view,membrane===measured || !!field,false,field?.registered()?[.95,.53,2.3]:lamp,focal,time);
    }
    function draw(view,focal,time,inspector){
        const ratio=Math.min(devicePixelRatio,2);
        const width=Math.round(canvas.clientWidth*ratio);
        const height=Math.round(canvas.clientHeight*ratio);
        if(!initialized || canvas.width!==width || canvas.height!==height){
            canvas.width=width;
            canvas.height=height;
            liquid.resize(width,height);
            initialized=true;
        }
        const patchOnly=membrane===measured || !!field;
        if(field)elevation=field.localize(world,membrane,time);
        const visible=patchOnly?[]:scenery.visible_particles(world);
        const activity=!patchOnly && world.ribosome_distance()<2600?world.translation(time):null;
        function drawParticles(shadow){
            particles.activate(view,width/height);
            gl.uniform1f(particleLens,focal);
            gl.uniform1i(particleShadow,shadow);
            // Reuse the same instance buffers for the full-resolution pass.
            if(visible.length)shadow?drawScene(visible):drawScene.replay();
            if(activity)shadow?drawTranslation(activity):drawTranslation.replay();
        }
        function drawMembranes(shadow){
            if(field){
                if(field.registered())drawRegion(view,width/height,focal,shadow);
                if(shadow){
                    drawVesicleSurfaces(field,world,view,width/height,focal,time);
                    if(field.registered())return;
                    vesicleShadow.activate(view,width/height);
                    gl.uniform1f(vesicleLens,focal);
                    gl.uniform1i(registeredSlot,field.registered());
                    if(shells){drawVesicles(shells);shells=null;}
                    else drawVesicles.replay();
                }
                return;
            }
            shell.activate(view,width/height);
            gl.uniform1f(shellLens,focal);
            gl.uniform1i(shellShadow,shadow);
            if(patchOnly){
                if(shadow)drawPatch(true);
                return;
            }
            nuclearEnvelope(shadow);
            if(shadow)plasmaMembrane(true);
        }
        const continuous=bondBlend>0;
        membrane.set_gpu_motion(!!membraneMotion);
        membrane.set_continuous_surface(continuous);
        const lipids=membrane.particles(world,time,width/height,focal);
        membraneActive=lipids.length>0;
        liquid.updateFiber(view,patchOnly?[]:genome.fiber_density(world),focal,()=>{
            drawMembranes(true);
            drawParticles(true);
        },membrane);
        gl.bindFramebuffer(gl.FRAMEBUFFER,liquid.target);
        gl.viewport(0,0,width,height);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        drawParticles(false);
        if(membraneActive){
            lipidMaterial.activate(view,width/height);
            gl.uniform1f(lipidLens,focal);
            animateLipids?.(time);
            drawLipids(lipids);
            if(continuous)drawBonds(view,width/height,focal,membrane.bond_instances(),bondBlend,time);
        }
        nuclearAtoms=!patchOnly && chromatin.molecules(world,view,width/height,focal,continuous,time);
        if(nuclearAtoms && continuous)drawNuclearBonds(view,width/height,focal,chromatin.refreshed?genome.bond_instances():null,bondBlend,time);
        if(!patchOnly && inspector && world.distance()<2600){
            gl.activeTexture(gl.TEXTURE1);
            inspector.render(view);
        }
        gl.enable(gl.BLEND);
        gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
        drawMembranes(false);
        gl.depthMask(true);
        gl.disable(gl.BLEND);
        finish(view,focal,time);
    }
    return {draw,finish,scenery,showMeasured,setEndosomes,
        setBondBlend(value){bondBlend=Math.min(1,Math.max(0,value));},
        get atomsVisible(){return membraneActive || nuclearAtoms;},
        get elevation(){return elevation;},
        patchElevation:()=>membrane.patch_elevation(world),
        get motionActive(){return membraneActive || !!field || (nuclearAtoms && chromatin.vibrating);},
        get membraneActive(){return membraneActive || !!field;}};
}
