//! Thousands of moving sprites in a single draw call.
//!
//! Hold Up to add balls, Down to remove them.

mod common;

use bl_wgpu_sprite::glam::{Vec2, Vec4, vec2};
use bl_wgpu_sprite::{Camera2d, Filter, Sprite, SpriteBatch, SrcRect, View};
use common::{Demo, Gpu, Input, Rng};
use winit::keyboard::KeyCode;

const TEXTURE_SIZE: u32 = 32;
const BALL_SIZE: f32 = 16.0;
const MAX_BALLS: usize = 200_000;

struct Ball {
    position: Vec2,
    velocity: Vec2,
    tint: Vec4,
}

struct Bouncing {
    view: View,
    batch: SpriteBatch,
    balls: Vec<Ball>,
    rng: Rng,
}

impl Bouncing {
    fn spawn(&mut self, count: usize) {
        let count = count.min(MAX_BALLS - self.balls.len());
        for _ in 0..count {
            let rng = &mut self.rng;
            self.balls.push(Ball {
                position: vec2(rng.range(0.0, 600.0), rng.range(0.0, 200.0)),
                velocity: vec2(rng.range(-200.0, 200.0), rng.range(-100.0, 100.0)),
                tint: Vec4::new(rng.range(0.2, 1.0), rng.range(0.2, 1.0), rng.range(0.2, 1.0), 1.0),
            });
        }
    }
}

impl Demo for Bouncing {
    const TITLE: &'static str = "bl-wgpu-sprite: bouncing (Up/Down)";

    fn new(gpu: &Gpu) -> Self {
        let texture = gpu.texture(TEXTURE_SIZE, TEXTURE_SIZE, Filter::Linear, |x, y| {
            common::ball(x, y, TEXTURE_SIZE)
        });
        let mut demo = Self {
            view: View::new(&gpu.device, &gpu.renderer),
            batch: SpriteBatch::new(&texture),
            balls: Vec::new(),
            rng: Rng::new(1),
        };
        demo.spawn(5_000);
        demo
    }

    fn update(&mut self, gpu: &Gpu, input: &Input, viewport: Vec2) {
        if input.held(KeyCode::ArrowUp) {
            self.spawn(200);
        }
        if input.held(KeyCode::ArrowDown) {
            self.balls.truncate(self.balls.len().saturating_sub(200));
        }

        let limit = (viewport - BALL_SIZE).max(Vec2::ZERO);
        let src = SrcRect::new(0.0, 0.0, TEXTURE_SIZE as f32, TEXTURE_SIZE as f32);
        self.batch.clear();
        for ball in &mut self.balls {
            ball.velocity.y += 500.0 * input.dt;
            ball.position += ball.velocity * input.dt;
            if ball.position.x < 0.0 || ball.position.x > limit.x {
                ball.velocity.x = -ball.velocity.x;
                ball.position.x = ball.position.x.clamp(0.0, limit.x);
            }
            if ball.position.y > limit.y {
                ball.velocity.y = -ball.velocity.y.abs();
                ball.position.y = limit.y;
            }
            self.batch.push(
                Sprite::new(src)
                    .at(ball.position)
                    .size(Vec2::splat(BALL_SIZE))
                    .tint(ball.tint),
            );
        }
        self.batch.upload(&gpu.device, &gpu.queue);
        self.view.update(&gpu.queue, &Camera2d::default(), viewport);
    }

    fn draw(&self, gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>) {
        gpu.renderer.draw(pass, &self.view, &self.batch);
    }
}

fn main() {
    common::run::<Bouncing>();
}
