//! Shared N-terminal torsion model for the 1KX5 reference.
use super::linker_path::Placement;
use crate::elastic_strand::{ElasticStrand, Material};
use crate::thermal_modes::CollectiveMotion;
use glam::{Quat, Vec3};
pub(super) fn fade(distance: f32, inner: f32, outer: f32) -> f32 {
    let t = ((outer - distance) / (outer - inner)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

#[derive(Clone, Copy, serde::Deserialize)]
struct JointProperties {
    #[serde(flatten)]
    strand: Material,
    compliance: f32,
    max_angle_rad: f32,
}

#[derive(Clone)]
pub(super) struct Hinge {
    lever: Vec3,
    angle: f32,
    pub(super) nitrogen: usize,
    axis: Vec3,
    pivot: Vec3,
    pub(super) rotation: Quat,
    pub(super) translation: Vec3,
}
#[derive(Clone)]
pub(super) struct Tail {
    material: JointProperties,
    strand: ElasticStrand,
    previous: Option<Placement>,
    pub(super) hinges: Vec<Hinge>,
    pub(super) tip: usize,
    pub(super) end: usize,
}
impl Tail {
    pub(super) fn from_reference(records: &[&str], rest: &[Vec3]) -> Result<Vec<Self>, String> {
        let material: JointProperties =
            serde_json::from_str(include_str!("../../recipes/histone_tail.json"))
                .map_err(|e| e.to_string())?;
        let mut tails = vec![];
        // Exposed stretches of this specific 1KX5 template. Rotate the
        // N-terminal side about N-CA, skipping proline's closed ring.
        for (chain, limit) in [
            (b'E', 24),
            (b'A', 24),
            (b'B', 10),
            (b'F', 10),
            (b'C', 6),
            (b'G', 6),
            (b'D', 12),
            (b'H', 12),
        ] {
            let start = records
                .iter()
                .position(|l| l.as_bytes()[21] == chain)
                .ok_or("Missing histone chain")?;
            let mut hinges = vec![];
            for (i, line) in records.iter().enumerate().skip(start) {
                let residue = line[22..26].trim().parse::<usize>().unwrap_or_default();
                if line.as_bytes()[21] != chain || residue > limit {
                    break;
                }
                if line[12..16].trim() == "CA" && residue % 2 == 0 && &line[17..20] != "PRO" {
                    if i == 0 || records[i - 1][12..16].trim() != "N" {
                        return Err("Invalid N–CA axis".into());
                    }
                    hinges.push(Hinge {
                        nitrogen: i - 1,
                        lever: rest[start..i - 1].iter().copied().sum::<Vec3>()
                            / (i - 1 - start) as f32
                            - rest[i],
                        angle: 0.,

                        pivot: rest[i],
                        rotation: Quat::IDENTITY,
                        translation: Vec3::ZERO,
                        axis: (rest[i] - rest[i - 1]).normalize(),
                    });
                }
            }
            let end = hinges.last().ok_or("Missing histone terminus")?.nitrogen;
            let mut next = rest[start];
            let mut lengths = Vec::new();
            for hinge in &hinges {
                lengths.push(hinge.pivot.distance(next));
                next = hinge.pivot;
            }
            lengths.reverse();
            tails.push(Tail {
                strand: ElasticStrand::new(lengths, material.strand),
                material,
                previous: None,

                hinges,
                tip: start,
                end,
            });
        }
        Ok(tails)
    }
    pub(super) fn reset(&mut self) {
        self.previous = None;
        self.strand.clear_motion();
        for hinge in &mut self.hinges {
            hinge.angle = 0.;

            hinge.rotation = Quat::IDENTITY;
            hinge.translation = Vec3::ZERO;
        }
    }

    // Sample the parent in world space, never relative to the camera.
    // The nuclear renderer also moves the attachment with the shared solvent field.
    pub(super) fn advance(
        &mut self,
        parent: Placement,
        field: Option<&CollectiveMotion>,
        dt: f32,
        viscosity: f32,
        flexibility: f32,
    ) -> (Vec3, Vec3) {
        if dt <= 0. {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let root = self.hinges.last().unwrap().pivot;
        let mut anchor = parent.origin + parent.rotation * root;
        if let Some(field) = field {
            anchor += field.sample(anchor, 8.);
        }
        let current = Placement {
            origin: anchor,
            rotation: parent.rotation,
        };
        let Some(previous) = self.previous.replace(current) else {
            return (Vec3::ZERO, Vec3::ZERO);
        };
        // The attachment drives a single boundary. Include rotation of the
        // first segment about the root, measured at its midpoint.
        let arm = (self.hinges.iter().rev().nth(1).map_or(root, |h| h.pivot) - root) * 0.5;
        let delta = (anchor - previous.origin) + (parent.rotation * arm - previous.rotation * arm);
        let reaction = self.strand.advance_free(dt, delta, viscosity);
        let mut rotation = Quat::IDENTITY;
        let mut translation = Vec3::ZERO;
        for (index, hinge) in self.hinges.iter_mut().rev().enumerate() {
            // Project local strain onto the chemically allowed torsion axis.
            let strain = parent.rotation.conjugate() * self.strand.strain(index);
            let twist = hinge
                .lever
                .normalize_or_zero()
                .cross(strain)
                .dot(hinge.axis);
            let limit = self.material.max_angle_rad;
            hinge.angle = (twist * flexibility * self.material.compliance).clamp(-limit, limit);
            let turn = Quat::from_axis_angle(hinge.axis, hinge.angle);
            translation += rotation * (hinge.pivot - turn * hinge.pivot);
            rotation *= turn;
            hinge.rotation = rotation;
            hinge.translation = translation;
        }
        (parent.rotation * (root + arm), reaction)
    }
    pub(super) fn transform(&self, atom: usize, point: Vec3) -> Vec3 {
        self.hinges
            .iter()
            .find(|h| atom < h.nitrogen)
            .map_or(point, |h| h.rotation * point + h.translation)
    }
}

#[test]
fn stationary_roots_do_not_drive_tails_and_mirrored_impulses_reverse_the_bend() {
    let pdb = include_str!("../../web/structures/1KX5.pdb");
    let reference = super::reference_core(pdb).unwrap();
    let rest: Vec<_> = reference
        .atoms
        .chunks_exact(8)
        .map(Vec3::from_slice)
        .collect();
    let records: Vec<_> = pdb
        .lines()
        .filter(|line| line.starts_with("ATOM  "))
        .collect();
    let mut tails = Tail::from_reference(&records, &rest).unwrap();
    let mut parent = Placement {
        origin: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };
    for tail in &mut tails {
        parent.origin = Vec3::ZERO;
        for _ in 0..120 {
            tail.advance(parent, None, 1. / 60., 1., 1.);
        }
        assert!(tail.hinges.iter().all(|h| h.angle == 0.));
        let mut opposite = tail.clone();
        parent.origin = Vec3::new(0.025, -0.013, 0.021);
        tail.advance(parent, None, 1. / 60., 1., 1.);
        opposite.advance(
            Placement {
                origin: -parent.origin,
                ..parent
            },
            None,
            1. / 60.,
            1.,
            1.,
        );
        assert!(tail.hinges.iter().any(|h| h.angle.abs() > 0.0001));
        for (a, b) in tail.hinges.iter().zip(&opposite.hinges) {
            assert!((a.angle + b.angle).abs() < 0.00001);
        }
        for _ in 0..240 {
            tail.advance(parent, None, 1. / 60., 1., 1.);
        }
        assert!(tail.hinges.iter().all(|h| h.angle.abs() < 0.0001));
    }
}
