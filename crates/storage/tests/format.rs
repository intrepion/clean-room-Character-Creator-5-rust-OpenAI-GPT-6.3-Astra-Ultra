use engine::Project;
use storage::{decode, encode};

#[test]
fn offline_project_restores_its_variations_and_reversible_edits() {
    let mut p = Project::default();
    p.edit("height", 168).unwrap();
    p.fork("Variation").unwrap();
    p.edit("jaw", -4).unwrap();
    p.undo();
    let mut restored = decode(&encode(&p).unwrap()).unwrap();
    assert_eq!(restored, p);
    assert!(restored.redo());
    assert_eq!(restored.character().get("jaw"), -4);
}

#[test]
fn importing_untrusted_data_rejects_unknown_versions_and_malformed_states() {
    let mut p = Project::default();
    p.edit("jaw", 25).unwrap();
    let mut doc: serde_json::Value = serde_json::from_slice(&encode(&p).unwrap()).unwrap();
    for key in ["format", "rules", "log"] {
        let saved = doc[key].clone();
        doc[key] = 99.into();
        assert!(decode(doc.to_string().as_bytes()).is_err());
        doc[key] = saved;
    }
    doc["recording"]["initial"]["variations"][0]["human"][0] = (-1).into();
    assert!(decode(doc.to_string().as_bytes()).is_err());
    for bytes in [&b"{"[..], &[], &vec![b' '; storage::MAX_BYTES + 1]] {
        assert!(decode(bytes).is_err());
    }
}

#[test]
fn reports_the_first_bad_checkpoint_and_rejects_a_truncated_history() {
    let mut p = Project::default();
    p.edit("jaw", 25).unwrap();
    p.edit("jaw", -15).unwrap();
    let mut doc: serde_json::Value = serde_json::from_slice(&encode(&p).unwrap()).unwrap();
    doc["recording"]["steps"][0]["command"]["value"] = 26.into();
    doc["recording"]["steps"][1]["command"]["value"] = 500.into();
    let failure = decode(doc.to_string().as_bytes()).unwrap_err();
    assert!(failure.contains("checkpoint 1"), "{failure}");
    doc["recording"]["steps"][0]["command"]["value"] = 25.into();
    assert!(
        decode(doc.to_string().as_bytes())
            .unwrap_err()
            .contains("checkpoint 2")
    );
    doc["recording"]["steps"].as_array_mut().unwrap().pop();
    assert!(decode(doc.to_string().as_bytes()).is_err());
}

#[test]
fn legacy_project_can_be_migrated_without_modifying_input() {
    let bytes = include_bytes!("../../../fixtures/legacy/portrait-v0.sitterlight");
    let project = decode(bytes).unwrap();
    assert_eq!(project.name(), "Rowan");
    assert_eq!(project.character().get("jaw"), -16);
    assert_eq!(project.character().get("height"), 180);
    let current = encode(&project).unwrap();
    assert_eq!(decode(&current).unwrap(), project);
    assert_ne!(current, bytes);
    assert!(decode(br#"{"format":0,"name":"Rowan","edits":[["height",1]]}"#).is_err());
}

#[test]
fn extra_arguments_on_a_recorded_undo_are_rejected() {
    let mut p = Project::default();
    p.edit("eyes", 24).unwrap();
    p.undo();
    let mut doc: serde_json::Value = serde_json::from_slice(&encode(&p).unwrap()).unwrap();
    doc["recording"]["steps"][1]["command"]["value"] = 55.into();
    assert!(decode(doc.to_string().as_bytes()).is_err());
}

#[test]
fn rejects_malformed_snapshots_even_when_no_later_command_uses_them() {
    use serde_json::{Value, json};
    let base: Value =
        serde_json::from_slice(include_bytes!("../../../fixtures/rowan.sitterlight")).unwrap();
    let variant = &base["recording"]["initial"]["variations"][0];
    for (pointer, value) in [
        ("/recording/initial/active", json!(1)),
        ("/recording/initial/variations", json!(vec![variant; 17])),
        ("/recording/initial/variations", json!([variant, variant])),
        ("/recording/initial/variations/0/name", json!(" ")),
        (
            "/recording/initial/variations/0/future",
            json!(vec![&variant["human"]; 65]),
        ),
        (
            "/recording/steps",
            json!(vec![&base["recording"]["steps"][0]; 512]),
        ),
        ("/recording/checkpoint", json!("invalid")),
    ] {
        let mut changed = base.clone();
        *changed.pointer_mut(pointer).unwrap() = value;
        let failure = decode(changed.to_string().as_bytes()).unwrap_err();
        let expected = match pointer {
            "/recording/checkpoint" => "Mismatch at checkpoint 0",
            "/recording/initial/variations/0/name" => "Use a name",
            "/recording/initial/variations/0/future" => "Invalid variation history",
            "/recording/initial/variations"
                if changed.pointer(pointer).unwrap().as_array().unwrap().len() == 2 =>
            {
                "Invalid variation history"
            }
            _ => "Invalid recording size",
        };
        assert!(failure.contains(expected), "{pointer}: {failure}");
    }
    for old in [
        json!({"format":2,"name":"Invalid","edits":[]}),
        json!({"format":0,"name":"Limit","edits":vec![("jaw",5);257]}),
    ] {
        assert!(decode(old.to_string().as_bytes()).is_err());
    }
}

#[test]
fn the_compacted_snapshot_restores_all_sixteen_variations_at_the_log_boundary() {
    let mut project = Project::default();
    for i in 1..16 {
        project.fork(&format!("Variation {i}")).unwrap();
    }
    for i in 15..512 {
        project.select(i % 2).unwrap();
    }
    let bytes = encode(&project).unwrap();
    let doc: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(doc["recording"]["steps"], serde_json::json!([]));
    assert_eq!(decode(&bytes).unwrap(), project);
}

#[test]
fn the_last_legacy_edit_is_applied_at_the_limit() {
    let bytes =
        serde_json::json!({"format":0,"name":"Limit","edits":vec![("hair",1);256]}).to_string();
    assert_eq!(decode(bytes.as_bytes()).unwrap().character().get("hair"), 1);
}

#[test]
fn old_studies_retain_checkpoints_through_new_control_round_trips() {
    let original = include_bytes!("../../../fixtures/studies/Eden.sitterlight");
    let mut p = decode(original).unwrap();
    assert_eq!(
        p.fingerprint(),
        "2926d3c8a3cbb92d88492d9cc929c6397bda532bc3040f44baed4dbe0433c2a4"
    );
    assert_eq!(p.character().get("lid_tilt"), 0);
    for id in ["lid_tilt", "nose_length", "brow_depth", "garment"] {
        let old = p.fingerprint();
        p.edit(id, 1).unwrap();
        assert_ne!(old, p.fingerprint());
        assert_eq!(decode(&encode(&p).unwrap()).unwrap(), p);
    }
    let encoded: serde_json::Value = serde_json::from_slice(&encode(&p).unwrap()).unwrap();
    assert_eq!(encoded["rules"], 2);
    assert_eq!(encoded["format"], 2);
    let mut invalid = encoded;
    invalid["recording"]["initial"]["variations"][0]["human"] = serde_json::json!([174]);
    assert!(decode(&serde_json::to_vec(&invalid).unwrap()).is_err());
}
