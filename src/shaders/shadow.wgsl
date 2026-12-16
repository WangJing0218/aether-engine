// Depth-only shadow pass.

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
    sky_params: vec4<f32>,
    render_params: vec4<f32>,
    shadow_texel: vec4<f32>,
    point_pos: array<vec4<f32>, 8>,
    point_col: array<vec4<f32>, 8>,
};

@group(0) @binding(0) var<uniform> frame: Frame;

struct VIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct Inst {
    @location(3) m0: vec4<f32>,
    @location(4) m1: vec4<f32>,
    @location(5) m2: vec4<f32>,
    @location(6) m3: vec4<f32>,
    @location(7) color: vec4<f32>,
    @location(8) params: vec4<f32>,
    @location(9) emissive: vec4<f32>,
    @location(10) extra: vec4<f32>,
};

@vertex
fn vs_main(v: VIn, i: Inst) -> @builtin(position) vec4<f32> {
    let model = mat4x4<f32>(i.m0, i.m1, i.m2, i.m3);
    let world = (model * vec4<f32>(v.position, 1.0)).xyz;
    return frame.light_view_proj * vec4<f32>(world, 1.0);
}
