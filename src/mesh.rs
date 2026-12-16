//! Procedural mesh library — no asset files, everything is generated at startup.
#![allow(dead_code)]

use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Debug, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
}

#[derive(Clone, Debug)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

struct Builder {
    v: Vec<Vertex>,
    i: Vec<u32>,
}

impl Builder {
    fn new() -> Self {
        Builder { v: vec![], i: vec![] }
    }
    fn tri(&mut self, a: Vertex, b: Vertex, c: Vertex) {
        let base = self.v.len() as u32;
        self.v.push(a);
        self.v.push(b);
        self.v.push(c);
        self.i.extend_from_slice(&[base, base + 1, base + 2]);
    }
    /// Flat quad with vertices in counter-clockwise order when seen from the front.
    fn quad(&mut self, p: [[f32; 3]; 4], n: [f32; 3], uv: [[f32; 2]; 4]) {
        let v = |k: usize| Vertex { pos: p[k], normal: n, uv: uv[k] };
        let base = self.v.len() as u32;
        self.v.push(v(0));
        self.v.push(v(1));
        self.v.push(v(2));
        self.v.push(v(3));
        self.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

pub fn generate(shape: &str) -> MeshData {
    match shape {
        "box" => box_mesh(),
        "sphere" => sphere_mesh(16, 32),
        "plane" => plane_mesh(),
        "cylinder" => cylinder_mesh(24),
        "cone" => cone_mesh(24),
        "torus" => torus_mesh(28, 16),
        "pyramid" => pyramid_mesh(),
        "octa" => octa_mesh(),
        _ => box_mesh(),
    }
}

fn box_mesh() -> MeshData {
    let mut b = Builder::new();
    let h = 0.5f32;
    // +Z
    b.quad([[-h, -h, h], [h, -h, h], [h, h, h], [-h, h, h]], [0.0, 0.0, 1.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // -Z
    b.quad([[h, -h, -h], [-h, -h, -h], [-h, h, -h], [h, h, -h]], [0.0, 0.0, -1.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // +X
    b.quad([[h, -h, h], [h, -h, -h], [h, h, -h], [h, h, h]], [1.0, 0.0, 0.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // -X
    b.quad([[-h, -h, -h], [-h, -h, h], [-h, h, h], [-h, h, -h]], [-1.0, 0.0, 0.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // +Y
    b.quad([[-h, h, h], [h, h, h], [h, h, -h], [-h, h, -h]], [0.0, 1.0, 0.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    // -Y
    b.quad([[-h, -h, -h], [h, -h, -h], [h, -h, h], [-h, -h, h]], [0.0, -1.0, 0.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    MeshData { vertices: b.v, indices: b.i }
}

fn sphere_mesh(rings: u32, sectors: u32) -> MeshData {
    let mut v = vec![];
    let mut idx = vec![];
    let r = 0.5f32;
    for y in 0..=rings {
        let phi = std::f32::consts::PI * y as f32 / rings as f32;
        for x in 0..=sectors {
            let theta = std::f32::consts::TAU * x as f32 / sectors as f32;
            let nx = phi.sin() * theta.cos();
            let ny = phi.cos();
            let nz = phi.sin() * theta.sin();
            v.push(Vertex {
                pos: [nx * r, ny * r, nz * r],
                normal: [nx, ny, nz],
                uv: [x as f32 / sectors as f32, y as f32 / rings as f32],
            });
        }
    }
    let stride = sectors + 1;
    for y in 0..rings {
        for x in 0..sectors {
            let a = y * stride + x;
            let b = a + stride;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    MeshData { vertices: v, indices: idx }
}

fn plane_mesh() -> MeshData {
    let mut b = Builder::new();
    let h = 0.5f32;
    b.quad([[-h, 0.0, h], [h, 0.0, h], [h, 0.0, -h], [-h, 0.0, -h]], [0.0, 1.0, 0.0], [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]]);
    MeshData { vertices: b.v, indices: b.i }
}

fn cylinder_mesh(seg: u32) -> MeshData {
    let mut b = Builder::new();
    let r = 0.5f32;
    let h = 0.5f32;
    for s in 0..seg {
        let a0 = std::f32::consts::TAU * s as f32 / seg as f32;
        let a1 = std::f32::consts::TAU * (s + 1) as f32 / seg as f32;
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let p0 = [c0 * r, -h, s0 * r];
        let p1 = [c1 * r, -h, s1 * r];
        let p2 = [c1 * r, h, s1 * r];
        let p3 = [c0 * r, h, s0 * r];
        let n0 = [c0, 0.0, s0];
        let n1 = [c1, 0.0, s1];
        let u0 = s as f32 / seg as f32;
        let u1 = (s + 1) as f32 / seg as f32;
        let base = b.v.len() as u32;
        b.v.push(Vertex { pos: p0, normal: n0, uv: [u0, 1.0] });
        b.v.push(Vertex { pos: p1, normal: n1, uv: [u1, 1.0] });
        b.v.push(Vertex { pos: p2, normal: n1, uv: [u1, 0.0] });
        b.v.push(Vertex { pos: p3, normal: n0, uv: [u0, 0.0] });
        b.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        // caps (centre fan)
        let top_c = Vertex { pos: [0.0, h, 0.0], normal: [0.0, 1.0, 0.0], uv: [0.5, 0.5] };
        let bot_c = Vertex { pos: [0.0, -h, 0.0], normal: [0.0, -1.0, 0.0], uv: [0.5, 0.5] };
        b.tri(top_c, Vertex { pos: p2, normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] }, Vertex { pos: p3, normal: [0.0, 1.0, 0.0], uv: [0.0, 0.0] });
        b.tri(bot_c, Vertex { pos: p0, normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] }, Vertex { pos: p1, normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] });
    }
    MeshData { vertices: b.v, indices: b.i }
}

fn cone_mesh(seg: u32) -> MeshData {
    let mut b = Builder::new();
    let r = 0.5f32;
    let h = 0.5f32;
    let slope = r / (2.0 * h);
    for s in 0..seg {
        let a0 = std::f32::consts::TAU * s as f32 / seg as f32;
        let a1 = std::f32::consts::TAU * (s + 1) as f32 / seg as f32;
        let (c0, s0) = (a0.cos(), a0.sin());
        let (c1, s1) = (a1.cos(), a1.sin());
        let p0 = [c0 * r, -h, s0 * r];
        let p1 = [c1 * r, -h, s1 * r];
        let apex = [0.0, h, 0.0];
        let n0 = [c0, slope, s0];
        let n1 = [c1, slope, s1];
        let nm = [(c0 + c1) * 0.5, slope * 2.0, (s0 + s1) * 0.5];
        b.tri(
            Vertex { pos: p0, normal: n0, uv: [s as f32 / seg as f32, 1.0] },
            Vertex { pos: apex, normal: nm, uv: [(s as f32 + 0.5) / seg as f32, 0.0] },
            Vertex { pos: p1, normal: n1, uv: [(s + 1) as f32 / seg as f32, 1.0] },
        );
        let bot_c = Vertex { pos: [0.0, -h, 0.0], normal: [0.0, -1.0, 0.0], uv: [0.5, 0.5] };
        b.tri(bot_c, Vertex { pos: p0, normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] }, Vertex { pos: p1, normal: [0.0, -1.0, 0.0], uv: [0.0, 0.0] });
    }
    MeshData { vertices: b.v, indices: b.i }
}

fn torus_mesh(seg: u32, sides: u32) -> MeshData {
    let mut v = vec![];
    let mut idx = vec![];
    let big = 0.34f32;
    let small = 0.16f32;
    for i in 0..=seg {
        let u = std::f32::consts::TAU * i as f32 / seg as f32;
        for j in 0..=sides {
            let w = std::f32::consts::TAU * j as f32 / sides as f32;
            let cx = u.cos() * big;
            let cz = u.sin() * big;
            let nx = u.cos() * w.cos();
            let ny = w.sin();
            let nz = u.sin() * w.cos();
            v.push(Vertex {
                pos: [cx + nx * small, ny * small, cz + nz * small],
                normal: [nx, ny, nz],
                uv: [i as f32 / seg as f32, j as f32 / sides as f32],
            });
        }
    }
    let stride = sides + 1;
    for i in 0..seg {
        for j in 0..sides {
            let a = i * stride + j;
            let b = a + stride;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    MeshData { vertices: v, indices: idx }
}

fn pyramid_mesh() -> MeshData {
    let mut b = Builder::new();
    let h = 0.5f32;
    let c = [
        [-h, -h, h],
        [h, -h, h],
        [h, -h, -h],
        [-h, -h, -h],
    ];
    let apex = [0.0, h, 0.0];
    let faces: [([usize; 2], [f32; 3]); 4] = [
        ([0, 1], [0.0, 0.5, 0.86]),
        ([1, 2], [0.86, 0.5, 0.0]),
        ([2, 3], [0.0, 0.5, -0.86]),
        ([3, 0], [-0.86, 0.5, 0.0]),
    ];
    for (pair, n) in faces {
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        let n = [n[0] / l, n[1] / l, n[2] / l];
        b.tri(
            Vertex { pos: c[pair[0]], normal: n, uv: [0.0, 1.0] },
            Vertex { pos: c[pair[1]], normal: n, uv: [1.0, 1.0] },
            Vertex { pos: apex, normal: n, uv: [0.5, 0.0] },
        );
    }
    b.quad([c[3], c[2], c[1], c[0]], [0.0, -1.0, 0.0], [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
    MeshData { vertices: b.v, indices: b.i }
}

fn octa_mesh() -> MeshData {
    let mut b = Builder::new();
    let h = 0.5f32;
    let px = [h, 0.0, 0.0];
    let nx = [-h, 0.0, 0.0];
    let py = [0.0, h, 0.0];
    let ny = [0.0, -h, 0.0];
    let pz = [0.0, 0.0, h];
    let nz = [0.0, 0.0, -h];
    let faces: [([f32; 3], [f32; 3], [f32; 3]); 8] = [
        (py, px, pz),
        (py, pz, nx),
        (py, nx, nz),
        (py, nz, px),
        (ny, pz, px),
        (ny, nx, pz),
        (ny, nz, nx),
        (ny, px, nz),
    ];
    for (a, bb, c) in faces {
        let mut n = crate::math::normalize(crate::math::cross(crate::math::sub(bb, a), crate::math::sub(c, a)));
        let cen = [a[0] + bb[0] + c[0], a[1] + bb[1] + c[1], a[2] + bb[2] + c[2]];
        let mut bb2 = bb;
        let mut c2 = c;
        if n[0] * cen[0] + n[1] * cen[1] + n[2] * cen[2] < 0.0 {
            n = [-n[0], -n[1], -n[2]];
            bb2 = c;
            c2 = bb;
        }
        b.tri(
            Vertex { pos: a, normal: n, uv: [0.5, 0.0] },
            Vertex { pos: bb2, normal: n, uv: [1.0, 1.0] },
            Vertex { pos: c2, normal: n, uv: [0.0, 1.0] },
        );
    }
    MeshData { vertices: b.v, indices: b.i }
}
