# Continuous atomic surfaces

In the world viewer use B or the surface switch to compare Continuous and CPK.
The slider scales the smoothing band k from 0% (CPK, bond pass skipped)
to 100% (default). B toggles between CPK and the last nonzero setting.
The camera, seed, simulation time and input capture do not change on a switch.
Pause first to compare the same geometry. The continuous style is the default.
It applies to the membrane and nuclear genome passes. Separate laboratory
and DNA inspector pipelines retain their own materials.

## Bond classes and global intensity

The bundled subset in `src/ccd_bonds.txt` contains 345 heavy-atom edges from
20 amino acids, DA/DC/DG/DT, CLR and [PCF](https://www.rcsb.org/ligand/PCF).
Run `python tools/import_ccd_bonds.py` to refresh it from individual RCSB
PDB Chemical Component Dictionary files. This standard-library preparation
tool reads the selected component loops only. Review the diff after a refresh.
No network access is needed by the renderer.

Each record stores component, atom IDs, [formal order](https://mmcif.wwpdb.org/dictionaries/mmcif_pdbx_v50.dic/Items/_chem_comp_bond.value_order.html)
and [aromatic flag](https://mmcif.wwpdb.org/dictionaries/mmcif_pdbx_v50.dic/Items/_chem_comp_bond.pdbx_aromatic_flag.html).
The vertex shader multiplies the original distance-dependent band by the
slider fraction and a visual weight. Single bonds use 0.65, double 0.85,
triple 1.00 and aromatic 0.80. Aromatic flags take priority for drawing
while Rust retains both fields. No current component contains a triple bond.
These weights are display choices, independent of bond energy or electron
density. At 100% each class reaches its own maximum.

The CCD describes individual components. Inter-residue peptide C–N and
phosphodiester O3′–P links and synthetic backbone junctions use the formal
single-bond class. No resonance correction is applied. The synthetic DPPC
sites map to PCF in generator order, including the jump from C30 to C47.
The two nonbridging phosphate oxygens use a fixed naming convention.

## Connectivity

The membrane pass streams DPPC template edges by segment and site index,
cholesterol by CLR atom name and glycophorin by PDB residue and atom name.
Each molecule finishes emitting its edges before scratch storage is reused.
The synthetic DPPC glycerol-to-ester connection can span 0.264 nm. The
coordinates are unchanged from CPK and are illustrative.

The genome pass uses the same named amino acid paths plus DNA atom names
for the wrapped 1KX5 structure and the generated linker. It preserves each
placement, connects successive pairs in antiparallel order and handles the
two terminal phosphates separately. The boundary from strand I to linker A
and J to B changes catalog chain identifiers. Segments longer than 0.23 nm
in the genome are skipped to avoid covering a broken junction. Missing atoms
do not generate shortcuts. Contact constraints and hydrogen bonds do not
supply covalent edges. No renderer infers bonds from visible neighbors.

## Optical model

The first pass remains CPK. Each near covalent pair adds a tangent transition
between its squared sphere fields. In midpoint coordinates let h be the half
axis from the first endpoint toward the second. Let m be the average squared
radius and q one quarter of the second squared radius minus one quarter of
the first. For local point p the blend is

    t = (dot(p,h) + q) / k
    F = dot(p,p) + dot(h,h) - m - k - k*t*t

The band is valid for |t| < 1. The endpoint caps retain the original radii.
The fragment shader solves F = 0 along the ray, shades with the normalized
gradient p − t h, mixes the two pigments and writes the same logarithmic
depth as the atom pass. The smoothing scale k is capped at 0.009 square nm
and fades from 8 to 14 nm. Normal depth testing resolves competing patches.
This is a pairwise approximation. Branch points can retain ridges. It neither
calculates electron density nor changes atomic radii or collision geometry.

## Verification

Rust tests check template coverage, separation of protein chains and DNA
strands, and identical atom coordinates, optical samples and nuclear poses
when switching modes. At seed 742470 the central image crops after a paused
Continuous → CPK → Continuous round trip matched pixel for pixel in both
the HeLa endosome and the chromosome view. Chrome at 1600 × 820 gave about
105 and 110 callbacks/s respectively in one 90-frame grazing sample. Other
runs varied substantially with machine load. These are smoke checks only.

## Local thermal response

The shared Rust model in `src/thermal_modes.rs` uses the same named CCD
edges in CPK and continuous views. At template creation, three seeded vector
fields are filtered by 16 Jacobi sweeps of (I + L) u = noise. L is the graph
Laplacian with dimensionless coupling 0.55 for single, 0.95 for aromatic,
1.35 for double and 2.1 for triple bonds. Stiffer neighbors move together
more strongly. These weights are independent of the surface slider.

The three drives have amplitudes of 0.006 nm and angular rates of 43, 57
and 71 radians per simulation second. Phases depend on the molecule, never
on the order of visible instances. The full atomic response
extends to 16 nm and fades smoothly to zero at 24 nm. In the world a slower
transverse field is superimposed on the individual vibrations. Its gain
rises from 0.018 to 0.052 nm per axis through 8 nm to keep collective
motion apparent at intermediate distances, then fades between 22 and 28 nm.
Each lipid samples the field at its center. Both ends of each synthetic
glycerol-to-ester connector share one displacement to preserve its length.
Proteins and chromatin sample it at each site, so the field can introduce
small local strain. The field is illustrative and does not model solvent flow.

The CPU reference uploads offsets only for active genome blocks. The GPU
path evaluates the offsets at draw time. Returning at the same simulation
time restores the same motion without integrating during absence. Membrane dynamics, fluid and coarse density samples retain their
own distance limits. The chromatin laboratory retains its own collective
nucleosome dynamics instead of the world field. The expensive contact solve
retains its 4.8 nm radius plus a fixed neighbor margin and existing exceptions
for tails and openings. More distant sites sample the cached modes directly.

The chromatin laboratory also projects the resulting excitation through
its existing contact, backbone and bond-length constraints. In the world,
modes couple adjacent linker pairs within a template. Dynamic junctions
between independently placed cores and linkers share rendered endpoints
with their atoms but have no additional inter-template spring solve.
This is a reduced, slowed animation model. The isotropic coupling also
damps transverse motion. It is not calibrated to a force field, temperature
or vibrational spectrum and adds no collision solver.

The isolated-pair regression uses 600 equal samples at 120 Hz with a
0.15 nm reference bond. RMS deviations in nm were 0.00379 (single),
0.00275 (aromatic), 0.00215 (double) and 0.00154 (triple). These numbers
describe that test only, not measurements of biological molecules.

## WebGL2 thermal evaluation

The default evaluates fine genome and membrane motion on the GPU.
The world supports `?thermal=cpu` for reference and `?thermal=gpu` for vertex
evaluation. Keep these parameters before the route fragment. Both paths use
the same templates, atom count, distance limits, colors and surface slider.

Rust prepares the filtered matrices once per template. Each matrix occupies
three RGBA32F texels in column order. Slots 9 and 10 hold the genome and
membrane matrices. The genome uses the 2D binding on slot 11 for CPU reference displacements.
The GPU samples matrices by template ID. The genome block supplies its
seeded phase, and each bond carries both site IDs and phases, including
the neighboring core at a linker junction. Stationary genome cameras reuse
the instance buffers until the view, aspect, focal length or surface mode
changes. CPU reference buffers instead include time-dependent positions.

The DPPC pass uses one 34-texel record per visible molecule in an RGBA32F
texture on slot 13. The first four texels hold the origin and phase, normal,
tangent and collective translation. The next 30 hold the constrained carbon
positions from contact sampling. When paused or outside the solver, Rust
evaluates the same coordinates directly. The vertex shader reconstructs the
remaining 20 sites from the shared local template. The 49 edges reference
those same sites. A separate batch omits the bond pass beyond the smoothing
range. Molecular bounds only cull uploads after the mechanics step.
The 26 nm atom horizon and 38 nm core horizon remain unchanged.

Protein and sterol particles retain seven floats per sphere. GPU rows pack element,
tail, species and template site into a single exact integer, followed by
phase and weight. Each phospholipid and sterol keeps one rigid collective
translation in Rust. Fine vibrations use the GPU. Ester oxygen sites inherit
the same mode and fade as their glycerol anchor. The protein uses the full
world field. Bond patches stop at 14 nm, inside the full 16 nm atomic range.
Rust retains leaflet packing, collision constraints, membrane undulations
and the separate chromatin laboratory's coupled solver.

This is an analytic vertex evaluation. No per-frame position readback is
required. GPU and CPU arithmetic may differ by rounding at grazing edges.

### Earlier comparison before DPPC instancing

Chrome at 1440 × 820, seed 742470, continuous surface. Two passes per
backend with a fixed 1/120 second simulation step, 200 stationary frames
then 100 frames of lateral flight. Values are average animation callbacks
per second across runs rounded to the nearest integer. They include
rendering, transfer and simulation cost and depend on hardware and load.

| View | CPU still | GPU still | CPU flying | GPU flying |
| --- | ---: | ---: | ---: | ---: |
| Genome | 92 | 165 | 88 | 164 |
| Perinuclear bilayer | 110 | 96 | 114 | 113 |

At 8.5 simulation seconds the mean absolute channel difference in matched
700 × 440 central crops was below 0.005 on a 0–255 scale in both views and
both surface styles.

### DPPC instancing comparison

Chrome WebGL2 at 800 × 450, seed 17, pore rim, continuous surface, with the
same deterministic lateral movement and 1/60 s simulation increments. Two
120-frame runs per backend in CPU, GPU, GPU, CPU order gave the following
intervals between world view updates. Both paths include the same tail
contact rejection test. The GPU option also enables genome vertex motion.

| Backend | Median per run (ms) | 95th percentile per run (ms) |
| --- | --- | --- |
| CPU | 12.2, 11.5 | 14.8, 13.3 |
| GPU | 8.7, 9.5 | 11.2, 12.8 |

The slowest GPU frame took 24.9 ms. These short local measurements include
simulation and drawing and do not predict performance on other devices.
A fixed-time 550 × 300 crop before flight differed by less than 0.001 on
average per channel on a 0–255 scale.
