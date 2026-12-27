//! Static chromatin density on a world-aligned 4 nm grid. Adjacent windows
//! only evaluate incoming slabs and retain the previous interior byte-for-byte.
use glam::{IVec3, Vec3, ivec3};

#[derive(Default)]
pub(super) struct OpticalWindow {
    pub center: Vec3,
    pub data: Vec<u8>,
}

impl OpticalWindow {
    pub fn covers(&self, center: Vec3, point: Vec3, radius: f32) -> bool {
        if self.data.is_empty() {
            return false;
        }
        let direction = (center - self.center).signum();
        let distance = Vec3::select(
            center.cmpeq(self.center),
            Vec3::ZERO,
            (point - self.center) * direction,
        );
        distance.max_element() < 256. - radius
    }

    pub fn restore_overlap(&self, center: Vec3, data: &mut Vec<u8>) {
        let shift = (center - self.center) * 0.25;
        if self.data.is_empty() || shift.abs().max_element() >= 128. {
            return;
        }
        let delta = shift.as_ivec3();
        let low = (-delta).max(IVec3::ZERO);
        let high = (IVec3::splat(128) - delta).min(IVec3::splat(128));
        let offset = |p: IVec3| (2 * (p.x + 128 * (p.y + 128 * p.z))) as usize;
        let width = 2 * (high.x - low.x) as usize;
        data.resize(2 * 128 * 128 * 128, 0);
        for z in low.z..high.z {
            for y in low.y..high.y {
                let row = ivec3(low.x, y, z);
                let start = offset(row);
                let old = offset(row + delta);
                data[start..start + width].copy_from_slice(&self.data[old..old + width]);
            }
        }
    }
}

pub(super) fn deposit_density(
    volume: &mut Vec<u8>,
    point: Vec3,
    origin: IVec3,
    weight: f32,
    tint: f32,
) {
    let position = point * 0.25 - Vec3::splat(0.5);
    let cell = position.floor();
    let base = cell.as_ivec3() - origin;
    if base.min_element() < -1 || base.max_element() > 127 {
        return;
    }
    if volume.is_empty() {
        volume.resize(2 * 128 * 128 * 128, 0u8);
    }
    let t = position - cell;
    let boundary = base.min_element() < 0 || base.max_element() > 126;
    let start = base.x + 128 * (base.y + 128 * base.z);
    for (dz, wz) in [1. - t.z, t.z].into_iter().enumerate() {
        for (dy, wy) in [1. - t.y, t.y].into_iter().enumerate() {
            for (dx, wx) in [1. - t.x, t.x].into_iter().enumerate() {
                if boundary {
                    let voxel = base + ivec3(dx as i32, dy as i32, dz as i32);
                    if voxel.min_element() < 0 || voxel.max_element() > 127 {
                        continue;
                    }
                }
                let offset = 2 * (start + (dx + 128 * (dy + 128 * dz)) as i32) as usize;
                let mass = (weight * wx * wy * wz).round() as u8;
                let warm = (mass as f32 * tint).round() as u8;
                volume[offset] = volume[offset].saturating_add(mass - warm);
                volume[offset + 1] = volume[offset + 1].saturating_add(warm);
            }
        }
    }
}
