# Mitochondria and respiratory electron transfer

## Stage 1 — continuous bilayers

Open `#mitochondrion` in the cell viewer. The six presets move the same
flight camera at 9 nm/s. Fly forward from the junction to enter the lumen.
The top label follows the camera compartment. Preset selection records the
last starting point. The camera is a probe and can pass through lipid walls.

All seeded mitochondria have a capsule-shaped outer membrane, 464–556 nm
in diameter, with a 1056 nm cylindrical section and hemispherical ends.
The 20 nm separation is between bilayer midplanes. It leaves roughly 16 nm
of aqueous space for nominal 4 nm bilayers. Each inner surface has 132
tubular invaginations. A rounded junction connects a 40 nm mouth to a
20 nm midplane diameter tube. The straight wall gives way to a rounded
blind end at a seeded depth of 80–137 nm. The matrix surrounds the tubes.
Their lumens communicate with the intermembrane space.

Dimensions are illustrative choices at molecular scale. They are not
measurements of an individual human mitochondrion. For context see
[crista junction tomography](https://pmc.ncbi.nlm.nih.gov/articles/PMC2605638/)
and [whole mitochondrial cryotomography](https://pmc.ncbi.nlm.nih.gov/articles/PMC3161574/).
Morphology and spacing vary across tissues, species and physiological states.
The background lipid model omits branching, lamellar cristae and
cardiolipin enrichment. Stage 2 adds one complex I per organelle. Both leaflets use the engine's DPPC template.
The distant density shader shares the generic membrane texture.

The renderer keeps one nearby surface mesh, released when leaving range.
Cylinder openings and curved rings use the same geometry as local lipid
sampling. Seed, surface row, periodic column and leaflet identify a site.
Explicit lipid mechanics blend out from 13 to 17 nm. The existing 26 nm
atom horizon and fluid visibility still apply. The underlying surface is
continuous, while individual lipids are discrete and sampled approximately
at junctions. Local mechanics do not solve whole-organelle deformation.

## Stage 2 — human respiratory complex I

Open `#complex-i` or use the mitochondrial panel to switch between the
matrix-side overview, the lipid interface and the peripheral arm.
The structural view shows the deposited cofactors. See stage 3 for redox states.

The browser requests [5XTD.cif.gz](https://files.rcsb.org/download/5XTD.cif.gz)
within 160 nm of the anchor, decompresses the file with DecompressionStream
and shares the parsed structure across visits. The bundled gzip SHA-256 is
`a6094fb7cd243712c88b6936facd9e521a8646ee1a15e58d74f23c4dc1becf71`.
The Rust reader supports the archived single-model, single-line atom_site
layout. It imports 65,595 ATOM and 1,194 HETATM sites, including the
deposited lipids. Each site keeps the source serial, label and author
chains, author residue number, component, element and atom name. Iron
uses a 0.194 nm display radius. The protein uses CPK sphere geometry
with carbon tinted by chain, independent of the lipid fusion control.

The rigid pose is an estimate. Subtract (27, 22, 23.9) nm after converting
angstroms to nm. The phosphate positions of PLX, PEE and CDL straddle
the local z origin. The long axis (0.8, 0.6, 0) follows the membrane arm.
It is aligned to the longitudinal tangent at a depth of 48 nm and an
azimuth of 1.14 radians on the central crista. Positive z points into the
matrix, consistent with the [peripheral arm orientation](https://febs.onlinelibrary.wiley.com/doi/10.1002/1873-3468.13995)
of complex I. These parameters and the copy count are illustrative.
The transform preserves distances throughout the molecule.

The same hierarchy as cytosolic collision detection bounds the atom
spheres. A leaflet-specific segment spans −0.1 to 2.7 nm from each
midplane site along its head direction. Surface clearance below 0.48 nm
excludes the DPPC site. Remaining clearance bounds lateral displacement
near the protein. The geometric fit is approximate. The complex is rigid,
the coupling is one-way and the distant membrane texture remains generic.

Run `node tools/check_complex_i.mjs` after rebuilding WebAssembly to check
the actual archive, atom identity, CPU lipid contacts and re-entry. The
test samples a finite set of poses and times. It does not validate every
GPU displacement.

## Structural reference

[Human complex I, PDB 5XTD](https://www.rcsb.org/structure/5XTD) provides
a geometric reference. The inventory below was calculated from
[the deposited mmCIF](https://files.rcsb.org/download/5XTD.cif.gz), model 1.
Group HETATM rows by label_asym_id, keeping author chain and residue number.
Average all deposited Cartesian positions per group without mass weighting,
divide by 10 and round to 0.001 nm. Coordinates are in the original PDB
frame. Display precision does not imply experimental accuracy. Table order
follows file order and does not specify electron transfer.

| Component | Label chain | Author chain / residue | Atoms | Centroid in nm (x, y, z) |
| --- | --- | --- | ---: | --- |
| SF4 | TA | A 501 | 8 | 20.683, 14.759, 35.247 |
| FMN | UA | A 502 | 31 | 20.879, 14.129, 36.411 |
| SF4 | VA | B 301 | 8 | 19.974, 16.300, 31.428 |
| SF4 | WA | B 302 | 8 | 20.718, 16.461, 30.572 |
| SF4 | YA | C 301 | 8 | 21.518, 16.859, 29.530 |
| SF4 | BB | M 801 | 8 | 20.357, 15.977, 33.074 |
| SF4 | CB | M 802 | 8 | 20.072, 16.194, 34.213 |
| FES | DB | M 803 | 4 | 21.329, 15.954, 34.718 |
| FES | EB | O 301 | 4 | 19.643, 13.004, 35.924 |

## Stage 3 — electron transfer

Open `#electrons`. The [main relay](https://pmc.ncbi.nlm.nih.gov/articles/PMC3136790/)
runs from FMN via N3, N1b, N4, N5, N6a, N6b and N2 to Q. Those first
eight sites use 5XTD label chains UA, TA, DB, CB, BB, VA, WA and YA.
N1a (EB) is outside this path. Gold indicates changing redox occupancy.
The crossfade illustrates [tunneling](https://pmc.ncbi.nlm.nih.gov/articles/PMC2984193/).
It does not trace an electron orbit or solve a wavefunction. Each carrier
gets 0.95 display seconds and Q gets two beats. Times refer to progress at full respiratory drive. Two successive transfers
produce a semiquinone intermediate and then QH₂, assuming available
protons. The cycle resets after 19 seconds without modeling Q exchange.

5XTD lacks the reactive Q10. Run `python tools/fit_ubiquinone.py` with
NumPy to regenerate the 63 heavy sites of U10 chain ZA from bovine
[7QSK](https://www.rcsb.org/structure/7QSK). The rigid fit uses nine
shared cofactor centroids and saves 5XTD-frame coordinates in angstroms
for the same import transform. This is an estimated pose without docking
or relaxation.

## Rotary ATP synthesis

Open `#atp-synthase`, `#rotor` or `#atp-release`. The viewer loads bovine
[6ZPO](https://www.rcsb.org/structure/6ZPO) within 130 nm and reuses the
monomer across the cristae. The ring center is approximated by
(27.88, 27.25, 26.93) nm with positive z facing the matrix. The model
omits inhibitor IF1 (K), hydrogen, Mg and water. The swept ring envelope
reserves space among lipids. Static GPU buffers separate L–S and H/I/J
(rotor), E/F/G (catalytic beta subunits) and the remaining scaffold.
The inspector dims the scaffold and overrides depth to reveal the interior.

One 12-second turn represents [eight proton translocations and three ATP](https://pmc.ncbi.nlm.nih.gov/articles/PMC3406826/).
Rotation is counterclockwise viewed from the matrix. Turquoise markers
illustrate two half channels and proton occupancy. Beta hinges move by
up to 0.115 radians in staggered thirds of a turn. ADP from JA/LA/MA
and a phosphate fragment derived from ATP chain DA illustrate binding,
closure, synthesis and release into the matrix. The phosphate uses the
gamma group as a visual proxy. Water chemistry, molecular contacts and
elastic strain during rotation are omitted. Motions are schematic and
may overlap. Only the reference conformation comes from the archive.

## Stage 4 — electrochemical coupling

The cell clock advances every seeded organelle at 120 ticks per simulation
second, including those with no resident structures. Each organelle has a shared gradient. Fluxes and capacity are normalized
per synthase, with a representative respiratory chain per unit. A single activity control scales
all chains. Movement, changes of destination and lazy loading never reset
the gradient. Global pause and hidden tabs suspend the cell clock. A sparse
stationary cloud samples every 96th synthase atom out to 88 nm. Inside 42 nm the
viewer resolves the moving parts using the current phase, even on re-entry.

The reduced model uses the [oxidative phosphorylation stoichiometry](https://pmc.ncbi.nlm.nih.gov/articles/PMC6862501/).
One pair of electrons supports ten pumped proton equivalents across the
aggregate chain. Complexes III and IV are implicit. This total is not the
contribution of complex I alone. Pumping is averaged over the relay cycle.
A continuous reservoir in effective proton equivalents obeys

    dS/dt = 10 * pairs_per_second - motor_flux - 0.007 * S
    Δp = S * 12 mV * (250 nm / organelle_radius)
    pairs_per_second = activity * clamp((205 mV - Δp) / 25 mV, 0, 1) / 19 s
    motor_flux = (8 / 12 s) * clamp((Δp - 148 mV) / 30 mV, 0, 1)

Δp is positive for inward drive. The display uses outer minus matrix
voltage and matrix minus outer pH. We assume 86% electrical contribution
and convert the remaining 14% using 61.54 mV per pH unit at 310 K.
The components are projections of a single buffered state. The 155 mV
initial condition, patch capacitance, stall threshold, load, leak and
slowed rates are illustrative parameters. No independent ion concentrations,
reverse hydrolysis, substrate depletion or ATP export are modeled.

The rotor integrates only the motor flux. Eight returned protons give
one revolution. Three staggered catalytic transitions each release one ATP.
The first 26% of each ring sector is a dwell followed by eased rotation.
A second smooth angular mapping favors three shaft positions per turn,
inspired by [bovine rotary substates](https://elifesciences.org/articles/10180).
The angular lag is kinematic. Neither dwell lengths nor torque were measured.
The 12 s motor clip and 19 s redox clip describe normalized progress.
Reducing respiration allows the motor to drain stored energy until it
stalls. The leak persists below stall and the pump can recharge the reserve.

Run `node tools/check_respiration.mjs` after rebuilding WebAssembly to
verify the relay, cloud, periodic transforms, accounting and re-entry.
Rust tests cover flux balance, stall, recovery, pause and delayed sampling.

## Stage 5 — ATP synthase populations

Open `#atp-rows`. [Mammalian tomography](https://pmc.ncbi.nlm.nih.gov/articles/PMC2323265/)
shows rows of dimers at curved crista ridges. The model approximates a
ridge by a generator of the 10 nm radius tubular wall. It does not
reconstruct a specific mammalian tissue or lamellar morphology. In
[reconstituted rows](https://www.vetmeduni.ac.at/fileadmin/v/biophysik/Blum_2019.pdf)
neighboring dimers can be about 12 nm apart. We use a conservative
14–16 nm axial pitch for these monomer copies. The two axes differ by
roughly 74 degrees with approximately 12 nm between ring centers.
Pairing is geometric, not a resolved dimer interface. Angular jitter,
which side of the tube hosts the row, the 11 nm end clearance and the
110 nm radial cutoff are procedural choices. Atomic clashes remain
possible. The count is a packing estimate, not an experimental abundance.

Each of 132 tubes has one row. A site is defined by organelle seed, tube
row and column, axial slot and side. The same ordering and phases are
recovered whenever a layer is recreated. Each phase is the integrated
shared proton flux plus a fixed seeded offset. Idle motors do not need
individual timers. All sites assume equal mean load. The inspection
counters and cutaway refer to the tour anchor. The population label counts
pairs in the current organelle, independent of culling. Only one complex I
is represented explicitly. Full respiratory complex abundance, individual
binding events, spatial pH differences and metabolite depletion are omitted.

Spatial filtering limits lipid exclusions to nearby sites. The renderer
shares six atomic buffers across motors, refreshes a local sparse cloud
after camera movement and intersects the motor bounds with the view frustum
before submitting atomic geometry.
