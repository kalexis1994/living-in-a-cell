# Perinuclear endosome pilot

[Deformable endosomes](vesicle-deformation.md) describes the current surface model and timings. The packing and initial measurements below use nominal spheres.

[Open the HeLa region](http://localhost:8766/?seed=742470#perinuclear).
Use Perinuclear view and Nuclear surface to fly along the measured boundaries.
Bilayer, Grazing view, Exterior and Lumen use the selected simulated endosome.
R returns to its outer face. The thermal model and distance limits are shared with
the [synthetic control](endosomes.md). Switching distributions in the overview
keeps the preset fixed. A molecular preset follows an ordinal in the new realization.

## Sources and limits

[OpenOrganelle, Janelia Research Campus](https://openorganelle.janelia.org/),
jrc_hela-2, N5 labels, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
The [manifest](hela_endosome_sources.json) records source and derived SHA-256
digests and crop coordinates. Rebuild with
`python tools/prepare_hela_endosomes.py work/roi` before building WebAssembly.
Preparation used NumPy 2.5.2, SciPy 1.18.1 and scikit-image 0.26.0.
The engine embeds 740,520 bytes of derived binary data before compression.

Four adjacent blocks per label span X 12–13, Y 0 and Z 6–7.
The physical extent in source XYZ is 4096 × 2048 × 5365.76 nm.
Local XYZ axes follow source X, Z and negative Y. Fine endosome IDs at s1
use 8 × 8 × 10.48 nm samples. Nuclear, plasma membrane and extracellular
masks at s2 use 16 × 16 × 20.96 nm. Both lattices share a physical corner.
The open nuclear and extracellular boundary meshes use Gaussian smoothing
with a 32 nm standard deviation and marching cubes with a four-sample step.
These are segmentation-derived silhouettes. Molecular detail applies only to
the generated vesicles. The membrane surface from stage 1 remains separate.

IDs are joined before removing edge-touching and disconnected objects.
125 complete IDs remain. A common center support excludes sites within 117 nm
of any nuclear, extracellular or plasma membrane voxel center, or within 90 nm
of a crop face. This reserves a synthetic 80 nm radius plus clearance for
sampling error. 109 segmented centroids qualify. The browser chart compares
normalized counts across the full crop, with amber marks for measured fractions.
The equivalent-radius quartiles are 66, 78 and 125 nm for the eligible set.
Model radius is fixed, informed by that scale. This exploratory split is not
an independent biological replication. No enclosed cargo or measured shape dynamics
are inferred. The original cellPACK hiPS mesh, absolute count and units are
not transferred. The [stage 2 recipe](endosomes.md) supplies the exponential
decay and packing hypothesis.

## Validation

Run `cargo test validate_held_out_half -- --nocapture`.
The negative-X half supplies 67 reference centers on 27,636 grid sites.
Scaling that density to all 51,549 sites gives 125 generated vesicles.
The equality with the unfiltered complete count is coincidental.
The positive-X half has 42 eligible reference centers on 23,913 sites.
Distance is measured to the nearest in-crop nuclear voxel center.
Truncation can bias distances near the crop limits. Proposals use a fixed
64 × 64 × 83.84 nm grid, rounded to nm, and a 100 nm inter-sphere gap.
The maximum nuclear distance is fixed at 2068 nm for gradient normalization.

Across seeds 742470–742479 both methods placed all requested spheres.
Pair overlap volume was zero and all centers passed the mask and edge checks.
Exclusion is against the sampled masks and spheres, without other organelles.
Uniform placement gave lower mean total variation distance on the held-out
250 nm histogram (0.284 versus 0.499) and lower mean absolute count error
(15.2 versus 16.8). It remains the default. Both overestimate occupancy.
Nearest-neighbor center distance quartiles in nm were 304/357/444 observed,
290/361/427 uniform and 284/323/382 biased. Neighbors can cross the split.
Held-out radius quartiles were 63/82/133 nm measured and 80/80/80 modeled.

| Nuclear distance (nm) | Accessible µm³ | Observed per µm³ | Uniform per µm³ | Gradient per µm³ |
|---|---:|---:|---:|---:|
| 0–250 | 1.1240 | 6.23 | 6.76 | 21.35 |
| 250–500 | 2.2826 | 2.63 | 7.32 | 10.30 |
| 500–750 | 1.9008 | 8.42 | 7.05 | 4.73 |
| 750–1000 | 1.0117 | 6.92 | 6.33 | 1.48 |
| 1000–1250 | 0.8122 | 1.23 | 6.65 | 0.62 |
| 1250–1500 | 0.6405 | 6.25 | 5.00 | 0.47 |
| 1500–1750 | 0.3517 | 2.84 | 9.95 | 0.00 |
| 1750–2000 | 0.0862 | 0 | 11.60 | 0 |
| 2000–2250 | 0.0024 | 0 | 0 | 0 |

Chrome smoke test with seed 742470, 90 animated grazing frames per preset.
At 1600 × 820 median/p95 browser frame intervals were 6.9/7.7 ms for this
region and 7.3/9.2 ms for the synthetic control. At 2517 × 1237 they were
6.9/7.5 ms and 7.4/9.0 ms respectively. These short measurements include
different populations and do not isolate GPU time. Navigation checks covered
changing distributions, crossing a vesicle, release, return and switching
to both earlier scenes.
