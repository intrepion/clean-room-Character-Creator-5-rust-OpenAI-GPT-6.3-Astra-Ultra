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
