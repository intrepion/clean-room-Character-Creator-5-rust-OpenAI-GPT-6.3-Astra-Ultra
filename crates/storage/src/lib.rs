//! Bounded Sitterlight documents shared by local and remote hosts.
use engine::{Project, Recording};
use serde::{Deserialize, Serialize};
#[cfg(not(target_arch = "wasm32"))]
mod local;
#[cfg(not(target_arch = "wasm32"))]
pub use local::{load, save};

pub const MAX_BYTES: usize = 2 * 1024 * 1024;

fn message(error: impl std::fmt::Display) -> String {
    error.to_string()
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Document {
    format: u16,
    rules: u16,
    log: u16,
    recording: Recording,
    fingerprint: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    predecessor_of: Option<String>,
}

pub fn encode(project: &Project) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&Document {
        format: 2,
        rules: 2,
        log: 1,
        recording: project.recording().clone(),
        fingerprint: project.fingerprint(),
        predecessor_of: None,
    })
    .map_err(message)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Legacy {
    format: u16,
    name: String,
    edits: Vec<(String, i16)>,
}

pub fn decode(bytes: &[u8]) -> Result<Project, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Project exceeds 2 MiB".into());
    }
    let document: Document = match serde_json::from_slice(bytes) {
        Ok(doc) => doc,
        Err(error) => {
            let old: Legacy = serde_json::from_slice(bytes).map_err(|_| message(error))?;
            if old.format != 0 || old.edits.len() > 256 {
                return Err("Invalid legacy project".into());
            }
            let mut p = Project::default();
            p.rename(&old.name)?;
            for (id, value) in old.edits {
                p.edit(&id, value)?;
            }
            return Ok(p);
        }
    };
    document.replay()
}

impl Document {
    fn replay(&self) -> Result<Project, String> {
        if !matches!((self.format, self.rules, self.log), (1, 1, 1) | (2, 2, 1)) {
            return Err("Unsupported format, rules or command log version".into());
        }
        let project = Project::replay(&self.recording)?;
        if project.fingerprint() != self.fingerprint {
            return Err("Mismatch at final checkpoint".into());
        }
        Ok(project)
    }
}
