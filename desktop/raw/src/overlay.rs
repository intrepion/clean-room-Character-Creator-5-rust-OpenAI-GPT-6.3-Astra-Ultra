//! One instanced draw on the studio surface. The glyph cache only uploads new masks.
use super::{Frame, layout::Draw};
use fontdue::{Font, Metrics};
use std::collections::HashMap;
use wgpu as gpu;
const EDGE: u32 = 2048;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Quad {
    rect: [f32; 4],
    transform: [f32; 4],
    ink: [f32; 4],
    glyph: [f32; 4],
}

#[derive(Clone, Copy)]
struct Glyph {
    x: u32,
    y: u32,
    m: Metrics,
}

struct Atlas {
    font: Font,
    entries: HashMap<(char, u32), Glyph>,
    texture: gpu::Texture,
    x: u32,
    y: u32,
    row: u32,
    uploaded: u64,
}

impl Atlas {
    fn glyph(&mut self, q: &gpu::Queue, c: char, size: u32) -> Glyph {
        *self.entries.entry((c, size)).or_insert_with(|| {
            let (m, bytes) = self.font.rasterize(c, size as f32);
            let w = m.width as u32;
            let h = m.height as u32;
            if self.x + w > EDGE {
                self.x = 0;
                self.y += self.row;
                self.row = 0;
            }
            let (x, y) = (self.x, self.y);
            self.row = self.row.max(h);
            self.x += w;
            if w > 0 && h > 0 && y + h <= EDGE {
                q.write_texture(
                    gpu::TexelCopyTextureInfo {
                        texture: &self.texture,
                        mip_level: 0,
                        origin: gpu::Origin3d { x, y, z: 0 },
                        aspect: gpu::TextureAspect::All,
                    },
                    &bytes,
                    gpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(w),
                        rows_per_image: None,
                    },
                    gpu::Extent3d {
                        width: w,
                        height: h,
                        depth_or_array_layers: 1,
                    },
                );
                self.uploaded += bytes.len() as u64;
            }
            Glyph { x, y, m }
        })
    }
}

pub struct Overlay {
    atlas: Atlas,
    pipeline: gpu::RenderPipeline,
    bind: gpu::BindGroup,
    instances: Vec<Quad>,
    buffer: gpu::Buffer,
    srgb: bool,
}

