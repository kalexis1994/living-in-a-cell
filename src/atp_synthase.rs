//! Slowed, kinematic binding-change cycle on the 6ZPO bovine reference.
use crate::{
    Explorer, collision_shape::CollisionShape, complex_i::read_model,
    plasma_membrane::PlasmaMembrane,
};
use glam::{Mat4, Vec3, vec3};
use std::{f32::consts::TAU, rc::Rc};
use wasm_bindgen::prelude::*;

const PERIOD: f32 = 12.;
const ORIGIN: Vec3 = vec3(27.88, 27.25, 26.93);
const RING: usize = 8;
type Atoms = Vec<(Vec3, f32)>;
fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn turn(seconds: f32) -> f32 {
    seconds.rem_euclid(PERIOD) / PERIOD
}
// The ring advances between eight binding sites. The shaft also dwells
// at the three catalytic positions, with a small relative angular offset.
fn ring_turn(seconds: f32) -> f32 {
    let sector = turn(seconds) * RING as f32;
    (sector.floor() + smooth((sector.fract() - 0.26) / 0.74)) / RING as f32
}
fn shaft_turn(seconds: f32) -> f32 {
    let stage = ring_turn(seconds) * 3.;
    (stage.floor() + smooth(stage.fract())) / 3.
}
fn phase(seconds: f32, index: usize) -> f32 {
    (shaft_turn(seconds) * 3. + 3. - index as f32).rem_euclid(3.)
}
fn opening(phase: f32) -> f32 {
    1. - smooth(phase / 1.15) + smooth((phase - 1.75) / 0.42)
}
fn emit(rows: &mut Vec<f32>, point: Vec3, radius: f32, color: Vec3) {
    rows.extend(point.to_array());
    rows.push(radius);
    rows.extend(color.to_array());
}

struct Pocket {
    adp: Atoms,
    phosphate: Atoms,
    direction: Vec3,
}
impl Pocket {
    fn draw(&self, rows: &mut Vec<f32>, phase: f32) {
        let departure = smooth((phase - 2.) / 0.96);
        let entry = 1. - smooth(phase / 0.8);
        let offset = self.direction * (entry * 4.8 + departure * 6.) + Vec3::Z * (departure * 3.);
        let yield_factor = smooth((phase - 1.2) / 0.3);
        let tint = vec3(0.32, 0.75, 1.).lerp(vec3(1.55, 1.08, 0.18), yield_factor);
        let visibility = smooth(phase / 0.15) * (1. - smooth((phase - 2.82) / 0.18));
        if visibility < 0.01 {
            return;
        }
        for &(p, r) in &self.adp {
            emit(rows, p + offset, r * visibility, tint);
        }
        let gap = (1. - yield_factor) * (0.55 + entry * 1.25);
        for &(p, r) in &self.phosphate {
            emit(
                rows,
                p + offset + Vec3::Z * gap,
                r * visibility,
                vec3(1., 0.41, 0.24).lerp(tint, yield_factor),
            );
        }
    }
}

