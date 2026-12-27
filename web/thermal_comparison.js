import {translate} from "./localization.js";
import {ChromatinArm,Explorer} from "./pkg/living_in_a_cell.js";
import {percentile} from "./lab_metrics.js";

export const regions=[{name:translate("Exposed loop"),offset:0},{name:translate("Compact"),offset:-90}];
const frames=180;
const neighbors=[-2,-1,0,1,2];
const order=[false,true,true,false];
export const fps=rows=>1000*rows.length/rows.reduce((sum,row)=>sum+row.interval,0);
export const rms=rows=>Math.sqrt(rows.reduce((sum,row)=>sum+row.displacement**2,0)/rows.length);

// Run in a separate world so the live camera, seed streams and pause state survive.
export class ThermalComparison{
    constructor(pdb,temperature,seed){
        this.seed=seed;
        this.arm=new ChromatinArm(pdb,seed);
        this.camera=new Explorer();
        this.temperature=temperature;
        this.trials=[];
        this.index=-1;
    }
    free(){
        this.camera.free();
        this.arm.free();
    }
    next(interval){
        if(this.index>0)this.trial.rows.at(-1).interval=interval;
        if(!this.trial || this.index===frames){
            const round=this.trials.length;
            if(round===regions.length*order.length)return false;
            const region=regions[Math.floor(round/order.length)];
            this.trial={...region,enabled:order[round%order.length],rows:[]};
            this.trials.push(this.trial);
            this.arm.reset_thermal();

            this.arm.locate(this.camera,region.offset,13);
            this.camera.automatic_speed();
            this.camera.adjust_speed(0);
            this.index=-12;
        }
        return true;
    }
    move(){
        // Fixed 3 s orbit-free lateral sweep. Warm up without advancing physics.
        if(this.index<0)return;
        const position=i=>Math.sin(2*Math.PI*i/frames)*1.4;
        const delta=position(this.index+1)-position(this.index);
        this.camera.move_camera(Math.sign(delta),0,0,Math.abs(delta)/this.camera.flight_speed(),false);
    }
    record(row){
        if(this.index>=0){
            const offsets=neighbors.map(delta=>this.arm.displacement(this.trial.offset+delta));
            row.regionMeanSquare=offsets.reduce((sum,d)=>sum+d*d,0)/offsets.length;
            this.trial.rows.push(row);
        }
        this.index++;

    }
    progress(){
        return this.trial.name+" · "+(this.trial.enabled?translate("Physics on"):translate("Physics off"))+translate(" · Trial ")+this.trials.length+" / "+(regions.length*order.length)+" · "+Math.max(0,this.index)+" / "+frames;
    }
    report(width,height){
        const summary=regions.flatMap(region=>[false,true].map(enabled=>{
            const rows=this.trials.filter(t=>t.offset===region.offset && t.enabled===enabled).flatMap(t=>t.rows);
            return {region:region.name,enabled,fps:fps(rows),p95:percentile(rows,"interval",.95),
                physicsMs:rows.reduce((total,row)=>total+row.physicsMs,0)/rows.length,cpuMs:percentile(rows,"cpuMs"),
                centerRmsNm:rms(rows),rmsNm:Math.sqrt(rows.reduce((sum,row)=>sum+row.regionMeanSquare,0)/rows.length),active:percentile(rows,"active")};
        }));
        return {width,height,temperature:this.temperature,seed:this.seed,neighbors,frames,stepSeconds:1/60,summary,trials:this.trials};
    }
}

export function comparisonTable(data){
    const body=data.summary.map(row=>"<tr>"+[row.region,row.enabled?translate("Yes"):"No",row.fps.toFixed(1),
        row.p95.toFixed(2),row.physicsMs.toFixed(3),row.cpuMs.toFixed(2),row.rmsNm.toFixed(3),row.active]
        .map(value=>"<td>"+value+"</td>").join("")+"</tr>").join("");
    const [loopOff,loopOn,compactOff,compactOn]=data.summary;
    const difference=(on,off)=>(Number(on.fps.toFixed(1))-Number(off.fps.toFixed(1))).toFixed(1).replace("-", "−");
    const ratio=(loopOn.rmsNm/compactOn.rmsNm).toFixed(2);
    return ("<p><b>"+translate("Loop / compact RMS motion · "))+ratio+" ×</b></p>"+
        ("<p>"+translate("FPS change with physics · Loop "))+difference(loopOn,loopOff)+translate(" · Compact ")+difference(compactOn,compactOff)+"</p>"+
        "<p>"+data.width+" × "+data.height+" · "+data.temperature+(translate(" K · 2 runs per condition · 180 frames per run")+"</p>")+
        ("<table><tr><th>"+translate("Region")+"</th><th>"+translate("Physics")+"</th><th>FPS</th><th>p95 ms</th><th>"+translate("Physics ms")+"</th><th>CPU ms</th><th>RMS nm</th><th>"+translate("Active")+"</th></tr>")+body+"</table>"+
        ("<p>"+translate("RMS measures displacement from rest across five adjacent nucleosome centers. Each run covers 3 seconds of model time.")+"</p>")+
        ("<p>"+translate("The p95 measures frame intervals. Physics reports mean time per frame. Median CPU time includes physics, camera and WebGL submission. Refresh rate may limit FPS.")+"</p>");
}
