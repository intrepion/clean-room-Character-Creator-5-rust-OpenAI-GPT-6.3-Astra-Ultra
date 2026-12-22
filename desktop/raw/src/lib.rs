//! Sitterlight desktop editor. The visible layout is also the input hit map.
mod overlay;
pub use overlay::Overlay;
mod access;
mod files;
mod layout;
use engine::{CONTROLS, Character, Control, Project};
use graphics::View;
pub use layout::Frame;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    Slider(&'static str),
    Number(&'static str),
    Reset(&'static str),
    Choose(&'static str, i16),
    Group(&'static str),
    ResetGroup,
    Search,
    Clear,
    Scroll(i16),
    New,
    Open,
    Save,
    SaveAs,
    Rename,
    Compare,
    Export,
    Pose,
    Rigged,
    Next,
    Fork,
    Undo,
    Redo,
    Portrait,
    Body,
    Clay,
    Ortho,
    Light,
    Angle(i16),
    Field,
    Recent(usize),
    Confirm,
    Cancel,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(self, [x, y]: [f32; 2]) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    fn value(self, c: &Control, x: f32) -> i16 {
        c.min + (((x - self.x) / self.w).clamp(0., 1.) * f32::from(c.max - c.min)).round() as i16
    }
}

struct Prompt {
    action: Action,
    title: String,
    value: String,
    selected: bool,
    hint: String,
    recent: Vec<String>,
}

struct Drag {
    control: &'static Control,
    track: Rect,
    preview: Character,
}

#[derive(Default)]
pub struct Editor {
    project: Project,
    directory: PathBuf,
    recovery: Option<(PathBuf, String)>,
    file: Option<(PathBuf, String)>,
    status: String,
    focus: Option<Action>,
    hover: Option<Action>,
    group: Option<&'static str>,
    drag: Option<Drag>,
    prompt: Option<Prompt>,
    scroll: usize,
    search: String,
    comparing: bool,
    baseline: Character,
    pub view: View,
}

impl Editor {
    pub fn project(&self) -> &Project {
        &self.project
    }
    pub fn shown(&self) -> &Character {
        if self.comparing {
            return &self.baseline;
        }
        self.drag
            .as_ref()
            .map_or_else(|| self.project.character(), |d| &d.preview)
    }
    pub fn editing(&self) -> bool {
        self.prompt.is_some()
    }
    pub fn focused(&self) -> Option<Action> {
        self.focus
    }
    pub fn set_status(&mut self, status: String) {
        self.status = status;
    }

    fn ask(
        &mut self,
        action: Action,
        title: impl Into<String>,
        value: impl Into<String>,
        hint: impl Into<String>,
    ) {
        self.prompt = Some(Prompt {
            action,
            title: title.into(),
            value: value.into(),
            selected: true,
            hint: hint.into(),
            recent: Vec::new(),
        });
        self.focus = Some(if action == Action::New {
            Action::Confirm
        } else {
            Action::Field
        });
    }

    pub fn input(&mut self, text: &str) {
        if let Some(prompt) = &mut self.prompt {
            if prompt.selected {
                prompt.value.clear();
                prompt.selected = false;
            }
            if text == "\u{8}" {
                prompt.value.pop();
            } else if text.chars().all(|c| !c.is_control())
                && prompt.value.len() + text.len() < 2048
            {
                prompt.value.push_str(text);
            }
        }
    }

    fn filter(&self) -> impl Iterator<Item = &'static Control> + '_ {
        let group = self.group.unwrap_or("Face");
        CONTROLS.iter().filter(move |c| {
            if !self.search.is_empty() {
                c.label.to_lowercase().contains(&self.search)
                    || c.group.to_lowercase().contains(&self.search)
            } else if group == "Edited" {
                self.project.character().get(c.id) != c.default
            } else {
                c.group == group
            }
        })
    }

    pub fn submit(&mut self, value: &str) -> Result<(), String> {
        let Some(prompt) = &self.prompt else {
            return Ok(());
        };
        match prompt.action {
            Action::Rename => self.project.rename(value)?,
            Action::Fork => {
                let before = self.project.character().clone();
                self.project.fork(value)?;
                self.baseline = before;
            }
            Action::Search => {
                self.search = value.trim().to_lowercase();
                self.scroll = 0;
            }
            Action::Number(id) => self
                .project
                .edit(id, value.parse().map_err(|_| "Enter a whole number")?)?,
            other => {
                return self.submit_file(other, value);
            }
        }
        self.prompt = None;
        self.focus = None;
        self.status.clear();
        Ok(())
    }

    pub fn invoke(&mut self, action: Action) {
        use Action::*;
        if action == Cancel {
            self.prompt = None;
            self.drag = None;
            self.focus = None;
            self.status.clear();
            self.comparing = false;
            return;
        }
        if let Some(prompt) = &self.prompt {
            let input = match action {
                Confirm => Some(prompt.value.clone()),
                Recent(index) => prompt.recent.get(index).cloned(),
                Field => {
                    self.focus = Some(Field);
                    None
                }
                _ => None,
            };
            if let Some(input) = input
                && let Err(error) = self.submit(&input)
            {
                self.status = error;
            }
            return;
        }
        self.status.clear();
        if action == Compare {
            self.comparing = !self.comparing;
            return;
        }
        self.comparing = false;
        match action {
            Undo => {
                self.project.undo();
            }
            Redo => {
                self.project.redo();
            }
            Group(group) => {
                self.group = Some(group);
                self.search.clear();
                self.scroll = 0;
                if matches!(group, "Body" | "Clothing") {
                    self.frame_camera(body_view());
                } else if group != "Edited" && self.view.zoom < 0.5 {
                    self.frame_camera(View::default());
                }
            }
            Scroll(n) => {
                self.scroll = self
                    .scroll
                    .saturating_add_signed(n as isize)
                    .min(self.filter().count().saturating_sub(1));
            }
            Number(id) | Slider(id) => {
                let c = control(id);
                self.ask(
                    Number(id),
                    c.label,
                    self.shown().get(id).to_string(),
                    format!("Whole number from {} to {}", c.min, c.max),
                );
            }
            Choose(id, val) => self.set(id, val),
            Reset(id) => self.set(id, control(id).default),
            ResetGroup => {
                if let Err(e) = self.project.reset_group(self.group.unwrap_or("Face")) {
                    self.status = e;
                }
            }
            Search => self.ask(
                Search,
                "Search all controls",
                self.search.clone(),
                "Enter part of a group or control name",
            ),
            Clear => {
                self.search.clear();
                self.scroll = 0;
            }
            Rename => self.ask(
                Rename,
                "Rename variation",
                self.project.name().to_owned(),
                "Use a unique name up to 64 bytes",
            ),
            Fork => self.ask(
                Fork,
                "New variation",
                format!("Study {}", self.project.variations().len() + 1),
                "Keep a separate copy of the current character",
            ),
            Next => {
                self.baseline = self.project.character().clone();
                let n = self.project.variations().len();
                if let Err(e) = self.project.select((self.project.active() + 1) % n) {
                    self.status = e;
                }
            }
            Portrait => self.frame_camera(View::default()),
            Body => self.frame_camera(body_view()),
            Angle(n) => {
                self.view.yaw = (n as f32).to_radians();
                self.view.pitch = 0.;
            }
            Clay => self.view.clay = !self.view.clay,
            Light => self.view.light = (self.view.light + 1) % 3,
            Ortho => self.view.ortho = !self.view.ortho,
            Pose => {
                let sequence = graphics::Preview::ALL;
                let current = sequence
                    .iter()
                    .position(|p| *p == self.view.preview)
                    .unwrap();
                self.view.preview = sequence[(current + 1) % sequence.len()];
                if self.view.preview.full_length() {
                    self.frame_camera(body_view());
                    self.view.zoom = self.view.zoom.min(0.184);
                } else if self.view.preview == graphics::Preview::Rest {
                    self.frame_camera(View::default());
                }
            }
            New | Open | Save | SaveAs | Export | Rigged => self.file_command(action),
            Field | Recent(_) | Compare | Cancel | Confirm => {}
        }
    }

    fn frame_camera(&mut self, view: View) {
        self.view.center = view.center;
        self.view.pan = 0.;
        self.view.zoom = view.zoom;
    }

    pub fn hover(&mut self, target: Option<Action>) -> bool {
        if self.hover == target {
            return false;
        }
        self.hover = target;
        true
    }

    // A tab switch, scroll or modal dismissal can precede the next
    // redraw. Rebuild the hit map on press from the current editor.
    pub fn press(&mut self, previous: &Frame, p: [f32; 2]) -> Option<Action> {
        let [w, h] = previous.size;
        let f = self.frame(w, h);
        if !self.editing() {
            self.focus = None;
        }
        let action = f.hit(p)?;
        if let Action::Slider(id) = action {
            self.comparing = false;
            self.drag = Some(Drag {
                control: control(id),
                track: f.target(action).unwrap(),
                preview: self.project.character().clone(),
            });
            self.motion(p);
        } else {
            self.invoke(action);
        }
        Some(action)
    }

    pub fn begin_handle(&mut self, viewport: Rect, [x, y]: [f32; 2]) -> bool {
        if self.comparing {
            return false;
        }
        let Some(id) = graphics::pick(
            self.shown(),
            &self.view,
            (x - viewport.x) / viewport.w,
            (y - viewport.y) / viewport.h,
            viewport.w / viewport.h,
        ) else {
            return false;
        };
        let c = control(id);
        let value = self.shown().get(id);
        self.group = Some(c.group);
        self.search.clear();
        let index = self
            .filter()
            .position(|v| v.id == id)
            .unwrap_or_default()
            .saturating_sub(2);
        self.scroll = index;
        self.focus = Some(Action::Slider(id));
        let track = Rect {
            x: x - 200. * f32::from(value - c.min) / f32::from(c.max - c.min),
            w: 200.,
            ..Rect::default()
        };
        self.drag = Some(Drag {
            control: c,
            track,
            preview: self.project.character().clone(),
        });
        true
    }

    pub fn motion(&mut self, [x, _]: [f32; 2]) -> bool {
        if let Some(Drag {
            control: c,
            track: r,
            preview,
        }) = &mut self.drag
        {
            let value = r.value(c, x);
            if preview.get(c.id) != value {
                return preview.set(c.id, value).is_ok();
            }
        }
        false
    }

    pub fn release(&mut self) {
        if let Some(d) = self.drag.take() {
            self.set(d.control.id, d.preview.get(d.control.id));
        }
    }

    pub fn set(&mut self, id: &str, value: i16) {
        self.comparing = false;
        if let Err(message) = self.project.edit(id, value) {
            self.status = message;
        }
    }

    pub fn open(path: &Path) -> Result<Self, String> {
        let project = storage::load(path)?;
        Ok(Self {
            directory: path.parent().unwrap_or(Path::new(".")).to_owned(),
            file: Some((path.to_owned(), project.fingerprint())),
            baseline: project.character().clone(),
            project,
            ..Self::default()
        })
    }

    pub fn save_as(&mut self, path: &Path) -> Result<(), String> {
        let expected = self
            .file
            .as_ref()
            .filter(|f| f.0 == path)
            .map(|f| f.1.as_str());
        storage::save(path, &self.project, expected)?;
        self.file = Some((path.to_owned(), self.project.fingerprint()));
        self.status = format!("Saved {}", path.display());
        Ok(())
    }
}

fn control(id: &str) -> &'static Control {
    CONTROLS
        .iter()
        .find(|c| c.id == id)
        .expect("layout refers to an existing control")
}

// Reserve the lower part of the viewport for the inspection bar.
fn body_view() -> View {
    View {
        center: 0.44,
        zoom: 0.207,
        ..View::body()
    }
}
