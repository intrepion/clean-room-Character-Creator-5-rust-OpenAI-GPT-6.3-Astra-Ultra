//! Build the CLI and run workspace tests in a disposable copy of the tracked sources.
use super::{Fallible, Sample, host};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, fs, path::Path, process::Command};

#[derive(Debug, Serialize, Deserialize)]
pub struct Inventory {
    root_dependencies: Option<String>,
    source_lines: BTreeMap<String, usize>,
    generated_lines: usize,
    rust_functions: usize,
    largest_rust_file_lines: usize,
    last_change: Option<String>,
    runner_bytes: Option<u64>,
}

pub fn inventory() -> Inventory {
    let mut source_lines = BTreeMap::new();
    let mut generated_lines = 0;
    let mut rust_functions = 0;
    let mut largest_rust_file_lines = 0;
    for file in host::command("git", &["ls-files"])
        .unwrap_or_default()
        .lines()
    {
        let path = host::root().join(file);
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let generated = file.ends_with("Cargo.lock") || file.ends_with("package-lock.json");
        if !generated
            && !matches!(
                ext,
                "rs" | "wgsl"
                    | "py"
                    | "sh"
                    | "mjs"
                    | "ts"
                    | "astro"
                    | "css"
                    | "swift"
                    | "kt"
                    | "proto"
                    | "html"
            )
        {
            continue;
        }
        if file.starts_with("results/") || path.is_symlink() {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let lines = text.lines().count();
        if generated {
            generated_lines += lines;
        } else {
            *source_lines.entry(ext.to_owned()).or_default() += lines;
            if ext == "rs" {
                rust_functions += text
                    .lines()
                    .filter(|line| line.trim_start().starts_with("fn ") || line.contains(" fn "))
                    .count();
                largest_rust_file_lines = largest_rust_file_lines.max(lines);
            }
        }
    }
    Inventory {
        root_dependencies: host::command(
            "cargo",
            &[
                "tree",
                "--offline",
                "--locked",
                "--workspace",
                "--prefix",
                "depth",
            ],
        )
        .map(|tree| tree.replace(&host::root().to_string_lossy().to_string(), ".")),
        source_lines,
        generated_lines,
        rust_functions,
        largest_rust_file_lines,
        last_change: host::command("git", &["log", "-1", "--shortstat", "--format="]),
        runner_bytes: env::current_exe()
            .and_then(fs::metadata)
            .ok()
            .map(|m| m.len()),
    }
}

fn copy_sources(dir: &Path) -> Fallible<()> {
    let paths = host::command(
        "git",
        &[
            "ls-files",
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            "crates",
            "fixtures",
        ],
    )
    .ok_or("Need a Git checkout for build measurements")?;
    for file in paths.lines() {
        let source = host::root().join(file);
        if source.is_symlink() {
            return Err("Symlink in build inputs".into());
        }
        let destination = dir.join(file);
        fs::create_dir_all(destination.parent().unwrap()).map_err(|e| e.to_string())?;
        fs::copy(source, destination).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn checked(command: &mut Command) -> Fallible<String> {
    let output = command.output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn cycle(dir: &Path, round: usize, expected: &str) -> Fallible<Vec<Sample>> {
    copy_sources(dir)?;
    let mut samples = Vec::new();
    for name in ["clean", "incremental", "tests"] {
        let mut row = Sample::new(name, round);
        let mut command = Command::new("cargo");
        // Nested coverage wrappers can redirect compiler artifacts into a shared
        // target. Restrict this exception to the instrumented test process.
        if env::var_os("CARGO_LLVM_COV").is_some() {
            for key in [
                "RUSTC_WORKSPACE_WRAPPER",
                "RUSTC_WRAPPER",
                "RUSTFLAGS",
                "CARGO_ENCODED_RUSTFLAGS",
                "LLVM_PROFILE_FILE",
                "CARGO_LLVM_COV",
            ] {
                command.env_remove(key);
            }
        }
        command
            .current_dir(dir)
            .env("CARGO_TARGET_DIR", dir.join("target"))
            .env("CARGO_INCREMENTAL", "1");
        if name == "incremental" {
            let source = dir.join("crates/headless/src/main.rs");
            let old = fs::read_to_string(&source).map_err(|e| e.to_string())?;
            fs::write(source, format!("{old}\n// incremental edit\n"))
                .map_err(|e| e.to_string())?;
        }
        if name == "tests" {
            command.args(["test", "--workspace"]);
        } else {
            command.args(["build", "-p", "headless"]);
        }
        command.args(["--locked", "--release", "--offline"]);
        row.time(|| checked(&mut command))?;
        let binary = dir
            .join("target/release")
            .join(format!("headless{}", env::consts::EXE_SUFFIX));
        row.bytes = Some(fs::metadata(&binary).map_err(|e| e.to_string())?.len());
        let result = checked(
            Command::new(binary)
                .current_dir(dir)
                .args(["replay", "fixtures/rowan.sitterlight"]),
        )?;
        if result.split_whitespace().next() != Some(expected) {
            return Err("Compiled CLI failed the replay checkpoint".into());
        }
        row.state = expected.into();
        samples.push(row);
    }
    Ok(samples)
}

pub fn measure(count: usize, warmups: usize, expected: &str) -> Fallible<Vec<Sample>> {
    let mut all = Vec::new();
    for pass in 0..count + warmups {
        eprintln!("Build cycle {} of {}", pass + 1, count + warmups);
        let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
        let rows = cycle(scratch.path(), pass.saturating_sub(warmups), expected)?;
        if pass >= warmups {
            all.extend(rows);
        }
    }
    Ok(all)
}
