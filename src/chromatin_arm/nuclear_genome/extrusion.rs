//! Local, illustrative two-sided loop extrusion. A single wrapped core is
//! carried between two sliding linker contacts. All distances are in nm.
use super::{Core, ENTRY, EXIT, Genome, folding, tile_center};
use crate::chromatin_arm::linker_path::{Placement, SlidingLink};
use glam::{Mat3, Quat, Vec3};
use std::f32::consts::TAU;

use super::loop_motor::{Phase, Properties, Response};
pub(super) struct Site {
    pub center: Vec3,
    pub model: Extrusion,
}

impl Site {
    pub fn new(genome: &Genome, copy: usize) -> Self {
        let chromosome = &genome.copies[copy];
        let tile = genome
            .copy_tiles(copy)
            .iter()
            .enumerate()
            .filter(|(_, t)| t.fold == folding::OPEN && t.first + 128 < chromosome.count)
            .min_by_key(|(_, t)| t.first.abs_diff(chromosome.count / 3))
            .unwrap()
            .0
            + chromosome.first_tile;
        let model = Extrusion::new(genome, tile);
        Self {
            center: tile_center(genome.tiles[tile].cell),
            model,
        }
    }
}

pub(super) struct Extrusion {
    pub index: usize,
    pub base: Vec3,
    pub up: Vec3,
    pub front: Vec3,
    across: Vec3,
    pub seed: u32,
    rotation: Quat,
    left: Core,
    right: Core,
    incoming: SlidingLink,
    outgoing: SlidingLink,
    pub response: Response,
    rest: f32,
    pub span: f32,
}

pub(super) struct Deformation {
    pub core: Placement,
    pub incoming: Vec<Placement>,
    pub outgoing: Vec<Placement>,
}

fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

