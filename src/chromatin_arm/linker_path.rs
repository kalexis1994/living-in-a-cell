//! Local linker routing and parallel transport. All distances are in nm.
use super::{AtomBlock, Core, ThermalMotion, atom_blocks};
use crate::helix::{RISE, TWIST};
use glam::{Mat3, Quat, Vec3, vec3};
use std::{
    cell::RefCell,
    collections::{HashMap, VecDeque},
    f32::consts::TAU,
};

const SAMPLES: usize = 24;
pub(super) const MAX_PAIRS: usize = 320;
pub(super) const CORE_END: usize = 13607;

// Least-squares terminal sugar frames from tools/fit_linker_anchors.py.
// The x and z axes define the local template plane and helix direction.
pub(super) const EXIT: Vec3 = vec3(3.201199, 4.184278, -2.29664);
pub(super) const ENTRY: Vec3 = vec3(-2.41376, 5.005613, 1.309215);
pub(super) const CAP_SHIFTS: [Vec3; 2] = [
    vec3(-0.021198, 0.034579, -0.020057),
    vec3(-0.029165, -0.034742, 0.017973),
];

fn basis(x: Vec3, z: Vec3) -> Quat {
    let z = z.normalize();
    let y = z.cross(x).normalize();
    Quat::from_mat3(&Mat3::from_cols(y.cross(z), y, z)).normalize()
}
fn exit_frame() -> Quat {
    basis(
        vec3(-0.954544, -0.153783, 0.255337),
        vec3(-0.232714, 0.919771, -0.316015),
    )
}
fn entry_frame() -> Quat {
    basis(
        vec3(0.891004, -0.404685, -0.205773),
        vec3(-0.435364, -0.890147, -0.134526),
    )
}

#[derive(Clone, Copy)]
pub(super) struct Placement {
    pub origin: Vec3,
    pub rotation: Quat,
}

#[derive(Clone, Copy)]
struct Anchors {
    start: Placement,
    end: Placement,
}
impl Anchors {
    fn new(a: &Core, b: &Core) -> Self {
        Self {
            start: Placement {
                origin: a.exit,
                rotation: a.rotation * exit_frame(),
            },
            end: Placement {
                origin: a.next,
                rotation: b.rotation * entry_frame(),
            },
        }
    }
    fn curve(&self) -> [Vec3; SAMPLES + 1] {
        let start = self.start.origin + self.start.rotation * Vec3::Z * RISE;
        let end = self.end.origin - self.end.rotation * Vec3::Z * RISE;
        let handle = (start.distance(end) * 0.55 + 1.1).clamp(3.0, 7.2);
        let p = start + self.start.rotation * Vec3::Z * handle;
        let q = end - self.end.rotation * Vec3::Z * handle;
        std::array::from_fn(|i| {
            if i == 0 {
                return self.start.origin;
            }
            if i == SAMPLES {
                return self.end.origin;
            }
            let t = (i - 1) as f32 / (SAMPLES - 2) as f32;
            let s = 1. - t;
            start * s.powi(3) + 3. * t * s * (s * p + t * q) + end * t.powi(3)
        })
    }
}
struct Plan {
    contour_length: f32,
    points: [Vec3; SAMPLES + 1],
    pairs: usize,
    roll: f32,
    nearby: Vec<Obstacle>,
    dependencies: Vec<usize>,
    cached: Option<(u64, Guide)>,
}

#[derive(Clone, Copy)]
struct Obstacle {
    core: usize,
    local: Vec3,
    clearance: f32,
}
#[derive(Default)]
struct RouteCache {
    routes: HashMap<usize, Plan>,
    order: VecDeque<usize>,
}
#[derive(Clone, Copy)]
struct Guide {
    points: [Vec3; SAMPLES + 1],
    anchors: Anchors,
    pairs: usize,
    roll: f32,
}
pub(super) struct LinkerPaths {
    plans: RefCell<RouteCache>,
    cells: HashMap<[i32; 3], Vec<usize>>,
    envelope: Vec<(Vec3, f32)>,
    pub blocks: Vec<AtomBlock>,
    pub template: super::LinkerTemplate,
    pub junctions: [usize; 4],
    pub seed: super::WorldSeed,
    pub breathing: super::breathing::LoopBreathing,
}
fn cell(point: Vec3) -> [i32; 3] {
    (point / 24.).floor().as_ivec3().to_array()
}

