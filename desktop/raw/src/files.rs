use super::*;
use std::{
    fs,
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};

impl Editor {
    pub fn in_directory(directory: PathBuf) -> Self {
        Self {
            directory,
            ..Self::default()
        }
    }

    pub fn dirty(&self) -> bool {
        self.file.as_ref().map_or_else(
            || self.project != Project::default(),
            |(_, hash)| self.project.fingerprint() != *hash,
        )
    }

    pub fn recovery_path(&self) -> Option<&Path> {
        self.recovery.as_ref().map(|(path, _)| path.as_path())
    }

    // Each session owns a unique draft. Conflicts with external writers remain visible.
    pub fn checkpoint(&mut self) -> Result<(), String> {
        if self.directory.as_os_str().is_empty() || (!self.dirty() && self.recovery.is_none()) {
            return Ok(());
        }
        let now = self.project.fingerprint();
        if self.recovery.as_ref().is_some_and(|(_, hash)| *hash == now) {
            return Ok(());
        }
        fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
        let path = self
            .recovery_path()
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| {
                let t = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                self.directory
                    .join(format!("Draft-{t}-{}.sitterlight", std::process::id()))
            });
        storage::save(
            &path,
            &self.project,
            self.recovery.as_ref().map(|(_, hash)| hash.as_str()),
        )?;
        self.recovery = Some((path, now));
        Ok(())
    }

    fn path(&self, value: &str, extension: &str) -> Result<PathBuf, String> {
        if value.trim().is_empty() {
            return Err("Enter a file name".into());
        }
        let mut path = self.directory.join(value.trim());
        if path.extension().is_none() {
            path.set_extension(extension);
        }
        Ok(path)
    }

    pub fn request_open(&mut self, path: &Path) {
        self.ask(
            Action::Open,
            "Open project",
            path.display().to_string(),
            "Continue editing from a project or backup",
        );
        if !self.dirty() {
            self.invoke(Action::Confirm);
        }
    }

    pub(super) fn file_command(&mut self, a: Action) {
        use Action::*;
        let folder = self.directory.display().to_string();
        let mut name = self.project.name().replace(['/', '\\', ':'], "-");
        if let Some((path, _)) = &self.file
            && let Some(stem) = path.file_stem()
        {
            name = stem.to_string_lossy().into_owned();
        }
        match a {
            New if self.dirty() => self.ask(
                New,
                "Start fresh?",
                "",
                "Your current edits will stay in the draft folder.",
            ),
            New => *self = Self::in_directory(self.directory.clone()),
            Open => {
                let recent = fs::read_dir(&self.directory)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|e| e.path().extension().is_some_and(|s| s == "sitterlight"))
                    .map(|e| (e.metadata().and_then(|m| m.modified()).ok(), e.file_name()))
                    .fold(Vec::new(), |mut newest, item| {
                        newest.push(item);
                        newest.sort_by_key(|a| std::cmp::Reverse(a.0));
                        newest.truncate(5);
                        newest
                    });
                let file = recent
                    .first()
                    .map(|e| e.1.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.ask(Open, "Open project", file, folder);
                if let Some(prompt) = self.prompt.as_mut() {
                    prompt.recent = recent
                        .into_iter()
                        .filter_map(|(_, name)| name.into_string().ok())
                        .collect();
                }
            }
            Save if self.file.is_some() => {
                let path = self.file.as_ref().unwrap().0.clone();
                if let Err(e) = self.save_as(&path) {
                    self.ask(
                        SaveAs,
                        "Save a separate copy",
                        format!("{name}-copy.sitterlight"),
                        e,
                    );
                }
            }
            Save | SaveAs => self.ask(
                SaveAs,
                "Save project",
                format!("{name}.sitterlight"),
                folder,
            ),
            Rigged => self.ask(
                Rigged,
                "Export rigged GLB",
                format!("{name}-rig.glb"),
                "Rest pose with skin weights, Blink and Smile",
            ),
            Export => self.ask(Export, "Export static GLB", format!("{name}.glb"), folder),
            _ => {}
        }
    }

    pub(super) fn submit_file(&mut self, action: Action, value: &str) -> Result<(), String> {
        use Action::*;
        match action {
            New | Open => {
                self.checkpoint()?;
                let mut next = if action == New {
                    Self::default()
                } else {
                    Self::open(&self.path(value, "sitterlight")?)?
                };
                next.directory = self.directory.clone();
                if next.file.as_ref().is_some_and(|f| {
                    f.0.extension().is_some_and(|s| s == "bak")
                        || f.0
                            .file_name()
                            .is_some_and(|n| n.to_string_lossy().starts_with("Draft-"))
                }) {
                    next.file = None;
                    next.status = "Recovered a copy. Save with a new name.".into();
                }
                *self = next;
            }
            SaveAs | Export | Rigged => {
                fs::create_dir_all(&self.directory).map_err(|e| e.to_string())?;
                if action == SaveAs {
                    self.save_as(&self.path(value, "sitterlight")?)?;
                } else {
                    let path = self.path(value, "glb")?;
                    let bytes = if action == Rigged {
                        graphics::rigged_glb(self.project.character())
                    } else {
                        graphics::glb(self.project.character())
                    };
                    let mut file = fs::File::create_new(&path).map_err(|e| e.to_string())?;
                    file.write_all(&bytes)
                        .and_then(|_| file.sync_all())
                        .map_err(|e| e.to_string())?;
                    self.status = format!("Exported {}", path.display());
                }
                self.prompt = None;
                self.focus = None;
            }
            _ => return Err("Unknown file action".into()),
        }
        Ok(())
    }
}