impl Extrusion {
    fn new(genome: &Genome, tile: usize) -> Self {
        let properties: Properties =
            serde_json::from_str(include_str!("../../../recipes/loop_extrusion.json"))
                .expect("Invalid loop mechanics recipe");
        let rest = properties.rest_height_nm;
        let travel = properties.max_extension_nm;
        let width = properties.cohesin.gate_half_width_nm;
        let region = &genome.tiles[tile];
        let copy = region.copy;
        let middle = tile_center(region.cell);
        let mut neighbors = Vec::new();
        genome.nearby(middle, |c, i| neighbors.push((c, i, genome.center(c, i))));
        let mut best = f32::NEG_INFINITY;
        let mut chosen = None;
        // Use an open pocket for the swept volume and the approach camera.
        for index in region.first + 1..region.first + 127 {
            let base = genome.center(copy, index);
            if base.distance(middle) > 29. {
                continue;
            }
            let tangent = genome.center(copy, index + 1) - genome.center(copy, index - 1);
            for up in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
                for across in [Vec3::Y, -Vec3::Y] {
                    let alignment = tangent.normalize().dot(across);
                    if alignment < 0. {
                        continue;
                    }
                    {
                        let front = up.cross(Vec3::Y);
                        let mut clearance = 20_f32;
                        let mut sight = 16_f32;
                        for &(c, i, position) in &neighbors {
                            if (copy, index) == (c, i) {
                                continue;
                            }
                            let p = position - base;
                            clearance = clearance
                                .min(p.distance(up * p.dot(up).clamp(rest, rest + travel)));
                            let depth = p.dot(front).clamp(0., 19.);
                            let axis = p.dot(up).clamp(-4., rest + travel);
                            sight = sight.min(p.distance(up * axis + front * depth));
                        }
                        let score = clearance.min(14.) + sight.min(12.) * 1.4 + 3. * alignment
                            - 10. * (11.5 - clearance).max(0.);
                        if score > best {
                            best = score;
                            chosen = Some((index, base, up, across, front));
                        }
                    }
                }
            }
        }
        let (index, base, up, across, front) = chosen.expect("Open tile lacks a central site");
        let rotation = Quat::from_mat3(&Mat3::from_cols(across, -up, up.cross(across)));
        let mut left = genome.pose(copy, index - 1);
        let right = genome.pose(copy, index + 1);
        let center = base + up * (rest + travel);
        let apex = Core {
            center,
            rotation,
            exit: center + rotation * EXIT,
            next: right.center + right.rotation * ENTRY,
        };
        left.next = center + rotation * ENTRY;
        let incoming = SlidingLink::prepare(base - across * width, up, true, &left, &apex);
        let outgoing = SlidingLink::prepare(base + across * width, up, false, &apex, &right);
        // Both the reservoir and the extruded part resist sliding.
        let arms = [incoming.pairs, outgoing.pairs].map(|n| (n + 1) as f32 * crate::helix::RISE);
        let seed = genome.copies[copy].seed ^ index as u32;
        let response = Response::new(properties.dna, properties.cohesin, travel, arms, seed);
        Self {
            index,
            seed,
            base,
            up,
            front,
            across,
            rotation,
            left,
            right,
            incoming,
            outgoing,
            rest,
            response,
            span: 0.,
        }
    }
    pub fn progress(&self) -> f32 {
        self.response.extension() / self.response.limit
    }
    pub fn status(&self) -> Vec<f32> {
        vec![
            self.response.phase as u8 as f32,
            self.progress(),
            self.span,
            self.response.load(),
            self.response.cycles as f32,
        ]
    }
    fn departure(&self) -> f32 {
        match self.response.phase {
            Phase::Departing => smooth(self.response.age / self.response.motor.departure_seconds),
            Phase::Loading => 1. - smooth(self.response.age / self.response.motor.loading_seconds),
            Phase::Recovering | Phase::Waiting => 1.,
            _ => 0.,
        }
    }
    fn contact_offset(&self, incoming: bool) -> Vec3 {
        let local = self.response.contacts[usize::from(!incoming)].offset;
        let anchor = if incoming {
            self.left.exit
        } else {
            self.right.center + self.right.rotation * ENTRY
        };
        let pull = (self.up - (anchor - self.base).normalize_or_zero()).normalize_or_zero();
        (self.across * local.x + pull * local.y + self.front * local.z).clamp_length_max(0.52)
            * (1. - self.departure())
    }

    pub fn sample(&mut self) -> Deformation {
        let incoming = self.contact_offset(true);
        let outgoing = self.contact_offset(false);
        let half_width = self.across * self.response.motor.gate_half_width_nm;
        self.incoming.gate = self.base - half_width + incoming;
        self.outgoing.gate = self.base + half_width + outgoing;
        let center = self.base
            + (incoming + outgoing) * 0.5
            + self.up * (self.rest + self.response.extension());
        let rotation = self.rotation;
        self.left.next = center + rotation * ENTRY;
        let apex = Core {
            center,
            rotation,
            exit: center + rotation * EXIT,
            next: self.right.center + self.right.rotation * ENTRY,
        };
        self.incoming.bow = self.across * self.response.bow(true);
        self.outgoing.bow = -self.across * self.response.bow(false);
        let (incoming, a) = self.incoming.frames(&self.left, &apex);
        let (outgoing, b) = self.outgoing.frames(&apex, &self.right);
        self.span = a + b;
        Deformation {
            core: Placement {
                origin: center,
                rotation,
            },
            incoming,
            outgoing,
        }
    }

    // Coarse protein envelopes represented by overlapping colored sites.
    // Two lobes flank the DNA contacts. Flexible arms meet at a hinge.
    pub fn protein(&self, molecule_seed: u32) -> Vec<f32> {
        let mut data = Vec::new();
        let mut variation = crate::morphology::Variation(molecule_seed);
        let departure = self.departure();
        let visibility = 1. - smooth((departure - 0.65) / 0.35);
        let mut site = |center: Vec3, radius: f32, tint: [f32; 3]| {
            // Persistent irregular clusters approximate the unresolved protein surface.
            let center =
                center + self.front * (departure * departure * 6.) + variation.direction() * 0.065;
            for i in 0..7 {
                let scale = if i == 0 {
                    0.
                } else {
                    variation.between(0.44, 0.95)
                };
                let point = center + variation.direction() * (radius * scale);
                data.extend(point.to_array());
                data.push(
                    radius
                        * visibility
                        * if i == 0 {
                            0.68
                        } else {
                            variation.between(0.39, 0.58)
                        },
                );
                let shade = variation.between(0.82, 1.04);
                data.extend(tint.map(|c| c * shade));
            }
        };
        let released = match self.response.phase {
            Phase::Relaxing => 1. - self.progress(),
            Phase::Departing => 1.,
            _ => departure,
        };
        let arm = [0.60, 0.37, 0.95];
        let head = [0.88, 0.62, 1.];
        let middle = (self.incoming.gate + self.outgoing.gate) * 0.5;
        let axis = (self.outgoing.gate - self.incoming.gate).normalize();
        let bend = (self.up - axis * axis.dot(self.up)).normalize();
        let hinge = middle - bend * 6. + self.front * (1.6 + self.response.load().min(1.));
        for side in [-1., 1.] {
            let gate = if side < 0. {
                self.incoming.gate
            } else {
                self.outgoing.gate
            };
            let deflection = self.contact_offset(side < 0.);
            for i in 0..30 {
                let angle = TAU * i as f32 / 30.;
                let radial = self.across * angle.cos() + self.front * angle.sin();
                let lobe = (angle * 3. + side).sin() * 0.24 + (angle * 5. - side).cos() * 0.12;
                for j in 0..5 {
                    let turn = TAU * j as f32 / 5. + angle * 3.;
                    let shift =
                        self.across * (side * released * 0.8 * (side * angle.cos()).max(0.));
                    site(
                        gate + shift
                            + radial * (1.89 + lobe * 0.55 + (0.34 + lobe * 0.4) * turn.cos())
                            + self.up
                                * ((0.43 + lobe) * turn.sin() + (2. * angle + side).cos() * 0.35),
                        0.37,
                        head,
                    );
                }
            }
            for i in 0..46 {
                let t = i as f32 / 45.;
                let axis = (gate + self.front * 1.85).lerp(hinge, t)
                    + (axis * (side * 2.4) + deflection + self.front * (t * TAU + side).cos())
                        * (t * TAU * 0.5).sin();
                let twist = self.front * (t * TAU * 3.).cos() + self.across * (t * TAU * 3.).sin();
                for sign in [-1., 1.] {
                    site(axis + twist * (0.25 * sign), 0.32, arm);
                }
            }
        }
        for i in 0..84 {
            let z = 2. * i as f32 / 83. - 1.;
            let a = i as f32 * 2.4;
            site(
                hinge
                    + Vec3::new(
                        a.cos() * (1. - z * z).sqrt() * (0.82 + 0.25 * z),
                        z * 1.45,
                        a.sin() * (1. - z * z).sqrt() + z * z * 0.45,
                    ) * 0.9,
                0.39,
                head,
            );
        }
        data
    }
}
