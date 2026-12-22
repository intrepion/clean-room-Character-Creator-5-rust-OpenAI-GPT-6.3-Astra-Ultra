//! Logical units. All pointer, keyboard and accessibility targets share these rectangles.
use super::*;
pub(crate) const PANEL: u32 = 0x202225;
const BG: u32 = 0x17191c;
const RAISED: u32 = 0x303337;
const EDGE: u32 = 0x414347;
const LIGHT: u32 = 0xf2efec;
const DIM: u32 = 0xabb0b8;
const COPPER: u32 = 0xf0ae81;
const SELECT: u32 = 0x40332c;
const CYAN: u32 = 0x84d7dd;
const TOOLS: [&str; 7] = ["Face", "Body", "Skin", "Eyes", "Hair", "Clothing", "Edited"];

#[derive(Debug)]
pub(crate) enum Draw {
    Panel(Rect, f32, u32),
    Line([f32; 2], [f32; 2], f32, u32),
    Label(Rect, f32, u32, String, bool),
}

#[derive(Default)]
pub struct Frame {
    pub(crate) size: [f32; 2],
    pub viewport: Rect,
    pub(crate) hits: Vec<(Action, Rect, String)>,
    pub(crate) paint: Vec<Draw>,
    pub(crate) focus: Option<Action>,
    hover: Option<Action>,
}

impl Frame {
    pub fn target(&self, action: Action) -> Option<Rect> {
        self.hits.iter().find(|h| h.0 == action).map(|h| h.1)
    }

    pub fn hit(&self, p: [f32; 2]) -> Option<Action> {
        self.hits
            .iter()
            .rev()
            .find(|h| h.1.contains(p))
            .map(|h| h.0)
    }

    fn panel(&mut self, r: Rect, radius: f32, color: u32) {
        self.paint.push(Draw::Panel(r, radius, color));
    }

    fn line(&mut self, a: [f32; 2], b: [f32; 2], width: f32, color: u32) {
        self.paint.push(Draw::Line(a, b, width, color));
    }

    fn label(&mut self, r: Rect, size: f32, color: u32, text: impl Into<String>) {
        self.paint
            .push(Draw::Label(r, size, color, text.into(), false));
    }

    fn center(&mut self, r: Rect, size: f32, color: u32, text: impl Into<String>) {
        self.paint
            .push(Draw::Label(r, size, color, text.into(), true));
    }

    fn bind(&mut self, a: Action, r: Rect, label: impl Into<String>) {
        self.hits.push((a, r, label.into()));
    }

    fn button(&mut self, r: Rect, a: Action, label: &str, selected: bool) {
        let hover = self.hover == Some(a);
        if hover || selected {
            self.panel(r, 6., if selected { SELECT } else { EDGE });
        }
        self.bind(a, r, label);
        self.center(r, 13., if selected { COPPER } else { LIGHT }, label);
    }

    fn emblem(&mut self, x: f32, y: f32) {
        self.panel(rect(x, y, 32., 34.), 10., COPPER);
        self.panel(rect(x + 1.6, y + 1.6, 28.8, 30.8), 8.5, PANEL);
        self.path(
            x,
            y,
            &[
                [10., 33.],
                [9., 27.],
                [17., 26.],
                [17., 23.],
                [14., 22.],
                [18., 21.],
                [18., 18.],
                [22., 18.],
                [18., 13.],
                [18., 8.],
                [23., 1.],
            ],
            COPPER,
        );
        self.path(x, y, &[[8., 14.], [11., 12.], [15., 12.]], COPPER);
    }

    fn path(&mut self, x: f32, y: f32, p: &[[f32; 2]], color: u32) {
        for pair in p.windows(2) {
            self.line(
                [x + pair[0][0], y + pair[0][1]],
                [x + pair[1][0], y + pair[1][1]],
                1.65,
                color,
            );
        }
    }

