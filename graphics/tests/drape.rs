use engine::Character;
use graphics::{Preview, posed};

#[test]
fn the_hem_follows_the_raised_sleeve_and_releases_on_the_lowered_side() {
    for garment in 0..=2 {
        let mut c = Character::default();
        c.set("garment", garment).unwrap();
        let rest = posed(&c, Preview::Rest);
        for pose in [Preview::Greeting, Preview::OpenArms] {
            let lifted = posed(&c, pose);
            assert_eq!(lifted.indices, rest.indices);
            for side in [-1., 1.] {
                let hem_lift = rest
                    .vertices
                    .iter()
                    .zip(&lifted.vertices)
                    .filter(|(v, _)| {
                        let [x, y, z] = v.position;
                        v.material == 1.
                            && x * side > 0.140
                            && z.abs() < 0.035
                            && (y - 0.983).abs() < 0.0005
                    })
                    .map(|(a, b)| b.position[1] - a.position[1])
                    .reduce(f32::max)
                    .unwrap();
                let range = if pose == Preview::Greeting && side > 0. {
                    -0.002..0.003
                } else {
                    0.009..0.027
                };
                assert!(
                    range.contains(&hem_lift),
                    "{pose:?} side {side} lifts {hem_lift} m"
                );
            }
        }
    }
}

#[test]
fn both_sides_of_each_armhole_lift_together_without_gaps() {
    let c = Character::default();
    let rest = posed(&c, Preview::Rest);
    for pose in [Preview::Greeting, Preview::OpenArms] {
        let raised = posed(&c, pose);
        let armpit = rest
            .vertices
            .iter()
            .zip(&raised.vertices)
            .filter(|(v, _)| {
                let [x, y, z] = v.position;
                v.material == 1.
                    && (-0.168..-0.145).contains(&x)
                    && (y - 1.279).abs() < 0.0001
                    && (z - 0.005).abs() < 0.001
            })
            .map(|(_, v)| glam::Vec3::from_array(v.position))
            .collect::<Vec<_>>();
        assert!(armpit.len() >= 3, "missing sleeve and panel boundaries");
        for p in &armpit {
            assert!(p.distance(armpit[0]) < 0.00005, "split seam {armpit:?}");
            assert!(
                (1.299..1.326).contains(&p.y) && p.x < -0.164,
                "{pose:?}, {p}"
            );
        }
    }
}

#[test]
fn the_deltoid_keeps_its_volume_as_the_sleeve_rotates_outwards() {
    let c = Character::default();
    let mesh = posed(&c, Preview::OpenArms);
    for side in [-1., 1.] {
        let samples = [
            0.151, 0.170, 0.19, 0.21, 0.23, 0.25, 0.27, 0.29, 0.31, 0.33, 0.35,
        ]
        .map(|at| {
            let mut low = f32::MAX;
            let mut high = f32::MIN;
            for v in &mesh.vertices {
                let [x, y, _] = v.position;
                if v.material == 1. && (x * side - at).abs() < 0.008 && y > 1.255 {
                    low = low.min(y);
                    high = high.max(y);
                }
            }
            (low, high)
        });
        for (low, high) in &samples[3..8] {
            assert!(high - low > 0.087, "pinched sleeve {samples:?}");
        }
        for span in samples.windows(2) {
            assert!(span[0].1 - span[1].1 < 0.014, "steep shoulder {samples:?}");
        }
    }
}

