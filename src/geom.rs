//! Geometry: vectors, rotations, similarity transforms, 2D affines,
//! and the shape of a die (faces, pips, the dice that live inside pips).

use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn unit(self) -> V3 {
        let l = self.len();
        if l < 1e-300 {
            v3(0.0, 0.0, 1.0)
        } else {
            self * (1.0 / l)
        }
    }
    pub fn get(self, i: usize) -> f64 {
        match i {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}

/// A 3x3 matrix stored as three columns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct M3 {
    pub a: V3,
    pub b: V3,
    pub c: V3,
}

impl M3 {
    pub const I: M3 = M3 { a: v3(1.0, 0.0, 0.0), b: v3(0.0, 1.0, 0.0), c: v3(0.0, 0.0, 1.0) };

    pub fn mul_v(&self, v: V3) -> V3 {
        self.a * v.x + self.b * v.y + self.c * v.z
    }
    pub fn mul(&self, o: &M3) -> M3 {
        M3 { a: self.mul_v(o.a), b: self.mul_v(o.b), c: self.mul_v(o.c) }
    }
    pub fn t(&self) -> M3 {
        M3 {
            a: v3(self.a.x, self.b.x, self.c.x),
            b: v3(self.a.y, self.b.y, self.c.y),
            c: v3(self.a.z, self.b.z, self.c.z),
        }
    }
    /// Rotation by `ang` radians around `axis` (Rodrigues).
    pub fn rot(axis: V3, ang: f64) -> M3 {
        Quat::axis(axis, ang).m3()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub w: f64,
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Quat {
    pub const I: Quat = Quat { w: 1.0, x: 0.0, y: 0.0, z: 0.0 };

    pub fn axis(axis: V3, ang: f64) -> Quat {
        let a = axis.unit();
        let (s, c) = (ang * 0.5).sin_cos();
        Quat { w: c, x: a.x * s, y: a.y * s, z: a.z * s }
    }
    pub fn mul(&self, o: &Quat) -> Quat {
        Quat {
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
        }
    }
    pub fn norm(&self) -> Quat {
        let l = (self.w * self.w + self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if l < 1e-300 {
            return Quat::I;
        }
        Quat { w: self.w / l, x: self.x / l, y: self.y / l, z: self.z / l }
    }
    pub fn m3(&self) -> M3 {
        let Quat { w, x, y, z } = *self;
        M3 {
            a: v3(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)),
            b: v3(2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)),
            c: v3(2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)),
        }
    }
    pub fn from_m3(m: &M3) -> Quat {
        let (m00, m01, m02) = (m.a.x, m.b.x, m.c.x);
        let (m10, m11, m12) = (m.a.y, m.b.y, m.c.y);
        let (m20, m21, m22) = (m.a.z, m.b.z, m.c.z);
        let tr = m00 + m11 + m22;
        let q = if tr > 0.0 {
            let s = (tr + 1.0).sqrt() * 2.0;
            Quat { w: s / 4.0, x: (m21 - m12) / s, y: (m02 - m20) / s, z: (m10 - m01) / s }
        } else if m00 > m11 && m00 > m22 {
            let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
            Quat { w: (m21 - m12) / s, x: s / 4.0, y: (m01 + m10) / s, z: (m02 + m20) / s }
        } else if m11 > m22 {
            let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
            Quat { w: (m02 - m20) / s, x: (m01 + m10) / s, y: s / 4.0, z: (m12 + m21) / s }
        } else {
            let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
            Quat { w: (m10 - m01) / s, x: (m02 + m20) / s, y: (m12 + m21) / s, z: s / 4.0 }
        };
        q.norm()
    }
    pub fn slerp(&self, o: &Quat, t: f64) -> Quat {
        let mut d = self.w * o.w + self.x * o.x + self.y * o.y + self.z * o.z;
        let mut o = *o;
        if d < 0.0 {
            d = -d;
            o = Quat { w: -o.w, x: -o.x, y: -o.y, z: -o.z };
        }
        let (ka, kb) = if d > 0.9995 {
            (1.0 - t, t)
        } else {
            let th = d.acos();
            let s = th.sin();
            (((1.0 - t) * th).sin() / s, (t * th).sin() / s)
        };
        Quat {
            w: self.w * ka + o.w * kb,
            x: self.x * ka + o.x * kb,
            y: self.y * ka + o.y * kb,
            z: self.z * ka + o.z * kb,
        }
        .norm()
    }
    /// Angle between two orientations, in radians.
    pub fn angle_to(&self, o: &Quat) -> f64 {
        let d = (self.w * o.w + self.x * o.x + self.y * o.y + self.z * o.z).abs().min(1.0);
        2.0 * d.acos()
    }
}