    fn icon(&mut self, id: &str, x: f32, y: f32, col: u32, bg: u32) {
        let path = |f: &mut Self, p: &[[f32; 2]]| f.path(x, y, p, col);
        let ring = |f: &mut Self, cx: f32, cy: f32, r: f32| {
            f.panel(rect(x + cx - r, y + cy - r, 2. * r, 2. * r), r, col);
            f.panel(
                rect(
                    x + cx - r + 1.6,
                    y + cy - r + 1.6,
                    2. * r - 3.2,
                    2. * r - 3.2,
                ),
                r - 1.6,
                bg,
            );
        };
        match id {
            "Face" => {
                path(
                    self,
                    &[
                        [3., 9.],
                        [4., 4.],
                        [8., 1.],
                        [16., 1.],
                        [20., 4.],
                        [21., 9.],
                        [19., 17.],
                        [14., 23.],
                        [10., 23.],
                        [5., 17.],
                        [3., 9.],
                    ],
                );
                path(self, &[[7., 9.], [9., 9.]]);
                path(self, &[[15., 9.], [17., 9.]]);
                path(self, &[[12., 10.], [11., 14.], [13., 14.]]);
                path(self, &[[10., 18.], [14., 18.]]);
            }
            "Body" => {
                ring(self, 12., 4., 3.);
                path(
                    self,
                    &[
                        [1., 9.],
                        [23., 9.],
                        [16., 12.],
                        [15., 16.],
                        [17., 23.],
                        [12., 17.],
                        [7., 23.],
                        [9., 16.],
                        [8., 12.],
                        [1., 9.],
                    ],
                );
            }
            "Skin" => {
                path(
                    self,
                    &[
                        [12., 1.],
                        [5., 11.],
                        [4., 16.],
                        [6., 20.],
                        [10., 22.],
                        [14., 22.],
                        [18., 20.],
                        [20., 16.],
                        [19., 11.],
                        [12., 1.],
                    ],
                );
                path(self, &[[8., 15.], [9., 17.], [11., 18.]]);
            }
            "Eyes" => {
                path(
                    self,
                    &[
                        [1., 12.],
                        [6., 6.],
                        [12., 4.],
                        [18., 6.],
                        [23., 12.],
                        [18., 18.],
                        [12., 20.],
                        [6., 18.],
                        [1., 12.],
                    ],
                );
                ring(self, 12., 12., 4.6);
            }
            "Hair" => {
                path(
                    self,
                    &[
                        [4., 22.],
                        [2., 13.],
                        [3., 6.],
                        [8., 2.],
                        [16., 2.],
                        [21., 6.],
                        [22., 13.],
                        [20., 22.],
                    ],
                );
                path(
                    self,
                    &[
                        [7., 21.],
                        [6., 13.],
                        [9., 8.],
                        [15., 5.],
                        [13., 10.],
                        [9., 14.],
                        [10., 19.],
                    ],
                );
                path(self, &[[16., 10.], [18., 14.], [17., 20.]]);
            }
            "Clothing" => path(
                self,
                &[
                    [8., 2.],
                    [10., 5.],
                    [14., 5.],
                    [16., 2.],
                    [23., 6.],
                    [21., 12.],
                    [18., 10.],
                    [18., 22.],
                    [6., 22.],
                    [6., 10.],
                    [3., 12.],
                    [1., 6.],
                    [8., 2.],
                ],
            ),
            "Edited" => {
                for (i, cx) in [8., 17., 10.].into_iter().enumerate() {
                    let cy = 5. + 7. * i as f32;
                    path(self, &[[2., cy], [22., cy]]);
                    ring(self, cx, cy, 3.);
                }
            }
            "Search" => {
                ring(self, 10., 10., 6.);
                path(self, &[[15., 15.], [20., 20.]]);
            }
            "Reset" => {
                path(self, &[[6., 5.], [5., 10.], [10., 10.]]);
                path(
                    self,
                    &[
                        [5., 10.],
                        [9., 6.],
                        [15., 6.],
                        [19., 10.],
                        [19., 15.],
                        [15., 19.],
                        [9., 19.],
                        [6., 16.],
                    ],
                );
            }
            _ => {}
        }
    }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

impl Editor {
    pub fn tab(&mut self, f: &Frame, reverse: bool) -> Option<Action> {
        let len = f.hits.len();
        if len == 0 {
            return None;
        }
        let index = f.hits.iter().position(|h| Some(h.0) == self.focus);
        let next = if reverse {
            (index.unwrap_or(0) + len - 1) % len
        } else {
            index.map_or(0, |i| (i + 1) % len)
        };
        self.focus = Some(f.hits[next].0);
        self.focus
    }

