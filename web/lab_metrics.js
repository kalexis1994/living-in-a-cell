import {translate} from "./localization.js";
export function percentile(rows,key,fraction=.5){
    const values=rows.map(row=>row[key]).filter(Number.isFinite).sort((a,b)=>a-b);
    return values.length?values[Math.ceil(values.length*fraction)-1]:null;
}
export function summarize(rows){
    const result={frames:rows.length};
    for(const key of ["interval","cpu","wasm","plan","generate","select","upload","draw","gpu","submitted","molecules","volumes","drawCalls","atoms","cached","payload","bytes"]){
        result[key]={median:percentile(rows,key),p95:percentile(rows,key,.95),p99:percentile(rows,key,.99),peak:percentile(rows,key,1)};
    }
    result.fps=1000*rows.length/rows.reduce((total,row)=>total+row.interval,0);
    return result;
}
const format=value=>value===null?"—":value.toFixed(2);
export function report(data){
    const head=("<tr><th>"+translate("Volume")+"</th><th>"+translate("Technique")+"</th><th>FPS</th><th>p50 ms</th><th>p95 ms</th><th>p99 ms</th><th>GPU ms</th><th>"+translate("Max copies")+"</th></tr>");
    const body=data.worlds.map(({side,name,stats:s})=>"<tr>"+[side+"³",name,s.fps.toFixed(1),format(s.interval.median),format(s.interval.p95),format(s.interval.p99),format(s.gpu.median),s.molecules.peak].map(v=>"<td>"+v+"</td>").join("")+"</tr>").join("");
    const coverage=data.coverage.map(({name,percent})=>"<tr><td>"+name+"</td>"+[percent[1],percent[0],percent[2]].map(v=>"<td>"+format(v)+" %</td>").join("")+"</tr>").join("");
    return "<p>"+data.width+" × "+data.height+translate(" · 3 runs per world · ")+data.frames+translate(" frames per run · limit ")+data.budget+"</p><table>"+head+body+"</table>"+
        ("<p>"+translate("Percentiles measure frame intervals. GPU shows the median when a valid timer exists. JSON includes samples, cold start and stage times.")+"</p>")+
        ("<p>"+translate("Molecular SDF · "))+data.field.side+translate("³ voxels · ")+format(data.field.bytes/1048576)+translate(" MiB · generation ")+format(data.field.buildMs)+translate(" ms · GPU upload ")+format(data.field.uploadMs)+(translate(" ms. One-time setup outside the run.")+"</p>")+
        ("<h3>"+translate("Initial screen coverage")+"</h3><table><tr><th>"+translate("Technique")+"</th><th>"+translate("Near copy")+"</th><th>"+translate("Other DNA")+"</th><th>"+translate("Water")+"</th></tr>")+coverage+"</table>"+
        ("<p>"+translate("Pixel sampling is outside the timing window. Water represents 80 resolved oxygen atoms per copy of 1BNA. Most solvent is omitted.")+"</p>");
}



