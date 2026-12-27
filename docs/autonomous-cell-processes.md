# Autonomous cell processes

Stages 0 through 2 are implemented for cohesin. Later stages are proposals.
The browser drives a Rust clock in batches of up to four ticks before
checking whether a redraw is needed. The soft 2 ms budget is checked
between batches. The clock exposes `pending_seconds` for diagnostics.
Hiding the tab suspends elapsed time. A visible tab keeps advancing even
when the viewer only composites cached images. The display clock keeps
its original eight-second visual offset. Assembly and tail dynamics still
use local updates. The browser does not persist state across reloads.
The release replay test compares 120 seconds of one-second samples for
all copies under three viewing patterns. Debug builds use six seconds.
The scheduler controls timed transitions. The reduced motor controls load, extension and mechanical release. The linker
transport roll is a local continuity aid and does not drive the motor.

## Success criterion

Run seed 17 twice with identical recipes and timestamped interventions. Watch one cohesin site for 120 simulated seconds in run A. In run B, visit an endosome, pause, resume and return to the site at the same simulated time. Both runs must agree on the site's cycle, phase, DNA feed, bound partners, load and next transition. A third run without WebGL must produce the same history. The first visible frame must show the current loop, including both continuous linkers.

## Starting point before stage 0

- `web/world.js` advances a display clock with a frame delta capped at 60 ms. `web/world_renderer.js` calls simulation methods from the drawing path and skips genome updates in patch views.
- `src/chromatin_arm/nuclear_genome/streaming.rs` starts assembly on a visit and advances it inside 70 nm. Loop motors advance inside 65 nm after a 95 nm tile test. The nearest active site supplies the UI.
- `extrusion.rs` already chooses one open site per chromosome copy. `loop_motor.rs` already integrates a load-sensitive response at 120 Hz. Keep these model assumptions for the first comparison.
- `src/cell_world.rs` draws translation from a repeating 19 s phase. It does not track a transcript, a ribosome reservation or a completed product.

## Ownership and scale

The cell owns simulation time, world seed, process records, resource counts and scheduled events. Rust receives elapsed time and explicit commands. Camera position, visibility, render quality and GPU availability are absent from the advancement API. The browser owns input and presentation.

| Representation | Update policy | Examples |
| --- | --- | --- |
| Procedural structure | Resolve immutable data by stable ID on demand | Chromosome paths, lipid templates, pore anchors |
| Regional amounts | Update affected regions at scheduled exchanges or reactions | Free subunits, soluble molecules |
| Individual process | Schedule transitions or integrate a small mechanically coupled group | Bound motor, polymerase, transcript in transit |
| Local mechanics and rendering | Reconstruct and refine within the existing spatial budgets | Flexible tails, contact geometry, CPK atoms, density cascades |

A distant motor under load still needs a mechanical state. A nearby inactive locus needs no motor. Simulation fidelity follows causal dependencies. Rendering fidelity follows distance and projected size.

```text
Monotonic elapsed time + commands
            |
            v
Rust clock -> due events + active mechanical groups -> committed world state
                                                           |
                                                 read-only spatial query
                                                           |
Camera + optical range ------------------------> local geometry -> WebGL2
```

## Stage 0 — Establish a reproducible clock

1. Add a Rust simulation clock with integer ticks, a fractional time accumulator and explicit pause. Keep the cell's existing pause control. Use 120 ticks per simulated second initially to match the motor integrator. Event timestamps use ticks, public durations use seconds and positions use nm.
2. In `web/world.js`, advance before the redraw decision. Preserve the short camera movement clamp separately. Keep excess simulation time as pending work. Never drop elapsed time on a slow visible frame. Start with a 2 ms main-thread work budget per frame. Publish only complete ticks and expose lag in diagnostics.
3. Propose freezing on tab suspension and rebasing the browser timestamp on resume. A visible but motionless camera, another destination or a hidden panel never pauses the simulation. Offline progression is a separate feature.
4. Build a headless replay test with the same elapsed time partitioned into 30, 60 and 144 Hz callbacks, intermittent stalls and zero draws. Drain pending work before comparing equal ticks. Record command ticks explicitly.

Exit when pause, repeated reads and redraws leave time unchanged, and every replay reaches the same tick and state.

## Stage 1 — Prove autonomy with the 46 existing loop sites

- Split `Extrusion::advance` into advancing the response and sampling the current deformation. Retain only the mechanical degrees of freedom, random state and binding state needed to evolve the site. Construct detailed linker frames and protein geometry on demand.
- Advance all 46 reduced responses in stable copy order. Use one owner for integration steps so the existing accumulator cannot advance twice. Preserve the loading, extrusion, holding and relaxation rules. Give sites independent deterministic streams and stagger initial conditions using a reproducible warm-up. Record that warm-up in the scenario.
- Replace `update_loop(world, seconds)` with a camera-free simulation step and a separate view query. The 95 and 65 nm checks may still gate geometry. Visiting a site only moves the camera. Draw every visible active site even when the panel describes only the nearest one.
- Compare a single continuously observed motor against the original integrator at identical initial conditions. Then run the three-way test above. Check attachment continuity across tile boundaries and repeated camera exits. Record motor time separately from geometry time.