#[test]
fn the_jacket_front_draws_in_toward_the_placket_between_the_pockets() {
    let mut c = Character::default();
    let knit = posed(&c, Preview::Rest);
    c.set("garment", 2).unwrap();
    let jacket = posed(&c, Preview::Rest);
    // The stiffer tape redirects the front folds. Compare their inclination
    // over the soft panel, clear of the tape and the rolled pocket welts.
    for side in [-1., 1.] {
        let peak = knit
            .vertices
            .iter()
            .zip(&jacket.vertices)
            .filter(|(a, b)| {
                let [x, y, z] = a.position;
                a.material == 1.
                    && b.material == 1.
                    && (0.024..0.056).contains(&(x * side))
                    && (1.032..1.201).contains(&y)
                    && z > 0.060
                    && (a.position[1] - b.position[1]).abs() < 0.002
            })
            .map(|(a, b)| (a.normal[1] - b.normal[1]).abs())
            .reduce(f32::max)
            .unwrap();
        assert!(
            (0.17..0.7).contains(&peak),
            "side {side} jacket folds vary by {peak}"
        );
    }
}

#[test]
fn reaching_creates_opposed_tension_folds_on_the_loaded_chest_panel() {
    let c = Character::default();
    let rest = posed(&c, Preview::Rest);
    let reach = posed(&c, Preview::Greeting);
    for face in [-1., 1.] {
        let depth = rest
            .vertices
            .iter()
            .zip(&reach.vertices)
            .filter_map(|(a, b)| {
                let [x, y, z] = a.position;
                (a.material == 1.
                    && (-0.105..-0.05).contains(&x)
                    && (1.136..1.285).contains(&y)
                    && face * z > 0.054)
                    .then_some(face * (b.position[2] - z))
            });
        let peak = depth.clone().reduce(f32::max).unwrap();
        let trough = depth.reduce(f32::min).unwrap();
        assert!(
            peak > 0.003 && trough < -0.003 && peak - trough < 0.026,
            "normal travel, {trough} to {peak} m"
        );
    }
}

#[test]
fn the_ribbed_waist_gathers_the_knit_in_short_uneven_tucks() {
    let shirt = posed(&Character::default(), Preview::Rest);
    // Just above the elastic band, loose cloth should bunch across the
    // width. Compare the direction of the fold, clear of the side seams.
    for y in [1.036, 1.077] {
        let mut normals = shirt
            .vertices
            .iter()
            .filter(|v| {
                let [x, h, z] = v.position;
                v.material == 1. && x.abs() < 0.106 && z > 0.045 && (h - y).abs() < 0.0024
            })
            .map(|v| (v.position[0], v.normal[0]))
            .collect::<Vec<_>>();
        normals.sort_by(|a, b| a.0.total_cmp(&b.0));
        let tucks = normals
            .windows(3)
            .filter(|p| p[1].1 > p[0].1 && p[1].1 > p[2].1)
            .count();
        assert!((3..=9).contains(&tucks), "{tucks} gathers near {y}");
    }
}

#[test]
fn reaching_keeps_the_inside_elbow_free_of_reversed_sleeve_rows() {
    let c = Character::default();
    let flat = posed(&c, Preview::Rest);
    let bent = posed(&c, Preview::Greeting);
    let mut shortest = f32::MAX;
    // Follow longitudinal fabric edges in front of the elbow. They
    // compress, but the fabric above should still be further along
    // the bend toward the shoulder than the fabric below.
    let direction = glam::vec3(0.54, 0.40, -0.74);
    for tri in flat.indices.as_chunks::<3>().0 {
        for k in 0..3 {
            let [a, b] = [tri[k], tri[(k + 1) % 3]].map(|v| v as usize);
            let [x, y, z] = flat.vertices[a].position;
            let [u, h, _] = flat.vertices[b].position;
            if x < -0.207
                && z > 0.022
                && (1.048..1.087).contains(&y)
                && h - y > 0.005
                && (u - x).abs() < 0.003
            {
                let [p, q] = [a, b].map(|i| glam::Vec3::from_array(bent.vertices[i].position));
                shortest = shortest.min((q - p).dot(direction));
            }
        }
    }
    assert!(
        (0.0001..0.0035).contains(&shortest),
        "shortest edge {shortest} m"
    );
}

