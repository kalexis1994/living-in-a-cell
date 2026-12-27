# Chromatin rendering and tail dynamics

[Open the exposed loop](http://localhost:8765/chromatin.html#loop) or [inspect histone H3 chain E](http://localhost:8765/chromatin.html#tail). The compact station uses #compact. Earlier Spanish fragments still work.

## Continuous fluid in the cell view

The world and chromatin laboratory share the liquid renderer. World landmarks, membranes, the reference fragment in the world, translating particles and local chromatin use a single premultiplied color layer and logarithmic depth. The fluid combines this layer with scattered light and optical density. The medium uses distance in nanometers from the eye regardless of the active destination, travel speed or nuclear boundary. Camera-facing membrane normals work from either side. The standalone experimental reference keeps its original illumination.

World detail fades from 7 to 28 nm. Broader structures scatter residual light out to 112 nm. The diffuse mass uses exponential attenuation with a smooth cutoff at 2,450 nm, so the remote whole-cell and nucleus presets show fluid. **Approach membrane** moves the camera 24 nm outside the seeded boundary. The wheel controls flight speed. The optical parameters are illustrative, without experimental calibration.

The 64³ volume records occupancy independently of chromosome ID. The nuclear viewer draws local shadows from the same atom block centers and DNA frames as the near pass. These samples fade before the streaming boundary. Static frames reuse cached geometry while distortion animates, and pausing freezes the fluid clock.

## Nuclear genome in the cell view

[View the nucleus](http://localhost:8765/?seed=17#nucleus) or [fly to the first copy](http://localhost:8765/?seed=17#genome). The cell viewer owns the camera. Choose a homolog in the chromosome menu and use **Go to fiber**. The counter shows resident cores and the estimated total. The reference model uses 46,XX in G1. A and B identify the two copies without assigning ancestry. Chromosome lengths come from the [GRCh38 placed scaffold and gap totals](https://www.ncbi.nlm.nih.gov/grc/human/data?asm=GRCh38). Dividing each length by an assumed 197 bp per repeat and rounding each copy up gives 30,772,028 logical cores. Those counts are illustrative. The model neither loads a human sequence nor guarantees base-by-base coverage.

The global seed chooses the layout and supplies a common mask for 46 distinct streams. Multiplication by an odd stride followed by XOR with that mask assigns one stream per copy. All positions are in nanometers. The nominal nuclear radius is 3,000 nm. Each chromosome copy gets a separate connected territory inside the deformed envelope with clearance for the nucleolus and central reference fragment. No DNA link crosses from one chromosome to the next. Tiles are 102 nm across. Each uses a rotated and reflected path on a lattice with 12.75 nm nominal spacing. The shared endpoints on neighboring faces preserve continuity. This packing is synthetic, with a lattice bias and approximate steric clearance. It does not infer experimental territory boundaries or homolog-specific variants.

### Interphase territories

Use `?seed=17&fold=territory#genome` or select a copy and choose **Territory edge**.
The camera seeks open space beside that copy, preferring an interface with
another copy. The local optical volume interpolates between teal and mauve
by copy ID. These tints are visual cues, not unique labels or chemical data.
The two channels split the same deposit and use a 4 MiB base texture when
resident. Close molecular colors remain independent. Fluid limits still
apply, so an entire territory may extend well beyond the light.

Each 204 nm block holds eight tiles. The seeded layout shuffles the copies
and recursively divides the admissible blocks in proportion to their tile
budgets. A curved cut favors the longest direction of each group. Both
halves must be face-connected. Each copy grows a separate spanning tree
from near its centroid with random variation in the order of growth.
Unused blocks form gaps near the irregular edges. The tree stitches local
cycles into a single path, truncated at the copy's own tile and core counts.
Only coarse positions, fold templates and indices are required globally.
The layout is reproducible within this algorithm version. Older seeds
retain their nominal lengths but resolve to new spatial positions.

This is a synthetic packing model. The boundaries are static at block
resolution, with local bends shared by neighboring fibers. No Hi-C data,
experimental territory shapes or chromosome-specific radial preferences
are imposed. The model does not resolve full steric interactions.
The shared camera cone modulates reflected light in the volume, bilayers,
scattering fluid and atomic material. Its angular falloff uses view space.
A distance term uses the fluid reach. The unlit material still absorbs
background light. This is an appearance approximation without global
illumination or shadow maps.

### Hierarchical packing in the cell viewer

Use `?seed=742470&fold=open#genome` with `open`, `transition` or `compact` for direct access.
The three comparison buttons target adjacent tiles of the same chromosome
around the opening nearest its genomic midpoint. The camera uses a 19 nm
standoff for all three and looks for a clear path between nearby cores and
linker samples. The region badge follows the nearest resident core within
28 nm. The counter covers a larger neighborhood and may include other
domains and copies.

Each copy seed generates a sequence of domains. A domain has four to seven
compact tiles, an opening ramp, one or two sparse tiles and a closing ramp.
Every tile contains eight octants with eight small 2 × 2 × 2 paths each.
Each small path can visit eight sites or cross directly between its two
adjacent endpoints. The ramp varies the number of full paths per octant
from seven to one or the reverse, with seeded choices of their locations.
The resulting compact, transitional and sparse tiles fit 512, 320 and 128
cores in equal volumes. The last tile of a chromosome can be partial.
A seeded stream chooses among eight paths for each compact or sparse tile.
A corner can move to an empty site across its unit square. Reversing a
subpath between parallel edges also changes the path through dense tiles.
Both operations retain adjacent lattice steps, unique sites and the same
terminal positions. The inverse lookup follows the chosen variant.

Each coordinate is displaced by a shared 512 × 512 transverse field. The
fields combine seeded axial and oblique walks to avoid identical profiles
along parallel rows. Each input walk stays within 10.5 nm of zero. Each
combined displacement is bounded by 21 nm and the difference between
adjacent samples by 2.65 nm. These three tables use 3 MiB per genome.
The same field spans all tiles and copies. The nominal axial
spacing of face neighbors is preserved before the 0.15–0.68 nm site jitter.
The local lookup expands by the maximum displacement beyond a half cell
and then checks the final center against the original spherical radius.
This reduces straight sight lines without modeling steric relaxation.
A foreground pass projects the resident molecular blocks ahead of the
volume and behind the visible atoms. It starts before atomic detail fades
and reaches 38 nm. A world-aligned 4 nm optical grid starts contributing
at 22 nm. It distributes 76/255 of the nominal weight at the core center
and 120/255 across six oriented samples from the 1KX5 DNA path. Three
samples between successive terminal contacts share the remaining 59/255.
These chords approximate the linkers only in the optical pass. Each
overlapping window reuses the old density and computes incoming slabs.
The cache uses an additional 4 MiB when populated. The coarse 64³ shadow
field distributes each group of up to 64 cores to eight neighboring grid
points using a representative warped position from the chain.
The first mip blend spans 45–182.5 nm for this grid. Other molecular
volumes keep their original cascade distances.
All variants retain identical entry and exit ports and face-adjacent steps.
Sparse paths consume fewer consecutive ordinals per volume. No nucleosomes
are removed from the chromosome or hidden to produce the effect.

Euchromatin and heterochromatin here describe illustrative packing regimes.
Their ratios, domain lengths and locations are design choices. No measured
epigenetic map, TAD boundaries, active transcription or loop extrusion are
encoded. The updated generator changes the coordinates of previous seeds.

The global index stores tile coordinates, traversal orientation, fold variant, copy and first ordinal. Each variant has a shared inverse lookup for the 8³ traversal. Empty cells have no ordinal. The engine checks only nearby lattice cells, keyed by copy and ordinal. It refreshes after 4 nm of travel using a 56 nm radius with a 28 nm atomic horizon. Guard space covers outgoing links. Only local poses and linker frames persist, and departing entries are discarded. Static density on a 64³ grid represents the distant fold in the fluid. The WebGL catalog stores a single 1KX5 reference and a reusable linker template. The 12-float placement includes a shading key. Persistent identity stays in Rust.

The nuclear overview uses local core geometry with moving histone tails and terminal-frame interpolation. Linker pair counts depend on arc length. The detailed chromosome laboratory below remains a separate model with thermal breathing, obstacle relaxation and contact constraints. It does not synchronize motion or positions with this nuclear layout.

## Seeded chromosome territory

[Visit the centromere](http://localhost:8765/chromatin.html?seed=17#centromere) or change the unsigned 32-bit seed and apply it to reload the scene. The default is 17. The cell, procedural laboratory and chromatin viewer share the seed via local links. The fixed molecular reference remains unchanged. The chromatin benchmark uses the live seed in its separate world and includes it in exported results.

This is a single synthetic G1 chromosome, one continuous duplex with a short arm, a centromeric interval and a long arm. The biological context is described in [The Global Structure of Chromosomes](https://www.ncbi.nlm.nih.gov/books/NBK26847/). The chromosome has no assigned human sequence or measured 3D conformation. Centromere and telomere locations are landmarks only. The model omits specialized terminal sequences, centromeric proteins, the remaining nuclear chromosomes and interactions with the nuclear envelope.

The original short arm retains its exposed loop. A 31-core bridge connects it to 180,000 more cores along a deformed order-six Hilbert traversal at nominal 19 nm spacing. This space-filling construction is a visual approximation. The default fold contains 238,187 nucleosomes. The variable lengths of generated linkers preclude using a fixed repeat length to report a genomic size. Navigation fragments are #pEnd, #pArm, #centromere, #qArm and #qEnd.

Rust derives deterministic streams from the world seed for the fold, orientation, thermal forcing, breathing and local strain. The repeatability guarantee covers a given build, inputs, camera path and simulation steps. Camera-dependent suspension changes elapsed active time. A seed does not restore playback state. Core transforms and thermal states are resident. Bounds on batches of 64 cores limit visibility and thermal searches. Linker geometry and atom corrections stay local. The distant fluid integrates a 160 × 160 × 128 density grid at 16 nm per voxel.

## Color and identity

C cycles forward and Shift+C cycles backward. Space pauses motion. Click to capture the mouse and use Escape to release it.

The shared WebGL catalog contains two RGBA texels per atom. The first stores local coordinates and radius in nm. The second stores atomic number, molecular species, chain slot and a reserved value. Species are DNA, H2A, H2B, H3 and H4 in that order. Chain slots 0–9 map to 1KX5 A–J. Slots 10 and 11 identify generated linker strands A and B. Stable core and catalog identifiers are independent of the draw list. Rendering uses 12 floats per block including a dynamic displacement texture row and center displacement in nm.

Natural mode interpolates the element weight linearly between 75%, 60%, 35%, 15% and 0% at distances of 1, 2, 4, 8 and 15 nm from the atom center. It clamps the endpoints. Molecules and Chains use a seeded, bounded brightness and saturation variation per chain instance. Elements uses a fixed CPK palette. Activity visualizes center displacement from rest, saturating at 0.5 nm. Linkers use their originating core. This measure does not indicate transcription. The region overlay can tint any palette.

## Tail response

All eight 1KX5 histones use the same inertial N–CA hinges in the arm,
genome and isolated assembly. Only the root drives the shared ElasticStrand solver.
The root follows the parent translation and rotation at the midpoint
of the first segment. Hinge spacing sets edge lengths. Each node
integrates forces from adjacent edges with mass per length and viscous
drag. The free tip carries half the terminal edge mass and has no external
traction. Both fixed-end and free-end strands use the same integrator.
The 1KX5 adapter projects local strain onto each allowed torsion axis
using the centroid of distal atoms as a lever. There is no prescribed
wave, per-joint excitation schedule or artificial delay.
The reduced constants in `recipes/histone_tail.json` are illustrative.
Proline rings are excluded. The model omits hydrodynamic interactions
between tails.

### Mechanical feedback at anchors

ElasticStrand integrates endpoint impulses from the same edge forces used
by the internal nodes, before solvent drag, at every numerical substep.
A free end transfers no impulse to an external body. With two imposed ends
both reactions are available. The cohesin contacts use the step-average
signed reactions. BodyImpulse sums linear impulse J and angular impulse
r × J for every world-space lever r measured from the parent center of
mass. The velocity update uses body mass and a scalar moment of inertia.
The next step moves the anchors with that body. Opposite impulses can
cancel in translation and still rotate the body.

The isolated reference uses the group's centroid and mean squared radius.
The arm solver applies the total after each 120 Hz core constraint step.
The nuclear overview integrates a confined recoil displacement and rotation
alongside the procedural rest pose. The original and displaced placements
are kept separate. Each linker follows the rigid endpoint transforms at its
two terminal pairs and caps, with smooth interpolation through the interior.
This propagates the local deformation without solving a chromosome-wide
reaction network.

Mass is normalized to one histone. The core mass combines eight histones
and 147 DNA pairs. The effective flexible strand density is 0.02 mass
units per nm. Stiffness and drag were scaled by the same factor to retain
the previous wave speed and damping ratio. These parameters are illustrative.
Flexible mass and parent inertia are coarse effective values. The strand
tracks reduced displacements rather than all atomic momenta. Solvent drag,
external drivers and geometric constraints can exchange momentum with the
system. Conservation tests isolate the undamped strand and its anchors.

In the laboratory, the local rigid pose comes from the thermal core solver.
In the genome and assembly the attachment also follows the shared thermal
displacement field at its full reference amplitude, independent of camera
distance. The isolated particle uses its own simulation clock for both
hinges and shading. The world solves the nearby copies within 40 nm and
discards distant joint states outside the visible horizon. The arm keeps
a bounded cache of inactive joint states and uses its existing local
contact solver. The genome and assembly do not resolve every steric contact.


This is an illustrative animation of thermal flexibility. The timing, angles and displacement are not experimental measurements or a molecular dynamics trajectory. Synthetic linker crossings may remain. During close inspection the arm solver adds contact passes only for mobile interbody pairs closer than 0.205 nm, up to 40 passes. Regression tests cover independent core motion, reversal, settling, anchor continuity and severe linker contacts.

## Linker continuity and twist

[Inspect the linker](http://localhost:8765/chromatin.html#linker) to read the pair count, local twist and spacing. These are the middle step of the selected linker, independent of the reticle. Twist removes bending by transporting the preceding frame. Spacing measures consecutive model centers, before atomic noise. T resets or enables thermal motion. Space freezes the current pose.

The reference is the local [1KX5 PDB](https://www.rcsb.org/structure/1KX5), with the existing B-DNA nucleotide templates. Run `python tools/fit_linker_anchors.py` from the project root with NumPy to reproduce the terminal fits. The preparation tool uses SVD for the sugar fit and a damped least-squares update for three 0.16 nm P–O targets at each end. It prints axes, centers and offsets for linker_path.rs. Reference coordinates stay intact. Each generated strand preserves its own identity namespace. I continues through A toward the next I, and J runs antiparallel through B. Each missing 5′ phosphate contributes a generated P, OP1 and OP2 group.

A cubic guide leaves and approaches the two fitted axes. Nearby wrapped DNA, protein landmarks and adjacent linker guides provide approximate steric exclusion. The immutable fold determines the pair count from the relaxed arc at 0.34 nm per step, with a template capacity of 320 generated pairs. A bounded cache holds 1,024 routes. Live anchors deform each route and local contacts relax it. Parallel transport distributes residual twist while matching both terminal frames. The same pair placements drive drawing and local atomic constraints. Fog uses the same deformed guide at every distance. Twelve midpoint samples carry optical mass proportional to arc length, including both phosphate groups. Each cached guide is refreshed when either anchor or a neighboring obstacle advances, and cleared on thermal reset. The camera never selects a straight substitute. The old straight-linker benchmark in the benchmark history predates this model.

Seeded longitudinal and torsional modes vanish at the first and last generated pairs. They use playback time and the thermal amplitude scale. The wrapped I/J pairs have smaller coordinated displacements around neighboring sugar midpoints, tapered to zero at both ends and outside the local atomic range. These are illustrative modes, without calibrated elastic constants, full chemical force fields or continuous collision detection. The synthetic fold may still contain interpenetrations. Interior backbone corrections fade near the solver boundary.

At 310 K, the five-link test measured a maximum terminal P–O distance error of 0.000128 nm in the pair placements. With identical anchor poses, the largest change from internal modes was 4.44 degrees of step twist and 0.0182 nm of step spacing. In a separate 50-sample contact test, the number of detected nonbonded interbody contacts below 0.18 nm with both local mobility weights above 0.9 fell from 50 to zero after projection. Smaller overlaps persisted. These measurements cover the tested links and times only.

## UI language

English is the source language. Spanish translations live in web/locales/es.js. The ES/EN control in the cell and chromatin headers saves a browser preference and reloads the current route. Localize new static markup and dynamic messages through web/localization.js. Preserve PDB identifiers and internal route and mode keys.

## Stage 1 — Manual nucleosome breathing

[Open the breathing inspector](http://localhost:8765/chromatin.html#breathing). Clear **Spontaneous breathing**. Move the release target from 0 to 30 bp or use the open and rewrap buttons. This inspector targets the exit of the central exposed nucleosome only. The camera remains free during motion. Space pauses playback and T toggles thermal motion independently of the release target. The release drive suspends beyond 48 nm. Returning preserves the same pair IDs, contact weights and angular state.

The reduced model rotates the paired residues around an axis through the two O3′ sites crossing each boundary. This preserves reference backbone distances before thermal corrections. Each phosphate in the last 30 pairs can form a reversible constraint with the closest histone nitrogen within 0.85 nm in the reference pose. These 31 geometric proxies describe adhesion in this model only. They are neither measured binding sites nor new chemical bonds. The display counts attachment weights above 0.5. A returning contact can bind when its separation exceeds the reference by less than 0.14 nm.

A manual front advances at 16 bp per playback second. Damped angular springs integrate at 120 Hz with restoring torque from attached contacts. The drive includes a directional bias selected for clearance in this specific exposed fold. The terminal transform follows the moving nucleosome and feeds the outgoing linker guide, including the fluid silhouette. An iterative arch adjustment targets the pre-release contour length while preserving both terminal frames. With thermal motion disabled the cores remain stationary.

The reference sweep checked 59 inter-residue P–O distances and screened the released atoms against host histones and the two adjacent cores at each whole-pair setting. The 0 → 10 → 30 → 15 → 0 test measured a peak exit displacement of 2.33 nm and a linker length error below 0.0001 nm. These checks use stationary anchors. Thermal motion and synthetic linkers can still produce overlaps. No polymerase, strand separation or autonomous transcription is simulated.

## Stage 2 — Thermal breathing and linker feedback

The interactive arm enables spontaneous breathing at the central exposed exit. Choose **DNA exit** for the hinges or **Neighbors** to frame the three consecutive cores. Both views keep the current simulation state. Space pauses playback. T resets core motion and freezes the spontaneous front until thermal motion resumes. The dedicated FPS benchmark uses a separate arm with breathing disabled.

At each 1/120 s step within 48 nm, a seeded random stream samples the start of an excursion from a settled wrapped state. Its rate is h exp(3(h − 1)) per playback second with h = temperature / 310 K. After each released pair, the probability of reversing increases with the fifth power of released fraction and the previous relative load, and decreases with temperature. Rebinding continues to zero, with contact recovery required before another excursion. The 30 bp cap, direction bias, rates and time scale are illustrative. This is a single-exit stochastic model with paired strands, without polymerase or sequence-dependent energetics.

The outgoing linker resists changes to its reference end-to-end vector. Its spring coefficient ramps from zero to 14 per second squared over the first 0.4 nm of exit movement. Equal and opposite impulses act at the two attachment sites when both cores are active. Their lever arms generate torque. Existing chain springs and distance constraints propagate motion to the upstream core and beyond. The guide uses its original contour length throughout the cycle, including while wrapped. Obstacle avoidance remains approximate.

The green trace shows released fraction and the amber trace shows the magnitude of the spring acceleration divided by 28 nm per playback second squared. The plot clips at one, while the numeric readout remains unclipped. Samples represent the last 60 active inspector updates. The two neighbor values show total displacement from rest in nm including thermal noise. Only the paired runs in the regression test isolate the reaction under identical noise. These values are model diagnostics without experimental force or time calibration.

## Stage 3 — Independent exits in the exposed loop

The interactive arm now enables breathing across the 132 exposed cores. The central exit is the initial inspection point. Select a row to visit another exit, then choose **Neighbors** for a wider view. The rows show the one-based core number, released pairs in green and outgoing relative load in amber. Manual mode targets the selected exit. Other exits return toward the wrapped state when their thermal solver runs. Turning thermal motion off freezes automatic breathing.

Each visited exit shares the reference coordinates and atom assignments. Its hinge angles, contact weights, release front and seeded random stream belong to the persistent chain index. The central stream keeps its stage 2 seed. Only nearby exposed cores within the 48 nm activation radius advance. Leaving that region suspends the exit without consuming random numbers. The existing core neighborhood search still checks rest centers when the camera moves by 2 nm. Mechanical integration runs only on the local active set.

The fixed step accumulates all adjacent linker reactions before moving any core. Both attachment cores must be active for the reaction. The shared core's translation and rotation affect the next link's mismatch, which feeds back into its release probability. The active boundary limits how far tension can propagate. Distant suspended exits retain their state without integrating elapsed time.

Each exit uses the same 1KX5 hinge bias. The model does not resolve every possible collision in every local fold. The seven-link regression checks endpoint continuity, contour and pair count through a seeded five-second run. A second test suppresses just one upstream exit with matching core noise and checks the downstream load, independent release fronts and suspension across a camera jump.

## Local cohesin loop

Open `/?seed=742470&fold=loop#genome` or use **Cohesin loop** on the chromosome panel.
Each copy has one reproducible example in an open tile near one third of its chain.
The 46 sites share 30 reusable complexes. Only sites with a reserved
complex advance mechanical state at 120 Hz. A common eight-second prehistory
staggers requests by copy seed and is excluded from the time display.
The site keeps its DNA when the complex leaves. The violet envelope moves
along the local normal and fades by reducing the radii of its render sites.
This is an illustrative handoff. Free complexes have inventory identities
but no spatial trajectory, diffusion model or resolved gate topology.
See [event scheduling](autonomous-cell-processes.md#stage-2--schedule-sparse-events-and-finite-resources).
The 95 nm tile test and 65 nm site test gate detailed linker reconstruction
and protein rendering only. Every nearby site contributes geometry. The
nearest supplies the panel. Pausing freezes the clock and contact motion.

The example draws inspiration from two-sided extrusion in
[Davidson et al. (2019)](https://pubmed.ncbi.nlm.nih.gov/31753851/).
A central wrapped nucleosome rides between two moving contacts.
Each flanking linker gets a synthetic integer pair count at initialization
from its extended path. Sliding redistributes its contour between a reservoir
and the loop. Bisection fits the reservoir, and transported frames preserve
the two junctions. The displayed span sums the two inside linker arcs,
excluding wrapped DNA. Load is mean end force magnitude divided by stall force.

### Mechanics and approximations

The engine integrates vector displacements on an elastic strand. An edge
of length L has stiffness rigidity / L. Each inner node carries half the mass
of its adjacent edges. The central node also carries the mass and drag of
147 wrapped base pairs at the same linear density. Damping depends on drag per length, linear mass density
and relative viscosity. The time step is subdivided according to the shortest
edge and material wave speed. Two imposed feeds slow with load and relax
after a hold. Each signed end reaction drives a separate damped elastic tether
with seeded thermal forcing at 120 Hz. The residual offset from the local
linear profile bends the corresponding arm of DNA. The protein and DNA
share moving contact positions. Differential motion tilts the hinge.
A 0.52 nm offset limit reserves slack for the contour fit.

The build embeds `recipes/loop_extrusion.json` using serde and serde_json.
Lengths are in nm, rates use simulation seconds, and mass, energy and force
use a normalized mass scale. Parameters and time are illustrative. Contact
motion is driven by strand reactions, with no iterative feedback of the
3D contact geometry into the strand solver. The violet clusters represent
a coarse procedural envelope. They have no experimental atom assignments.
The example omits genomic site mapping, full dissociation, steric exclusion,
barriers and propagation beyond the two flanking cores.

## Progressive assembly of a reference particle

Use **Chromosomes → Nucleosome assembly** or `/?fold=assembly#genome`.
This is an isolated 147-pair fragment in the reserved nuclear inspection volume.
It is separate from the seeded chromosome copies. Visiting it enables the local
model. Travel beyond 70 nm suspends the state, including velocities and the
fractional step. Returning resumes it. Replay resets the sample in place.
The viscosity control is shared with the cohesin example.

[RCSB 1KX5](https://www.rcsb.org/structure/1KX5) supplies all heavy atom
coordinates and the final conformation. Chains I and J share a frame per
opposing residue pair. Chains A/B/E/F form the H3–H4 tetramer and chains
C/D and G/H form two H2A–H2B dimers. The sequence of intermediates follows
[a simplified in vitro assembly pathway](https://pmc.ncbi.nlm.nih.gov/articles/PMC8529108/).
The order of the two sides, starting poses, contact windows and illustrative
kinetics are modeling decisions. The reference contains no trajectory.

The solver integrates translations in displacement coordinates relative to
the reference, with a 1/240 simulation second step. Adjacent displacements
are coupled elastically. Docking springs and relative velocity damping exert
opposite forces on the two partners. Pair and histone masses use normalized
units. Damping scales with relative viscosity. Bend coordinates have angular
velocity and a restoring torque toward the reference curvature, weakened by
separation. The next joint becomes eligible when its inner neighbor bends.
The two dimer sites become available in succession as the DNA wraps.
A smooth ramp over the integrated bend of each arm replaces binary docking
forces. The contact latch only drives the panel, which counts captured histones
and pairs reaching 95% of their target bend.

Free dimers receive seeded translational and angular Langevin kicks, with
velocity variance based on drag, group mass and the reference radius of
gyration. A weak spring limits excursions from each starting pocket.
Increasing access to the binding site attenuates these kicks and strengthens
the docking and rotational alignment springs. The tetramer starts with
seeded velocity and orientation and is attracted to the dyad immediately.
The same world seed reproduces the approach after a replay.

The assembly shares N–CA hinges with the chromatin arm. Its flexible
N-terminal ranges are model choices for 1KX5 (H3 through residue 24, H4
through 10, H2A through 6 and H2B through 12). The root follows the
translation and rotation of its group, including recoil after capture.
Viscosity damps joint velocity. Atlas slices, bond endpoints and density
samples follow the same segment transforms. These modes approximate
thermal bending and do not resolve transient binding of tails to the DNA surface.

The pose pass removes unbound superhelical curvature around the local
reference Z axis and carries rotations from the dyad to each end. It projects
both inter-pair backbone constraints on each rigid frame before rendering.
Rendering, covalent fusion and optical density use the same placements.
These corrections do not feed back into velocity. The reduced model omits
explicit solvent, chaperones, atomistic charge interactions, excluded-volume
collisions, unbinding and exact angular momentum conservation. Overlap can
occur during approach. Parameters in `recipes/nucleosome_assembly.json` are
illustrative and embedded at build time.
