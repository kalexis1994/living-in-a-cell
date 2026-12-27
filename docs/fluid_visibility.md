# Fluid visibility

The world viewer sets one light range from 45 to 320 nm. The setting controls
illumination and color loss in the fluid. Travel speed, camera projection,
simulation neighborhoods and molecular dimensions stay fixed. Large compartments
still cast diffuse shadows outside the illuminated region.

All materials use the distance functions in web/shaders/fluid.glsl. Unresolved
membranes use mesh-anchored scattering. The optical volume pass accepts one or
four populations per voxel, with a palette, an optical density scale, local
bounds and instance transforms. The renderer integrates premultiplied color and
transmission at one third of the viewport width and height. It reuses the
projection until the view, lens, field, viewport or range changes.

For the pore and chromatin the two coarser cascades average the base occupancy over blocks of two and four
voxels per axis. Each ray interpolates adjacent levels over 36–146 and 146–410
base voxel lengths. Sample spacing follows the interpolated voxel width.
The density fades in over the first part of its range underneath the fading
atomic pass.

For 7R5J the grid covers 168 × 168 × 84 nm. The three voxel widths are about
0.66, 1.31 and 2.63 nm. Density starts at 5 nm, reaches full weight at 10 nm
and overlaps atomic detail through 18 nm. All instances share one rest pose.
For chromatin the local 512 nm cube samples nucleosome centers at 4 nm
resolution. Its diffuse field fades by 208 nm. Coarse fields omit instant
thermal motion. Overlapping fields are composited in center-distance order,
so they only approximate mutual occlusion. The color and extinction curves
are visual choices, without calibration to measured optical properties.

## Bilayer projection

The plasma membrane, both nuclear membranes, the HeLa patch and endosomes
share a periodic 64 × 64 × 8 nm sample generated once from the seed.
The four channels count DPPC heads and glycerol, DPPC tails, cholesterol
and glycophorin A. Each voxel accumulates 29 per atom up to 255. A planar
rest patch uses the same molecular templates and protein exclusion contour
as the near field. Protein sites outside the slab are clipped.

The shader integrates a local tangent slab on the existing mesh. Three
material projections and a small smooth displacement reduce seams and
visible repetition. The 0.5, 1 and 2 nm levels interpolate across 39–129
and 129–280 nm, with additional filtering at grazing angles. The slab fades
in from 13 to 29 nm underneath the moving atoms and local density samples.
The light range controls its distant fade. Large silhouettes remain separate.

The tile approximates composition and packing. Its sites do not identify
individual distant molecules. It omits local contacts, fine thermal motion
and exact bending at pore rims. Surface projections blend behind the pore
and chromatin fields. This ordering can only approximate mutual occlusion.
