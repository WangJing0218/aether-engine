// Additive camera-facing glow particles (instanced quads generated in the vertex shader).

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

struct PIn {
    @location(0) pos_size: vec4<f32>,
    @location(1) color: vec4<f32>,
    @location(2) extra: vec4<f32>, // x = kind (0 glow, 1 ring), y = life fraction
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) extra: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vi: u32, p: PIn) -> VOut {
    var corners = array<vec2<f32>, 6>(
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, -1.0), vec2<f32>(1.0, 1.0),
        vec2<f32>(-1.0, -1.0), vec2<f32>(1.0, 1.0), vec2<f32>(-1.0, 1.0)
    );
    let c = corners[vi];
    let center = p.pos_size.xyz;
    let dir = normalize(frame.cam_pos.xyz - center + vec3<f32>(1e-5, 0.0, 0.0));
    var right = cross(vec3<f32>(0.0, 1.0, 0.0), dir);
    let rl = length(right);
    if (rl < 0.01) {
        right = vec3<f32>(1.0, 0.0, 0.0);
    } else {
        right = right / rl;
    }
    let up = cross(dir, right);
    let world = center + (right * c.x + up * c.y) * p.pos_size.w;
    var o: VOut;
    o.clip = frame.view_proj * vec4<f32>(world, 1.0);
    o.uv = c;
    o.color = p.color;
    o.extra = p.extra;
    return o;
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let d = length(in.uv);
    var k = 0.0;
    if (in.extra.x < 0.5) {
        // soft glow dot
        let a = smoothstep(1.0, 0.0, d);
        k = a * a * in.color.a * 2.4;
    } else {
        // shockwave ring: thin bright band near the outer edge, soft inner fill
        let band = exp(-pow((d - 0.82) * 7.5, 2.0));
        let inner = smoothstep(0.82, 0.0, d) * 0.12;
        k = (band + inner) * in.color.a * 1.8;
    }
    return vec4<f32>(in.color.rgb * k, k);
}
