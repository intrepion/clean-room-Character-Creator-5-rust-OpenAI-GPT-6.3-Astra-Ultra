#[test]
#[ignore = "requires an available hardware or software device"]
fn studio_has_a_visible_foreground() {
    let pixels = pollster::block_on(graphics::snapshot(
        &engine::Character::default(),
        &graphics::View::default(),
        256,
        256,
    ))
    .unwrap();
    let px = |x: usize, y: usize| &pixels[(y * 256 + x) * 4..][..3];
    let contrast: u16 = px(0, 128)
        .iter()
        .zip(px(128, 128))
        .map(|(&a, &b)| a.abs_diff(b) as u16)
        .sum();
    assert!(contrast > 45);
}
