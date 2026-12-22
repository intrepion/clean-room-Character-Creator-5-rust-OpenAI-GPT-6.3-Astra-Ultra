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
