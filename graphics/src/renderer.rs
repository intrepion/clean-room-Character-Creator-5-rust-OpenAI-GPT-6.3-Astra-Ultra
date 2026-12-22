use super::*;
use wgpu as gpu;

pub struct Studio {
    pub device: gpu::Device,
    pub queue: gpu::Queue,
    pub format: gpu::TextureFormat,
    surface: gpu::Surface<'static>,
    config: gpu::SurfaceConfiguration,
    scene: Scene,
}

async fn connect(
    instance: &gpu::Instance,
    surface: Option<&gpu::Surface<'_>>,
) -> Result<(gpu::Adapter, gpu::Device, gpu::Queue), String> {
    let adapter = instance
        .request_adapter(&gpu::RequestAdapterOptions {
            compatible_surface: surface,
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    let (device, queue) = adapter
        .request_device(&gpu::DeviceDescriptor {
            required_limits: gpu::Limits::downlevel_webgl2_defaults()
                .using_resolution(adapter.limits()),
            ..Default::default()
        })
        .await
        .map_err(|e| e.to_string())?;
    Ok((adapter, device, queue))
}

impl Studio {
    pub async fn new(
        instance: gpu::Instance,
        surface: gpu::Surface<'static>,
        w: u32,
        h: u32,
    ) -> Result<Self, String> {
        let (a, device, queue) = connect(&instance, Some(&surface)).await?;
        let config = surface
            .get_default_config(&a, w.max(1), h.max(1))
            .ok_or("Unsupported surface")?;
        let format = config.format;
        surface.configure(&device, &config);
        let scene = Scene::new(&device, format, config.width, config.height);
        Ok(Self {
            device,
            queue,
            format,
            surface,
            config,
            scene,
        })
    }
    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 || (self.config.width, self.config.height) == (w, h) {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        self.scene.attachments = Attachments::new(&self.device, w, h, self.format);
    }
    pub fn render(&mut self, c: &Character, v: &View) -> Result<(), String> {
        self.render_with(
            c,
            v,
            [0, 0, self.config.width, self.config.height],
            |_, _| {},
        )
    }
    pub fn render_with(
        &mut self,
        c: &Character,
        v: &View,
        rect: [u32; 4],
        overlay: impl FnOnce(&mut gpu::CommandEncoder, &gpu::TextureView),
    ) -> Result<(), String> {
        use gpu::CurrentSurfaceTexture as Frame;
        if rect[2] == 0
            || rect[3] == 0
            || rect[0].saturating_add(rect[2]) > self.config.width
            || rect[1].saturating_add(rect[3]) > self.config.height
        {
            return Err("Invalid viewport".into());
        }
        let mut frame = self.surface.get_current_texture();
        if matches!(frame, Frame::Outdated | Frame::Lost) {
            self.surface.configure(&self.device, &self.config);
            frame = self.surface.get_current_texture();
        }
        let frame = match frame {
            Frame::Success(f) | Frame::Suboptimal(f) => f,
            Frame::Timeout | Frame::Occluded => return Ok(()),
            _ => return Err("Surface lost. Reopen the viewport.".into()),
        };
        let target = frame.texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.scene.draw(
            (&self.device, &self.queue),
            (&mut encoder, &target),
            c,
            v,
            rect,
        );
        overlay(&mut encoder, &target);
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
        Ok(())
    }
}

// Resolve the colour attachment directly to the presentation target.
// Depth and multisample colour need not be stored beyond the pass.
const SAMPLES: u32 = 4;
struct Attachments {
    depth: gpu::TextureView,
    color: gpu::TextureView,
}
impl Attachments {
    fn new(device: &gpu::Device, w: u32, h: u32, format: gpu::TextureFormat) -> Self {
        let view = |format| {
            texture(
                device,
                w,
                h,
                format,
                gpu::TextureUsages::RENDER_ATTACHMENT,
                SAMPLES,
            )
            .create_view(&Default::default())
        };
        Self {
            depth: view(gpu::TextureFormat::Depth24Plus),
            color: view(format),
        }
    }
}

fn texture(
    device: &gpu::Device,
    w: u32,
    h: u32,
    format: gpu::TextureFormat,
    usage: gpu::TextureUsages,
    sample_count: u32,
) -> gpu::Texture {
    device.create_texture(&gpu::TextureDescriptor {
        label: None,
        size: gpu::Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: gpu::TextureDimension::D2,
        format,
        usage,
        texture_binding_view_dimension: None,
        view_formats: &[],
    })
}

struct Geometry {
    preview: Preview,
    character: Character,
    vertices: gpu::Buffer,
    indices: gpu::Buffer,
    count: u32,
}
// A cached depth image from the key light. Orbiting the camera and
// changing the output size can reuse it without resubmitting the mesh.
struct Shadow {
    depth: gpu::TextureView,
    pipeline: gpu::RenderPipeline,
    light: gpu::BindGroup,
    sampling: gpu::BindGroup,
    cached: Option<(u32, bool)>,
}

impl Shadow {
    const SIZE: u32 = 1536;
    fn new(
        device: &gpu::Device,
        shader: &gpu::ShaderModule,
        portrait: &gpu::RenderPipeline,
        uniforms: &gpu::Buffer,
    ) -> Self {
        let depth = texture(
            device,
            Self::SIZE,
            Self::SIZE,
            gpu::TextureFormat::Depth24Plus,
            gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::TEXTURE_BINDING,
            1,
        )
        .create_view(&Default::default());
        let sampler = device.create_sampler(&gpu::SamplerDescriptor {
            mag_filter: gpu::FilterMode::Linear,
            min_filter: gpu::FilterMode::Linear,
            compare: Some(gpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some("Key depth"),
            layout: None,
            vertex: gpu::VertexState {
                module: shader,
                entry_point: Some("caster"),
                compilation_options: Default::default(),
                buffers: &[Some(gpu::VertexBufferLayout {
                    array_stride: size_of::<Vertex>() as u64,
                    step_mode: gpu::VertexStepMode::Vertex,
                    attributes: &gpu::vertex_attr_array![0=>Float32x3],
                })],
            },
            primitive: Default::default(),
            depth_stencil: Some(gpu::DepthStencilState {
                format: gpu::TextureFormat::Depth24Plus,
                depth_write_enabled: Some(true),
                depth_compare: Some(gpu::CompareFunction::LessEqual),
                stencil: Default::default(),
                bias: gpu::DepthBiasState {
                    constant: 2,
                    slope_scale: 1.5,
                    clamp: 0.,
                },
            }),
            multisample: Default::default(),
            fragment: None,
            multiview_mask: None,
            cache: None,
        });
        let light = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let sampling = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &portrait.get_bind_group_layout(1),
            entries: &[
                gpu::BindGroupEntry {
                    binding: 0,
                    resource: gpu::BindingResource::TextureView(&depth),
                },
                gpu::BindGroupEntry {
                    binding: 1,
                    resource: gpu::BindingResource::Sampler(&sampler),
                },
            ],
        });
        Self {
            depth,
            pipeline,
            light,
            sampling,
            cached: None,
        }
    }

    fn record(&mut self, encoder: &mut gpu::CommandEncoder, geo: &Geometry, key: (u32, bool)) {
        if self.cached == Some(key) {
            return;
        }
        let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            label: Some("Key depth"),
            depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                view: &self.depth,
                depth_ops: Some(gpu::Operations {
                    load: gpu::LoadOp::Clear(1.),
                    store: gpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.light, &[]);
        pass.set_vertex_buffer(0, geo.vertices.slice(..));
        pass.set_index_buffer(geo.indices.slice(..), gpu::IndexFormat::Uint32);
        // Omit the background triangle.
        pass.draw_indexed(0..geo.count - 3, 0, 0..1);
        self.cached = Some(key);
    }
}
struct Scene {
    shadow: Shadow,
    pipeline: gpu::RenderPipeline,
    uniforms: gpu::Buffer,
    bind: gpu::BindGroup,
    attachments: Attachments,
    patterns: MeshCache,
    geo: Option<Geometry>,
    srgb: bool,
}
impl Scene {
    fn new(device: &gpu::Device, format: gpu::TextureFormat, w: u32, h: u32) -> Self {
        let shader = device.create_shader_module(gpu::include_wgsl!("studio.wgsl"));
        let pipeline=device.create_render_pipeline(&gpu::RenderPipelineDescriptor{
            label:Some("Portrait"),layout:None,
            vertex:gpu::VertexState{
                module:&shader,entry_point:Some("vertex"),compilation_options:Default::default(),
                buffers:&[Some(gpu::VertexBufferLayout{
                    array_stride:size_of::<Vertex>() as u64,step_mode:gpu::VertexStepMode::Vertex,
                    attributes:&gpu::vertex_attr_array![0=>Float32x3,1=>Float32x3,2=>Float32x3,3=>Float32,4=>Snorm16x4],
                })]
            },
            primitive:Default::default(),
            depth_stencil:Some(gpu::DepthStencilState{
                format:gpu::TextureFormat::Depth24Plus,depth_write_enabled:Some(true),depth_compare:Some(gpu::CompareFunction::LessEqual),
                stencil:Default::default(),bias:Default::default(),
            }),
            multisample:gpu::MultisampleState{count:SAMPLES,..Default::default()},
            fragment:Some(gpu::FragmentState{
                module:&shader,entry_point:Some("fragment"),compilation_options:Default::default(),
                targets:&[Some(format.into())],
            }),
            multiview_mask:None,cache:None,
        });
        let uniforms = device.create_buffer(&gpu::BufferDescriptor {
            label: None,
            size: 224,
            mapped_at_creation: false,
            usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::UNIFORM,
        });
        let bind = device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[gpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        Self {
            shadow: Shadow::new(device, &shader, &pipeline, &uniforms),
            pipeline,
            uniforms,
            bind,
            attachments: Attachments::new(device, w, h, format),
            patterns: MeshCache::default(),
            geo: None,
            srgb: matches!(
                format,
                gpu::TextureFormat::Bgra8UnormSrgb | gpu::TextureFormat::Rgba8UnormSrgb
            ),
        }
    }
    fn draw(
        &mut self,
        (device, queue): (&gpu::Device, &gpu::Queue),
        (encoder, target): (&mut gpu::CommandEncoder, &gpu::TextureView),
        c: &Character,
        v: &View,
        rect: [u32; 4],
    ) {
        let [x, y, w, h] = rect.map(|n| n as f32);
        let (camera, eye) = v.camera(value(c, "height"), w / h);
        let mut data = [0.; 56];
        data[..16].copy_from_slice(&camera.to_cols_array());
        data[16..19].copy_from_slice(&eye.to_array());
        data[19] = v.light as f32;
        data[20] = if v.clay { 1. } else { 0. };
        data[21] = if self.srgb { 1. } else { 0. };
        data[22] = value(c, "roughness");
        data[23] = w / h;
        data[24..28].copy_from_slice(&[x, y, w, h]);
        let key = match v.light {
            0 => vec3(-0.73, 0.81, 0.87),
            1 => vec3(0.92, 0.28, 0.23),
            _ => vec3(-0.25, 0.45, 1.),
        }
        .normalize();
        let portrait = v.zoom > 0.55 && v.center > 0.8;
        let height = value(c, "height");
        let (focus, r) = if portrait {
            (0.905, 0.202)
        } else {
            (0.5, 0.68)
        };
        let center = Vec3::Y * height * focus;
        let radius = height * r;
        let right = Vec3::Y.cross(key).normalize();
        let row = |axis: Vec3| axis.extend(-axis.dot(center));
        let sun = glam::Mat4::from_rows(
            row(right / radius),
            row(key.cross(right) / radius),
            row(-key / 6.) + glam::Vec4::W * 0.5,
            glam::Vec4::W,
        );
        data[28..44].copy_from_slice(&sun.to_cols_array());
        data[44..48].copy_from_slice(&key.extend(2. * radius / Shadow::SIZE as f32).to_array());
        // Convert world metres back to the authored millimetre frame.
        // Keep the same pattern when the character's height changes.
        data[48..52].copy_from_slice(&[
            1740. / height,
            1. / (1. + 0.105 * value(c, "head")),
            value(c, "age"),
            value(c, "warmth"),
        ]);
        data[52..].copy_from_slice(&[
            30.5 + 4.5 * value(c, "spacing"),
            1. + 0.14 * value(c, "eyes"),
            3.5 * value(c, "asymmetry"),
            c.get("garment") as f32,
        ]);
        queue.write_buffer(&self.uniforms, 0, bytemuck::cast_slice(&data));
        if self
            .geo
            .as_ref()
            .is_none_or(|g| g.character != *c || g.preview != v.preview)
        {
            self.shadow.cached = None;
            let mut mesh = self.patterns.posed(c, v.preview);
            let base = mesh.vertices.len() as u32;
            for p in [[-1., -1., 1.], [3., -1., 1.], [-1., 3., 1.]] {
                mesh.vertices.push(Vertex {
                    position: p,
                    normal: [0., 0., 1.],
                    color: [0.; 3],
                    material: -1.,
                    detail: [0; 4],
                });
            }
            mesh.indices.extend([base, base + 1, base + 2]);
            let vertices = bytemuck::cast_slice::<_, u8>(&mesh.vertices);
            let indices = bytemuck::cast_slice::<_, u8>(&mesh.indices);
            let count = mesh.indices.len() as u32;
            let buffer = |usage, size| {
                device.create_buffer(&gpu::BufferDescriptor {
                    label: None,
                    size,
                    usage: gpu::BufferUsages::COPY_DST | usage,
                    mapped_at_creation: false,
                })
            };
            if let Some(old) = &mut self.geo
                && old.vertices.size() == vertices.len() as u64
                && old.count == count
            {
                queue.write_buffer(&old.vertices, 0, vertices);
                // Layered garments and hair can both change the topology.
                if old.character.get("hair") != c.get("hair")
                    || old.character.get("garment") != c.get("garment")
                {
                    queue.write_buffer(&old.indices, 0, indices);
                }
                old.character = c.clone();
                old.preview = v.preview;
            } else {
                let geo = Geometry {
                    preview: v.preview,
                    character: c.clone(),
                    vertices: buffer(gpu::BufferUsages::VERTEX, vertices.len() as u64),
                    indices: buffer(gpu::BufferUsages::INDEX, indices.len() as u64),
                    count,
                };
                queue.write_buffer(&geo.vertices, 0, vertices);
                queue.write_buffer(&geo.indices, 0, indices);
                self.geo = Some(geo);
            }
        }
        let geo = self.geo.as_ref().unwrap();
        self.shadow.record(encoder, geo, (v.light, portrait));
        let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            color_attachments: &[Some(gpu::RenderPassColorAttachment {
                view: &self.attachments.color,
                resolve_target: Some(target),
                depth_slice: None,
                ops: gpu::Operations {
                    load: gpu::LoadOp::Clear(gpu::Color::BLACK),
                    store: gpu::StoreOp::Discard,
                },
            })],
            depth_stencil_attachment: Some(gpu::RenderPassDepthStencilAttachment {
                view: &self.attachments.depth,
                depth_ops: Some(gpu::Operations {
                    load: gpu::LoadOp::Clear(1.),
                    store: gpu::StoreOp::Discard,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_viewport(x, y, w, h, 0., 1.);
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind, &[]);
        pass.set_bind_group(1, &self.shadow.sampling, &[]);
        pass.set_vertex_buffer(0, geo.vertices.slice(..));
        pass.set_index_buffer(geo.indices.slice(..), gpu::IndexFormat::Uint32);
        pass.draw_indexed(0..geo.count, 0, 0..1);
    }
}

/// Offscreen acceptance evidence. Interactive presentation never reads pixels back.
#[cfg(not(target_arch = "wasm32"))]
pub async fn snapshot(c: &Character, v: &View, w: u32, h: u32) -> Result<Vec<u8>, String> {
    if !(1..=4096).contains(&w) || !(1..=4096).contains(&h) {
        return Err("Invalid image size".into());
    }
    // The iOS Simulator reports indirect buffer selectors, then aborts on
    // wgpu 31's device probe. The scene uses direct draws on every platform.
    #[cfg(all(target_os = "ios", target_env = "sim"))]
    let instance = {
        let mut descriptor = gpu::InstanceDescriptor::new_without_display_handle();
        descriptor
            .flags
            .insert(gpu::InstanceFlags::STRICT_WEBGPU_COMPLIANCE);
        gpu::Instance::new(descriptor)
    };
    #[cfg(not(all(target_os = "ios", target_env = "sim")))]
    let instance = gpu::Instance::default();
    let (_, device, queue) = connect(&instance, None).await?;
    let format = gpu::TextureFormat::Rgba8UnormSrgb;
    let image = texture(
        &device,
        w,
        h,
        format,
        gpu::TextureUsages::RENDER_ATTACHMENT | gpu::TextureUsages::COPY_SRC,
        1,
    );
    let target = image.create_view(&Default::default());
    let mut scene = Scene::new(&device, format, w, h);
    let mut encoder = device.create_command_encoder(&Default::default());
    scene.draw(
        (&device, &queue),
        (&mut encoder, &target),
        c,
        v,
        [0, 0, w, h],
    );
    let stride = (w * 4).next_multiple_of(256);
    let buffer = device.create_buffer(&gpu::BufferDescriptor {
        label: None,
        size: u64::from(stride * h),
        usage: gpu::BufferUsages::COPY_DST | gpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        image.as_image_copy(),
        gpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: gpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        image.size(),
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(gpu::MapMode::Read, move |e| {
        let _ = tx.send(e);
    });
    device
        .poll(gpu::PollType::wait_indefinitely())
        .map_err(|e| e.to_string())?;
    rx.recv()
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let view = slice.get_mapped_range().map_err(|e| e.to_string())?;
    Ok(view
        .chunks_exact(stride as usize)
        .flat_map(|line| &line[..w as usize * 4])
        .copied()
        .collect())
}

/// Repeated, completed draws for measuring the studio pipeline. The caller owns
/// any overlay. No surface, presentation pacing or pixel readback is involved.
#[cfg(not(target_arch = "wasm32"))]
pub struct Offscreen {
    pub adapter: gpu::AdapterInfo,
    pub device: gpu::Device,
    pub queue: gpu::Queue,
    scene: Scene,
    target: gpu::TextureView,
    size: [u32; 2],
}

#[cfg(not(target_arch = "wasm32"))]
impl Offscreen {
    pub const FORMAT: gpu::TextureFormat = gpu::TextureFormat::Rgba8UnormSrgb;

    fn target(device: &gpu::Device, [w, h]: [u32; 2]) -> Result<gpu::TextureView, String> {
        let max = device.limits().max_texture_dimension_2d.min(4096);
        if !(1..=max).contains(&w) || !(1..=max).contains(&h) {
            return Err("Invalid measurement target".into());
        }
        Ok(texture(
            device,
            w,
            h,
            Self::FORMAT,
            gpu::TextureUsages::RENDER_ATTACHMENT,
            1,
        )
        .create_view(&Default::default()))
    }

    pub async fn new(size: [u32; 2]) -> Result<Self, String> {
        let (adapter, device, queue) = connect(&gpu::Instance::default(), None).await?;
        let target = Self::target(&device, size)?;
        let scene = Scene::new(&device, Self::FORMAT, size[0], size[1]);
        Ok(Self {
            adapter: adapter.get_info(),
            device,
            queue,
            target,
            scene,
            size,
        })
    }

    pub fn resize(&mut self, size: [u32; 2]) -> Result<(), String> {
        if self.size != size {
            self.target = Self::target(&self.device, size)?;
            self.scene.attachments = Attachments::new(&self.device, size[0], size[1], Self::FORMAT);
            self.size = size;
        }
        Ok(())
    }

    pub fn draw(
        &mut self,
        c: &Character,
        v: &View,
        rect: [u32; 4],
        overlay: impl FnOnce(&mut gpu::CommandEncoder, &gpu::TextureView),
    ) -> Result<(), String> {
        let [x, y, w, h] = rect;
        if w == 0
            || h == 0
            || x.saturating_add(w) > self.size[0]
            || y.saturating_add(h) > self.size[1]
        {
            return Err("Invalid viewport".into());
        }
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.scene.draw(
            (&self.device, &self.queue),
            (&mut encoder, &self.target),
            c,
            v,
            rect,
        );
        overlay(&mut encoder, &self.target);
        self.queue.submit([encoder.finish()]);
        self.device
            .poll(gpu::PollType::wait_indefinitely())
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}
