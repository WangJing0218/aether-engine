// ---------------------------------------------------------------------------
// Quaternions ([x, y, z, w]) and quaternion-based TRS (included by math.rs)
// ---------------------------------------------------------------------------

pub fn quat_mul(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (ax, ay, az, aw) = (a[0], a[1], a[2], a[3]);
    let (bx, by, bz, bw) = (b[0], b[1], b[2], b[3]);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

pub fn quat_from_axis_angle(axis: V3, angle: f32) -> [f32; 4] {
    let a = normalize(axis);
    let h = angle * 0.5;
    let s = h.sin();
    [a[0] * s, a[1] * s, a[2] * s, h.cos()]
}

pub fn quat_from_euler(r: V3) -> [f32; 4] {
    // R = Ry * Rx * Rz
    let qx = [(r[0] * 0.5).sin(), 0.0, 0.0, (r[0] * 0.5).cos()];
    let qy = [0.0, (r[1] * 0.5).sin(), 0.0, (r[1] * 0.5).cos()];
    let qz = [0.0, 0.0, (r[2] * 0.5).sin(), (r[2] * 0.5).cos()];
    quat_mul(quat_mul(qy, qx), qz)
}

pub fn quat_to_mat3(q: [f32; 4]) -> [[f32; 3]; 3] {
    let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
    // row-major rows
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
        [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
        [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
    ]
}

pub fn euler_from_quat(q: [f32; 4]) -> V3 {
    let m = quat_to_mat3(q);
    let sx = (-m[1][2]).clamp(-1.0, 1.0);
    let x = sx.asin();
    let (y, z) = if sx.abs() < 0.99999 {
        (m[0][2].atan2(m[2][2]), m[1][0].atan2(m[1][1]))
    } else {
        ((-m[2][0]).atan2(m[0][0]), 0.0)
    };
    [x, y, z]
}

pub fn mat4_from_quat_scale_translation(q: [f32; 4], s: V3, t: V3) -> Mat4 {
    let m = quat_to_mat3(q);
    Mat4([
        [m[0][0] * s[0], m[1][0] * s[0], m[2][0] * s[0], 0.0],
        [m[0][1] * s[1], m[1][1] * s[1], m[2][1] * s[1], 0.0],
        [m[0][2] * s[2], m[1][2] * s[2], m[2][2] * s[2], 0.0],
        [t[0], t[1], t[2], 1.0],
    ])
}
