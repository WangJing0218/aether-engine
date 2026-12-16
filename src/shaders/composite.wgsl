// Final composite: HDR + bloom, ACES tonemap, vignette.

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

struct CompParams {
    a: vec4<f32>, // exposure, bloomA weight, bloomC weight, vignette
};

@group(0) @binding(0) var<uniform> comp: CompParams;
@group(0) @binding(1) var hdr_tex: texture_2d<f32>;
@group(0) @binding(2) var bloom_a: texture_2d<f32>;
@group(0) @binding(3) var bloom_c: texture_2d<f32>;
@group(0) @binding(4) var comp_smp: sampler;

@fragment
fn fs_composite(in: VOut) -> @location(0) vec4<f32> {
    var c = textureSample(hdr_tex, comp_smp, in.uv).rgb;
    c += textureSample(bloom_a, comp_smp, in.uv).rgb * comp.a.y;
    c += textureSample(bloom_c, comp_smp, in.uv).rgb * comp.a.z;
    let x = c * comp.a.x;
    // ACES filmic (Narkowicz fit)
    let a = 2.51;
    let b = 0.03;
    let cc = 2.43;
    let d = 0.59;
    let e = 0.14;
    var col = clamp((x * (a * x + b)) / (x * (cc * x + d) + e), vec3<f32>(0.0), vec3<f32>(1.0));
    // subtle vignette
    let q = in.uv - vec2<f32>(0.5);
    let vig = 1.0 - comp.a.w * dot(q, q) * 1.55;
    col *= clamp(vig, 0.0, 1.0);
    // gentle S-curve for a little more punch
    col = mix(col, col * col * (3.0 - 2.0 * col), 0.32);
    return vec4<f32>(col, 1.0);
}
