# bl-wgpu-sprite

Instanced 2D sprite rendering for wgpu 30. You own the device, surface, render
targets and render passes; this crate records draws into your pass.

## Usage

```rust
use bl_wgpu_sprite::glam::{Vec2, vec2};
use bl_wgpu_sprite::{
    Camera2d, Filter, Sprite, SpriteBatch, SpriteRenderer, SpriteRendererDescriptor,
    SpriteTexture, SrcRect, View,
};

// Setup
let renderer = SpriteRenderer::new(&device, &SpriteRendererDescriptor::new(surface_format));
let texture = SpriteTexture::new(&device, &renderer, &atlas_view, Filter::Nearest);
let view = View::new(&device, &renderer);
let mut batch = SpriteBatch::new(&texture);

// When sprites change
batch.clear();
batch.push(
    Sprite::new(SrcRect::from_grid(1, 0, vec2(16.0, 24.0)))
        .at(vec2(40.0, 64.0))
        .origin(vec2(8.0, 24.0))
        .flip_x(true),
);
batch.upload(&device, &queue);

// Each frame
let viewport: Vec2 = vec2(width as f32, height as f32);
view.update(&queue, &Camera2d::default(), viewport);
renderer.draw(&mut pass, &view, &batch);
```

## Examples

All textures are generated in code. Escape closes the window.

| Command | Shows | Controls |
| --- | --- | --- |
| `cargo run --example basics` | Scale, rotation, pivots, flips, tints | |
| `cargo run --release --example bouncing` | Thousands of sprites in one draw call | Up/Down: add or remove |
| `cargo run --example camera` | Static tile world and fixed overlay | WASD/arrows, Z/X, Q/E, R |
| `cargo run --example blending` | Alpha, premultiplied, additive | |

## Conventions

- Pixel coordinates, origin top-left, y down. Positive rotation is clockwise.
- Sprites draw in push order, batches in the order you call `draw`.
- One texture and one blend mode per batch.
- `SrcRect` and `Sprite::origin` are in texels of the source image.
- `Sprite::tint` uses straight alpha in every blend mode.
- Use one `View` per camera drawn in the same submission.
- To keep pixel art crisp, use `Filter::Nearest`, an integer zoom and whole-pixel
  positions. The library does not snap positions for you.
- With `Filter::Linear` and `BlendMode::Alpha`, fully transparent texels can
  bleed their color into edges. Premultiplied textures avoid this.
