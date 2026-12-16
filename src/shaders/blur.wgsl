// Post-processing: bright pass, separable gaussian blur, ACES composite.

struct PostParams {
    p: vec4<f32>,
};

@group(0) @binding(0) var<uniform> params: PostParams;
@group(0) @binding(1) var src: texture_2d<f32>;
@group(0) @binding(2) var smp: sampler;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_quad(@builtin(vertex_index) vi: u32) -> VOut {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    var o: VOut;
    o.clip = vec4<f32>(x, y, 0.0, 1.0);
    o.uv = vec2<f32>(x * 0.5 + 0.5, 0.5 - y * 0.5);
    return o;
}

@fragment
fn fs_bright(in: VOut) -> @location(0) vec4<f32> {
    let ts = 1.0 / vec2<f32>(textureDimensions(src));
    let c = (textureSample(src, smp, in.uv + vec2<f32>(-0.5, -0.5) * ts).rgb
        + textureSample(src, smp, in.uv + vec2<f32>(0.5, -0.5) * ts).rgb
        + textureSample(src, smp, in.uv + vec2<f32>(-0.5, 0.5) * ts).rgb
        + textureSample(src, smp, in.uv + vec2<f32>(0.5, 0.5) * ts).rgb) * 0.25;
    let threshold = params.p.x;
    let knee = params.p.y;
    let br = max(c.r, max(c.g, c.b));
    let soft = clamp(br - threshold + knee, 0.0, 2.0 * knee);
    let softc = soft * soft / (4.0 * knee + 1e-5);
    let contrib = max(softc, br - threshold) / max(br, 1e-5);
    return vec4<f32>(c * contrib, 1.0);
}

@fragment
fn fs_blur(in: VOut) -> @location(0) vec4<f32> {
    let d = params.p.xy;
    var c = textureSample(src, smp, in.uv).rgb * 0.227027;
    c += (textureSample(src, smp, in.uv + d * 1.3846153846).rgb + textureSample(src, smp, in.uv - d * 1.3846153846).rgb) * 0.3162162162;
    c += (textureSample(src, smp, in.uv + d * 3.2307692308).rgb + textureSample(src, smp, in.uv - d * 3.2307692308).rgb) * 0.0702702703;
    return vec4<f32>(c, 1.0);
}
