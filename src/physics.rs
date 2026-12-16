//! Collision shapes, contact generation and ray queries for the simulation.
#![allow(dead_code)]

use crate::math::*;

#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Sphere(f32),
    /// Axis-aligned half extents.
    Box3(V3),
}

impl Shape {
    pub fn inv_mass(&self) -> f32 {
        // density = 1: mass = volume
        let vol = match self {
            Shape::Sphere(r) => (4.0 / 3.0) * std::f32::consts::PI * r * r * r,
            Shape::Box3(h) => 8.0 * h[0] * h[1] * h[2],
        };
        1.0 / vol.max(1e-4)
    }
    pub fn radius(&self) -> f32 {
        match self {
            Shape::Sphere(r) => *r,
            Shape::Box3(h) => h[0].min(h[1]).min(h[2]),
        }
    }
}

/// Contact between shape `a` at `pa` and shape `b` at `pb`.
/// Returns `(normal, depth)` where `normal` points from `a` to `b`.
pub fn collide(a: &Shape, pa: V3, b: &Shape, pb: V3) -> Option<(V3, f32)> {
    match (a, b) {
        (Shape::Sphere(ra), Shape::Sphere(rb)) => {
            let d = sub(pb, pa);
            let d2 = dot(d, d);
            let rr = ra + rb;
            if d2 >= rr * rr {
                return None;
            }
            let dist = d2.sqrt();
            let n = if dist > 1e-6 { mul(d, 1.0 / dist) } else { [0.0, 1.0, 0.0] };
            Some((n, rr - dist))
        }
        (Shape::Sphere(r), Shape::Box3(h)) => sphere_box(pa, *r, pb, *h).map(|(n_box_to_sphere, depth)| (mul(n_box_to_sphere, -1.0), depth)),
        (Shape::Box3(h), Shape::Sphere(r)) => sphere_box(pb, *r, pa, *h),
        (Shape::Box3(ha), Shape::Box3(hb)) => {
            let d = sub(pb, pa);
            let ox = ha[0] + hb[0] - d[0].abs();
            let oy = ha[1] + hb[1] - d[1].abs();
            let oz = ha[2] + hb[2] - d[2].abs();
            if ox <= 0.0 || oy <= 0.0 || oz <= 0.0 {
                return None;
            }
            if ox <= oy && ox <= oz {
                Some(([if d[0] >= 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0], ox))
            } else if oy <= oz {
                Some(([0.0, if d[1] >= 0.0 { 1.0 } else { -1.0 }, 0.0], oy))
            } else {
                Some(([0.0, 0.0, if d[2] >= 0.0 { 1.0 } else { -1.0 }], oz))
            }
        }
    }
}

/// Normal points from the box to the sphere.
fn sphere_box(ps: V3, r: f32, pb: V3, h: V3) -> Option<(V3, f32)> {
    let mn = [pb[0] - h[0], pb[1] - h[1], pb[2] - h[2]];
    let mx = [pb[0] + h[0], pb[1] + h[1], pb[2] + h[2]];
    let c = [ps[0].clamp(mn[0], mx[0]), ps[1].clamp(mn[1], mx[1]), ps[2].clamp(mn[2], mx[2])];
    let d = sub(ps, c);
    let d2 = dot(d, d);
    if d2 >= r * r {
        return None;
    }
    if d2 > 1e-10 {
        let dist = d2.sqrt();
        return Some((mul(d, 1.0 / dist), r - dist));
    }
    // centre is inside the box: escape through the nearest face
    let cands = [
        (ps[0] - mn[0], [-1.0f32, 0.0, 0.0]),
        (mx[0] - ps[0], [1.0, 0.0, 0.0]),
        (ps[1] - mn[1], [0.0, -1.0, 0.0]),
        (mx[1] - ps[1], [0.0, 1.0, 0.0]),
        (ps[2] - mn[2], [0.0, 0.0, -1.0]),
        (mx[2] - ps[2], [0.0, 0.0, 1.0]),
    ];
    let mut best = cands[0];
    for c in cands.iter().skip(1) {
        if c.0 < best.0 {
            best = *c;
        }
    }
    Some((best.1, best.0 + r))
}

/// Ray vs sphere: returns nearest positive hit distance.
pub fn ray_sphere(o: V3, d: V3, c: V3, r: f32) -> Option<f32> {
    let oc = sub(o, c);
    let b = dot(oc, d);
    let cc = dot(oc, oc) - r * r;
    let disc = b * b - cc;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let t = -b - s;
    if t > 1e-4 {
        Some(t)
    } else {
        let t2 = -b + s;
        if t2 > 1e-4 { Some(t2) } else { None }
    }
}

/// Ray vs axis-aligned box: returns nearest positive hit distance.
pub fn ray_aabb(o: V3, d: V3, mn: V3, mx: V3) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = f32::MAX;
    for k in 0..3 {
        if d[k].abs() < 1e-8 {
            if o[k] < mn[k] || o[k] > mx[k] {
                return None;
            }
        } else {
            let inv = 1.0 / d[k];
            let mut t1 = (mn[k] - o[k]) * inv;
            let mut t2 = (mx[k] - o[k]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmin > 1e-4 { Some(tmin) } else if tmax > 1e-4 { Some(1e-4) } else { None }
}

/// Ray vs a body shape at `p` (sphere or AABB).
pub fn ray_shape(o: V3, d: V3, shape: &Shape, p: V3) -> Option<f32> {
    match shape {
        Shape::Sphere(r) => ray_sphere(o, d, p, *r),
        Shape::Box3(h) => ray_aabb(o, d, [p[0] - h[0], p[1] - h[1], p[2] - h[2]], [p[0] + h[0], p[1] + h[1], p[2] + h[2]]),
    }
}
