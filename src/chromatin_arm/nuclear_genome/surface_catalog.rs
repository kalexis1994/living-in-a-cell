//! Reuse the same rigid placements as the main genome atom pass.
use super::{AtomBlock, BLOCK_SIZE, CORE_END, Placement};
use crate::{
    chromatin_arm::LinkerTemplate,
    covalent_topology::{self, Bonds},
};
use glam::Vec3;

pub(super) struct SurfaceCatalog {
    pub modes: crate::thermal_modes::ThermalModes,
    core: Vec<Bonds>,
    pairs: Vec<Bonds>,
    template: LinkerTemplate,
    terminals: [usize; 4],
}
impl SurfaceCatalog {
    pub fn new(pdb: &str, template: LinkerTemplate) -> Result<Self, String> {
        let rows = pdb
            .lines()
            .filter(|s| s.starts_with("ATOM  ") && s.len() >= 78 && s.is_ascii());
        let mut core = vec![Bonds::new(); CORE_END.div_ceil(BLOCK_SIZE)];
        for (a, b, kind) in covalent_topology::pdb_bonds(rows.clone()) {
            core[a / BLOCK_SIZE].push((a, b, kind));
        }
        let mut terminals = [usize::MAX; 4];
        for (i, s) in rows.enumerate() {
            for (slot, key) in [
                ("I", "73", "O3'"),
                ("J", "-73", "O5'"),
                ("J", "73", "O3'"),
                ("I", "-73", "O5'"),
            ]
            .iter()
            .enumerate()
            {
                if (&s[21..22], s[22..26].trim(), s[12..16].trim()) == *key {
                    terminals[slot] = i;
                }
            }
        }
        if terminals.contains(&usize::MAX) {
            return Err("Missing terminal DNA oxygen".into());
        }
        let pairs = crate::chromatin_arm::linker_bonds(&template)?;
        let modes = crate::chromatin_arm::chromatin_modes(
            &template,
            core.iter().flatten().copied().collect(),
            &pairs,
        );
        Ok(Self {
            modes,
            core,
            pairs,
            template,
            terminals,
        })
    }

    pub fn block(&self, block: &AtomBlock, pair: Option<usize>) -> &Bonds {
        match pair {
            Some(i) => &self.pairs[i],
            None => &self.core[block.first / BLOCK_SIZE],
        }
    }

    pub fn junctions(
        &self,
        core: Placement,
        frames: &[Placement],
        next: Option<Placement>,
        mut emit: impl FnMut(Placement, usize, Placement, usize, bool),
    ) {
        let n = frames.len() - 2;
        for i in 1..n {
            let a = self.template.backbone[i - 1];
            let b = self.template.backbone[i];
            emit(frames[i - 1], a[1], frames[i], b[0], false);
            emit(frames[i - 1], a[2], frames[i], b[3], false);
        }
        let [exit3, exit5, entry3, entry5] = self.terminals;
        let [left, right] = self.template.caps;
        let first = self.template.backbone[0];
        let last = self.template.backbone[n - 1];
        emit(core, exit3, frames[0], first[0], false);
        emit(core, exit5, frames[n], left, false);
        emit(frames[0], first[3], frames[n], left, false);
        emit(frames[n - 1], last[1], frames[n + 1], right, false);
        if let Some(next) = next {
            emit(next, entry3, frames[n - 1], last[2], true);
            emit(next, entry5, frames[n + 1], right, true);
        }
    }
}

pub(super) fn endpoint(atlas: &[f32], pose: Placement, id: usize) -> (Vec3, f32, f32) {
    let site = &atlas[id * 8..];
    (
        pose.origin + pose.rotation * Vec3::from_slice(site),
        site[3],
        site[4] + 32. * site[5] + 256. * site[6],
    )
}
