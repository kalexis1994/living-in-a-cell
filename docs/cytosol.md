# Soluble molecules in the cytoplasm

The Cytoplasm destination (`#cytoplasm`) enters the same world at a
travel speed of 9 nm/s. Free flight uses the same population. The field
represents a visible subset of the cytosol. Water, ions and most soluble
species remain implicit so the user can see through the fluid.

## Coordinate sources

| Template | Heavy atoms | Source |
| --- | ---: | --- |
| Ubiquitin | 602 | [PDB 1UBQ](https://www.rcsb.org/structure/1UBQ) |
| Calmodulin | 1130 | [PDB 1CLL](https://www.rcsb.org/structure/1CLL) |
| ATP | 31 | [Chemical Component Dictionary ATP](https://www.rcsb.org/ligand/ATP) |
| Glutathione | 20 | [Chemical Component Dictionary GSH](https://www.rcsb.org/ligand/GSH) |

Protein templates use chain A ATOM records with alternate location blank
or A. HETATM records including calcium in 1CLL are omitted. Calmodulin
retains its deposited conformation. Metabolites use ideal SDF conformers
from RCSB with hydrogens omitted. The reader retains PDB serial and residue
numbers or one-based SDF atom indices. Coordinates are converted from
angstroms to nanometers and centered without rescaling.

## Streaming and motion

Near the cell the browser loads the four files once per session. GPU
textures hold static templates. Rust sends rigid transforms for visible
molecules, with an atomic horizon of 26 nm and protein haze to 63 nm.
The outer cell overview does not request these structures.

Each 9 nm cell proposes a seeded protein. A fixed priority and a halo of
neighbors resolve conflicts with a 0.55 nm initial safety margin per
sphere. Eight smaller subcells propose metabolites subject to protein
clearance. Resident molecules carry motion and random stream state across
window changes by exact seeded home coordinates, independent of draw order.

## Local Brownian dynamics

The reusable Rust field advances rigid particles at 60 Hz in simulation
time. Translation uses independent approximately normal increments with
per-axis variance 2 D dt. The illustrative Stokes–Einstein scaling uses
D = 0.65 nm²/s at 1 nm, inversely proportional to radius. Angular diffusion
uses 3 D / (4 r²). Rates are slowed for viewing and are not calibrated to
a particular cytosol. Each translation step is capped at 40% of the radius.

Full mobility extends to 22 nm from the eye. Noise amplitude decreases
linearly to zero at 28 nm, with a passive contact shell beyond it. This
volume includes particles behind the camera. Preloading begins within
500 nm of the cytosol. The resident simulation window only updates within
128 nm. Empty and passive windows skip collision grid construction.

## Contact hierarchy

The bounded grid finds neighboring molecules. Outer spheres reject distant
pairs and still determine initial packing and clearance around organelles.
For solute pairs, overlapping outer bounds alone produce no force. Each
template shares one binary hierarchy built by splitting local coordinates
along the longest axis. Internal spheres enclose groups of atoms. Leaves
use individual heavy atom centers and element radii in nm. Only overlapping
branches are visited, using the same rigid orientations as the renderer.
The visual fusion slider does not change contact geometry.

Each pass resolves the deepest overlapping atom pair along its center line,
sharing displacement according to mobility. Pairs with unchanged poses are
skipped on subsequent passes. Up to five passes run per step. The response
translates rigid bodies without applying torque. Rotation comes from the
Brownian process. Discrete steps can miss fast contacts and residual overlap
can remain in constrained groups. This is geometric exclusion, without
electrostatics, elastic rebounds or an atomistic force field.

To keep the streamed population local, travel is limited to 3 nm from
each site, tapering at the active boundary. Sites near approximate membrane
or organelle bounds retain the smaller initial margin. Eviction discards
motion history. Returning after suspension skips elapsed time and stalls
are capped at four steps per update. This models local agitation only.
There is no long-range transport, explicit solvent, binding or flexible
atom-level contact response. Concentrations and proportions are illustrative.
The isolated endosome and measured membrane scenes omit this field.
