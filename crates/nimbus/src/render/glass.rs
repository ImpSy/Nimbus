//! Frosted-glass panels over the video.
//!
//! The UI adds a [`panel`] shape wherever it wants one. When a frame contains
//! at least one, the renderer draws the video a second time into a small
//! texture and blurs it ([`Glass::backdrop`]) before the main pass, and the
//! panels sample the result. Frames without a panel cost nothing extra.

use std::sync::atomic::{AtomicU32, Ordering};

use egui_wgpu::{CallbackResources, CallbackTrait, ScreenDescriptor};

/// Panels per frame (menu, dialog, …).
const MAX_PANELS: u32 = 8;
/// Uniform buffer offset alignment guaranteed by every adapter.
const STRIDE: u64 = 256;
/// Blur passes: halve the size this many times, then double it back up.
const LEVELS: usize = 4;
/// Room around the panel for its shadow, in points.
const SHADOW: f32 = 72.0;
/// Dark green-grey, and how much of it covers the blurred video.
const TINT: [f32; 4] = [0.035, 0.055, 0.045, 0.72];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct PanelParams {
    rect: [f32; 4],
    tint: [f32; 4],
    screen: [f32; 2],
    radius: f32,
    scale: f32,
    opacity: f32,
    shadow: f32,
    _pad: [f32; 2],
}

struct Panel {
    rect: egui::Rect,
    radius: f32,
    opacity: f32,
    slot: AtomicU32,
}

/// A frosted panel with a soft shadow. Only meaningful while video is shown.
pub fn panel(rect: egui::Rect, radius: f32, opacity: f32) -> egui::Shape {
    egui::Shape::Callback(egui_wgpu::Callback::new_paint_callback(
        rect.expand(SHADOW),
        Panel {
            rect,
            radius,
            opacity,
            slot: AtomicU32::new(u32::MAX),
        },
    ))
}

/// What the panels need while painting; lives in egui's callback resources.
struct PanelResources {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    used: u32,
}

impl CallbackTrait for Panel {
    fn prepare(
        &self,
        _device: &wgpu::Device,
        queue: &wgpu::Queue,
        screen: &ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        let Some(r) = resources.get_mut::<PanelResources>() else {
            return Vec::new();
        };
        if r.used == MAX_PANELS {
            return Vec::new();
        }
        let slot = r.used;
        r.used += 1;
        self.slot.store(slot, Ordering::Relaxed);
        let s = screen.pixels_per_point;
        let [w, h] = screen.size_in_pixels;
        let params = PanelParams {
            rect: [
                self.rect.min.x * s,
                self.rect.min.y * s,
                self.rect.max.x * s,
                self.rect.max.y * s,
            ],
            tint: TINT,
            screen: [w as f32, h as f32],
            radius: self.radius * s,
            scale: s,
            opacity: self.opacity,
            shadow: 0.55,
            _pad: [0.0; 2],
        };
        queue.write_buffer(
            &r.uniforms,
            slot as u64 * STRIDE,
            bytemuck::bytes_of(&params),
        );
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        pass: &mut wgpu::RenderPass<'static>,
        resources: &CallbackResources,
    ) {
        let slot = self.slot.load(Ordering::Relaxed);
        if slot < MAX_PANELS
            && let Some(r) = resources.get::<PanelResources>()
        {
            pass.set_pipeline(&r.pipeline);
            pass.set_bind_group(0, &r.bind_group, &[slot * STRIDE as u32]);
            pass.draw(0..3, 0..1);
        }
    }
}

struct Step {
    target: wgpu::TextureView,
    source: wgpu::BindGroup,
    up: bool,
}

/// Blur textures for one window size.
struct Chain {
    size: (u32, u32),
    first: wgpu::TextureView,
    steps: Vec<Step>,
}

pub struct Glass {
    format: wgpu::TextureFormat,
    blur_layout: wgpu::BindGroupLayout,
    panel_layout: wgpu::BindGroupLayout,
    down: wgpu::RenderPipeline,
    up: wgpu::RenderPipeline,
    panel: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    uniforms: wgpu::Buffer,
    chain: Option<Chain>,
}

