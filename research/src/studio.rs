use super::{Environment, Fallible, Sample, hash, host};
use graphics::{Offscreen, glb, model};
use sitterlight::{Action, Editor, Frame, Overlay};
use std::{collections::BTreeMap, mem::size_of_val};

pub const NAMES: &[&str] = &[
    "mesh",
    "export",
    "input",
    "render",
    "full",
    "resize",
    "first-frame",
];
const SIZE: [u32; 2] = [1280, 800];

struct Canvas {
    renderer: Offscreen,
    overlay: Overlay,
}

fn viewport(frame: &Frame) -> [u32; 4] {
    let v = frame.viewport;
    [v.x, v.y, v.w, v.h].map(|x| x.round() as u32)
}

impl Canvas {
    fn create() -> Fallible<Self> {
        let renderer = pollster::block_on(Offscreen::new(SIZE))?;
        let overlay = Overlay::new(&renderer.device, Offscreen::FORMAT);
        Ok(Self { renderer, overlay })
    }
    fn paint(&mut self, editor: &Editor, size: [u32; 2]) -> Fallible<[u64; 2]> {
        self.renderer.resize(size)?;
        let frame = editor.frame(size[0] as f32, size[1] as f32);
        let bytes = self.overlay.prepare(
            &self.renderer.device,
            &self.renderer.queue,
            &frame,
            size,
            1.,
        );
        self.renderer.draw(
            editor.shown(),
            &editor.view,
            viewport(&frame),
            |enc, target| self.overlay.paint(enc, target),
        )?;
        Ok(bytes)
    }
}

pub struct Studio(Option<Canvas>);

impl Studio {
    pub fn start(
        names: &mut Vec<&str>,
        env: &mut Environment,
        missing: &mut BTreeMap<String, String>,
    ) -> Fallible<Self> {
        let requires = |name: &&str| matches!(*name, "full" | "render" | "resize" | "first-frame");
        if !names.iter().any(requires) {
            return Ok(Self(None));
        }
        match Canvas::create() {
            Ok(canvas) => {
                let a = &canvas.renderer.adapter;
                env.gpu = Some(format!(
                    "{:?} · {} · {:?} · {} {}",
                    a.device_type, a.name, a.backend, a.driver, a.driver_info
                ));
                env.resolution = Some(SIZE);
                env.vsync = Some(false);
                Ok(Self(Some(canvas)))
            }
            Err(reason) if names.len() > 1 => {
                for &name in names.iter().filter(|n| requires(n)) {
                    missing.insert(name.into(), reason.clone());
                }
                names.retain(|name| !requires(name));
                Ok(Self(None))
            }
            Err(reason) => Err(reason),
        }
    }

    pub fn measure(&mut self, name: &str, round: usize) -> Fallible<Sample> {
        let mut row = Sample::new(name, round);
        let mut editor = Editor::open(&host::root().join("fixtures/rowan.sitterlight"))?;
        let frame = editor.frame(SIZE[0] as f32, SIZE[1] as f32);
        let drag = |editor: &mut Editor| -> Fallible<()> {
            let track = frame
                .target(Action::Slider("jaw"))
                .ok_or("Jaw control absent")?;
            let point = |t: f32| [track.x + track.w * t, track.y + track.h * 0.5];
            editor.press(&frame, point(0.8));
            editor.motion(point(0.2));
            editor.release();
            Ok(())
        };
        match name {
            "mesh" => {
                let mesh = row.time(|| Ok(model(editor.shown())))?;
                row.bytes = Some(
                    (size_of_val(mesh.vertices.as_slice()) + size_of_val(mesh.indices.as_slice()))
                        as u64,
                );
            }
            "export" => {
                let bytes = row.time(|| Ok(glb(editor.shown())))?;
                row.bytes = Some(bytes.len() as u64);
                row.artifact = Some(hash(&bytes));
            }
            "input" => row.time(|| drag(&mut editor))?,
            "first-frame" => {
                let (_, uploads) = row.time(|| {
                    let mut canvas = Canvas::create()?;
                    let uploads = canvas.paint(&editor, SIZE)?;
                    Ok((canvas, uploads))
                })?;
                row.ui_instance_bytes = Some(uploads[0]);
                row.glyph_bytes = Some(uploads[1]);
            }
            _ => {
                let canvas = self.0.as_mut().ok_or("Adapter unavailable")?;
                canvas.paint(&editor, SIZE)?;
                if name == "render" {
                    row.time(|| {
                        canvas.renderer.draw(
                            editor.shown(),
                            &editor.view,
                            viewport(&frame),
                            |_, _| {},
                        )
                    })?;
                } else {
                    let [instances, glyphs] = row.time(|| {
                        let size = if name == "full" {
                            drag(&mut editor)?;
                            SIZE
                        } else {
                            [1024, 700]
                        };
                        canvas.paint(&editor, size)
                    })?;
                    row.ui_instance_bytes = Some(instances);
                    row.glyph_bytes = Some(glyphs);
                }
            }
        }
        if matches!(name, "full" | "input") && editor.shown().get("jaw") != -60 {
            return Err("Drag did not reach its endpoint".into());
        }
        row.state = editor.project().fingerprint();
        Ok(row)
    }
}
