use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_headless"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn scenario_outputs_canonical_hash_for_cross_client_checks() {
    let output = run(&["scenario", "Rowan", "height=181", "jaw=-16", "iris=3"]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Rowan"));
    assert!(stdout.contains("height=181"));
    assert!(stdout.contains("jaw=-16"));
    assert!(stdout.contains("iris=3"));
    assert!(stdout.contains("500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e"));
}

#[test]
fn create_replay_and_validate_reach_the_same_state_and_preserve_existing_work() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("model.sitterlight");
    let file = path.to_str().unwrap();
    let direct = run(&["scenario", "Casey", "height=168", "hair=2"]);
    assert!(!run(&["unknown", file, "Casey"]).status.success());
    assert!(!path.exists());
    let saved = run(&["create", file, "Casey", "height=168", "hair=2"]);
    assert!(saved.status.success());
    assert_eq!(direct.stdout, saved.stdout);
    assert!(!run(&["unknown", file]).status.success());
    assert!(!run(&["create", file, "Other"]).status.success());
    for mode in ["validate", "replay"] {
        let loaded = run(&[mode, file]);
        assert!(loaded.status.success());
        assert_eq!(loaded.stdout, saved.stdout);
    }
}

#[test]
fn control_discovery_and_bad_input_have_distinct_exit_status() {
    let controls = run(&["controls"]);
    assert!(controls.status.success());
    assert!(
        String::from_utf8(controls.stdout)
            .unwrap()
            .contains("height 150..=205")
    );
    for args in [
        &[][..],
        &["missing"],
        &["missing", "path"],
        &["missing", "path", "arg"],
        &["create", "path", " "],
        &["validate", "missing-path"],
        &["scenario", " "],
        &["scenario", "x", "height"],
        &["scenario", "x", "height=1.8"],
        &["scenario", "x", "heat=999"],
    ] {
        let result = run(args);
        assert!(!result.status.success());
        assert!(!result.stderr.is_empty());
    }
}
