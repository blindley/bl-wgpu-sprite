struct View {
    view_proj: mat4x4<f32>,
}

@group(0) @binding(0) var<uniform> view: View;
@group(1) @binding(0) var sprite_texture: texture_2d<f32>;
@group(1) @binding(1) var sprite_sampler: sampler;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) size: vec2<f32>,
    @location(2) origin: vec2<f32>,
    @location(3) src_min: vec2<f32>,
    @location(4) src_size: vec2<f32>,
    @location(5) rotation: vec2<f32>,
    @location(6) tint: vec4<f32>,
    @location(7) flags: u32,
}

struct VertexOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) texel: vec2<f32>,
    @location(1) @interpolate(flat) texel_min: vec2<f32>,
    @location(2) @interpolate(flat) texel_max: vec2<f32>,
    @location(3) @interpolate(flat) tint: vec4<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) index: u32, in: VertexInput) -> VertexOutput {
    // Triangle strip: (0,0) (1,0) (0,1) (1,1).
    let corner = vec2<f32>(f32(index & 1u), f32(index >> 1u));
    let local = corner * in.size - in.origin;
    let rotated = vec2<f32>(
        local.x * in.rotation.x - local.y * in.rotation.y,
        local.x * in.rotation.y + local.y * in.rotation.x,
    );
    let flip = vec2<bool>((in.flags & 1u) != 0u, (in.flags & 2u) != 0u);
    let uv = select(corner, vec2<f32>(1.0) - corner, flip);

    var out: VertexOutput;
    out.clip = view.view_proj * vec4<f32>(in.position + rotated, 0.0, 1.0);
    out.texel = in.src_min + uv * in.src_size;
    out.texel_min = in.src_min + vec2<f32>(0.5);
    out.texel_max = in.src_min + in.src_size - vec2<f32>(0.5);
    out.tint = in.tint;
    return out;
}

// Clamping to texel centers keeps neighbouring atlas entries from bleeding in.
fn sample_sprite(in: VertexOutput) -> vec4<f32> {
    let texel = clamp(in.texel, in.texel_min, in.texel_max);
    let uv = texel / vec2<f32>(textureDimensions(sprite_texture));
    return textureSampleLevel(sprite_texture, sprite_sampler, uv, 0.0);
}

@fragment
fn fs_straight(in: VertexOutput) -> @location(0) vec4<f32> {
    return sample_sprite(in) * in.tint;
}

@fragment
fn fs_premultiplied(in: VertexOutput) -> @location(0) vec4<f32> {
    return sample_sprite(in) * vec4<f32>(in.tint.rgb * in.tint.a, in.tint.a);
}
