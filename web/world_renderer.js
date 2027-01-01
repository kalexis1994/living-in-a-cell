import {respiratoryRenderer} from "./respiratory_renderer.js";
import {bilayerRenderer,openingUniforms} from "./bilayer_renderer.js";
import {cytosolRenderer} from "./cytosol_renderer.js";
import {lipidInstances} from "./lipid_instances.js";
import {opticalVolumes} from "./optical_volume.js";
import {createPoreRenderer} from "./pore_renderer.js";
import {thermalRenderer} from "./thermal_renderer.js";
import {bondSurfacePass} from "./bond_surface_pass.js";
import {vesicleSilhouettes} from "./vesicle_silhouettes.js";
import {registeredSurfaces} from "./registered_surfaces.js";
import {PlasmaMembrane,WorldScenery} from "./pkg/living_in_a_cell.js";
import {liquidRenderer} from "./liquid_renderer.js";
import {configureMolecularMaterial,nuclearRenderer} from "./nuclear_renderer.js";
import {translate} from "./localization.js";
import {compileProgram,sphereBatch,visibilityRange} from "./renderer.js";

export async function createWorldRenderer(canvas,world,seed,genome,redraw){
    const gl=canvas.getContext("webgl2",{antialias:true});
    if(!gl) throw Error(translate("WebGL2 unavailable"));
    const particles=await compileProgram(gl,"landmark","atom");
    const shell=await compileProgram(gl,"compartment");
    const lamp=[.965,.735,1.25];
    const backend=new URLSearchParams(location.search).get("thermal");
    let chromatin,drawNuclearBonds,loadingChromatin;
    async function initializeChromatin(){
        const response=await fetch("structures/1KX5.pdb");
        if(!response.ok)throw Error("Cannot load PDB 1KX5");
        genome.load_nucleosome(await response.text());
        const motion=thermalRenderer(gl,world,genome,9,backend!=="cpu");
        const atoms=await nuclearRenderer(gl,genome,lamp,motion);
        drawNuclearBonds=await bondSurfacePass(gl,genome.fog_horizon(),lamp,false,motion);
        chromatin=atoms;
        gridCenter=undefined;
        redraw();
    }
    function loadChromatin(){
        return loadingChromatin??=initializeChromatin().catch(error=>{
            loadingChromatin=null;
            throw error;
        });
    }
    const liquid=await liquidRenderer(gl,genome,{
        separateFiber:true,size:[64,64,64],origin:[.5,.5,.5],voxel:genome.volume_width()/64
    });
    const scenery=new WorldScenery(seed);
    const cytosol=cytosolRenderer(gl,seed,scenery,world,lamp,redraw);
    const procedural=new PlasmaMembrane(seed);
    const membraneMotion=thermalRenderer(gl,world,procedural,10,backend!=="cpu");
    const drawInstances=membraneMotion && await lipidInstances(gl,procedural,lamp,membraneMotion);
    const outer=PlasmaMembrane.nuclear_layer(seed,false);
    const inner=PlasmaMembrane.nuclear_layer(seed,true);
    const volumes=await opticalVolumes(gl,lamp);
    const bilayer=await bilayerRenderer(gl,procedural);
    const pores=await createPoreRenderer(gl,seed,[outer,inner],lamp,redraw,volumes,world);
    let gridCenter;
    const uploadChromatin=volumes.add({
        size:[128,128,128],channels:2,voxel:4,near:22,far:208,density:.52,cascadeScale:3.2,
        palette:[.31,.69,.76,.74,.46,.68,0,0,0,0,0,0],
        frames:()=>{
            const [x,y,z]=world.world_eye();
            return new Float32Array([x-gridCenter[0],y-gridCenter[1],z-gridCenter[2],1,0,0,0,1,0,0,0,1]);
        }
    });
    function updateChromatinVolume(){
        const eye=world.world_eye();
        if(gridCenter && eye.every((v,i)=>Math.abs(v-gridCenter[i])<42))return;
        gridCenter=eye.map(v=>Math.round(v/32)*32);
        uploadChromatin(Math.hypot(...eye)<world.nuclear_radius()*1.25?
            genome.optical_volume(gridCenter):new Uint8Array());
    }
    const worldLayers=[procedural,outer,inner];
    let membrane=procedural;
    let measured,drawPatch;
    function showMeasured(enabled){
        if(enabled && !measured){
            measured=new PlasmaMembrane(seed);
            drawPatch=surface(false,world.cell_radius(),measured.load_hela_patch());
        }
        membrane=enabled?measured:procedural;
    }
    const drawRegion=await registeredSurfaces(gl);
    const vesicleSurfaces=await vesicleSilhouettes(gl);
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
    let retryChromatinAt=0;
    let nuclearAtoms=false;
    const cohesin=await compileProgram(gl,"chromatin","cohesin");
    configureMolecularMaterial(gl,cohesin.program,genome.fog_horizon(),lamp);
    const cohesinLens=gl.getUniformLocation(cohesin.program,"focal");
    const drawCohesin=sphereBatch(gl);
    const respiration=respiratoryRenderer(gl,await compileProgram(gl,"chromatin","cohesin"),lamp,redraw);
    let looping=false,assembling=false;
    const drawLipids=sphereBatch(gl);
    const drawBonds=await bondSurfacePass(gl,membrane.atom_horizon(),lamp,true,membraneMotion);
    let bondBlend=1;
    const lipidMaterial=await compileProgram(gl,"chromatin","phospholipid");
    const lipidLens=gl.getUniformLocation(lipidMaterial.program,"focal");
    configureMolecularMaterial(gl,lipidMaterial.program,membrane.atom_horizon(),lamp);
    gl.uniform1i(gl.getUniformLocation(lipidMaterial.program,"lipidPass"),1);
    const animateLipids=membraneMotion?.(lipidMaterial.program);
    let bilayerVisible=false,membraneActive=false,nearEnvelope=false,poreVisible=false;
    const drawScene=sphereBatch(gl);
    const drawTranslation=sphereBatch(gl);

    const particleLens=gl.getUniformLocation(particles.program,"focal");
    const shellLens=gl.getUniformLocation(shell.program,"focal");
    const setOpenings=openingUniforms(gl,shell.program);
    gl.useProgram(shell.program);
    gl.uniform1f(gl.getUniformLocation(shell.program,"cellRadius"),world.cell_radius());
    const particleShadow=gl.getUniformLocation(particles.program,"silhouettePass");
    const radius=gl.getUniformLocation(shell.program,"radius");

    gl.enable(gl.DEPTH_TEST);
    gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);

    function surface(nuclear,size,vertices=world.surface(seed,nuclear)){
        const layout=gl.createVertexArray();
        gl.bindVertexArray(layout);
        const buffer=gl.createBuffer();
        gl.bindBuffer(gl.ARRAY_BUFFER,buffer);
        gl.bufferData(gl.ARRAY_BUFFER,vertices,gl.STATIC_DRAW);
        for(const index of [0,1]){
            gl.enableVertexAttribArray(index);
            gl.vertexAttribPointer(index,3,gl.FLOAT,false,24,index*12);
        }
        const count=vertices.length/6;
        const draw=(shadow=false)=>{

            gl.bindVertexArray(layout);

            if(shadow)gl.uniform1f(radius,size);
            gl.drawArrays(gl.TRIANGLE_STRIP,0,count);
        };
        draw.dispose=()=>{gl.deleteVertexArray(layout);gl.deleteBuffer(buffer);};
        return draw;
    }
    const nuclearEnvelope=[outer,inner].map(layer=>
        surface(true,world.nuclear_radius(),layer.layer_mesh()));
    const plasmaMembrane=surface(false,world.cell_radius());
    let mitochondrialIndex=-1,mitochondrialLayer,drawMitochondrion;
    function localizeMitochondrion(index){
        if(index===mitochondrialIndex)return;
        drawMitochondrion?.dispose();
        mitochondrialLayer?.free();
        mitochondrialIndex=index;
        drawMitochondrion=undefined;
        mitochondrialLayer=undefined;
        if(index<0)return;
        mitochondrialLayer=PlasmaMembrane.mitochondrial_layer(scenery,index);
        drawMitochondrion=surface(false,-1,scenery.mitochondrial_mesh(index));
    }
    let initialized=false;
    function finish(view,focal,time){
        liquid.finish(view,membrane===measured || !!field,false,field?.registered()?[.95,.53,2.3]:lamp,focal,time);
    }
    function draw(view,focal,time,inspector,seconds){
        const ratio=Math.min(devicePixelRatio,document.body.classList.contains("touch")?1.5:2);
        const width=Math.round(canvas.clientWidth*ratio);
        const height=Math.round(canvas.clientHeight*ratio);
        if(!initialized || canvas.width!==width || canvas.height!==height){
            canvas.width=width;
            canvas.height=height;
            liquid.resize(width,height);
            initialized=true;
        }
        const patchOnly=membrane===measured || !!field;
        const proteins=cytosol.update(!patchOnly,time,width/height,focal);
        if(field)elevation=field.localize(world,membrane,time);
        if(!patchOnly && !chromatin && !loadingChromatin && performance.now()>=retryChromatinAt &&
            (genome.needs_nucleosome(world) || world.distance()<world.nuclear_radius()*1.25)){
            loadChromatin().catch(error=>{
                console.error(error);
                retryChromatinAt=performance.now()+5000;
                setTimeout(redraw,5100);
            });
        }
        assembling=!patchOnly && !!chromatin && genome.update_assembly(world,seconds);
        looping=!patchOnly && genome.sample_loops(world);
        const movingTails=!patchOnly && !!chromatin && genome.advance_tails(world,time,seconds);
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
        const reach=visibilityRange(gl);
        localizeMitochondrion(patchOnly?-1:scenery.nearby_mitochondrion(world,reach+32));
        if(field)vesicleSurfaces.prepare(field,world,time,width/height,focal,reach);
        bilayerVisible=!patchOnly && procedural.within_bilayer_range(world,reach);
        const nuclearVisible=!patchOnly && scenery.surface_visible(world,true);
        const openings=nuclearVisible?outer.visible_openings(world):null;
        function drawMembraneShadows(){
            if(field){
                if(field.registered())drawRegion(view,width/height,focal,true);
                vesicleSurfaces.draw(field,view,width/height,focal);
                if(field.registered())return;
                vesicleShadow.activate(view,width/height);
                gl.uniform1f(vesicleLens,focal);
                gl.uniform1i(registeredSlot,false);
                if(shells){drawVesicles(shells);shells=null;}
                else drawVesicles.replay();
                return;
            }
            shell.activate(view,width/height);
            gl.uniform1f(shellLens,focal);
            setOpenings(openings);
            if(patchOnly){
                drawPatch(true);
                return;
            }
            for(const drawLayer of nuclearEnvelope)drawLayer(true);
            plasmaMembrane(true);
            if(drawMitochondrion){
                setOpenings(null);
                drawMitochondrion(true);
            }
        }
        const scaffold=!patchOnly && outer.near_pore_volume(world)?pores.update(world,view,width/height,focal,time):null;
        poreVisible=!!scaffold && pores.visible;
        const continuous=bondBlend>0;
        const complexDensity=respiration.update(mitochondrialLayer,world,mitochondrialLayer?scenery.respiratory_state(mitochondrialIndex):null);
        const layers=patchOnly?[membrane]:mitochondrialLayer?[...worldLayers,mitochondrialLayer]:worldLayers;
        const batches=layers.map(layer=>{
            layer.set_lipid_instancing(!!drawInstances);
            layer.set_gpu_motion(!!membraneMotion);
            layer.set_continuous_surface(continuous);
            const sites=layer.particles(world,time,width/height,focal);
            const bonded=drawInstances && layer.lipid_instances(true);
            const spheres=drawInstances && layer.lipid_instances(false);
            return {sites,bonded,spheres,visible:!!(sites.length || bonded?.length || spheres?.length)};
        });
        membraneActive=batches.some(batch=>batch.visible);
        nearEnvelope=!patchOnly && batches.slice(1,3).some(batch=>batch.visible);
        if(!patchOnly && chromatin)updateChromatinVolume();
        const plasmaVisible=!patchOnly && scenery.surface_visible(world,false);
        function drawBilayers(){
            if(field){
                vesicleSurfaces.draw(field,view,width/height,focal,bilayer.vesicle);
                return;
            }
            if(nuclearVisible){
                bilayer.surface(view,width/height,focal,openings);
                for(const drawLayer of nuclearEnvelope)drawLayer();
            }
            if(drawMitochondrion){
                bilayer.surface(view,width/height,focal);
                drawMitochondrion();
            }
            if(plasmaVisible || patchOnly){
                bilayer.surface(view,width/height,focal);
                if(patchOnly)drawPatch();
                else plasmaMembrane();
            }
        }
        const projection=volumes.project(view,width/height,focal,field?time:membrane,
            plasmaVisible || nuclearVisible || drawMitochondrion || patchOnly?drawBilayers:null,patchOnly);
        liquid.updateFiber(view,patchOnly || !chromatin?[]:genome.fiber_density(world),focal,()=>{
            drawMembraneShadows();
            drawParticles(true);
        },layers,projection,proteins,complexDensity);
        gl.bindFramebuffer(gl.FRAMEBUFFER,liquid.target);
        gl.viewport(0,0,width,height);
        gl.clearColor(0,0,0,0);
        gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
        drawParticles(false);
        respiration.draw(view,width/height,focal);
        cytosol.draw(view,width/height,focal);
        if(scaffold)pores.draw(view,width/height,focal);
        for(const [index,{sites:lipids,bonded,spheres}] of batches.entries()){
            if(drawInstances){
                drawInstances(bonded,true,view,width/height,focal,time,bondBlend);
                drawInstances(spheres,false,view,width/height,focal,time,bondBlend);
            }
            if(!lipids.length)continue;
            lipidMaterial.activate(view,width/height);
            gl.uniform1f(lipidLens,focal);
            animateLipids?.(time);
            drawLipids(lipids);
            if(continuous)drawBonds(view,width/height,focal,layers[index].bond_instances(),bondBlend,time);
        }
        const nuclearTime=assembling?genome.assembly_time():time;
        nuclearAtoms=!patchOnly && !!chromatin && chromatin.molecules(world,view,width/height,focal,continuous,nuclearTime,looping || assembling || movingTails);
        if(nuclearAtoms && continuous)drawNuclearBonds(view,width/height,focal,chromatin.refreshed?genome.bond_instances():null,bondBlend,nuclearTime);
        if(looping){
            cohesin.activate(view,width/height);
            gl.uniform1f(cohesinLens,focal);
            drawCohesin(genome.cohesin_sites());
        }
        if(!patchOnly && inspector && world.distance()<2600){
            gl.activeTexture(gl.TEXTURE1);
            inspector.render(view);
        }
        gl.enable(gl.BLEND);
        gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
        gl.depthMask(false);
        if(field?.registered())drawRegion(view,width/height,focal,false);
        gl.depthMask(true);
        gl.disable(gl.BLEND);
        finish(view,focal,time);
    }
    return {draw,finish,scenery,showMeasured,setEndosomes,loadPore:pores.ensureLoaded,loadChromatin,
        get chromatinReady(){return !!chromatin;},
        setBondBlend(value){bondBlend=Math.min(1,Math.max(0,value));},
        selectRespiration:respiration.select,
        get reactionState(){return respiration.state;},
        get motorCount(){return respiration.motorCount;},
        get gradient(){return respiration.gradient;},
        get complexStatus(){return respiration.status;},
        get mitochondrialRegion(){return mitochondrialLayer?.mitochondrial_region(world);},
        get nearEnvelope(){return nearEnvelope;},
        get envelopeRegion(){return outer.nuclear_region(world);},
        get atomsVisible(){return membraneActive || nuclearAtoms;},
        get elevation(){return elevation;},
        patchElevation:()=>membrane.patch_elevation(world),
        get assembling(){return assembling;},
        get looping(){return looping;},
        get motionActive(){return respiration.active || cytosol.visible || poreVisible || assembling || looping || membraneActive || !!field || (nuclearAtoms && chromatin.vibrating);},
        get membraneActive(){return membraneActive || bilayerVisible || !!field;}};
}
