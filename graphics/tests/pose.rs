use engine::Character;
use graphics::{Preview, posed};

#[test]
fn blink_closes_both_eyes_and_leaves_the_authored_project_unchanged() {
    let c = Character::default();
    let open = posed(&c, Preview::Rest);
    let shut = posed(&c, Preview::Blink);
    let eyes = |mesh: &graphics::Mesh| {
        let mut heights = vec![];
        for v in &mesh.vertices {
            if v.material == 3. && (v.position[0].abs() - 0.0305).abs() < 0.0005 {
                heights.push(v.position[1]);
            }
        }
        assert!(heights.len() > 30);
        heights.iter().copied().fold(f32::MIN, f32::max)
            - heights.into_iter().fold(f32::MAX, f32::min)
    };
    assert!(eyes(&open) > 0.007);
    assert!(eyes(&shut) < 0.0005);
    assert_eq!(open.indices, shut.indices);
    assert_eq!(c, Character::default());
}

#[test]
fn smile_lifts_both_corners_and_preserves_the_body() {
    let c = Character::default();
    let rest = posed(&c, Preview::Rest);
    let smile = posed(&c, Preview::Smile);
    let mut corners = [false; 2];
    for (a, b) in rest.vertices.iter().zip(smile.vertices) {
        let [x, y, _] = a.position;
        if y < 1.50 {
            assert_eq!(a.position, b.position)
        }
        if a.material == 4. && x.abs() > 0.023 && b.position[1] - y > 0.004 {
            corners[usize::from(x > 0.)] = true;
        }
    }
    assert_eq!(corners, [true; 2]);
}

#[test]
fn arm_pose_moves_the_hands_while_the_face_and_feet_stay_in_place() {
    let c = Character::default();
    let rest = posed(&c, Preview::Rest);
    let raised = posed(&c, Preview::OpenArms);
    let mut sides = [false; 2];
    for (a, b) in rest.vertices.iter().zip(raised.vertices) {
        let [x, y, _] = a.position;
        if y > 1.51 || y < 0.55 {
            assert_eq!(a.position, b.position)
        }
        if x.abs() > 0.25 && y < 0.78 && b.position[0].abs() > 0.74 {
            sides[usize::from(x > 0.)] = true;
        }
    }
    assert_eq!(sides, [true; 2]);
}

#[test]
fn public_camera_centers_the_body_for_native_preview_clients() {
    let view = graphics::View::body();
    let (matrix, eye) = view.camera(1.74, 0.75);
    let at_center = matrix.project_point3(glam::vec3(0., 0.87, 0.));
    assert!(at_center.x.abs() < 1e-5 && at_center.y.abs() < 1e-5);
    assert!(eye.z > 0. && (0.0..1.0).contains(&at_center.z));
}
