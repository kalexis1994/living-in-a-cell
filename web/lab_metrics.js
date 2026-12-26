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
    const head="<tr><th>Volumen</th><th>Técnica</th><th>FPS</th><th>p50 ms</th><th>p95 ms</th><th>p99 ms</th><th>GPU ms</th><th>Copias máx.</th></tr>";
    const body=data.worlds.map(({side,name,stats:s})=>"<tr>"+[side+"³",name,s.fps.toFixed(1),format(s.interval.median),format(s.interval.p95),format(s.interval.p99),format(s.gpu.median),s.molecules.peak].map(v=>"<td>"+v+"</td>").join("")+"</tr>").join("");
    const coverage=data.coverage.map(({name,percent})=>"<tr><td>"+name+"</td>"+[percent[1],percent[0],percent[2]].map(v=>"<td>"+format(v)+" %</td>").join("")+"</tr>").join("");
    return "<p>"+data.width+" × "+data.height+" · 3 repeticiones por mundo · "+data.frames+" fotogramas por repetición · límite "+data.budget+"</p><table>"+head+body+"</table>"+
        "<p>Los percentiles miden intervalos entre fotogramas. GPU muestra la mediana cuando existe un temporizador válido. El JSON incluye muestras, primer cuadro con caché fría y tiempos por fase.</p>"+
        "<p>SDF molecular · "+data.field.side+"³ vóxeles · "+format(data.field.bytes/1048576)+" MiB · generación "+format(data.field.buildMs)+" ms · envío a GPU "+format(data.field.uploadMs)+" ms. Preparación única fuera del recorrido.</p>"+
        "<h3>Cobertura de pantalla al inicio</h3><table><tr><th>Técnica</th><th>Copia cercana</th><th>Resto del ADN</th><th>Agua</th></tr>"+coverage+"</table>"+
        "<p>Muestreo de píxeles fuera del cronometraje. El agua corresponde a 80 oxígenos resueltos por copia de 1BNA. No representa todo el solvente.</p>";
}



