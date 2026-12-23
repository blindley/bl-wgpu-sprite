//! Window setup and texture generation shared by the examples.
#![allow(dead_code)] // Each example uses only part of this module.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use bl_wgpu_sprite::glam::{Vec2, vec2};
use bl_wgpu_sprite::{Filter, SpriteRenderer, SpriteRendererDescriptor, SpriteTexture};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

/// Everything a demo needs to create resources.
pub struct Gpu {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub renderer: SpriteRenderer,
}

impl Gpu {
    /// Builds a texture by calling `pixel(x, y)` for each texel. The returned
    /// bytes are sRGB-encoded RGBA.
    pub fn texture(
        &self,
        width: u32,
        height: u32,
        filter: Filter,
        pixel: impl Fn(u32, u32) -> [u8; 4],
    ) -> SpriteTexture {
        let pixels: Vec<u8> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .flat_map(|(x, y)| pixel(x, y))
            .collect();
        let size = wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("generated"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        self.queue.write_texture(
            texture.as_image_copy(),
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * width),
                rows_per_image: Some(height),
            },
            size,
        );
        let view = texture.create_view(&Default::default());
        SpriteTexture::new(&self.device, &self.renderer, &view, filter)
    }
}

/// A small xorshift generator, so the examples need no random number crate.
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }

    /// A value in `0.0..1.0`.
    pub fn next_f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }

    pub fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.next_f32()
    }
}

/// Offset of a texel's center from the center of a `size` x `size` square,
/// scaled so the edges are at distance 1.
pub fn centered(x: u32, y: u32, size: u32) -> Vec2 {
    (vec2(x as f32, y as f32) + 0.5) / (size as f32 * 0.5) - 1.0
}

/// A shaded ball with a soft edge, straight alpha.
pub fn ball(x: u32, y: u32, size: u32) -> [u8; 4] {
    let p = centered(x, y, size);
    let alpha = ((1.0 - p.length()) * size as f32 * 0.5).clamp(0.0, 1.0);
    let light = 1.0 - (p - vec2(-0.35, -0.35)).length() * 0.55;
    let v = (light.clamp(0.2, 1.0) * 255.0) as u8;
    [v, v, v, (alpha * 255.0) as u8]
}

/// State of one example.
pub trait Demo: Sized {
    const TITLE: &'static str;
    const CLEAR: wgpu::Color = wgpu::Color {
        r: 0.02,
        g: 0.02,
        b: 0.04,
        a: 1.0,
    };

    fn new(gpu: &Gpu) -> Self;

    /// Advances the demo and uploads whatever changed. `viewport` is in pixels.
    fn update(&mut self, gpu: &Gpu, input: &Input, viewport: Vec2);

    fn draw(&self, gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>);
}

pub struct Input {
    keys: HashSet<KeyCode>,
    /// Seconds since the first frame.
    pub time: f32,
    /// Seconds since the previous frame.
    pub dt: f32,
}

impl Input {
    pub fn held(&self, key: KeyCode) -> bool {
        self.keys.contains(&key)
    }
}

struct State<D> {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    gpu: Gpu,
    demo: D,
    input: Input,
    start: Instant,
}

impl<D: Demo> State<D> {
    fn new(event_loop: &ActiveEventLoop) -> Self {
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title(D::TITLE))
                .expect("failed to create window"),
        );
        let instance = wgpu::Instance::new(
            wgpu::InstanceDescriptor::new_with_display_handle_from_env(Box::new(
                event_loop.owned_display_handle(),
            )),
        );
        let surface = instance
            .create_surface(window.clone())
            .expect("failed to create surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            compatible_surface: Some(&surface),
            ..Default::default()
        }))
        .expect("no suitable GPU adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default()))
            .expect("failed to create device");

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("surface is not supported by the adapter");
        let formats = surface.get_capabilities(&adapter).formats;
        if let Some(format) = formats.into_iter().find(|f| f.is_srgb()) {
            config.format = format;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&device, &config);

        let renderer =
            SpriteRenderer::new(&device, &SpriteRendererDescriptor::new(config.format));
        let gpu = Gpu {
            device,
            queue,
            renderer,
        };
        let demo = D::new(&gpu);
        Self {
            window,
            surface,
            config,
            gpu,
            demo,
            input: Input {
                keys: HashSet::new(),
                time: 0.0,
                dt: 0.0,
            },
            start: Instant::now(),
        }
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.gpu.device, &self.config);
        }
    }

    fn frame(&mut self) {
        let size = self.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return;
        }
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&self.gpu.device, &self.config);
                return;
            }
            _ => return,
        };

        let time = self.start.elapsed().as_secs_f32();
        // Capped so a stall does not make things jump.
        self.input.dt = (time - self.input.time).min(0.1);
        self.input.time = time;
        let viewport = vec2(self.config.width as f32, self.config.height as f32);
        self.demo.update(&self.gpu, &self.input, viewport);

        let target = frame.texture.create_view(&Default::default());
        let mut encoder = self.gpu.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(D::CLEAR),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            self.demo.draw(&self.gpu, &mut pass);
        }
        self.gpu.queue.submit([encoder.finish()]);
        self.window.pre_present_notify();
        self.gpu.queue.present(frame);
    }
}

struct App<D>(Option<State<D>>);

impl<D: Demo> ApplicationHandler for App<D> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.0.is_none() {
            self.0 = Some(State::new(event_loop));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(state) = &mut self.0 else {
            return;
        };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),
            WindowEvent::Focused(false) => state.input.keys.clear(),
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    if code == KeyCode::Escape {
                        event_loop.exit();
                    } else if event.state == ElementState::Pressed {
                        state.input.keys.insert(code);
                    } else {
                        state.input.keys.remove(&code);
                    }
                }
            }
            WindowEvent::RedrawRequested => state.frame(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(state) = &self.0 {
            state.window.request_redraw();
        }
    }
}

/// Opens a window and runs `D` until it is closed or Escape is pressed.
pub fn run<D: Demo>() {
    let event_loop = EventLoop::new().expect("failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop
        .run_app(&mut App::<D>(None))
        .expect("event loop failed");
}
