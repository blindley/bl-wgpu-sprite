use glam::UVec2;

use crate::SpriteRenderer;

/// How a texture is sampled when scaled or rotated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    #[default]
    Nearest,
    Linear,
}

/// A texture prepared for sprite drawing. Cloning is cheap.
#[derive(Clone, Debug)]
pub struct SpriteTexture {
    pub(crate) bind_group: wgpu::BindGroup,
    size: UVec2,
}

impl SpriteTexture {
    /// Wraps a view of a 2D, filterable float texture created with
    /// `TextureUsages::TEXTURE_BINDING`. Only mip level 0 of the view is used.
    pub fn new(
        device: &wgpu::Device,
        renderer: &SpriteRenderer,
        view: &wgpu::TextureView,
        filter: Filter,
    ) -> Self {
        let texture = view.texture();
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bl-wgpu-sprite texture"),
            layout: &renderer.texture_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(renderer.sampler(filter)),
                },
            ],
        });
        Self {
            bind_group,
            size: UVec2::new(texture.width(), texture.height()),
        }
    }

    /// Size of the underlying texture's base level, in texels.
    pub fn size(&self) -> UVec2 {
        self.size
    }
}
