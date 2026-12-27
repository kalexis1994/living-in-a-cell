# Chromatin rendering and tail dynamics

[Open the exposed loop](http://localhost:8765/chromatin.html#loop) or [inspect histone H3 chain E](http://localhost:8765/chromatin.html#tail). The compact station uses #compact. Earlier Spanish fragments still work.

## Continuous fluid in the cell view

The world and chromatin laboratory share the liquid renderer. World landmarks, membranes, the reference fragment in the world, translating particles and local chromatin use a single premultiplied color layer and logarithmic depth. The fluid combines this layer with scattered light and optical density. The medium uses distance in nanometers from the eye regardless of the active destination, travel speed or nuclear boundary. Camera-facing membrane normals work from either side. The standalone experimental reference keeps its original illumination.

World detail fades from 7 to 28 nm. Broader structures scatter residual light out to 112 nm. The diffuse mass uses exponential attenuation with a smooth cutoff at 2,450 nm, so the remote whole-cell and nucleus presets show fluid. **Approach membrane** moves the camera 24 nm outside the seeded boundary. The wheel controls flight speed. The optical parameters are illustrative, without experimental calibration.

The 64³ volume records occupancy independently of chromosome ID. The nuclear viewer draws local shadows from the same atom block centers and DNA frames as the near pass. These samples fade before the streaming boundary. Static frames reuse cached geometry while distortion animates, and pausing freezes the fluid clock.

## Nuclear genome in the cell view

[View the nucleus](http://localhost:8765/?seed=17#nucleus) or [fly to the first copy](http://localhost:8765/?seed=17#genome). The cell viewer owns the camera. Choose a homolog in the chromosome menu and use **Go to fiber**. The counter shows resident cores and the estimated total. The reference model uses 46,XX in G1. A and B identify the two copies without assigning ancestry. Chromosome lengths come from the [GRCh38 placed scaffold and gap totals](https://www.ncbi.nlm.nih.gov/grc/human/data?asm=GRCh38). Dividing each length by an assumed 197 bp per repeat and rounding each copy up gives 30,772,028 logical cores. Those counts are illustrative. The model neither loads a human sequence nor guarantees base-by-base coverage.

The global seed chooses the layout and supplies a common mask for 46 distinct streams. Multiplication by an odd stride followed by XOR with that mask assigns one stream per copy. All positions are in nanometers. The nominal nuclear radius is 3,000 nm. A seeded spanning tree joins adjacent eight-tile cycles inside the deformed envelope with clearance for the nucleolus and the central reference fragment. Each copy gets an independent interval of that coarse path. No DNA link crosses from one chromosome to the next. Tiles are 108 nm across. Each contains up to 512 logical positions on a rotated and reflected Hilbert traversal with 13.5 nm nominal spacing. The shared endpoints on neighboring faces preserve continuity. This packing is synthetic, with a lattice bias and approximate steric clearance. It does not infer experimental territory boundaries or homolog-specific variants.

The global index stores tile coordinates, traversal orientation, copy and first ordinal. A shared lookup inverts the 8³ traversal. The engine checks only nearby lattice cells, keyed by copy and ordinal. It refreshes after 4 nm of travel using a 56 nm radius with a 28 nm atomic horizon. Guard space covers outgoing links. Only local poses and linker frames persist, and departing entries are discarded. Static density on a 64³ grid represents the distant fold in the fluid. The WebGL catalog stores a single 1KX5 reference and a reusable linker template. The 12-float placement includes a shading key. Persistent identity stays in Rust.

The nuclear overview uses static local geometry and terminal-frame interpolation. Linker pair counts depend on arc length. The detailed chromosome laboratory below remains a separate model with thermal breathing, obstacle relaxation and contact constraints. It does not synchronize motion or positions with this nuclear layout.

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

The exposed segments of A, E, H, B and G use damped angular impulses at N–CA hinges. The seed combines the core index, terminal atom index and impulse number. Each hinge receives the same impulse with an additional 0.029 s playback delay per hinge from the root. Increasing angular gain toward the tip and a decaying sinusoidal response produce a delayed rebound. Four recent impulses reproduce the response without integrating dormant atoms. Local distance and contact constraints still apply. The maximum solved excursion expands culling bounds without changing any atom radius.

This is an illustrative animation of thermal flexibility. The timing, angles and displacement are not experimental measurements or a molecular dynamics trajectory. Synthetic linker crossings may remain. The 2.5 s chain E test at 310 K reached a tip displacement of 0.576 nm relative to the core. The root moved less than 0.001 nm. Chrome at 1920 × 1080 with natural colors and soft lighting measured 164.9 FPS in the loop and 157.0 FPS in the compact area with physics enabled, versus 164.8 FPS for both at rest. Results are hardware and path dependent.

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
