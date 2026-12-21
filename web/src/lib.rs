//! The editor is independent of GPU availability. All edits and imports go through the
//! same public engine and storage surfaces used on desktop.
use engine::{CONTROLS, Project};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[derive(Default)]
pub struct Document(Project);

#[wasm_bindgen]
impl Document {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Document {
        Self::default()
    }
    pub fn controls(&self) -> String {
        serde_json::to_string(CONTROLS).expect("control metadata is serializable")
    }
    pub fn value(&self, id: &str) -> i16 {
        self.0.character().get(id)
    }
}

use graphics::{Studio, View};
use web_sys::HtmlCanvasElement;

#[wasm_bindgen]
pub struct Viewport {
    studio: Studio,
    camera: View,
}

#[wasm_bindgen]
impl Viewport {
    pub async fn open(canvas: HtmlCanvasElement, gl: bool) -> Result<Viewport, String> {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = if gl {
            wgpu::Backends::GL
        } else {
            if !wgpu::util::is_browser_webgpu_supported().await {
                return Err("WebGPU unavailable".into());
            }
            wgpu::Backends::BROWSER_WEBGPU
        };
        let instance = wgpu::Instance::new(desc);
        let (w, h) = (canvas.width(), canvas.height());
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas))
            .map_err(|e| e.to_string())?;
        let studio = Studio::new(instance, surface, w, h).await?;
        Ok(Self {
            studio,
            camera: View::default(),
        })
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        self.studio.resize(w, h)
    }
    pub fn render(&mut self, doc: &Document) -> Result<(), String> {
        self.studio.render(doc.0.character(), &self.camera)
    }
}

#[wasm_bindgen]
impl Document {
    pub fn edit(&mut self, id: &str, value: i16) -> Result<(), String> {
        self.0.edit(id, value)
    }
    pub fn undo(&mut self) -> bool {
        self.0.undo()
    }
    pub fn redo(&mut self) -> bool {
        self.0.redo()
    }
    pub fn can_undo(&self) -> bool {
        self.0.can_undo()
    }
    pub fn can_redo(&self) -> bool {
        self.0.can_redo()
    }
    pub fn reset(&mut self, group: &str) -> Result<(), String> {
        self.0.reset_group(group)
    }
    pub fn swatch(&self, id: &str, index: i16) -> Vec<u8> {
        graphics::swatch(id, index).to_vec()
    }
}

#[wasm_bindgen]
impl Viewport {
    /// Keep transient pointer samples outside the editable timeline.
    pub fn preview(&mut self, doc: &Document, id: &str, value: i16) -> Result<(), String> {
        let mut sample = doc.0.character().clone();
        sample.set(id, value)?;
        self.studio.render(&sample, &self.camera)
    }
}

#[wasm_bindgen(start)]
pub fn diagnostics() {
    std::panic::set_hook(Box::new(|panic| {
        web_sys::console::error_1(&panic.to_string().into())
    }));
}

#[wasm_bindgen]
impl Document {
    pub fn name(&self) -> String {
        self.0.name().to_owned()
    }
    pub fn rename(&mut self, name: &str) -> Result<(), String> {
        self.0.rename(name)
    }
    pub fn fork(&mut self, name: &str) -> Result<(), String> {
        self.0.fork(name)
    }
    pub fn variations(&self) -> Vec<String> {
        self.0.variations()
    }
    pub fn select(&mut self, index: usize) -> Result<(), String> {
        self.0.select(index)
    }
    pub fn active(&self) -> usize {
        self.0.active()
    }
    pub fn encode(&self) -> Result<Vec<u8>, String> {
        storage::encode(&self.0)
    }
    pub fn limit() -> usize {
        storage::MAX_BYTES
    }
    pub fn decode(bytes: &[u8]) -> Result<Document, String> {
        storage::decode(bytes).map(Document)
    }
}

#[wasm_bindgen]
impl Document {
    pub fn export(&self) -> Vec<u8> {
        graphics::glb(self.0.character())
    }
}