    pub fn frame(&self, w: f32, h: f32) -> Frame {
        let side = w - 316.;
        let mut f = Frame {
            size: [w, h],
            viewport: rect(84., 62., side - 84., h - 96.),
            focus: self.focus,
            hover: self.hover,
            ..Frame::default()
        };
        f.panel(rect(0., 0., w, 62.), 0., PANEL);
        f.panel(rect(0., 62., 84., h - 62.), 0., BG);
        f.panel(rect(side, 62., w - side, h - 62.), 0., PANEL);
        f.panel(rect(0., h - 34., w, 34.), 0., BG);
        f.line([0., 61.5], [w, 61.5], 1., EDGE);
        f.emblem(20., 14.);
        f.label(rect(63., 0., 116., 62.), 21., LIGHT, "Sitterlight");
        f.line([181., 17.], [181., 45.], 1., EDGE);
        for (i, (a, label)) in [
            (Action::New, "New"),
            (Action::Open, "Open"),
            (Action::Save, "Save"),
        ]
        .into_iter()
        .enumerate()
        {
            f.button(rect(192. + i as f32 * 57., 13., 55., 36.), a, label, false);
        }
        f.button(
            rect((w * 0.5 - 94.).max(368.), 13., 188., 36.),
            Action::Rename,
            self.project.name(),
            false,
        );
        f.button(rect(w - 355., 13., 54., 36.), Action::Undo, "Undo", false);
        f.button(rect(w - 300., 13., 54., 36.), Action::Redo, "Redo", false);
        f.line([w - 238., 17.], [w - 238., 45.], 1., EDGE);
        f.button(
            rect(w - 228., 13., 89., 36.),
            Action::Compare,
            if self.comparing { "Before" } else { "Compare" },
            self.comparing,
        );
        let export = rect(w - 127., 13., 107., 36.);
        f.panel(
            export,
            7.,
            if self.hover == Some(Action::Export) {
                0xf8c9a8
            } else {
                COPPER
            },
        );
        f.center(export, 14., BG, "Export GLB");
        f.bind(Action::Export, export, "Export GLB");

        let group = self.group.unwrap_or("Face");
        let step = ((h - 116.) / TOOLS.len() as f32).min(76.);
        for (i, name) in TOOLS.into_iter().enumerate() {
            let a = Action::Group(name);
            let r = rect(8., 72. + i as f32 * step, 68., step - 5.);
            let active = group == name;
            let bg = if active {
                SELECT
            } else if f.hover == Some(a) {
                RAISED
            } else {
                BG
            };
            let col = if active {
                COPPER
            } else if f.hover == Some(a) {
                LIGHT
            } else {
                DIM
            };
            f.panel(r, 9., bg);
            f.icon(name, 30., r.y + (r.h - 44.) * 0.5, col, bg);
            f.center(rect(8., r.y + r.h * 0.5 + 4., 68., 20.), 12., col, name);
            f.bind(a, r, name);
        }
        let left = side + 22.;
        f.label(rect(left, 77., 180., 30.), 21., LIGHT, group);
        if self.search.is_empty() && group != "Edited" {
            f.button(
                rect(w - 87., 76., 66., 30.),
                Action::ResetGroup,
                "Reset",
                false,
            );
        }
        let search = rect(left, 120., 272., 36.);
        f.panel(search, 7., BG);
        f.icon("Search", left + 7., 126., DIM, BG);
        f.label(
            rect(left + 38., 120., 171., 36.),
            13.,
            DIM,
            if self.search.is_empty() {
                "Search controls"
            } else {
                &self.search
            },
        );
        f.bind(
            Action::Search,
            rect(left, 120., 212., 36.),
            "Search controls",
        );
        if !self.search.is_empty() {
            f.button(rect(w - 81., 122., 56., 32.), Action::Clear, "Clear", false);
        }
        f.line([side, 174.], [w, 174.], 1., EDGE);

        let count = self.filter().count();
        let per_page = ((h - 281.) / 60.).floor().max(1.) as usize;
        let max = count.saturating_sub(per_page);
        let offset = self.scroll.min(max);
        if count == 0 {
            f.label(
                rect(left, 192., 257., 36.),
                14.,
                DIM,
                if group == "Edited" && self.search.is_empty() {
                    "Edits will appear here."
                } else {
                    "No matching controls."
                },
            );
        }
        for (i, c) in self.filter().skip(offset).take(per_page).enumerate() {
            let y = 185. + 60. * i as f32;

            let val = self.shown().get(c.id);
            let changed = val != c.default;
            f.label(rect(left, y, 176., 26.), 14., LIGHT, c.label);
            if let Some(palette) = options(c.id) {
                f.label(
                    rect(left + 149., y, 96., 26.),
                    13.,
                    COPPER,
                    palette[val as usize],
                );
                let size = 272. / palette.len() as f32;
                for (j, name) in palette.iter().enumerate() {
                    let action = Action::Choose(c.id, j as i16);
                    let r = rect(left + j as f32 * size, y + 27., size - 5., 27.);
                    if matches!(c.id, "hair" | "garment") {
                        f.panel(r, 5., RAISED);
                        f.button(r, action, name, val == j as i16);
                    } else {
                        let [red, green, blue] = graphics::swatch(c.id, j as i16);
                        let color = u32::from_be_bytes([0, red, green, blue]);
                        f.panel(
                            r,
                            6.,
                            if val == j as i16 {
                                COPPER
                            } else if self.hover == Some(action) {
                                LIGHT
                            } else {
                                EDGE
                            },
                        );
                        f.panel(rect(r.x + 2., r.y + 2., r.w - 4., r.h - 4.), 4., color);
                        f.bind(action, r, *name);
                    }
                }
                let reset = rect(w - 46., y, 26., 26.);
                f.icon("Reset", reset.x, reset.y + 1., DIM, PANEL);
                f.bind(Action::Reset(c.id), reset, format!("Reset {}", c.label));
                continue;
            }
            let chip = rect(w - 105., y, 52., 26.);
            f.panel(chip, 6., if changed { SELECT } else { RAISED });
            f.center(
                chip,
                13.,
                if changed { COPPER } else { LIGHT },
                val.to_string(),
            );
            f.bind(Action::Number(c.id), chip, format!("Set {}", c.label));
            let reset = rect(w - 46., y, 26., 26.);
            f.icon(
                "Reset",
                reset.x,
                reset.y + 1.,
                if changed { LIGHT } else { DIM },
                PANEL,
            );
            f.bind(Action::Reset(c.id), reset, format!("Reset {}", c.label));
            let track = rect(left, y + 28., 272., 24.);
            f.bind(Action::Slider(c.id), track, c.label);
            let pos = |v: i16| left + 272. * f32::from(v - c.min) / f32::from(c.max - c.min);
            let x = pos(val);
            let start = pos(c.default);
            f.panel(rect(left, y + 39., 272., 3.), 1.5, EDGE);
            f.panel(
                rect(start.min(x), y + 39., (x - start).abs(), 3.),
                1.5,
                COPPER,
            );
            f.panel(
                rect(x - 6., y + 34.5, 12., 12.),
                6.,
                if changed { COPPER } else { LIGHT },
            );
        }
        if max > 0 {
            f.panel(rect(w - 8., 184., 3., h - 282.), 1.5, RAISED);
            let height = (h - 282.) * per_page as f32 / count as f32;
            f.panel(
                rect(
                    w - 8.,
                    184. + offset as f32 * (h - 282. - height) / max as f32,
                    3.,
                    height,
                ),
                1.5,
                DIM,
            );
            f.button(
                rect(left, h - 95., 50., 25.),
                Action::Scroll(-(per_page as i16)),
                "Prev",
                false,
            );
            f.center(
                rect(left + 50., h - 95., 172., 25.),
                12.,
                DIM,
                format!("{}–{} of {}", offset + 1, offset + per_page, count),
            );
            f.button(
                rect(w - 72., h - 95., 50., 25.),
                Action::Scroll(per_page as i16),
                "Next",
                false,
            );
        }
        f.line([side, h - 66.], [w, h - 66.], 1., EDGE);
        let n = self.project.variations().len();
        if n > 1 {
            f.button(
                rect(left, h - 65., 132., 30.),
                Action::Next,
                &format!("Variant {} / {}  ›", self.project.active() + 1, n),
                false,
            );
        } else {
            f.label(rect(left, h - 65., 126., 30.), 12., DIM, "VARIATIONS");
        }
        f.button(
            rect(w - 150., h - 65., 132., 30.),
            Action::Fork,
            "+  New variation",
            false,
        );
        f.line([0., h - 34.], [w, h - 34.], 1., EDGE);
        let state = if self.dirty() {
            if self
                .recovery
                .as_ref()
                .is_some_and(|(_, hash)| *hash == self.project.fingerprint())
            {
                "Draft saved"
            } else {
                "Unsaved edits"
            }
        } else if self.file.is_some() {
            "Saved locally"
        } else {
            "Local project"
        };
        f.panel(
            rect(20., h - 20., 7., 7.),
            3.5,
            if self.dirty() { COPPER } else { CYAN },
        );
        f.label(rect(36., h - 34., 129., 34.), 12., LIGHT, state);
        let help = if self.comparing {
            "Before view   /   Click Compare to return"
        } else {
            "Drag to shape    ·    Right drag to orbit    ·    Scroll to zoom    ·    F portrait    ·    B body"
        };
        f.label(
            rect(174., h - 34., w - 198., 34.),
            12.,
            DIM,
            if self.status.is_empty() {
                help
            } else {
                &self.status
            },
        );
        self.viewport_controls(&mut f);
        self.draw_prompt(&mut f, w, h);
        if let Some(r) = self.focus.and_then(|a| f.target(a)) {
            for (a, b) in [
                ([r.x, r.y], [r.x + r.w, r.y]),
                ([r.x, r.y + r.h], [r.x + r.w, r.y + r.h]),
                ([r.x, r.y], [r.x, r.y + r.h]),
                ([r.x + r.w, r.y], [r.x + r.w, r.y + r.h]),
            ] {
                f.line(a, b, 1.5, CYAN);
            }
        }
        f
    }
}

fn options(id: &str) -> Option<&'static [&'static str]> {
    match id {
        "iris" => Some(&["Hazel", "Ocean", "Jade", "Umber", "Slate", "Amber"]),
        "hair_color" => Some(&["Espresso", "Chestnut", "Honey", "Copper", "Ash", "Silver"]),
        "outfit" => Some(&["Teal", "Clay", "Midnight", "Linen", "Wine", "Moss"]),
        "hair" => Some(&["Swept", "Crop", "Shaved", "Bob", "Coils"]),
        "garment" => Some(&["Rib", "Crew", "Jacket"]),
        _ => None,
    }
}

