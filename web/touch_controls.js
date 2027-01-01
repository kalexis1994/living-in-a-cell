import {translate} from "./localization.js";

export function touchControls(canvas,camera,redraw){
    const find=id=>document.getElementById(id);
    const media=matchMedia("(pointer: coarse), (any-pointer: coarse) and (max-width: 1000px)");
    const root=find("touchFlight"),sheet=find("touchSheet"),stick=find("stick");
    const thumb=find("thumb"),hint=find("touchHint");
    const tabs=[...root.querySelectorAll("[data-sheet]")];
    const controls={boost:false,ascend:false,descend:false};
    let horizontal=0,forward=0,open=null;
    const restore=[];
    const originalSpeedTitle=find("speed").title;
    const stop=[];
    function select(name){
        open=name;
        sheet.hidden=!name;
        root.classList.toggle("expanded",!!name);
        for(const button of tabs){
            const active=button.dataset.sheet===name;
            button.setAttribute("aria-expanded",String(active));
            button.setAttribute("aria-pressed",String(active));
            find(button.dataset.sheet).hidden=!active;
            if(active)find("sheetTitle").textContent=button.textContent.trim();
        }
        find("sheetBody").scrollTop=0;
        reset();
    }
    for(const button of tabs)button.onclick=()=>select(open===button.dataset.sheet?null:button.dataset.sheet);
    find("dismissSheet").onclick=()=>select(null);
    sheet.addEventListener("click",event=>{
        if(event.target.closest("#places button,[data-mito],[data-envelope],[data-view],[data-fold],#surface,#bilayerOverview,#profile,#visitCopy,#visitLoop,#visitAssembly,#openPatch,#reset,#axial,#dnaOverview,#back"))select(null);
    });
    function move(id,parent,before=null){
        const element=find(id),marker=document.createComment(id);
        element.before(marker);
        find(parent).insertBefore(element,before);
        restore.push(()=>marker.replaceWith(element));
    }
    function layout(){
        select(null);
        root.hidden=!media.matches;
        document.body.classList.toggle("touch",media.matches);
        if(media.matches){
            move("places","destinations");
            for(const id of ["worldInfo","inspection","tools"])move(id,"details");
            for(const id of ["visibilityControl","atomSurface","language"])move(id,"appearance");
            move("speed","travelSpeed",find("faster"));
            find("speed").title=translate("Tap speed to restore automatic mode");
            find("places").hidden=false;
            if(find("inspection").hidden)find("worldInfo").hidden=false;
        }else{
            for(const restoreElement of restore.splice(0))restoreElement();
            find("places").hidden=!find("inspection").hidden;
            find("speed").title=originalSpeedTitle;
        }
        redraw();
    }
    function reset(){
        for(const release of stop)release();
        redraw();
    }
    // One captured pointer per control lets both thumbs operate independently.
    function drag(element,begin,update,end){
        let pointer=null;
        function release(){
            if(pointer===null)return;
            const id=pointer;
            pointer=null;
            if(element.hasPointerCapture(id))element.releasePointerCapture(id);
            end();
            redraw();
        }
        stop.push(release);
        element.addEventListener("pointerdown",event=>{
            if(!media.matches || pointer!==null || event.button!==0)return;
            event.preventDefault();
            if(open){select(null);return;}
            pointer=event.pointerId;
            element.setPointerCapture(pointer);
            begin(event);
            redraw();
        });
        element.addEventListener("pointermove",event=>{
            if(event.pointerId===pointer){update(event);redraw();}
        });
        for(const type of ["pointerup","pointercancel","lostpointercapture"]){
            element.addEventListener(type,event=>{if(event.pointerId===pointer)release();});
        }
    }
    function steer(event){
        const box=stick.getBoundingClientRect();
        const x=event.clientX-box.left-box.width/2,y=event.clientY-box.top-box.height/2;
        const distance=Math.hypot(x,y),radius=box.width*.33;
        const scale=Math.min(1,radius/Math.max(distance,1));
        thumb.style.transform="translate("+x*scale+"px,"+y*scale+"px)";
        const power=Math.max(0,Math.min(1,(distance/radius-.12)/.88));
        horizontal=x/Math.max(1,distance)*power;
        forward=-y/Math.max(1,distance)*power;
    }
    drag(stick,steer,steer,()=>{horizontal=forward=0;thumb.style.transform="";});
    let lastX,lastY;
    drag(canvas,event=>{
        lastX=event.clientX;lastY=event.clientY;
    },event=>{
        const gain=2.5/Math.min(innerWidth,innerHeight)/.002;
        camera.rotate((event.clientX-lastX)*gain,(event.clientY-lastY)*gain);
        lastX=event.clientX;lastY=event.clientY;
        hint.hidden=true;
    },()=>{});
    for(const id of Object.keys(controls)){
        const button=find(id);
        const hold=pressed=>{controls[id]=pressed;button.setAttribute("aria-pressed",String(pressed));};
        drag(button,()=>hold(true),()=>{},()=>hold(false));
    }
    for(const [id,delta] of [["slower",-1],["faster",1]]){
        find(id).onclick=()=>{camera.adjust_speed(delta);redraw();};
    }
    window.addEventListener("blur",reset);
    document.addEventListener("visibilitychange",reset);
    window.addEventListener("resize",reset);
    media.addEventListener("change",layout);
    layout();
    return {
        get enabled(){return media.matches;},
        get boosting(){return controls.boost;},
        get axes(){return [horizontal,Number(controls.ascend)-Number(controls.descend),forward];},
        close(){select(null);}
    };
}
