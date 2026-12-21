use serde_json::Value;
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
fn run(dest: &Path, flags: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_sitterlight-research"))
        .arg(dest)
        .args(flags)
        .output()
        .unwrap()
}
fn read(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

#[test]
fn a_fresh_directory_contains_repeated_checked_samples_and_an_offline_report() {
    let parent = tempfile::tempdir().unwrap();
    let out = parent.path().join("first");
    let output = run(&out, &["--smoke", "--only", "edit"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let raw = read(&out.join("raw.json"));
    let summary = read(&out.join("summary.json"));
    let samples = raw["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 3);
    assert!(
        samples
            .iter()
            .all(|sample| sample["name"] == "edit" && sample["ns"].as_u64().unwrap() > 0)
    );
    assert_eq!(summary["edit"]["samples"], 3);
    let html = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(html.contains("edit") && !html.contains("https://"));
    assert!(!run(&out, &["--smoke"]).status.success());
    assert_eq!(read(&out.join("raw.json")), raw);
}

#[test]
fn conflicting_or_unknown_workloads_do_not_create_outputs() {
    let directory = tempfile::tempdir().unwrap();
    let out = directory.path().join("unused");
    for args in [
        &["--only", "unknown"][..],
        &["--samples", "1"],
        &["--smoke", "--samples", "10"],
        &["--only"],
        &["--unknown"],
    ] {
        assert!(!run(&out, args).status.success(), "{args:?}");
        assert!(!out.exists());
    }
}

#[test]
fn measured_rounds_rotate_workloads_and_check_the_two_edit_strategies() {
    let directory = tempfile::tempdir().unwrap();
    let out = directory.path().join("smoke");
    let output = run(&out, &["--smoke"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let raw = read(&out.join("raw.json"));
    let rows = raw["samples"].as_array().unwrap();
    let first = rows.iter().filter(|s| s["round"] == 0).count();
    assert!(first > 5);
    assert_eq!(rows.len(), 3 * first);
    assert_ne!(rows[0]["name"], rows[first]["name"]);
    let fingerprint =
        |name: &str| rows.iter().find(|s| s["name"] == name).unwrap()["state"].clone();
    assert_eq!(fingerprint("edit"), fingerprint("command"));
    assert_eq!(fingerprint("save"), fingerprint("load"));
    assert_eq!(fingerprint("replay"), fingerprint("startup"));
    assert!(
        raw["environment"]["rustc"]
            .as_str()
            .unwrap()
            .contains("rustc")
    );
}
