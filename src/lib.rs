//! Instanced 2D sprite rendering for wgpu.
//!
//! World and screen coordinates are in pixels, with y pointing down.
//! Sprites draw in the order they are pushed; no depth sorting is done.

mod batch;
mod renderer;
mod sprite;
mod texture;
mod view;

pub use batch::SpriteBatch;
pub use renderer::{BlendMode, SpriteRenderer, SpriteRendererDescriptor};
pub use sprite::{Sprite, SrcRect};
pub use texture::{Filter, SpriteTexture};
pub use view::{Camera2d, View};

pub use glam;
