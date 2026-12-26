/* @ts-self-types="./living_in_a_cell.d.ts" */

export class ChromatinArm {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ChromatinArmFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_chromatinarm_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    block_size() {
        const ret = wasm.chromatinarm_block_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    count() {
        const ret = wasm.chromatinarm_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Trilinear splats of core centers, 16 nm cells. Only optical density
     * survives at long range. The molecule catalog is never sampled there.
     * @returns {Uint8Array}
     */
    density() {
        const ret = wasm.chromatinarm_density(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * @returns {number}
     */
    density_horizon() {
        const ret = wasm.chromatinarm_density_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} index
     * @returns {string}
     */
    describe(index) {
        let deferred1_0;
        let deferred1_1;
        try {
            const ret = wasm.chromatinarm_describe(this.__wbg_ptr, index);
            deferred1_0 = ret[0];
            deferred1_1 = ret[1];
            return getStringFromWasm0(ret[0], ret[1]);
        } finally {
            wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * @param {Explorer} world
     * @param {boolean} isolated
     * @param {number} aspect
     * @param {boolean} dna_only
     * @returns {Float32Array}
     */
    fiber_density(world, isolated, aspect, dna_only) {
        _assertClass(world, Explorer);
        const ret = wasm.chromatinarm_fiber_density(this.__wbg_ptr, world.__wbg_ptr, isolated, aspect, dna_only);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {boolean} near
     */
    focus(world, near) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_focus(this.__wbg_ptr, world.__wbg_ptr, near);
    }
    /**
     * @returns {number}
     */
    focus_index() {
        const ret = wasm.chromatinarm_focus_index(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    fog_horizon() {
        const ret = wasm.chromatinarm_fog_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {Explorer} world
     * @param {number} offset
     * @param {number} distance
     */
    locate(world, offset, distance) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_locate(this.__wbg_ptr, world.__wbg_ptr, offset, distance);
    }
    /**
     * @param {string} pdb
     */
    constructor(pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.chromatinarm_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        ChromatinArmFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Explorer} world
     * @param {boolean} isolated
     * @param {number} aspect
     * @returns {Float32Array}
     */
    placements(world, isolated, aspect) {
        _assertClass(world, Explorer);
        const ret = wasm.chromatinarm_placements(this.__wbg_ptr, world.__wbg_ptr, isolated, aspect);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    template() {
        const ret = wasm.chromatinarm_template(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
}
if (Symbol.dispose) ChromatinArm.prototype[Symbol.dispose] = ChromatinArm.prototype.free;

export class DnaStructure {
    static __wrap(ptr) {
        const obj = Object.create(DnaStructure.prototype);
        obj.__wbg_ptr = ptr;
        DnaStructureFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        DnaStructureFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_dnastructure_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    active_pairs() {
        const ret = wasm.dnastructure_active_pairs(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} index
     * @returns {string}
     */
    describe(index) {
        let deferred2_0;
        let deferred2_1;
        try {
            const ret = wasm.dnastructure_describe(this.__wbg_ptr, index);
            var ptr1 = ret[0];
            var len1 = ret[1];
            if (ret[3]) {
                ptr1 = 0; len1 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * @returns {DnaStructure}
     */
    static extended() {
        const ret = wasm.dnastructure_extended();
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return DnaStructure.__wrap(ret[0]);
    }
    /**
     * @param {number} index
     * @param {string} scope
     * @returns {Float32Array}
     */
    highlight(index, scope) {
        const ptr0 = passStringToWasm0(scope, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.dnastructure_highlight(this.__wbg_ptr, index, ptr0, len0);
        var v2 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v2;
    }
    /**
     * @param {string} pdb
     * @returns {Float32Array}
     */
    static load_fixture(pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.dnastructure_load_fixture(ptr0, len0);
        if (ret[3]) {
            throw takeFromExternrefTable0(ret[2]);
        }
        var v2 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v2;
    }
    /**
     * @returns {number}
     */
    neighbor_count() {
        const ret = wasm.dnastructure_neighbor_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {Uint32Array}
     */
    neighbor_indices() {
        const ret = wasm.dnastructure_neighbor_indices(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {string} pdb
     */
    constructor(pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.dnastructure_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        DnaStructureFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} index
     * @returns {number}
     */
    pair_number(index) {
        const ret = wasm.dnastructure_pair_number(this.__wbg_ptr, index);
        return ret >>> 0;
    }
    /**
     * @returns {Float32Array}
     */
    segment_bounds() {
        const ret = wasm.dnastructure_segment_bounds(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} index
     * @param {number} selection
     * @param {string} scope
     * @returns {Float32Array}
     */
    segment_data(index, selection, scope) {
        const ptr0 = passStringToWasm0(scope, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.dnastructure_segment_data(this.__wbg_ptr, index, selection, ptr0, len0);
        var v2 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v2;
    }
    /**
     * @returns {Float32Array}
     */
    spheres() {
        const ret = wasm.dnastructure_spheres(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} index
     * @returns {number}
     */
    step_degrees(index) {
        const ret = wasm.dnastructure_step_degrees(this.__wbg_ptr, index);
        return ret;
    }
    /**
     * @returns {boolean}
     */
    suspended() {
        const ret = wasm.dnastructure_suspended(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} seconds
     * @param {number} site
     * @param {boolean} drive
     * @param {Explorer} camera
     * @returns {boolean}
     */
    tick(seconds, site, drive, camera) {
        _assertClass(camera, Explorer);
        const ret = wasm.dnastructure_tick(this.__wbg_ptr, seconds, site, drive, camera.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {Float32Array}
     */
    twist_profile() {
        const ret = wasm.dnastructure_twist_profile(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} index
     * @returns {boolean}
     */
    updated_segment(index) {
        const ret = wasm.dnastructure_updated_segment(this.__wbg_ptr, index);
        return ret !== 0;
    }
}
if (Symbol.dispose) DnaStructure.prototype[Symbol.dispose] = DnaStructure.prototype.free;

export class Explorer {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ExplorerFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_explorer_free(ptr, 0);
    }
    /**
     * @param {number} seconds
     * @returns {Float32Array}
     */
    activity(seconds) {
        const ret = wasm.explorer_activity(this.__wbg_ptr, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} octaves
     */
    adjust_speed(octaves) {
        wasm.explorer_adjust_speed(this.__wbg_ptr, octaves);
    }
    /**
     * @param {number} right
     * @param {number} up
     * @param {number} forward
     * @param {number} seconds
     * @param {boolean} fast
     * @returns {Float32Array}
     */
    advance(right, up, forward, seconds, fast) {
        const ret = wasm.explorer_advance(this.__wbg_ptr, right, up, forward, seconds, fast);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    automatic_speed() {
        wasm.explorer_automatic_speed(this.__wbg_ptr);
    }
    /**
     * @returns {number}
     */
    cell_radius() {
        const ret = wasm.explorer_cell_radius(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {string} name
     */
    destination(name) {
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.explorer_destination(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * @returns {number}
     */
    distance() {
        const ret = wasm.explorer_distance(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {boolean} boost
     * @returns {number}
     */
    effective_speed(boost) {
        const ret = wasm.explorer_effective_speed(this.__wbg_ptr, boost);
        return ret;
    }
    /**
     * @returns {number}
     */
    flight_speed() {
        const ret = wasm.explorer_flight_speed(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} index
     * @param {number} distance
     * @param {boolean} axial
     */
    focus_pair(index, distance, axial) {
        wasm.explorer_focus_pair(this.__wbg_ptr, index, distance, axial);
    }
    /**
     * @param {number} distance
     * @param {boolean} axial
     */
    frame_dna(distance, axial) {
        wasm.explorer_frame_dna(this.__wbg_ptr, distance, axial);
    }
    /**
     * @param {number} seed
     * @param {boolean} nuclear
     * @returns {boolean}
     */
    inside_boundary(seed, nuclear) {
        const ret = wasm.explorer_inside_boundary(this.__wbg_ptr, seed, nuclear);
        return ret !== 0;
    }
    /**
     * @returns {boolean}
     */
    inside_nucleus() {
        const ret = wasm.explorer_inside_nucleus(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} right
     * @param {number} up
     * @param {number} forward
     * @param {number} seconds
     * @param {boolean} boost
     */
    move_camera(right, up, forward, seconds, boost) {
        wasm.explorer_move_camera(this.__wbg_ptr, right, up, forward, seconds, boost);
    }
    constructor() {
        const ret = wasm.explorer_new();
        this.__wbg_ptr = ret;
        ExplorerFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @returns {number}
     */
    nuclear_radius() {
        const ret = wasm.explorer_nuclear_radius(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    nucleus_radius() {
        const ret = wasm.explorer_nucleus_radius(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    ribosome_distance() {
        const ret = wasm.explorer_ribosome_distance(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} right
     * @param {number} down
     */
    rotate(right, down) {
        wasm.explorer_rotate(this.__wbg_ptr, right, down);
    }
    /**
     * @returns {Float32Array}
     */
    scenery() {
        const ret = wasm.explorer_scenery(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {boolean}
     */
    speed_is_manual() {
        const ret = wasm.explorer_speed_is_manual(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} seed
     * @param {boolean} nuclear
     * @returns {Float32Array}
     */
    surface(seed, nuclear) {
        const ret = wasm.explorer_surface(this.__wbg_ptr, seed, nuclear);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seconds
     * @returns {Float32Array}
     */
    translation(seconds) {
        const ret = wasm.explorer_translation(this.__wbg_ptr, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} station
     */
    visit(station) {
        wasm.explorer_visit(this.__wbg_ptr, station);
    }
    /**
     * @param {number} seed
     * @returns {Float32Array}
     */
    world_scenery(seed) {
        const ret = wasm.explorer_world_scenery(this.__wbg_ptr, seed);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    world_view() {
        const ret = wasm.explorer_world_view(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
}
if (Symbol.dispose) Explorer.prototype[Symbol.dispose] = Explorer.prototype.free;

export class NucleotideScene {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        NucleotideSceneFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_nucleotidescene_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    bound() {
        const ret = wasm.nucleotidescene_bound(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} index
     * @returns {number}
     */
    copies(index) {
        const ret = wasm.nucleotidescene_copies(this.__wbg_ptr, index);
        return ret >>> 0;
    }
    /**
     * @param {number} key
     * @returns {string}
     */
    describe(key) {
        let deferred2_0;
        let deferred2_1;
        try {
            const ret = wasm.nucleotidescene_describe(this.__wbg_ptr, key);
            var ptr1 = ret[0];
            var len1 = ret[1];
            if (ret[3]) {
                ptr1 = 0; len1 = 0;
                throw takeFromExternrefTable0(ret[2]);
            }
            deferred2_0 = ptr1;
            deferred2_1 = len1;
            return getStringFromWasm0(ptr1, len1);
        } finally {
            wasm.__wbindgen_free(deferred2_0, deferred2_1, 1);
        }
    }
    /**
     * @returns {number}
     */
    groups() {
        const ret = wasm.nucleotidescene_groups(this.__wbg_ptr);
        return ret >>> 0;
    }
    constructor() {
        const ret = wasm.nucleotidescene_new();
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        NucleotideSceneFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    poses(world) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleotidescene_poses(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    side() {
        const ret = wasm.nucleotidescene_side(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {boolean}
     */
    suspended() {
        const ret = wasm.nucleotidescene_suspended(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} index
     * @returns {Float32Array}
     */
    template(index) {
        const ret = wasm.nucleotidescene_template(this.__wbg_ptr, index);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seconds
     * @param {number} site
     * @param {boolean} drive
     * @param {Explorer} world
     */
    tick(seconds, site, drive, world) {
        _assertClass(world, Explorer);
        wasm.nucleotidescene_tick(this.__wbg_ptr, seconds, site, drive, world.__wbg_ptr);
    }
    /**
     * @param {number} site
     * @returns {number}
     */
    twist(site) {
        const ret = wasm.nucleotidescene_twist(this.__wbg_ptr, site);
        return ret;
    }
}
if (Symbol.dispose) NucleotideScene.prototype[Symbol.dispose] = NucleotideScene.prototype.free;

export class ProceduralGrid {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ProceduralGridFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_proceduralgrid_free(ptr, 0);
    }
    /**
     * @param {Explorer} world
     */
    constrain(world) {
        _assertClass(world, Explorer);
        wasm.proceduralgrid_constrain(this.__wbg_ptr, world.__wbg_ptr);
    }
    /**
     * @returns {number}
     */
    evictions() {
        const ret = wasm.proceduralgrid_evictions(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    fog_horizon() {
        const ret = wasm.proceduralgrid_fog_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    generated() {
        const ret = wasm.proceduralgrid_generated(this.__wbg_ptr);
        return ret >>> 0;
    }
    materialize() {
        wasm.proceduralgrid_materialize(this.__wbg_ptr);
    }
    /**
     * @param {number} side
     * @param {number} seed
     */
    constructor(side, seed) {
        const ret = wasm.proceduralgrid_new(side, seed);
        this.__wbg_ptr = ret;
        ProceduralGridFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     */
    plan(world, aspect, focal) {
        _assertClass(world, Explorer);
        wasm.proceduralgrid_plan(this.__wbg_ptr, world.__wbg_ptr, aspect, focal);
    }
    /**
     * @returns {number}
     */
    potential() {
        const ret = wasm.proceduralgrid_potential(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    region_bytes() {
        const ret = wasm.proceduralgrid_region_bytes(this.__wbg_ptr);
        return ret >>> 0;
    }
    reset() {
        wasm.proceduralgrid_reset(this.__wbg_ptr);
    }
    /**
     * @returns {number}
     */
    resident() {
        const ret = wasm.proceduralgrid_resident(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} progress
     */
    route(world, progress) {
        _assertClass(world, Explorer);
        wasm.proceduralgrid_route(this.__wbg_ptr, world.__wbg_ptr, progress);
    }
    /**
     * Relative center, stable ID, orientation, transition fraction and level.
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     * @param {number} limit
     * @param {boolean} water
     * @param {boolean} isolated
     * @returns {Float32Array}
     */
    select(world, aspect, focal, limit, water, isolated) {
        _assertClass(world, Explorer);
        const ret = wasm.proceduralgrid_select(this.__wbg_ptr, world.__wbg_ptr, aspect, focal, limit, water, isolated);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} pixels
     */
    set_focal_pixels(pixels) {
        wasm.proceduralgrid_set_focal_pixels(this.__wbg_ptr, pixels);
    }
}
if (Symbol.dispose) ProceduralGrid.prototype[Symbol.dispose] = ProceduralGrid.prototype.free;

/**
 * @param {Float32Array} template
 * @returns {Float32Array}
 */
export function detail_catalog(template) {
    const ptr0 = passArrayF32ToWasm0(template, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.detail_catalog(ptr0, len0);
    var v2 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
    return v2;
}

/**
 * @param {Float32Array} atoms
 * @param {number} side
 * @returns {Uint8Array}
 */
export function molecular_field(atoms, side) {
    const ptr0 = passArrayF32ToWasm0(atoms, wasm.__wbindgen_malloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.molecular_field(ptr0, len0, side);
    var v2 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
    wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
    return v2;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg___wbindgen_throw_bb96b2010945f0bc: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbindgen_cast_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
    };
    return {
        __proto__: null,
        "./living_in_a_cell_bg.js": import0,
    };
}

const ChromatinArmFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_chromatinarm_free(ptr, 1));
const DnaStructureFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_dnastructure_free(ptr, 1));
const ExplorerFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_explorer_free(ptr, 1));
const NucleotideSceneFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_nucleotidescene_free(ptr, 1));
const ProceduralGridFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_proceduralgrid_free(ptr, 1));

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint32ArrayMemory0 = null;
function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.byteLength === 0) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function passArrayF32ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 4, 4) >>> 0;
    getFloat32ArrayMemory0().set(arg, ptr / 4);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedFloat32ArrayMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('living_in_a_cell_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
