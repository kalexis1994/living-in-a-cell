# Nuclear envelope

The main world streams two instances of the [bilayer model](plasma_membrane.md)
around the seeded nuclear boundary. The existing surface is the outer midplane.
The inner midplane has a radial inset of 35 nm. This approximates the 30–50 nm
separation reported by [Mechanics of nuclear membranes](https://pmc.ncbi.nlm.nih.gov/articles/PMC6679580/).
The distance is radial, so the local normal gap varies with surface slope.
With the lipid head groups on each side the free space is roughly 30 nm.

Each instance owns its own seed, leaflet IDs, patch cache, contact solver
and attachment state. The camera, simulation time, fog, depth target and
molecular materials are shared. Both layers can be resident in the same frame.
The plasma DPPC and cholesterol templates are illustrative. Glycophorin A
is excluded. The simulation omits the nuclear lamina, unrelated membrane proteins,
ribosomes attached to the outer layer and continuity with the endoplasmic
reticulum.

## Pore geometry

A seeded subset of the previous landmark directions defines pore centers.
A minimum separation avoids intersecting rims. The default approach near
positive Z is kept clear of openings. Neither pore density nor layout is
measured. Each layer wraps a strip of lipids through a quarter turn of
radius 17.5 nm starting 66 nm from the pore axis. This leaves a nominal
48.5 nm midplane radius at the throat. This is an illustrative membrane
opening, not the transport channel diameter. The two patches approach the
same rim, with independent packing and no cross-layer contacts or lipid
exchange at the seam. Local spacing can vary there. The distant silhouette
and molecular density soften around up to 32 nearby pores. Within 96 nm of each pore, the envelope
gradually aligns with the scaffold tangent plane. The pore centers are at
least 164 nm apart.

## Human scaffold

[7R5J](https://www.rcsb.org/structure/7R5J) by Mosalaganti et al. is an
integrative model of the dilated human NPC scaffold. Experimental constraints
and predicted structures contribute to the deposit. These are not individually
resolved experimental atom positions. The scaffold omits unresolved
disordered regions and cargo transport. No selective permeability is simulated.

Download [the deposited mmCIF](https://files.rcsb.org/download/7R5J.cif.gz),
decompress to `target/7R5J.cif`, then run `cargo run --release --example import_nuclear_pore`.
The uncompressed source SHA-256 is
`8CEA68C3EF7318EDA27138BE9F62277DC76B61EBC7F867E7BA770F0449CDD388`.
The importer is specific to this file layout. It checks contiguous serials,
chain count, element symbols and alternate locations. Source serial is the
one-based record number before spatial indexing. The 16-byte records store
three float32 coordinates and packed chain, author residue number, atom name
and residue name codes. Dictionaries retain label and author chain IDs and
entity numbers. Combine the pore center, operator number and serial to
identify an instanced site.

The assembly operators rotate around the z axis through x=y=993.6 Å.
Subtract 993.6 Å on all axes and divide by ten to obtain nanometers. The z
origin is a registration choice. Positive z faces the cytoplasm (RanBP2).
Place the center halfway between the two membrane midplanes. The eight
rotations are multiples of 45 degrees, preserving distances and handedness.
101 chains and 617,133 sites per sector give 808 chains and 4,937,064 heavy
atoms in assembly 1. All pores share the same sector and orientation convention.

The browser loads one local sector on demand. Rust partitions it into 2 nm
blocks. The camera receives visible spheres out to 18 nm. The
[shared fluid model](fluid_visibility.md) renders the scaffold density beyond
atomic detail and caches the projection while the view remains fixed.
The scaffold uses CPK radii with entity pigments fading to element colors
nearby. Bond blending applies to lipids. Atomic vibrations within the
protein chains are unresolved.

A shared 0.5 nm occupancy grid samples scaffold atoms outside a 40 nm
cylinder and within 26 nm of the equatorial plane. Lipids probe this grid
along their axes before placement and during packing. Excursions into the
mask are clipped toward a safe rest point. This is a steric approximation.
The grid follows local scaffold displacement. Fine atom overlaps remain possible.

## Reciprocal mechanics

The reduced network has eight spokes with three nodes each at the inner
face, waist and outer face. Ring springs join adjacent spokes with periodic
closure. Axial springs couple both faces through the waist. The two faces
sample the existing leaflet flow field at 60 nm radius, including outside
the detailed lipid patch. These boundary conditions represent unresolved
membrane stress. They supply external momentum.

Moving phospholipids within the 43–63 nm attachment belt pull on the
interpolated scaffold in the membrane tangent plane. The lipid receives
the opposite impulse through its head recoil and neighbor shear. Both
layers accumulate before the next integration step. The steric projection
is separate from this elastic exchange. Cholesterol participates in packing
only. No atom-by-atom binding or transport is implied.

The illustrative constants use relative mass units and visual seconds.
Node mass is 48, drag rate 5 per second, ring and axial stiffness 680 and
1100, boundary stiffness 900 and contact stiffness 18. Integrate at most
50 ms per update in substeps up to 1/120 s. Limit travel to 0.26 nm.
Paused updates do not apply impulses. Reset after a gap over 0.5 s or
a backward clock jump. Each seeded pore owns its state independently of
draw order. WebGL interpolates the 24 world offsets by azimuth and height
using the same weights as the Rust contact solver. The diffuse shadow uses
the rest pose. The model describes collective motion rather than individual
protein conformational changes.

## Streaming

Cache runs of 16 columns per row and reuse the overlapping runs as the
camera travels. The nuclear boundary bakes vertex positions and finite
difference normals once. Sites interpolate these frames on the original
mesh triangles. Detailed packing and elastic chains are local to 24 nm.
More distant lipids retain reference poses for the fading atom and density
passes. This approximation can change subtle motion near the cutoff.

## Navigation

Open #envelope or choose Nucleus and a membrane viewpoint. Outer and inner
presets face each bilayer from the cytoplasm and nucleoplasm respectively.
The gap preset looks obliquely at the inner membrane from the perinuclear
space. The pore preset faces the protein–lipid interface from the perinuclear
side. Open #pore for an overview, enter the central channel or visit the
cytoplasmic and nucleoplasmic faces.
The controls move the same flight camera used throughout the world.
