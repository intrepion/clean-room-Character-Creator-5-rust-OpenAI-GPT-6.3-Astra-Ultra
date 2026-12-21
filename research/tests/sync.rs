#![cfg(feature = "sync")]

#[test]
#[ignore = "needs the SITTERLIGHT_BENCH_SERVER path to an official local release binary"]
fn loopback_pairs_replay_their_receipts_without_persisting_server_data() {
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path().join("loopback");
    let result = std::process::Command::new(env!("CARGO_BIN_EXE_sitterlight-research"))
        .arg(&dir)
        .args(["--smoke", "--only", "sync"])
        .env("SITTERLIGHT_CREDENTIALS", "unusable")
        .env("SITTERLIGHT_DB", scratch.path().join("private.sqlite3"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let raw = std::fs::read_to_string(dir.join("raw.json")).unwrap();
    assert!(!raw.contains("unusable") && !raw.contains("Bearer "));
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let rows = value["samples"].as_array().unwrap();
    assert_eq!(rows.len(), 3);
    let expected = storage::decode(include_bytes!("../../fixtures/rowan.sitterlight"))
        .unwrap()
        .fingerprint();
    assert!(
        rows.iter()
            .all(|row| row["state"] == expected && row["bytes"].as_u64().unwrap() > 4_000)
    );
    assert!(value["server_binary"].as_str().unwrap().len() == 64);
    assert!(!scratch.path().join("private.sqlite3").exists());
}
