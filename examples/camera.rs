//! A static world uploaded once, viewed through a movable camera, with a
//! fixed overlay drawn through a second view.
//!
//! Arrows or WASD pan, Z/X zoom, Q/E rotate, R resets.

mod common;

use bl_wgpu_sprite::glam::{Mat2, Vec2, Vec4, vec2};
use bl_wgpu_sprite::{Camera2d, Filter, Sprite, SpriteBatch, SrcRect, View};
use common::{Demo, Gpu, Input, Rng};
use winit::keyboard::KeyCode;

const TILE: u32 = 16;
const MAP: u32 = 128;

/// Three tiles side by side: grass, water, sand.
fn tile_pixel(x: u32, y: u32) -> [u8; 4] {
    let (tile, x) = (x / TILE, x % TILE);
    // A cheap per-texel hash for speckle.
    let noise = ((x * 37 + y * 91 + x * y * 13) % 24) as u8;
    match tile {
        0 => [50 + noise, 130 + noise, 50, 255],
        1 => {
            let wave = if (y + (x / 4) % 2 * 2) % 8 == 0 { 50 } else { 0 };
            [30 + wave, 80 + wave, 170 + noise, 255]
        }
        _ => [200 + noise, 180 + noise, 110, 255],
    }
}

/// Picks a tile from overlapping sine waves, giving rounded lakes and shores.
fn terrain(x: u32, y: u32) -> u32 {
    let (x, y) = (x as f32, y as f32);
    let height = (x * 0.13).sin() + (y * 0.17).sin() + ((x + y) * 0.07).sin();
    if height < -0.8 {
        1
    } else if height < -0.4 {
        2
    } else {
        0
    }
}

struct CameraDemo {
    camera: Camera2d,
    world_view: View,
    screen_view: View,
    world: SpriteBatch,
    overlay: SpriteBatch,
}

fn start_camera() -> Camera2d {
    Camera2d {
        zoom: 2.0,
        ..Default::default()
    }
}

impl Demo for CameraDemo {
    const TITLE: &'static str = "bl-wgpu-sprite: camera (WASD, Z/X, Q/E, R)";

    fn new(gpu: &Gpu) -> Self {
        let tiles = gpu.texture(TILE * 3, TILE, Filter::Nearest, tile_pixel);
        let marker = gpu.texture(32, 32, Filter::Linear, |x, y| common::ball(x, y, 32));

        let cell = Vec2::splat(TILE as f32);
        let mut world = SpriteBatch::new(&tiles);
        for y in 0..MAP {
            for x in 0..MAP {
                let src = SrcRect::from_grid(terrain(x, y), 0, cell);
                world.push(Sprite::new(src).at(vec2(x as f32, y as f32) * cell));
            }
        }
        world.upload(&gpu.device, &gpu.queue);

        // A row of dots that stays put on screen.
        let mut rng = Rng::new(7);
        let mut overlay = SpriteBatch::new(&marker);
        for i in 0..5 {
            overlay.push(
                Sprite::new(SrcRect::new(0.0, 0.0, 32.0, 32.0))
                    .at(vec2(16.0 + i as f32 * 36.0, 16.0))
                    .tint(Vec4::new(1.0, rng.range(0.1, 0.5), 0.2, 1.0)),
            );
        }
        overlay.upload(&gpu.device, &gpu.queue);

        Self {
            camera: start_camera(),
            world_view: View::new(&gpu.device, &gpu.renderer),
            screen_view: View::new(&gpu.device, &gpu.renderer),
            world,
            overlay,
        }
    }

    fn update(&mut self, gpu: &Gpu, input: &Input, viewport: Vec2) {
        // 1.0 while either key is held.
        let axis = |a, b| f32::from(u8::from(input.held(a) || input.held(b)));
        let pan = vec2(
            axis(KeyCode::KeyD, KeyCode::ArrowRight) - axis(KeyCode::KeyA, KeyCode::ArrowLeft),
            axis(KeyCode::KeyS, KeyCode::ArrowDown) - axis(KeyCode::KeyW, KeyCode::ArrowUp),
        );
        // Pan relative to the screen, whatever the camera's rotation.
        self.camera.position +=
            Mat2::from_angle(self.camera.rotation) * pan * 400.0 * input.dt / self.camera.zoom;

        let zoom = axis(KeyCode::KeyX, KeyCode::KeyX) - axis(KeyCode::KeyZ, KeyCode::KeyZ);
        self.camera.zoom = (self.camera.zoom * (zoom * input.dt).exp2()).clamp(0.25, 16.0);
        let turn = axis(KeyCode::KeyE, KeyCode::KeyE) - axis(KeyCode::KeyQ, KeyCode::KeyQ);
        self.camera.rotation += turn * 1.5 * input.dt;
        if input.held(KeyCode::KeyR) {
            self.camera = start_camera();
        }

        self.world_view.update(&gpu.queue, &self.camera, viewport);
        self.screen_view
            .update(&gpu.queue, &Camera2d::default(), viewport);
    }

    fn draw(&self, gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>) {
        gpu.renderer.draw(pass, &self.world_view, &self.world);
        gpu.renderer.draw(pass, &self.screen_view, &self.overlay);
    }
}

fn main() {
    common::run::<CameraDemo>();
}
