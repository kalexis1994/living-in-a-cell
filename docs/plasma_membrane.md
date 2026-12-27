# Plasma membrane prototype

Choose Cell and Approach membrane. The preset puts the eye 7 nm from the
midplane and sets the speed to 1.5 nm/s. Flight, the wheel and pause continue
to use the world camera and clock. Only the plasma membrane has molecular detail.

## Geometry and identity

The two leaflets contain dipalmitoylphosphatidylcholine (DPPC) and cholesterol.
Each DPPC has 40 carbon, 8 oxygen, 1 nitrogen and 1 phosphorus sites.
Hydrogens are omitted. DPPC positions are synthetic.
The nominal area per lipid is 0.75 × 0.86 square nm before surface deformation.
Phosphorus atoms sit about 2.07 nm from the midplane. The spacing varies with
surface stretch. These are illustrative dimensions, not measurements of a
specific human cell.

The cell seed, latitude row, wrapped column and leaflet identify the lipid.
A segment and a site index identify an atom within it. Rendering uses transient
rows with position, element radius, atomic number, tail flag and species or protein chain.
Carbon colors distinguish the tails from the head region.

## Mixed membrane

The seed assigns cholesterol to 20% of candidate lipid sites in expectation.
This is an illustrative mixture. The 28 heavy atoms come from the RCSB CCD
CLR ideal coordinate columns. A rigid rotation places the hydroxyl oxygen
1.97 nm from the midplane facing the head groups. Both leaflets participate.
Amber marks cholesterol, while teal marks DPPC.

The oriented 1AFO model contains 570 heavy atoms of the glycophorin A
transmembrane dimer. Violet and pink distinguish the two chains. This is
a domain model with fixed protein anchors, without extracellular glycans,
transport or protein dynamics. The OPM frame uses positive Z outward.
The placement stride is 19 rows and columns with an equatorial anchor near
the approach preset. Template files retain ATOM records or heavy-atom CCD
rows. Coordinates are converted from angstroms to nm at import.

For each leaflet, 192 radial samples bound the union of protein atom
spheres expanded by a 0.45 nm lipid margin. A 0.30 nm initial reserve keeps
lipids out of the protein before motion starts. The nearest ring relaxes
inward. Each contact iteration pushes intruding centers along the contour
normal in the tangent plane. The envelope is conservative around cavities.
Only the local protein copy is checked. The contour is shared by all copies.

Only sites near the camera are generated. The 47 nm neighborhood is rebuilt
after 6 nm of travel. Lipid centers within 29 nm can submit atoms whose
surfaces reach the 26 nm detail horizon. Pigment saturation and surface
opacity decay separately with squared optical distance beyond 4 nm.
The final 5 nm taper the remaining contrast to zero. Up to 32 nm, a lower resolution pass projects
DPPC phosphates and carbonyls, sterol C3/C17/C25 and protein alpha carbons into the chromatin
optical thickness buffer. Their signed radii distinguish the head from the
tail anchors. A wider density sample 0.69 nm from the midplane in each
leaflet represents the chain bundle, including the sterol region. This diffuse
core reaches 38 nm using the existing packing margin. The 26 nm atom
horizon stays fixed. Shadows and edge scattering are illustrative.
The plasma envelope adds a distant silhouette between 16 and 34 nm.
The [shared fluid model](fluid_visibility.md) projects a seeded molecular
density tile through the envelope up to the light range. Use #bilayer or
#nuclear-bilayer to start near a grazing angle on the respective surface.
The same triangle strip supplies the distant shape and the local anchor points.
Revisiting a location reconstructs the driving motion from world time and stable IDs.

## Motion and limits

World-space waves and seeded individual oscillations drive bounded lateral
motion and rotation in each leaflet. A local grid finds neighbors within
1.32 nm, including a 6 nm margin around the view. Eight simultaneous correction
passes target 0.83 nm for DPPC and 0.85 nm for pairs containing cholesterol.
Eight more prioritize gaps under 0.735 and 0.765 nm respectively. Four final
passes prioritize all pairs within 0.715 nm. The solver works in the tangent plane of each lipid.

Each DPPC carbonyl drives an independent free-ended ElasticStrand with five
spans of three 0.153 nm bonds each. Tangential travel drives both chains.
Their reaction impulses and moments move the head group before the next
packing pass. Nearby DPPC pairs on the same leaflet exchange equal and
opposite impulses proportional to relative recoil, tapering to zero at
1.05 nm. The two leaflets share surface motion but have separate shear
networks. Cholesterol and proteins constrain packing only.

Parameters use visual time and relative mass units. Chain rigidity is 64,
linear mass density 1 per nm and drag rate 4 per second. Head mass is 4,
with inertia estimated at the root radius. Shear stiffness is 96 mass units
per second squared. Solvent damping and a weak restoring force bound drift.
The local cache follows leaflet, row and column through patch rebuilds.
Missing sites expire after one absent update. Backward time or gaps over
0.5 s reset the response. Integration caps elapsed time at 50 ms and root
speed at 1.5 nm/s to limit kicks on slow frames.

The rendered bend projects each span onto the direction perpendicular to
the root pair in the tangent plane. Each tail stays on its own side of the
pair. The nearest neighbor bounds the transverse excursion, reserving room
for the zigzag and carbon radius. Each bond recovers its axial component
to keep its length at 0.153 nm. The envelope remains a geometric safeguard.

After advancing the attachments, the solver samples the same constrained
carbon coordinates used for drawing, before the fine thermal shader offsets.
For each chain the solver bounds the deviation of each carbon from its
corresponding point on the first-to-last chord. If the minimum separation of
the two chords at equal parameters exceeds the contact radius plus both
deviations and a rounding margin, the pair cannot interact under the existing
equal-index contact rule. All remaining pairs retain the full span tests and
bidirectional reactions. This bound would need revision for contacts between
different carbon indices.
Each pair of neighboring DPPC sites tests all four chain combinations.
Within each three-carbon span, the nearest matching-index pair below
0.42 nm generates a soft repulsive impulse proportional to compression
(stiffness 32 in the same relative units) and elapsed time. The contact
shell starts outside the carbon diameter. Opposite impulses accumulate
before changing any velocities. They act on mobile strand nodes, so
attachment reactions arise during subsequent integration. This approximation
excludes unmatched axial indices, opposite leaflets, and collisions within
one lipid. It does not resolve continuous swept trajectories.

This is a visual approximation with bounded motion, not a calibrated diffusion
or force-field model. Constraints act on lipid centers and tail envelopes.
The contact tests sample carbon positions at discrete times. They do not
guarantee collision-free motion for every atom, seed or frame. The model
omits membrane transport, free diffusion and protein conformational changes.
The composition is deliberately simpler than a human plasma membrane.

## References

- [RCSB 1AFO glycophorin A](https://www.rcsb.org/structure/1AFO) and [OPM oriented coordinates](https://opm-assets.storage.googleapis.com/pdb/1afo.pdb)
- [RCSB cholesterol](https://www.rcsb.org/ligand/CLR) and [CCD atom records](https://files.rcsb.org/ligands/download/CLR.cif)

- [The Lipid Bilayer, Molecular Biology of the Cell](https://www.ncbi.nlm.nih.gov/books/NBK26871/)
- [Phosphatidylcholine bilayer areas and thickness conventions](https://www.mdpi.com/2077-0375/13/4/411)
- [DPPC composition and physical parameters](https://indico.linxs.lu.se/event/223/contributions/1187/attachments/146/282/SwedNESS_HBarriga_Exercise_answers.pdf#page=4)