fn relax(points: &mut [Vec3; SAMPLES + 1], obstacles: &[(Vec3, f32)], iterations: usize) {
    let target = *points;
    for _ in 0..iterations {
        let previous = *points;
        for i in 2..SAMPLES - 1 {
            let p = previous[i];
            let mut push = Vec3::ZERO;
            let mut count = 0.;
            for &(center, radius) in obstacles {
                let delta = p - center;
                let d = delta.length_squared();
                if d < radius * radius && d > 1e-9 {
                    push += delta * (radius / d.sqrt() - 1.);
                    count += ((radius - d.sqrt()) * 5.).min(1.);
                }
            }
            let smoothing = ((previous[i - 1] - target[i - 1]) + (previous[i + 1] - target[i + 1]))
                * 0.5
                - (p - target[i]);
            let free = ((i.min(SAMPLES - i) - 2) as f32 / 4.).min(1.);
            push *= free * free;
            points[i] =
                p + 0.72 * smoothing + 0.05 * (target[i] - p) + 0.22 * push / (1_f32.max(count));
        }
    }
}

fn arc_lengths(points: &[Vec3; SAMPLES + 1]) -> [f32; SAMPLES + 1] {
    let mut lengths = [0.; SAMPLES + 1];
    for i in 1..=SAMPLES {
        lengths[i] = lengths[i - 1] + points[i - 1].distance(points[i]);
    }
    lengths
}

