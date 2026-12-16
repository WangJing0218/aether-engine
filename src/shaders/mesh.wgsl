// Aether shared frame uniforms + mesh (instanced) shader.
// PBR-lite: sun with PCF shadows, hemisphere ambient, GGX specular, point lights,
// emissive with pulse, procedural patterns, animated water, exponential fog.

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
@group(0) @binding(1) var shadow_map: texture_depth_2d;
@group(0) @binding(2) var shadow_sampler: sampler_comparison;

// group 1: base colour texture for imported models (a 1x1 white texture for procedural shapes)
@group(1) @binding(0) var base_tex: texture_2d<f32>;
@group(1) @binding(1) var base_smp: sampler;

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
    @location(8) params: vec4<f32>,   // roughness, metallic, emissive_intensity, pattern_id
    @location(9) emissive: vec4<f32>, // rgb, water flag
    @location(10) extra: vec4<f32>,   // pattern color rgb, pattern scale
};

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) @interpolate(flat) color: vec4<f32>,
    @location(4) @interpolate(flat) params: vec4<f32>,
    @location(5) @interpolate(flat) emissive: vec4<f32>,
    @location(6) shadow: vec4<f32>,
    @location(7) extra: vec4<f32>,
};

@vertex
fn vs_main(v: VIn, i: Inst) -> VOut {
    let model = mat4x4<f32>(i.m0, i.m1, i.m2, i.m3);
    let world = (model * vec4<f32>(v.position, 1.0)).xyz;
    let sx = max(length(i.m0.xyz), 1e-5);
    let sy = max(length(i.m1.xyz), 1e-5);
    let sz = max(length(i.m2.xyz), 1e-5);
    let r = mat3x3<f32>(i.m0.xyz / sx, i.m1.xyz / sy, i.m2.xyz / sz);
    let n = normalize(r * (v.normal / vec3<f32>(sx, sy, sz)));
    var o: VOut;
    o.clip = frame.view_proj * vec4<f32>(world, 1.0);
    o.world = world;
    o.normal = n;
    o.uv = v.uv;
    o.color = i.color;
    o.params = i.params;
    o.emissive = i.emissive;
    o.shadow = frame.light_view_proj * vec4<f32>(world, 1.0);
    o.extra = i.extra;
    return o;
}

// ---- skinned variant (glTF joints/weights, up to 64 bones in a uniform palette) ----
struct SIn {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(11) joints: vec4<f32>,
    @location(12) weights: vec4<f32>,
};

@group(2) @binding(0) var<uniform> bones: array<mat4x4<f32>, 64>;

@vertex
fn vs_skinned(v: SIn, i: Inst) -> VOut {
    let j = vec4<i32>(i32(v.joints.x), i32(v.joints.y), i32(v.joints.z), i32(v.joints.w));
    let sk = bones[j.x] * v.weights.x + bones[j.y] * v.weights.y + bones[j.z] * v.weights.z + bones[j.w] * v.weights.w;
    let local = sk * vec4<f32>(v.position, 1.0);
    let ln = (sk * vec4<f32>(v.normal, 0.0)).xyz;
    let model = mat4x4<f32>(i.m0, i.m1, i.m2, i.m3);
    let world = (model * vec4<f32>(local.xyz, 1.0)).xyz;
    let sx = max(length(i.m0.xyz), 1e-5);
    let sy = max(length(i.m1.xyz), 1e-5);
    let sz = max(length(i.m2.xyz), 1e-5);
    let r = mat3x3<f32>(i.m0.xyz / sx, i.m1.xyz / sy, i.m2.xyz / sz);
    let n = normalize(r * (ln / vec3<f32>(sx, sy, sz)));
    var o: VOut;
    o.clip = frame.view_proj * vec4<f32>(world, 1.0);
    o.world = world;
    o.normal = n;
    o.uv = v.uv;
    o.color = i.color;
    o.params = i.params;
    o.emissive = i.emissive;
    o.shadow = frame.light_view_proj * vec4<f32>(world, 1.0);
    o.extra = i.extra;
    return o;
}

