/* tslint:disable */
/* eslint-disable */

export class ChromatinArm {
    free(): void;
    [Symbol.dispose](): void;
    block_size(): number;
    count(): number;
    /**
     * Trilinear splats of core centers, 16 nm cells. Only optical density
     * survives at long range. The molecule catalog is never sampled there.
     */
    density(): Uint8Array;
    density_horizon(): number;
    describe(index: number): string;
    fiber_density(world: Explorer, isolated: boolean, aspect: number, dna_only: boolean): Float32Array;
    focus(world: Explorer, near: boolean): void;
    focus_index(): number;
    fog_horizon(): number;
    locate(world: Explorer, offset: number, distance: number): void;
    constructor(pdb: string);
    placements(world: Explorer, isolated: boolean, aspect: number): Float32Array;
    template(): Float32Array;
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

export class Explorer {
    free(): void;
    [Symbol.dispose](): void;
    activity(seconds: number): Float32Array;
    adjust_speed(octaves: number): void;
    advance(right: number, up: number, forward: number, seconds: number, fast: boolean): Float32Array;
    automatic_speed(): void;
    cell_radius(): number;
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
    translation(seconds: number): Float32Array;
    visit(station: number): void;
    world_scenery(seed: number): Float32Array;
    world_view(): Float32Array;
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

export function detail_catalog(template: Float32Array): Float32Array;

export function molecular_field(atoms: Float32Array, side: number): Uint8Array;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_chromatinarm_free: (a: number, b: number) => void;
    readonly chromatinarm_block_size: (a: number) => number;
    readonly chromatinarm_count: (a: number) => number;
    readonly chromatinarm_density: (a: number) => [number, number];
    readonly chromatinarm_density_horizon: (a: number) => number;
    readonly chromatinarm_describe: (a: number, b: number) => [number, number];
    readonly chromatinarm_fiber_density: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly chromatinarm_focus: (a: number, b: number, c: number) => void;
    readonly chromatinarm_focus_index: (a: number) => number;
    readonly chromatinarm_fog_horizon: (a: number) => number;
    readonly chromatinarm_locate: (a: number, b: number, c: number, d: number) => void;
    readonly chromatinarm_new: (a: number, b: number) => [number, number, number];
    readonly chromatinarm_placements: (a: number, b: number, c: number, d: number) => [number, number];
    readonly chromatinarm_template: (a: number) => [number, number];
    readonly __wbg_dnastructure_free: (a: number, b: number) => void;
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
    readonly __wbg_nucleotidescene_free: (a: number, b: number) => void;
    readonly nucleotidescene_bound: (a: number) => number;
    readonly nucleotidescene_copies: (a: number, b: number) => number;
    readonly nucleotidescene_describe: (a: number, b: number) => [number, number, number, number];
    readonly nucleotidescene_groups: (a: number) => number;
    readonly nucleotidescene_new: () => [number, number, number];
    readonly nucleotidescene_poses: (a: number, b: number) => [number, number];
    readonly nucleotidescene_side: (a: number) => number;
    readonly nucleotidescene_suspended: (a: number) => number;
    readonly nucleotidescene_template: (a: number, b: number) => [number, number];
    readonly nucleotidescene_tick: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly nucleotidescene_twist: (a: number, b: number) => number;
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
    readonly molecular_field: (a: number, b: number, c: number) => [number, number];
    readonly __wbg_explorer_free: (a: number, b: number) => void;
    readonly detail_catalog: (a: number, b: number) => [number, number];
    readonly explorer_activity: (a: number, b: number) => [number, number];
    readonly explorer_adjust_speed: (a: number, b: number) => void;
    readonly explorer_advance: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly explorer_automatic_speed: (a: number) => void;
    readonly explorer_cell_radius: (a: number) => number;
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
    readonly explorer_translation: (a: number, b: number) => [number, number];
    readonly explorer_visit: (a: number, b: number) => void;
    readonly explorer_world_scenery: (a: number, b: number) => [number, number];
    readonly explorer_world_view: (a: number) => [number, number];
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