/// A similarity transform: p -> k * m * p + t.
/// A die's place in the view, and a child die's place in its parent, are both `Sim`s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sim {
    pub m: M3,
    pub k: f64,
    pub t: V3,
}

impl Sim {
    pub const I: Sim = Sim { m: M3::I, k: 1.0, t: v3(0.0, 0.0, 0.0) };

    pub fn apply(&self, p: V3) -> V3 {
        self.m.mul_v(p) * self.k + self.t
    }
    /// self ∘ o : apply `o` first, then `self`.
    pub fn mul(&self, o: &Sim) -> Sim {
        Sim { m: self.m.mul(&o.m), k: self.k * o.k, t: self.m.mul_v(o.t) * self.k + self.t }
    }
    pub fn inv(&self) -> Sim {
        let mt = self.m.t();
        let ik = 1.0 / self.k;
        Sim { m: mt, k: ik, t: -(mt.mul_v(self.t) * ik) }
    }
    /// Squash accumulated floating point drift out of the rotation.
    pub fn tidy(&mut self) {
        self.m = Quat::from_m3(&self.m).m3();
    }
}

/// 2D affine: x' = a x + c y + e,  y' = b x + d y + f  (the canvas convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aff {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Aff {
    pub const I: Aff = Aff { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub fn apply(&self, x: f64, y: f64) -> (f64, f64) {
        (self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f)
    }
    pub fn det(&self) -> f64 {
        self.a * self.d - self.b * self.c
    }
    /// Screen pixels per local unit (geometric mean of both axes).
    pub fn scale(&self) -> f64 {
        self.det().abs().sqrt()
    }
    pub fn inv(&self) -> Aff {
        let det = self.det();
        let det = if det.abs() < 1e-300 { 1e-300 } else { det };
        let (a, b, c, d) = (self.d / det, -self.b / det, -self.c / det, self.a / det);
        Aff { a, b, c, d, e: -(a * self.e + c * self.f), f: -(b * self.e + d * self.f) }
    }
    /// self ∘ inner: first `inner`, then this.
    pub fn after(&self, i: &Aff) -> Aff {
        Aff {
            a: self.a * i.a + self.c * i.b,
            b: self.b * i.a + self.d * i.b,
            c: self.a * i.c + self.c * i.d,
            d: self.b * i.c + self.d * i.d,
            e: self.a * i.e + self.c * i.f + self.e,
            f: self.b * i.e + self.d * i.f + self.f,
        }
    }
    /// self ∘ translate(x, y) ∘ scale(s): a local frame placed at (x, y) and scaled by s.
    pub fn at(&self, x: f64, y: f64, s: f64) -> Aff {
        let (e, f) = self.apply(x, y);
        Aff { a: self.a * s, b: self.b * s, c: self.c * s, d: self.d * s, e, f }
    }
}

// ---------------------------------------------------------------- the die

/// Outward normals of the six faces. Index i carries i + 1 pips; opposite faces sum to seven.
pub const FN: [V3; 6] = [
    v3(0.0, 0.0, 1.0),
    v3(1.0, 0.0, 0.0),
    v3(0.0, 1.0, 0.0),
    v3(0.0, -1.0, 0.0),
    v3(-1.0, 0.0, 0.0),
    v3(0.0, 0.0, -1.0),
];
/// "Right" on each sheet of paper.
pub const FU: [V3; 6] = [
    v3(1.0, 0.0, 0.0),
    v3(0.0, 0.0, -1.0),
    v3(1.0, 0.0, 0.0),
    v3(1.0, 0.0, 0.0),
    v3(0.0, 0.0, 1.0),
    v3(-1.0, 0.0, 0.0),
];
/// "Down" on each sheet of paper.
pub const FV: [V3; 6] = [
    v3(0.0, -1.0, 0.0),
    v3(0.0, -1.0, 0.0),
    v3(0.0, 0.0, 1.0),
    v3(0.0, 0.0, -1.0),
    v3(0.0, -1.0, 0.0),
    v3(0.0, -1.0, 0.0),
];

