use super::*;

#[test]
fn embedded_structures_retain_their_source_geometry() {
    let protein = templates::glycophorin();
    assert_eq!(protein.len(), 570);
    assert_eq!(protein[0].record[6..11].trim(), "30");
    assert!(protein.iter().any(|site| site.position.z < -2.));
    assert!(protein.iter().any(|site| site.position.z > 2.));
    assert_eq!(
        protein
            .iter()
            .filter(|site| site.element == Element::Sulfur)
            .count(),
        2
    );
    let sterol = templates::cholesterol();
    assert_eq!(sterol.len(), 28);
    assert_eq!(
        sterol
            .iter()
            .filter(|site| site.element == Element::Carbon)
            .count(),
        27
    );
    assert_eq!(sterol.last().unwrap().position.z, 1.97);
    assert!(sterol.iter().all(|site| site.position.z > 0.2));
}

#[test]
fn moving_lipids_clear_both_protein_faces_and_sterols() {
    check_face_contacts(TestSurface::Cell);
}

#[test]
fn measured_patch_protein_and_sterol_contacts() {
    check_face_contacts(TestSurface::HeLa);
}

#[test]
fn endosome_face_contacts() {
    check_face_contacts(TestSurface::Endosome);
}
fn check_face_contacts(surface: TestSurface) {
    for seed in [17, 42, 314159, 742470] {
        let (mut patch, camera) = surface.prepare(seed);
        let focus = camera.camera.pivot;
        let mut minimum_protein = f32::MAX;
        let mut minimum_sterol = f32::MAX;
        for time in [0., 0.25, 0.5, 1., 2., 3., 8., 12.] {
            let rows = patch.particles(&camera, time, 1.6, 2.1);
            for species in [0., 1., 2., 3.] {
                assert!(rows.chunks_exact(7).any(|s| s[6] == species));
            }
            let protein = patch
                .proteins
                .copies
                .iter()
                .find(|p| p.center.distance(focus) < 2.)
                .unwrap();
            let nearby: Vec<_> = patch
                .motion
                .lipids
                .iter()
                .filter(|l| l.center.distance(focus) < 4.)
                .collect();
            let mut sterols = Vec::new();
            let mut phospholipids = Vec::new();
            for lipid in nearby {
                let mut atoms = Vec::new();
                if lipid.cholesterol {
                    let (center, rotation) = lipid.sterol_frame(time);
                    for site in &patch.sterol {
                        atoms.push((center + rotation * site.position, site.element.radius_nm()));
                    }
                } else {
                    lipid.atoms(time, |_, _, e, p| atoms.push((p, e.radius_nm())));
                }
                if lipid.center.distance(protein.center) < 3. {
                    for &(position, radius) in &atoms {
                        let local = protein.orientation.transpose() * (position - protein.center);
                        for site in &patch.proteins.sites {
                            minimum_protein = minimum_protein.min(
                                local.distance(site.position) - radius - site.element.radius_nm(),
                            );
                        }
                    }
                }
                if lipid.cholesterol {
                    sterols.push((lipid.center, atoms));
                } else {
                    phospholipids.push((lipid.center, atoms));
                }
            }
            for (a, first) in &phospholipids {
                for (b, second) in &sterols {
                    if a.distance_squared(*b) > 1.21 {
                        continue;
                    }
                    for &(p, r) in first {
                        for &(q, s) in second {
                            minimum_sterol = minimum_sterol.min(p.distance(q) - r - s);
                        }
                    }
                }
            }
        }
        eprintln!("Seed {seed}: protein gap {minimum_protein}, sterol gap {minimum_sterol}");
        assert!(minimum_protein >= 0. && minimum_sterol >= 0.);
    }
}
