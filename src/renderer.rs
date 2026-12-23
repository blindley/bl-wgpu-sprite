use crate::sprite::Instance;
use crate::{Filter, SpriteBatch, View};

/// How a batch is combined with what is already in the render target.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendMode {
    /// For textures with straight alpha.
    #[default]
    Alpha,
    /// For textures with premultiplied alpha.
    Premultiplied,
    /// Adds the color, weighted by alpha, to the target.
    Additive,
}

/// Describes the render passes the renderer will draw into.
#[derive(Clone, Copy, Debug)]
pub struct SpriteRendererDescriptor {
    pub target_format: wgpu::TextureFormat,
    pub sample_count: u32,
    /// Set this if the pass has a depth/stencil attachment. Sprites neither
    /// test against it nor write to it.
    pub depth_stencil_format: Option<wgpu::TextureFormat>,
}

impl SpriteRendererDescriptor {
    /// A single-sampled color target without depth/stencil.
    pub fn new(target_format: wgpu::TextureFormat) -> Self {
        Self {
            target_format,
            sample_count: 1,
            depth_stencil_format: None,
        }
    }
}

/// Shared pipelines, layouts and samplers.
#[derive(Debug)]
pub struct SpriteRenderer {
    pub(crate) view_layout: wgpu::BindGroupLayout,
    pub(crate) texture_layout: wgpu::BindGroupLayout,
    nearest: wgpu::Sampler,
    linear: wgpu::Sampler,
    alpha: wgpu::RenderPipeline,
    premultiplied: wgpu::RenderPipeline,
    additive: wgpu::RenderPipeline,
}

impl SpriteRenderer {
    pub fn new(device: &wgpu::Device, descriptor: &SpriteRendererDescriptor) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        let view_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bl-wgpu-sprite view"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let texture_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("bl-wgpu-sprite texture"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("bl-wgpu-sprite"),
            bind_group_layouts: &[Some(&view_layout), Some(&texture_layout)],
            immediate_size: 0,
        });

        let sampler = |filter| {
            device.create_sampler(&wgpu::SamplerDescriptor {
                label: Some("bl-wgpu-sprite"),
                mag_filter: filter,
                min_filter: filter,
                ..Default::default()
            })
        };

        let pipeline = |fragment: &str, blend: wgpu::BlendState| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("bl-wgpu-sprite"),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vs_main"),
                    compilation_options: Default::default(),
                    buffers: &[Some(Instance::LAYOUT)],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleStrip,
                    ..Default::default()
                },
                depth_stencil: descriptor.depth_stencil_format.map(|format| {
                    wgpu::DepthStencilState {
                        format,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }
                }),
                multisample: wgpu::MultisampleState {
                    count: descriptor.sample_count,
                    ..Default::default()
                },
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: descriptor.target_format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };

        let additive = wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::SrcAlpha,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            // Leave the target's alpha as it was.
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::Zero,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        };

        Self {
            alpha: pipeline("fs_straight", wgpu::BlendState::ALPHA_BLENDING),
            premultiplied: pipeline(
                "fs_premultiplied",
                wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING,
            ),
            additive: pipeline("fs_straight", additive),
            nearest: sampler(wgpu::FilterMode::Nearest),
            linear: sampler(wgpu::FilterMode::Linear),
            view_layout,
            texture_layout,
        }
    }

    pub(crate) fn sampler(&self, filter: Filter) -> &wgpu::Sampler {
        match filter {
            Filter::Nearest => &self.nearest,
            Filter::Linear => &self.linear,
        }
    }

    /// Draws the uploaded sprites of `batch`.
    ///
    /// This changes the pass's pipeline, bind groups 0 and 1, and vertex
    /// buffer slot 0.
    pub fn draw(&self, pass: &mut wgpu::RenderPass<'_>, view: &View, batch: &SpriteBatch) {
        let Some(buffer) = &batch.buffer else {
            return;
        };
        if batch.uploaded == 0 {
            return;
        }
        pass.set_pipeline(match batch.blend {
            BlendMode::Alpha => &self.alpha,
            BlendMode::Premultiplied => &self.premultiplied,
            BlendMode::Additive => &self.additive,
        });
        pass.set_bind_group(0, &view.bind_group, &[]);
        pass.set_bind_group(1, &batch.texture.bind_group, &[]);
        pass.set_vertex_buffer(0, buffer.slice(..));
        pass.draw(0..4, 0..batch.uploaded);
    }
}