/// Radius of a pip, in face units (a face is 1 x 1).
pub const PIP_R: f64 = 0.08;
/// Edge length of the die inside a pip, relative to its parent.
pub const CHILD_K: f64 = 0.085;
/// Number of child dice on a die: one in the middle of every sheet.
pub const SLOTS: usize = 6;

const WELL: [(f64, f64); 1] = [(0.5, 0.5)];

/// The wells of sheet `f`, in paper coordinates. Every sheet has exactly one, in
/// its middle: one die to zoom into on every side, and one side to zoom out to.
pub fn pips(_f: usize) -> &'static [(f64, f64)] {
    &WELL
}

/// The slot of well `i` of sheet `f`: with one well to a sheet, the sheet itself.
pub fn slot_of(f: usize, _i: usize) -> usize {
    f.min(SLOTS - 1)
}

pub fn slot_face(slot: usize) -> (usize, usize) {
    (slot.min(SLOTS - 1), 0)
}

const M1: [(f64, f64); 1] = [(0.5, 0.5)];
const M2: [(f64, f64); 2] = [(0.2, 0.2), (0.8, 0.8)];
const M3_: [(f64, f64); 3] = [(0.2, 0.2), (0.5, 0.5), (0.8, 0.8)];
const M4: [(f64, f64); 4] = [(0.2, 0.2), (0.8, 0.2), (0.2, 0.8), (0.8, 0.8)];
const M5: [(f64, f64); 5] = [(0.2, 0.2), (0.8, 0.2), (0.5, 0.5), (0.2, 0.8), (0.8, 0.8)];
const M6: [(f64, f64); 6] = [(0.2, 0.2), (0.2, 0.5), (0.2, 0.8), (0.8, 0.2), (0.8, 0.5), (0.8, 0.8)];

/// The little mark in the corner of a sheet that tells which side of the die it
/// is: the pips of a die, printed small. Positions inside a unit square.
pub fn marks(f: usize) -> &'static [(f64, f64)] {
    match f {
        0 => &M1,
        1 => &M2,
        2 => &M3_,
        3 => &M4,
        4 => &M5,
        _ => &M6,
    }
}
/// Where the mark is printed on a sheet: corner (x, y) and size.
pub const MARK_AT: (f64, f64, f64) = (0.024, 0.024, 0.042);

// The shape of a sheet. A die is a cube in its own space, but it is shown
// stretched so that a sheet seen from the front fills the whole window, however
// wide or tall that is. Paper keeps its measure all the same: the unit square
// lies in the middle of every sheet, and a wide window simply shows more paper
// to its left and right (a tall one above and below).
static SHAPE: [std::sync::atomic::AtomicU64; 2] = [std::sync::atomic::AtomicU64::new(0x3ff0_0000_0000_0000), std::sync::atomic::AtomicU64::new(0x3ff0_0000_0000_0000)];

