use super::{Fallible, STUDY, Sample};
use engine::{Command, Project};
use std::{fs, hint::black_box, path::Path, process, thread, time::Duration};

pub const CORE: &[&str] = &[
    "edit", "command", "replay", "encode", "save", "load", "startup", "idle", "extended", "limits",
];

pub fn measure(name: &str, rowan: &Project, scratch: &Path, round: usize) -> Fallible<Sample> {
    let mut row = Sample::new(name, round);
    let mut p = rowan.clone();
    let file = scratch.join("study.sitterlight");
    match name {
        "edit" | "command" | "extended" | "limits" => {
            let count = match name {
                "extended" => 1024,
                "limits" => 128,
                _ => 32,
            };
            if name == "limits" {
                for i in 1..16 {
                    p.fork(&format!("Study {i}"))?;
                }
                for i in 0..64 {
                    p.edit("jaw", i)?;
                }
            }
            let edits: Vec<_> = (0..count)
                .map(|i| Command::Edit {
                    id: "jaw".into(),
                    value: ((i % 201) as i16) - 100,
                })
                .collect();
            row.operations = count;
            row.time(|| {
                for edit in &edits {
                    if name == "command" {
                        p.apply(black_box(edit))?;
                    } else if let Command::Edit { id, value } = edit {
                        p.edit(id, black_box(*value))?;
                    }
                }
                Ok(())
            })?;
        }
        "encode" => {
            let data = row.time(|| storage::encode(&p))?;
            row.bytes = Some(data.len() as u64);
            p = storage::decode(&data)?;
        }
        "replay" => p = row.time(|| storage::decode(black_box(STUDY)))?,
        "save" => {
            let baseline = Project::default();
            storage::save(&file, &baseline, None)?;
            let expected = baseline.fingerprint();
            row.time(|| storage::save(&file, &p, Some(&expected)))?;
            row.bytes = Some(fs::metadata(&file).map_err(|e| e.to_string())?.len());
            p = storage::load(&file)?;
        }
        "load" => {
            storage::save(&file, &p, None)?;
            p = row.time(|| storage::load(&file))?;
            row.bytes = Some(fs::metadata(&file).map_err(|e| e.to_string())?.len());
        }
        "startup" => {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let result = row.time(|| {
                process::Command::new(exe)
                    .arg("--probe")
                    .output()
                    .map_err(|e| e.to_string())
            })?;
            if !result.status.success()
                || String::from_utf8_lossy(&result.stdout).trim() != p.fingerprint()
            {
                return Err("child startup failed".into());
            }
        }
        "idle" => row.time(|| {
            thread::sleep(Duration::from_millis(20));
            Ok(())
        })?,
        _ => return Err(format!("Unknown workload {name}")),
    }
    row.state = p.fingerprint();
    Ok(row)
}
