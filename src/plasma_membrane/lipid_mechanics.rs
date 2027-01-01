//! Attachment reactions and short-range shear within a moving leaflet.
use super::tail_contacts::TailContacts;
use super::{Lipid, LipidId, TAIL_ROOT_OFFSET};
use crate::elastic_strand::{BodyImpulse, ElasticStrand, Material, Recoil};
use glam::Vec3;
use std::collections::HashMap;

const CHAIN: Material = Material {
    rigidity: 64.,
    mass_per_nm: 1.,
    drag_per_nm: 4.,
};
const HEAD_MASS: f32 = 4.;
const HEAD_INERTIA: f32 = HEAD_MASS * TAIL_ROOT_OFFSET * TAIL_ROOT_OFFSET;
const SHEAR_STIFFNESS: f32 = 96.;

struct Attachment {
    roots: [Vec3; 2],
    chains: [ElasticStrand; 2],
    recoil: Recoil,
    seen: bool,
}

impl Attachment {
    fn new(roots: [Vec3; 2]) -> Self {
        Self {
            roots,
            chains: std::array::from_fn(|_| ElasticStrand::new(vec![3. * 0.153; 5], CHAIN)),
            recoil: Recoil::default(),
            seen: true,
        }
    }

    fn drive(&mut self, lipid: &mut Lipid, time: f32, dt: f32, shear: Vec3) {
        let (center, up) = lipid.frame(time);
        let forward = up.cross(lipid.tangent);
        let mut load = BodyImpulse::default();
        load.linear += shear;
        for (index, chain) in self.chains.iter_mut().enumerate() {
            let lever = lipid.tangent
                * if index == 0 {
                    -TAIL_ROOT_OFFSET
                } else {
                    TAIL_ROOT_OFFSET
                };
            let root = center + up * 1.49 + lever;
            if dt > 0. {
                let travel = (root - self.roots[index]).reject_from_normalized(up);
                let impulse = chain.advance_free(dt, travel.clamp_length_max(1.5 * dt), 1.);
                load.add_at(lever, impulse.reject_from_normalized(up));
                self.roots[index] = root;
            }
            for (span, bend) in lipid.bend[index].iter_mut().enumerate() {
                *bend = chain.at(span + 1).dot(forward);
            }
        }
        self.recoil.kick(load, HEAD_MASS, HEAD_INERTIA);
    }
}

#[derive(Default)]
pub(super) struct LipidMechanics {
    attachments: HashMap<LipidId, Attachment>,
    previous_time: Option<f32>,
    dt: f32,
    offsets: Vec<Vec3>,
    shear: Vec<Vec3>,
    pub(super) contacts: Vec<TailContacts>,
}

impl LipidMechanics {
    pub fn prepare(&mut self, time: f32) {
        let elapsed = time - self.previous_time.replace(time).unwrap_or(time);
        if !(0. ..=0.5).contains(&elapsed) {
            self.attachments.clear();
        }
        self.dt = elapsed.clamp(0., 0.05);
        self.attachments
            .retain(|_, state| std::mem::take(&mut state.seen));
        self.offsets.clear();
        self.shear.clear();
    }

    // Apply the previous reactions before protein exclusion and packing.
    pub fn place(&mut self, lipid: &mut Lipid) {
        let mut offset = Vec3::ZERO;
        if let Some(state) = self.attachments.get_mut(&lipid.id) {
            state.seen = true;
            let recoil = &mut state.recoil;
            recoil.drift(self.dt, 18., 7.);
            offset = recoil
                .offset
                .reject_from_normalized(lipid.normal)
                .clamp_length_max(0.09);
            lipid.center += offset;
            let angle = recoil.tilt.dot(lipid.normal).clamp(-0.35, 0.35);
            let (sin, cos) = angle.sin_cos();
            lipid.tangent = lipid.tangent * cos + lipid.normal.cross(lipid.tangent) * sin;
        }
        self.offsets.push(offset);
        self.shear.push(Vec3::ZERO);
    }

    pub fn receive(&mut self, index: usize, impulse: Vec3) {
        self.shear[index] += impulse;
    }