/// Tell how wide and how tall a sheet is, in paper units; the shorter side is 1.
pub fn set_shape(a: f64, b: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    SHAPE[0].store(a.clamp(1.0, 50.0).to_bits(), Relaxed);
    SHAPE[1].store(b.clamp(1.0, 50.0).to_bits(), Relaxed);
}
pub fn shape() -> (f64, f64) {
    use std::sync::atomic::Ordering::Relaxed;
    (f64::from_bits(SHAPE[0].load(Relaxed)), f64::from_bits(SHAPE[1].load(Relaxed)))
}
// Room. A sheet has the shape of the window, and what was written in a wider
// window - or a taller one - would lie beyond its edge. So a sheet is as much
// larger than the window's own as it takes to hold everything written (see
// `App::room_needed`): it is seen whole, smaller, and the die in its middle is
// as large on the paper as ever.
static ROOM: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0x3ff0_0000_0000_0000);
pub fn set_room(m: f64) {
    ROOM.store(if m.is_finite() { m.clamp(1.0, 12.0) } else { 1.0 }.to_bits(), std::sync::atomic::Ordering::Relaxed);
}
pub fn room() -> f64 {
    f64::from_bits(ROOM.load(std::sync::atomic::Ordering::Relaxed))
}
/// Edge length of the die in the middle of a sheet, relative to the die the sheet is a side of.
pub fn child_k() -> f64 {
    CHILD_K / room()
}
/// The paper of a sheet: left, top, right, bottom.
pub fn sheet() -> (f64, f64, f64, f64) {
    let (a, b) = shape();
    (0.5 - a / 2.0, 0.5 - b / 2.0, 0.5 + a / 2.0, 0.5 + b / 2.0)
}
/// The part of a sheet that the die lying in its middle covers: left, top, right, bottom.
pub fn lair() -> (f64, f64, f64, f64) {
    let (a, b) = shape();
    let k = child_k();
    (0.5 - k * a / 2.0, 0.5 - k * b / 2.0, 0.5 + k * a / 2.0, 0.5 + k * b / 2.0)
}

/// A point on face `f` given in paper coordinates, in die space.
pub fn face_point(f: usize, a: f64, b: f64) -> V3 {
    let (sa, sb) = shape();
    FN[f] * 0.5 + FU[f] * ((a - 0.5) / sa) + FV[f] * ((b - 0.5) / sb)
}

/// Right and down on sheet `f` of a die that is turned like `m` (in view space).
///
/// A sheet is never read sideways or upside down. Of the four ways it could lie
/// on its side of the die, it lies the way that is upright on the screen - or,
/// for a sheet still seen from the side, the way that will be upright when the
/// die has turned it to the front. A die only ever turns squarely, about the
/// upright or the level axis of the screen, and during such a turn neither the
/// sheet that leaves nor the one that arrives changes its mind; the others do
/// so unseen.
pub fn sheet_axes(m: &M3, f: usize) -> (V3, V3) {
    let (u, v) = (FU[f], FV[f]);
    let mut best = (u, v);
    let mut score = f64::NEG_INFINITY;
    for (cu, cv) in [(u, v), (-v, u), (-u, -v), (v, -u)] {
        let s = m.mul_v(cu).x - m.mul_v(cv).y;
        if s > score + 1e-9 {
            score = s;
            best = (cu, cv);
        }
    }
    best
}

/// A point on sheet `f` (paper coordinates) of a die turned like `m`, in die space.
pub fn sheet_point(m: &M3, f: usize, a: f64, b: f64) -> V3 {
    let (sa, sb) = shape();
    let (u, v) = sheet_axes(m, f);
    FN[f] * 0.5 + u * ((a - 0.5) / sa) + v * ((b - 0.5) / sb)
}

/// The nearest way of lying squarely: every side of the die level or upright.
pub fn square(m: &M3) -> M3 {
    let comp = |v: V3, i: usize| [v.x, v.y, v.z][i];
    let unit = |i: usize, s: f64| [v3(s, 0.0, 0.0), v3(0.0, s, 0.0), v3(0.0, 0.0, s)][i];
    let cols = [m.a, m.b, m.c];
    let mut best = ([0usize, 1, 2], f64::NEG_INFINITY);
    for p in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let s: f64 = (0..3).map(|i| comp(cols[i], p[i]).abs()).sum();
        if s > best.1 {
            best = (p, s);
        }
    }
    let p = best.0;
    let col = |i: usize| unit(p[i], if comp(cols[i], p[i]) < 0.0 { -1.0 } else { 1.0 });
    let (a, b) = (col(0), col(1));
    // (the third follows from the other two, so that the result is a turn and not a mirror)
    M3 { a, b, c: a.cross(b) }
}