#[wasm_bindgen]
pub struct AtpSynthase {
    parts: [Vec<f32>; 6],
    pockets: [Pocket; 3],
    pub(crate) shape: Rc<CollisionShape>,
}
#[wasm_bindgen]
impl AtpSynthase {
    #[wasm_bindgen(constructor)]
    pub fn new(source: &str) -> Result<Self, String> {
        let sites = read_model(source, |p| p * 0.1 - ORIGIN)?;
        let mut parts: [Vec<f32>; 6] = Default::default();
        let mut bound: [Atoms; 3] = Default::default();
        let mut phosphate = Vec::new();
        let mut collision = Vec::new();
        for site in sites {
            let p = site.position;
            let radius = site.element.radius_nm();
            let chain = site.chain.as_str();
            // IF1 locks the rotor in the deposited inhibited reference.
            if chain == "K" {
                continue;
            }
            if site.component == "ADP" {
                let i = match chain {
                    "JA" => 0,
                    "LA" => 1,
                    "MA" => 2,
                    _ => return Err("Unknown catalytic nucleotide".into()),
                };
                bound[i].push((p, radius));
                continue;
            }
            if chain == "DA" && matches!(site.name.as_str(), "PG" | "O1G" | "O2G" | "O3G" | "PB") {
                phosphate.push((p, radius));
            }
            let (part, tint) = match chain {
                "H" | "I" | "J" => (1, vec3(0.98, 0.55, 0.17)),
                "L" | "M" | "N" | "O" | "P" | "Q" | "R" | "S" => (
                    5,
                    if chain == "L" {
                        vec3(1., 0.41, 0.18)
                    } else {
                        vec3(0.97, 0.75, 0.28)
                    },
                ),
                "E" => (2, vec3(0.41, 0.71, 0.98)),
                "F" => (3, vec3(0.44, 0.81, 0.85)),
                "G" => (4, vec3(0.55, 0.65, 1.)),
                "B" | "C" | "D" => (0, vec3(0.57, 0.41, 0.77)),
                _ => (0, vec3(0.71, 0.44, 0.49)),
            };
            if p.z.abs() < 4. {
                collision.push((p, radius));
            }
            let color = if site.element.atomic_number() == 6 {
                tint
            } else {
                tint.lerp(
                    Vec3::from_array(crate::dna_structure::palette(site.element)),
                    0.26,
                )
            };
            emit(&mut parts[part], p, radius, color);
        }
        if phosphate.len() != 5
            || bound.iter().any(|a| a.len() != 27)
            || parts.iter().any(Vec::is_empty)
            || collision.is_empty()
        {
            return Err("Incomplete 6ZPO motor".into());
        }
        // A conservative swept volume keeps lipids outside the rotating ring.
        for z in -5..=5 {
            for i in 0..32 {
                let (s, c) = (TAU * i as f32 / 32.).sin_cos();
                collision.push((vec3(c * 1.83, s * 1.83, z as f32 * 0.5), 0.49));
            }
        }
        let pb = phosphate.pop().unwrap().0;
        let pockets = bound.map(|adp| {
            let center = adp.iter().map(|a| a.0).sum::<Vec3>() / adp.len() as f32;
            let direction = vec3(center.x, center.y, 0.).normalize();
            let rotation =
                glam::Quat::from_rotation_arc((phosphate[0].0 - pb).normalize(), -direction);
            let phosphate = phosphate
                .iter()
                .map(|(p, r)| (adp[0].0 + rotation * (*p - pb), *r))
                .collect();
            Pocket {
                adp,
                phosphate,
                direction,
            }
        });
        Ok(Self {
            parts,
            pockets,
            shape: Rc::new(CollisionShape::new(collision)),
        })
    }
    pub fn part(&self, index: usize) -> Vec<f32> {
        self.parts.get(index).cloned().unwrap_or_default()
    }
    // Static, sparse silhouette for the fluid pass outside atomic range.
    pub fn density_samples(&self, layer: &PlasmaMembrane, world: &Explorer) -> Vec<f32> {
        let mut samples = Vec::new();
        for site in &layer.motors {
            if Vec3::from(site.frame.translation).distance_squared(world.camera.position)
                > 120_f32.powi(2)
            {
                continue;
            }
            for part in &self.parts {
                for atom in part.chunks_exact(7).step_by(96) {
                    let point = site.frame.transform_point3(Vec3::from_slice(atom));
                    samples.extend(point.to_array());
                    samples.push(0.40);
                }
            }
        }
        samples
    }
    // Return stable site indices and local phase coordinates for visible copies.
    pub fn visible_motors(
        &self,
        layer: &PlasmaMembrane,
        world: &Explorer,
        aspect: f32,
        focal: f32,
        seconds: f32,
    ) -> Vec<f32> {
        let view = world.camera.view();
        let mut visible = Vec::new();
        let scale = glam::vec2(aspect, 1.) / focal;
        let radius = 15.;
        let margin = glam::vec2(scale.x.hypot(1.), scale.y.hypot(1.)) * radius;
        for (index, site) in layer.motors.iter().enumerate() {
            let center = site.frame.transform_point3(Vec3::Z * 7.);
            if center.distance_squared(world.camera.position) > (42_f32 + radius).powi(2) {
                continue;
            }
            let p = view.transform_point3(center);
            if p.z <= radius && p.truncate().abs().cmple(margin - scale * p.z).all() {
                visible.extend([index as f32, seconds + site.phase]);
            }
        }
        visible
    }
    pub fn part_view(
        &self,
        layer: &PlasmaMembrane,
        world: &Explorer,
        index: usize,
        seconds: f32,
        site_index: usize,
    ) -> Vec<f32> {
        let Some(site) = layer.motors.get(site_index) else {
            return vec![];
        };
        let transform = match index {
            1 => Mat4::from_rotation_z(TAU * shaft_turn(seconds)),
            5 => Mat4::from_rotation_z(TAU * ring_turn(seconds)),
            2..=4 => {
                let i = index - 2;
                let hinge = Vec3::Z.cross(self.pockets[i].direction);
                let pivot = Vec3::Z * 14.;
                Mat4::from_translation(pivot)
                    * Mat4::from_axis_angle(hinge, -0.115 * opening(phase(seconds, i)))
                    * Mat4::from_translation(-pivot)
            }
            _ => Mat4::IDENTITY,
        };
        (world.camera.view() * Mat4::from(site.frame) * transform)
            .to_cols_array()
            .to_vec()
    }
    pub fn motor_state(&self, seconds: f32) -> Vec<f32> {
        let mut state = vec![
            shaft_turn(seconds) * 360.,
            (seconds * 8. / PERIOD).floor(),
            (seconds / PERIOD).floor() * 3. + (shaft_turn(seconds) * 3.).floor(),
        ];
        state.extend((0..3).map(|i| phase(seconds, i)));
        state
    }
    pub fn substrates(&self, seconds: f32) -> Vec<f32> {
        let mut rows = Vec::with_capacity(800);
        for (i, pocket) in self.pockets.iter().enumerate() {
            pocket.draw(&mut rows, phase(seconds, i));
        }
        // Light markers indicate protonation, not literal free proton radii.
        let sector = ring_turn(seconds) * RING as f32;
        let inlet = 3.66;
        let step = TAU / RING as f32;
        for i in 0..RING {
            let travel = (sector + i as f32).rem_euclid(RING as f32);
            let angle = inlet + travel.min(7.) * step;
            let (s, c) = angle.sin_cos();
            let p = vec3(c * 2.02, s * 2.02, 0.);
            let proton = vec3(0.23, 1.5, 1.42);
            if travel < 7. {
                emit(&mut rows, p, 0.18, proton);
            } else {
                let t = travel - 7.;
                let (s, c) = inlet.sin_cos();
                emit(
                    &mut rows,
                    p + vec3(-0.7, 0., 4.) * t,
                    0.18,
                    proton * (1. - smooth((t - 0.8) * 5.)),
                );
                emit(
                    &mut rows,
                    vec3(c * 2.02, s * 2.02, 0.) + vec3(-0.8, -0.4, -4.) * (1. - t),
                    0.18,
                    proton * smooth(t * 5.),
                );
            }
        }
        rows
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring_dwells_and_shaft_advances_without_reversing() {
        assert_eq!(ring_turn(0.25), 0.);
        assert_ne!(ring_turn(1.), shaft_turn(1.));
        for i in 1..1200 {
            let now = i as f32 / 100.;
            assert!(shaft_turn(now) >= shaft_turn(now - 0.01));
            assert!((shaft_turn(now) - ring_turn(now)).abs() < 0.034);
        }
    }
    #[test]
    fn three_staggered_sites_per_revolution() {
        for t in [0., 1., 4.5, 8., 11.9] {
            let mut states = [0, 1, 2].map(|i| phase(t, i) as usize);
            states.sort();
            assert_eq!(states, [0, 1, 2]);
        }
        assert_eq!(turn(PERIOD), turn(0.));
    }
}
