/* tslint:disable */
/* eslint-disable */

export class AtpSynthase {
    free(): void;
    [Symbol.dispose](): void;
    density_samples(layer: PlasmaMembrane, world: Explorer): Float32Array;
    motor_state(seconds: number): Float32Array;
    constructor(source: string);
    part(index: number): Float32Array;
    part_view(layer: PlasmaMembrane, world: Explorer, index: number, seconds: number, site_index: number): Float32Array;
    substrates(seconds: number): Float32Array;
    visible_motors(layer: PlasmaMembrane, world: Explorer, aspect: number, focal: number, seconds: number): Float32Array;
}

export class ChromatinArm {
    free(): void;
    [Symbol.dispose](): void;
    active_atoms(): number;
    active_cores(): number;
    active_exits(): Float32Array;
    advance_thermal(world: Explorer, seconds: number, temperature: number): boolean;
    advance_unwrapping(world: Explorer, seconds: number, thermal: boolean): boolean;
    atomic_offsets(): Float32Array;
    block_size(): number;
    breathing_metrics(world: Explorer): Float32Array;
    centromere_index(): number;
    count(): number;
    /**
     * Trilinear splats of core centers, 16 nm cells. Only optical density
     * survives at long range. The molecule catalog is never sampled there.
     */
    density(): Uint8Array;
    density_horizon(): number;
    describe(index: number): string;
    displacement(offset: number): number;
    fiber_density(world: Explorer, isolated: boolean, aspect: number, dna_only: boolean): Float32Array;
    focus(world: Explorer, near: boolean): void;
    focus_index(): number;
    fog_horizon(): number;
    linker_metrics(offset: number): Float32Array;
    locate(world: Explorer, offset: number, distance: number): void;
    locate_breathing(world: Explorer): void;
    locate_linker(world: Explorer, offset: number): void;
    locate_neighbors(world: Explorer): void;
    locate_tail(world: Explorer): void;
    static new(pdb: string): ChromatinArm;
    placements(world: Explorer, isolated: boolean, aspect: number): Float32Array;
    reset_thermal(): void;
    select_exit(index: number): void;
    set_spontaneous(enabled: boolean): void;
    set_unwrapping(pairs: number): void;
    template(): Float32Array;
    constructor(pdb: string, seed: number);
}

export class ComplexI {
    free(): void;
    [Symbol.dispose](): void;
    instances(layer: PlasmaMembrane): Float32Array;
    constructor(source: string);
    redox_sites(layer: PlasmaMembrane, seconds: number): Float32Array;
    redox_state(seconds: number): Uint32Array;
    source_site(serial: number): string | undefined;
}

export class Cytosol {
    free(): void;
    [Symbol.dispose](): void;
    atom_horizon(): number;
    density_horizon(): number;
    density_samples(): Float32Array;
    frames(kind: number): Float32Array;
    constructor(seed: number, ubiquitin: string, calmodulin: string, atp: string, glutathione: string);
    source_ids(kind: number): Int32Array;
    suspend(): void;
    template(kind: number): Float32Array;
    update(scene: WorldScenery, world: Explorer, time: number, aspect: number, focal: number): boolean;
}

export class DnaStructure {
    free(): void;
    [Symbol.dispose](): void;
    active_pairs(): number;
    describe(index: number): string;
    static extended(): DnaStructure;
    highlight(index: number, scope: string): Float32Array;
    static load_fixture(pdb: string): Float32Array;
    neighbor_count(): number;
    neighbor_indices(): Uint32Array;
    constructor(pdb: string);
    pair_number(index: number): number;
    segment_bounds(): Float32Array;
    segment_data(index: number, selection: number, scope: string): Float32Array;
    spheres(): Float32Array;
    step_degrees(index: number): number;
    suspended(): boolean;
    tick(seconds: number, site: number, drive: boolean, camera: Explorer): boolean;
    twist_profile(): Float32Array;
    updated_segment(index: number): boolean;
}

