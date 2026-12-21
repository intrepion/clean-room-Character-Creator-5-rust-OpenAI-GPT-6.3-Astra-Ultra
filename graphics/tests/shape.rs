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
