use engine::Character;
use graphics::model;

#[test]
fn cloth_slopes_from_the_trapezius_into_the_sleeve_without_a_second_hump() {
    for style in 0..=2 {
        let mut c = Character::default();
        c.set("garment", style).unwrap();
        let mesh = model(&c);
        let shoulder = |at: f32| {
            mesh.vertices
                .iter()
                .filter(|v| v.material == 1. && (v.position[0] - at).abs() < 0.005)
                .map(|v| v.position[1])
                .reduce(f32::max)
                .unwrap()
        };
        // A soft garment drops continuously across the ridge between
        // the collar bone and the outside of the deltoid.
        let slope = shoulder(0.130) - shoulder(0.170);
        assert!(
            (0.009..0.025).contains(&slope),
            "style {style} shoulder drop {slope} m"
        );
    }
}

#[test]
fn fabric_hangs_in_uneven_diagonal_folds_between_the_chest_and_hem() {
    for style in 0..=2 {
        let mut c = Character::default();
        c.set("garment", style).unwrap();
        let mesh = model(&c);
        let near = |x: f32, y: f32| {
            mesh.vertices
                .iter()
                .filter(|v| v.material == 1. && v.position[2] > 0.)
                .min_by(|a, b| {
                    let d = |[a, b, _]: [f32; 3]| (x - a).powi(2) + (y - b).powi(2);
                    d(a.position).total_cmp(&d(b.position))
                })
                .unwrap()
                .position[2]
        };
        // Cloth tension should not produce identical wrinkle ridges on
        // both sides. Keep the jacket placket and the hem out of the sample.
        let samples = [1.165, 1.183, 1.202, 1.226, 1.249, 1.27];
        let contrast = samples.map(|y| near(0.082, y) - near(-0.082, y));
        let peak = contrast.iter().copied().reduce(f32::max).unwrap();
        let trough = contrast.iter().copied().reduce(f32::min).unwrap();
        assert!(
            (0.004..0.021).contains(&(peak - trough)),
            "style {style} drape depth {contrast:?}"
        );
    }
}

#[test]
fn knit_binding_stands_proud_of_the_skin_at_the_base_of_the_throat() {
    for garment in [0, 1] {
        for neck in [-100, 0, 100] {
            let mut c = Character::default();
            c.set("garment", garment).unwrap();
            c.set("neck", neck).unwrap();
            let mesh = model(&c);
            let rim = mesh
                .vertices
                .iter()
                .filter(|v| v.material == 1. && v.position[0].abs() < 0.002 && v.position[2] > 0.)
                .map(|v| v.position)
                .max_by(|a, b| a[1].total_cmp(&b[1]))
                .unwrap();
            let skin = mesh
                .vertices
                .iter()
                .filter(|v| {
                    v.material == 0.
                        && v.position[0].abs() < 0.002
                        && (v.position[1] - rim[1]).abs() < 0.002
                })
                .map(|v| v.position[2])
                .reduce(f32::max)
                .unwrap();
            let gap = rim[2] - skin;
            assert!(
                (0.003..0.013).contains(&gap),
                "garment {garment} neck {neck} rim offset {gap}"
            );
        }
    }
}

#[test]
fn jacket_pockets_have_two_raised_welts_seated_on_the_front_panels() {
    // A pocket should remain tangible under clay light. Probe its top
    // edge where a short return produces a second layer of fabric.
    for size in [-85, 0, 85] {
        let mut c = Character::default();
        c.set("garment", 2).unwrap();
        c.set("waist", size).unwrap();
        c.set("legs", size).unwrap();
        let mesh = model(&c);
        for side in [-1., 1.] {
            let y = 1.102 + size as f32 * 0.00058;
            let welt = mesh
                .vertices
                .iter()
                .filter(|v| {
                    let [x, h, z] = v.position;
                    (0.050..0.132).contains(&(x * side))
                        && (h - y).abs() < 0.068
                        && z > 0.03
                        && v.material == 1.
                })
                .filter(|v| v.normal[2] < -0.15)
                .count();
            assert!(
                welt > 10,
                "missing pocket return at size {size}, side {side}"
            );
        }
    }
}

#[test]
fn jacket_pull_has_a_clear_opening_between_the_two_metal_edges() {
    let mut character = Character::default();
    character.set("garment", 2).unwrap();
    let mesh = model(&character);
    let mut left = 0;
    let mut right = 0;
    let mut obstruction = 0;
    for v in mesh.vertices {
        let [x, y, z] = v.position;
        if v.material == 1.
            && (1.425..1.435).contains(&y)
            && x.abs() < 0.01
            && z > 0.07
            && v.color[0] > 0.62
        {
            if x < -0.002 {
                left += 1;
            } else if x > 0.002 {
                right += 1;
            } else {
                obstruction += 1;
            }
        }
    }
    assert!(
        left > 3 && right > 3 && obstruction == 0,
        "metal to the left {left}, right {right}, at the centre {obstruction}"
    );
}