This is a bounded reference implementation. Do not scale a 120 Hz loop to every potential binding site. If the 46 responses exceed budget, profile the strand integration before changing the model.

## Stage 2 — Schedule sparse events and finite resources

The Rust queue keeps one live deadline per copy. Integer ticks, priority,
copy index and generation order entries. Replacement or cancellation
invalidates older generations. Eligibility draws mix the seeded site ID,
a cohesin tag and the cycle number. Rendering consumes none of these draws.
A pool number identifies a single complex across transfers and determines
its surface variation within the seeded world.

The embedded loop recipe defines an illustrative capacity of 30 across
46 sites. These values demonstrate contention and do not estimate nuclear
abundance. At each tick, completions precede new requests. A FIFO assigns
free units to the oldest requests, breaking simultaneous ties by copy.
Loading reserves a unit. Loading and holding end at scheduled deadlines.
Feed progress and relaxation depend on the strand solver, including any
viscosity changes. After relaxation the unit remains reserved during the
0.8 s departure, then returns once. Another site can claim it on that same
tick, so zero free units can coexist with ongoing transfers. The former
site waits 0.5 to 2.5 s before requesting again. Recovery and queueing
require no integration or per-site polling. Rates for timed events are
fixed for a run. The browser shows the nearest site's phase, molecule ID
and cycle alongside global inventory and queue counts.

Run `cargo test --release simultaneous_claims -- --nocapture` for the
46, 460 and 4,600 request stress test with 30 units. It measures empty
deadline checks and blocked arbitration only, excluding rendering and
mechanical integration. Storage scales with candidate count. This test
uses synthetic requests and does not construct thousands of strands.
The three-route replay checks conservation and membership at every sample.

## Stage 3 — Couple mechanics across resolutions

Give each interaction one authoritative owner. Keep occupancy, tension, extension, anchor pose and any consequential recoil in the reduced model. The local solver follows those constraints and adds fine motion. If a tail contact or pore deformation changes a binding decision, implement its reduced force or threshold for every affected active group before allowing it to influence events. Feeding back forces only while watched would bias the world.

Use separate entry and exit distances and prewarm detail behind the fluid. Reconstruct from the current anchors, velocities and stable thermal phase. On eviction discard only visual residuals. Never replay missed atomistic frames. Keep explicit demo restarts in an isolated scenario or record them as commands. Migrate nucleosome assembly next, including the current visit-triggered start.

Test repeated activation, pause, crossed segment boundaries, a jump mid-attachment and load transfer to neighboring nucleosomes. Compare forces and joint errors to continuously detailed runs. Document tolerances before enabling each approximation.

## Stage 4 — Follow one product through the cell

Use a synthetic locus in exposed chromatin. Keep its accessibility and DNA occupancy explicit. Model a sequence of eligible events from recruitment through transcription, transcript processing, transport to an available pore, export, ribosome binding, translation, release and eventual turnover. Assign a stable ID to the transcript and link each product to its parent. Store progress along a path or sequence and reconstruct geometry only as needed.

Start with one locus, one pore and a limited ribosome pool. Track compartment membership and transfer ownership atomically when crossing a boundary. Block export when the pore is occupied. Test that a transcript cannot be translated before export or completed twice. Replace the repeating translation display only when it can consume these records. Use an optional read-only event history to locate an already-running process without triggering it.

Rates, concentrations, delays and kinetic assumptions belong in versioned recipes. Label illustrative values and document sources, units, omitted steps and validation limits before making scientific claims.

## Stage 5 — Scale and persist

Partition by spatial region and chromosome interval using the existing world indices. Keep sparse overrides for changed entities. Transfer mobile records between regions without changing IDs or duplicating reservations. Aggregate indistinguishable free molecules into regional counts. Drawing a sample from a count must never consume it.

Checkpoint seed, model and recipe versions, tick, pending events, process generations, resource ledger, random counters and reduced mechanical state. Rebuild spatial indices and GPU data on load. Compare replay after restore with uninterrupted execution. Move the same Rust scheduler to a worker only if measurements justify it. Publish versioned snapshots and interpolate presentation between committed states.

## Release gates

- Compare event histories, resource totals and sorted process records across camera paths, visibility ranges, CPU/GPU rendering and headless execution. Require exact discrete agreement in the same build. Define numeric tolerances for continuous values across platforms.
- Measure 120 simulated seconds at a fixed seed and internal resolution. Report median, p95 and p99 frame times, simulation time, tick lag, peak resident atoms, queue size and WASM memory. Compare with the same flight before each stage. Initial targets are p95 simulation work below 2 ms per frame, no growing backlog and less than 10% p95 frame-time regression.
- Under pressure, reduce optional visual work first. If simulation falls behind, report the lag and preserve event order. Never freeze unseen regions to protect FPS.
- Run formatting, Clippy, Rust tests, the WebAssembly build and browser checks for each runtime change. Keep navigation, pause, seed and the existing physical scale intact.