// Return a minimum-twist frame at each step. The residual helical rotation
// is distributed over the interior steps, locking both terminal pairs.
fn transport(
    points: &[Vec3; SAMPLES + 1],
    anchors: &Anchors,
    pairs: usize,
    frames: &mut Vec<Placement>,
) -> f32 {
    let lengths = arc_lengths(points);
    let mut frame = anchors.start.rotation;
    let mut segment = 1;
    let mut direction = frame * Vec3::Z;
    let mut axes = [Vec3::ZERO; MAX_PAIRS];
    for (k, step_axis) in axes[..pairs].iter_mut().enumerate() {
        let distance = RISE + (lengths[SAMPLES] - 2. * RISE) * k as f32 / (pairs - 1) as f32;
        while segment < SAMPLES && lengths[segment] < distance {
            segment += 1;
        }
        let t =
            (distance - lengths[segment - 1]) / (lengths[segment] - lengths[segment - 1]).max(1e-6);
        let tangent = |i: usize| {
            (points[(i + 1).min(SAMPLES)] - points[i.saturating_sub(1)]).normalize_or_zero()
        };
        let (origin, axis) = if k == 0 {
            (anchors.start.origin + direction * RISE, direction)
        } else if k + 1 == pairs {
            let axis = anchors.end.rotation * Vec3::Z;
            (anchors.end.origin - axis * RISE, axis)
        } else {
            (
                points[segment - 1].lerp(points[segment], t),
                tangent(segment - 1)
                    .lerp(tangent(segment), t)
                    .try_normalize()
                    .unwrap_or(direction),
            )
        };
        *step_axis = axis;
        frames.push(Placement {
            origin,
            rotation: frame,
        });
    }
    // Smooth local curvature before transporting the axes. A sharp bend at
    // a single step otherwise opens the backbone on the outer strand.
    for _ in 0..5 {
        let mut previous = axes[0];
        for k in 1..pairs - 1 {
            let current = axes[k];
            axes[k] = (previous + 2. * current + axes[k + 1])
                .try_normalize()
                .unwrap_or(current);
            previous = current;
        }
    }
    for (f, &axis) in frames.iter_mut().zip(&axes) {
        frame = (Quat::from_rotation_arc(direction, axis) * frame).normalize();
        direction = axis;
        f.rotation = frame;
    }
    let end_x = anchors.end.rotation * Vec3::X;
    let angle = (frame * Vec3::Y)
        .dot(end_x)
        .atan2((frame * Vec3::X).dot(end_x));
    let target = (pairs + 1) as f32 * TWIST;
    angle + TAU * ((target - angle) / TAU).round() - target
}
// Low-frequency torsional and longitudinal modes driven by the same
// thermal clock as the anchors. Both fields vanish at both endpoints.
fn strain_modes(core: usize, time: f32, scale: f32) -> [f32; 4] {
    let mut rng = crate::morphology::Variation((core as u32).wrapping_mul(2654435761) ^ 17);
    let strength = scale * (time * 3.).min(1.);
    [4.6, 8.1, 6.3, 10.7].map(|rate| strength * (time * rate + rng.between(0., TAU)).sin())
}
impl LinkerPaths {
    pub fn new(
        cores: &[Core],
        atoms: &[f32],
        template: super::LinkerTemplate,
        wrapped: &[Vec3],
        pdb: &str,
        focus: usize,
        seed: super::WorldSeed,
    ) -> Result<Self, String> {
        let mut cells: HashMap<_, Vec<_>> = HashMap::new();
        for (i, c) in cores.iter().enumerate() {
            cells.entry(cell(c.center)).or_default().push(i);
        }
        let mut envelope = vec![(Vec3::ZERO, 4.5)];
        envelope.extend(wrapped.iter().step_by(3).map(|p| (*p, 2.25)));
        let mut junctions = [usize::MAX; 4];
        for (i, line) in pdb.lines().filter(|l| l.starts_with("ATOM  ")).enumerate() {
            let name = line[12..16].trim();
            let point = Vec3::from_slice(&atoms[i * 8..]);
            if name == "CA" && point.length() > 3. {
                envelope.push((point, 1.7));
            }
            let key = (&line[21..22], line[22..26].trim(), name);
            for (slot, terminal) in [
                ("I", "73", "O3'"),
                ("J", "-73", "O5'"),
                ("J", "73", "O3'"),
                ("I", "-73", "O5'"),
            ]
            .iter()
            .enumerate()
            {
                if key == *terminal {
                    junctions[slot] = i;
                }
            }
        }
        if junctions.contains(&usize::MAX) {
            return Err("Missing terminal DNA oxygen".into());
        }
        let mut first = CORE_END;
        let mut blocks = vec![];
        for &end in &template.ends {
            let block = atom_blocks(&atoms[first * 8..end * 8], first).remove(0);
            blocks.push(block);
            first = end;
        }
        Ok(Self {
            plans: RefCell::default(),
            cells,
            envelope,
            blocks,
            template,
            junctions,
            seed,
            breathing: super::breathing::LoopBreathing::new(super::breathing::Breathing::new(
                focus, atoms, wrapped, pdb, seed,
            )?),
        })
    }
    fn plan(&self, cores: &[Core], i: usize) -> Plan {
        let anchors = Anchors::new(&cores[i], &cores[i + 1]);
        let mut points = anchors.curve();
        let mid = points[SAMPLES / 2];
        let mut nearby = vec![];
        let mut obstacles = vec![];
        let [cx, cy, cz] = cell(mid);
        for x in cx - 1..=cx + 1 {
            for y in cy - 1..=cy + 1 {
                for z in cz - 1..=cz + 1 {
                    let Some(indices) = self.cells.get(&[x, y, z]) else {
                        continue;
                    };
                    for &j in indices {
                        let core = &cores[j];
                        if core.center.distance_squared(mid) > 24. * 24. {
                            continue;
                        }
                        for &(local, clearance) in &self.envelope {
                            let center = core.center + core.rotation * local;
                            if !points[2..SAMPLES - 1]
                                .iter()
                                .step_by(2)
                                .any(|p| p.distance_squared(center) < (clearance + 1.8).powi(2))
                            {
                                continue;
                            }
                            // Adjacent wrapped base pairs form the continuation itself.
                            if (i == j && center.distance(anchors.start.origin) < 2.6)
                                || (i + 1 == j && center.distance(anchors.end.origin) < 2.6)
                            {
                                continue;
                            }
                            obstacles.push((center, clearance));
                            nearby.push(Obstacle {
                                core: j,
                                local,
                                clearance,
                            });
                        }
                        if j != i && j + 1 < cores.len() {
                            for &point in
                                Anchors::new(core, &cores[j + 1]).curve().iter().step_by(2)
                            {
                                if points.iter().any(|p| p.distance_squared(point) < 3.5 * 3.5) {
                                    obstacles.push((point, 2.35));
                                    // Follow the closer anchor when a neighboring linker moves.
                                    let owner = if point.distance_squared(core.exit)
                                        < point.distance_squared(core.next)
                                    {
                                        j
                                    } else {
                                        j + 1
                                    };
                                    nearby.push(Obstacle {
                                        core: owner,
                                        local: cores[owner].rotation.conjugate()
                                            * (point - cores[owner].center),
                                        clearance: 2.35,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        relax(&mut points, &obstacles, 16);
        let length = arc_lengths(&points)[SAMPLES];
        let pairs = ((length / RISE).round() as usize)
            .saturating_sub(1)
            .clamp(5, MAX_PAIRS);
        let roll = transport(&points, &anchors, pairs, &mut Vec::with_capacity(pairs));
        nearby.retain(|o| {
            points.iter().any(|p| {
                p.distance_squared(cores[o.core].center + cores[o.core].rotation * o.local)
                    < (o.clearance + 0.9).powi(2)
            })
        });
        let mut dependencies = vec![i, i + 1];
        dependencies.extend(nearby.iter().map(|o| o.core));
        dependencies.sort_unstable();
        dependencies.dedup();
        Plan {
            contour_length: length,
            dependencies,
            cached: None,
            points,
            pairs,
            roll,
            nearby,
        }
    }
    pub fn advance_breathing(&mut self, seconds: f32) -> bool {
        let changed = self.breathing.selected_mut().advance(seconds);
        if changed
            && let Some(plan) = self
                .plans
                .get_mut()
                .routes
                .get_mut(&self.breathing.selected().core)
        {
            plan.cached = None;
        }
        changed
    }
    pub fn reset_motion(&self) {
        for plan in self.plans.borrow_mut().routes.values_mut() {
            plan.cached = None;
        }
    }
    fn guide(&self, cores: &[Core], motion: &ThermalMotion, i: usize) -> Guide {
        // Spatially adjacent links often have colliding indices in a folded
        // fiber. Keep complete routes by ID, with bounded FIFO eviction.
        let mut cache = self.plans.borrow_mut();
        if !cache.routes.contains_key(&i) {
            if cache.order.len() >= 1024
                && let Some(old) = cache.order.pop_front()
            {
                cache.routes.remove(&old);
            }
            cache.routes.insert(i, self.plan(cores, i));
            cache.order.push_back(i);
        }
        let plan = cache.routes.get_mut(&i).unwrap();
        // Each dependency clock only increases between resets. The sum
        // changes whenever either end or a nearby obstacle moves.
        let version = plan
            .dependencies
            .iter()
            .map(|&id| motion.ticks(id))
            .sum::<u64>();
        if let Some((previous, guide)) = plan.cached
            && previous == version
        {
            return guide;
        }
        let a = motion.pose(cores, i);
        let b = motion.pose(cores, i + 1);
        let mut anchors = Anchors::new(&a, &b);
        let left = a.rotation * cores[i].rotation.conjugate();
        let right = b.rotation * cores[i + 1].rotation.conjugate();
        let mut points = std::array::from_fn(|j| {
            let t = j as f32 / SAMPLES as f32;
            let p = plan.points[j];
            (a.exit + left * (p - cores[i].exit))
                .lerp(a.next + right * (p - cores[i].next), t * t * (3. - 2. * t))
        });
        if !plan.nearby.is_empty() {
            let obstacles: Vec<_> = plan
                .nearby
                .iter()
                .map(|o| {
                    let pose = motion.pose(cores, o.core);
                    (pose.center + pose.rotation * o.local, o.clearance)
                })
                .collect();
            relax(&mut points, &obstacles, 3);
        }
        if let Some((turn, origin)) = self.breathing.guide_pose(i) {
            let transform = a.rotation * turn * a.rotation.conjugate();
            anchors.start.origin = a.center + a.rotation * origin;
            anchors.start.rotation = transform * anchors.start.rotation;
            reshape(
                &mut points,
                &anchors,
                transform,
                a.exit,
                plan.contour_length,
            );
        }
        let guide = Guide {
            points,
            anchors,
            pairs: plan.pairs,
            roll: plan.roll,
        };
        plan.cached = Some((version, guide));
        guide
    }

    /// The fluid follows the same bent axis at every distance. Integrate
    /// optical mass along the arc without constructing atomic orientations.
    pub fn density_samples(
        &self,
        cores: &[Core],
        motion: &ThermalMotion,
        i: usize,
        mut emit: impl FnMut(Vec3, f32),
    ) {
        let guide = self.guide(cores, motion, i);
        let lengths = arc_lengths(&guide.points);
        let total = lengths[SAMPLES].max(1e-6);
        let atoms = self.template.ends[guide.pairs - 1] - CORE_END + 6;
        let mass = atoms as f32 / super::BLOCK_SIZE as f32;
        for j in (0..SAMPLES).step_by(2) {
            let weight = mass * (lengths[j + 2] - lengths[j]) / total;
            emit(guide.points[j + 1], weight);
        }
    }

    pub fn frames(&self, cores: &[Core], motion: &ThermalMotion, i: usize) -> Vec<Placement> {
        let plan = self.guide(cores, motion, i);
        let modes = strain_modes(
            i ^ self.seed.stream(0) as usize,
            motion.time(i),
            motion.thermal_scale,
        );
        place_frames(&plan, modes)
    }
    pub fn blocks_for(&self, count: usize) -> impl Iterator<Item = &AtomBlock> {
        self.blocks[..count - 2]
            .iter()
            .chain(&self.blocks[MAX_PAIRS..])
    }
}

/// Step twist after removing bending, and center-to-center rise. The atlas
/// contributes one additional helical step between adjacent placements.
pub(super) fn step_metrics(frames: &[Placement], step: usize) -> (f32, f32) {
    let a = frames[step];
    let b = frames[step + 1];
    let axis_a = a.rotation * Vec3::Z;
    let axis_b = b.rotation * Vec3::Z;
    let transport = Quat::from_rotation_arc(axis_a, axis_b) * a.rotation;
    let x = b.rotation * Vec3::X;
    let twist = TWIST
        + (transport * Vec3::Y)
            .dot(x)
            .atan2((transport * Vec3::X).dot(x));
    let rise = (a.origin + axis_a * (step as f32 * RISE))
        .distance(b.origin + axis_b * ((step + 1) as f32 * RISE));
    (twist.to_degrees(), rise)
}

// Preserve the pre-peel contour by adjusting the height of the existing arch.
// The first and last step are fixed in the two moving terminal frames.
fn reshape(
    points: &mut [Vec3; SAMPLES + 1],
    anchors: &Anchors,
    turn: Quat,
    old_exit: Vec3,
    length: f32,
) {
    let start = anchors.start.origin;
    let end = anchors.end.origin;
    let outward = (points[SAMPLES / 2] - old_exit.lerp(end, 0.5)).normalize_or_zero();
    let mut weights = [0.; SAMPLES + 1];
    for (j, p) in points.iter_mut().enumerate() {
        let t = j as f32 / SAMPLES as f32;
        *p = (start + turn * (*p - old_exit)).lerp(*p, t * t * (3. - 2. * t));
        weights[j] = (t * std::f32::consts::PI).sin().powi(2);
    }
    points[1] = start + anchors.start.rotation * Vec3::Z * RISE;
    points[SAMPLES - 1] = end - anchors.end.rotation * Vec3::Z * RISE;
    for j in [0, 1, SAMPLES - 1, SAMPLES] {
        weights[j] = 0.;
    }
    for _ in 0..8 {
        let mut derivative = 0.;
        let mut current = 0.;
        for j in 1..=SAMPLES {
            let delta = points[j] - points[j - 1];
            current += delta.length();
            derivative += delta.normalize_or_zero().dot(outward) * (weights[j] - weights[j - 1]);
        }
        if (current - length).abs() < 0.0001 || derivative.abs() < 0.001 {
            break;
        }
        let correction = ((length - current) / derivative).clamp(-1., 1.);
        for (point, weight) in points.iter_mut().zip(weights) {
            *point += outward * correction * weight;
        }
    }
}

#[test]
fn both_strands_follow_the_anchors_while_interior_twist_varies() {
    let mut arm = super::ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let atom = |i: usize| Vec3::from_slice(&arm.atoms[8 * i..]);
    let links = &arm.linkers;
    let mut worst = 0_f32;
    let mut twist_change = 0_f32;
    let mut rise_change = 0_f32;
    for offset in [-90, 0, 1, 2, -2] {
        let i = (arm.focus as i32 + offset) as usize;
        let count = links.frames(&arm.cores, &arm.motion, i).len() - 2;
        for _ in 0..30 {
            arm.motion
                .advance(&arm.cores, arm.cores[i].exit, 1. / 30., 310., None);
            let f = links.frames(&arm.cores, &arm.motion, i);
            assert_eq!(f.len(), count + 2);
            let a = arm.motion.pose(&arm.cores, i);
            let b = arm.motion.pose(&arm.cores, i + 1);
            let [o3a, o5a, o3b, o5b] = links.junctions;
            let point = |k: usize, id| f[k].origin + f[k].rotation * atom(id);
            let left = point(count, links.template.caps[0]);
            let right = point(count + 1, links.template.caps[1]);
            let start = links.template.backbone[0];
            let end = links.template.backbone[count - 1];
            for (oxygen, phosphate) in [
                (a.center + a.rotation * atom(o3a), point(0, start[0])),
                (a.center + a.rotation * atom(o5a), left),
                (point(0, start[3]), left),
                (b.center + b.rotation * atom(o3b), point(count - 1, end[2])),
                (b.center + b.rotation * atom(o5b), right),
                (point(count - 1, end[1]), right),
            ] {
                worst = worst.max((oxygen.distance(phosphate) - 0.16).abs());
            }
            arm.motion.thermal_scale = 0.;
            let rigid = links.frames(&arm.cores, &arm.motion, i);
            let mut sum = 0.;
            for k in 0..count - 1 {
                let (twist, rise) = step_metrics(&f, k);
                let (baseline, spacing) = step_metrics(&rigid, k);
                assert!(twist.is_finite() && rise.is_finite());
                sum += twist - baseline;
                twist_change = twist_change.max((twist - baseline).abs());
                rise_change = rise_change.max((rise - spacing).abs());
            }
            assert!(sum.abs() < 0.005);
        }
    }
    println!(
        "Maximum P-O error {worst:.6} nm, local twist fluctuation {twist_change:.2} deg, rise fluctuation {rise_change:.4} nm"
    );
    assert!(worst < 0.0003 && twist_change > 1. && rise_change > 0.005);
}

#[test]
fn peeling_preserves_contour_identity_and_reversible_contacts() {
    let mut arm = super::ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let mut world = crate::Explorer::new();
    arm.locate_linker(&mut world, 0);
    let i = arm.focus;
    let initial = arm.linkers.guide(&arm.cores, &arm.motion, i);
    let length = arc_lengths(&initial.points)[SAMPLES];
    let mut worst = 0f32;
    let mut separation = 0f32;
    let catalog = arm.template();
    let original = arm.breathing_metrics(&world);
    for target in [10, 30, 15, 0] {
        arm.set_unwrapping(target);
        for _ in 0..90 {
            arm.advance_unwrapping(&world, 0.05, false);
            let guide = arm.linkers.guide(&arm.cores, &arm.motion, i);
            assert_eq!(guide.pairs, initial.pairs);
            worst = worst.max((arc_lengths(&guide.points)[SAMPLES] - length).abs());
            let frames = arm.linkers.frames(&arm.cores, &arm.motion, i);
            let left = arm.linkers.junctions[0];
            let right = arm.linkers.template.backbone[0][0];
            let o = arm.cores[i].center
                + arm.cores[i].rotation
                    * (Vec3::from_slice(&catalog[8 * left..])
                        + arm.linkers.breathing.selected().offsets[left]);
            let p = frames[0].origin + frames[0].rotation * Vec3::from_slice(&catalog[8 * right..]);
            separation = separation.max((o.distance(p) - 0.16).abs());
        }
        let metrics = arm.breathing_metrics(&world);
        println!("{target} {metrics:?} contour {worst} bond {separation}");
        assert!(!arm.linkers.breathing.selected().moving);
        if target == 30 {
            assert!(metrics[0] > 1. && metrics[1] < original[1]);
            arm.focus(&mut world, false);
            arm.set_unwrapping(0);
            assert!(!arm.advance_unwrapping(&world, 0.1, false));
            assert_eq!(metrics[0], arm.breathing_metrics(&world)[0]);
            arm.locate_linker(&mut world, 0);
        }
    }
    assert!(worst < 0.001 && separation < 0.0003);
    assert_eq!(original, arm.breathing_metrics(&world));
    assert_eq!(catalog, arm.template());
}

#[test]
fn thermal_release_preserves_linker_endpoints_and_pair_count() {
    let mut arm = super::ChromatinArm::new(include_str!("../../web/structures/1KX5.pdb")).unwrap();
    let i = arm.focus;
    let eye = arm.cores[i].exit;
    let references: Vec<_> = (i - 3..=i + 3)
        .map(|index| {
            let guide = arm.linkers.guide(&arm.cores, &arm.motion, index);
            (index, guide.pairs, arc_lengths(&guide.points)[SAMPLES])
        })
        .collect();
    arm.set_spontaneous(true);
    let mut drift = 0f32;
    for _ in 0..100 {
        arm.motion.advance(
            &arm.cores,
            eye,
            0.05,
            310.,
            Some(&mut arm.linkers.breathing),
        );
        for &(i, pairs, length) in &references {
            let guide = arm.linkers.guide(&arm.cores, &arm.motion, i);
            let core = arm.motion.pose(&arm.cores, i);
            let anchor = core.center + core.rotation * arm.linkers.breathing.get(i).unwrap().exit();
            assert_eq!(guide.pairs, pairs);
            assert!(guide.points[0].distance(anchor) < 0.001);
            assert!(guide.points[SAMPLES].distance(core.next) < 0.001);
            drift = drift.max((arc_lengths(&guide.points)[SAMPLES] - length).abs());
        }
    }
    println!("Maximum thermal contour error {drift} nm");
    assert!(drift < 0.001);
}

// Local, static guides share terminal frames and the same 1KX5 atlas with
// the thermal inspector. They never query a remote chromosome or its poses.
pub(super) fn local_linker(a: &Core, b: &Core) -> Vec<Placement> {
    let anchors = Anchors::new(a, b);
    let points = anchors.curve();
    let pairs = ((arc_lengths(&points)[SAMPLES] / RISE).round() as usize)
        .saturating_sub(1)
        .clamp(5, MAX_PAIRS);
    place_frames(
        &Guide {
            points,
            anchors,
            pairs,
            roll: 0.,
        },
        [0.; 4],
    )
}

fn place_frames(plan: &Guide, modes: [f32; 4]) -> Vec<Placement> {
    let mut frames = Vec::with_capacity(plan.pairs + 2);
    let correction = transport(&plan.points, &plan.anchors, plan.pairs, &mut frames);
    let roll = correction + TAU * ((plan.roll - correction) / TAU).round();
    finish_frames(plan, modes, frames, roll)
}
fn finish_frames(
    plan: &Guide,
    modes: [f32; 4],
    mut frames: Vec<Placement>,
    roll: f32,
) -> Vec<Placement> {
    for (k, f) in frames.iter_mut().enumerate() {
        let t = k as f32 / (plan.pairs - 1) as f32;
        let (sine, cosine) = (t * std::f32::consts::PI).sin_cos();
        let wave = sine * (4. * cosine * cosine - 1.);
        let antisymmetric = 2. * sine * cosine;
        let torsion =
            0.22 * sine * modes[0] + 0.085 * wave * modes[1] + 0.11 * antisymmetric * modes[2];
        let stretch =
            0.055 * sine * modes[2] + 0.020 * wave * modes[3] - 0.03 * antisymmetric * modes[0];
        f.origin += f.rotation * Vec3::Z * stretch;
        // The atlas already includes k steps of twist and rise.
        f.rotation *= Quat::from_rotation_z(TWIST + roll * t + torsion);
        f.origin -= f.rotation * Vec3::Z * (RISE * k as f32);
    }
    frames.extend([plan.anchors.start, plan.anchors.end]);
    frames
}

// A sliding DNA contact splits a linker into a reservoir and the arm inside
// the loop. Keep both terminal frames and the integer pair count throughout.
pub(super) struct SlidingLink {
    pub bow: Vec3,
    pub gate: Vec3,
    pub up: Vec3,
    pub incoming: bool,
    pub pairs: usize,
    pub roll: f32,
}

impl SlidingLink {
    fn curve(&self, anchors: Anchors, slack: f32) -> [Vec3; SAMPLES + 1] {
        let start = anchors.start.origin + anchors.start.rotation * Vec3::Z * RISE;
        let end = anchors.end.origin - anchors.end.rotation * Vec3::Z * RISE;
        let axis = if self.incoming { self.up } else { -self.up };
        let split = if self.incoming { 14 } else { 10 };
        let mut points = [Vec3::ZERO; SAMPLES + 1];
        points[0] = anchors.start.origin;
        points[SAMPLES] = anchors.end.origin;
        for (i, point) in points.iter_mut().enumerate().take(SAMPLES).skip(1) {
            let before = i <= split;
            let (a, b, enter, leave, t) = if before {
                (
                    start,
                    self.gate,
                    anchors.start.rotation * Vec3::Z,
                    axis,
                    (i - 1) as f32 / (split - 1) as f32,
                )
            } else {
                (
                    self.gate,
                    end,
                    axis,
                    anchors.end.rotation * Vec3::Z,
                    (i - split) as f32 / (SAMPLES - 1 - split) as f32,
                )
            };
            let handle = (a.distance(b) * 0.38).clamp(1., 4.5);
            let s = 1. - t;
            *point = a * s.powi(3)
                + (a + enter * handle) * (3. * s * s * t)
                + (b - leave * handle) * (3. * s * t * t)
                + b * t.powi(3);
            let envelope = 16. * s * s * t * t;
            if before == self.incoming {
                *point -= self.up * (envelope * slack);
            } else {
                *point += self.bow * envelope;
            }
        }
        points
    }

    pub fn prepare(gate: Vec3, up: Vec3, incoming: bool, a: &Core, b: &Core) -> Self {
        let mut link = Self {
            bow: Vec3::ZERO,
            gate,
            up,
            incoming,
            pairs: 0,
            roll: 0.,
        };
        let anchors = Anchors::new(a, b);
        let length = arc_lengths(&link.curve(anchors, 0.))[SAMPLES];
        link.pairs = (length / RISE).ceil() as usize + 2;
        assert!(link.pairs <= MAX_PAIRS);
        link
    }

    pub fn frames(&mut self, a: &Core, b: &Core) -> (Vec<Placement>, f32) {
        let anchors = Anchors::new(a, b);
        let target = (self.pairs + 1) as f32 * RISE;
        let (mut lo, mut hi) = (0., 20.);
        for _ in 0..14 {
            let mid = 0.5 * (lo + hi);
            if arc_lengths(&self.curve(anchors, mid))[SAMPLES] < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let points = self.curve(anchors, (lo + hi) * 0.5);
        let lengths = arc_lengths(&points);
        let inside = if self.incoming {
            lengths[SAMPLES] - lengths[14]
        } else {
            lengths[10]
        };
        let mut frames = Vec::with_capacity(self.pairs + 2);
        let correction = transport(&points, &anchors, self.pairs, &mut frames);
        self.roll = correction + TAU * ((self.roll - correction) / TAU).round();
        let guide = Guide {
            points,
            anchors,
            pairs: self.pairs,
            roll: self.roll,
        };
        (finish_frames(&guide, [0.; 4], frames, self.roll), inside)
    }
}
