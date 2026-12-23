use crate::sprite::Instance;
use crate::{BlendMode, Sprite, SpriteTexture};

/// Sprites sharing one texture and blend mode, drawn with a single draw call.
///
/// Changes to the sprite list are visible only after [`SpriteBatch::upload`].
#[derive(Debug)]
pub struct SpriteBatch {
    pub(crate) texture: SpriteTexture,
    pub(crate) blend: BlendMode,
    instances: Vec<Instance>,
    pub(crate) buffer: Option<wgpu::Buffer>,
    pub(crate) uploaded: u32,
    dirty: bool,
}

impl SpriteBatch {
    pub fn new(texture: &SpriteTexture) -> Self {
        Self {
            texture: texture.clone(),
            blend: BlendMode::default(),
            instances: Vec::new(),
            buffer: None,
            uploaded: 0,
            dirty: false,
        }
    }

    pub fn with_blend(mut self, blend: BlendMode) -> Self {
        self.blend = blend;
        self
    }

    /// Takes effect at the next draw; no upload is needed.
    pub fn set_blend(&mut self, blend: BlendMode) {
        self.blend = blend;
    }

    /// Takes effect at the next draw; no upload is needed.
    pub fn set_texture(&mut self, texture: &SpriteTexture) {
        self.texture = texture.clone();
    }

    pub fn push(&mut self, sprite: Sprite) {
        self.instances.push(Instance::from(&sprite));
        self.dirty = true;
    }

    pub fn clear(&mut self) {
        self.instances.clear();
        self.dirty = true;
    }

    /// Number of sprites in the list, uploaded or not.
    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    /// Copies the sprite list to the GPU if it changed since the last upload.
    /// The buffer grows as needed and is never shrunk.
    pub fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if !self.dirty {
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&self.instances);
        if !bytes.is_empty() {
            let needed = bytes.len() as wgpu::BufferAddress;
            if self.buffer.as_ref().is_none_or(|b| b.size() < needed) {
                self.buffer = Some(device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("bl-wgpu-sprite instances"),
                    size: needed
                        .next_power_of_two()
                        .min(device.limits().max_buffer_size)
                        .max(needed),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }));
            }
            if let Some(buffer) = &self.buffer {
                queue.write_buffer(buffer, 0, bytes);
            }
        }
        self.uploaded = self.instances.len() as u32;
        self.dirty = false;
    }
}

impl Extend<Sprite> for SpriteBatch {
    fn extend<I: IntoIterator<Item = Sprite>>(&mut self, sprites: I) {
        for sprite in sprites {
            self.push(sprite);
        }
    }
}