fn sky_color(dir: vec3<f32>) -> vec3<f32> {
    let sd = normalize(frame.sun_dir.xyz);
    let t = dir.y;
    var c = mix(frame.sky_horizon.rgb, frame.sky_top.rgb, pow(clamp(t, 0.0, 1.0), 0.42));
    c = mix(c, frame.sky_bottom.rgb, clamp(-t * 3.5, 0.0, 1.0));
    let s = max(dot(dir, sd), 0.0);
    c += frame.sky_sun.rgb * (pow(s, 6.0) * 0.30 + pow(s, 40.0) * 0.7) * frame.sky_params.x;
    return c;
}

fn shadow_factor(sh: vec4<f32>, n_dot_l: f32) -> f32 {
    if (sh.w <= 0.0) {
        return 1.0;
    }
    let proj = sh.xyz / sh.w;
    let uv = vec2<f32>(proj.x * 0.5 + 0.5, 0.5 - proj.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || proj.z > 1.0 || proj.z < 0.0) {
        return 1.0;
    }
    let bias = max(frame.shadow_texel.y * (1.0 - n_dot_l), frame.shadow_texel.y * 0.25);
    let texel = frame.shadow_texel.x;
    var sum = 0.0;
    for (var y = -1; y <= 1; y = y + 1) {
        for (var x = -1; x <= 1; x = x + 1) {
            let off = vec2<f32>(f32(x), f32(y)) * texel * 1.3;
            sum += textureSampleCompare(shadow_map, shadow_sampler, uv + off, proj.z - bias);
        }
    }
    return sum / 9.0;
}

fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(p * vec2<f32>(123.34, 456.21));
    q += dot(q, q + 45.32);
    return fract(q.x * q.y);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    var v = 0.0;
    var a = 0.5;
    var q = p;
    for (var i = 0; i < 3; i = i + 1) {
        v += a * vnoise(q);
        q = q * 2.03 + vec2<f32>(17.3, 9.1);
        a *= 0.5;
    }
    return v;
}

/// World-space planar coordinates for axis-aligned surfaces (metres).
fn planar_uv(world: vec3<f32>, n: vec3<f32>) -> vec2<f32> {
    let a = abs(n);
    if (a.y > 0.6 && a.y >= a.x && a.y >= a.z) {
        return world.xz;
    }
    if (a.x >= a.z) {
        return world.zy;
    }
    return world.xy;
}

fn ggx(n_dot_h: f32, roughness: f32) -> f32 {
    let a = roughness * roughness;
    let a2 = a * a;
    let d = n_dot_h * n_dot_h * (a2 - 1.0) + 1.0;
    return a2 / (3.14159265 * d * d + 1e-6);
}

