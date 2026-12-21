//! Drive the same engine as the interactive clients without initializing graphics.
use engine::{CONTROLS, Project};
use std::process::ExitCode;

fn scenario(name: &str, edits: &[String]) -> Result<Project, String> {
    let mut project = Project::default();
    project.rename(name)?;
    for edit in edits {
        let (id, raw) = edit.split_once('=').ok_or("Use ID=VALUE for each edit")?;
        let value = raw.parse().map_err(|_| "Expected a signed integer")?;
        project.edit(id, value)?;
    }
    Ok(project)
}

const USAGE: &str = "Usage: headless controls | scenario NAME [ID=VALUE ...] | create PATH NAME [ID=VALUE ...] | validate PATH | replay PATH";

fn run(args: &[String]) -> Result<(), String> {
    let project = match args {
        [mode] if mode == "controls" => {
            for control in CONTROLS {
                println!(
                    "{} {}..={} default={} ({}, {})",
                    control.id,
                    control.min,
                    control.max,
                    control.default,
                    control.group,
                    control.label
                );
            }
            return Ok(());
        }
        [mode, name, edits @ ..] if mode == "scenario" => scenario(name, edits)?,
        [mode, path, name, edits @ ..] if mode == "create" => {
            let project = scenario(name, edits)?;
            storage::save(path.as_ref(), &project, None)?;
            project
        }
        [mode, path] if mode == "validate" || mode == "replay" => storage::load(path.as_ref())?,
        _ => return Err(USAGE.into()),
    };
    println!("{} {}", project.fingerprint(), project.name());
    for control in CONTROLS {
        let value = project.character().get(control.id);
        if value != control.default {
            println!("{}={value}", control.id);
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Sitterlight: {error}");
            ExitCode::FAILURE
        }
    }
}
