//! The three blend modes side by side: alpha, premultiplied and additive.
//!
//! Alpha and premultiplied should look alike; additive brightens where the
//! glows overlap.

mod common;

use bl_wgpu_sprite::glam::{Vec2, Vec4, vec2};
use bl_wgpu_sprite::{BlendMode, Camera2d, Filter, Sprite, SpriteBatch, SrcRect, View};
use common::{Demo, Gpu, Input};

const SIZE: u32 = 64;

fn glow_alpha(x: u32, y: u32) -> f32 {
    (1.0 - common::centered(x, y, SIZE).length())
        .clamp(0.0, 1.0)
        .powf(1.5)
}

fn linear_to_srgb(value: f32) -> u8 {
    let encoded = if value <= 0.003_130_8 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0 + 0.5) as u8
}

struct Blending {
    view: View,
    batches: [SpriteBatch; 3],
}

impl Demo for Blending {
    const TITLE: &'static str = "bl-wgpu-sprite: alpha | premultiplied | additive";

    fn new(gpu: &Gpu) -> Self {
        let straight = gpu.texture(SIZE, SIZE, Filter::Linear, |x, y| {
            [255, 255, 255, (glow_alpha(x, y) * 255.0 + 0.5) as u8]
        });
        // For an sRGB texture, color is multiplied by alpha in linear space and
        // then encoded. Alpha itself is always linear.
        let premultiplied = gpu.texture(SIZE, SIZE, Filter::Linear, |x, y| {
            let a = glow_alpha(x, y);
            let c = linear_to_srgb(a);
            [c, c, c, (a * 255.0 + 0.5) as u8]
        });
        Self {
            view: View::new(&gpu.device, &gpu.renderer),
            batches: [
                SpriteBatch::new(&straight),
                SpriteBatch::new(&premultiplied).with_blend(BlendMode::Premultiplied),
                SpriteBatch::new(&straight).with_blend(BlendMode::Additive),
            ],
        }
    }

    fn update(&mut self, gpu: &Gpu, input: &Input, viewport: Vec2) {
        let column = viewport.x / 3.0;
        let diameter = (column * 0.55).min(viewport.y * 0.5);
        let colors = [
            Vec4::new(1.0, 0.1, 0.1, 0.9),
            Vec4::new(0.1, 1.0, 0.1, 0.9),
            Vec4::new(0.1, 0.3, 1.0, 0.9),
        ];
        let src = SrcRect::new(0.0, 0.0, SIZE as f32, SIZE as f32);

        for (i, batch) in self.batches.iter_mut().enumerate() {
            let center = vec2(column * (i as f32 + 0.5), viewport.y * 0.5);
            batch.clear();
            for (j, color) in colors.into_iter().enumerate() {
                let angle = input.time + j as f32 * std::f32::consts::TAU / 3.0;
                batch.push(
                    Sprite::new(src)
                        .size(Vec2::splat(diameter))
                        .origin(Vec2::splat(SIZE as f32 * 0.5))
                        .at(center + Vec2::from_angle(angle) * diameter * 0.22)
                        .tint(color),
                );
            }
            batch.upload(&gpu.device, &gpu.queue);
        }
        self.view.update(&gpu.queue, &Camera2d::default(), viewport);
    }

    fn draw(&self, gpu: &Gpu, pass: &mut wgpu::RenderPass<'_>) {
        for batch in &self.batches {
            gpu.renderer.draw(pass, &self.view, batch);
        }
    }
}

fn main() {
    common::run::<Blending>();
}
