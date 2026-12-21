//! Reproducible extended checks for scheduled and manual runs.
use engine::{CONTROLS, Project};
use storage::{decode, encode};

#[test]
#[ignore = "extended session and replay across multiple snapshot rollovers"]
fn long_edit_sessions_and_resumes_keep_matching_state() {
    let mut live = Project::default();
    let mut resumed = live.clone();
    let mut seed = 17_u32;
    for i in 0..100_000 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let control = CONTROLS[seed as usize % CONTROLS.len()];
        let span = (control.max - control.min + 1) as u32;
        let value = control.min + (seed.rotate_left(9) % span) as i16;
        for project in [&mut live, &mut resumed] {
            match i % 113 {
                9 => {
                    project.undo();
                }
                10 => {
                    project.redo();
                }
                11 => {
                    project.undo();
                }
                12 => {
                    project.reset_group(control.group).unwrap();
                }
                _ => project.edit(control.id, value).unwrap(),
            }
        }
        if i % 1_001 == 0 {
            resumed = decode(&encode(&resumed).unwrap()).unwrap();
            assert_eq!(resumed, live, "after input {i}");
        }
    }
    assert_eq!(resumed.fingerprint(), live.fingerprint());
}

#[test]
#[ignore = "bounded one-byte corpus over the shared file fixture"]
fn corruptions_are_rejected_or_replay_to_a_valid_state() {
    let original = include_bytes!("../../../fixtures/rowan.sitterlight");
    for i in 0..original.len() {
        for mask in [1, 2, 4, 8, 16, 32, 64, 128] {
            let mut sample = *original;
            sample[i] ^= mask;
            if let Ok(project) = decode(&sample) {
                let restored = decode(&encode(&project).unwrap()).unwrap();
                assert_eq!(restored, project);
            }
        }
        assert!(decode(&original[..i]).is_err());
    }
}
