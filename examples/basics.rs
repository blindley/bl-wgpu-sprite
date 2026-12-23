//! Scaling, rotation, pivots, flipping and tinting from a generated atlas.
//!
//! Top row: native size, scaled, spinning around the center, swinging around
//! the bottom center. Bottom row: the four flip combinations, then tints.

mod common;

use bl_wgpu_sprite::glam::{Vec2, Vec4, vec2};
use bl_wgpu_sprite::{Camera2d, Filter, Sprite, SpriteBatch, SrcRect, View};
use common::{Demo, Gpu, Input};

const CELL: u32 = 16;

/// Cell 0 is an asymmetric "F", so flips are visible. Cell 1 is a crate.
fn atlas_pixel(x: u32, y: u32) -> [u8; 4] {
    let (cell, x) = (x / CELL, x % CELL);
    if cell == 0 {
        let stem = (3..6).contains(&x) && (2..14).contains(&y);
        let top = (3..13).contains(&x) && (2..5).contains(&y);
        let middle = (3..10).contains(&x) && (7..10).contains(&y);
        if stem || top || middle {
            [255, 220, 80, 255]
        } else {
            [40, 60, 120, 255]
        }
    } else {
        let border = x < 2 || y < 2 || x >= CELL - 2 || y >= CELL - 2;
        let brace = x.abs_diff(y) < 2;
        if border || brace {
            [110, 70, 35, 255]
        } else {
            [180, 125, 65, 255]
        }
    }
}

struct Basics {
    view: View,
    batch: SpriteBatch,
}

impl Demo for Basics {
    const TITLE: &'static str = "bl-wgpu-sprite: basics";

    fn new(gpu: &Gpu) -> Self {
        let atlas = gpu.texture(CELL * 2, CELL, Filter::Nearest, atlas_pixel);
        Self {
            view: View::new(&gpu.device, &gpu.renderer),
            batch: SpriteBatch::new(&atlas),
        }
    }

    fn update(&mut self, gpu: &Gpu, input: &Input, viewport: Vec2) {
        let cell = vec2(CELL as f32, CELL as f32);
        let letter = SrcRect::from_grid(0, 0, cell);
        let crate_ = SrcRect::from_grid(1, 0, cell);
        let big = |src| Sprite::new(src).scale(Vec2::splat(6.0));

        self.batch.clear();
        self.batch.push(Sprite::new(letter).at(vec2(60.0, 100.0)));
        self.batch.push(big(letter).at(vec2(140.0, 60.0)));
        self.batch.push(
            big(crate_)
                .origin(cell * 0.5)
                .at(vec2(340.0, 108.0))
                .rotation(input.time),
        );
        self.batch.push(
            big(crate_)
                .origin(vec2(cell.x * 0.5, cell.y))
                .at(vec2(500.0, 156.0))
                .rotation((input.time * 2.0).sin() * 0.6),
        );

        for i in 0..4u32 {
            self.batch.push(
                big(letter)
                    .at(vec2(60.0 + i as f32 * 120.0, 220.0))
                    .flip_x(i & 1 != 0)
                    .flip_y(i & 2 != 0),
            );
        }

        let tints = [
            Vec4::new(1.0, 0.3, 0.3, 1.0),
            Vec4::new(0.3, 1.0, 0.3, 1.0),
            Vec4::new(0.3, 0.5, 1.0, 1.0),
            Vec4::new(1.0, 1.0, 1.0, 0.35),
        ];
        for (i, tint) in tints.into_iter().enumerate() {
            self.batch.push(
                big(crate_)
                    .at(vec2(60.0 + i as f32 * 120.0, 360.0))
                    .tint(tint),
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
    common::run::<Basics>();
}
