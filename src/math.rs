//! Minimal right-handed, Y-up math (forward = -Z), column-major matrices (WGSL layout).
#![allow(dead_code)]

pub type V3 = [f32; 3];

#[inline]
pub fn v3(x: f32, y: f32, z: f32) -> V3 {
    [x, y, z]
}
#[inline]
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[inline]
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[inline]
pub fn mul(a: V3, s: f32) -> V3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[inline]
pub fn dot(a: V3, b: V3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[inline]
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[inline]
pub fn length(a: V3) -> f32 {
    dot(a, a).sqrt()
}
#[inline]
pub fn normalize(a: V3) -> V3 {
    let l = length(a);
    if l > 1e-8 {
        mul(a, 1.0 / l)
    } else {
        [0.0, 1.0, 0.0]
    }
}
#[inline]
pub fn lerp3(a: V3, b: V3, t: f32) -> V3 {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Column-major 4x4 matrix.
#[derive(Clone, Copy, Debug)]
pub struct Mat4(pub [[f32; 4]; 4]);

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4([
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]);

    pub fn cols(&self) -> &[[f32; 4]; 4] {
        &self.0
    }

    pub fn mul(&self, o: &Mat4) -> Mat4 {
        let a = &self.0;
        let b = &o.0;
        let mut r = [[0.0f32; 4]; 4];
        for c in 0..4 {
            for row in 0..4 {
                r[c][row] = a[0][row] * b[c][0] + a[1][row] * b[c][1] + a[2][row] * b[c][2] + a[3][row] * b[c][3];
            }
        }
        Mat4(r)
    }

    pub fn transform_point(&self, p: V3) -> V3 {
        let m = &self.0;
        let x = m[0][0] * p[0] + m[1][0] * p[1] + m[2][0] * p[2] + m[3][0];
        let y = m[0][1] * p[0] + m[1][1] * p[1] + m[2][1] * p[2] + m[3][1];
        let z = m[0][2] * p[0] + m[1][2] * p[1] + m[2][2] * p[2] + m[3][2];
        let w = m[0][3] * p[0] + m[1][3] * p[1] + m[2][3] * p[2] + m[3][3];
        if w.abs() > 1e-8 {
            [x / w, y / w, z / w]
        } else {
            [x, y, z]
        }
    }

    pub fn from_translation_rotation_scale(t: V3, rot: V3, s: V3) -> Mat4 {
        // R = Ry * Rx * Rz (extrinsic XYZ euler)
        let (sx, cx) = rot[0].sin_cos();
        let (sy, cy) = rot[1].sin_cos();
        let (sz, cz) = rot[2].sin_cos();
        let r00 = cy * cz + sy * sx * sz;
        let r01 = -cy * sz + sy * sx * cz;
        let r02 = sy * cx;
        let r10 = cx * sz;
        let r11 = cx * cz;
        let r12 = -sx;
        let r20 = -sy * cz + cy * sx * sz;
        let r21 = sy * sz + cy * sx * cz;
        let r22 = cy * cx;
        // columns scaled
        Mat4([
            [r00 * s[0], r10 * s[0], r20 * s[0], 0.0],
            [r01 * s[1], r11 * s[1], r21 * s[1], 0.0],
            [r02 * s[2], r12 * s[2], r22 * s[2], 0.0],
            [t[0], t[1], t[2], 1.0],
        ])
    }

    pub fn perspective_rh_zo(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> Mat4 {
        let f = 1.0 / (fov_y_rad * 0.5).tan();
        let nf = 1.0 / (near - far);
        Mat4([
            [f / aspect, 0.0, 0.0, 0.0],
            [0.0, f, 0.0, 0.0],
            [0.0, 0.0, far * nf, -1.0],
            [0.0, 0.0, far * near * nf, 0.0],
        ])
    }

    pub fn ortho_rh_zo(l: f32, r: f32, b: f32, t: f32, near: f32, far: f32) -> Mat4 {
        Mat4([
            [2.0 / (r - l), 0.0, 0.0, 0.0],
            [0.0, 2.0 / (t - b), 0.0, 0.0],
            [0.0, 0.0, -1.0 / (far - near), 0.0],
            [
                -(r + l) / (r - l),
                -(t + b) / (t - b),
                -near / (far - near),
                1.0,
            ],
        ])
    }

    pub fn look_at_rh(eye: V3, target: V3, up: V3) -> Mat4 {
        let f = normalize(sub(target, eye));
        let s = normalize(cross(f, up));
        let u = cross(s, f);
        // view matrix (world -> view), camera looks down -Z
        Mat4([
            [s[0], u[0], -f[0], 0.0],
            [s[1], u[1], -f[1], 0.0],
            [s[2], u[2], -f[2], 0.0],
            [-dot(s, eye), -dot(u, eye), dot(f, eye), 1.0],
        ])
    }

    pub fn invert(&self) -> Mat4 {
        let m = &self.0;
        // column-major to row-major 4x4
        let a: [[f32; 4]; 4] = [
            [m[0][0], m[1][0], m[2][0], m[3][0]],
            [m[0][1], m[1][1], m[2][1], m[3][1]],
            [m[0][2], m[1][2], m[2][2], m[3][2]],
            [m[0][3], m[1][3], m[2][3], m[3][3]],
        ];
        let mut inv = [[0.0f32; 4]; 4];
        inv[0][0] = a[1][1] * a[2][2] * a[3][3] - a[1][1] * a[2][3] * a[3][2] - a[1][2] * a[2][1] * a[3][3]
            + a[1][2] * a[2][3] * a[3][1]
            + a[1][3] * a[2][1] * a[3][2]
            - a[1][3] * a[2][2] * a[3][1];
        inv[0][1] = -a[0][1] * a[2][2] * a[3][3] + a[0][1] * a[2][3] * a[3][2] + a[0][2] * a[2][1] * a[3][3]
            - a[0][2] * a[2][3] * a[3][1]
            - a[0][3] * a[2][1] * a[3][2]
            + a[0][3] * a[2][2] * a[3][1];
        inv[0][2] = a[0][1] * a[1][2] * a[3][3] - a[0][1] * a[1][3] * a[3][2] - a[0][2] * a[1][1] * a[3][3]
            + a[0][2] * a[1][3] * a[3][1]
            + a[0][3] * a[1][1] * a[3][2]
            - a[0][3] * a[1][2] * a[3][1];
        inv[0][3] = -a[0][1] * a[1][2] * a[2][3] + a[0][1] * a[1][3] * a[2][2] + a[0][2] * a[1][1] * a[2][3]
            - a[0][2] * a[1][3] * a[2][1]
            - a[0][3] * a[1][1] * a[2][2]
            + a[0][3] * a[1][2] * a[2][1];
        inv[1][0] = -a[1][0] * a[2][2] * a[3][3] + a[1][0] * a[2][3] * a[3][2] + a[1][2] * a[2][0] * a[3][3]
            - a[1][2] * a[2][3] * a[3][0]
            - a[1][3] * a[2][0] * a[3][2]
            + a[1][3] * a[2][2] * a[3][0];
        inv[1][1] = a[0][0] * a[2][2] * a[3][3] - a[0][0] * a[2][3] * a[3][2] - a[0][2] * a[2][0] * a[3][3]
            + a[0][2] * a[2][3] * a[3][0]
            + a[0][3] * a[2][0] * a[3][2]
            - a[0][3] * a[2][2] * a[3][0];
        inv[1][2] = -a[0][0] * a[1][2] * a[3][3] + a[0][0] * a[1][3] * a[3][2] + a[0][2] * a[1][0] * a[3][3]
            - a[0][2] * a[1][3] * a[3][0]
            - a[0][3] * a[1][0] * a[3][2]
            + a[0][3] * a[1][2] * a[3][0];
        inv[1][3] = a[0][0] * a[1][2] * a[2][3] - a[0][0] * a[1][3] * a[2][2] - a[0][2] * a[1][0] * a[2][3]
            + a[0][2] * a[1][3] * a[2][0]
            + a[0][3] * a[1][0] * a[2][2]
            - a[0][3] * a[1][2] * a[2][0];
        inv[2][0] = a[1][0] * a[2][1] * a[3][3] - a[1][0] * a[2][3] * a[3][1] - a[1][1] * a[2][0] * a[3][3]
            + a[1][1] * a[2][3] * a[3][0]
            + a[1][3] * a[2][0] * a[3][1]
            - a[1][3] * a[2][1] * a[3][0];
        inv[2][1] = -a[0][0] * a[2][1] * a[3][3] + a[0][0] * a[2][3] * a[3][1] + a[0][1] * a[2][0] * a[3][3]
            - a[0][1] * a[2][3] * a[3][0]
            - a[0][3] * a[2][0] * a[3][1]
            + a[0][3] * a[2][1] * a[3][0];
        inv[2][2] = a[0][0] * a[1][1] * a[3][3] - a[0][0] * a[1][3] * a[3][1] - a[0][1] * a[1][0] * a[3][3]
            + a[0][1] * a[1][3] * a[3][0]
            + a[0][3] * a[1][0] * a[3][1]
            - a[0][3] * a[1][1] * a[3][0];
        inv[2][3] = -a[0][0] * a[1][1] * a[2][3] + a[0][0] * a[1][3] * a[2][1] + a[0][1] * a[1][0] * a[2][3]
            - a[0][1] * a[1][3] * a[2][0]
            - a[0][3] * a[1][0] * a[2][1]
            + a[0][3] * a[1][1] * a[2][0];
        inv[3][0] = -a[1][0] * a[2][1] * a[3][2] + a[1][0] * a[2][2] * a[3][1] + a[1][1] * a[2][0] * a[3][2]
            - a[1][1] * a[2][2] * a[3][0]
            - a[1][2] * a[2][0] * a[3][1]
            + a[1][2] * a[2][1] * a[3][0];
        inv[3][1] = a[0][0] * a[2][1] * a[3][2] - a[0][0] * a[2][2] * a[3][1] - a[0][1] * a[2][0] * a[3][2]
            + a[0][1] * a[2][2] * a[3][0]
            + a[0][2] * a[2][0] * a[3][1]
            - a[0][2] * a[2][1] * a[3][0];
        inv[3][2] = -a[0][0] * a[1][1] * a[3][2] + a[0][0] * a[1][2] * a[3][1] + a[0][1] * a[1][0] * a[3][2]
            - a[0][1] * a[1][2] * a[3][0]
            - a[0][2] * a[1][0] * a[3][1]
            + a[0][2] * a[1][1] * a[3][0];
        inv[3][3] = a[0][0] * a[1][1] * a[2][2] - a[0][0] * a[1][2] * a[2][1] - a[0][1] * a[1][0] * a[2][2]
            + a[0][1] * a[1][2] * a[2][0]
            + a[0][2] * a[1][0] * a[2][1]
            - a[0][2] * a[1][1] * a[2][0];
        let det = a[0][0] * inv[0][0] + a[0][1] * inv[1][0] + a[0][2] * inv[2][0] + a[0][3] * inv[3][0];
        let det = if det.abs() < 1e-12 { 1.0 } else { 1.0 / det };
        // transpose back to column-major
        Mat4([
            [inv[0][0] * det, inv[1][0] * det, inv[2][0] * det, inv[3][0] * det],
            [inv[0][1] * det, inv[1][1] * det, inv[2][1] * det, inv[3][1] * det],
            [inv[0][2] * det, inv[1][2] * det, inv[2][2] * det, inv[3][2] * det],
            [inv[0][3] * det, inv[1][3] * det, inv[2][3] * det, inv[3][3] * det],
        ])
    }
}

include!("quat_inc.rs");
