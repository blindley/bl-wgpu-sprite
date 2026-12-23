use bytemuck::{Pod, Zeroable};
use glam::{Vec2, Vec4};

/// A region of a texture, in texels, measured from the top-left corner.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SrcRect {
    pub min: Vec2,
    pub size: Vec2,
}

impl SrcRect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            min: Vec2::new(x, y),
            size: Vec2::new(width, height),
        }
    }

    /// The cell at (`column`, `row`) of a sheet made of equally sized cells.
    pub fn from_grid(column: u32, row: u32, cell_size: Vec2) -> Self {
        Self {
            min: Vec2::new(column as f32, row as f32) * cell_size,
            size: cell_size,
        }
    }
}

/// One sprite to be drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sprite {
    /// World position at which the origin is placed.
    pub position: Vec2,
    /// Size in world pixels.
    pub size: Vec2,
    /// Region of the texture to show.
    pub src: SrcRect,
    /// Pivot for placement and rotation, in source texels from the top-left
    /// of `src`. It scales with `size`. Flipping mirrors the image inside the
    /// quad and does not move the pivot.
    pub origin: Vec2,
    /// Rotation around the origin in radians, clockwise on screen.
    pub rotation: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    /// Multiplied with the texture color. Straight (not premultiplied) alpha.
    pub tint: Vec4,
}

impl Sprite {
    /// A sprite showing `src` at its native size, placed at the world origin.
    pub fn new(src: SrcRect) -> Self {
        Self {
            position: Vec2::ZERO,
            size: src.size,
            src,
            origin: Vec2::ZERO,
            rotation: 0.0,
            flip_x: false,
            flip_y: false,
            tint: Vec4::ONE,
        }
    }

    pub fn at(mut self, position: Vec2) -> Self {
        self.position = position;
        self
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }

    /// Multiplies the current size.
    pub fn scale(mut self, scale: Vec2) -> Self {
        self.size *= scale;
        self
    }

    pub fn origin(mut self, origin: Vec2) -> Self {
        self.origin = origin;
        self
    }

    pub fn rotation(mut self, radians: f32) -> Self {
        self.rotation = radians;
        self
    }

    pub fn flip_x(mut self, flip: bool) -> Self {
        self.flip_x = flip;
        self
    }

    pub fn flip_y(mut self, flip: bool) -> Self {
        self.flip_y = flip;
        self
    }

    pub fn tint(mut self, tint: Vec4) -> Self {
        self.tint = tint;
        self
    }
}

const FLIP_X: u32 = 1;
const FLIP_Y: u32 = 2;

/// GPU layout of a sprite. Must match `VertexInput` in `shader.wgsl`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub(crate) struct Instance {
    position: Vec2,
    size: Vec2,
    origin: Vec2,
    src_min: Vec2,
    src_size: Vec2,
    rotation: Vec2,
    tint: [f32; 4],
    flags: u32,
}

impl Instance {
    const ATTRIBUTES: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
        0 => Float32x2,
        1 => Float32x2,
        2 => Float32x2,
        3 => Float32x2,
        4 => Float32x2,
        5 => Float32x2,
        6 => Float32x4,
        7 => Uint32,
    ];

    pub(crate) const LAYOUT: wgpu::VertexBufferLayout<'static> = wgpu::VertexBufferLayout {
        array_stride: size_of::<Instance>() as wgpu::BufferAddress,
        step_mode: wgpu::VertexStepMode::Instance,
        attributes: &Self::ATTRIBUTES,
    };
}

impl From<&Sprite> for Instance {
    fn from(sprite: &Sprite) -> Self {
        let (sin, cos) = sprite.rotation.sin_cos();
        // An empty source rect has no meaningful pivot scale.
        let scale = Vec2::select(
            sprite.src.size.cmpeq(Vec2::ZERO),
            Vec2::ZERO,
            sprite.size / sprite.src.size,
        );
        let mut flags = 0;
        if sprite.flip_x {
            flags |= FLIP_X;
        }
        if sprite.flip_y {
            flags |= FLIP_Y;
        }
        Self {
            position: sprite.position,
            size: sprite.size,
            origin: sprite.origin * scale,
            src_min: sprite.src.min,
            src_size: sprite.src.size,
            rotation: Vec2::new(cos, sin),
            tint: sprite.tint.to_array(),
            flags,
        }
    }
}
