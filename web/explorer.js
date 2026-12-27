import {translate} from "./localization.js";
import initialize, { Explorer } from "./pkg/living_in_a_cell.js";
import { createRenderer } from "./renderer.js";

const canvas = document.querySelector("canvas");
const status = document.querySelector("output");
const pause = document.querySelector("#pause");
const destinations = document.querySelectorAll("[data-stop]");
const descriptions = [
    translate("Orange RNA polymerase travels along DNA and synthesizes a yellow RNA strand."),
    translate("The purple envelope surrounds the nucleus. Fly through the opening to explore DNA double helices."),
    translate("In the cytoplasm, the ribosome reads messenger RNA and assembles a pink amino acid chain.")
];

function bindNavigation(explorer) {
    const held = new Set();
    let station = 0;
    function visit(index) {
        station = index;
        explorer.visit(index);
        for (const button of destinations) {
            const selected = Number(button.dataset.stop) === index;
            button.setAttribute("aria-pressed", selected);
            if (selected) document.querySelector("h1").textContent = button.textContent;
        }
        document.querySelector("p").textContent = descriptions[index];
        document.querySelector("main").hidden = false;
    }
    for (const button of destinations) button.onclick = () => visit(Number(button.dataset.stop));
    visit(0);
    window.addEventListener("keydown", event => {
        if (event.ctrlKey || event.metaKey || event.altKey) return;
        held.add(event.code);
        if (event.code === "KeyR") visit(station);
    });
    window.addEventListener("keyup", event => held.delete(event.code));
    window.addEventListener("blur", () => held.clear());
    canvas.onclick = async () => {
        try { await canvas.requestPointerLock(); }
        catch { document.querySelector("#hint").textContent = translate("Drag to look around"); }
    };
    document.addEventListener("pointerlockchange", () => {
        document.querySelector("#hint").textContent = document.pointerLockElement ?
            translate("Esc to release the mouse") : translate("Click for mouse look · Esc to release");
    });
    canvas.onmousemove = event => {
        if (document.pointerLockElement === canvas || event.buttons === 1) {
            explorer.rotate(event.movementX, event.movementY);
            document.querySelector("main").hidden = true;
        }
    };
    const axis = (positive, negative) => Number(held.has(positive))-Number(held.has(negative));
    return seconds => {
        const right = axis("KeyD","KeyA");
        const up = axis("KeyE","KeyQ");
        const forward = axis("KeyW","KeyS");
        if (right || up || forward) document.querySelector("main").hidden = true;
        return explorer.advance(right,up,forward,seconds,held.has("ShiftLeft") || held.has("ShiftRight"));
    };
}

async function start() {
    await initialize();
    const explorer = new Explorer();
    const draw = await createRenderer(canvas, explorer.scenery(), explorer.nucleus_radius());
    const navigate = bindNavigation(explorer);
    const location = document.querySelector("#location");
    let paused = false;
    let elapsed = 7;
    let previous = performance.now();
    pause.onclick = () => {
        paused = !paused;
        pause.textContent = paused ? translate("▶　Resume") : translate("Ⅱ　Pause");
    };
    function frame(now) {
        const seconds = Math.max(0,Math.min((now-previous)/1000,0.1));
        previous = now;
        if (!paused) elapsed += seconds;
        const view = navigate(seconds);
        const region = explorer.inside_nucleus() ? translate("Nucleus") : translate("Cytoplasm");
        if (location.textContent !== region) location.textContent = region;
        draw(view, explorer.activity(elapsed));
        requestAnimationFrame(frame);
    }
    status.hidden = true;
    frame(previous);
}
start().catch(error => {
    status.hidden = false;
    status.textContent = error.message;
});