@fragment
fn fs_main(in: VOut) -> @location(0) vec4<f32> {
    let time = frame.sky_params.w;
    let cam = frame.cam_pos.xyz;
    let V = normalize(cam - in.world);
    let sd = normalize(frame.sun_dir.xyz);
    let water = in.emissive.w > 0.5;
    let geo_n = normalize(in.normal);
    let sh = shadow_factor(in.shadow, max(dot(geo_n, sd), 0.0));
    // sampled in uniform control flow (implicit derivatives); white for non-textured shapes
    let tex_col = textureSample(base_tex, base_smp, in.uv).rgb;

    // ---- base material ----
    var albedo = in.color.rgb;
    let pat = i32(round(in.params.w));
    let wuv = planar_uv(in.world, geo_n);
    if (pat == 3) {
        albedo = tex_col * in.color.rgb;
    } else if (pat == 1) {
        let c = floor(in.uv.x * in.extra.w) + floor(in.uv.y * in.extra.w);
        let m = step(0.5, fract(c * 0.5));
        albedo = mix(albedo, in.extra.rgb, m * 0.55);
    } else if (pat == 2) {
        let s = step(0.5, fract((in.uv.x + in.uv.y) * in.extra.w));
        albedo = mix(albedo, in.extra.rgb, s * 0.65);
    } else if (pat == 4) {
        // running-bond bricks with mortar lines (world-space, patternScale = bricks per metre)
        let w = wuv * in.extra.w;
        let row = floor(w.y * 2.0);
        let shift = step(0.5, fract(row * 0.5));
        let bu = w.x + shift * 0.5;
        let fu = fract(bu);
        let fv = fract(w.y * 2.0);
        let mx = smoothstep(0.0, 0.05, min(fu, 1.0 - fu));
        let my = smoothstep(0.0, 0.09, min(fv, 1.0 - fv));
        let mortar = clamp(mx * my, 0.0, 1.0);
        let tint = hash21(vec2<f32>(floor(bu), row));
        albedo = mix(in.extra.rgb, albedo * (0.86 + 0.28 * tint), mortar);
    } else if (pat == 5) {
        // wooden planks: horizontal boards with grain
        let w = wuv * in.extra.w;
        let row = floor(w.y * 4.0);
        let fv = fract(w.y * 4.0);
        let grain = fbm(vec2<f32>(w.x * 1.7 + row * 7.3, w.y * 9.0));
        let seam = smoothstep(0.0, 0.08, min(fv, 1.0 - fv));
        let tint = hash21(vec2<f32>(row, 3.7));
        albedo = mix(in.extra.rgb, albedo * (0.80 + 0.38 * grain) * (0.88 + 0.24 * tint), seam);
    } else if (pat == 6) {
        // neon grid lines (patternScale = cells per metre)
        let w = wuv * in.extra.w;
        let g = abs(fract(w) - 0.5);
        let line = smoothstep(0.43, 0.495, max(g.x, g.y));
        albedo = mix(albedo, in.extra.rgb, line * 0.9);
    } else if (pat == 7) {
        // square tiles with grout
        let w = wuv * in.extra.w;
        let f = fract(w);
        let d = min(min(f.x, 1.0 - f.x), min(f.y, 1.0 - f.y));
        let grout = smoothstep(0.0, 0.055, d);
        let tint = hash21(floor(w));
        albedo = mix(in.extra.rgb, albedo * (0.88 + 0.22 * tint), grout);
    }
    var N = geo_n;
    var rough = clamp(in.params.x, 0.03, 1.0);
    var metal = clamp(in.params.y, 0.0, 1.0);
    var emissive = in.emissive.rgb * in.params.z;
    var col = vec3<f32>(0.0);
    // organic mottling so flat colours stop looking like plastic (not for textures / water)
    if (!water && pat != 3) {
        let nz = fbm(in.world.xz * 1.9 + in.world.yy * 1.3 + vec2<f32>(3.1, 7.7));
        albedo = albedo * (0.90 + 0.20 * nz);
        rough = clamp(rough * (0.82 + 0.36 * nz), 0.03, 1.0);
    }

    if (water) {
        // ---- animated water: gentle wave normals, fresnel sky reflection, sun glint path ----
        let p = in.world.xz;
        let t = time;
        let hx = cos(p.x * 0.21 + t * 0.70) * 0.050
            + cos((p.x + p.y) * 0.37 + t * 1.05) * 0.030
            + cos(p.x * 1.10 - p.y * 0.45 + t * 1.80) * 0.010;
        let hz = cos(p.y * 0.30 - t * 0.85) * 0.050
            + cos((p.x + p.y) * 0.37 + t * 1.05) * 0.030
            + cos(p.y * 0.95 + p.x * 0.40 - t * 1.60) * 0.010;
        N = normalize(vec3<f32>(-hx * 0.95, 1.0, -hz * 0.95));
        let NdotV = max(dot(N, V), 0.001);
        let fres = 0.035 + 0.50 * pow(1.0 - NdotV, 4.0);
        // smooth the normal for the mirror reflection so the horizon blends without banding;
        // the full normal is still used for the sun glint below
        let Nr = normalize(vec3<f32>(N.x * 0.22, N.y, N.z * 0.22));
        let R = reflect(-V, Nr);
        let refl = sky_color(normalize(vec3<f32>(R.x, max(R.y, 0.015), R.z)));
        // deep water body colour: dark teal, brighter where it faces the sun
        let deep = albedo * (0.85 + 0.55 * max(dot(N, sd), 0.0)) * (0.70 + 0.55 * frame.amb_sky.rgb);
        var wc = mix(deep, refl, clamp(fres, 0.0, 1.0));
        // sun glint: tight sparkle + wide sheen
        let H = normalize(V + sd);
        let ndh = max(dot(N, H), 0.0);
        let glint = pow(ndh, 520.0) * 5.0 + pow(ndh, 64.0) * 0.28;
        wc += frame.sun_color.rgb * frame.sun_dir.w * glint * sh;
        // point lights shimmer
        let pc = i32(frame.render_params.w);
        for (var i = 0; i < 8; i = i + 1) {
            if (i >= pc) { break; }
            let lp = frame.point_pos[i].xyz;
            let lr = frame.point_pos[i].w;
            let lc = frame.point_col[i].rgb * frame.point_col[i].w;
            let d = lp - in.world;
            let dist = length(d);
            let L = d / max(dist, 1e-4);
            let att = pow(clamp(1.0 - dist / lr, 0.0, 1.0), 2.0);
            wc += lc * att * (0.06 + pow(max(dot(N, normalize(L + V)), 0.0), 120.0) * 0.5);
        }
        col = wc;
    } else {
        // ---- standard PBR-lite ----
        let NdotV = max(dot(N, V), 0.001);
        let NdotL = max(dot(N, sd), 0.0);
        let H = normalize(V + sd);
        let NdotH = max(dot(N, H), 0.0);
        let VdotH = max(dot(V, H), 0.0);
        let F0 = mix(vec3<f32>(0.04), albedo, metal);
        let F = F0 + (vec3<f32>(1.0) - F0) * pow(1.0 - VdotH, 5.0);
        let D = ggx(NdotH, rough);
        let k = (rough + 1.0) * (rough + 1.0) / 8.0;
        let G = (NdotV / (NdotV * (1.0 - k) + k)) * (NdotL / (NdotL * (1.0 - k) + k));
        let spec = (D * G * F) / (4.0 * NdotV * NdotL + 0.001);
        let sun = frame.sun_color.rgb * frame.sun_dir.w;
        col += (albedo * (1.0 - metal) * NdotL + spec * NdotL) * sun * sh;

        // hemisphere ambient + cheap sky reflection
        let hemi = mix(frame.amb_ground.rgb, frame.amb_sky.rgb, N.y * 0.5 + 0.5) * frame.amb_sky.w;
        let R = reflect(-V, N);
        let env = sky_color(normalize(vec3<f32>(R.x, abs(R.y) + 0.05, R.z)));
        let env_spec = env * F * (1.0 - rough * 0.75) * 0.55;
        col += albedo * hemi * (1.0 - metal * 0.7) + env_spec;

        // point lights
        let pc = i32(frame.render_params.w);
        for (var i = 0; i < 8; i = i + 1) {
            if (i >= pc) { break; }
            let lp = frame.point_pos[i].xyz;
            let lr = frame.point_pos[i].w;
            let lc = frame.point_col[i].rgb * frame.point_col[i].w;
            let d = lp - in.world;
            let dist = length(d);
            let L = d / max(dist, 1e-4);
            let att = pow(clamp(1.0 - dist / lr, 0.0, 1.0), 2.0);
            let ndl = max(dot(N, L), 0.0);
            let H2 = normalize(L + V);
            let sp = pow(max(dot(N, H2), 0.0), mix(90.0, 12.0, rough)) * 0.35;
            col += (albedo * ndl + vec3<f32>(sp)) * lc * att;
        }
    }

    // emissive with gentle pulse
    if (!water) {
        col += emissive * (0.86 + 0.14 * sin(time * 2.6 + in.world.x * 1.3 + in.world.z * 0.7));
    } else {
        col += emissive * 0.5;
    }

    // exponential-squared fog
    let dist = length(cam - in.world);
    let fden = frame.fog.w;
    let f = 1.0 - exp(-(dist * fden) * (dist * fden));
    col = mix(col, frame.fog.rgb, clamp(f, 0.0, 0.92));

    return vec4<f32>(col, 1.0);
}