export class EndosomeField {
    free(): void;
    [Symbol.dispose](): void;
    average_distance(): number;
    container_shadows(): Float32Array;
    count(): number;
    diameter(): number;
    distance_bins(): Uint32Array;
    static hela(seed: number, uniform: boolean): EndosomeField;
    localize(world: Explorer, membrane: PlasmaMembrane, time: number): number;
    nearest(world: Explorer): number;
    constructor(seed: number | null | undefined, uniform: boolean);
    outside_region(world: Explorer): boolean;
    reference_bins(): Uint32Array;
    static region_mesh(nucleus: boolean): Int16Array;
    registered(): boolean;
    requested(): number;
    seed(): number;
    vesicle_shadows(world: Explorer, time: number, aspect: number, focal: number): Float32Array;
    visit(world: Explorer, index: number, view: number, time: number): void;
}

export class Explorer {
    free(): void;
    [Symbol.dispose](): void;
    activity(seconds: number): Float32Array;
    adjust_speed(octaves: number): void;
    advance(right: number, up: number, forward: number, seconds: number, fast: boolean): Float32Array;
    automatic_speed(): void;
    cell_radius(): number;
    collective_phase(time: number): Float32Array;
    destination(name: string): void;
    distance(): number;
    effective_speed(boost: boolean): number;
    flight_speed(): number;
    focus_pair(index: number, distance: number, axial: boolean): void;
    frame_dna(distance: number, axial: boolean): void;
    inside_boundary(seed: number, nuclear: boolean): boolean;
    inside_nucleus(): boolean;
    move_camera(right: number, up: number, forward: number, seconds: number, boost: boolean): void;
    constructor();
    nuclear_radius(): number;
    nucleus_radius(): number;
    ribosome_distance(): number;
    rotate(right: number, down: number): void;
    scenery(): Float32Array;
    speed_is_manual(): boolean;
    surface(seed: number, nuclear: boolean): Float32Array;
    thermal_ranges(): Float32Array;
    translation(seconds: number): Float32Array;
    visit(station: number): void;
    visit_bilayer_overview(seed: number): void;
    visit_envelope(seed: number, view: string): void;
    visit_membrane_profile(seed: number): void;
    visit_surface(seed: number, nuclear: boolean): void;
    world_eye(): Float32Array;
    world_view(): Float32Array;
}

export class NuclearGenome {
    free(): void;
    [Symbol.dispose](): void;
    advance_processes(clock: SimulationClock, elapsed: number): boolean;
    advance_tails(world: Explorer, time: number, seconds: number): boolean;
    assembly_status(): Float32Array;
    assembly_time(): number;
    atomic_offsets(): Float32Array;
    block_size(): number;
    bond_instances(): Float32Array;
    cohesin_sites(): Float32Array;
    copy_count(): number;
    copy_seed(copy: number): number;
    density(): Uint8Array;
    density_horizon(): number;
    fiber_density(world: Explorer): Float32Array;
    fog_horizon(): number;
    load_nucleosome(pdb: string): void;
    loop_status(): Float32Array;
    nearby_fold(world: Explorer): number;
    needs_nucleosome(world: Explorer): boolean;
    constructor(seed: number, pdb: string);
    optical_volume(center: Float32Array): Uint8Array;
    static overview(seed: number): NuclearGenome;
    placements(world: Explorer, aspect: number, focal: number): Float32Array;
    reset_assembly(): void;
    resident_count(): number;
    sample_loops(world: Explorer): boolean;
    set_continuous_surface(enabled: boolean): void;
    set_gpu_motion(enabled: boolean): void;
    set_loop_viscosity(value: number): void;
    set_time(time: number): void;
    template(): Float32Array;
    thermal_modes(): Float32Array;
    total_count(): number;
    update_assembly(world: Explorer, seconds: number): boolean;
    visit_assembly(world: Explorer): void;
    visit_copy(world: Explorer, copy: number): void;
    visit_fold(world: Explorer, copy: number, region: number): void;
    visit_loop(world: Explorer, copy: number): void;
    visit_territory(world: Explorer, copy: number): void;
    volume_width(): number;
}

