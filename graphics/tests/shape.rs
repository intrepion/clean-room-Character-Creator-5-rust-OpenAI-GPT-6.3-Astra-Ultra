use engine::Character;
use graphics::model;

#[test]
fn clothed_figure_stands_on_the_floor_at_the_requested_height() {
    let mut character = Character::default();
    character.set("height", 191).unwrap();
    let mesh = model(&character);
    let mut low = f32::MAX;
    let mut high = f32::MIN;
    for v in &mesh.vertices {
        low = low.min(v.position[1]);
        high = high.max(v.position[1]);
    }
    assert!(low.abs() < 0.001);
    assert!((high - 1.91).abs() < 0.02);
    assert!(
        mesh.indices
            .iter()
            .all(|&i| (i as usize) < mesh.vertices.len())
    );
}

#[test]
fn changes_are_visible_in_geometry_or_material_for_each_control() {
    let neutral = model(&Character::default());
    let mut missing = vec![];
    for parameter in engine::CONTROLS {
        let mut c = Character::default();
        c.set(parameter.id, parameter.max).unwrap();
        let figure = model(&c);
        if bytemuck::cast_slice::<_, u8>(&figure.vertices)
            == bytemuck::cast_slice::<_, u8>(&neutral.vertices)
        {
            missing.push(parameter.id);
        }
    }
    assert!(missing.is_empty(), "inactive controls {missing:?}");
}

#[test]
fn shirt_hem_stays_above_the_crotch_for_all_leg_lengths() {
    for legs in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("legs", legs).unwrap();
        let mesh = model(&c);
        let overlaps = mesh
            .vertices
            .iter()
            .filter(|v| {
                let [x, y, z] = v.position;
                let [r, g, b] = v.color;
                let belt = 1.0 + legs as f32 * 0.00058;
                g > r * 1.6 && b > r && z > 0. && x.abs() < 0.12 && y < belt - 0.03
            })
            .count();
        assert_eq!(overlaps, 0);
    }
}

#[test]
fn aging_alters_the_surface_and_not_just_the_silhouette() {
    let mut older = Character::default();
    older.set("age", 100).unwrap();
    let young = model(&Character::default());
    let mature = model(&older);
    let modified = mature
        .vertices
        .iter()
        .zip(&young.vertices)
        .filter(|(a, b)| {
            a.position[1] > 1.65
                && a.position[2] > 0.05
                && a.material.abs() < 0.5
                && (a.color[0] - b.color[0]).abs() > 0.01
        })
        .count();
    assert!(modified > 100, "forehead is unchanged");
}

#[test]
fn a_profile_reveals_the_ear_bowl_and_the_outer_rim_on_both_sides() {
    let mut character = Character::default();
    character.set("hair", 2).unwrap();
    let mesh = model(&character);
    for side in [-1.0, 1.0] {
        let mut lip = f32::MIN;
        let mut back = f32::MAX;
        let mut shade = f32::MAX;
        for v in &mesh.vertices {
            let [x, y, z] = v.position;
            if x * side > 0.074 && (1.60..1.62).contains(&y) {
                lip = lip.max(z);
                back = back.min(z);
                shade = shade.min(v.color[0]);
            }
        }
        assert!(lip - back > 0.025, "rim depth {} mm", (lip - back) * 1000.);
        assert!(shade < 0.34, "missing recessed ear canal");
    }
}

#[test]
fn the_hairline_softens_over_the_forehead_without_tinting_the_nose() {
    let hair = model(&Character::default());
    let mut shaved = Character::default();
    shaved.set("hair", 2).unwrap();
    let bare = model(&shaved);
    let mut shadow = 0;
    for (a, b) in hair.vertices.iter().zip(&bare.vertices) {
        let [x, y, z] = b.position;
        if x.abs() < 0.04 && z > 0.055 && b.material == 0. {
            if y > 1.66 && a.color[0] + 0.025 < b.color[0] {
                shadow += 1;
            }
            if y < 1.61 {
                assert_eq!(a.color, b.color);
            }
        }
    }
    assert!(shadow > 60, "{shadow} forehead samples in shadow");
}

#[test]
fn jacket_has_a_raised_pull_at_the_top_of_its_fastener_in_all_sizes() {
    for size in [-100, 0, 100] {
        let mut c = Character::default();
        c.set("garment", 2).unwrap();
        c.set("chest", size).unwrap();
        c.set("shoulders", size).unwrap();
        let pull = model(&c)
            .vertices
            .into_iter()
            .filter(|v| {
                let [x, y, z] = v.position;
                x.abs() < 0.009 && (1.422..1.449).contains(&y) && z > 0.070 && v.color[0] > 0.65
            })
            .count();
        assert!(pull > 20, "no raised metal pull at size {size}");
    }
}

#[test]
fn bob_covers_the_nape_and_crew_yoke_follows_the_upper_chest() {
    let mut c = Character::default();
    for (id, value) in [("hair", 3), ("skin", -55), ("garment", 1), ("outfit", 2)] {
        c.set(id, value).unwrap();
    }
    let mesh = model(&c);
    let has_nape = |figure: &graphics::Mesh| {
        figure.vertices.iter().any(|v| {
            let [_, y, z] = v.position;
            v.material == 2. && y < 1.52 && z < -0.08
        })
    };
    assert!(has_nape(&mesh));
    c.set("hair", 1).unwrap();
    assert!(!has_nape(&model(&c)));
    let chest = |height: f32| {
        mesh.vertices
            .iter()
            .filter(|v| {
                v.material == 1.
                    && (v.position[1] - height).abs() < 0.01
                    && v.position[0].abs() < 0.07
                    && v.position[2] > 0.04
            })
            .map(|v| v.color[0])
            .reduce(f32::max)
            .unwrap()
    };
    assert!(chest(1.38) > chest(1.27) + 0.25);
}
