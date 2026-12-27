# Endosome packing experiment

[Deformable endosomes](vesicle-deformation.md) describes the current surface model and timings. The packing and initial measurements below use nominal spheres.

Open [the reference seed](http://localhost:8766/?seed=742470#endosomes).
Use the arrows or [ and ] to move between instances. R returns to the outer face.
Exterior frames the shadow from 280 nm away. Lumen faces the membrane from inside.
Free flight, pause, mouse capture and speed use the world controls.
The distance label measures absolute radial distance to the nearest vesicle midplane.
The histogram counts centers in 1 µm bands measured from the nuclear surface.
Switching distribution repositions the camera at the selected ordinal and preset.
Ordinals belong to their own realization. They do not identify biological matches.

## Provenance and offline validation

The [cellPACK 2.1 example](https://github.com/mesoscope/cellpack/blob/c7297e1298b37a86e50573a1523afb436a9a25bc/examples/recipes/v2/endosome.json)
motivates the count, packing bias and default recipe seed.
See the [registration audit and pinned digest](scientific-data-integration.md).
Run `cargo run --example import_endosomes -- recipes/synthetic_endosomes.json`
to print the normalized Rust constants. Run `cargo test --example import_endosomes`
to verify the checked-in constants and rejection cases. The only new direct
helper is serde_json, a development dependency. No Python packing engine is invoked.

The read-only adapter resolves object inheritance and named or inline composition
nodes for one nested interior with a nuclear exclusion and a single sphere type.
The local fixture adds explicit nm and registered concentric built-in sphere meshes.
Only these analytic shell definitions are supported. There is no arbitrary OBJ
import, remote download, grid deserialization, concentration conversion, partner
model or fiber packing. Object colors and jitter hints do not drive the Rust sampler.
Only the referenced gradient is evaluated. Example probe results at the pinned revision follow.

| Input | Result |
| --- | --- |
| endosome.json | Parsed 176 and 742470. Rejected units and both mesh registrations. External grid ignored. |
| spheres_on_a_plane.json | Rejected format_version 2.0 |
| er_peroxisome.json | Rejected additional interior entries at composition.membrane.regions.interior |
| peroxisome.json | Rejected missing randomness_seed |
| BloodPlasma-no-HIV_fv2.1.json | Rejected missing composition.bounding_area |
| synthetic_endosomes.json | Accepted explicit nm, analytic geometry, inherited sphere and surface gradient |

## Model and limits

The 10,000 nm cell and 3,000 nm nucleus radii, 100 nm vesicle radius and
100 nm minimum surface gap are simulation choices. The gap exceeds two 47 nm
activation radii and permits a single molecular patch even between two vesicles.
The original example's numerical radius has no established conversion here.
This separate experiment supplies only silhouettes for the cell and nuclear
boundaries. It makes no inference about HeLa or the original hiPS specimen.

In Rust the candidate direction is uniform on the sphere and the cubed radius
is uniform over the permitted shell. For distance d from the nucleus,
the acceptance probability is exp(-d / (6800 nm × 0.1)).
The maximum is fixed across the domain. The uniform control accepts every
candidate before identical geometric exclusion. Both consume the same proposal
stream. The world seed overrides the fixture seed. The attempt budget is 1000
times the requested count. The panel displays accepted and requested counts.
The final distribution includes the effects of available volume and exclusion.

The global center list uses f64 nm and is generated once per mode. Each stable
ordinal derives its molecular seed from the world seed. Only a local angular cap
of the nearest sphere generates the [illustrative bilayer](plasma_membrane.md).
DPPC, cholesterol and glycophorin A are shared visual models. Endosomal composition,
cargo, internal vesicles, transport and fusion are outside this experiment.
Sphere shadows hand off to molecular density from 32 to 16 nm. Visibility
never advances the placement generator. The reference cellPACK solver has
not been compared quantitatively on a registered common geometry.

## Checks

Seeds 742470, 17, 42 and 314159 each accepted 176 instances in both modes.
For 742470 mean center distance to the nuclear surface was 1156.75 nm with
the gradient and 4368.00 nm under the uniform control. Tests check the
weight curve, containment and pair separation, histogram totals, reproducibility,
an exhausted budget, reverse-order surface visits and reactivation.
Local contact tests sample the first vesicle around a protein at eight times
for four seeds. They are not a proof of collision freedom across the whole surface.