#[test]
fn the_bent_sleeve_has_space_for_the_elbow() {
    let c = Character::default();
    let flat = posed(&c, Preview::Rest);
    let bent = posed(&c, Preview::Greeting);
    // Measure across a single loop in the fold. The bend crosses the
    // body obliquely, so use the local forearm bisector as the normal.
    let radial = glam::vec3(0.585, 0.443, 0.68);
    let wall = flat
        .vertices
        .iter()
        .zip(&bent.vertices)
        .filter_map(|(a, b)| {
            let [x, y, _] = a.position;
            (a.material == 1. && x < -0.19 && (y - 1.070).abs() < 0.0035)
                .then_some(glam::Vec3::from_array(b.position).dot(radial))
        });
    let breadth = wall.clone().reduce(f32::max).unwrap() - wall.reduce(f32::min).unwrap();
    assert!((0.084..0.115).contains(&breadth), "bent width {breadth} m");
}

#[test]
fn drape_around_the_raglan_seam_differs_between_the_shoulders() {
    let garment = posed(&Character::default(), Preview::Rest);
    let sample = |side: f32, y: f32| {
        garment
            .vertices
            .iter()
            .filter_map(|v| {
                let [x, h, z] = v.position;
                (v.material == 1. && (x * side - 0.077).abs() < 0.009 && (h - y).abs() < 0.008)
                    .then_some(z)
            })
            .reduce(f32::max)
            .unwrap()
    };
    let shape = [1.322, 1.34, 1.36, 1.377, 1.391].map(|y| sample(-1., y) - sample(1., y));
    let range =
        shape.into_iter().reduce(f32::max).unwrap() - shape.into_iter().reduce(f32::min).unwrap();
    assert!(
        (0.0035..0.017).contains(&range),
        "differences across chest {shape:?}"
    );
}

#[test]
fn the_raised_raglan_stitching_continues_down_the_armhole() {
    let rest = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        let seam_samples = rest
            .vertices
            .iter()
            .filter(|v| {
                let [x, y, z] = v.position;
                v.material == 1.
                    && (0.102..0.162).contains(&(x * side))
                    && (1.307..1.328).contains(&y)
                    && z > 0.041
                    && v.color[1] < 0.25
            })
            .count();
        assert!(
            seam_samples >= 9,
            "{side}: only {seam_samples} dark stitches near the sleeve join"
        );
    }
}

#[test]
fn the_forearms_gather_in_short_folds_above_the_cuff() {
    let m = posed(&Character::default(), Preview::Rest);
    for side in [-1., 1.] {
        let edges = m
            .vertices
            .iter()
            .filter(|v| {
                let [x, y, z] = v.position;
                (0.259..0.285).contains(&(x * side)) && (0.932..0.988).contains(&y) && z > 0.045
            })
            .map(|v| v.normal[1]);
        let range = edges.clone().reduce(f32::max).unwrap() - edges.reduce(f32::min).unwrap();
        assert!((0.21..0.87).contains(&range), "forearm variation {range}");
    }
}

#[test]
fn shoulder_folds_leave_the_released_underarm_and_compress_over_the_lifted_arm() {
    let c = Character::default();
    let rest = posed(&c, Preview::Rest);
    let lifted = posed(&c, Preview::OpenArms);
    for side in [-1., 1.] {
        let fold_relief = rest
            .vertices
            .iter()
            .zip(&lifted.vertices)
            .filter_map(|(a, b)| {
                let [x, y, z] = a.position;
                (a.material == 1. && x * side > 0.183 && (1.245..1.385).contains(&y) && z > 0.010)
                    .then_some(b.position[2] - z)
            });
        let peak = fold_relief.clone().reduce(f32::max).unwrap();
        let trough = fold_relief.reduce(f32::min).unwrap();
        assert!(
            peak > 0.002 && trough < -0.002 && peak - trough < 0.018,
            "side {side}, relief {trough}..{peak}"
        );
    }
}
