use super::{CONTROLS, Character, ORIGINAL_FIELDS};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const MAX_HISTORY: usize = 64;
const MAX_VARIATIONS: usize = 16;
const MAX_STEPS: usize = 512;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Variation {
    past: Vec<Character>,
    future: Vec<Character>,
    name: String,
    human: Character,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct State {
    variations: Vec<Variation>,
    active: usize,
}

impl Default for State {
    fn default() -> Self {
        Self {
            variations: vec![Variation {
                past: Vec::new(),
                future: Vec::new(),
                name: "Untitled".into(),
                human: Character::default(),
            }],
            active: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Edit { id: String, value: i16 },
    Reset { group: String },
    Fork { name: String },
    Rename { name: String },
    Select { index: usize },
    Undo {},
    Redo {},
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    command: Command,
    checkpoint: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recording {
    initial: State,
    checkpoint: String,
    steps: Vec<Step>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    state: State,
    recording: Recording,
}

impl Default for Project {
    fn default() -> Self {
        Self::from_state(State::default())
    }
}

impl Project {
    pub fn character(&self) -> &Character {
        &self.state.variations[self.state.active].human
    }
    pub fn name(&self) -> &str {
        &self.state.variations[self.state.active].name
    }
    pub fn active(&self) -> usize {
        self.state.active
    }
    pub fn variations(&self) -> Vec<String> {
        self.state
            .variations
            .iter()
            .map(|v| v.name.clone())
            .collect()
    }
    pub fn edit(&mut self, id: &str, value: i16) -> Result<(), String> {
        let mut next = self.character().clone();
        next.set(id, value)?;
        if &next != self.character() {
            self.replace(next);
            self.record(Command::Edit {
                id: id.to_owned(),
                value,
            });
        }
        Ok(())
    }

    fn replace(&mut self, next: Character) {
        let current = &mut self.state.variations[self.state.active];
        current.future.clear();
        if current.past.len() == MAX_HISTORY {
            current.past.remove(0);
        }
        current
            .past
            .push(std::mem::replace(&mut current.human, next));
    }

    pub fn fingerprint(&self) -> String {
        let mut hash = Sha256::new();
        // Retain existing fingerprints for every state representable by rules 1.
        let extended = self.state.variations.iter().any(|v| {
            std::iter::once(&v.human)
                .chain(&v.past)
                .chain(&v.future)
                .any(|h| {
                    h.0[ORIGINAL_FIELDS..] != [0; CONTROLS.len() - ORIGINAL_FIELDS]
                        || h.get("hair") > 2
                })
        });
        let (version, count) = if extended {
            (2, CONTROLS.len())
        } else {
            (1, ORIGINAL_FIELDS)
        };
        hash.update(b"Sitterlight\0");
        hash.update([version]);
        hash.update([self.state.active as u8, self.state.variations.len() as u8]);
        for variation in &self.state.variations {
            hash.update([variation.name.len() as u8]);
            hash.update(variation.name.as_bytes());
            hash.update([variation.past.len() as u8, variation.future.len() as u8]);
            for human in std::iter::once(&variation.human)
                .chain(&variation.past)
                .chain(&variation.future)
            {
                let mut bytes = [0; 2 * CONTROLS.len()];
                for (pair, value) in bytes.as_chunks_mut::<2>().0.iter_mut().zip(human.0) {
                    pair.copy_from_slice(&value.to_le_bytes());
                }
                hash.update(&bytes[..2 * count]);
            }
        }
        let mut output = String::with_capacity(64);
        for byte in hash.finalize() {
            use std::fmt::Write;
            write!(&mut output, "{byte:02x}").unwrap();
        }
        output
    }

    pub fn can_undo(&self) -> bool {
        !self.state.variations[self.state.active].past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.state.variations[self.state.active].future.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        let item = &mut self.state.variations[self.state.active];
        let Some(before) = item.past.pop() else {
            return false;
        };
        item.future.push(std::mem::replace(&mut item.human, before));
        self.record(Command::Undo {});
        true
    }
    pub fn redo(&mut self) -> bool {
        let item = &mut self.state.variations[self.state.active];
        let Some(after) = item.future.pop() else {
            return false;
        };
        item.past.push(std::mem::replace(&mut item.human, after));
        self.record(Command::Redo {});
        true
    }
    pub fn reset_group(&mut self, group: &str) -> Result<(), String> {
        let mut next = self.character().clone();
        let mut known = false;
        for (i, item) in CONTROLS.iter().enumerate() {
            if item.group == group {
                known = true;
                next.0[i] = item.default;
            }
        }
        if !known {
            return Err("Unknown control group".into());
        }
        if &next != self.character() {
            self.replace(next);
            self.record(Command::Reset {
                group: group.to_owned(),
            });
        }
        Ok(())
    }
    fn validate_name(name: &str) -> Result<(), String> {
        if name.is_empty()
            || name.len() > 64
            || name.trim() != name
            || name.chars().any(char::is_control)
        {
            return Err(
                "Use a name of 1–64 UTF-8 bytes without surrounding spaces or control characters"
                    .into(),
            );
        }
        Ok(())
    }
    fn check_name(&self, name: &str) -> Result<(), String> {
        Self::validate_name(name)?;
        if self.state.variations.iter().any(|v| v.name == name) {
            return Err("This name is already in use".into());
        }
        Ok(())
    }
    pub fn rename(&mut self, name: &str) -> Result<(), String> {
        if name == self.name() {
            return Ok(());
        }
        self.check_name(name)?;
        self.state.variations[self.state.active].name = name.into();
        self.record(Command::Rename {
            name: name.to_owned(),
        });
        Ok(())
    }
    pub fn fork(&mut self, name: &str) -> Result<(), String> {
        if self.state.variations.len() == MAX_VARIATIONS {
            return Err("Save a new project to create more than 16 variations".into());
        }
        self.check_name(name)?;
        self.state.variations.push(Variation {
            name: name.into(),
            human: self.character().clone(),
            past: vec![],
            future: vec![],
        });
        self.state.active = self.state.variations.len() - 1;
        self.record(Command::Fork {
            name: name.to_owned(),
        });
        Ok(())
    }
    pub fn select(&mut self, index: usize) -> Result<(), String> {
        if index >= self.state.variations.len() {
            return Err("Unknown variation".into());
        }
        if self.state.active != index {
            self.state.active = index;
            self.record(Command::Select { index });
        }
        Ok(())
    }
}

impl Project {
    fn from_state(state: State) -> Self {
        let mut project = Self {
            recording: Recording {
                initial: state.clone(),
                checkpoint: String::new(),
                steps: Vec::new(),
            },
            state,
        };
        project.recording.checkpoint = project.fingerprint();
        project
    }

    fn record(&mut self, command: Command) {
        let checkpoint = self.fingerprint();
        if self.recording.steps.len() + 1 == MAX_STEPS {
            self.recording = Recording {
                initial: self.state.clone(),
                checkpoint,
                steps: Vec::new(),
            };
        } else {
            self.recording.steps.push(Step {
                command,
                checkpoint,
            });
        }
    }

    pub fn apply(&mut self, command: &Command) -> Result<(), String> {
        match command {
            Command::Edit { id, value } => self.edit(id, *value),
            Command::Reset { group } => self.reset_group(group),
            Command::Fork { name } => self.fork(name),
            Command::Rename { name } => self.rename(name),
            Command::Select { index } => self.select(*index),
            Command::Undo {} => self
                .undo()
                .then_some(())
                .ok_or_else(|| "Nothing to undo".into()),
            Command::Redo {} => self
                .redo()
                .then_some(())
                .ok_or_else(|| "Nothing to redo".into()),
        }
    }

    pub fn recording(&self) -> &Recording {
        &self.recording
    }

    pub fn replay(recording: &Recording) -> Result<Self, String> {
        let state = &recording.initial;
        if state.variations.len() > MAX_VARIATIONS
            || state.active >= state.variations.len()
            || recording.steps.len() >= MAX_STEPS
        {
            return Err("Invalid recording size or active variation".into());
        }
        for (i, variation) in state.variations.iter().enumerate() {
            Self::validate_name(&variation.name)?;
            if variation.past.len() + variation.future.len() > MAX_HISTORY
                || state.variations[..i]
                    .iter()
                    .any(|v| v.name == variation.name)
            {
                return Err("Invalid variation history or duplicate name".into());
            }
        }
        let mut project = Self::from_state(state.clone());
        if project.recording.checkpoint != recording.checkpoint {
            return Err("Mismatch at checkpoint 0".into());
        }
        for (i, step) in recording.steps.iter().enumerate() {
            let number = i + 1;
            project
                .apply(&step.command)
                .map_err(|err| format!("Invalid command at checkpoint {number}: {err}"))?;
            if project.recording.steps.get(i) != Some(step) {
                return Err(format!("Mismatch at checkpoint {number}"));
            }
        }
        Ok(project)
    }
}
