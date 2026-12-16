// Procedural sky: sunset gradient, sun disc + halo, horizon band, stars.

struct Frame {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_view_proj: mat4x4<f32>,
    cam_pos: vec4<f32>,
    sun_dir: vec4<f32>,
    sun_color: vec4<f32>,
    amb_sky: vec4<f32>,
    amb_ground: vec4<f32>,
    fog: vec4<f32>,
    sky_top: vec4<f32>,
    sky_horizon: vec4<f32>,
    sky_bottom: vec4<f32>,
    sky_sun: vec4<f32>,
    sky_params: vec4<f32>,   // glow, stars, sun_size, time
    render_params: vec4<f32>,
    shadow_texel: vec4<f32>,
    point_pos: array<vec4<f32>, 8>,
    point_col: array<vec4<f32>, 8>,
};

@group(0) @binding(0) var<uniform> frame: Frame;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) ndc: vec2<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32) -> VOut {
    let x = f32((vi << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(vi & 2u) * 2.0 - 1.0;
    var o: VOut;
    o.clip = vec4<f32>(x, y, 1.0, 1.0);
    o.ndc = vec2<f32>(x, y);
    return o;
}

fn hash13(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let p0 = frame.inv_view_proj * vec4<f32>(in.ndc, 1.0, 1.0);
    let dir = normalize(p0.xyz / p0.w - frame.cam_pos.xyz);
    let sd = normalize(frame.sun_dir.xyz);
    let glow = frame.sky_params.x;
    let stars = frame.sky_params.y;
    let sun_size = frame.sky_params.z;
    let time = frame.sky_params.w;

    let t = dir.y;
    var c = mix(frame.sky_horizon.rgb, frame.sky_top.rgb, pow(clamp(t * 4.3, 0.0, 1.0), 0.85));
    // below the horizon fade to the bottom colour
    c = mix(c, frame.sky_bottom.rgb, clamp(-t * 4.0, 0.0, 1.0));

    // azimuth factor: 1 towards the sun, 0 behind the camera
    let az = normalize(vec2<f32>(dir.x, dir.z) + vec2<f32>(1e-5, 0.0));
    let saz = normalize(vec2<f32>(sd.x, sd.z) + vec2<f32>(1e-5, 0.0));
    let azf = pow(max(dot(az, saz) * 0.5 + 0.5, 0.0), 2.5);

    // warm band hugging the horizon + magenta belt a little higher up
    let band = exp(-abs(t) * 8.0) * azf;
    c += frame.sky_sun.rgb * band * 0.65 * glow;
    let belt = exp(-pow((t - 0.11) * 8.0, 2.0)) * (0.25 + 0.75 * azf);
    c += vec3<f32>(0.36, 0.075, 0.13) * belt * 0.34 * glow;

    // sun halo
    let s = max(dot(dir, sd), 0.0);
    c += frame.sky_sun.rgb * (pow(s, 12.0) * 0.12 + pow(s, 80.0) * 0.42 + pow(s, 420.0) * 0.95) * glow;

    // sun disc
    let ang = acos(clamp(dot(dir, sd), -1.0, 1.0));
    let disc = 1.0 - smoothstep(sun_size * 0.82, sun_size * 1.18, ang);
    c += frame.sun_color.rgb * disc * 2.0;

    // stars (fade with daylight and near the horizon)
    let cell = floor(dir * 190.0);
    let h = hash13(cell);
    let tw = 0.65 + 0.35 * sin(time * 1.5 + h * 40.0);
    let star = step(0.9968, h) * tw * smoothstep(0.04, 0.35, t) * (1.0 - clamp(band * 2.0 + s * 1.2, 0.0, 1.0));
    c += vec3<f32>(0.85, 0.9, 1.0) * star * stars * 2.2;

    return vec4<f32>(c, 1.0);
}
