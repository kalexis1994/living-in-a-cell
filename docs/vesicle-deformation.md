# Deformable endosomes

Use Grazing view in the [HeLa region](http://localhost:8766/?seed=742470#perinuclear)
or [synthetic control](http://localhost:8766/?seed=742470#endosomes).
Pause freezes all modes. The diameter in the panel is the nominal packing diameter.
The signed radial residual from the deformed midplane determines the lumen label.
Its magnitude is not the shortest Euclidean distance to an arbitrary curved surface.

## Geometry

Rust assigns each instance an azimuth from its persistent seed. In that frame,
let (u,v,w) be a unit radial direction and R the nominal 80 or 100 nm radius.
The static radius is R times 1 + (0.058 + 0.032 w)(u² − v²). A first-order
tangential correction redistributes reference sites by the surface gradients
of the degree-2 and degree-3 terms, divided by 3 and 6 respectively.

Three sinusoidal displacements travel across the closed surface. The phase
is the dot product of a spatial wave vector and the unit direction, plus
a seeded offset minus angular frequency times world simulation seconds.
This avoids a discontinuity across the longitude seam. Wavelengths refer
to the underlying plane wave evaluated on the reference sphere.

| Wavelength in nm | Amplitude in nm | Base angular frequency in rad/s |
|---:|---:|---:|
| 42 | 0.68 | 1.86 |
| 29 | 0.36 | 2.43 |
| 21 | 0.18 | 3.12 |

Frequencies vary by up to 14 percent per seed. The thermal appearance is
phenomenological. Amplitudes and playback speeds are illustrative. There is
no temperature calibration, explicit solvent, pressure solver, fusion,
topology change or feedback from protein forces to the modes.
Area and volume are approximately preserved without hard constraints.
Quadrature over 4096 directions at four times and both radii for seed 742470
gave volume deviations below 0.5 percent and area deviations below 0.9 percent
relative to the reference spheres.

## Local molecular motion

Both leaflets use the same analytic midplane and opposite signs along its normal.
Rigid protein templates use a transported orthonormal basis. The local solver
reprojects moving sites twice and considers converging axes at 1.49 nm from
the midplane when limiting tail motion. Contact checks sample specific sites
and times and do not guarantee collision-free dynamics everywhere.
The cached patch includes 10 nm of displacement allowance. Lipid identity
and the phase at a given time survive cache eviction. The underlying packing
uses reference spheres. The original 100 nm minimum gap between those spheres
leaves room for neighboring surfaces to deform.

Visible vesicles share one indexed WebGL2 sphere grid for the fog projection.
Rust sends seven vec4 attributes per visible instance, including all three wave
vectors and phases. Only the nearest vesicle streams actual molecules.
The shadow mesh samples the analytic shape at finite resolution.

A Chrome smoke test with 90 grazing-view frame intervals, seed 742470, measured
median/p95 callback intervals of 10.6/12.1 ms at 1600 × 820 and 10.5/12.3 ms
at 2517 × 1237 for HeLa. Synthetic control results were 9.9/11.5 ms and
10.2/11.6 ms. Two paused screenshots were identical and resumed frames differed.