    pub fn advance(&mut self, lipids: &mut [Lipid], pairs: &[(usize, usize)], time: f32) {
        // Only relative recoil strains the neighbor network. Accumulate both
        // sides before integrating so the traversal order cannot drive waves.
        for &(a, b) in pairs {
            if lipids[a].cholesterol || lipids[b].cholesterol {
                continue;
            }
            let distance = lipids[a].center.distance(lipids[b].center);
            let weight = ((1.05 - distance) / 0.32).clamp(0., 1.);
            let impulse =
                (self.offsets[b] - self.offsets[a]) * (SHEAR_STIFFNESS * weight * self.dt);
            self.shear[a] += impulse;
            self.shear[b] -= impulse;
        }
        for (lipid, &shear) in lipids.iter_mut().zip(&self.shear) {
            if lipid.cholesterol {
                continue;
            }
            let state = self.attachments.entry(lipid.id).or_insert_with(|| {
                let [_, (left, _), (right, _)] = lipid.density_sites(time);
                Attachment::new([left, right])
            });
            state.drive(lipid, time, self.dt, shear);
        }
        self.contacts.clear();
        if self.dt <= 0. {
            return;
        }
        self.contacts
            .extend(lipids.iter().map(|site| TailContacts::sample(site, time)));
        for &(a, b) in pairs {
            if lipids[a].cholesterol || lipids[b].cholesterol {
                continue;
            }
            let (before, after) = self.contacts.split_at_mut(a.max(b));
            before[a.min(b)].repel(&mut after[0], self.dt);
        }
        for (site, contact) in lipids.iter().zip(&self.contacts) {
            if !contact.touched {
                continue;
            }
            let state = self.attachments.get_mut(&site.id).unwrap();
            for (chain, impulses) in state.chains.iter_mut().zip(contact.impulses) {
                for (span, impulse) in impulses.into_iter().enumerate() {
                    chain.kick_free_node(span + 1, impulse);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> [Lipid; 3] {
        std::array::from_fn(|column| Lipid {
            id: LipidId {
                row: 0,
                column: column as i32,
                outer: true,
            },
            center: Vec3::X * (column as f32 * 0.86),
            normal: Vec3::Z,
            tangent: Vec3::X,
            phase: 0.,
            cholesterol: false,
            protein: None,
            lateral_limit: f32::INFINITY,
            clearance: 0.43,
            bend: Default::default(),
        })
    }

    #[test]
    fn a_local_pull_reaches_successive_neighbors_through_attachment_reactions() {
        let mut mechanics = LipidMechanics::default();
        let mut onset = [None; 3];
        let mut peak = [0_f32; 3];
        for frame in 0..120 {
            let mut sites = row();
            if (1..10).contains(&frame) {
                sites[0].center.y += 0.012 * frame as f32;
            }
            mechanics.prepare(frame as f32 / 60.);
            for site in &mut sites {
                mechanics.place(site);
            }
            // Freeze ambient motion, including the normal oscillation.
            mechanics.advance(&mut sites, &[(0, 1), (1, 2)], 0.);
            assert!(mechanics.shear.iter().copied().sum::<Vec3>().length() < 1e-6);
            for (i, site) in sites.iter().enumerate() {
                let bend = site.bend[0][4].abs();
                if bend > 1e-6 {
                    onset[i].get_or_insert(frame);
                }
                peak[i] = peak[i].max(bend);
            }
        }
        assert!(onset.iter().all(Option::is_some));
        assert!(onset[0] < onset[1] && onset[1] < onset[2], "{onset:?}");
        assert!(
            peak[0] > peak[1] && peak[1] > peak[2] && peak[2] > 0.0001,
            "{peak:?}"
        );
    }

    #[test]
    fn facing_tails_exchange_momentum_and_push_both_heads_apart() {
        let mut mechanics = LipidMechanics::default();
        let mut separation = 0_f32;
        for frame in 0..30 {
            let mut sites = row();
            sites[1].center.x = 0.73;
            mechanics.prepare(frame as f32 / 60.);
            for site in &mut sites {
                mechanics.place(site);
            }
            mechanics.advance(&mut sites, &[(0, 1), (1, 2)], 0.);
            if frame == 1 {
                let [a, b, c] = &mechanics.contacts[..] else {
                    unreachable!()
                };
                assert!(a.touched && b.touched && !c.touched);
                for span in 0..5 {
                    assert!(a.impulses[1][span].x < 0.);
                    assert_eq!(a.impulses[1][span], -b.impulses[0][span]);
                    assert_eq!(a.impulses[0][span], Vec3::ZERO);
                }
            }
            separation = separation.max(sites[1].center.x - sites[0].center.x);
        }
        assert!(separation > 0.735, "{separation}");
        assert!(mechanics.offsets[2].x > 0.);
    }

    #[test]
    fn paused_reordering_preserves_chain_state_and_eviction_resets_it() {
        let mut mechanics = LipidMechanics::default();
        let mut sample = |time: f32, reverse: bool| {
            let mut sites = row();
            sites[0].center.y = time;
            if reverse {
                sites.reverse();
            }
            mechanics.prepare(time);
            for site in &mut sites {
                mechanics.place(site);
            }
            mechanics.advance(&mut sites, &[], time);
            sites[if reverse { 2 } else { 0 }].bend
        };
        sample(0., false);
        let moving = sample(0.03, false);
        assert_ne!(moving, [[0.; 5]; 2]);
        assert_eq!(moving, sample(0.03, true));
        assert_eq!(sample(2., false), [[0.; 5]; 2]);
    }
}