fn buffer(device: &gpu::Device, size: u64) -> gpu::Buffer {
    device.create_buffer(&gpu::BufferDescriptor {
        label: Some("Interface geometry"),
        size,
        usage: gpu::BufferUsages::VERTEX | gpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl Overlay {
    pub fn new(device: &gpu::Device, format: gpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(gpu::include_wgsl!("overlay.wgsl"));
        let pipeline=device.create_render_pipeline(&gpu::RenderPipelineDescriptor{
            label:Some("Studio controls"),layout:None,
            vertex:gpu::VertexState{
                module:&shader,entry_point:Some("vertex"),compilation_options:Default::default(),
                buffers:&[Some(gpu::VertexBufferLayout{
                    array_stride:size_of::<Quad>() as u64,step_mode:gpu::VertexStepMode::Instance,
                    attributes:&gpu::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4,3=>Float32x4],
                })]
            },
            fragment:Some(gpu::FragmentState{
                module:&shader,entry_point:Some("fragment"),compilation_options:Default::default(),
                targets:&[Some(gpu::ColorTargetState{format,blend:Some(gpu::BlendState::ALPHA_BLENDING),write_mask:gpu::ColorWrites::ALL})],
            }),
            primitive:Default::default(),depth_stencil:None,multisample:Default::default(),
            multiview_mask:None,cache:None,
        });
        let texture = device.create_texture(&gpu::TextureDescriptor {
            label: Some("Glyph atlas"),
            size: gpu::Extent3d {
                width: EDGE,
                height: EDGE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format: gpu::TextureFormat::R8Unorm,
            usage: gpu::TextureUsages::TEXTURE_BINDING | gpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let bind = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: gpu::BindingResource::TextureView(
                    &texture.create_view(&Default::default()),
                ),
            }],
        });
        let font = Font::from_bytes(
            include_bytes!("../fonts/AdwaitaSans-Regular.ttf") as &[u8],
            Default::default(),
        )
        .expect("bundled Adwaita Sans");
        Self {
            atlas: Atlas {
                texture,
                font,
                x: 0,
                y: 0,
                row: 0,
                entries: HashMap::new(),
                uploaded: 0,
            },
            pipeline,
            bind,
            buffer: buffer(device, 65536),
            instances: Vec::new(),
            srgb: matches!(
                format,
                gpu::TextureFormat::Rgba8UnormSrgb | gpu::TextureFormat::Bgra8UnormSrgb
            ),
        }
    }

    pub fn prepare(
        &mut self,
        device: &gpu::Device,
        q: &gpu::Queue,
        f: &Frame,
        [w, h]: [u32; 2],
        s: f32,
    ) -> [u64; 2] {
        let before = self.atlas.uploaded;
        if self.atlas.y > EDGE * 3 / 4 {
            self.atlas.x = 0;
            self.atlas.y = 0;
            self.atlas.row = 0;
            self.atlas.entries.clear();
        }
        self.instances.clear();
        let mut push = |rect: [f32; 4], angle: [f32; 2], col: u32, glyph: [f32; 4]| {
            let channel = |v: u32| {
                let c = (v & 255) as f32 / 255.;
                if !self.srgb {
                    c
                } else if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            let ink = [channel(col >> 16), channel(col >> 8), channel(col), 1.];
            let transform = [angle[0], angle[1], 2. / w as f32, -2. / h as f32];
            self.instances.push(Quad {
                rect,
                transform,
                ink,
                glyph,
            });
        };
        for item in &f.paint {
            match *item {
                Draw::Panel(r, radius, col) => {
                    let center = [
                        (r.x + 0.5 * r.w) * s,
                        (r.y + 0.5 * r.h) * s,
                        r.w * s / 2.,
                        r.h * s / 2.,
                    ];
                    push(
                        center,
                        [1., 0.],
                        col,
                        [0., 0., radius.min(r.w / 2.).min(r.h / 2.) * s, 0.],
                    );
                }
                Draw::Line([x, y], [u, v], thick, col) => {
                    let d = (u - x).hypot(v - y).max(0.01);
                    push(
                        [
                            (u + x) * s / 2.,
                            (v + y) * s / 2.,
                            (d + thick) * s / 2.,
                            thick * s / 2.,
                        ],
                        [(u - x) / d, (v - y) / d],
                        col,
                        [0., 0., thick * s / 2., 0.],
                    );
                }
                Draw::Label(r, size, col, ref text, center) => {
                    let pixels = (size * s).round().clamp(6., 84.) as u32;
                    let baseline = ((r.y + r.h * 0.5) * s + pixels as f32 * 0.36).round();
                    let mut width = 0.;
                    let mut glyphs = Vec::new();
                    for c in text.chars() {
                        let g = self.atlas.glyph(q, c, pixels);
                        if width + g.m.advance_width > r.w * s {
                            break;
                        }
                        width += g.m.advance_width;
                        glyphs.push(g);
                    }
                    let mut pen = r.x * s + if center { (r.w * s - width) / 2. } else { 0. };
                    for g in glyphs {
                        let m = g.m;
                        let ww = m.width as f32 / 2.;
                        let hh = m.height as f32 / 2.;
                        if ww > 0. && hh > 0. {
                            let x = pen.round() + m.xmin as f32 + ww;
                            let y = baseline - m.ymin as f32 - hh;
                            push(
                                [x, y, ww, hh],
                                [1., 0.],
                                col,
                                [g.x as f32, g.y as f32, -1., 0.],
                            );
                        }
                        pen += m.advance_width;
                    }
                }
            }
        }
        let data = bytemuck::cast_slice(&self.instances);
        let n = data.len() as u64;
        if n > self.buffer.size() {
            self.buffer = buffer(device, n.next_power_of_two());
        }
        q.write_buffer(&self.buffer, 0, data);
        [n, self.atlas.uploaded - before]
    }

    pub fn paint(&self, encoder: &mut gpu::CommandEncoder, target: &gpu::TextureView) {
        let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            color_attachments: &[Some(gpu::RenderPassColorAttachment {
                view: target,
                resolve_target: None,
                depth_slice: None,
                ops: gpu::Operations {
                    load: gpu::LoadOp::Load,
                    store: gpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_vertex_buffer(0, self.buffer.slice(..));
        pass.draw(0..6, 0..self.instances.len() as u32);
    }
}
