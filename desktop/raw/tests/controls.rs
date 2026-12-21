use sitterlight::{Action, Editor};

#[test]
fn one_drag_is_one_undoable_edit() {
    let mut ui = Editor::default();
    let frame = ui.frame(1280., 800.);
    let track = frame.target(Action::Slider("jaw")).unwrap();
    let at = |t| [track.x + track.w * t, track.y + track.h / 2.];
    ui.press(&frame, at(0.8));
    ui.motion(at(0.2));
    assert_eq!(ui.shown().get("jaw"), -60);
    ui.release();
    assert_eq!(ui.project().character().get("jaw"), -60);
    ui.invoke(Action::Undo);
    assert_eq!(ui.project().character().get("jaw"), 0);
    ui.invoke(Action::Redo);
    assert_eq!(ui.project().character().get("jaw"), -60);
}

#[test]
fn a_second_writer_cannot_remove_unsaved_work() {
    let path = std::env::temp_dir().join(format!(
        "sitterlight-test-{}.sitterlight",
        std::process::id()
    ));
    let mut first = Editor::default();
    first.save_as(&path).unwrap();
    let mut second = Editor::open(&path).unwrap();
    first.set("jaw", 20);
    first.save_as(&path).unwrap();
    second.set("jaw", 50);
    assert!(second.save_as(&path).is_err());
    assert_eq!(second.shown().get("jaw"), 50);
    assert_eq!(Editor::open(&path).unwrap().shown().get("jaw"), 20);
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn every_visible_control_is_reachable_by_tab_and_pointer() {
    for (width, height) in [(960., 600.), (1280., 800.), (1600., 960.)] {
        let mut ui = Editor::default();
        let frame = ui.frame(width, height);
        let mut reached = std::collections::HashSet::new();
        while let Some(action) = ui.tab(&frame, false) {
            if !reached.insert(action) {
                break;
            }
            let r = frame.target(action).unwrap();
            assert!(
                r.x >= 0. && r.y >= 0. && r.x + r.w <= width && r.y + r.h <= height,
                "{action:?} {r:?}"
            );
            assert_eq!(frame.hit([r.x + r.w / 2., r.y + r.h / 2.]), Some(action));
        }
        assert!(reached.contains(&Action::Slider("jaw")));
        assert!(reached.contains(&Action::Group("Body")));
        assert!(reached.contains(&Action::Export));
    }
}

#[test]
fn inspection_does_not_pollute_history_and_variation_comparison_is_temporary() {
    let mut e = Editor::default();
    e.set("jaw", 28);
    let fingerprint = e.project().fingerprint();
    e.invoke(Action::Body);
    e.invoke(Action::Clay);
    e.invoke(Action::Angle(90));
    assert_eq!(e.project().fingerprint(), fingerprint);
    e.invoke(Action::Fork);
    e.submit("Rowan").unwrap();
    e.set("jaw", -10);
    e.invoke(Action::Compare);
    assert_eq!(e.shown().get("jaw"), 28);
    e.invoke(Action::Compare);
    assert_eq!(e.shown().get("jaw"), -10);
    e.invoke(Action::Next);
    assert_eq!(e.shown().get("jaw"), 28);
}

#[test]
fn keyboard_search_and_numeric_input_reach_offscreen_controls() {
    let mut e = Editor::default();
    e.invoke(Action::Search);
    e.submit("pigmentation").unwrap();
    assert!(e.frame(960., 600.).target(Action::Slider("skin")).is_some());
    e.invoke(Action::Number("skin"));
    assert!(e.submit("1111").is_err());
    e.submit("42").unwrap();
    assert_eq!(e.shown().get("skin"), 42);
    e.invoke(Action::Reset("skin"));
    assert_eq!(e.shown().get("skin"), 0);
}

#[test]
fn screen_reader_can_change_the_focused_slider() {
    let mut ui = Editor::default();
    let frame = ui.frame(1280., 800.);
    let update = ui.accessibility(&frame, 2.);
    let (id, slider) = update
        .nodes
        .iter()
        .find(|(_, n)| n.role() == accesskit::Role::Slider && n.label() == Some("Jaw width"))
        .unwrap();
    assert_eq!(slider.numeric_value(), Some(0.));
    ui.access_action(&frame, *id, accesskit::Action::Increment, None);
    assert_eq!(ui.shown().get("jaw"), 1);
}

#[test]
fn recovery_never_replaces_the_named_project() {
    let dir = std::env::temp_dir().join(format!("sitterlight-recovery-{}", std::process::id()));
    let mut ui = Editor::in_directory(dir.clone());
    ui.invoke(Action::Save);
    ui.submit("Portrait").unwrap();
    ui.set("age", 44);
    ui.checkpoint().unwrap();
    let draft = ui.recovery_path().unwrap().to_owned();
    assert_eq!(Editor::open(&draft).unwrap().shown().get("age"), 44);
    assert_eq!(
        Editor::open(&dir.join("Portrait.sitterlight"))
            .unwrap()
            .shown()
            .get("age"),
        0
    );
    ui.invoke(Action::New);
    assert!(ui.editing());
    ui.invoke(Action::Cancel);
    assert_eq!(ui.shown().get("age"), 44);
    ui.invoke(Action::Save);
    assert!(!ui.dirty());
    assert_eq!(
        Editor::open(&dir.join("Portrait.sitterlight"))
            .unwrap()
            .shown()
            .get("age"),
        44
    );
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn picking_a_swatch_is_visible_and_undoable() {
    let mut e = Editor::default();
    e.invoke(Action::Group("Hair"));
    let f = e.frame(1280., 800.);
    let copper = f.target(Action::Choose("hair_color", 3)).unwrap();
    e.press(&f, [copper.x + 5., copper.y + 5.]);
    assert_eq!(e.shown().get("hair_color"), 3);
    e.invoke(Action::Undo);
    assert_eq!(e.shown().get("hair_color"), 0);
}

#[test]
fn read_only_replay_rejects_bad_files_even_without_a_display() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_sitterlight"))
        .args(["--render-only", "no-such-file.sitterlight"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("no-such-file.sitterlight"));
}
