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
