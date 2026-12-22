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

#[test]
fn successive_fittings_agree_with_a_fresh_character() {
    let mut cache = graphics::MeshCache::default();
    let mut c = Character::default();
    for (key, value, pose) in [
        ("jaw", 75, Preview::Rest),
        ("jaw", -70, Preview::Rest),
        ("head", 45, Preview::Blink),
        ("garment", 2, Preview::Greeting),
        ("shoulders", 72, Preview::Rest),
        ("age", 80, Preview::OpenArms),
        ("hair", 3, Preview::Smile),
        ("skin", 75, Preview::Rest),
        ("warmth", -46, Preview::Rest),
    ] {
        c.set(key, value).unwrap();
        let prepared = cache.posed(&c, pose);
        let independent = posed(&c, pose);
        assert!(
            prepared.indices == independent.indices,
            "index change after {key}"
        );
        assert!(
            bytemuck::cast_slice::<_, u8>(&prepared.vertices)
                == bytemuck::cast_slice::<_, u8>(&independent.vertices),
            "surface change after {key}"
        );
    }
}