export class NuclearPore {
    free(): void;
    [Symbol.dispose](): void;
    advance(world: Explorer, time: number): Float32Array;
    atom_horizon(): number;
    constructor(seed: number, bytes: Uint8Array);
    /**
     * Instances in back-to-front order for premultiplied optical compositing.
     */
    optical_frames(world: Explorer, aspect: number, focal: number): Float32Array;
    /**
     * Four protein populations per voxel, in the assembly rest frame.
     * The occupancy grid is shared by every visible pore.
     */
    optical_volume(): Uint8Array;
    optical_width(): number;
    particles(world: Explorer, aspect: number, focal: number): Float32Array;
    sight_range(): number;
    site_identity(serial: number): string | undefined;
    voxel_size_nm(): number;
}

export class NucleotideScene {
    free(): void;
    [Symbol.dispose](): void;
    bound(): number;
    copies(index: number): number;
    describe(key: number): string;
    groups(): number;
    constructor();
    poses(world: Explorer): Float32Array;
    side(): number;
    suspended(): boolean;
    template(index: number): Float32Array;
    tick(seconds: number, site: number, drive: boolean, world: Explorer): void;
    twist(site: number): number;
}

export class PlasmaMembrane {
    free(): void;
    [Symbol.dispose](): void;
    atom_horizon(): number;
    attach_complex_i(protein: ComplexI): void;
    attach_scaffold(scaffold: NuclearPore): void;
    attach_synthase(protein: AtpSynthase): void;
    bilayer_density(): Uint8Array;
    bilayer_grid(): Float32Array;
    bond_instances(): Float32Array;
    complex_distance(world: Explorer): number;
    density_horizon(): number;
    density_samples(): Float32Array;
    layer_mesh(): Float32Array;
    lipid_edges(): Float32Array;
    lipid_instances(bonded: boolean): Float32Array;
    lipid_template(): Float32Array;
    load_hela_patch(): Float32Array;
    static mitochondrial_layer(scenery: WorldScenery, index: number): PlasmaMembrane;
    mitochondrial_region(world: Explorer): string | undefined;
    motor_count(): number;
    near_pore_volume(world: Explorer): boolean;
    nearby_pore(world: Explorer): Float32Array;
    constructor(seed: number);
    static nuclear_layer(seed: number, inner: boolean): PlasmaMembrane;
    nuclear_region(world: Explorer): string | undefined;
    particles(world: Explorer, time: number, aspect: number, focal: number): Float32Array;
    patch_elevation(world: Explorer): number | undefined;
    set_continuous_surface(enabled: boolean): void;
    set_gpu_motion(enabled: boolean): void;
    set_lipid_instancing(enabled: boolean): void;
    synthase_distance(world: Explorer): number;
    thermal_modes(): Float32Array;
    visible_openings(world: Explorer): Float32Array;
    within_bilayer_range(world: Explorer, range: number): boolean;
}

export class ProceduralGrid {
    free(): void;
    [Symbol.dispose](): void;
    constrain(world: Explorer): void;
    evictions(): number;
    fog_horizon(): number;
    generated(): number;
    materialize(): void;
    constructor(side: number, seed: number);
    plan(world: Explorer, aspect: number, focal: number): void;
    potential(): number;
    region_bytes(): number;
    reset(): void;
    resident(): number;
    route(world: Explorer, progress: number): void;
    /**
     * Relative center, stable ID, orientation, transition fraction and level.
     */
    select(world: Explorer, aspect: number, focal: number, limit: number, water: boolean, isolated: boolean): Float32Array;
    set_focal_pixels(pixels: number): void;
}