/// The die turned squarely, and from there by one square turn (a quarter or a
/// half, about the upright or the level axis of the screen) so that sheet `f`
/// faces us.
pub fn toward(m: &M3, f: usize) -> M3 {
    let s = square(m);
    let n = s.mul_v(FN[f]);
    let q = std::f64::consts::FRAC_PI_2;
    let turn = if n.z > 0.5 {
        return s;
    } else if n.x > 0.5 {
        M3::rot(v3(0.0, 1.0, 0.0), -q)
    } else if n.x < -0.5 {
        M3::rot(v3(0.0, 1.0, 0.0), q)
    } else if n.y > 0.5 {
        M3::rot(v3(1.0, 0.0, 0.0), q)
    } else if n.y < -0.5 {
        M3::rot(v3(1.0, 0.0, 0.0), -q)
    } else {
        M3::rot(v3(0.0, 1.0, 0.0), 2.0 * q)
    };
    square(&turn.mul(&s))
}

/// Is going from `m0` to `m1` a square turn: about the upright or the level axis of the screen?
pub fn square_turn(m0: &M3, m1: &M3) -> bool {
    let r = m1.mul(&m0.t());
    let (x, y) = (v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0));
    (r.mul_v(x) - x).len() < 2e-3 || (r.mul_v(y) - y).len() < 2e-3
}

/// Basis of a face: right, up, out.
pub fn face_basis(f: usize) -> M3 {
    M3 { a: FU[f], b: -FV[f], c: FN[f] }
}

/// The transform that takes a child die's own space into its parent's space.
pub fn child_sim(slot: usize, rot: &Quat) -> Sim {
    let (f, i) = slot_face(slot);
    let (a, b) = pips(f)[i];
    // it is let into the paper, in the middle of the sheet: its top is level with the sheet
    let k = child_k();
    Sim { m: face_basis(f).mul(&rot.m3()), k, t: face_point(f, a, b) - FN[f] * (k * 0.5) }
}

/// How a die that nobody has touched yet lies in its well: flat, first sheet up,
/// so that zooming in arrives on a sheet that already fits the window.
pub fn default_rot(_slot: usize) -> Quat {
    Quat::I
}

// ---------------------------------------------------------------- 2D helpers

