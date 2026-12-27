# HeLa plasma membrane reference

Open [the measured patch](http://localhost:8766/?seed=17#hela) or [the procedural control](http://localhost:8766/?seed=17#membrane).
Choose Grazing view, pause and press M to switch at fixed camera pose and simulation time.
R centers the active surface. Click to fly, then use WASD, Q/E, Shift and the mouse.
The wheel changes speed. Esc releases the pointer. Select Cell to leave the comparison.

## Evidence and preparation

The source is [OpenOrganelle, Janelia Research Campus](https://openorganelle.janelia.org/),
jrc_hela-2, recon-1, groundtruth crop1, s0. The [AWS registry](https://registry.opendata.aws/janelia-cosem/)
lists [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [manifest](hela_crop1_sources.json) records the source URL, transform, digests and modifications.
Rebuild with Python, NumPy and zstandard using
`python tools/extract_hela_midplane.py work/hela-cache` before the normal WebAssembly build.
The browser uses embedded samples and never contacts the source bucket.

The extractor checks 49 stored label chunks and two EM chunks for provenance.
Only pm, ecs and cyto annotations contribute geometry. Absent sparse blocks have fill value zero.
The central block 1/3/6 contains 42,280 membrane, 34,696 extracellular and 185,168 cytoplasmic voxels.
The first core voxel center in XYZ is (26631, 1283, 3299.89) nm.
Every one of the 192 × 192 XZ columns including the halo must have one continuous Y band
bounded by explicit exterior and cytoplasmic labels. With 2 nm Y spacing, the midpoint
in nm from the first halo sample is the sum of the first and last occupied indices.
The resulting 36 KiB asset retains the unsmoothed samples.

## Surface and population

Local axes follow source X, Z and negative Y. The exterior points toward positive local Z.
The 64 × 64 core spans 128 × 167.68 nm at pitches of 2 and 2.62 nm.
Rust smooths in physical coordinates with a Gaussian of standard deviation 4.5 nm.
The maximum deviation at core sample centers is 3.525 nm rounded up, within the 4 nm budget.
Bilinear interpolation and centered slopes drive placement and orientation.
The displayed elevation is signed height along local Z relative to the fitted surface.
The chart is centered at the procedural surface preset for comparison.
Its edges are open. A 12 nm halo supports neighborhood calculations beyond the visible boundary.
This mode isolates the patch and omits the rest of the cell. It cannot represent folds
with multiple membrane crossings in a column.

The [bilayer model](plasma_membrane.md) supplies all molecular detail and dynamics.
The annotation thickness has no effect on leaflet spacing. Integrated surface area per row
sets the site count at a nominal 0.645 square nm per site per leaflet before protein exclusion.
The DPPC control checks density over the central 40 × 40 nm and phosphate spacing across
paired orientations. Sterols have a 20% site probability before exclusion. Glycophorin A
uses the oriented 1AFO template. These choices are illustrative. No individual lipid,
protein, abundance or motion is resolved from the annotation. Changing the seed
resamples the molecules while preserving the measured shape. The two charts have
different site coordinates, so individual molecules do not correspond across modes.

Contact tests sample the central protein neighborhood at eight times for seeds 17, 42
and 314159. Rebuilding the neighbor list after six relaxation passes accounts for
new neighbors after protein exclusion. These sampled checks do not guarantee
collision-free dynamics at every location or time. Geometry tests check triangle
winding, normals, bounds, unique site keys and repeatable reactivation.

A short Chrome check at 1440 × 900, seed 17, animated grazing view, 90 frame intervals
after 0.5 s warmup gave 111 frames/s for HeLa and 99 for the procedural scene.
The respective 95th percentile intervals were 10.7 and 12.1 ms. This measures browser
frame callbacks at rest. Different background geometry and molecular populations
limit comparisons. This is a smoke test, not an isolated GPU benchmark.
