use engine::Character;
use graphics::{Preview, posed};

#[test]
fn raising_an_arm_keeps_every_thread_on_the_same_piece_of_cloth() {
    for style in 0..=2 {
        let mut c = Character::default();
        c.set("garment", style).unwrap();
        c.set("height", 162).unwrap();
        let rest = posed(&c, Preview::Rest);
        for pose in [Preview::OpenArms, Preview::Greeting] {
            let lifted = posed(&c, pose);
            assert_eq!(rest.vertices.len(), lifted.vertices.len());
            let mut moved = 0;
            for (a, b) in rest.vertices.iter().zip(&lifted.vertices) {
                if let Some(point) = a.fabric_coordinate() {
                    assert_eq!(Some(point), b.fabric_coordinate(), "{style} in {pose:?}");
                    if (a.position[1] - b.position[1]).abs() > 0.012 {
                        moved += 1;
                    }
                }
            }
            assert!(moved > 1000);
        }
    }
}
