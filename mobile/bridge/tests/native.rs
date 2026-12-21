use serde_json::Value;
use sitterlight::request;

const ROWAN: &[u8] = include_bytes!("../../../fixtures/rowan.sitterlight");

#[test]
fn same_checkpoint_and_an_undoable_edit_from_a_native_request() {
    let state: Value =
        serde_json::from_slice(&request(ROWAN, br#"{"op":"view"}"#).unwrap()).unwrap();
    assert_eq!(
        state["fingerprint"],
        "500b9782582dd9fa7e39bde664f463166676df8f27315ca485571d9379dce87e"
    );
    assert_eq!(state["values"]["jaw"], -16);
    let changed = request(
        ROWAN,
        br#"{"op":"apply","command":{"op":"edit","id":"jaw","value":32}}"#,
    )
    .unwrap();
    assert_eq!(
        storage::decode(&changed).unwrap().character().get("jaw"),
        32
    );
    let restored = request(&changed, br#"{"op":"apply","command":{"op":"undo"}}"#).unwrap();
    assert_eq!(
        storage::decode(&restored).unwrap().character().get("jaw"),
        -16
    );
}

#[test]
fn invalid_input_is_never_treated_as_a_new_character() {
    let first = request(&[], br#"{"op":"new"}"#).unwrap();
    assert_eq!(storage::decode(&first).unwrap(), engine::Project::default());
    assert!(request(&[], br#"{"op":"view"}"#).is_err());
    assert!(request(ROWAN, br#"{"op":"new"}"#).is_err());
    assert!(request(ROWAN, &vec![b' '; 4097]).is_err());
    assert!(request(ROWAN, br#"{"op":"render","width":9999,"height":1}"#).is_err());
    assert!(
        request(
            ROWAN,
            br#"{"op":"apply","command":{"op":"edit","id":"jaw","value":900}}"#
        )
        .is_err()
    );
    assert!(
        request(ROWAN, br#"{"op":"export"}"#)
            .unwrap()
            .starts_with(b"glTF")
    );
}
#[test]
#[ignore = "requires a GPU or Mesa"]
fn non_aligned_rgba_rows_are_tightly_packed() {
    let start = std::time::Instant::now();
    let rgba = request(
        ROWAN,
        br#"{"op":"render","width":361,"height":402,"yaw":0.2}"#,
    )
    .unwrap();
    assert_eq!(rgba.len(), 361 * 402 * 4);
    assert!(rgba.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    let center = (201 * 361 + 180) * 4;
    assert_ne!(rgba[..3], rgba[center..center + 3]);
    eprintln!(
        "{} RGBA bytes in {:?} (includes device setup)",
        rgba.len(),
        start.elapsed()
    );
}

#[test]
fn a_stale_host_must_choose_a_separate_destination() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("studio.sitterlight");
    let message = |expected: Option<&str>| {
        serde_json::to_vec(&serde_json::json!({"op":"store","path":path,"expected":expected}))
            .unwrap()
    };
    let original = request(ROWAN, &message(None)).unwrap();
    let revised = request(
        ROWAN,
        br#"{"op":"apply","command":{"op":"edit","id":"jaw","value":32}}"#,
    )
    .unwrap();
    request(
        &revised,
        &message(Some(std::str::from_utf8(&original).unwrap())),
    )
    .unwrap();
    assert!(
        request(
            ROWAN,
            &message(Some(std::str::from_utf8(&original).unwrap()))
        )
        .is_err()
    );
    assert_eq!(storage::load(&path).unwrap().character().get("jaw"), 32);
}

#[test]
fn optional_style_names_are_in_control_order() {
    let info: Value =
        serde_json::from_slice(&request(ROWAN, br#"{"op":"view"}"#).unwrap()).unwrap();
    for control in &info["controls"].as_array().unwrap()[..] {
        let id = control["id"].as_str().unwrap();
        if let Some(options) = info["options"][id].as_array() {
            assert_eq!(options.len(), control["max"].as_u64().unwrap() as usize + 1);
        }
    }
    assert_eq!(info["options"]["iris"][3], "Umber");
}

#[test]
fn poses_and_rigged_export_are_inspection_only() {
    let info: Value =
        serde_json::from_slice(&request(ROWAN, br#"{"op":"view"}"#).unwrap()).unwrap();
    assert_eq!(info["previews"][2]["label"], "Smile");
    assert_eq!(info["previews"][3]["body"], true);
    assert_eq!(
        info["controls"].as_array().unwrap().len(),
        engine::CONTROLS.len()
    );
    assert!(
        request(
            ROWAN,
            br#"{"op":"render","width":512,"height":512,"preview":42}"#
        )
        .is_err()
    );
    let rigged = request(ROWAN, br#"{"op":"export","rigged":true}"#).unwrap();
    assert!(rigged.windows(8).any(|s| s == b"JOINTS_0"));
    let now: Value = serde_json::from_slice(&request(ROWAN, br#"{"op":"view"}"#).unwrap()).unwrap();
    assert_eq!(info["fingerprint"], now["fingerprint"]);
}

#[test]
fn invalid_drag_preview_is_rejected_before_rendering() {
    let error = request(
        ROWAN,
        br#"{"op":"render","width":512,"height":512,"drag":{"id":"height","value":128}}"#,
    )
    .unwrap_err();
    assert_eq!(
        error,
        engine::Character::default().set("height", 128).unwrap_err()
    );
}

#[test]
fn native_callback_with_a_small_stack_can_edit_and_export() {
    std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let edited = request(
                ROWAN,
                br#"{"op":"apply","command":{"op":"edit","id":"jaw","value":32}}"#,
            )
            .unwrap();
            let result = request(&edited, br#"{"op":"export"}"#).unwrap();
            assert!(result.starts_with(b"glTF"));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn native_import_preserves_edits_and_rejects_incomplete_messages() {
    let normalized = request(ROWAN, br#"{"op":"normalize"}"#).unwrap();
    assert_eq!(
        storage::decode(&normalized).unwrap(),
        storage::decode(ROWAN).unwrap()
    );
    assert!(request(ROWAN, br#"{"op":"apply"}"#).is_err());
    assert!(request(ROWAN, br#"{"op":"view","#).is_err());
}

#[test]
fn full_body_preview_rejects_out_of_range_zoom_before_gpu_initialization() {
    for zoom in [0.39, 3.01] {
        let message = serde_json::json!({
            "op": "render", "width": 256, "height": 256, "body": true, "zoom": zoom
        });
        assert_eq!(
            request(ROWAN, message.to_string().as_bytes()).unwrap_err(),
            "Invalid zoom"
        );
    }
}

#[path = "../src/simulator.rs"]
mod simulator;

#[test]
fn only_a_missing_simulator_adapter_triggers_software_preview() {
    let c = engine::Character::default();
    let v = graphics::View::default();
    let home = tempfile::tempdir().unwrap();
    let directory = home.path().join("Documents");
    assert!(simulator::resolve(|| Ok(vec![1]), &c, &v, 1, 1, Some(home.path())).is_err());
    std::fs::create_dir(&directory).unwrap();
    let report = || std::fs::read_to_string(directory.join("preview-path.txt")).unwrap();
    let probe = Some(home.path());
    assert_eq!(
        simulator::resolve(|| Ok(vec![1, 2]), &c, &v, 1, 1, probe).unwrap(),
        [1, 2]
    );
    assert!(report().starts_with("Metal"));
    assert_eq!(
        simulator::resolve(|| Err("GPU readback failed".into()), &c, &v, 1, 1, probe).unwrap_err(),
        "GPU readback failed"
    );
    let rgba = simulator::resolve(
        || Err("No suitable graphics adapter found; missing Metal".into()),
        &c,
        &v,
        1,
        1,
        probe,
    )
    .unwrap();
    assert!(report().starts_with("CPU"));
    assert_eq!(rgba.len(), 4);
    assert_eq!(rgba[3], 255);
}

#[test]
fn software_preview_tracks_shape_pose_lighting_and_camera() {
    let mut model = engine::Character::default();
    let mut view = graphics::View::default();
    let frame = |c: &engine::Character, v: &graphics::View| {
        simulator::resolve(
            || Err("No suitable graphics adapter found".into()),
            c,
            v,
            257,
            256,
            None,
        )
        .unwrap()
    };
    let front = frame(&model, &view);
    assert_eq!(front.len(), 257 * 256 * 4);
    assert!(front.as_chunks::<4>().0.iter().all(|p| p[3] == 255));
    let center = (128 * 257 + 128) * 4;
    assert_ne!(&front[..3], &front[center..center + 3]);
    assert!(front[center] > front[center + 2]);
    let differs = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(a, b)| a != b).count() > 100;
    model.set("jaw", 80).unwrap();
    let changed = frame(&model, &view);
    assert!(differs(&front, &changed));
    view.preview = graphics::Preview::Smile;
    assert!(differs(&changed, &frame(&model, &view)));
    let smiling = frame(&model, &view);
    view.yaw = 1.2;
    assert!(differs(&smiling, &frame(&model, &view)));
    view.light = 1;
    let profile = frame(&model, &view);
    assert!(differs(&changed, &profile));
    view.light = 2;
    assert!(differs(&profile, &frame(&model, &view)));
    let daylight = frame(&model, &view);
    view.clay = true;
    assert!(differs(&daylight, &frame(&model, &view)));
    assert!(differs(&front, &frame(&model, &graphics::View::body())));
}