impl Editor {
    fn viewport_controls(&self, f: &mut Frame) {
        let r = f.viewport;
        let x = r.x + 18.;
        let y = r.y + 17.;
        let light = ["Studio", "Side", "Daylight"][self.view.light as usize];
        f.panel(rect(x, y, 123., 36.), 9., PANEL);
        f.button(
            rect(x + 3., y + 3., 117., 30.),
            Action::Light,
            &format!("{light} light  ›"),
            false,
        );
        let active = self.view.preview != graphics::Preview::Rest;
        f.panel(rect(x, y + 43., 123., 36.), 9., PANEL);
        let name = if active {
            self.view.preview.name()
        } else {
            "Pose"
        };
        f.button(
            rect(x + 3., y + 46., 117., 30.),
            Action::Pose,
            &format!("{name}  ›"),
            active,
        );
        let end = r.x + r.w - 177.;
        f.panel(rect(end + 36., y + 43., 123., 36.), 9., PANEL);
        f.button(
            rect(end + 39., y + 46., 117., 30.),
            Action::Rigged,
            "Rigged GLB",
            false,
        );
        f.panel(rect(end, y, 159., 36.), 9., PANEL);
        f.button(
            rect(end + 3., y + 3., 74., 30.),
            Action::Clay,
            "Clay",
            self.view.clay,
        );
        f.button(
            rect(end + 80., y + 3., 76., 30.),
            Action::Ortho,
            "Ortho",
            self.view.ortho,
        );
        let x = r.x + r.w / 2. - 217.;
        let y = r.y + r.h - 66.;
        f.panel(rect(x, y, 434., 44.), 12., PANEL);
        f.button(
            rect(x + 6., y + 5., 79., 34.),
            Action::Portrait,
            "Portrait",
            self.view.zoom >= 0.5,
        );
        f.button(
            rect(x + 87., y + 5., 58., 34.),
            Action::Body,
            "Body",
            self.view.zoom < 0.5,
        );
        f.line([x + 154., y + 10.], [x + 154., y + 34.], 1., EDGE);
        for (i, (label, angle)) in [("Front", 0), ("3/4", 45), ("Profile", 90), ("Back", 180)]
            .into_iter()
            .enumerate()
        {
            let active = (self.view.yaw.to_degrees().rem_euclid(360.) - angle as f32).abs() < 0.1;
            f.button(
                rect(x + 162. + i as f32 * 67., y + 5., 64., 34.),
                Action::Angle(angle),
                label,
                active,
            );
        }
    }
    fn draw_prompt(&self, f: &mut Frame, w: f32, h: f32) {
        let Some(prompt) = &self.prompt else { return };
        f.hits.clear();
        let x = (w - 504.) / 2.;
        let extra = prompt.recent.len() as f32 * 34.;
        let y = (h - 236. - extra) / 2.;
        f.panel(rect(x - 2., y - 2., 508., 240. + extra), 15., EDGE);
        f.panel(rect(x, y, 504., 236. + extra), 14., PANEL);
        f.label(rect(x + 24., y + 17., 456., 34.), 20., LIGHT, &prompt.title);
        f.label(rect(x + 24., y + 52., 456., 22.), 13., DIM, &prompt.hint);
        if prompt.action != Action::New {
            f.panel(
                rect(x + 24., y + 87., 456., 44.),
                6.,
                if prompt.selected { SELECT } else { BG },
            );
            f.bind(
                Action::Field,
                rect(x + 24., y + 87., 456., 44.),
                &prompt.title,
            );
            let value = if prompt.selected {
                prompt.value.clone()
            } else {
                format!("{}|", prompt.value)
            };
            let pos = value.char_indices().rev().nth(48).map_or(0, |p| p.0);
            f.label(rect(x + 36., y + 87., 436., 44.), 15., LIGHT, &value[pos..]);
        }
        f.label(
            rect(x + 24., y + 136., 457., 30.),
            13.,
            COPPER,
            &self.status,
        );
        for (index, label) in prompt.recent.iter().enumerate() {
            let row = rect(x + 24., y + 164. + index as f32 * 34., 456., 31.);
            let a = Action::Recent(index);
            let recovery = label.starts_with("Draft-");
            f.panel(row, 5., if f.hover == Some(a) { EDGE } else { RAISED });
            f.bind(a, row, label);
            f.label(rect(row.x + 10., row.y, 350., row.h), 13., LIGHT, label);
            f.label(
                rect(row.x + 366., row.y, 82., row.h),
                12.,
                if recovery { COPPER } else { CYAN },
                if recovery { "Recovery" } else { "Project" },
            );
        }
        let confirm = match prompt.action {
            Action::Open => "Open",
            Action::Export | Action::Rigged => "Export",
            Action::SaveAs => "Save",
            Action::Fork => "Create",
            Action::New => "Start fresh",
            _ => "Apply",
        };
        f.button(
            rect(x + 273., y + 178. + extra, 92., 36.),
            Action::Cancel,
            "Cancel",
            false,
        );
        f.button(
            rect(x + 373., y + 178. + extra, 107., 36.),
            Action::Confirm,
            confirm,
            true,
        );
    }
}
