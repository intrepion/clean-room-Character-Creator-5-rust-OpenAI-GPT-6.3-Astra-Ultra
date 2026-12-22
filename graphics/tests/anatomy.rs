use engine::Character;
use graphics::{Preview, posed};

#[test]
fn upper_and_lower_lip_seal_along_a_single_contact_curve() {
    for (width, fullness, expression) in [
        (-80, -100, Preview::Rest),
        (0, 0, Preview::Rest),
        (100, 100, Preview::Smile),
    ] {
        let mut c = Character::default();
        c.set("mouth", width).unwrap();
        c.set("lips", fullness).unwrap();
        let mesh = posed(&c, expression);
        // The two halves must meet even when the corners lift. The outer
        // vermilion border and its centre are distinct except at the corners.
        let mut samples = mesh
            .vertices
            .iter()
            .filter(|v| v.material == 4. && v.position[0].abs() < 0.017)
            .map(|v| v.position.map(f32::to_bits))
            .collect::<Vec<_>>();
        samples.sort_unstable();
        let shared = samples.windows(2).filter(|p| p[0] == p[1]).count();
        assert!(shared >= 32, "{shared} joined lip samples");
    }
}

#[test]
fn nasal_wings_project_from_the_cheeks_above_each_nostril() {
    for (breadth, length) in [(0, 0), (100, 100), (-100, -100)] {
        let mut c = Character::default();
        c.set("nose", breadth).unwrap();
        c.set("nose_length", length).unwrap();
        let figure = graphics::model(&c);
        for side in [-1., 1.] {
            let width = 1. + breadth as f32 * 0.0025;
            let level = 1510. + 73. - length as f32 * 0.055;
            let forward = |at: f32| {
                figure
                    .vertices
                    .iter()
                    .filter_map(|v| {
                        let [x, y, z] = v.position.map(|x| x * 1000.);
                        (v.material.abs() < 0.5
                            && (x * side - at * width).abs() < 1.3
                            && (y - level).abs() < 1.3)
                            .then_some(z)
                    })
                    .reduce(f32::max)
                    .unwrap()
            };
            let relief = forward(14.) - forward(20.);
            assert!(
                forward(12.) > forward(9.),
                "missing groove between the nasal tip and wing"
            );
            assert!(relief > 9., "wing relief {relief} mm for breadth {breadth}");
        }
    }
}

#[test]
fn lips_roll_into_the_surrounding_tissue_before_the_chin() {
    let m = graphics::model(&Character::default());
    let at = |mm: f32| {
        m.vertices
            .iter()
            .filter(|v| {
                v.material == 0.
                    && v.position[0].abs() < 0.002
                    && (v.position[1] * 1000. - 1510. - mm).abs() < 1.
            })
            .map(|v| v.position[2] * 1000.)
            .reduce(f32::max)
            .unwrap()
    };
    assert!(
        at(40.) - at(33.) > 3.0,
        "lower lip {} mm and groove {} mm",
        at(40.),
        at(33.)
    );
    assert!(
        at(54.) - at(63.) > 1.5,
        "flat philtrum {} {}",
        at(54.),
        at(63.)
    );
}