pub fn point_in_poly(x: f64, y: f64, poly: &[(f64, f64)]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn dist_seg(px: f64, py: f64, ax: f64, ay: f64, bx: f64, by: f64) -> f64 {
    let (dx, dy) = (bx - ax, by - ay);
    let l2 = dx * dx + dy * dy;
    let t = if l2 < 1e-300 { 0.0 } else { (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0) };
    let (qx, qy) = (ax + dx * t - px, ay + dy * t - py);
    (qx * qx + qy * qy).sqrt()
}

/// Clip a convex polygon to an axis aligned rectangle (Sutherland-Hodgman).
pub fn clip_poly_rect(poly: &[(f64, f64)], x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64)> {
    let mut cur: Vec<(f64, f64)> = poly.to_vec();
    for edge in 0..4 {
        if cur.is_empty() {
            break;
        }
        let inside = |p: (f64, f64)| match edge {
            0 => p.0 >= x0,
            1 => p.0 <= x1,
            2 => p.1 >= y0,
            _ => p.1 <= y1,
        };
        let cut = |p: (f64, f64), q: (f64, f64)| -> (f64, f64) {
            match edge {
                0 | 1 => {
                    let x = if edge == 0 { x0 } else { x1 };
                    let t = (x - p.0) / (q.0 - p.0);
                    (x, p.1 + (q.1 - p.1) * t)
                }
                _ => {
                    let y = if edge == 2 { y0 } else { y1 };
                    let t = (y - p.1) / (q.1 - p.1);
                    (p.0 + (q.0 - p.0) * t, y)
                }
            }
        };
        let mut out = Vec::with_capacity(cur.len() + 2);
        let mut prev = cur[cur.len() - 1];
        for &p in &cur {
            match (inside(prev), inside(p)) {
                (true, true) => out.push(p),
                (true, false) => out.push(cut(prev, p)),
                (false, true) => {
                    out.push(cut(prev, p));
                    out.push(p);
                }
                _ => {}
            }
            prev = p;
        }
        cur = out;
    }
    cur
}

/// Does a ray starting at `p` and running along `d` pass through the unit cube
/// centred on the origin for a positive stretch? Returns the entry and exit parameters.
pub fn ray_cube(p: V3, d: V3) -> Option<(f64, f64)> {
    let (mut t0, mut t1) = (f64::NEG_INFINITY, f64::INFINITY);
    for i in 0..3 {
        let (o, dir) = (p.get(i), d.get(i));
        if dir.abs() < 1e-12 {
            if o.abs() > 0.5 {
                return None;
            }
        } else {
            let (a, b) = ((-0.5 - o) / dir, (0.5 - o) / dir);
            let (a, b) = if a < b { (a, b) } else { (b, a) };
            t0 = t0.max(a);
            t1 = t1.min(b);
        }
    }
    if t1 > t0 {
        Some((t0, t1))
    } else {
        None
    }
}

/// Which face a point on the surface of the unit cube belongs to, and where on that sheet.
pub fn face_at(p: V3) -> (usize, f64, f64) {
    let mut best = 0;
    let mut bd = f64::NEG_INFINITY;
    for f in 0..6 {
        let d = p.dot(FN[f]);
        if d > bd {
            bd = d;
            best = f;
        }
    }
    (best, p.dot(FU[best]) + 0.5, p.dot(FV[best]) + 0.5)
}

/// The part of a line that lies inside a rectangle (Liang-Barsky).
/// The nearest place outside a rectangle (on its edge) for a point inside it;
/// a point that is outside already stays where it is.
pub fn out_of(p: (f64, f64), r: (f64, f64, f64, f64)) -> (f64, f64) {
    if p.0 <= r.0 || p.0 >= r.2 || p.1 <= r.1 || p.1 >= r.3 {
        return p;
    }
    let d = [p.0 - r.0, r.2 - p.0, p.1 - r.1, r.3 - p.1];
    let least = d.iter().cloned().fold(f64::INFINITY, f64::min);
    if d[0] == least {
        (r.0, p.1)
    } else if d[1] == least {
        (r.2, p.1)
    } else if d[2] == least {
        (p.0, r.1)
    } else {
        (p.0, r.3)
    }
}

/// Does the line from `a` to `b` pass through the inside of a rectangle?
pub fn crosses(a: (f64, f64), b: (f64, f64), r: (f64, f64, f64, f64)) -> bool {
    let e = 1e-9;
    match clip_seg(a, b, r.0 + e, r.1 + e, r.2 - e, r.3 - e) {
        Some((p, q)) => (p.0 - q.0).hypot(p.1 - q.1) > 1e-12 || (a.0 - b.0).hypot(a.1 - b.1) < 1e-12,
        None => false,
    }
}

/// A line drawn from `a` (outside a rectangle) on to `b` that keeps off the
/// rectangle: the points to add after `a`. If `b` lies inside, the line ends
/// on the edge nearest to it; if the rectangle is in the way, the line goes
/// round its corners, the shorter way.
pub fn around(a: (f64, f64), b: (f64, f64), r: (f64, f64, f64, f64)) -> Vec<(f64, f64)> {
    let b = out_of(b, r);
    if !crosses(a, b, r) {
        return vec![b];
    }
    let (w, h) = (r.2 - r.0, r.3 - r.1);
    let round = 2.0 * (w + h);
    // how far along the edge (clockwise from the top left corner) the place nearest to a point is
    let along = |p: (f64, f64)| -> f64 {
        let q = out_of((p.0.clamp(r.0, r.2), p.1.clamp(r.1, r.3)), r);
        if (q.1 - r.1).abs() < 1e-12 {
            q.0 - r.0
        } else if (q.0 - r.2).abs() < 1e-12 {
            w + q.1 - r.1
        } else if (q.1 - r.3).abs() < 1e-12 {
            w + h + r.2 - q.0
        } else {
            2.0 * w + h + r.3 - q.1
        }
    };
    let (ta, tb) = (along(a), along(b));
    let forth = (tb - ta).rem_euclid(round);
    let corners = [(0.0, (r.0, r.1)), (w, (r.2, r.1)), (w + h, (r.2, r.3)), (2.0 * w + h, (r.0, r.3))];
    let mut way: Vec<(f64, (f64, f64))> = Vec::new();
    for (t, c) in corners {
        let d = if forth <= round / 2.0 { (t - ta).rem_euclid(round) } else { (ta - t).rem_euclid(round) };
        let reach = if forth <= round / 2.0 { forth } else { round - forth };
        if d > 1e-12 && d < reach - 1e-12 {
            way.push((d, c));
        }
    }
    way.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out: Vec<(f64, f64)> = way.into_iter().map(|x| x.1).collect();
    out.push(b);
    out
}

pub fn clip_seg(a: (f64, f64), b: (f64, f64), x0: f64, y0: f64, x1: f64, y1: f64) -> Option<((f64, f64), (f64, f64))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for (p, q) in [(-dx, a.0 - x0), (dx, x1 - a.0), (-dy, a.1 - y0), (dy, y1 - a.1)] {
        if p.abs() < 1e-12 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    if t0 > t1 || !t0.is_finite() || !t1.is_finite() {
        return None;
    }
    Some(((a.0 + dx * t0, a.1 + dy * t0), (a.0 + dx * t1, a.1 + dy * t1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: V3, b: V3) -> bool {
        (a - b).len() < 1e-9
    }

    #[test]
    fn faces_are_right_handed_sheets() {
        for f in 0..6 {
            // text must not be mirrored when seen from outside: right x down = into the die
            assert!(close(FU[f].cross(FV[f]), -FN[f]), "face {f}");
            assert!(close(FN[f], -FN[5 - f]), "opposite faces sum to seven");
            let b = face_basis(f);
            assert!(close(b.a.cross(b.b), b.c));
        }
    }

    #[test]
    fn one_well_to_a_sheet() {
        for f in 0..6 {
            assert_eq!(pips(f), &[(0.5, 0.5)]);
            assert_eq!(slot_face(slot_of(f, 0)), (f, 0));
            assert_eq!(marks(f).len(), f + 1);
        }
        assert_eq!(SLOTS, 6);
    }

    #[test]
    fn sim_inverse_and_compose() {
        let a = Sim { m: M3::rot(v3(1.0, 2.0, 3.0), 0.7), k: 3.5, t: v3(4.0, -2.0, 9.0) };
        let b = Sim { m: M3::rot(v3(-1.0, 0.5, 0.2), -1.9), k: 0.085, t: v3(0.1, 0.2, 0.3) };
        let p = v3(0.3, -0.4, 0.5);
        assert!(close(a.inv().apply(a.apply(p)), p));
        assert!(close(a.mul(&b).apply(p), a.apply(b.apply(p))));
        assert!(close(a.mul(&b).inv().apply(p), b.inv().apply(a.inv().apply(p))));
    }

    #[test]
    fn quat_matrix_round_trip() {
        for i in 0..40 {
            let q = Quat::axis(v3(i as f64 - 20.0, 3.0, (i * 7 % 5) as f64 - 2.0), i as f64 * 0.37);
            let r = Quat::from_m3(&q.m3());
            assert!(q.angle_to(&r) < 1e-6);
            let v = v3(0.2, 0.5, -0.9);
            assert!(close(q.m3().mul_v(v), M3::rot(v3(i as f64 - 20.0, 3.0, (i * 7 % 5) as f64 - 2.0), i as f64 * 0.37).mul_v(v)));
        }
    }

    #[test]
    fn affine_inverse() {
        let a = Aff { a: 2.0, b: 0.5, c: -0.3, d: 1.5, e: 10.0, f: -4.0 };
        let (x, y) = a.apply(0.25, 0.75);
        let (u, v) = a.inv().apply(x, y);
        assert!((u - 0.25).abs() < 1e-12 && (v - 0.75).abs() < 1e-12);
    }

    #[test]
    fn sheets_are_upright_and_turns_are_square() {
        let q = std::f64::consts::FRAC_PI_2;
        // every one of the 24 ways a die can lie: the sheet in front reads upright
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..4 {
                    let m = M3::rot(v3(0.0, 0.0, 1.0), i as f64 * q).mul(&M3::rot(v3(0.0, 1.0, 0.0), j as f64 * q)).mul(&M3::rot(v3(1.0, 0.0, 0.0), k as f64 * q));
                    let sq = square(&m);
                    assert!(close(sq.a, m.a) && close(sq.b, m.b) && close(sq.c, m.c));
                    for f in 0..6 {
                        let (u, v) = sheet_axes(&m, f);
                        assert!(close(u.cross(v), -FN[f]));
                        if m.mul_v(FN[f]).z > 0.5 {
                            assert!(close(m.mul_v(u), v3(1.0, 0.0, 0.0)) && close(m.mul_v(v), v3(0.0, -1.0, 0.0)));
                        }
                        // any sheet can be brought to the front by one square turn, and arrives upright
                        let t = toward(&m, f);
                        assert!(t.mul_v(FN[f]).z > 0.99 && square_turn(&m, &t));
                        // half way through a quarter turn the arriving sheet already lies as it will arrive
                        if (m.mul_v(FN[f]).z).abs() < 0.5 {
                            let half = Quat::from_m3(&m).slerp(&Quat::from_m3(&t), 0.5).m3();
                            let (hu, hv) = sheet_axes(&half, f);
                            let (tu, tv) = sheet_axes(&t, f);
                            assert!(close(hu, tu) && close(hv, tv));
                        }
                    }
                }
            }
        }
        // a die lying a little askew is set straight
        let askew = M3::rot(v3(0.3, 1.0, 0.2).unit(), 0.3);
        let sq = square(&askew);
        assert!(close(sq.a, v3(1.0, 0.0, 0.0)) && close(sq.c, v3(0.0, 0.0, 1.0)));
    }

    #[test]
    fn lines_go_round_a_rectangle() {
        let r = (0.4, 0.45, 0.6, 0.55);
        // a clear way is taken as it is
        assert_eq!(around((0.1, 0.1), (0.9, 0.1), r), vec![(0.9, 0.1)]);
        // a point inside ends on the nearest edge
        assert_eq!(around((0.1, 0.5), (0.41, 0.5), r), vec![(0.4, 0.5)]);
        assert_eq!(out_of((0.5, 0.46), r), (0.5, 0.45));
        // straight through: round the nearer corners, and no part of the way goes inside
        for (a, b) in [((0.3, 0.47), (0.7, 0.47)), ((0.5, 0.2), (0.52, 0.9)), ((0.3, 0.3), (0.7, 0.7)), ((0.7, 0.54), (0.3, 0.46)), ((0.39, 0.5), (0.5, 0.56))] {
            let way = around(a, b, r);
            assert!(way.len() >= 2 && way.len() <= 3, "{way:?}");
            let mut at = a;
            for p in &way {
                assert!(!crosses(at, *p, r), "{at:?} to {p:?}");
                at = *p;
            }
            assert_eq!(at, b);
        }
        assert_eq!(around((0.3, 0.47), (0.7, 0.47), r), vec![(0.4, 0.45), (0.6, 0.45), (0.7, 0.47)]);
        assert!(crosses((0.3, 0.5), (0.7, 0.5), r) && !crosses((0.3, 0.45), (0.7, 0.45), r));
    }

    #[test]
    fn lines_are_cut_to_a_rectangle() {
        let c = clip_seg((-10.0, 5.0), (30.0, 5.0), 0.0, 0.0, 20.0, 10.0).unwrap();
        assert!((c.0 .0 - 0.0).abs() < 1e-9 && (c.1 .0 - 20.0).abs() < 1e-9);
        assert!(clip_seg((-10.0, 50.0), (30.0, 50.0), 0.0, 0.0, 20.0, 10.0).is_none());
        assert!(clip_seg((1.0, 1.0), (2.0, 2.0), 0.0, 0.0, 20.0, 10.0).is_some());
    }

    #[test]
    fn clipping_and_rays() {
        let sq = [(-1.0, -1.0), (3.0, -1.0), (3.0, 3.0), (-1.0, 3.0)];
        let c = clip_poly_rect(&sq, 0.0, 0.0, 1.0, 1.0);
        assert_eq!(c.len(), 4);
        assert!(point_in_poly(0.5, 0.5, &c));
        assert!(ray_cube(v3(0.0, 0.0, -2.0), v3(0.0, 0.0, 1.0)).is_some());
        assert!(ray_cube(v3(2.0, 0.0, -2.0), v3(0.0, 0.0, 1.0)).is_none());
        assert_eq!(face_at(v3(0.5, 0.1, -0.2)).0, 1);
    }
}
