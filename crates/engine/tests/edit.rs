use engine::{CONTROLS, Character};

#[test]
fn each_control_has_a_valid_default_and_accepts_both_endpoints() {
    let mut human = Character::default();
    assert_eq!(human.get("height"), 174);
    for item in CONTROLS {
        assert_eq!(human.get(item.id), item.default);
        for end in [item.min, item.max] {
            human.set(item.id, end).unwrap();
            assert_eq!(human.get(item.id), end);
        }
    }
}

#[test]
fn malformed_edits_never_replace_previously_valid_values() {
    let mut human = Character::default();
    assert_eq!(human.get("unknown"), 0);
    assert!(human.set("unknown", 0).is_err());
    for item in CONTROLS {
        for invalid in [item.min - 1, item.max + 1] {
            assert!(human.set(item.id, invalid).is_err());
        }
    }
    assert_eq!(human, Character::default());
}

use engine::Project;

#[test]
fn an_edit_changes_one_parameter_and_its_fingerprint() {
    let mut project = Project::default();
    let initial = project.fingerprint();
    project.edit("jaw", 22).unwrap();
    assert_eq!(project.character().get("jaw"), 22);
    assert_eq!(project.character().get("height"), 174);
    assert_ne!(project.fingerprint(), initial);
}

#[test]
fn undo_redo_track_changes_but_skip_noops_and_invalid_edits() {
    let mut p = Project::default();
    assert!(!p.can_undo());
    assert!(!p.can_redo());
    assert!(!p.undo());
    assert!(!p.redo());
    p.edit("jaw", 10).unwrap();
    p.edit("eyes", 32).unwrap();
    assert!(p.undo());
    assert_eq!(p.character().get("eyes"), 0);
    assert_eq!(p.character().get("jaw"), 10);
    assert!(p.edit("invalid", 16).is_err());
    p.edit("jaw", 10).unwrap();
    assert!(p.redo());
    assert_eq!(p.character().get("eyes"), 32);
    assert!(p.undo());
    p.edit("jaw", 15).unwrap();
    assert!(!p.redo());
    assert!(p.undo());
    assert!(p.undo());
    assert_eq!(p.character(), &Character::default());
}

#[test]
fn resetting_a_region_is_one_reversible_change_without_losing_other_edits() {
    let mut p = Project::default();
    p.edit("jaw", 32).unwrap();
    p.edit("lips", -54).unwrap();
    p.edit("height", 188).unwrap();
    let before = p.clone();
    assert!(p.reset_group("Hairline").is_err());
    p.reset_group("Hair").unwrap();
    assert_eq!(p, before);
    p.reset_group("Face").unwrap();
    assert_eq!(p.character().get("jaw"), 0);
    assert_eq!(p.character().get("lips"), 0);
    assert_eq!(p.character().get("height"), 188);
    assert!(p.can_undo());
    assert!(p.undo());
    assert_eq!(p.character(), before.character());
    assert!(p.can_redo());
}

#[test]
fn changes_to_a_named_variation_have_independent_history() {
    let mut p = Project::default();
    assert_eq!(p.active(), 0);
    p.rename("Rowan").unwrap();
    p.edit("hips", 30).unwrap();
    p.fork("Rowan – second").unwrap();
    assert_eq!(p.name(), "Rowan – second");
    assert_eq!(p.active(), 1);
    assert_eq!(p.character().get("hips"), 30);
    assert!(!p.undo());
    p.edit("hips", 50).unwrap();
    p.select(0).unwrap();
    assert_eq!(p.name(), "Rowan");
    assert_eq!(p.character().get("hips"), 30);
    assert!(p.undo());
    p.select(1).unwrap();
    assert_eq!(p.character().get("hips"), 50);
    assert_eq!(p.variations(), ["Rowan", "Rowan – second"]);
}

#[test]
fn cannot_switch_to_absent_variations_or_overwrite_names() {
    let mut p = Project::default();
    p.fork("Rowan").unwrap();
    let before = p.clone();
    assert!(p.select(2).is_err());
    for name in ["", " ", "a ", "\n", "x\0y", &"水".repeat(22), "Untitled"] {
        assert!(p.fork(name).is_err());
        assert!(p.rename(name).is_err());
    }
    p.rename("Rowan").unwrap();
    assert_eq!(p, before);
    for i in 2..16 {
        p.fork(&format!("Study {i}")).unwrap();
    }
    assert!(p.fork("Another").is_err());
}

#[test]
fn replay_preserves_the_branches_and_their_independent_undo_stacks() {
    let mut p = Project::default();
    p.rename("Original").unwrap();
    p.edit("jaw", -15).unwrap();
    p.fork("New").unwrap();
    p.edit("height", 150).unwrap();
    p.reset_group("Body").unwrap();
    assert!(p.undo());
    assert!(p.redo());
    p.select(0).unwrap();
    let mut replayed = Project::replay(p.recording()).unwrap();
    assert_eq!(replayed, p);
    replayed.select(1).unwrap();
    assert!(replayed.undo());
    assert_eq!(replayed.character().get("height"), 150);
}

#[test]
fn checkpoint_compaction_preserves_the_last_sixty_four_changes() {
    let mut p = Project::default();
    for i in 0..1_037 {
        p.edit("jaw", (i % 201) - 100).unwrap();
    }
    let mut restored = Project::replay(p.recording()).unwrap();
    assert_eq!(restored, p);
    for step in 1..=64 {
        assert!(restored.undo());
        assert_eq!(
            restored.character().get("jaw"),
            ((1_036 - step) % 201) - 100
        );
    }
    assert!(!restored.undo());
    for _ in 0..64 {
        assert!(restored.redo());
    }
    assert!(!restored.redo());
    assert_eq!(restored.fingerprint(), p.fingerprint());
}

#[test]
fn invalid_history_commands_and_reselecting_the_active_variation_are_atomic() {
    use engine::Command;
    let mut p = Project::default();
    assert!(p.apply(&Command::Undo {}).is_err());
    assert!(p.apply(&Command::Redo {}).is_err());
    p.select(0).unwrap();
    assert_eq!(p, Project::default());
}

#[test]
fn choices_stay_inside_the_bundled_catalog() {
    let mut p = Project::default();
    p.rename(&"å".repeat(32)).unwrap();
    for (id, last) in [
        ("iris", 5),
        ("hair", 4),
        ("garment", 2),
        ("hair_color", 5),
        ("outfit", 5),
    ] {
        assert!(p.edit(id, -1).is_err());
        p.edit(id, last).unwrap();
        assert!(p.edit(id, last + 1).is_err());
    }
}

#[test]
fn fingerprint_byte_layout_switches_only_when_the_old_vocabulary_is_exceeded() {
    for (id, value, expected) in [
        (
            "hair",
            2,
            "c2f7f976ce2d3ce063c5d630b8b99a8dbd6b51c349db0b76e550525838006ca2",
        ),
        (
            "hair",
            3,
            "0385ab147e224acef0b7d0a5dcd58fffabd71ec561316b35781eb5b88e648f9a",
        ),
        (
            "nose_length",
            1,
            "cf9ba563f75cd38ca0d707bd27ea37cb02400a5fc2335916eeb81b3449117953",
        ),
    ] {
        let mut project = engine::Project::default();
        project.rename("Rowan").unwrap();
        project.edit(id, value).unwrap();
        assert_eq!(project.fingerprint(), expected);
    }
}
