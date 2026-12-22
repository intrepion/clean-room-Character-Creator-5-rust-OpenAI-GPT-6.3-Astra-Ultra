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
