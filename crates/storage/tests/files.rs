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

#[cfg(unix)]
#[test]
fn save_leaves_symbolic_links_including_broken_links_intact() {
    use std::os::unix::fs::symlink;
    let dir = tempdir().unwrap();
    let project = Project::default();
    let fingerprint = project.fingerprint();
    let path = dir.path().join("work");
    save(&path, &project, None).unwrap();
    let alias = dir.path().join("alias");
    symlink(&path, &alias).unwrap();
    assert!(save(&alias, &project, Some(&fingerprint)).is_err());
    let backup = dir.path().join("work.bak");
    symlink(dir.path().join("unavailable"), &backup).unwrap();
    assert!(save(&path, &project, Some(&fingerprint)).is_err());
    assert!(backup.is_symlink());
}

#[cfg(unix)]
#[test]
fn save_never_creates_the_target_of_a_symbolic_lock_path() {
    use std::os::unix::fs::symlink;
    let dir = tempdir().unwrap();
    let project = Project::default();
    let path = dir.path().join("work");
    save(&path, &project, None).unwrap();
    let target = dir.path().join("missing");
    symlink(&target, dir.path().join("work.lock")).unwrap();
    assert!(save(&path, &project, Some(&project.fingerprint())).is_err());
    assert!(!target.exists());
}

#[test]
fn a_busy_writer_missing_directory_or_oversized_copy_cannot_erase_local_changes() {
    let dir = tempdir().unwrap();
    let mut project = Project::default();
    let path = dir.path().join("work");
    let expected = project.fingerprint();
    save(&path, &project, None).unwrap();
    project.edit("hips", -60).unwrap();
    assert!(save(&dir.path().join("absent").join("work"), &project, None).is_err());
    let lock = std::fs::File::create(dir.path().join("work.lock")).unwrap();
    lock.try_lock().unwrap();
    assert!(save(&path, &project, Some(&expected)).is_err());
    assert_eq!(load(&path).unwrap().fingerprint(), expected);
    assert_eq!(project.character().get("hips"), -60);
    drop(lock);
    std::fs::write(&path, vec![b' '; storage::MAX_BYTES + 1]).unwrap();
    assert!(load(&path).is_err());
    assert!(save(&path, &project, Some(&expected)).is_err());
}

#[test]
fn rotating_backups_preserve_foreign_projects_and_recover_interrupted_replacements() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("work");
    let backup = dir.path().join("work.bak");
    let base = Project::default();
    let mut draft = base.clone();
    draft.edit("lips", 46).unwrap();
    let mut final_version = draft.clone();
    final_version.edit("hair", 1).unwrap();
    save(&path, &base, None).unwrap();
    save(&backup, &draft, None).unwrap();
    assert!(save(&path, &draft, Some(&base.fingerprint())).is_err());
    std::fs::remove_file(&backup).unwrap();
    save(&path, &draft, Some(&base.fingerprint())).unwrap();
    assert!(save(&backup, &draft, Some(&base.fingerprint())).is_err());
    let historic = std::fs::read(&backup).unwrap();
    // Simulate an interrupted save after persisting the backup but before replacing the file.
    std::fs::write(&path, storage::encode(&base).unwrap()).unwrap();
    save(&path, &draft, Some(&base.fingerprint())).unwrap();
    save(&path, &final_version, Some(&draft.fingerprint())).unwrap();
    assert_eq!(load(&backup).unwrap(), draft);
    // This backup belongs to a different revision.
    std::fs::write(&backup, &historic).unwrap();
    assert!(save(&path, &draft, Some(&final_version.fingerprint())).is_err());
    assert_eq!(std::fs::read(&backup).unwrap(), historic);
    assert_eq!(load(&path).unwrap(), final_version);
}

#[test]
fn the_document_size_limit_applies_to_the_whole_file_including_valid_padding() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("padded");
    let p = Project::default();
    let mut bytes = storage::encode(&p).unwrap();
    bytes.resize(2_097_152, b' ');
    std::fs::write(&path, &bytes).unwrap();
    assert_eq!(load(&path).unwrap(), p);
    bytes.push(b' ');
    std::fs::write(&path, &bytes).unwrap();
    assert!(load(&path).is_err());
    assert!(storage::decode(&bytes).is_err());
}

#[test]
fn failures_explain_why_the_requested_write_was_refused() {
    let dir = tempdir().unwrap();
    let path = dir.path().join("existing");
    let p = Project::default();
    save(&path, &p, None).unwrap();
    let reason = save(&path, &p, None).unwrap_err();
    assert!(reason.len() > 8, "{reason}");
}

#[test]
fn native_upgrade_keeps_the_original_format_one_project_byte_for_byte() {
    let directory = tempdir().unwrap();
    let path = directory.path().join("study.sitterlight");
    let original = include_bytes!("../../../fixtures/studies/Eden.sitterlight");
    std::fs::write(&path, original).unwrap();
    let mut project = load(&path).unwrap();
    let previous = project.fingerprint();
    project.edit("garment", 2).unwrap();
    assert!(
        save(&path, &project, Some(&previous))
            .unwrap_err()
            .contains("older format")
    );
    assert_eq!(std::fs::read(&path).unwrap(), original);
    let copy = directory.path().join("study-copy.sitterlight");
    save(&copy, &project, None).unwrap();
    assert_eq!(load(&copy).unwrap(), project);
}
