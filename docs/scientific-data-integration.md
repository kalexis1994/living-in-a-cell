# Living in a Cell | OpenOrganelle and cellPACK integration plan

Research snapshot · 2026-12-27 UTC · Design and data probes only

[Stage 1 implementation and validation](hela-membrane.md) are documented separately.

[Stage 2 endosome experiment and import limits](endosomes.md) are documented separately.

[Stage 3 perinuclear pilot](perinuclear.md) includes the held-out comparison.

## Decision

Start with a measured plasma membrane patch and the existing Rust bilayer.
Run a separate cellPACK recipe experiment with endosomes. Connect the two
only after each passes its own validation. The common interface is a physical
surface or compartment plus a population rule. Keep Rust, WebAssembly, WebGL2,
the existing flight camera and the current synthetic cell as the default.

| Question | Evidence | Limit |
| --- | --- | --- |
| Where are compartments? | OpenOrganelle EM, annotations and predicted segmentations | Segmentation uncertainty, acquisition boundaries and possible multiple cells |
| What is a plausible spatial distribution? | cellPACK object and region definitions, counts and gradients | Parameters belong to the experiment that produced the recipe |
| What do the molecules look like? | DPPC model, CLR ideal coordinates, oriented 1AFO domain | No atom identities or lipid composition inferred from EM |
| What moves? | Local Rust constraints and seed-derived motion | Neither source supplies a calibrated time evolution of this cell |

Retain three provenance categories in the manifest and context panel. Raw EM
is acquired data. Annotations, predicted labels and extracted surfaces are
derived data with distinct methods. Recipe placements, local lipids and
motions are modeled. Keep the HeLa reference separate from the synthetic
46,XX world. A shared camera and coordinate convention do not imply a shared
specimen. Do not label the current chromatin or membrane mixture as HeLa data.

## Probe A · A real, traversable candidate

