// Immediate-mode HUD: screen-space textured quads (pixel font glyphs + solid rects).
// Instance rect is in virtual 720p pixels; `screen` holds the real target size and scale.

struct HudParams {
    screen: vec4<f32>, // x = target width, y = target height, z = scale (target_h / 720), w = unused
};

@group(0) @binding(0) var<uniform> params: HudParams;
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

struct HIn {
    @location(0) rect: vec4<f32>,  // x, y, w, h (virtual pixels, origin top-left)
    @location(1) uv: vec4<f32>,    // u0, v0, u1, v1
    @location(2) color: vec4<f32>,
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, h: HIn) -> VOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 0.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(0.0, 0.0), vec2<f32>(1.0, 1.0), vec2<f32>(0.0, 1.0)
    );
    let c = corners[vi];
    let s = params.screen.z;
    let px = (h.rect.x + c.x * h.rect.z) * s;
    let py = (h.rect.y + c.y * h.rect.w) * s;
    var o: VOut;
    o.clip = vec4<f32>(px / params.screen.x * 2.0 - 1.0, 1.0 - py / params.screen.y * 2.0, 0.0, 1.0);
    o.uv = mix(h.uv.xy, h.uv.zw, c);
    o.color = h.color;
    return o;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let a = textureSample(atlas, smp, in.uv).r;
    return vec4<f32>(in.color.rgb, in.color.a * a);
}
