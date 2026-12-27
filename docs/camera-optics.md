# Camera optics and participating media

## Controls and scope

The camera applies one full-resolution lens pass after scene composition.
The URL parameter `lens` controls intensity from 0 to 2, default 1.
Zero bypasses the pass and its framebuffer. The main viewer, chromosome
lab, synthetic workload, nucleotide lab and legacy cell viewer share the
same lens. An embedded DNA inspector uses the world pass only. The DOM,
picking coordinates and raw diagnostic renders are independent of the lens.

The radial red and blue offsets simulate [lateral chromatic aberration](https://www.microscopyu.com/glossary/lateral-chromatic-aberration).
A narrow image core and four wider peripheral samples approximate the
defocused contribution from [spherical aberration](https://www.microscopyu.com/glossary/spherical-aberration).
These are image-space approximations. They do not trace a measured lens,
resolve axial focal planes or change physical sizes. The image costs
four bytes per pixel in RGBA8, plus depth storage for direct geometry
renderers. The liquid compositor has already resolved depth.

## Light in the fluid

Viscosity controls mechanical damping. Optical depth instead depends on
absorption and scattering, as described by [PBRT](https://www.pbr-book.org/4ed/Volume_Scattering/Volume_Scattering_Processes).
The depiction is illustrative, with no measured cytoplasmic coefficients.
The lamp and eye share a ray in the volume pass. For an interval with
entrance transmission A and exit transmission B, the camera weight is A−B.
Multiplying by (A+B)/2 estimates the colocated light's return contribution
(A²−B²)/2. The shader uses an artistic gain and a small diffuse fill.
This replaces a second density lookup per occupied interval. The background
continues to be occluded even when the illumination is weak.

## Lamp range and color

The shared fluid shader evaluates geometric intensity as
`1 / (1 + (distanceNm / 15)^2)`. This gives 50% at 15 nm, 20% at 30 nm
and 10% at 45 nm before absorption. The lamp offset affects surface
normals and shadows while range uses camera distance for continuity with
volumes. The visibility control defaults to 320 nm and changes medium
transmission independently of this curve. Incident light travels through
the medium once. Volume coverage or detail transmission handles the return
path. Unresolved scatter without coverage includes both paths explicitly.

Material color approaches equal-channel luminance with a 45 nm half
saturation distance. A weak cool diffuse fill rises between 12 and 48 nm
on unresolved volumes, inside the beam and subject to return attenuation.
The background approximates local haze at a representative 15 nm path.
These are rendering choices for navigation. They do not set simulation
radii, change material identity or represent measured optical properties.

## Screen-space light transport

The cell and chromosome viewers use the shared liquid compositor. With
the lamp active, four inverse-depth samples toward the camera light estimate
occlusion at the receiving surface and along the intervening fluid column.
Only the nearest depth-writing surfaces can cast these projected shadows.
Off-screen and hidden geometry is unavailable. Coarse density volumes retain
their own ray attenuation and contribute to the indirect light field.

The full-resolution compositor estimates contact shadows separately at
three offsets toward the lamp. Hardware percentage-closer filtering uses
four neighboring depth comparisons per lookup. Subtracting two filtered
coverages excludes blockers beyond a depth gap of 1.25 nm. Only the
premultiplied surface color receives contact shadows. Column occlusion attenuates the diffuse source
by at most 35%. It never darkens the background directly. This avoids a
displaced copy of foreground geometry on the fluid.

Two successive four-tap diffusion passes approximate higher scattering
orders with color-dependent attenuation. Two RGBA8 targets run at one sixth of the
width and height or smaller, capped at 384 pixels on the long side. This
is a visual approximation with possible light leakage at depth boundaries.
Use `?transport=off` to bypass all three passes independently of the lens.

For a rotation regression check, pause at `?seed=17&fold=open#genome`,
hold time fixed and rotate one degree per frame through 360 degrees and
back. Reject density kernels beyond the frustum planes before dividing by
depth. Otherwise an off-screen site crossing the camera plane can cover the
image. At 384 × 216 the largest step in frame-average green fell from
1.91 to 0.38 on a 0–255 scale. Repeat with `fold=compact` and check that
the same angles give consistent results on the return sweep.

## Project references

- [VolumetricLighting](https://github.com/Unity-Technologies/VolumetricLighting/blob/master/Assets/VolumetricFog/Shaders/Scatter.compute) demonstrates integration of layer transmittance and in-scattered light. Our WebGL2 pass integrates along the view ray.
- [Spectral Sea](https://github.com/yuhanliu-tech/spectral-sea) demonstrates spectral filtering and an approximation to multiple scattering underwater. Ocean coefficients and surface assumptions do not transfer directly to the nucleus.
- [Vol-E](https://github.com/allen-cell-animated/vole-app) is a browser volume viewer useful for comparing the appearance of multichannel microscopy volumes. The engine continues to use its own renderer.

## Smoke benchmark

In Chrome on an RTX 3080, a seed 17 flight from the first territory edge
moved 0.65 nm laterally per frame with 1.5 units of yaw input. The test
discarded 21 warm-up frames and measured 120 requestAnimationFrame intervals.
At 960 × 540, the old build, revised folding and final camera ran at about
162, 163 and 163 FPS respectively. At 1920 × 1080 the revised build ran at
about 163 FPS with the lens disabled and enabled. The p95 interval was
6.2 ms. This measures a short display-paced flight, not isolated GPU time
or mobile performance. It does not establish zero GPU overhead.

Before softening shadows, a separate 1920 × 1080 comparison used 180 frame intervals per flight.
At the territory edge, open chromatin, nuclear pore and plasma membrane,
respectively, the transport bypass measured 161.3, 164.8, 164.8 and 162.1 FPS.
With transport enabled the same flights measured 162.1, 164.8, 164.8 and
162.1 FPS. Both runs had 6.1 ms median intervals.

The earlier low-resolution contact variant reduced the nominal 1080p transport buffer from
480 × 270 to 320 × 180. In Chrome with seed 17 and open chromatin, GPU
timer queries around the fluid finish pass (including the lens) gave
median times of 0.171 ms originally, 0.151 ms with soft shadows and
0.140 ms with transport disabled. Each series used 45 samples interleaved
with full draws after warm-up. These timings exclude simulation and
geometry submission. Full draw times varied too much to infer a speedup.

The full-resolution filtered contact variant measured 0.183 ms for the
fluid finish pass under the same conditions. Mobile GPU cost was not measured.
