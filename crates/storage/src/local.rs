use super::{Document, MAX_BYTES, decode, encode, message};
use engine::Project;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tempfile::NamedTempFile;

fn read(path: &Path) -> Result<Vec<u8>, String> {
    if !path.is_file() {
        return Err(format!("Expected an existing file: {}", path.display()));
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(message)?
        .take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(message)?;
    if bytes.len() > MAX_BYTES {
        return Err("Project exceeds 2 MiB".into());
    }
    Ok(bytes)
}

pub fn load(path: &Path) -> Result<Project, String> {
    decode(&read(path)?)
}

fn stage(path: &Path, bytes: &[u8]) -> Result<NamedTempFile, String> {
    let mut temp =
        NamedTempFile::new_in(path.parent().ok_or("Expected file path")?).map_err(message)?;
    temp.write_all(bytes).map_err(message)?;
    temp.as_file().sync_all().map_err(message)?;
    Ok(temp)
}

fn sidecar(path: &Path, suffix: &str) -> Result<PathBuf, String> {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    let sidecar = PathBuf::from(name);
    if sidecar.is_symlink() {
        return Err(format!(
            "Cannot save with a symbolic link at {}",
            sidecar.display()
        ));
    }
    Ok(sidecar)
}

/// With no observed fingerprint, creation must fail if someone else saved first.
pub fn save(path: &Path, project: &Project, expected: Option<&str>) -> Result<(), String> {
    let temp = stage(path, &encode(project)?)?;
    if let Some(expected) = expected {
        // The sidecar stays in place so later writers lock the same file even
        // after the project file is atomically replaced.
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(sidecar(path, ".lock")?)
            .map_err(message)?;
        lock.try_lock()
            .map_err(|e| format!("Cannot lock project: {e}"))?;
        let mut original: Document = serde_json::from_slice(&read(path)?)
            .map_err(|_| "Save a new copy to preserve the original")?;
        if original.format != 2 {
            return Err("Save a separate copy to preserve the older format".into());
        }
        if original.predecessor_of.is_some() || path.is_symlink() {
            return Err("Save recovery copies and symbolic links to a new path".into());
        }
        if original.replay()?.fingerprint() != expected {
            return Err("Project changed on disk. Save a separate copy.".into());
        }
        let backup = sidecar(path, ".bak")?;
        if backup.try_exists().map_err(message)? {
            let prior: Document =
                serde_json::from_slice(&read(&backup)?).map_err(|_| "Unrecognized backup file")?;
            // A failed final rename can leave a backup of the active revision.
            let saved = prior.replay()?;
            if prior.predecessor_of.is_none()
                || (prior.predecessor_of.as_deref() != Some(expected)
                    && saved.fingerprint() != expected)
            {
                return Err("Different backup on disk. Save a separate copy.".into());
            }
        }
        original.predecessor_of = Some(project.fingerprint());
        let recovery = serde_json::to_vec(&original).map_err(message)?;
        stage(&backup, &recovery)?
            .persist(backup)
            .map_err(message)?;
        temp.persist(path).map_err(message)?;
    } else {
        temp.persist_noclobber(path).map_err(message)?;
    }
    Ok(())
}
