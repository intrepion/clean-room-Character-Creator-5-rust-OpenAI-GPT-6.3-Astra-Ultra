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
        doc[key] = 2.into();
        assert!(decode(doc.to_string().as_bytes()).is_err());
        doc[key] = 1.into();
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
