use glam::{Mat4, Vec2, Vec3};

use crate::SpriteRenderer;

/// A 2D camera.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera2d {
    /// World position shown at the viewport's top-left corner when
    /// `zoom` is 1 and `rotation` is 0.
    pub position: Vec2,
    /// Screen pixels per world pixel, applied around the viewport center.
    /// Must be greater than zero.
    pub zoom: f32,
    /// Camera rotation around the viewport center, in radians.
    pub rotation: f32,
}

impl Default for Camera2d {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.0,
            rotation: 0.0,
        }
    }
}

impl Camera2d {
    /// World-to-clip matrix for a viewport of the given size in pixels.
    /// Both viewport dimensions must be greater than zero.
    ///
    /// At zoom 1 the center of the view is `position + viewport / 2`.
    /// Changing `zoom` or `rotation` keeps that center fixed.
    pub fn view_proj(&self, viewport: Vec2) -> Mat4 {
        let center = self.position + viewport * 0.5;
        // Clip space spans -1..1 with y up.
        let projection = Mat4::from_scale(Vec3::new(2.0 / viewport.x, -2.0 / viewport.y, 1.0));
        projection
            * Mat4::from_scale(Vec3::new(self.zoom, self.zoom, 1.0))
            * Mat4::from_rotation_z(-self.rotation)
            * Mat4::from_translation((-center).extend(0.0))
    }
}

/// The GPU side of a camera.
///
/// Use one `View` per camera drawn in a frame: writes made through a queue all
/// take effect before the next submission, so reusing a single `View` for two
/// cameras would draw both with the last one.
#[derive(Debug)]
pub struct View {
    buffer: wgpu::Buffer,
    pub(crate) bind_group: wgpu::BindGroup,
}

impl View {
    pub fn new(device: &wgpu::Device, renderer: &SpriteRenderer) -> Self {
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("bl-wgpu-sprite view"),
            size: size_of::<Mat4>() as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("bl-wgpu-sprite view"),
            layout: &renderer.view_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });
        Self { buffer, bind_group }
    }

    /// Uploads `camera` for a viewport of the given size in pixels.
    /// Call this before drawing, and again after a resize.
    pub fn update(&self, queue: &wgpu::Queue, camera: &Camera2d, viewport: Vec2) {
        self.set_matrix(queue, camera.view_proj(viewport));
    }

    /// Uploads an arbitrary world-to-clip matrix.
    pub fn set_matrix(&self, queue: &wgpu::Queue, view_proj: Mat4) {
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(&view_proj));
    }
}