#[test]
fn topstitching_leaves_a_narrow_shadow_below_each_collarbone() {
    for style in 0..=2 {
        let mut c = Character::default();
        c.set("garment", style).unwrap();
        let m = model(&c);
        for side in [-1., 1.] {
            let mut contrast = vec![];
            for v in &m.vertices {
                let [x, y, z] = v.position;
                if v.material == 1.
                    && (0.04..0.114).contains(&(side * x))
                    && (1.365..1.393).contains(&y)
                    && z > 0.04
                {
                    contrast.push(v.color[1]);
                }
            }
            let hi = contrast.iter().copied().reduce(f32::max).unwrap();
            let lo = contrast.iter().copied().reduce(f32::min).unwrap();
            assert!(
                lo < 0.73 * hi,
                "style {style}, side {side}, from {lo} to {hi}"
            );
        }
    }
}

#[test]
fn the_cuff_and_sleeve_join_in_one_layer_at_the_wrist() {
    let mesh = model(&Character::default());
    for side in [-1., 1.] {
        let x = 0.2983 * side;
        let y = 0.8329;
        let crossing = mesh
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .filter(|tri| {
                let [a, b, c] = [0, 1, 2].map(|k| mesh.vertices[tri[k] as usize]);
                let edge = |a: graphics::Vertex, b: graphics::Vertex| {
                    let [ax, ay, _] = a.position;
                    let [bx, by, _] = b.position;
                    (x - ax) * (by - ay) - (y - ay) * (bx - ax)
                };
                let [p, q, r] = [edge(a, b), edge(b, c), edge(c, a)];
                a.material == 1. && p * q > 0. && q * r > 0.
            })
            .count();
        assert_eq!(crossing, 2, "cuff has overlapping shells on side {side}");
    }
}

#[test]
fn compression_folds_follow_each_elbow_independently() {
    let m = model(&Character::default());
    let front = |side: f32, y: f32| {
        m.vertices
            .iter()
            .filter(|v| {
                let [x, h, _] = v.position;
                (side * x - 0.246).abs() < 0.012 && (h - y).abs() < 0.005
            })
            .map(|v| v.position[2])
            .reduce(f32::max)
            .unwrap()
    };
    let offsets = [1.042, 1.064, 1.077, 1.090, 1.107].map(|y| (front(-1., y) - front(1., y)).abs());
    let peak = offsets.into_iter().reduce(f32::max).unwrap();
    assert!(
        (0.003..0.014).contains(&peak),
        "compression depth {offsets:?}"
    );
}

#[test]
fn trouser_pocket_stitching_runs_from_the_side_towards_the_waist() {
    for length in [-70, 0, 70] {
        let mut c = Character::default();
        c.set("legs", length).unwrap();
        let mesh = model(&c);
        for side in [-1., 1.] {
            let seam = |at: f32| {
                mesh.vertices
                    .iter()
                    .filter(|v| {
                        let [x, y, z] = v.position;
                        let dy = y - (at + length as f32 * 0.00058);
                        // Warm thread against darker blue cloth.
                        v.material == 1.
                            && (x * side) > 0.07
                            && (x * side) < 0.175
                            && dy.abs() < 0.013
                            && z > 0.015
                            && v.color[0] > v.color[2]
                    })
                    .map(|v| side * v.position[0])
                    .reduce(f32::max)
            };
            let high = seam(0.957).expect("pocket ends under waistband");
            let low = seam(0.890).expect("pocket meets the side panel");
            assert!(
                (0.011..0.051).contains(&(low - high)),
                "stitching shifted {}",
                low - high
            );
        }
    }
}

#[test]
fn the_back_hem_covers_the_boot_without_exposing_the_heel_counter() {
    for leg in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("legs", leg).unwrap();
        let mesh = model(&c);
        for side in [-1., 1.] {
            for y in [0.082, 0.089, 0.096, 0.104] {
                let back = |denim: bool| {
                    mesh.vertices
                        .iter()
                        .filter(|v| {
                            let [x, h, _] = v.position;
                            (side * x - 0.087).abs() < 0.018
                                && (h - y).abs() < 0.005
                                && (v.color[2] > v.color[0]) == denim
                        })
                        .map(|v| v.position[2])
                        .reduce(f32::min)
                        .unwrap()
                };
                assert!(
                    back(true) < back(false) - 0.002,
                    "leg {leg}, y {y}, hem {} boot {}",
                    back(true),
                    back(false)
                );
            }
        }
    }
}

#[test]
fn trouser_legs_bunch_separately_at_the_thigh_knee_and_ankle() {
    let mesh = model(&Character::default());
    for y in [0.159, 0.478, 0.776] {
        let front = |side: f32, h: f32| {
            mesh.vertices
                .iter()
                .filter(|v| {
                    let [x, b, _] = v.position;
                    (side * x - 0.084).abs() < 0.019 && (b - h).abs() < 0.006
                })
                .map(|v| v.position[2])
                .reduce(f32::max)
                .unwrap()
        };
        let delta = (-4..=4)
            .map(|k| {
                let h = y + k as f32 * 0.009;
                (front(1., h) - front(-1., h)).abs()
            })
            .reduce(f32::max)
            .unwrap();
        assert!(
            (0.002..0.015).contains(&delta),
            "at height {y}, cloth difference {delta}"
        );
    }
}