impl Glass {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("glass"),
            source: wgpu::ShaderSource::Wgsl(include_str!("glass.wgsl").into()),
        });
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty,
            count: None,
        };
        let sampler_entry = entry(
            0,
            wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
        );
        let texture_entry = entry(
            1,
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: true },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
        );
        let uniform_entry = entry(
            2,
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: true,
                min_binding_size: wgpu::BufferSize::new(size_of::<PanelParams>() as u64),
            },
        );
        let blur_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("blur"),
            entries: &[sampler_entry, texture_entry],
        });
        let panel_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("glass panel"),
            entries: &[sampler_entry, texture_entry, uniform_entry],
        });
        let pipeline = |label, bind_layout, entry_point, blend| {
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[Some(bind_layout)],
                immediate_size: 0,
            });
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    buffers: &[],
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(entry_point),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                    compilation_options: Default::default(),
                }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        };
        Self {
            format,
            down: pipeline("blur down", &blur_layout, "fs_down", None),
            up: pipeline("blur up", &blur_layout, "fs_up", None),
            panel: pipeline(
                "glass panel",
                &panel_layout,
                "fs_panel",
                Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
            ),
            blur_layout,
            panel_layout,
            sampler: device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("glass"),
                mag_filter: wgpu::FilterMode::Linear,
                min_filter: wgpu::FilterMode::Linear,
                ..Default::default()
            }),
            uniforms: device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("glass panels"),
                size: MAX_PANELS as u64 * STRIDE,
                usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            chain: None,
        }
    }

    /// Get ready for a frame containing panels. `size` is the window size in
    /// points, so the blur looks the same on every display and its cost
    /// doesn't grow with the resolution.
    pub fn begin_frame(
        &mut self,
        device: &wgpu::Device,
        resources: &mut CallbackResources,
        size: (u32, u32),
    ) {
        if self.chain.as_ref().is_none_or(|c| c.size != size) {
            let bind_group = self.build_chain(device, size);
            resources.insert(PanelResources {
                pipeline: self.panel.clone(),
                uniforms: self.uniforms.clone(),
                bind_group,
                used: 0,
            });
        }
        if let Some(r) = resources.get_mut::<PanelResources>() {
            r.used = 0;
        }
    }

    /// Create the blur textures; returns the bind group the panels use.
    fn build_chain(&mut self, device: &wgpu::Device, size: (u32, u32)) -> wgpu::BindGroup {
        let texture = |level: usize| {
            let shrink = 2u32 << level;
            device
                .create_texture(&wgpu::TextureDescriptor {
                    label: Some("blur"),
                    size: wgpu::Extent3d {
                        width: (size.0 / shrink).max(1),
                        height: (size.1 / shrink).max(1),
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: self.format,
                    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                        | wgpu::TextureUsages::TEXTURE_BINDING,
                    view_formats: &[],
                })
                .create_view(&wgpu::TextureViewDescriptor::default())
        };
        let base = [wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::Sampler(&self.sampler),
        }];
        let first = texture(0);
        let mut last = first.clone();
        let mut steps = Vec::new();
        let down = (1..=LEVELS).map(|l| (l, false));
        let up = (1..LEVELS).rev().map(|l| (l, true));
        for (level, up) in down.chain(up) {
            let target = texture(level);
            let source = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("blur"),
                layout: &self.blur_layout,
                entries: &[
                    base[0].clone(),
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::TextureView(&last),
                    },
                ],
            });
            last = target.clone();
            steps.push(Step { target, source, up });
        }
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("glass panel"),
            layout: &self.panel_layout,
            entries: &[
                base[0].clone(),
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureView(&last),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: &self.uniforms,
                        offset: 0,
                        size: wgpu::BufferSize::new(size_of::<PanelParams>() as u64),
                    }),
                },
            ],
        });
        self.chain = Some(Chain { size, first, steps });
        bind_group
    }

    /// Record the blur. `draw_video` paints the video into a pass of the
    /// given size.
    pub fn backdrop(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        draw_video: impl FnOnce(&mut wgpu::RenderPass<'_>, (u32, u32)),
    ) {
        let Some(chain) = &self.chain else { return };
        fn pass<'a>(
            encoder: &'a mut wgpu::CommandEncoder,
            view: &wgpu::TextureView,
        ) -> wgpu::RenderPass<'a> {
            encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("blur"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            })
        }
        let size = ((chain.size.0 / 2).max(1), (chain.size.1 / 2).max(1));
        draw_video(&mut pass(encoder, &chain.first), size);
        for step in &chain.steps {
            let mut p = pass(encoder, &step.target);
            p.set_pipeline(if step.up { &self.up } else { &self.down });
            p.set_bind_group(0, &step.source, &[]);
            p.draw(0..3, 0..1);
        }
    }
}
