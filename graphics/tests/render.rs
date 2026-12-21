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

#[ignore = "requires a hardware or software graphics adapter"]
#[test]
fn repeated_offscreen_draws_validate_viewports_and_complete_after_a_resize() {
    let mut renderer = pollster::block_on(graphics::Offscreen::new([320, 240])).unwrap();
    let c = engine::Character::default();
    let view = graphics::View::default();
    renderer
        .draw(&c, &view, [0, 0, 320, 240], |_, _| {})
        .unwrap();
    assert!(
        renderer
            .draw(&c, &view, [100, 0, 320, 240], |_, _| {})
            .is_err()
    );
    assert!(renderer.resize([0, 100]).is_err());
    renderer.resize([640, 480]).unwrap();
    renderer
        .draw(&c, &view, [100, 0, 540, 480], |_, _| {})
        .unwrap();
}
