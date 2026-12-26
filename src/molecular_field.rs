//! Narrow-band smooth union in molecule-local nanometers. The second plane
//! stores the closest original PDB serial independently of visual blending.
use glam::{Vec3, vec3};
use wasm_bindgen::prelude::*;

const SMOOTHING: f32 = 0.08;
const BAND: f32 = 0.4;
const HALF_WIDTH: f32 = 3.3;

#[wasm_bindgen]
pub fn molecular_field(atoms: &[f32], side: usize) -> Vec<u8> {
    bake(atoms, side, HALF_WIDTH, SMOOTHING)
}

pub(crate) fn bake(atoms: &[f32], side: usize, half_width: f32, smoothing: f32) -> Vec<u8> {
    assert!((32..=192).contains(&side) && atoms.len().is_multiple_of(8));
    let count = side.pow(3);
    let spacing = 2. * half_width / side as f32;
    let mut field = vec![BAND; count];
    let mut closest = vec![BAND; count];
    let mut packed = vec![0; count * 6];
    let (colors, serials) = packed.split_at_mut(count * 4);
    for atom in atoms.chunks_exact(8) {
        let center = Vec3::from_slice(atom);
        let radius = atom[3];
        let tint = Vec3::from_slice(&atom[4..]) * 255.;
        let serial = (atom[7] as u16).to_le_bytes();
        let index = |point: Vec3| {
            ((point + half_width) / spacing)
                .clamp(Vec3::ZERO, Vec3::splat((side - 1) as f32))
                .as_uvec3()
        };
        let low = index(center - radius - BAND);
        let high = index(center + radius + BAND);
        for z in low.z..=high.z {
            for y in low.y..=high.y {
                for x in low.x..=high.x {
                    let point = (vec3(x as f32, y as f32, z as f32) + 0.5) * spacing - half_width;
                    let distance = point.distance(center) - radius;
                    let i = (z as usize * side + y as usize) * side + x as usize;
                    if distance >= BAND || distance >= field[i] + smoothing {
                        continue;
                    }
                    if distance < closest[i] {
                        closest[i] = distance;
                        serials[i * 2..i * 2 + 2].copy_from_slice(&serial);
                    }
                    let weight = (0.5 + 0.5 * (field[i] - distance) / smoothing).clamp(0., 1.);
                    field[i] += weight * (distance - field[i] - smoothing * (1. - weight));
                    for channel in 0..3 {
                        let byte = &mut colors[4 * i + channel];
                        *byte =
                            (*byte as f32 + weight * (tint[channel] - *byte as f32)).round() as u8;
                    }
                }
            }
        }
    }
    for (texel, distance) in colors.chunks_exact_mut(4).zip(field) {
        texel[3] = ((distance + BAND) * (255. / (2. * BAND))).round() as u8;
    }
    packed
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smooth_seam_keeps_nearest_serial() {
        let atoms = [
            -0.16, 0., 0., 0.15, 1., 0., 0., 32., 0.16, 0., 0., 0.15, 0., 0., 1., 523.,
        ];
        let side = 65;
        let packed = molecular_field(&atoms, side);
        let middle = side.pow(3) / 2;
        assert!(packed[4 * middle + 3] < 128);
        assert!(packed[4 * middle] > 100 && packed[4 * middle + 2] > 100);
        let serial = |i: usize| {
            let offset = 4 * side.pow(3) + 2 * i;
            u16::from_le_bytes([packed[offset], packed[offset + 1]])
        };
        assert_eq!(serial(middle - 2), 32);
        assert_eq!(serial(middle + 2), 523);
        assert_eq!(packed[3], 255);
        assert_eq!(serial(0), 0);
    }
    #[test]
    fn isolated_radius_is_in_nanometers() {
        let data = molecular_field(&[0., 0., 0., 0.17, 1., 1., 1., 1.], 65);
        for x in 0..5 {
            let d = data[4 * (65usize.pow(3) / 2 + x) + 3] as f32 * 0.8 / 255. - 0.4;
            assert!((d - (x as f32 * 6.6 / 65. - 0.17)).abs() < 0.002);
        }
    }
}
