#![cfg(not(target_arch = "wasm32"))]
use engine::Project;
use storage::{load, save};
use tempfile::tempdir;

#[test]
fn close_and_reopen_a_local_project_with_no_account() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("work.sitterlight");
    let mut project = Project::default();
    project.rename("First study").unwrap();
    project.edit("cheeks", 20).unwrap();
    save(&path, &project, None).unwrap();
    assert_eq!(load(&path).unwrap(), project);
}

#[test]
fn a_save_updates_only_the_loaded_revision_and_preserves_a_recovery_copy() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("work.sitterlight");
    let base = Project::default();
    let expected = base.fingerprint();
    save(&path, &base, None).unwrap();
    let mut first = base.clone();
    first.edit("height", 176).unwrap();
    save(&path, &first, Some(&expected)).unwrap();
    let mut competing = base.clone();
    competing.edit("height", 187).unwrap();
    assert!(save(&path, &competing, Some(&expected)).is_err());
    assert!(save(&path, &competing, None).is_err());
    assert_eq!(competing.character().get("height"), 187);
    assert_eq!(load(&path).unwrap(), first);
    assert_eq!(
        load(&directory.path().join("work.sitterlight.bak")).unwrap(),
        base
    );
}

#[test]
fn unknown_backup_or_older_format_is_never_destroyed() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("project");
    let backup = dir.path().join("project.bak");
    let project = Project::default();
    let mut changed = project.clone();
    changed.edit("jaw", 60).unwrap();
    save(&path, &project, None).unwrap();
    std::fs::write(&backup, b"personal notes").unwrap();
    assert!(save(&path, &changed, Some(&project.fingerprint())).is_err());
    assert_eq!(std::fs::read(&backup).unwrap(), b"personal notes");
    assert_eq!(load(&path).unwrap(), project);
    std::fs::remove_file(&backup).unwrap();
    let legacy = include_bytes!("../../../fixtures/legacy/portrait-v0.sitterlight");
    std::fs::write(&path, legacy).unwrap();
    let old = load(&path).unwrap();
    assert!(save(&path, &changed, Some(&old.fingerprint())).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), legacy);
}