export class SimulationClock {
    free(): void;
    [Symbol.dispose](): void;
    constructor();
    pending_seconds(): number;
    seconds(): number;
    set_paused(paused: boolean): void;
}

export class WorldScenery {
    free(): void;
    [Symbol.dispose](): void;
    advance_respiration(clock: SimulationClock, activity: number): void;
    mitochondrial_mesh(index: number): Float32Array;
    near_cytosol(world: Explorer): boolean;
    nearby_mitochondrion(world: Explorer, reach: number): number;
    constructor(seed: number);
    respiratory_state(index: number): Float64Array;
    surface_visible(world: Explorer, nuclear: boolean): boolean;
    visible_particles(world: Explorer): Float32Array;
    visit_mitochondrion(world: Explorer, station: string): void;
    visit_organelle(world: Explorer, name: string): void;
}

export function detail_catalog(template: Float32Array): Float32Array;

export function molecular_field(atoms: Float32Array, side: number): Uint8Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly complexi_redox_sites: (a: number, b: number, c: number) => [number, number];
    readonly complexi_redox_state: (a: number, b: number) => [number, number];
    readonly __wbg_explorer_free: (a: number, b: number) => void;
    readonly __wbg_plasmamembrane_free: (a: number, b: number) => void;
    readonly explorer_activity: (a: number, b: number) => [number, number];
    readonly explorer_adjust_speed: (a: number, b: number) => void;
    readonly explorer_advance: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly explorer_automatic_speed: (a: number) => void;
    readonly explorer_cell_radius: (a: number) => number;
    readonly explorer_collective_phase: (a: number, b: number) => [number, number];
    readonly explorer_destination: (a: number, b: number, c: number) => void;
    readonly explorer_distance: (a: number) => number;
    readonly explorer_effective_speed: (a: number, b: number) => number;
    readonly explorer_flight_speed: (a: number) => number;
    readonly explorer_focus_pair: (a: number, b: number, c: number, d: number) => void;
    readonly explorer_frame_dna: (a: number, b: number, c: number) => void;
    readonly explorer_inside_boundary: (a: number, b: number, c: number) => number;
    readonly explorer_inside_nucleus: (a: number) => number;
    readonly explorer_move_camera: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly explorer_new: () => number;
    readonly explorer_nuclear_radius: (a: number) => number;
    readonly explorer_nucleus_radius: (a: number) => number;
    readonly explorer_ribosome_distance: (a: number) => number;
    readonly explorer_rotate: (a: number, b: number, c: number) => void;
    readonly explorer_scenery: (a: number) => [number, number];
    readonly explorer_speed_is_manual: (a: number) => number;
    readonly explorer_surface: (a: number, b: number, c: number) => [number, number];
    readonly explorer_thermal_ranges: (a: number) => [number, number];
    readonly explorer_translation: (a: number, b: number) => [number, number];
    readonly explorer_visit: (a: number, b: number) => void;
    readonly explorer_visit_membrane_profile: (a: number, b: number) => void;
    readonly explorer_visit_surface: (a: number, b: number, c: number) => void;
    readonly explorer_world_eye: (a: number) => [number, number];
    readonly explorer_world_view: (a: number) => [number, number];
    readonly plasmamembrane_atom_horizon: (a: number) => number;
    readonly plasmamembrane_attach_complex_i: (a: number, b: number) => void;
    readonly plasmamembrane_attach_scaffold: (a: number, b: number) => void;
    readonly plasmamembrane_attach_synthase: (a: number, b: number) => void;
    readonly plasmamembrane_bond_instances: (a: number) => [number, number];
    readonly plasmamembrane_complex_distance: (a: number, b: number) => number;
    readonly plasmamembrane_density_horizon: (a: number) => number;
    readonly plasmamembrane_density_samples: (a: number) => [number, number];
    readonly plasmamembrane_layer_mesh: (a: number) => [number, number];
    readonly plasmamembrane_load_hela_patch: (a: number) => [number, number];
    readonly plasmamembrane_mitochondrial_layer: (a: number, b: number) => number;
    readonly plasmamembrane_mitochondrial_region: (a: number, b: number) => [number, number];
    readonly plasmamembrane_motor_count: (a: number) => number;
    readonly plasmamembrane_near_pore_volume: (a: number, b: number) => number;
    readonly plasmamembrane_nearby_pore: (a: number, b: number) => [number, number];
    readonly plasmamembrane_new: (a: number) => number;
    readonly plasmamembrane_nuclear_layer: (a: number, b: number) => number;
    readonly plasmamembrane_nuclear_region: (a: number, b: number) => [number, number];
    readonly plasmamembrane_particles: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly plasmamembrane_patch_elevation: (a: number, b: number) => number;
    readonly plasmamembrane_set_continuous_surface: (a: number, b: number) => void;
    readonly plasmamembrane_set_gpu_motion: (a: number, b: number) => void;
    readonly plasmamembrane_synthase_distance: (a: number, b: number) => number;
    readonly plasmamembrane_thermal_modes: (a: number) => [number, number];
    readonly __wbg_cytosol_free: (a: number, b: number) => void;
    readonly cytosol_atom_horizon: (a: number) => number;
    readonly cytosol_density_horizon: (a: number) => number;
    readonly cytosol_density_samples: (a: number) => [number, number];
    readonly cytosol_frames: (a: number, b: number) => [number, number];
    readonly cytosol_new: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number, i: number) => [number, number, number];
    readonly cytosol_source_ids: (a: number, b: number) => [number, number];
    readonly cytosol_suspend: (a: number) => void;
    readonly cytosol_template: (a: number, b: number) => [number, number];
    readonly cytosol_update: (a: number, b: number, c: number, d: number, e: number, f: number) => number;
    readonly __wbg_proceduralgrid_free: (a: number, b: number) => void;
    readonly proceduralgrid_constrain: (a: number, b: number) => void;
    readonly proceduralgrid_evictions: (a: number) => number;
    readonly proceduralgrid_fog_horizon: (a: number) => number;
    readonly proceduralgrid_generated: (a: number) => number;
    readonly proceduralgrid_materialize: (a: number) => void;
    readonly proceduralgrid_new: (a: number, b: number) => number;
    readonly proceduralgrid_plan: (a: number, b: number, c: number, d: number) => void;
    readonly proceduralgrid_potential: (a: number) => number;
    readonly proceduralgrid_region_bytes: (a: number) => number;
    readonly proceduralgrid_reset: (a: number) => void;
    readonly proceduralgrid_resident: (a: number) => number;
    readonly proceduralgrid_route: (a: number, b: number, c: number) => void;
    readonly proceduralgrid_select: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly proceduralgrid_set_focal_pixels: (a: number, b: number) => void;
    readonly __wbg_nuclearpore_free: (a: number, b: number) => void;
    readonly nuclearpore_advance: (a: number, b: number, c: number) => [number, number];
    readonly nuclearpore_atom_horizon: (a: number) => number;
    readonly nuclearpore_new: (a: number, b: number, c: number) => number;
    readonly nuclearpore_optical_frames: (a: number, b: number, c: number, d: number) => [number, number];
    readonly nuclearpore_optical_volume: (a: number) => [number, number];
    readonly nuclearpore_optical_width: (a: number) => number;
    readonly nuclearpore_particles: (a: number, b: number, c: number, d: number) => [number, number];
    readonly nuclearpore_sight_range: (a: number) => number;
    readonly nuclearpore_site_identity: (a: number, b: number) => [number, number];
    readonly nuclearpore_voxel_size_nm: (a: number) => number;
    readonly __wbg_complexi_free: (a: number, b: number) => void;
    readonly __wbg_worldscenery_free: (a: number, b: number) => void;
    readonly complexi_instances: (a: number, b: number) => [number, number];
    readonly complexi_new: (a: number, b: number) => [number, number, number];
    readonly complexi_source_site: (a: number, b: number) => [number, number];
    readonly detail_catalog: (a: number, b: number) => [number, number];
    readonly worldscenery_advance_respiration: (a: number, b: number, c: number) => void;
    readonly worldscenery_mitochondrial_mesh: (a: number, b: number) => [number, number];
    readonly worldscenery_near_cytosol: (a: number, b: number) => number;
    readonly worldscenery_nearby_mitochondrion: (a: number, b: number, c: number) => number;
    readonly worldscenery_new: (a: number) => number;
    readonly worldscenery_respiratory_state: (a: number, b: number) => [number, number];
    readonly worldscenery_surface_visible: (a: number, b: number, c: number) => number;
    readonly worldscenery_visible_particles: (a: number, b: number) => [number, number];
    readonly worldscenery_visit_mitochondrion: (a: number, b: number, c: number, d: number) => void;
    readonly worldscenery_visit_organelle: (a: number, b: number, c: number, d: number) => void;
    readonly __wbg_atpsynthase_free: (a: number, b: number) => void;
    readonly atpsynthase_density_samples: (a: number, b: number, c: number) => [number, number];
    readonly atpsynthase_motor_state: (a: number, b: number) => [number, number];
    readonly atpsynthase_new: (a: number, b: number) => [number, number, number];
    readonly atpsynthase_part: (a: number, b: number) => [number, number];
    readonly atpsynthase_part_view: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly atpsynthase_substrates: (a: number, b: number) => [number, number];
    readonly atpsynthase_visible_motors: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly __wbg_chromatinarm_free: (a: number, b: number) => void;
    readonly __wbg_endosomefield_free: (a: number, b: number) => void;
    readonly chromatinarm_active_atoms: (a: number) => number;
    readonly chromatinarm_active_cores: (a: number) => number;
    readonly chromatinarm_active_exits: (a: number) => [number, number];
    readonly chromatinarm_advance_thermal: (a: number, b: number, c: number, d: number) => number;
    readonly chromatinarm_advance_unwrapping: (a: number, b: number, c: number, d: number) => number;
    readonly chromatinarm_atomic_offsets: (a: number) => [number, number];
    readonly chromatinarm_block_size: (a: number) => number;
    readonly chromatinarm_breathing_metrics: (a: number, b: number) => [number, number];
    readonly chromatinarm_centromere_index: (a: number) => number;
    readonly chromatinarm_count: (a: number) => number;
    readonly chromatinarm_density: (a: number) => [number, number];
    readonly chromatinarm_density_horizon: (a: number) => number;
    readonly chromatinarm_describe: (a: number, b: number) => [number, number];
    readonly chromatinarm_displacement: (a: number, b: number) => number;
    readonly chromatinarm_fiber_density: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly chromatinarm_focus: (a: number, b: number, c: number) => void;
    readonly chromatinarm_focus_index: (a: number) => number;
    readonly chromatinarm_fog_horizon: (a: number) => number;
    readonly chromatinarm_linker_metrics: (a: number, b: number) => [number, number];
    readonly chromatinarm_locate: (a: number, b: number, c: number, d: number) => void;
    readonly chromatinarm_locate_breathing: (a: number, b: number) => void;
    readonly chromatinarm_locate_linker: (a: number, b: number, c: number) => void;
    readonly chromatinarm_locate_neighbors: (a: number, b: number) => void;
    readonly chromatinarm_locate_tail: (a: number, b: number) => void;
    readonly chromatinarm_new: (a: number, b: number) => [number, number, number];
    readonly chromatinarm_placements: (a: number, b: number, c: number, d: number) => [number, number];
    readonly chromatinarm_reset_thermal: (a: number) => void;
    readonly chromatinarm_select_exit: (a: number, b: number) => void;
    readonly chromatinarm_set_spontaneous: (a: number, b: number) => void;
    readonly chromatinarm_set_unwrapping: (a: number, b: number) => void;
    readonly chromatinarm_template: (a: number) => [number, number];
    readonly chromatinarm_with_seed: (a: number, b: number, c: number) => [number, number, number];
    readonly endosomefield_average_distance: (a: number) => number;
    readonly endosomefield_container_shadows: (a: number) => [number, number];
    readonly endosomefield_count: (a: number) => number;
    readonly endosomefield_diameter: (a: number) => number;
    readonly endosomefield_distance_bins: (a: number) => [number, number];
    readonly endosomefield_hela: (a: number, b: number) => number;
    readonly endosomefield_localize: (a: number, b: number, c: number, d: number) => number;
    readonly endosomefield_nearest: (a: number, b: number) => number;
    readonly endosomefield_new: (a: number, b: number) => number;
    readonly endosomefield_outside_region: (a: number, b: number) => number;
    readonly endosomefield_reference_bins: (a: number) => [number, number];
    readonly endosomefield_region_mesh: (a: number) => [number, number];
    readonly endosomefield_registered: (a: number) => number;
    readonly endosomefield_requested: (a: number) => number;
    readonly endosomefield_seed: (a: number) => number;
    readonly endosomefield_vesicle_shadows: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly endosomefield_visit: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly explorer_visit_envelope: (a: number, b: number, c: number, d: number) => void;
    readonly __wbg_dnastructure_free: (a: number, b: number) => void;
    readonly __wbg_nucleotidescene_free: (a: number, b: number) => void;
    readonly dnastructure_active_pairs: (a: number) => number;
    readonly dnastructure_describe: (a: number, b: number) => [number, number, number, number];
    readonly dnastructure_extended: () => [number, number, number];
    readonly dnastructure_highlight: (a: number, b: number, c: number, d: number) => [number, number];
    readonly dnastructure_load_fixture: (a: number, b: number) => [number, number, number, number];
    readonly dnastructure_neighbor_count: (a: number) => number;
    readonly dnastructure_neighbor_indices: (a: number) => [number, number];
    readonly dnastructure_new: (a: number, b: number) => [number, number, number];
    readonly dnastructure_pair_number: (a: number, b: number) => number;
    readonly dnastructure_segment_bounds: (a: number) => [number, number];
    readonly dnastructure_segment_data: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly dnastructure_spheres: (a: number) => [number, number];
    readonly dnastructure_step_degrees: (a: number, b: number) => number;
    readonly dnastructure_suspended: (a: number) => number;
    readonly dnastructure_tick: (a: number, b: number, c: number, d: number, e: number) => number;
    readonly dnastructure_twist_profile: (a: number) => [number, number];
    readonly dnastructure_updated_segment: (a: number, b: number) => number;
    readonly molecular_field: (a: number, b: number, c: number) => [number, number];
    readonly nucleotidescene_bound: (a: number) => number;
    readonly nucleotidescene_copies: (a: number, b: number) => number;
    readonly nucleotidescene_describe: (a: number, b: number) => [number, number, number, number];
    readonly nucleotidescene_groups: (a: number) => number;
    readonly nucleotidescene_new: () => [number, number, number];
    readonly nucleotidescene_poses: (a: number, b: number) => [number, number];
    readonly nucleotidescene_side: (a: number) => number;
    readonly nucleotidescene_template: (a: number, b: number) => [number, number];
    readonly nucleotidescene_tick: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly nucleotidescene_twist: (a: number, b: number) => number;
    readonly nucleotidescene_suspended: (a: number) => number;
    readonly __wbg_nucleargenome_free: (a: number, b: number) => void;
    readonly __wbg_simulationclock_free: (a: number, b: number) => void;
    readonly explorer_visit_bilayer_overview: (a: number, b: number) => void;
    readonly nucleargenome_advance_processes: (a: number, b: number, c: number) => number;
    readonly nucleargenome_advance_tails: (a: number, b: number, c: number, d: number) => number;
    readonly nucleargenome_assembly_status: (a: number) => [number, number];
    readonly nucleargenome_assembly_time: (a: number) => number;
    readonly nucleargenome_atomic_offsets: (a: number) => [number, number];
    readonly nucleargenome_block_size: (a: number) => number;
    readonly nucleargenome_bond_instances: (a: number) => [number, number];
    readonly nucleargenome_cohesin_sites: (a: number) => [number, number];
    readonly nucleargenome_copy_count: (a: number) => number;
    readonly nucleargenome_copy_seed: (a: number, b: number) => number;
    readonly nucleargenome_density: (a: number) => [number, number];
    readonly nucleargenome_density_horizon: (a: number) => number;
    readonly nucleargenome_fiber_density: (a: number, b: number) => [number, number];
    readonly nucleargenome_fog_horizon: (a: number) => number;
    readonly nucleargenome_load_nucleosome: (a: number, b: number, c: number) => [number, number];
    readonly nucleargenome_loop_status: (a: number) => [number, number];
    readonly nucleargenome_nearby_fold: (a: number, b: number) => number;
    readonly nucleargenome_needs_nucleosome: (a: number, b: number) => number;
    readonly nucleargenome_new: (a: number, b: number, c: number) => [number, number, number];
    readonly nucleargenome_optical_volume: (a: number, b: number, c: number) => [number, number];
    readonly nucleargenome_overview: (a: number) => [number, number, number];
    readonly nucleargenome_placements: (a: number, b: number, c: number, d: number) => [number, number];
    readonly nucleargenome_reset_assembly: (a: number) => void;
    readonly nucleargenome_resident_count: (a: number) => number;
    readonly nucleargenome_sample_loops: (a: number, b: number) => number;
    readonly nucleargenome_set_continuous_surface: (a: number, b: number) => void;
    readonly nucleargenome_set_gpu_motion: (a: number, b: number) => void;
    readonly nucleargenome_set_loop_viscosity: (a: number, b: number) => void;
    readonly nucleargenome_set_time: (a: number, b: number) => void;
    readonly nucleargenome_template: (a: number) => [number, number];
    readonly nucleargenome_thermal_modes: (a: number) => [number, number];
    readonly nucleargenome_total_count: (a: number) => number;
    readonly nucleargenome_update_assembly: (a: number, b: number, c: number) => number;
    readonly nucleargenome_visit_assembly: (a: number, b: number) => void;
    readonly nucleargenome_visit_copy: (a: number, b: number, c: number) => void;
    readonly nucleargenome_visit_fold: (a: number, b: number, c: number, d: number) => void;
    readonly nucleargenome_visit_loop: (a: number, b: number, c: number) => void;
    readonly nucleargenome_visit_territory: (a: number, b: number, c: number) => void;
    readonly nucleargenome_volume_width: (a: number) => number;
    readonly plasmamembrane_bilayer_density: (a: number) => [number, number];
    readonly plasmamembrane_bilayer_grid: (a: number) => [number, number];
    readonly plasmamembrane_lipid_edges: (a: number) => [number, number];
    readonly plasmamembrane_lipid_instances: (a: number, b: number) => [number, number];
    readonly plasmamembrane_lipid_template: (a: number) => [number, number];
    readonly plasmamembrane_set_lipid_instancing: (a: number, b: number) => void;
    readonly plasmamembrane_visible_openings: (a: number, b: number) => [number, number];
    readonly plasmamembrane_within_bilayer_range: (a: number, b: number, c: number) => number;
    readonly simulationclock_new: () => number;
    readonly simulationclock_pending_seconds: (a: number) => number;
    readonly simulationclock_seconds: (a: number) => number;
    readonly simulationclock_set_paused: (a: number, b: number) => void;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
