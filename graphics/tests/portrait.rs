use engine::Character;
use graphics::{View, pick};
#[test]
fn portrait_and_body_framing_select_different_regions() {
    let c = Character::default();
    assert_eq!(pick(&c, &View::default(), 0.5, 0.48, 1.), Some("nose"));
    assert_eq!(pick(&c, &View::body(), 0.5, 0.48, 1.), Some("hips"));
    assert_eq!(pick(&c, &View::default(), 0., 0., 1.), None);
}
