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
    assert!(!run(Path::new("compare"), &[]).status.success());
    for args in [
        &["--only", "unknown"][..],
        &["--samples", "1"],
        &["--smoke", "--samples", "10"],
        &["--only"],
        &["--smoke", "--smoke"],
        &["--only", "edit", "--only", "edit"],
        &["--samples", "5", "--samples", "6"],
        &["--samples", "bad"],
        &["--samples"],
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

#[test]
fn compare_recomputes_results_and_rejects_unlike_raw_runs() {
    let directory = tempfile::tempdir().unwrap();
    let a = directory.path().join("a");
    let b = directory.path().join("b");
    let report = directory.path().join("comparison");
    assert!(
        run(&a, &["--only", "edit", "--samples", "2"])
            .status
            .success()
    );
    let mut clean = read(&a.join("raw.json"));
    clean["working_tree"] = "".into();
    clean["revision"] = "a".repeat(40).into();
    clean["environment"]["cpu"] = "Example CPU".into();
    clean["samples"][0]["ns"] = 100.into();
    clean["samples"][1]["ns"] = 300.into();
    let write = |dir: &Path, r: &Value| fs::write(dir.join("raw.json"), r.to_string()).unwrap();
    write(&a, &clean);
    fs::create_dir(&b).unwrap();
    let compare = || {
        Command::new(env!("CARGO_BIN_EXE_sitterlight-research"))
            .arg("compare")
            .arg(&a)
            .arg(&b)
            .arg(&report)
            .output()
            .unwrap()
    };
    assert!(!compare().status.success());
    fs::write(b.join("raw.json"), "{").unwrap();
    assert!(!compare().status.success());
    assert!(!report.exists());
    for field in [
        "/revision",
        "/version",
        "/samples/0/operations",
        "/warmups",
        "/fixture",
        "/working_tree",
        "/environment/cpu",
        "/samples/1/ns",
        "/samples/1/round",
        "/samples/1/operations",
        "/samples/1/state",
        "/samples/1/name",
    ] {
        let mut other = clean.clone();
        let item = other.pointer_mut(field).unwrap();
        *item = if item.is_number() {
            0.into()
        } else {
            "changed".into()
        };
        write(&b, &other);
        assert!(!compare().status.success(), "{field}");
        assert!(!report.exists(), "{field}");
    }
    for (key, value) in [
        ("/fixture", Value::from("a".repeat(64))),
        ("/fixture", Value::from("x".repeat(64))),
        ("/revision", Value::from("x".repeat(40))),
        ("/warmups", Value::from(3)),
        ("/environment/cpu", Value::Null),
        ("/environment/rustc", Value::Null),
        ("/environment/cargo", Value::Null),
        ("/samples", serde_json::json!([])),
        ("/samples", serde_json::json!([clean["samples"][0]])),
        ("/samples/0/state", Value::from("x".repeat(64))),
        ("/samples/1/state", Value::from("d".repeat(64))),
        ("/samples/0/name", Value::from("")),
        ("/samples/0/artifact", Value::from("b".repeat(64))),
        (
            "/unavailable",
            serde_json::json!({"render":"adapter unavailable"}),
        ),
    ] {
        let mut other = clean.clone();
        *other.pointer_mut(key).unwrap() = value;
        write(&b, &other);
        assert!(!compare().status.success(), "{key}");
        assert!(!report.exists());
    }
    for (field, changed) in [
        ("name", Value::from("command")),
        ("operations", 1.into()),
        ("state", "c".repeat(64).into()),
        ("artifact", "b".repeat(64).into()),
    ] {
        let mut other = clean.clone();
        for row in other["samples"].as_array_mut().unwrap() {
            row[field] = changed.clone();
        }
        write(&b, &other);
        assert!(!compare().status.success(), "{field}");
    }
    let oversize = fs::File::create(b.join("raw.json")).unwrap();
    oversize.set_len(32 * 1024 * 1024 + 1).unwrap();
    drop(oversize);
    assert!(!compare().status.success());
    assert!(!report.exists());
    let mut changed = clean.clone();
    changed["revision"] = "b".repeat(64).into();
    changed["samples"][0]["ns"] = 200.into();
    changed["samples"][1]["ns"] = 400.into();
    write(&b, &changed);
    let output = compare();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        read(&report.join("summary.json"))["change_percent"]["edit"],
        50.
    );
    assert!(
        fs::read_to_string(report.join("index.html"))
            .unwrap()
            .contains("<select")
    );
    assert!(!compare().status.success());
}

#[test]
#[ignore = "compiles the root workspace in three private directories"]
fn build_timings_replay_the_resulting_binary_and_record_the_source_inventory() {
    let temporary = tempfile::tempdir().unwrap();
    let out = temporary.path().join("build");
    let status = run(&out, &["--only", "build", "--samples", "2"]);
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let raw = read(&out.join("raw.json"));
    let samples = raw["samples"].as_array().unwrap();
    assert_eq!(samples.len(), 6);
    for name in ["clean", "incremental", "tests"] {
        let row = samples.iter().find(|row| row["name"] == name).unwrap();
        assert!(row["ns"].as_u64().unwrap() > 0);
        assert!(row["bytes"].as_u64().unwrap() > 0);
        assert_eq!(
            row["state"],
            storage::decode(include_bytes!("../../fixtures/rowan.sitterlight"))
                .unwrap()
                .fingerprint()
        );
    }
    assert!(
        raw["project"]["root_dependencies"]
            .as_str()
            .unwrap()
            .contains("headless")
    );
    assert!(raw["project"]["source_lines"]["rs"].as_u64().unwrap() > 0);
    assert!(raw["project"]["generated_lines"].as_u64().unwrap() > 0);
}

#[test]
fn unknown_metadata_cannot_be_executed_in_the_offline_report() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("sample");
    let response = Command::new(env!("CARGO_BIN_EXE_sitterlight-research"))
        .arg(&out)
        .args(["--smoke", "--only", "edit"])
        .env("WGPU_BACKEND", "</script><script>bad()")
        .output()
        .unwrap();
    assert!(response.status.success());
    let html = fs::read_to_string(out.join("index.html")).unwrap();
    assert!(html.contains("bad()"));
    assert!(!html.contains("<script>bad()"));
}
