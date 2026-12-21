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