[OpenOrganelle](https://openorganelle.janelia.org/) exposes imaging data and
segmentations. The [CellMap storage conventions](https://janelia-cellmap.github.io/cellmap-schemas/cellmap-conventions/s3-overview/)
describe the coexistence of N5 and Zarr. I inventoried both under
[jrc_hela-2](https://open.quiltdata.com/b/janelia-cosem-datasets/tree/jrc_hela-2/).
The two stores have different contents. The Zarr group inspected has EM,
ground-truth crops and masks. The N5 hierarchy also includes broad automated
segmentations such as pm_seg, nucleus_seg, endo_seg, er_seg and mito_seg.
Do not assume that matching names, suffixes, scales or label values imply
identical meaning.

### Verified Zarr v2 sample

The following keys correspond to
[the EM metadata](https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.zarr/recon-1/em/fibsem-uint8/.zattrs)
under jrc_hela-2/jrc_hela-2.zarr/recon-1/. All tuples below use Z,Y,X.

| Array | Shape | Chunk | Spacing in nm | Translation in nm |
| --- | --- | --- | --- | --- |
| em/fibsem-uint8/s0 | 6368 × 1600 × 12000 | 128³ | 5.24, 4, 4 | 0, 0, 0 |
| labels/groundtruth/crop1/{pm,cyto,ecs}/s0 | 200 × 1000 × 1000 | 64³ | 2.62, 2, 2 | 3132.21, 899, 25863 |

The EM array alone would occupy 113.87 GiB uncompressed. Its physical field of
view is not a cell diameter. The finer annotation sampling does not increase
microscope resolution. All four arrays use unsigned bytes, C order, Zstandard
and slash-separated chunk keys. Read each array's metadata independently.
[PM metadata](https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.zarr/recon-1/labels/groundtruth/crop1/pm/.zattrs)
and [PM storage](https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.zarr/recon-1/labels/groundtruth/crop1/pm/s0/.zarray)
give the semantic encoding. Zero means absent, one present and 255 unknown.
Record missing fetches separately. Never interpret a network failure as empty space.

I decoded chunk 1/3/6 for all three masks and the two corresponding EM chunks
4/2/52 and 5/2/52. The masks contain 42,280 membrane, 185,168 cytoplasm and
34,696 extracellular voxels. Each voxel has exactly one label here. All
4,096 columns parallel to Y have one uninterrupted exterior → membrane →
cytoplasm transition. The band spans 12–28 nm along Y with a median of 20 nm.
That measures annotation width in one direction. It cannot set bilayer thickness.

The block spans 128 × 128 × 167.68 nm in X,Y,Z. Its first sample is at
(26631,1283,3299.89) nm in X,Y,Z. For every local ZYX index i in [0,63]³:

    annotation_index = (64,192,384) + i
    world_zyx_nm = translation + spacing * annotation_index
    em_zyx_index = (629.75,320.75,6657.75) + 0.5 * i

Use voxel centers, preserve explicit translations and reorder to XYZ exactly
once. Verify the winding after permutation. The attached diagnostic viewer
uses nearest EM samples and a contrast stretch. It shows all 64 XY cuts.
For the proposed surface, let a be the first membrane index and b the first
cytoplasm index per column. The midpoint in local sample coordinates is
(a + b - 1) / 2. The viewer line uses pixel-edge coordinates (a + b) / 2.
Orient normals toward extracellular space by sampling both sides.
This height field is valid only for columns passing the ordering test. Folds,
holes or multiple crossings require connected surface extraction with side
labels. Preserve unresolved regions instead of inventing a cap.

The block is a validation fixture. Its edges cannot support unrestricted
flight with a 47 nm neighborhood and a 6 nm camera refresh. Fetch neighboring
chunks with a physical halo before exposing a seam. Request enough neighbors
for the surface filter, patch radius, prefetch distance and local curvature.
The full annotation crop itself spans only 524 nm in Z.

### Independent N5 check

I decoded block 6/0/3 at s4 under jrc_hela-2/jrc_hela-2.n5/labels for
pm_seg, nucleus_seg and endo_seg. Read the N5 header before gzip decoding.
For the sampled full 64³ blocks it occupied 16 bytes. Read the per-block
shape rather than hard-coding it. N5 dimensions and keys here use XYZ, while
the nested transform lists ZYX. This level has XYZ spacing (64,64,83.84) nm
and ZYX translation (39.3,30,30) nm.
[Endosome metadata](https://janelia-cosem-datasets.s3.amazonaws.com/jrc_hela-2/jrc_hela-2.n5/labels/endo_seg/s4/attributes.json).

| Sample | Nonzero voxels | Observed values |
| --- | ---: | --- |
| pm_seg | 1,576 | 0 and 2 |
| nucleus_seg | 131,956 | 0 and 1 |
| endo_seg | 2,645 | 184 distinct nonzero uint16 values |

Those 184 values are not a whole-cell count. IDs can cross blocks, edge objects
may be incomplete and coarse scales can lose small features. Measure instances
at a validated fine scale with cross-block ID checks. Use s4 for navigation
and candidate selection only. Confirm registration between stores using
physical landmarks and a mask overlay before combining them.

## Probe B · cellPACK recipes and limits

Inspected [cellPACK documentation](https://mesoscope.github.io/cellpack/),
[the recipe loader](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/cellpack/autopack/loaders/recipe_loader.py)
and [the pinned examples](https://github.com/mesoscope/cellpack/tree/c7297e1298b37a86e50573a1523afb436a9a25bc/examples/recipes/v2).
Use format_version to dispatch. The separate version field can be descriptive.
The audit covered five JSON files. Executing the packing algorithm remains a future validation step.

| File | Format | What the adapter must handle |
| --- | --- | --- |
| spheres_on_a_plane.json | 2.0 | Six object definitions, named composition references and explicit counts |
| endosome.json | 2.1 | Cell and nucleus meshes from a segmented hiPS cell, 176 spherical endosome candidates, seed 742470, nuclear gradient |
| peroxisome.json | 2.1 | Separate cell geometry, 59 spherical candidates |
| er_peroxisome.json | 2.1 | Three mesh compartments and 121 candidates |
| BloodPlasma-no-HIV_fv2.1.json | 2.1 | Eighteen object definitions and priorities. Extracellular example, unsuitable as a cytoplasmic composition |

The [endosome example](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/examples/recipes/v2/endosome.json)
is the best initial grammar fixture. Its region contains a named reference
and an inline object. The membrane OBJ has 17,045 vertices and the nuclear OBJ
9,119. Both were retrieved. The membrane's raw XYZ bounds run from
(39.5,39.5,9.5) to (242.5,227.5,69.5). The recipe box runs approximately
from (-124.39,-178.44,-22.66) to (91.91,180.66,25.64). Applying the OBJ
coordinates unchanged would violate the box. Check centering, original
voxel size, orientation and exporter transforms against the original study.
The referenced grid reports 122,874,798 bytes via HTTP HEAD. It was neither
downloaded nor deserialized. Rebuild distances from trusted geometry offline.

The radius 2.5398607188 has no verified physical conversion for this example.
[Recipe.py](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/cellpack/autopack/Recipe.py)
contains an angstrom convention for molarity. That does not calibrate these
particular OBJ files. Reject physical import until a per-asset unit and
affine are supported. Never convert with an assumed factor of ten or fit
geometry by eye. Use an explicitly synthetic nm fixture for algorithm tests.

The active gradient references the nuclear surface, has no inversion, uses
linear selection and exponential weight with decay_length 0.1.
[Gradient.py](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/cellpack/autopack/Gradient.py)
divides distances by their maximum before evaluating the exponential.
For positive D use w(d) = exp(-(d/D)/0.1), where D is the maximum over the
defined source sampling domain. At d = 0, 0.1D and D the expected weights are
1, 0.367879 and 0.0000454. If all distances are zero use uniform weight.
Compute D once per domain and store it. Per-camera normalization would
change the distribution as the camera flies. The weight curve alone cannot
guarantee the same packing after collision rejection.

Treat the recipe as a distribution hypothesis. Compare it to a uniform
null model on the same geometry with the same exclusion and count. Never
copy the hiPS counts into HeLa, or place 176 endosomes in each streamed tile.

## Proposed engine boundaries

No new runtime service is required. Keep the current camera, pause, controls,
seed and shader pipeline. Serve a versioned local bundle. No external dataset
downloads on the render thread.

| Owner | Responsibility |
| --- | --- |
| Offline data preparation | Fetch allowlisted metadata and intersecting chunks. Pin hashes. Decode, align and validate masks. Build tile manifests, object bounds and conservative coarse occupancy. Python, NumPy and zstandard are preparation tools only. |
| Rust import and validation | Parse molecular structures, transforms, recipe subset and units. Use f64 nm for global transforms. Validate handedness, origin, finite values and every reference. Convert to local f32 after subtracting an origin. |
| Rust world | Own compartment queries, surface frames, site IDs, sample generation, contacts, suspension and deterministic state. Store one template per species. |
| Browser | Fetch local tiles asynchronously with cancellation, report availability and pass buffers into WASM. WebGL2 owns GPU resources. Shaders control appearance. |
| Provenance and UI | Per-object origin, model version, confidence, source links, credit and modifications. Put translated descriptions in locale resources. |

**Minimum records.** A source manifest holds the dataset and revision, content
hash, URL, license, method, axis order, scale, translation, units, encoding,
valid bounds and missing data policy. A tile entry holds its index, physical
bounds, core and halo, error bound, neighbors and byte offset. A population
rule holds a compartment path, species/template key, explicit count or density
with units, surface orientation, distance field and exclusion geometry.
A placement holds a stable identity, transform, source class and state key.
A source segment ID remains separate from any generated instance ID.

**Composition.** Prefer a verified segmented instance when present. Mark its
volume occupied before generating anything else. Keep the generated population
disabled for that class in measured regions unless an explicit completion
experiment has validated the missing fraction. Unknown regions stay unknown.
For comparison, keep reference and generated layers mutually exclusive.
Avoid counting both a membrane label and its containing organelle as separate
volumes. Preserve IDs across tiles and detect touching or ambiguous labels.

**Streaming.** Bake sparse whole-cell placements once for rare structures with
absolute counts. For abundant species, derive a stable integer key from world
seed, dataset revision, compartment, tile or surface chart and candidate index.
Do not hash floating coordinates or the current visible list. Sample halos,
assign a single owner per candidate and resolve boundary conflicts using stable
priorities. If dependencies propagate beyond the halo, bake shared boundary
placements once. Preserve the rest ID if motion crosses a tile. Derive the
prefetch distance from speed times measured load latency plus the visibility
and contact margins. On a cache miss retain a lower-detail density layer and
never expose an uninitialized hole. Keep demand, residency and physical
activation independent. A seed change affects modeled content only.

**Repository integration.**

- Keep the analytic Boundary in src/morphology.rs. Add an explicit second
  surface provider for position, outward normal, tangent frame, signed distance,
  valid range and stable chart coordinates. The first pilot uses one open chart.
  Do not use the spherical latitude grid on a folded surface.
- src/plasma_membrane.rs currently generates rings around a fixed center.
  Separate site generation from the existing lipid template and contact solver.
  Sample anchor density by surface area in nm². Use intrinsic chart adjacency
  for lateral neighbors and a 3D broad phase for closely apposed folds.
  Share the same local frame in leaflet_motion.rs, protein_field.rs, the
  optical anchors and the detailed atoms. Check leaflet orientation after edits.
- In src/cell_world.rs query the same surface for the arrival pose and the
  silhouette. For an open crop use the annotated side and a validity mask,
  never a global inside/outside test. Preserve the analytic visit_surface
  fallback in src/lib.rs. Do not silently attach the crop to the full sphere.
- Reuse the scheduling pattern and eviction tests in src/procedural_grid.rs,
  not its fixed 16 nm cells, four placements per cell or bounded 32-wide ID
  scheme. Follow the resident-key pattern of
  src/chromatin_arm/nuclear_genome/streaming.rs. Keep genome streaming independent.
- In web/world_renderer.js and web/liquid_renderer.js reuse the camera light,
  molecular projection, density and depth passes. Derive shadow and detailed
  positions from the same sites. Do not reuse the nuclear density volume for
  an unrelated EM coordinate frame. Preserve the current 26/32 nm lipid
  detail and shadow limits initially. Test the distant 2,450 nm fluid limit
  independently of the broad membrane silhouette.
- Maintain one camera and physical scale. Expose reference data as a local
  opt-in test fixture with explicit bounds and a camera bookmark. No automatic
  teleport, change of field of view, or camera-dependent species reseeding.

## Delivery order and decision gates

### 0 · Source audit — completed for the sample

Five recipes inspected, two OBJ bounds measured, Zarr and N5 blocks decoded.
The separate offline slice viewer verifies the registration arithmetic and
label order. It cannot establish biological registration accuracy by itself.
The full volumes, original cellPACK grid and cellPACK packing process have
not been run. The simulator assets and runtime are unchanged.

### 1 · First implementation — one real surface with the current bilayer

1. Reproduce the five Zarr chunk hashes below. Fetch one physical halo and
   classify each crossing. Stop surface generation wherever the labels are
   ambiguous. Save local origins and valid bounds.
2. Build a reference height field first. Fit a smooth surface in physical
   coordinates, with a starting displacement budget of one native EM voxel
   along the relevant axis. Keep the unsmoothed reference for comparison.
   Never turn the 20 nm label band into a 20 nm molecular membrane.
3. With seed 17, first place DPPC alone. Compare site density and opposing
   leaflet separation to the existing flat-patch control. Restore the same
   illustrative cholesterol fraction and 1AFO anchors only after that passes.
4. Fly in, across, along and away from the patch. Verify normals, CPK contact
   metrics, matching shadows, pause and deterministic re-entry. Replay with
   seeds 42 and 314159. Record failures rather than deleting difficult sites.

**Gate.** All five hashes, the three mask counts and 4,096 ordered columns
match. The first sample round-trips within 0.001 nm in f64. The fit stays
within its error budget, has no flipped triangles or duplicated owned sites,
and preserves the current molecular dimensions. The same seed, time and
chart reproduce identical IDs after eviction. No mislabeled boundary fill.

### 2 · cellPACK subset in parallel with surface validation

Implement a read-only V2 adapter as an offline Rust tool. Normalize named and
inline entries into a directed graph. Resolve inheritance before validation.
Reject cycles, unknown units, dangling references, unsupported packing modes,
unverified remote meshes and conflicting counts. Return the exact field path.
Start with meshes, single spheres, interiors, exclusion, explicit counts and
one distance-to-surface exponential gradient. Do not silently approximate
fibers, partner constraints, legacy v1 or molarity. Emit an unsupported-feature
report for every example. Never execute serialized external grids.

**Gate.** The original endosome file parses to a requested count of 176 and
seed 742470 but fails the unit/registration check. An independently calibrated
synthetic test fixture passes. Verify the three expected weights above,
count conservation or an explicit shortfall, non-overlap, reproducibility
and identical outcomes under different tile orders. Compare with cellPACK
offline only if a calibrated fixture and matching inputs are available.
Spatial statistics are the objective. Bitwise equality with Python is not.

### 3 · First combined experiment — endosomes around a nucleus

Choose a bounded region with validated nuclear and endosomal labels, a
known cell boundary and enough complete instances. Reject the s4 smoke-test
block as a count reference. If coverage is inadequate, select another ROI
or dataset. Determine counts and radius distributions from fine labels or
declare them synthetic. Hold out contiguous regions or entire cells. Compare
uniform placement against distance-biased placement across at least ten seeds
using the same accessible volume. Report distance-to-nucleus histograms per
available shell volume, nearest-neighbor distances, size quantiles, invalid
overlap volume and count shortfalls. Exclude censored boundary objects from
size metrics. Select the gradient only if held-out distances improve without
worsening occupancy or overlap. Otherwise keep the uniform baseline.

### 4 · Expansion after validation

Add the nuclear envelope and mitochondria as separate measured surfaces.
Distinguish inner and outer membranes only if the labels support both.
Handle ER continuity, branching and contacts before tiling the full cell.
Audit completeness, cell identity and registration before calling any
dataset a whole-cell reconstruction. Keep the 46-chromosome model as an
independent synthetic scenario unless a matched genome is available.

### Performance and rollback

Record a synthetic baseline and a pilot run with identical browser, GPU,
resolution, camera trace, seed and time controls. Use 1600 × 820 and the
user's 2517 × 1237 view. Compare cold and warm runs, grazing and perpendicular
approaches, Shift travel, reversal, pause, cache eviction and return. Report
p50/p95 frame times, WASM processing, bytes fetched, resident CPU/GPU bytes,
cache misses and visible LOD gaps. Initial goals, not measurements, are under
10% p95 regression on the same route, no synchronous network wait in the
frame loop and bounded memory when the remote domain doubles. If missed,
reduce tile payloads or adjust prefetch before reducing molecular fidelity.
Disable the reference provider to restore the original world.

Run cargo fmt --check, cargo clippy --all-targets -- -D warnings, cargo test,
rebuild with build.ps1 and verify the affected routes in Chrome after code
changes. Include cache, identity, transform, seam, motion and render tests.

## Reproducibility and reuse

Research probes used Python 3.12, NumPy 2.5.2 and zstandard 0.26.0 outside
the engine. The diagnostic viewer is standalone HTML with Canvas 2D. No
additional dependencies were installed in the project. The following SHA-256
digests cover the fetched bytes before decompression. Recheck upstream changes
against these digests before replacing fixtures.

| Relative key | SHA-256 |
| --- | --- |
| labels/groundtruth/crop1/pm/s0/1/3/6 | 97129bc559a5184ef6a2b8d8d00da0c714707d847bb305b7334880c392debc11 |
| labels/groundtruth/crop1/cyto/s0/1/3/6 | 314acaa039b073db4137e9912b817de3ff462a13861059a41a1c8dde9336300a |
| labels/groundtruth/crop1/ecs/s0/1/3/6 | 472b60233b421833deebd8750d5448d3a335244189d56a19a994b5ae94c54b11 |
| em/fibsem-uint8/s0/4/2/52 | 973a3f1a7057c02a47700f0b39a9fbf9f5d66689c9843ca10a59a9a9afcae2b3 |
| em/fibsem-uint8/s0/5/2/52 | 2a4396a58a902a528f5847926d53608367ba0d43fb0629ba5500e5c1cf19503f |
| endosome.json at c7297e1298b37a86e50573a1523afb436a9a25bc | cbca537264a273eef8d19a56bae4b76e787409d50fab92e08b225af432e20be4 |

The [AWS COSEM registry](https://registry.opendata.aws/janelia-cosem/) lists
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Attribute Janelia
Research Campus, OpenOrganelle and the dataset, retain the access date,
link the license, identify changes and check item-specific metadata.
The [cellPACK repository license](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/LICENSE)
is MIT. Preserve its notice for covered redistributed software. Verify third-party
data, externally hosted meshes and templates individually before bundling.
No cellPACK mesh or grid is included in this deliverable.

## Further reading

[FIB-SEM atlas](https://www.nature.com/articles/s41586-021-03992-4),
[whole-cell segmentation](https://www.janelia.org/publication/whole-cell-organelle-segmentation-in-volume-electron-microscopy),
[cellPACK methods](https://pmc.ncbi.nlm.nih.gov/articles/PMC4281296/) and
[HMFF membrane modeling](https://www.nature.com/articles/s41592-026-03248-x).
