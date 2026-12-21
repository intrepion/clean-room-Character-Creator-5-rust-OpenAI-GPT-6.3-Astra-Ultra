#![cfg(feature = "studio")]

#[test]
#[ignore = "requires a hardware or software graphics adapter"]
fn headless_render_and_desktop_drag_use_the_same_endpoints() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("studio");
    let outcome = std::process::Command::new(env!("CARGO_BIN_EXE_sitterlight-research"))
        .arg(&path)
        .arg("--smoke")
        .output()
        .unwrap();
    assert!(
        outcome.status.success(),
        "{}",
        String::from_utf8_lossy(&outcome.stderr)
    );
    let raw: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path.join("raw.json")).unwrap()).unwrap();
    let rows = raw["samples"].as_array().unwrap();
    let lookup = |name: &str| rows.iter().find(|s| s["name"] == name).unwrap();
    assert_eq!(lookup("input")["state"], lookup("full")["state"]);
    assert_eq!(lookup("render")["state"], lookup("replay")["state"]);
    assert_ne!(lookup("render")["state"], lookup("full")["state"]);
    assert!(lookup("full")["ui_instance_bytes"].as_u64().unwrap() > 0);
    assert!(raw["environment"]["gpu"].is_string());
}
