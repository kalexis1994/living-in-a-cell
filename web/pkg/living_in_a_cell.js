/* @ts-self-types="./living_in_a_cell.d.ts" */

export class AtpSynthase {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        AtpSynthaseFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_atpsynthase_free(ptr, 0);
    }
    /**
     * @param {PlasmaMembrane} layer
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    density_samples(layer, world) {
        _assertClass(layer, PlasmaMembrane);
        _assertClass(world, Explorer);
        const ret = wasm.atpsynthase_density_samples(this.__wbg_ptr, layer.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seconds
     * @returns {Float32Array}
     */
    motor_state(seconds) {
        const ret = wasm.atpsynthase_motor_state(this.__wbg_ptr, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {string} source
     */
    constructor(source) {
        const ptr0 = passStringToWasm0(source, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.atpsynthase_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        AtpSynthaseFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} index
     * @returns {Float32Array}
     */
    part(index) {
        const ret = wasm.atpsynthase_part(this.__wbg_ptr, index);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {PlasmaMembrane} layer
     * @param {Explorer} world
     * @param {number} index
     * @param {number} seconds
     * @param {number} site_index
     * @returns {Float32Array}
     */
    part_view(layer, world, index, seconds, site_index) {
        _assertClass(layer, PlasmaMembrane);
        _assertClass(world, Explorer);
        const ret = wasm.atpsynthase_part_view(this.__wbg_ptr, layer.__wbg_ptr, world.__wbg_ptr, index, seconds, site_index);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seconds
     * @returns {Float32Array}
     */
    substrates(seconds) {
        const ret = wasm.atpsynthase_substrates(this.__wbg_ptr, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {PlasmaMembrane} layer
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     * @param {number} seconds
     * @returns {Float32Array}
     */
    visible_motors(layer, world, aspect, focal, seconds) {
        _assertClass(layer, PlasmaMembrane);
        _assertClass(world, Explorer);
        const ret = wasm.atpsynthase_visible_motors(this.__wbg_ptr, layer.__wbg_ptr, world.__wbg_ptr, aspect, focal, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
}
if (Symbol.dispose) AtpSynthase.prototype[Symbol.dispose] = AtpSynthase.prototype.free;

export class ChromatinArm {
    static __wrap(ptr) {
        const obj = Object.create(ChromatinArm.prototype);
        obj.__wbg_ptr = ptr;
        ChromatinArmFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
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
    active_atoms() {
        const ret = wasm.chromatinarm_active_atoms(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    active_cores() {
        const ret = wasm.chromatinarm_active_cores(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {Float32Array}
     */
    active_exits() {
        const ret = wasm.chromatinarm_active_exits(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {number} seconds
     * @param {number} temperature
     * @returns {boolean}
     */
    advance_thermal(world, seconds, temperature) {
        _assertClass(world, Explorer);
        const ret = wasm.chromatinarm_advance_thermal(this.__wbg_ptr, world.__wbg_ptr, seconds, temperature);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} seconds
     * @param {boolean} thermal
     * @returns {boolean}
     */
    advance_unwrapping(world, seconds, thermal) {
        _assertClass(world, Explorer);
        const ret = wasm.chromatinarm_advance_unwrapping(this.__wbg_ptr, world.__wbg_ptr, seconds, thermal);
        return ret !== 0;
    }
    /**
     * @returns {Float32Array}
     */
    atomic_offsets() {
        const ret = wasm.chromatinarm_atomic_offsets(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    block_size() {
        const ret = wasm.chromatinarm_block_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    breathing_metrics(world) {
        _assertClass(world, Explorer);
        const ret = wasm.chromatinarm_breathing_metrics(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    centromere_index() {
        const ret = wasm.chromatinarm_centromere_index(this.__wbg_ptr);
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
     * @param {number} offset
     * @returns {number}
     */
    displacement(offset) {
        const ret = wasm.chromatinarm_displacement(this.__wbg_ptr, offset);
        return ret;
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
     * @param {number} offset
     * @returns {Float32Array}
     */
    linker_metrics(offset) {
        const ret = wasm.chromatinarm_linker_metrics(this.__wbg_ptr, offset);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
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
     * @param {Explorer} world
     */
    locate_breathing(world) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_locate_breathing(this.__wbg_ptr, world.__wbg_ptr);
    }
    /**
     * @param {Explorer} world
     * @param {number} offset
     */
    locate_linker(world, offset) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_locate_linker(this.__wbg_ptr, world.__wbg_ptr, offset);
    }
    /**
     * @param {Explorer} world
     */
    locate_neighbors(world) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_locate_neighbors(this.__wbg_ptr, world.__wbg_ptr);
    }
    /**
     * @param {Explorer} world
     */
    locate_tail(world) {
        _assertClass(world, Explorer);
        wasm.chromatinarm_locate_tail(this.__wbg_ptr, world.__wbg_ptr);
    }
    /**
     * @param {string} pdb
     * @returns {ChromatinArm}
     */
    static new(pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.chromatinarm_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return ChromatinArm.__wrap(ret[0]);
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
    reset_thermal() {
        wasm.chromatinarm_reset_thermal(this.__wbg_ptr);
    }
    /**
     * @param {number} index
     */
    select_exit(index) {
        wasm.chromatinarm_select_exit(this.__wbg_ptr, index);
    }
    /**
     * @param {boolean} enabled
     */
    set_spontaneous(enabled) {
        wasm.chromatinarm_set_spontaneous(this.__wbg_ptr, enabled);
    }
    /**
     * @param {number} pairs
     */
    set_unwrapping(pairs) {
        wasm.chromatinarm_set_unwrapping(this.__wbg_ptr, pairs);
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
    /**
     * @param {string} pdb
     * @param {number} seed
     */
    constructor(pdb, seed) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.chromatinarm_with_seed(ptr0, len0, seed);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        ChromatinArmFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
}
if (Symbol.dispose) ChromatinArm.prototype[Symbol.dispose] = ChromatinArm.prototype.free;

export class ComplexI {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ComplexIFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_complexi_free(ptr, 0);
    }
    /**
     * @param {PlasmaMembrane} layer
     * @returns {Float32Array}
     */
    instances(layer) {
        _assertClass(layer, PlasmaMembrane);
        const ret = wasm.complexi_instances(this.__wbg_ptr, layer.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {string} source
     */
    constructor(source) {
        const ptr0 = passStringToWasm0(source, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.complexi_new(ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        ComplexIFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {PlasmaMembrane} layer
     * @param {number} seconds
     * @returns {Float32Array}
     */
    redox_sites(layer, seconds) {
        _assertClass(layer, PlasmaMembrane);
        const ret = wasm.complexi_redox_sites(this.__wbg_ptr, layer.__wbg_ptr, seconds);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seconds
     * @returns {Uint32Array}
     */
    redox_state(seconds) {
        const ret = wasm.complexi_redox_state(this.__wbg_ptr, seconds);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} serial
     * @returns {string | undefined}
     */
    source_site(serial) {
        const ret = wasm.complexi_source_site(this.__wbg_ptr, serial);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
}
if (Symbol.dispose) ComplexI.prototype[Symbol.dispose] = ComplexI.prototype.free;

export class Cytosol {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        CytosolFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_cytosol_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    atom_horizon() {
        const ret = wasm.cytosol_atom_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    density_horizon() {
        const ret = wasm.cytosol_density_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    density_samples() {
        const ret = wasm.cytosol_density_samples(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} kind
     * @returns {Float32Array}
     */
    frames(kind) {
        const ret = wasm.cytosol_frames(this.__wbg_ptr, kind);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seed
     * @param {string} ubiquitin
     * @param {string} calmodulin
     * @param {string} atp
     * @param {string} glutathione
     */
    constructor(seed, ubiquitin, calmodulin, atp, glutathione) {
        const ptr0 = passStringToWasm0(ubiquitin, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ptr1 = passStringToWasm0(calmodulin, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len1 = WASM_VECTOR_LEN;
        const ptr2 = passStringToWasm0(atp, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len2 = WASM_VECTOR_LEN;
        const ptr3 = passStringToWasm0(glutathione, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len3 = WASM_VECTOR_LEN;
        const ret = wasm.cytosol_new(seed, ptr0, len0, ptr1, len1, ptr2, len2, ptr3, len3);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        CytosolFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} kind
     * @returns {Int32Array}
     */
    source_ids(kind) {
        const ret = wasm.cytosol_source_ids(this.__wbg_ptr, kind);
        var v1 = getArrayI32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    suspend() {
        wasm.cytosol_suspend(this.__wbg_ptr);
    }
    /**
     * @param {number} kind
     * @returns {Float32Array}
     */
    template(kind) {
        const ret = wasm.cytosol_template(this.__wbg_ptr, kind);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {WorldScenery} scene
     * @param {Explorer} world
     * @param {number} time
     * @param {number} aspect
     * @param {number} focal
     * @returns {boolean}
     */
    update(scene, world, time, aspect, focal) {
        _assertClass(scene, WorldScenery);
        _assertClass(world, Explorer);
        const ret = wasm.cytosol_update(this.__wbg_ptr, scene.__wbg_ptr, world.__wbg_ptr, time, aspect, focal);
        return ret !== 0;
    }
}
if (Symbol.dispose) Cytosol.prototype[Symbol.dispose] = Cytosol.prototype.free;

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

export class EndosomeField {
    static __wrap(ptr) {
        const obj = Object.create(EndosomeField.prototype);
        obj.__wbg_ptr = ptr;
        EndosomeFieldFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        EndosomeFieldFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_endosomefield_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    average_distance() {
        const ret = wasm.endosomefield_average_distance(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    container_shadows() {
        const ret = wasm.endosomefield_container_shadows(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    count() {
        const ret = wasm.endosomefield_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    diameter() {
        const ret = wasm.endosomefield_diameter(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Uint32Array}
     */
    distance_bins() {
        const ret = wasm.endosomefield_distance_bins(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seed
     * @param {boolean} uniform
     * @returns {EndosomeField}
     */
    static hela(seed, uniform) {
        const ret = wasm.endosomefield_hela(seed, uniform);
        return EndosomeField.__wrap(ret);
    }
    /**
     * @param {Explorer} world
     * @param {PlasmaMembrane} membrane
     * @param {number} time
     * @returns {number}
     */
    localize(world, membrane, time) {
        _assertClass(world, Explorer);
        _assertClass(membrane, PlasmaMembrane);
        const ret = wasm.endosomefield_localize(this.__wbg_ptr, world.__wbg_ptr, membrane.__wbg_ptr, time);
        return ret;
    }
    /**
     * @param {Explorer} world
     * @returns {number}
     */
    nearest(world) {
        _assertClass(world, Explorer);
        const ret = wasm.endosomefield_nearest(this.__wbg_ptr, world.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number | null | undefined} seed
     * @param {boolean} uniform
     */
    constructor(seed, uniform) {
        const ret = wasm.endosomefield_new(isLikeNone(seed) ? Number.MAX_SAFE_INTEGER : (seed) >>> 0, uniform);
        this.__wbg_ptr = ret;
        EndosomeFieldFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Explorer} world
     * @returns {boolean}
     */
    outside_region(world) {
        _assertClass(world, Explorer);
        const ret = wasm.endosomefield_outside_region(this.__wbg_ptr, world.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {Uint32Array}
     */
    reference_bins() {
        const ret = wasm.endosomefield_reference_bins(this.__wbg_ptr);
        var v1 = getArrayU32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {boolean} nucleus
     * @returns {Int16Array}
     */
    static region_mesh(nucleus) {
        const ret = wasm.endosomefield_region_mesh(nucleus);
        var v1 = getArrayI16FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 2, 2);
        return v1;
    }
    /**
     * @returns {boolean}
     */
    registered() {
        const ret = wasm.endosomefield_registered(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @returns {number}
     */
    requested() {
        const ret = wasm.endosomefield_requested(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {number}
     */
    seed() {
        const ret = wasm.endosomefield_seed(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} time
     * @param {number} aspect
     * @param {number} focal
     * @returns {Float32Array}
     */
    vesicle_shadows(world, time, aspect, focal) {
        _assertClass(world, Explorer);
        const ret = wasm.endosomefield_vesicle_shadows(this.__wbg_ptr, world.__wbg_ptr, time, aspect, focal);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {number} index
     * @param {number} view
     * @param {number} time
     */
    visit(world, index, view, time) {
        _assertClass(world, Explorer);
        wasm.endosomefield_visit(this.__wbg_ptr, world.__wbg_ptr, index, view, time);
    }
}
if (Symbol.dispose) EndosomeField.prototype[Symbol.dispose] = EndosomeField.prototype.free;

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
     * @param {number} time
     * @returns {Float32Array}
     */
    collective_phase(time) {
        const ret = wasm.explorer_collective_phase(this.__wbg_ptr, time);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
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
     * @returns {Float32Array}
     */
    thermal_ranges() {
        const ret = wasm.explorer_thermal_ranges(this.__wbg_ptr);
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
     */
    visit_bilayer_overview(seed) {
        wasm.explorer_visit_bilayer_overview(this.__wbg_ptr, seed);
    }
    /**
     * @param {number} seed
     * @param {string} view
     */
    visit_envelope(seed, view) {
        const ptr0 = passStringToWasm0(view, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.explorer_visit_envelope(this.__wbg_ptr, seed, ptr0, len0);
    }
    /**
     * @param {number} seed
     */
    visit_membrane_profile(seed) {
        wasm.explorer_visit_membrane_profile(this.__wbg_ptr, seed);
    }
    /**
     * @param {number} seed
     * @param {boolean} nuclear
     */
    visit_surface(seed, nuclear) {
        wasm.explorer_visit_surface(this.__wbg_ptr, seed, nuclear);
    }
    /**
     * @returns {Float32Array}
     */
    world_eye() {
        const ret = wasm.explorer_world_eye(this.__wbg_ptr);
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

export class NuclearGenome {
    static __wrap(ptr) {
        const obj = Object.create(NuclearGenome.prototype);
        obj.__wbg_ptr = ptr;
        NuclearGenomeFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        NuclearGenomeFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_nucleargenome_free(ptr, 0);
    }
    /**
     * @param {SimulationClock} clock
     * @param {number} elapsed
     * @returns {boolean}
     */
    advance_processes(clock, elapsed) {
        _assertClass(clock, SimulationClock);
        const ret = wasm.nucleargenome_advance_processes(this.__wbg_ptr, clock.__wbg_ptr, elapsed);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} time
     * @param {number} seconds
     * @returns {boolean}
     */
    advance_tails(world, time, seconds) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_advance_tails(this.__wbg_ptr, world.__wbg_ptr, time, seconds);
        return ret !== 0;
    }
    /**
     * @returns {Float32Array}
     */
    assembly_status() {
        const ret = wasm.nucleargenome_assembly_status(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    assembly_time() {
        const ret = wasm.nucleargenome_assembly_time(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    atomic_offsets() {
        const ret = wasm.nucleargenome_atomic_offsets(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    block_size() {
        const ret = wasm.nucleargenome_block_size(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @returns {Float32Array}
     */
    bond_instances() {
        const ret = wasm.nucleargenome_bond_instances(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    cohesin_sites() {
        const ret = wasm.nucleargenome_cohesin_sites(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    copy_count() {
        const ret = wasm.nucleargenome_copy_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {number} copy
     * @returns {number}
     */
    copy_seed(copy) {
        const ret = wasm.nucleargenome_copy_seed(this.__wbg_ptr, copy);
        return ret >>> 0;
    }
    /**
     * @returns {Uint8Array}
     */
    density() {
        const ret = wasm.nucleargenome_density(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * @returns {number}
     */
    density_horizon() {
        const ret = wasm.nucleargenome_density_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    fiber_density(world) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_fiber_density(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    fog_horizon() {
        const ret = wasm.nucleargenome_fog_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {string} pdb
     */
    load_nucleosome(pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.nucleargenome_load_nucleosome(this.__wbg_ptr, ptr0, len0);
        if (ret[1]) {
            throw takeFromExternrefTable0(ret[0]);
        }
    }
    /**
     * @returns {Float32Array}
     */
    loop_status() {
        const ret = wasm.nucleargenome_loop_status(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @returns {number}
     */
    nearby_fold(world) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_nearby_fold(this.__wbg_ptr, world.__wbg_ptr);
        return ret;
    }
    /**
     * @param {Explorer} world
     * @returns {boolean}
     */
    needs_nucleosome(world) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_needs_nucleosome(this.__wbg_ptr, world.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {number} seed
     * @param {string} pdb
     */
    constructor(seed, pdb) {
        const ptr0 = passStringToWasm0(pdb, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.nucleargenome_new(seed, ptr0, len0);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        this.__wbg_ptr = ret[0];
        NuclearGenomeFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Float32Array} center
     * @returns {Uint8Array}
     */
    optical_volume(center) {
        const ptr0 = passArrayF32ToWasm0(center, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.nucleargenome_optical_volume(this.__wbg_ptr, ptr0, len0);
        var v2 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v2;
    }
    /**
     * @param {number} seed
     * @returns {NuclearGenome}
     */
    static overview(seed) {
        const ret = wasm.nucleargenome_overview(seed);
        if (ret[2]) {
            throw takeFromExternrefTable0(ret[1]);
        }
        return NuclearGenome.__wrap(ret[0]);
    }
    /**
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     * @returns {Float32Array}
     */
    placements(world, aspect, focal) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_placements(this.__wbg_ptr, world.__wbg_ptr, aspect, focal);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    reset_assembly() {
        wasm.nucleargenome_reset_assembly(this.__wbg_ptr);
    }
    /**
     * @returns {number}
     */
    resident_count() {
        const ret = wasm.nucleargenome_resident_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @returns {boolean}
     */
    sample_loops(world) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_sample_loops(this.__wbg_ptr, world.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {boolean} enabled
     */
    set_continuous_surface(enabled) {
        wasm.nucleargenome_set_continuous_surface(this.__wbg_ptr, enabled);
    }
    /**
     * @param {boolean} enabled
     */
    set_gpu_motion(enabled) {
        wasm.nucleargenome_set_gpu_motion(this.__wbg_ptr, enabled);
    }
    /**
     * @param {number} value
     */
    set_loop_viscosity(value) {
        wasm.nucleargenome_set_loop_viscosity(this.__wbg_ptr, value);
    }
    /**
     * @param {number} time
     */
    set_time(time) {
        wasm.nucleargenome_set_time(this.__wbg_ptr, time);
    }
    /**
     * @returns {Float32Array}
     */
    template() {
        const ret = wasm.nucleargenome_template(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    thermal_modes() {
        const ret = wasm.nucleargenome_thermal_modes(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    total_count() {
        const ret = wasm.nucleargenome_total_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} seconds
     * @returns {boolean}
     */
    update_assembly(world, seconds) {
        _assertClass(world, Explorer);
        const ret = wasm.nucleargenome_update_assembly(this.__wbg_ptr, world.__wbg_ptr, seconds);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     */
    visit_assembly(world) {
        _assertClass(world, Explorer);
        wasm.nucleargenome_visit_assembly(this.__wbg_ptr, world.__wbg_ptr);
    }
    /**
     * @param {Explorer} world
     * @param {number} copy
     */
    visit_copy(world, copy) {
        _assertClass(world, Explorer);
        wasm.nucleargenome_visit_copy(this.__wbg_ptr, world.__wbg_ptr, copy);
    }
    /**
     * @param {Explorer} world
     * @param {number} copy
     * @param {number} region
     */
    visit_fold(world, copy, region) {
        _assertClass(world, Explorer);
        wasm.nucleargenome_visit_fold(this.__wbg_ptr, world.__wbg_ptr, copy, region);
    }
    /**
     * @param {Explorer} world
     * @param {number} copy
     */
    visit_loop(world, copy) {
        _assertClass(world, Explorer);
        wasm.nucleargenome_visit_loop(this.__wbg_ptr, world.__wbg_ptr, copy);
    }
    /**
     * @param {Explorer} world
     * @param {number} copy
     */
    visit_territory(world, copy) {
        _assertClass(world, Explorer);
        wasm.nucleargenome_visit_territory(this.__wbg_ptr, world.__wbg_ptr, copy);
    }
    /**
     * @returns {number}
     */
    volume_width() {
        const ret = wasm.nucleargenome_volume_width(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) NuclearGenome.prototype[Symbol.dispose] = NuclearGenome.prototype.free;

export class NuclearPore {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        NuclearPoreFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_nuclearpore_free(ptr, 0);
    }
    /**
     * @param {Explorer} world
     * @param {number} time
     * @returns {Float32Array}
     */
    advance(world, time) {
        _assertClass(world, Explorer);
        const ret = wasm.nuclearpore_advance(this.__wbg_ptr, world.__wbg_ptr, time);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    atom_horizon() {
        const ret = wasm.nuclearpore_atom_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} seed
     * @param {Uint8Array} bytes
     */
    constructor(seed, bytes) {
        const ptr0 = passArray8ToWasm0(bytes, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.nuclearpore_new(seed, ptr0, len0);
        this.__wbg_ptr = ret;
        NuclearPoreFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * Instances in back-to-front order for premultiplied optical compositing.
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     * @returns {Float32Array}
     */
    optical_frames(world, aspect, focal) {
        _assertClass(world, Explorer);
        const ret = wasm.nuclearpore_optical_frames(this.__wbg_ptr, world.__wbg_ptr, aspect, focal);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * Four protein populations per voxel, in the assembly rest frame.
     * The occupancy grid is shared by every visible pore.
     * @returns {Uint8Array}
     */
    optical_volume() {
        const ret = wasm.nuclearpore_optical_volume(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * @returns {number}
     */
    optical_width() {
        const ret = wasm.nuclearpore_optical_width(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} aspect
     * @param {number} focal
     * @returns {Float32Array}
     */
    particles(world, aspect, focal) {
        _assertClass(world, Explorer);
        const ret = wasm.nuclearpore_particles(this.__wbg_ptr, world.__wbg_ptr, aspect, focal);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {number}
     */
    sight_range() {
        const ret = wasm.nuclearpore_sight_range(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {number} serial
     * @returns {string | undefined}
     */
    site_identity(serial) {
        const ret = wasm.nuclearpore_site_identity(this.__wbg_ptr, serial);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * @returns {number}
     */
    voxel_size_nm() {
        const ret = wasm.nuclearpore_voxel_size_nm(this.__wbg_ptr);
        return ret;
    }
}
if (Symbol.dispose) NuclearPore.prototype[Symbol.dispose] = NuclearPore.prototype.free;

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

export class PlasmaMembrane {
    static __wrap(ptr) {
        const obj = Object.create(PlasmaMembrane.prototype);
        obj.__wbg_ptr = ptr;
        PlasmaMembraneFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        PlasmaMembraneFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_plasmamembrane_free(ptr, 0);
    }
    /**
     * @returns {number}
     */
    atom_horizon() {
        const ret = wasm.plasmamembrane_atom_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {ComplexI} protein
     */
    attach_complex_i(protein) {
        _assertClass(protein, ComplexI);
        wasm.plasmamembrane_attach_complex_i(this.__wbg_ptr, protein.__wbg_ptr);
    }
    /**
     * @param {NuclearPore} scaffold
     */
    attach_scaffold(scaffold) {
        _assertClass(scaffold, NuclearPore);
        wasm.plasmamembrane_attach_scaffold(this.__wbg_ptr, scaffold.__wbg_ptr);
    }
    /**
     * @param {AtpSynthase} protein
     */
    attach_synthase(protein) {
        _assertClass(protein, AtpSynthase);
        wasm.plasmamembrane_attach_synthase(this.__wbg_ptr, protein.__wbg_ptr);
    }
    /**
     * @returns {Uint8Array}
     */
    bilayer_density() {
        const ret = wasm.plasmamembrane_bilayer_density(this.__wbg_ptr);
        var v1 = getArrayU8FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    bilayer_grid() {
        const ret = wasm.plasmamembrane_bilayer_grid(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    bond_instances() {
        const ret = wasm.plasmamembrane_bond_instances(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @returns {number}
     */
    complex_distance(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_complex_distance(this.__wbg_ptr, world.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    density_horizon() {
        const ret = wasm.plasmamembrane_density_horizon(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    density_samples() {
        const ret = wasm.plasmamembrane_density_samples(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    layer_mesh() {
        const ret = wasm.plasmamembrane_layer_mesh(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    lipid_edges() {
        const ret = wasm.plasmamembrane_lipid_edges(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {boolean} bonded
     * @returns {Float32Array}
     */
    lipid_instances(bonded) {
        const ret = wasm.plasmamembrane_lipid_instances(this.__wbg_ptr, bonded);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    lipid_template() {
        const ret = wasm.plasmamembrane_lipid_template(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @returns {Float32Array}
     */
    load_hela_patch() {
        const ret = wasm.plasmamembrane_load_hela_patch(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {WorldScenery} scenery
     * @param {number} index
     * @returns {PlasmaMembrane}
     */
    static mitochondrial_layer(scenery, index) {
        _assertClass(scenery, WorldScenery);
        const ret = wasm.plasmamembrane_mitochondrial_layer(scenery.__wbg_ptr, index);
        return PlasmaMembrane.__wrap(ret);
    }
    /**
     * @param {Explorer} world
     * @returns {string | undefined}
     */
    mitochondrial_region(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_mitochondrial_region(this.__wbg_ptr, world.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * @returns {number}
     */
    motor_count() {
        const ret = wasm.plasmamembrane_motor_count(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * @param {Explorer} world
     * @returns {boolean}
     */
    near_pore_volume(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_near_pore_volume(this.__wbg_ptr, world.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    nearby_pore(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_nearby_pore(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {number} seed
     */
    constructor(seed) {
        const ret = wasm.plasmamembrane_new(seed);
        this.__wbg_ptr = ret;
        PlasmaMembraneFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} seed
     * @param {boolean} inner
     * @returns {PlasmaMembrane}
     */
    static nuclear_layer(seed, inner) {
        const ret = wasm.plasmamembrane_nuclear_layer(seed, inner);
        return PlasmaMembrane.__wrap(ret);
    }
    /**
     * @param {Explorer} world
     * @returns {string | undefined}
     */
    nuclear_region(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_nuclear_region(this.__wbg_ptr, world.__wbg_ptr);
        let v1;
        if (ret[0] !== 0) {
            v1 = getStringFromWasm0(ret[0], ret[1]);
            wasm.__wbindgen_free(ret[0], ret[1] * 1, 1);
        }
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {number} time
     * @param {number} aspect
     * @param {number} focal
     * @returns {Float32Array}
     */
    particles(world, time, aspect, focal) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_particles(this.__wbg_ptr, world.__wbg_ptr, time, aspect, focal);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @returns {number | undefined}
     */
    patch_elevation(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_patch_elevation(this.__wbg_ptr, world.__wbg_ptr);
        return ret === Number.MAX_SAFE_INTEGER ? undefined : ret;
    }
    /**
     * @param {boolean} enabled
     */
    set_continuous_surface(enabled) {
        wasm.plasmamembrane_set_continuous_surface(this.__wbg_ptr, enabled);
    }
    /**
     * @param {boolean} enabled
     */
    set_gpu_motion(enabled) {
        wasm.plasmamembrane_set_gpu_motion(this.__wbg_ptr, enabled);
    }
    /**
     * @param {boolean} enabled
     */
    set_lipid_instancing(enabled) {
        wasm.plasmamembrane_set_lipid_instancing(this.__wbg_ptr, enabled);
    }
    /**
     * @param {Explorer} world
     * @returns {number}
     */
    synthase_distance(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_synthase_distance(this.__wbg_ptr, world.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {Float32Array}
     */
    thermal_modes() {
        const ret = wasm.plasmamembrane_thermal_modes(this.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    visible_openings(world) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_visible_openings(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {number} range
     * @returns {boolean}
     */
    within_bilayer_range(world, range) {
        _assertClass(world, Explorer);
        const ret = wasm.plasmamembrane_within_bilayer_range(this.__wbg_ptr, world.__wbg_ptr, range);
        return ret !== 0;
    }
}
if (Symbol.dispose) PlasmaMembrane.prototype[Symbol.dispose] = PlasmaMembrane.prototype.free;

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

export class SimulationClock {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SimulationClockFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_simulationclock_free(ptr, 0);
    }
    constructor() {
        const ret = wasm.simulationclock_new();
        this.__wbg_ptr = ret;
        SimulationClockFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @returns {number}
     */
    pending_seconds() {
        const ret = wasm.simulationclock_pending_seconds(this.__wbg_ptr);
        return ret;
    }
    /**
     * @returns {number}
     */
    seconds() {
        const ret = wasm.simulationclock_seconds(this.__wbg_ptr);
        return ret;
    }
    /**
     * @param {boolean} paused
     */
    set_paused(paused) {
        wasm.simulationclock_set_paused(this.__wbg_ptr, paused);
    }
}
if (Symbol.dispose) SimulationClock.prototype[Symbol.dispose] = SimulationClock.prototype.free;

export class WorldScenery {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        WorldSceneryFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_worldscenery_free(ptr, 0);
    }
    /**
     * @param {SimulationClock} clock
     * @param {number} activity
     */
    advance_respiration(clock, activity) {
        _assertClass(clock, SimulationClock);
        wasm.worldscenery_advance_respiration(this.__wbg_ptr, clock.__wbg_ptr, activity);
    }
    /**
     * @param {number} index
     * @returns {Float32Array}
     */
    mitochondrial_mesh(index) {
        const ret = wasm.worldscenery_mitochondrial_mesh(this.__wbg_ptr, index);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @returns {boolean}
     */
    near_cytosol(world) {
        _assertClass(world, Explorer);
        const ret = wasm.worldscenery_near_cytosol(this.__wbg_ptr, world.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     * @param {number} reach
     * @returns {number}
     */
    nearby_mitochondrion(world, reach) {
        _assertClass(world, Explorer);
        const ret = wasm.worldscenery_nearby_mitochondrion(this.__wbg_ptr, world.__wbg_ptr, reach);
        return ret;
    }
    /**
     * @param {number} seed
     */
    constructor(seed) {
        const ret = wasm.worldscenery_new(seed);
        this.__wbg_ptr = ret;
        WorldSceneryFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {number} index
     * @returns {Float64Array}
     */
    respiratory_state(index) {
        const ret = wasm.worldscenery_respiratory_state(this.__wbg_ptr, index);
        var v1 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {boolean} nuclear
     * @returns {boolean}
     */
    surface_visible(world, nuclear) {
        _assertClass(world, Explorer);
        const ret = wasm.worldscenery_surface_visible(this.__wbg_ptr, world.__wbg_ptr, nuclear);
        return ret !== 0;
    }
    /**
     * @param {Explorer} world
     * @returns {Float32Array}
     */
    visible_particles(world) {
        _assertClass(world, Explorer);
        const ret = wasm.worldscenery_visible_particles(this.__wbg_ptr, world.__wbg_ptr);
        var v1 = getArrayF32FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 4, 4);
        return v1;
    }
    /**
     * @param {Explorer} world
     * @param {string} station
     */
    visit_mitochondrion(world, station) {
        _assertClass(world, Explorer);
        const ptr0 = passStringToWasm0(station, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.worldscenery_visit_mitochondrion(this.__wbg_ptr, world.__wbg_ptr, ptr0, len0);
    }
    /**
     * @param {Explorer} world
     * @param {string} name
     */
    visit_organelle(world, name) {
        _assertClass(world, Explorer);
        const ptr0 = passStringToWasm0(name, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.worldscenery_visit_organelle(this.__wbg_ptr, world.__wbg_ptr, ptr0, len0);
    }
}
if (Symbol.dispose) WorldScenery.prototype[Symbol.dispose] = WorldScenery.prototype.free;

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

const AtpSynthaseFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_atpsynthase_free(ptr, 1));
const ChromatinArmFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_chromatinarm_free(ptr, 1));
const ComplexIFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_complexi_free(ptr, 1));
const CytosolFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_cytosol_free(ptr, 1));
const DnaStructureFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_dnastructure_free(ptr, 1));
const EndosomeFieldFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_endosomefield_free(ptr, 1));
const ExplorerFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_explorer_free(ptr, 1));
const NuclearGenomeFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_nucleargenome_free(ptr, 1));
const NuclearPoreFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_nuclearpore_free(ptr, 1));
const NucleotideSceneFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_nucleotidescene_free(ptr, 1));
const PlasmaMembraneFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_plasmamembrane_free(ptr, 1));
const ProceduralGridFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_proceduralgrid_free(ptr, 1));
const SimulationClockFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_simulationclock_free(ptr, 1));
const WorldSceneryFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_worldscenery_free(ptr, 1));

function _assertClass(instance, klass) {
    if (!(instance instanceof klass)) {
        throw new Error(`expected instance of ${klass.name}`);
    }
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

function getArrayI16FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getInt16ArrayMemory0().subarray(ptr / 2, ptr / 2 + len);
}

function getArrayI32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getInt32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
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

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

let cachedInt16ArrayMemory0 = null;
function getInt16ArrayMemory0() {
    if (cachedInt16ArrayMemory0 === null || cachedInt16ArrayMemory0.byteLength === 0) {
        cachedInt16ArrayMemory0 = new Int16Array(wasm.memory.buffer);
    }
    return cachedInt16ArrayMemory0;
}

let cachedInt32ArrayMemory0 = null;
function getInt32ArrayMemory0() {
    if (cachedInt32ArrayMemory0 === null || cachedInt32ArrayMemory0.byteLength === 0) {
        cachedInt32ArrayMemory0 = new Int32Array(wasm.memory.buffer);
    }
    return cachedInt32ArrayMemory0;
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

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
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
    cachedFloat64ArrayMemory0 = null;
    cachedInt16ArrayMemory0 = null;
    cachedInt32ArrayMemory0 = null;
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
