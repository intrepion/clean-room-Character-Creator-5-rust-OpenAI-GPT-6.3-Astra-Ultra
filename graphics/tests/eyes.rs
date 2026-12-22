use engine::Character;
use graphics::{Preview, posed};

#[test]
fn both_corneas_face_forward_and_curve_away_at_the_limbus() {
    for size in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("eyes", size).unwrap();
        c.set("lid_tilt", -size).unwrap();
        let mesh = posed(&c, Preview::Rest);
        for side in [-1., 1.] {
            let sample = |offset: f32| {
                let distance = |v: &graphics::Vertex| {
                    let [x, y, _] = v.position;
                    (x * side - 0.0305 - offset).hypot(y - 1.6205)
                };
                mesh.vertices
                    .iter()
                    .filter(|v| v.material == 3.)
                    .min_by(|a, b| distance(a).total_cmp(&distance(b)))
                    .unwrap()
            };
            let center = sample(0.);
            assert!(
                center.normal[2] > 0.99,
                "pupil points off axis {:?}",
                center.normal
            );
            for edge in [-0.005, 0.005] {
                let limb = sample(edge);
                assert!(
                    center.position[2] - limb.position[2] > 0.00075,
                    "missing corneal bulge at {edge}"
                );
            }
        }
    }
}

#[test]
fn the_tear_duct_and_the_iris_have_distinct_pigments() {
    let mut c = Character::default();
    c.set("iris", 1).unwrap();
    let blue = posed(&c, Preview::Rest);
    c.set("iris", 3).unwrap();
    let brown = posed(&c, Preview::Rest);
    for side in [-1., 1.] {
        let mut ducts = 0;
        let mut iris = 0;
        for (a, b) in blue.vertices.iter().zip(&brown.vertices) {
            let x = a.position[0] * side;
            if a.material != 3. || x < 0. {
                continue;
            }
            assert_eq!(a.position, b.position);
            let [r, g, blue] = a.color;
            if x < 0.0185 && r > 1.45 * g && r > blue {
                assert_eq!(a.color, b.color);
                ducts += 1;
            }
            if (x - 0.0305).abs() < 0.006 && blue > r * 1.2 && b.color[0] > b.color[2] {
                iris += 1;
            }
        }
        assert!(ducts > 30, "no medial tear duct");
        assert!(iris > 100, "iris does not respond to its swatch");
    }
}

#[test]
fn eyelids_meet_the_globe_during_blinks_and_after_edits() {
    for extreme in [-100, 100] {
        let mut c = Character::default();
        for key in ["head", "spacing", "lid_tilt", "brow", "eyes", "asymmetry"] {
            c.set(key, extreme).unwrap();
        }
        for pose in [Preview::Rest, Preview::Blink] {
            let mesh = posed(&c, pose);
            let skin: std::collections::HashSet<_> = mesh
                .vertices
                .iter()
                .filter(|v| v.material.abs() < 0.5 && v.position[1] > 1.59)
                .map(|v| v.position.map(f32::to_bits))
                .collect();
            for side in [-1., 1.] {
                let contacts = mesh
                    .vertices
                    .iter()
                    .filter(|v| v.material == 3. && v.position[0] * side > 0.)
                    .filter(|v| skin.contains(&v.position.map(f32::to_bits)))
                    .count();
                assert!(contacts > 100, "{contacts} lid contacts for {pose:?}");
            }
        }
    }
}
