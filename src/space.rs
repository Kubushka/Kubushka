//! The overview in space. Every die that carries something hangs in a room, its
//! six sheets around it like the sides of a box taken apart; the die that lies
//! on a sheet hangs beyond that sheet, smaller. Of a die only its sheets are
//! drawn: a die with nothing on it is no cube in the room, only the place where
//! the stems of the dice within it meet - and one that holds a single die is not
//! even that: the die it holds stands in its place. What links the notes - links,
//! transclusions, and so the backlinks too - is drawn from note to note as a
//! thread through the room.
//!
//! The room is looked at through a camera that goes round a point: a drag turns
//! it (all the way round, as often as one likes), the wheel or a pinch comes
//! closer, and a click on a sheet or on a thread flies there. Nothing here is
//! written; a second click on a sheet opens it in the notebook.
//!
//! Sheets are pictures (see `App::sheet_layer`), kept in a few sizes. A picture
//! seen at an angle is not laid down in one piece - the canvas can only shear,
//! not foreshorten - but in as many as it takes for no piece to be off by a pixel.

use crate::app::{App, Btn, BtnId, Layer};
use crate::geom::*;
use crate::host::{self, rgba};
use crate::mark::{BOLD, EM, ITAL};
use crate::model::{Origin, Store, Target};
use crate::view::{ground, ink, night, paper, poly_path, rrect};
use std::collections::{HashMap, HashSet};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// Nearer than this (a die is 1 across) nothing is drawn - or, for a camera that has come
/// close to a small die inside others, nearer than this part of its distance to what it looks at.
const NEAR: f64 = 0.01;
const NEAR_PART: f64 = 0.008;
/// The air between the sheets of a die, in dice.
const GAP: f64 = 0.09;
/// Where the die of a sheet hangs: not straight before its sheet - there it would stand
/// between the sheet and whoever looks at it - but off the sheet's edge, this far out
/// and this far to the side; and how much smaller it is than the die of that sheet.
/// (Small enough for no die ever to hang inside another: KID < 1/3.)
const EDGE: f64 = 1.15;
const KID: f64 = 0.3;
/// How far beneath a die the next die of its column hangs, from middle to middle, in dice.
const DROP: f64 = 2.4;
/// Which way off its sheet (in die space) the die of sheet `f` hangs.
fn hang(f: usize) -> V3 {
    FN[f] + FU[f] * if f == 3 { -1.0 } else { 1.0 }
}
/// The sizes pictures of sheets are kept in: the longer side, in pixels of the page.
const LEVELS: [f64; 5] = [160.0, 320.0, 640.0, 1280.0, 2560.0];
/// How many points a thread is drawn through.
const STEPS: usize = 36;

/// Where the camera is: it looks at `t` from `r` away, turned by `yaw` about the upright
/// axis and raised by `pitch` (a quarter turn: straight down).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Cam {
    pub t: V3,
    pub yaw: f64,
    pub pitch: f64,
    pub r: f64,
}

impl Cam {
    /// From what is looked at towards the camera.
    fn back(&self) -> V3 {
        v3(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos())
    }
    fn right(&self) -> V3 {
        v3(self.yaw.cos(), 0.0, -self.yaw.sin())
    }
    fn up(&self) -> V3 {
        self.back().cross(self.right())
    }
    /// Turned to another yaw and pitch - about a point of the room, which then stays where
    /// it is in the window; or about what the camera looks at.
    fn turned(&self, about: Option<V3>, yaw: f64, pitch: f64) -> Cam {
        let mut c = Cam { yaw: wrap(yaw), pitch: pitch.clamp(-FRAC_PI_2, FRAC_PI_2), ..*self };
        if let Some(p) = about {
            let off = self.t - p;
            let (a, b, d) = (off.dot(self.right()), off.dot(self.up()), off.dot(self.back()));
            c.t = p + c.right() * a + c.up() * b + c.back() * d;
        }
        c
    }
}

/// A sheet in the room: its middle, half its width (to the right, as it is read),
/// half its height (downwards), and the way it faces.
#[derive(Clone, Copy, Debug)]
pub struct Leaf {
    pub d: usize,
    pub f: usize,
    pub c: V3,
    pub u: V3,
    pub v: V3,
    pub n: V3,
    pub s: f64,
    pub empty: bool,
}

/// A die in the room: where it hangs, how large it is, and the point of the sheet it hangs from.
#[derive(Clone, Debug)]
pub struct Knot {
    pub d: usize,
    pub c: V3,
    pub s: f64,
    pub stem: Option<V3>,
    pub name: String,
    pub bare: bool,
}

/// A link, drawn: from the sheet it is written on to the sheet it leads to.
#[derive(Clone, Debug)]
pub struct Strand {
    pub a: usize,
    pub b: usize,
    pub embed: bool,
    pub pts: Vec<V3>,
    /// What it is called where it is written, and what the note is called that it is written in.
    pub name: String,
    pub from: String,
}

/// A flight of the camera.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub from: Cam,
    pub to: Cam,
    pub t0: f64,
    pub dur: f64,
    /// How far it draws back on the way: a long way is flown in an arc.
    pub lift: f64,
}

impl Flight {
    fn at(&self, now: f64) -> (Cam, bool) {
        let s = ((now - self.t0) / self.dur).clamp(0.0, 1.0);
        let e = if s < 0.5 { 4.0 * s * s * s } else { 1.0 - (-2.0 * s + 2.0).powi(3) / 2.0 };
        let (a, b) = (&self.from, &self.to);
        let r = (a.r.ln() + (b.r.ln() - a.r.ln()) * e).exp() + self.lift * (PI * e).sin();
        (Cam { t: a.t + (b.t - a.t) * e, yaw: a.yaw + (b.yaw - a.yaw) * e, pitch: a.pitch + (b.pitch - a.pitch) * e, r }, s >= 1.0)
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hold {
    None,
    /// Turning: where the pointer is, whether it has moved at all, and how fast it turns.
    Orbit { x: f64, y: f64, moved: bool, t: f64, vy: f64, vp: f64 },
    Pan { x: f64, y: f64 },
    /// Two fingers: how far apart, and where their middle is.
    Pinch { d: f64, x: f64, y: f64 },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Over {
    None,
    Leaf(usize),
    Strand(usize),
}

pub struct Space {
    pub cam: Cam,
    pub flight: Option<Flight>,
    /// Let go while turning, it turns on for a moment: by this much a millisecond.
    pub spin: (f64, f64),
    /// The distance the wheel has asked for, and the point of the room that stays where it is in the window.
    pub zoom: Option<(f64, V3)>,
    pub last: f64,
    pub focus: Option<usize>,
    /// The die that was chosen to turn the room about (as the notebook numbers its dice): a
    /// sheet of it was taken in hand, or it was gone to by its name, by its key or its button.
    pub chosen: Option<usize>,
    /// What the room turns about while it is turned by hand: a die, and where its middle is.
    /// (None: about what the camera looks at.)
    pub about: Option<(usize, V3)>,
    pub over: Over,
    pub hold: Hold,
    pub ptrs: Vec<(i32, f64, f64)>,
    pub knots: Vec<Knot>,
    pub leaves: Vec<Leaf>,
    pub strands: Vec<Strand>,
    pub at: HashMap<(usize, usize), usize>,
    pub mid: V3,
    pub rad: f64,
    pub dust: Vec<V3>,
    /// What the room was built from: the state of the notebook, and the shape of a sheet.
    pub key: (u32, u64, u64),
    /// Where a flight along a thread arrives: it lights up there.
    pub ping: Option<(V3, f64)>,
    // as it was last drawn, to be clicked: sheets from the nearest on, and threads
    pub seen_leaves: Vec<(usize, Vec<(f64, f64)>, bool)>,
    pub seen_strands: Vec<(usize, Vec<(f64, f64)>)>,
    pub pieces: u32,
    /// How many sheets in sight had no picture when the room was last drawn, and how many an older one.
    pub blank: u32,
    pub old: u32,
    /// The sheets whose tags were written on them when the room was last drawn: die, sheet, how high the letters stood.
    pub tagged: Vec<(usize, usize, f64)>,
}

/// The camera's eye: where it is, its three axes, and how it lays the room onto the window.
struct Eye {
    o: V3,
    x: V3,
    y: V3,
    z: V3,
    f: f64,
    cx: f64,
    cy: f64,
    /// Nearer than this it sees nothing.
    near: f64,
}

impl Eye {
    fn of(c: &Cam, f: f64, cx: f64, cy: f64) -> Eye {
        let back = c.back();
        Eye { o: c.t + back * c.r, x: c.right(), y: c.up(), z: -back, f, cx, cy, near: NEAR.min(NEAR_PART * c.r) }
    }
    /// A point of the room as the camera has it: right, up, and how far ahead.
    fn see(&self, p: V3) -> V3 {
        let q = p - self.o;
        v3(q.dot(self.x), q.dot(self.y), q.dot(self.z))
    }
    fn flat(&self, q: V3) -> (f64, f64) {
        (self.cx + self.f * q.x / q.z, self.cy - self.f * q.y / q.z)
    }
    fn spot(&self, p: V3) -> Option<(f64, f64, f64)> {
        let q = self.see(p);
        (q.z > self.near).then(|| {
            let (x, y) = self.flat(q);
            (x, y, q.z)
        })
    }
    /// A shape of the room on the window - as much of it as lies ahead of the camera.
    fn poly(&self, pts: &[V3]) -> Vec<(f64, f64)> {
        let q: Vec<V3> = pts.iter().map(|p| self.see(*p)).collect();
        let mut out = Vec::with_capacity(q.len() + 2);
        for i in 0..q.len() {
            let (a, b) = (q[i], q[(i + 1) % q.len()]);
            if a.z >= self.near {
                out.push(self.flat(a));
            }
            if (a.z >= self.near) != (b.z >= self.near) {
                let t = (self.near - a.z) / (b.z - a.z);
                out.push(self.flat(a + (b - a) * t));
            }
        }
        out
    }
}

impl Leaf {
    /// A point of the paper (in the measure of the paper) in the room.
    fn point(&self, a: f64, b: f64) -> V3 {
        let (pa, pb) = shape();
        self.c + self.u * ((a - 0.5) * 2.0 / pa) + self.v * ((b - 0.5) * 2.0 / pb)
    }
    fn corners(&self) -> [V3; 4] {
        [self.c - self.u - self.v, self.c + self.u - self.v, self.c + self.u + self.v, self.c - self.u + self.v]
    }
    /// Does the straight way from `o` to `p` pass through this sheet?
    fn hides(&self, o: V3, p: V3) -> bool {
        let dir = p - o;
        let den = dir.dot(self.n);
        if den.abs() < 1e-12 {
            return false;
        }
        let t = (self.c - o).dot(self.n) / den;
        if !(t > 1e-6 && t < 0.995) {
            return false;
        }
        let h = o + dir * t - self.c;
        h.dot(self.u).abs() <= self.u.dot(self.u) && h.dot(self.v).abs() <= self.v.dot(self.v)
    }
}

fn wrap(a: f64) -> f64 {
    let mut a = a % TAU;
    if a > PI {
        a -= TAU;
    }
    if a <= -PI {
        a += TAU;
    }
    a
}

fn short(text: &str, max: usize) -> String {
    // (as it reads, not as it is written: without the marks of headings, lists and emphasis)
    let line: String = text.lines().next().unwrap_or("").trim().trim_start_matches(['#', '-', '>', ' ']).replace("**", "").replace("[[", "").replace("]]", "").replace(['*', '`'], "");
    let line = line.trim();
    if line.chars().count() > max {
        format!("{}…", line.chars().take(max - 1).collect::<String>().trim_end())
    } else {
        line.to_string()
    }
}

/// A number between 0 and 1 that is the same every time.
fn chance(n: u32, salt: u32) -> f64 {
    let mut h = n.wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    h as f64 / u32::MAX as f64
}

fn thread_ink(kind: u8, a: f64) -> u32 {
    match (kind, night()) {
        // what leads here: backlinks
        (2, false) => rgba(172, 70, 36, a),
        (2, true) => rgba(238, 152, 98, a),
        _ => ink(a),
    }
}

impl App {
    /// The size of a picture on the window per unit of distance, and the middle of the room's window.
    fn space_lens(&self) -> (f64, f64, f64) {
        let h = (self.h - self.bar_h).max(120.0);
        (1.5 * self.w.min(h), self.w / 2.0, h / 2.0)
    }

    /// The camera for a ball of the room to be seen whole.
    fn space_fit(&self, mid: V3, rad: f64, yaw: f64, pitch: f64) -> Cam {
        let (f, _, _) = self.space_lens();
        let h = (self.h - self.bar_h).max(120.0);
        Cam { t: mid, yaw, pitch, r: rad * f / (0.6 * self.w.min(h)) }
    }

    /// The camera the whole room is seen from. (A ball is fitted to the smaller side of
    /// the window - and a long column of dice is no ball: every die is to be in the window.)
    fn space_home(&self, sp: &Space) -> Cam {
        let mut cam = self.space_fit(sp.mid, sp.rad, -0.62, 0.34);
        let (f, _, _) = self.space_lens();
        let h = (self.h - self.bar_h).max(120.0);
        let (right, up, back) = (cam.right(), cam.up(), cam.back());
        for k in &sp.knots {
            let q = k.c - sp.mid;
            let (x, y) = (q.dot(right).abs() + k.s, q.dot(up).abs() + k.s);
            cam.r = cam.r.max(q.dot(back) + f * x / (0.5 * self.w)).max(q.dot(back) + f * y / (0.5 * h));
        }
        cam
    }

    /// The camera that has a sheet before it, squarely and upright.
    fn space_pose(&self, l: &Leaf) -> Cam {
        let (f, _, _) = self.space_lens();
        let h = (self.h - self.bar_h).max(120.0);
        let pitch = l.n.y.clamp(-1.0, 1.0).asin();
        let yaw = if l.n.y.abs() > 0.9 { 0.0 } else { l.n.x.atan2(l.n.z) };
        let r = (2.0 * l.u.len() * f / (0.8 * self.w)).max(2.0 * l.v.len() * f / (0.76 * h));
        Cam { t: l.c, yaw, pitch, r }
    }

    /// The room as the notebook is now.
    fn space_build(&mut self, sp: &mut Space) {
        self.sync_index();
        let (pa, pb) = shape();
        let pm = pa.max(pb);
        let (hw, hh) = (pa / pm * 0.5, pb / pm * 0.5);
        let nd = self.store.dice.len();
        // the dice that carry something, or hold one that does
        fn carries(s: &Store, d: usize, keep: &mut Vec<bool>) -> bool {
            let mut any = !s.dice[d].is_empty() || (!s.dice[d].name.is_empty() && !s.closed(d));
            for k in s.inner(d) {
                any |= carries(s, k, keep);
            }
            keep[d] = any;
            any
        }
        let mut keep = vec![false; nd];
        let roots: Vec<usize> = (0..nd).filter(|&d| self.store.dice[d].parent.is_none()).collect();
        for &d in &roots {
            carries(&self.store, d, &mut keep);
        }
        // a die is called by the name it was given; or after the first thing with a name on it - or after what its first note says
        let mut named: Vec<Option<(usize, f64, f64, String)>> = vec![None; nd];
        for (name, t) in &self.index.titles {
            let Some((die, face, y, x)) = self.read_at(t) else { continue };
            if die < nd && named[die].as_ref().is_none_or(|n| (face, y, x) < (n.0, n.1, n.2)) {
                named[die] = Some((face, y, x, name.clone()));
            }
        }
        sp.knots.clear();
        sp.leaves.clear();
        sp.strands.clear();
        sp.at.clear();
        let mut todo: Vec<(usize, V3, f64, Option<V3>)> = Vec::new();
        for (i, &d) in roots.iter().filter(|&&d| keep[d]).enumerate() {
            todo.push((d, v3(i as f64 * 2.2 * EDGE * 2f64.sqrt() / (1.0 - KID), 0.0, 0.0), 1.0, None));
        }
        while let Some((mut d, c, s, stem)) = todo.pop() {
            // a die with nothing on it that holds one die only is no place of its own: what it
            // holds stands where it would, and as large - or a notebook that was left outward
            // a few times would be a speck at the end of a long stem
            // (one that was given a name is a place)
            loop {
                if !self.store.dice[d].name.is_empty() || !self.store.dice[d].faces.iter().all(|f| f.is_empty()) {
                    break;
                }
                let mut inner = (0..SLOTS).filter_map(|slot| self.store.kid(d, slot).filter(|&k| keep[k]));
                match (inner.next(), inner.next()) {
                    (Some(k), None) => d = k,
                    _ => break,
                }
            }
            let die = &self.store.dice[d];
            let bare = die.is_empty() && (die.name.is_empty() || self.store.closed(d));
            let name = match &named[d] {
                _ if !die.name.is_empty() => short(&die.name, 34),
                Some(n) => short(&n.3, 34),
                None => die.faces.iter().flat_map(|f| f.blocks.iter()).next().map(|b| short(&b.text, 34)).unwrap_or_default(),
            };
            sp.knots.push(Knot { d, c, s, stem, name, bare });
            let out = |f: usize| if FN[f].y.abs() > 0.5 { hh + GAP } else { hw + GAP };
            // the dice that lie beneath it hang beneath it, one under the other, as large as it
            if self.store.above(d).is_none() && self.store.below(d).is_some() {
                let down = v3(0.0, -1.0, 0.0);
                for (n, b) in self.store.column(d).into_iter().enumerate().skip(1) {
                    if keep[b] {
                        let at = c + down * (DROP * s * n as f64);
                        todo.push((b, at, s, Some(at - down * ((DROP - hh - GAP) * s))));
                    }
                }
            }
            if !bare {
                for f in 0..6 {
                    sp.at.insert((d, f), sp.leaves.len());
                    sp.leaves.push(Leaf { d, f, c: c + FN[f] * (out(f) * s), u: FU[f] * (hw * s), v: FV[f] * (hh * s), n: FN[f], s, empty: die.faces[f].is_empty() });
                }
            }
            for slot in 0..SLOTS {
                if let Some(k) = self.store.kid(d, slot).filter(|&k| keep[k]) {
                    let f = slot_face(slot).0;
                    let from = if bare { 0.06 } else { out(f) };
                    todo.push((k, c + hang(f) * (EDGE * s), s * KID, Some(c + FN[f] * (from * s))));
                }
            }
        }
        // the threads: one for every note that names another, however often it does
        let mut had: HashSet<(u8, u32, u8, u32, bool)> = HashSet::new();
        for li in 0..self.index.links.len() {
            let l = self.index.links[li].clone();
            let Some(to) = l.to else { continue };
            let (ok, ov) = match l.from {
                Origin::Block { id, .. } => (0u8, id),
                Origin::Sketch { g } => (1u8, g),
            };
            let (tk, tv, td, tf) = match to {
                Target::Block { die, face, id, .. } => (0u8, id, die, face),
                Target::Sketch { die, face, g } => (1u8, g, die, face),
                Target::Source(_) | Target::Face { .. } => continue,
            };
            if (ok, ov) == (tk, tv) || !had.insert((ok, ov, tk, tv, l.embed)) {
                continue;
            }
            let (Some(&a), Some(&b)) = (sp.at.get(&(l.die, l.face)), sp.at.get(&(td, tf))) else { continue };
            let Some((_, _, xa, ya)) = self.origin_anchor(&l) else { continue };
            let Some((_, _, xb, yb)) = self.target_anchor(&to) else { continue };
            let (la, lb) = (sp.leaves[a], sp.leaves[b]);
            let (p0, p3) = (la.point(xa, ya) + la.n * (0.004 * la.s), lb.point(xb, yb) + lb.n * (0.004 * lb.s));
            let dist = (p3 - p0).len();
            let h = if a == b { 0.32 * dist + 0.05 * la.s } else { (0.42 * dist).max(0.14 * la.s.min(lb.s)) };
            let (p1, p2) = (p0 + la.n * h, p3 + lb.n * h);
            let pts = (0..=STEPS)
                .map(|i| {
                    let t = i as f64 / STEPS as f64;
                    let m = 1.0 - t;
                    p0 * (m * m * m) + p1 * (3.0 * m * m * t) + p2 * (3.0 * m * t * t) + p3 * (t * t * t)
                })
                .collect();
            let from = match l.from {
                Origin::Block { id, .. } => self.store.block(l.die, l.face, id).map(|b| short(&b.text, 26)).unwrap_or_default(),
                Origin::Sketch { g } => self.index.titles.iter().find(|(_, t)| matches!(t, Target::Sketch { g: x, .. } if *x == g)).map(|(n, _)| short(n, 26)).unwrap_or_default(),
            };
            sp.strands.push(Strand { a, b, embed: l.embed, pts, name: short(&l.name, 26), from });
        }
        // how large the room is
        let mut pts: Vec<V3> = sp.knots.iter().map(|k| k.c).collect();
        for l in &sp.leaves {
            pts.extend(l.corners());
        }
        let (mut lo, mut hi) = (v3(f64::INFINITY, f64::INFINITY, f64::INFINITY), v3(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY));
        for p in &pts {
            lo = v3(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = v3(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        if pts.is_empty() {
            (lo, hi) = (v3(-0.5, -0.5, -0.5), v3(0.5, 0.5, 0.5));
        }
        sp.mid = (lo + hi) * 0.5;
        sp.rad = pts.iter().map(|p| (*p - sp.mid).len()).fold(0.6, f64::max);
        // dust in the air: it is what the eye measures the turning against
        sp.dust = (0..170u32)
            .map(|i| {
                let (a, b, r) = (chance(i, 1) * TAU, (chance(i, 2) * 2.0 - 1.0).acos(), sp.rad * (0.5 + 1.7 * chance(i, 3).cbrt()));
                sp.mid + v3(b.sin() * a.cos(), b.cos(), b.sin() * a.sin()) * r
            })
            .collect();
        sp.key = (self.store.epoch, pa.to_bits(), pb.to_bits());
        sp.focus = sp.focus.filter(|&i| i < sp.leaves.len());
        sp.over = Over::None;
    }

    /// Into the room: seen whole, from a little above, the sheet we come from marked.
    pub fn space_open(&mut self) {
        let on = self.die_in_view();
        let here = (on, Self::facing(&self.frame_of(on).m).0);
        self.blur();
        self.close_prompt();
        let cam = Cam { t: v3(0.0, 0.0, 0.0), yaw: 0.0, pitch: 0.0, r: 1.0 };
        let mut sp = Space {
            cam,
            flight: None,
            spin: (0.0, 0.0),
            zoom: None,
            last: self.now,
            focus: None,
            over: Over::None,
            hold: Hold::None,
            ptrs: Vec::new(),
            knots: Vec::new(),
            leaves: Vec::new(),
            strands: Vec::new(),
            at: HashMap::new(),
            mid: v3(0.0, 0.0, 0.0),
            rad: 1.0,
            dust: Vec::new(),
            key: (0, 0, 0),
            ping: None,
            seen_leaves: Vec::new(),
            seen_strands: Vec::new(),
            pieces: 0,
            blank: 0,
            old: 0,
            tagged: Vec::new(),
            about: None,
            chosen: None,
        };
        self.space_build(&mut sp);
        sp.focus = sp.at.get(&here).copied();
        let home = self.space_home(&sp);
        sp.cam = Cam { yaw: home.yaw - 1.1, pitch: 0.75, r: home.r * 2.1, ..home };
        sp.flight = Some(Flight { from: sp.cam, to: home, t0: self.now, dur: 950.0, lift: 0.0 });
        self.space = Some(Box::new(sp));
        host::frame();
    }

    fn space_fly(&mut self, sp: &mut Space, to: Cam) {
        let from = sp.cam;
        let to = Cam { yaw: from.yaw + wrap(to.yaw - from.yaw), ..to };
        let dist = (to.t - from.t).len();
        let scale = from.r.max(to.r).max(1e-6);
        let turn = (to.yaw - from.yaw).abs() + (to.pitch - from.pitch).abs();
        let dur = (380.0 + 250.0 * (1.0 + dist / scale).ln() + 170.0 * turn + 130.0 * (to.r / from.r).ln().abs()).clamp(420.0, 1350.0);
        sp.flight = Some(Flight { from, to, t0: self.now, dur, lift: (0.5 * dist - 0.3 * scale).max(0.0) });
        sp.spin = (0.0, 0.0);
        sp.zoom = None;
        host::frame();
    }

    /// Is the camera where a click on this sheet would take it?
    fn space_arrived(&self, sp: &Space, i: usize) -> bool {
        let to = self.space_pose(&sp.leaves[i]);
        let c = &sp.cam;
        sp.flight.is_none() && (c.t - to.t).len() < 0.2 * sp.leaves[i].u.len() && wrap(c.yaw - to.yaw).abs() < 0.14 && (c.pitch - to.pitch).abs() < 0.14 && (c.r / to.r).ln().abs() < 0.5
    }

    fn space_to_leaf(&mut self, sp: &mut Space, i: usize) {
        sp.focus = Some(i);
        sp.chosen = Some(sp.leaves[i].d);
        let to = self.space_pose(&sp.leaves[i]);
        self.space_fly(sp, to);
    }

    /// Along a thread: to the note it leads to - or, from there, back to where it is written.
    fn space_follow(&mut self, sp: &mut Space, si: usize, back: Option<bool>) {
        let (a, b, first, last) = {
            let s = &sp.strands[si];
            (s.a, s.b, s.pts[0], s.pts[s.pts.len() - 1])
        };
        let back = back.unwrap_or(sp.focus == Some(b) && a != b && self.space_arrived(sp, b));
        let (to, at) = if back { (a, first) } else { (b, last) };
        sp.ping = Some((at, self.now));
        self.space_to_leaf(sp, to);
    }

    /// Out of the room, onto a sheet of the notebook.
    fn space_enter(&mut self, d: usize, f: usize) {
        self.space = None;
        self.map = false;
        self.blur();
        self.go_face(d, f);
    }

    /// What lies under a point of the window: a thread first, then the nearest sheet.
    fn space_pick(sp: &Space, x: f64, y: f64, tol: f64) -> Over {
        let mut best = (tol, Over::None);
        for (si, pts) in &sp.seen_strands {
            for w in pts.windows(2) {
                let d = dist_seg(x, y, w[0].0, w[0].1, w[1].0, w[1].1);
                if d < best.0 {
                    best = (d, Over::Strand(*si));
                }
            }
        }
        if best.1 != Over::None {
            return best.1;
        }
        sp.seen_leaves.iter().find(|(_, poly, _)| point_in_poly(x, y, poly)).map(|(i, _, _)| Over::Leaf(*i)).unwrap_or(Over::None)
    }

    fn space_click(&mut self, sp: &mut Space, x: f64, y: f64, touch: bool) {
        match Self::space_pick(sp, x, y, if touch { 16.0 } else { 7.0 }) {
            Over::Strand(si) => self.space_follow(sp, si, None),
            Over::Leaf(i) => {
                if sp.focus == Some(i) && self.space_arrived(sp, i) {
                    let (d, f) = (sp.leaves[i].d, sp.leaves[i].f);
                    self.pending_enter = Some((d, f));
                } else {
                    self.space_to_leaf(sp, i);
                }
            }
            Over::None => {
                sp.focus = None;
                sp.chosen = None;
            }
        }
    }

    fn space_orbit(sp: &mut Space, dx: f64, dy: f64) {
        sp.cam = sp.cam.turned(sp.about.map(|a| a.1), sp.cam.yaw - dx * 0.0085, sp.cam.pitch + dy * 0.0085);
    }

    /// The die a sheet belongs to, as the room knows it: which of its dice, and where its middle is.
    fn space_die_of(sp: &Space, leaf: usize) -> Option<(usize, V3)> {
        let d = sp.leaves.get(leaf)?.d;
        sp.knots.iter().position(|k| k.d == d).map(|ki| (ki, sp.knots[ki].c))
    }

    /// The die that was chosen to turn the room about - while its middle is in the window.
    fn space_chosen(&self, sp: &Space) -> Option<(usize, V3)> {
        let d = sp.chosen?;
        let ki = sp.knots.iter().position(|k| k.d == d)?;
        let (f, cx, cy) = self.space_lens();
        let (x, y, _) = Eye::of(&sp.cam, f, cx, cy).spot(sp.knots[ki].c)?;
        (x >= 0.0 && x <= self.w && y >= 0.0 && y <= self.h - self.bar_h).then_some((ki, sp.knots[ki].c))
    }

    /// What a drag that begins here turns the room about: the die that was chosen, while
    /// it is in the window; or else the die that is taken hold of. (Neither: what the
    /// camera looks at.)
    fn space_about(&self, sp: &Space, x: f64, y: f64) -> Option<(usize, V3)> {
        self.space_chosen(sp).or_else(|| sp.seen_leaves.iter().find(|(_, poly, _)| point_in_poly(x, y, poly)).and_then(|(i, _, _)| Self::space_die_of(sp, *i)))
    }

    /// The die that is shown: the one the pointer is on; or the one of the sheet in hand; or
    /// the one that is nearest the middle of the window, for its size.
    fn space_shown(&self, sp: &Space, at: Option<(f64, f64)>) -> Option<usize> {
        if let Some(a) = at.and_then(|(x, y)| sp.seen_leaves.iter().find(|(_, poly, _)| point_in_poly(x, y, poly))).and_then(|(i, _, _)| Self::space_die_of(sp, *i)) {
            return Some(a.0);
        }
        if let Some(a) = sp.focus.and_then(|i| Self::space_die_of(sp, i)) {
            return Some(a.0);
        }
        let (f, cx, cy) = self.space_lens();
        let eye = Eye::of(&sp.cam, f, cx, cy);
        sp.knots
            .iter()
            .enumerate()
            .filter(|(_, k)| !k.bare)
            .filter_map(|(ki, k)| eye.spot(k.c).map(|(x, y, z)| (ki, (x - cx).hypot(y - cy) - f * k.s / z.max(1e-9))))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|a| a.0)
    }

    /// The camera goes to a die: the whole of it, in the middle of the window.
    fn space_to_die(&mut self, sp: &mut Space, ki: usize) {
        if let Some(k) = sp.knots.get(ki).cloned() {
            let to = self.space_fit(k.c, 1.05 * k.s, sp.cam.yaw, sp.cam.pitch);
            sp.focus = None;
            sp.chosen = Some(k.d);
            self.space_fly(sp, to);
        }
    }

    fn space_pan(&self, sp: &mut Space, dx: f64, dy: f64) {
        let (f, _, _) = self.space_lens();
        let k = sp.cam.r / f;
        sp.cam.t = sp.cam.t - sp.cam.right() * (dx * k) + sp.cam.up() * (dy * k);
        // (never out of reach of the room)
        let off = sp.cam.t - sp.mid;
        if off.len() > sp.rad * 3.0 {
            sp.cam.t = sp.mid + off.unit() * (sp.rad * 3.0);
        }
    }

    /// The point of the room under a point of the window: on the sheet that is there,
    /// or else as far away as what the camera looks at.
    fn space_under(&self, sp: &Space, x: f64, y: f64) -> V3 {
        let (f, cx, cy) = self.space_lens();
        let eye = Eye::of(&sp.cam, f, cx, cy);
        let dir = eye.z + eye.x * ((x - cx) / f) - eye.y * ((y - cy) / f);
        if let Some((i, _, _)) = sp.seen_leaves.iter().find(|(_, poly, _)| point_in_poly(x, y, poly)) {
            let l = &sp.leaves[*i];
            let den = dir.dot(l.n);
            if den.abs() > 1e-9 {
                let t = (l.c - eye.o).dot(l.n) / den;
                if t > eye.near {
                    return eye.o + dir * t;
                }
            }
        }
        // (a die too small to be pointed at, close by: as far away as that)
        let near = sp
            .knots
            .iter()
            .filter_map(|k| eye.spot(k.c))
            .map(|(kx, ky, kz)| ((kx - x).hypot(ky - y), kz))
            .filter(|&(d, _)| d < 36.0)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        eye.o + dir * near.map(|n| n.1).unwrap_or(sp.cam.r)
    }

    /// Closer to a point of the room, or further from it, so that it stays where it is in the window.
    fn space_draw_near(sp: &mut Space, at: V3, r1: f64) {
        let k = r1 / sp.cam.r;
        sp.cam.t = at + (sp.cam.t - at) * k;
        sp.cam.r = r1;
    }

    fn space_reach(sp: &Space) -> (f64, f64) {
        let least = sp.leaves.iter().map(|l| l.s).fold(1.0, f64::min);
        (0.3 * least, sp.rad * 14.0)
    }

    /// The pointer in the room. False: this press is a button's, and goes the usual way.
    #[allow(clippy::too_many_arguments)]
    pub fn space_pointer(&mut self, kind: u32, id: i32, x: f64, y: f64, ptype: u32, button: i32, mods: u32) -> bool {
        use crate::app::Drag;
        if self.space.is_none() {
            return false;
        }
        // (a press beside the field keeps the name that was typed, and closes it: no more than that)
        let on_field = |app: &App| app.ui.iter().any(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h);
        if kind == 0 && self.prompt.is_some() && !on_field(self) {
            self.keep_names();
            self.close_prompt();
        }
        let Some(mut sp) = self.space.take() else { return false };
        let touch = ptype == 1;
        let on_button = self.ui.iter().any(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h);
        if matches!(self.drag, Drag::Press(_) | Drag::Carry { .. }) || (kind == 0 && on_button && sp.hold == Hold::None) {
            self.space = Some(sp);
            return false;
        }
        self.hover = (x, y);
        match kind {
            0 => {
                if touch {
                    sp.ptrs.retain(|p| p.0 != id);
                    sp.ptrs.push((id, x, y));
                }
                sp.flight = None;
                sp.spin = (0.0, 0.0);
                sp.zoom = None;
                sp.hold = if touch && sp.ptrs.len() >= 2 {
                    let (a, b) = (sp.ptrs[0], sp.ptrs[1]);
                    Hold::Pinch { d: (a.1 - b.1).hypot(a.2 - b.2).max(1.0), x: (a.1 + b.1) / 2.0, y: (a.2 + b.2) / 2.0 }
                } else if !touch && (button == 1 || button == 2 || mods & crate::act::SHIFT != 0) {
                    Hold::Pan { x, y }
                } else {
                    sp.about = self.space_about(&sp, x, y);
                    Hold::Orbit { x, y, moved: false, t: self.now, vy: 0.0, vp: 0.0 }
                };
            }
            1 => {
                if touch {
                    if let Some(p) = sp.ptrs.iter_mut().find(|p| p.0 == id) {
                        p.1 = x;
                        p.2 = y;
                    }
                }
                match sp.hold {
                    Hold::None => {
                        if !touch {
                            sp.over = Self::space_pick(&sp, x, y, 7.0);
                        }
                    }
                    Hold::Orbit { x: x0, y: y0, moved, t, vy, vp } => {
                        if moved || (x - x0).hypot(y - y0) > if touch { 9.0 } else { 4.0 } {
                            let (dx, dy) = (x - x0, y - y0);
                            let before = (sp.cam.yaw, sp.cam.pitch);
                            Self::space_orbit(&mut sp, dx, dy);
                            let dt = (self.now - t).clamp(8.0, 80.0);
                            let (ny, np) = (wrap(sp.cam.yaw - before.0) / dt, (sp.cam.pitch - before.1) / dt);
                            sp.hold = Hold::Orbit { x, y, moved: true, t: self.now, vy: vy * 0.5 + ny * 0.5, vp: vp * 0.5 + np * 0.5 };
                        }
                    }
                    Hold::Pan { x: x0, y: y0 } => {
                        self.space_pan(&mut sp, x - x0, y - y0);
                        sp.hold = Hold::Pan { x, y };
                    }
                    Hold::Pinch { d, x: mx, y: my } => {
                        if sp.ptrs.len() >= 2 {
                            let (a, b) = (sp.ptrs[0], sp.ptrs[1]);
                            let (nd, nx, ny) = ((a.1 - b.1).hypot(a.2 - b.2).max(1.0), (a.1 + b.1) / 2.0, (a.2 + b.2) / 2.0);
                            let (lo, hi) = Self::space_reach(&sp);
                            // what lies between the fingers stays between them
                            let r1 = (sp.cam.r * d / nd).clamp(lo, hi);
                            let at = self.space_under(&sp, mx, my);
                            Self::space_draw_near(&mut sp, at, r1);
                            self.space_pan(&mut sp, nx - mx, ny - my);
                            sp.hold = Hold::Pinch { d: nd, x: nx, y: ny };
                        }
                    }
                }
            }
            _ => {
                let cancel = kind == 3;
                if touch {
                    sp.ptrs.retain(|p| p.0 != id);
                }
                match sp.hold {
                    Hold::Orbit { moved, t, vy, vp, .. } => {
                        sp.hold = Hold::None;
                        if !moved && !cancel {
                            self.space_click(&mut sp, x, y, touch);
                        } else if moved && self.now - t < 70.0 && vy.hypot(vp) > 0.00025 {
                            sp.spin = (vy.clamp(-0.004, 0.004), vp.clamp(-0.002, 0.002));
                        }
                    }
                    Hold::Pinch { .. } => {
                        // one finger stays: it goes on turning the room, and is no tap
                        sp.about = sp.ptrs.first().and_then(|p| self.space_about(&sp, p.1, p.2));
                        sp.hold = match sp.ptrs.first() {
                            Some(p) => Hold::Orbit { x: p.1, y: p.2, moved: true, t: self.now, vy: 0.0, vp: 0.0 },
                            None => Hold::None,
                        };
                    }
                    _ => sp.hold = Hold::None,
                }
            }
        }
        host::cursor(match (sp.hold, sp.over) {
            (Hold::Orbit { moved: true, .. }, _) | (Hold::Pan { .. }, _) => 4,
            (_, Over::None) => 0,
            _ => 3,
        });
        self.space = Some(sp);
        if let Some((d, f)) = self.pending_enter.take() {
            self.space_enter(d, f);
        }
        host::frame();
        true
    }

    /// The wheel comes closer and goes away - towards what the pointer is on.
    pub fn space_wheel(&mut self, x: f64, y: f64, dy: f64) {
        let Some(mut sp) = self.space.take() else { return };
        let (lo, hi) = Self::space_reach(&sp);
        let from = sp.zoom.map(|z| z.0).unwrap_or(sp.cam.r);
        sp.flight = None;
        sp.spin = (0.0, 0.0);
        let at = self.space_under(&sp, x, y);
        sp.zoom = Some(((from * (dy.clamp(-240.0, 240.0) * 0.0016).exp()).clamp(lo, hi), at));
        self.space = Some(sp);
        host::frame();
    }

    /// Keys in the room. True: the key was one of the room's.
    pub fn space_key(&mut self, low: &str, shift: bool) -> bool {
        let Some(mut sp) = self.space.take() else { return false };
        let c = sp.flight.map(|f| f.to).unwrap_or(sp.cam);
        let (lo, hi) = Self::space_reach(&sp);
        let mut done = true;
        match low {
            "escape" => {
                // back to the overview that lies flat
                host::cursor(0);
                host::frame();
                return true;
            }
            // (the arrows turn the room about the die that was chosen)
            "arrowleft" | "arrowright" => {
                let by = if low == "arrowleft" { -1.0 } else { 1.0 };
                let about = self.space_chosen(&sp).map(|a| a.1);
                let to = c.turned(about, c.yaw + by * PI / 8.0, c.pitch);
                self.space_fly(&mut sp, Cam { yaw: c.yaw + by * PI / 8.0, ..to });
            }
            "arrowup" | "arrowdown" => {
                let by = if low == "arrowup" { 1.0 } else { -1.0 };
                let about = self.space_chosen(&sp).map(|a| a.1);
                let to = c.turned(about, c.yaw, c.pitch + by * PI / 10.0);
                self.space_fly(&mut sp, Cam { yaw: c.yaw, ..to });
            }
            "c" => {
                // the die that is shown: the whole of it, in the middle
                let at = Some(self.hover).filter(|h| h.0 >= 0.0 && h.1 >= 0.0);
                if let Some(ki) = self.space_shown(&sp, at) {
                    self.space_to_die(&mut sp, ki);
                }
            }
            "+" | "=" => self.space_fly(&mut sp, Cam { r: (c.r / 1.5).clamp(lo, hi), ..c }),
            "-" | "_" => self.space_fly(&mut sp, Cam { r: (c.r * 1.5).clamp(lo, hi), ..c }),
            "home" | "0" => {
                sp.chosen = None;
                let home = self.space_home(&sp);
                self.space_fly(&mut sp, home);
            }
            "tab" => {
                // from sheet to sheet, in the order of the dice
                let full: Vec<usize> = (0..sp.leaves.len()).filter(|&i| !sp.leaves[i].empty).collect();
                if !full.is_empty() {
                    let at = sp.focus.and_then(|f| full.iter().position(|&i| i == f));
                    let n = full.len();
                    let next = match (at, shift) {
                        (Some(i), false) => (i + 1) % n,
                        (Some(i), true) => (i + n - 1) % n,
                        (None, false) => 0,
                        (None, true) => n - 1,
                    };
                    self.space_to_leaf(&mut sp, full[next]);
                }
            }
            "enter" => {
                if let Some(i) = sp.focus {
                    let (d, f) = (sp.leaves[i].d, sp.leaves[i].f);
                    self.space = Some(sp);
                    self.space_enter(d, f);
                    return true;
                }
            }
            _ => done = false,
        }
        self.space = Some(sp);
        done
    }

    /// What the buttons of the room do.
    pub fn space_press(&mut self, id: BtnId) {
        match id {
            BtnId::Space => {
                if self.space.is_some() {
                    self.space = None;
                    host::cursor(0);
                } else {
                    self.space_open();
                }
            }
            BtnId::SpaceHome => {
                if let Some(mut sp) = self.space.take() {
                    sp.chosen = None;
                    let home = self.space_home(&sp);
                    self.space_fly(&mut sp, home);
                    self.space = Some(sp);
                }
            }
            BtnId::SpaceOpen => {
                if let Some((d, f)) = self.space.as_ref().and_then(|sp| sp.focus.map(|i| (sp.leaves[i].d, sp.leaves[i].f))) {
                    self.space_enter(d, f);
                }
            }
            BtnId::SpaceGo(si, back) => {
                if let Some(mut sp) = self.space.take() {
                    if si < sp.strands.len() {
                        self.space_follow(&mut sp, si, Some(back));
                    }
                    self.space = Some(sp);
                }
            }
            BtnId::SpaceDie(ki) => {
                if let Some(mut sp) = self.space.take() {
                    self.space_to_die(&mut sp, ki);
                    self.space = Some(sp);
                }
            }
            BtnId::SpaceShown => {
                if let Some(mut sp) = self.space.take() {
                    if let Some(ki) = self.space_shown(&sp, None) {
                        self.space_to_die(&mut sp, ki);
                    }
                    self.space = Some(sp);
                }
            }
            _ => {}
        }
        host::frame();
    }

    /// The picture of a sheet for the room, `want` pixels of the page along its longer side
    /// - made now if `paint` allows, or else the one there is, and whether that one is
    /// as the sheet is now. (An older picture stays until the newer one is there: a sheet
    /// in the room never goes blank for a frame.)
    fn space_layer(&mut self, d: usize, f: usize, want: f64, paint: &mut u32) -> Option<(u32, Aff, bool)> {
        let key = (d, f, 2u8);
        let (x0, y0, x1, y1) = sheet();
        let (pa, pb) = shape();
        let pm = pa.max(pb);
        let dpr = self.dpr;
        let room = self.layer_room();
        let mut level = LEVELS[0];
        for l in LEVELS {
            if l * dpr <= 3072.0 && (l * dpr) * (l * dpr) * (pa.min(pb) / pm) <= room * 0.5 {
                level = l;
                if l >= want {
                    break;
                }
            }
        }
        let k = level / pm;
        // (what the picture shows: the notebook as it is, its style, the paper, the screen.
        // A style that moves is shown as it was when the picture was made: seen from the
        // room it is a speck, and painting every sheet anew for it, again and again, is not.)
        let mut stamp = 0xcbf2_9ce4_8422_2325u64;
        for v in [self.store.epoch as u64, self.css_gen.wrapping_sub(self.css_moved) as u64, night() as u64, dpr.to_bits(), pa.to_bits(), pb.to_bits()] {
            stamp = (stamp ^ v).wrapping_mul(0x0000_0100_0000_01b3);
        }
        let frame_no = self.frame_no;
        let have = self.layers.get_mut(&key).map(|l| {
            l.used = frame_no;
            *l
        });
        if let Some(l) = have {
            let fresh = l.sum == stamp;
            if (fresh && (l.la.a - k).abs() < 1e-9) || *paint == 0 {
                return Some((l.id, l.la, fresh));
            }
        }
        if *paint == 0 {
            return None;
        }
        *paint -= 1;
        let id = match have {
            Some(l) => l.id,
            None => {
                self.next_layer += 1;
                self.next_layer
            }
        };
        let la = Aff { a: k, b: 0.0, c: 0.0, d: k, e: -x0 * k, f: -y0 * k };
        let (w, h) = ((((x1 - x0) * k + 1.0) * dpr).ceil(), (((y1 - y0) * k + 1.0) * dpr).ceil());
        host::layer_begin(id, w as u32, h as u32);
        self.lift = Some(Aff::I);
        self.paint_sheet(Some(d), f, 0, &la, sheet(), k, true);
        // the die that lies on this sheet, if there is one with something on it
        if self.store.kid(d, slot_of(f, 0)).map(|c| !self.store.dice[c].is_empty()).unwrap_or(false) {
            let l = lair();
            host::xf(&la);
            host::begin();
            host::rect(l.0, l.1, l.2 - l.0, l.3 - l.1);
            host::fill(paper(0.93));
            host::stroke(ink(0.7), 1.0 / k);
        }
        self.lift = None;
        host::layer_end();
        self.layer_paints = self.layer_paints.wrapping_add(1);
        self.layers.insert(key, Layer { id, la, w: w as u32, h: h as u32, sum: stamp, used: frame_no });
        Some((id, la, true))
    }

    /// The room, drawn.
    pub fn draw_space(&mut self) {
        let Some(mut sp) = self.space.take() else { return };
        self.frames_ok = false;
        let (pa, pb) = shape();
        if sp.key != (self.store.epoch, pa.to_bits(), pb.to_bits()) {
            self.space_build(&mut sp);
        }
        let (w, h) = (self.w, self.h);
        let (f, cx, cy) = self.space_lens();
        let now = self.now;
        // -- the camera moves
        let dt = (now - sp.last).clamp(0.0, 100.0);
        sp.last = now;
        let mut busy = false;
        if let Some(fl) = sp.flight {
            let (cam, done) = fl.at(now);
            sp.cam = cam;
            if done {
                sp.cam.yaw = wrap(sp.cam.yaw);
                sp.flight = None;
            } else {
                busy = true;
            }
        } else {
            if sp.spin != (0.0, 0.0) && sp.hold == Hold::None {
                sp.cam = sp.cam.turned(sp.about.map(|a| a.1), sp.cam.yaw + sp.spin.0 * dt, sp.cam.pitch + sp.spin.1 * dt);
                let k = (-dt / 240.0).exp();
                sp.spin = (sp.spin.0 * k, sp.spin.1 * k);
                if sp.spin.0.hypot(sp.spin.1) < 0.00004 {
                    sp.spin = (0.0, 0.0);
                } else {
                    busy = true;
                }
            }
            if let Some((goal, at)) = sp.zoom {
                let k = 1.0 - (-dt.max(8.0) / 75.0).exp();
                let r1 = sp.cam.r * (goal / sp.cam.r).powf(k);
                Self::space_draw_near(&mut sp, at, r1);
                if (goal / r1).ln().abs() < 0.003 {
                    Self::space_draw_near(&mut sp, at, goal);
                    sp.zoom = None;
                } else {
                    busy = true;
                }
            }
        }
        let moving = busy || sp.hold != Hold::None;
        let eye = Eye::of(&sp.cam, f, cx, cy);

        // -- the ground: darker paper, and dust in the air
        host::xf_id();
        host::begin();
        host::rect(0.0, 0.0, w, h);
        let day = !night();
        host::fill(if day { rgba(170, 160, 141, 1.0) } else { rgba(21, 23, 29, 1.0) });
        for (band, alpha) in [(0, 0.5), (1, 0.3), (2, 0.16)] {
            host::begin();
            let mut any = false;
            for p in &sp.dust {
                let Some((x, y, z)) = eye.spot(*p) else { continue };
                let size = (f * 0.0045 * sp.rad / z).clamp(0.5, 3.2);
                let b = if size > 1.7 { 0 } else if size > 1.0 { 1 } else { 2 };
                if b == band && x > -4.0 && x < w + 4.0 && y > -4.0 && y < h + 4.0 {
                    host::circle(x, y, size);
                    any = true;
                }
            }
            if any {
                host::fill(if day { rgba(250, 244, 228, alpha) } else { rgba(200, 208, 228, alpha * 0.7) });
            }
        }

        // -- what there is to draw, from the farthest on: sheets, and the dice they belong to
        // (of a die only its sheets are drawn - never a cube with nothing on it: a die that
        // holds nothing of its own is a place where stems meet, and no more)
        enum Thing {
            Leaf(usize),
        }
        let mut order: Vec<(f64, Thing)> = Vec::with_capacity(sp.leaves.len());
        for (i, l) in sp.leaves.iter().enumerate() {
            order.push(((l.c - eye.o).len(), Thing::Leaf(i)));
        }
        order.sort_by(|a, b| b.0.total_cmp(&a.0));
        let far = sp.rad * 2.0 + sp.cam.r;
        let mut paint = if moving { 1 } else { 3 };
        let mut waiting = false;
        let mut pieces = 0u32;
        let (mut blank, mut old) = (0u32, 0u32);
        let mut seen: Vec<(usize, Vec<(f64, f64)>, bool)> = Vec::new();
        let mut tagged: Vec<(usize, usize, f64)> = Vec::new();
        let over_leaf = if let Over::Leaf(i) = sp.over { Some(i) } else { None };
        for (dist, thing) in &order {
            match *thing {
                Thing::Leaf(i) => {
                    let l = sp.leaves[i];
                    let poly = eye.poly(&l.corners());
                    if poly.len() < 3 {
                        continue;
                    }
                    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for p in &poly {
                        x0 = x0.min(p.0);
                        y0 = y0.min(p.1);
                        x1 = x1.max(p.0);
                        y1 = y1.max(p.1);
                    }
                    let in_sight = x1 > 0.0 && x0 < w && y1 > 0.0 && y0 < h;
                    let front = (eye.o - l.c).dot(l.n) > 0.0;
                    let focus = sp.focus == Some(i);
                    let hot = over_leaf == Some(i);
                    if l.empty {
                        // a sheet with nothing on it: only where it would be
                        if in_sight {
                            poly_path(&poly);
                            if focus || hot {
                                host::fill(if day { rgba(247, 239, 220, 0.2) } else { rgba(120, 130, 150, 0.14) });
                            }
                            host::stroke(ink(if focus { 0.9 } else if hot { 0.6 } else { 0.2 }), if focus { 2.0 } else { 1.0 });
                            seen.push((i, poly, front));
                        }
                        continue;
                    }
                    // how large it is on the window, and so how good a picture it needs
                    let ahead = eye.see(l.c).z.max(eye.near);
                    let size = 2.0 * l.u.len().max(l.v.len()) * f / ahead;
                    let layer = if in_sight && front && size > 14.0 {
                        let got = self.space_layer(l.d, l.f, size * 0.9, &mut paint);
                        if got.is_none() || got.map(|g| !g.2 || (g.1.a * pa.max(pb)) < size * 0.45).unwrap_or(false) {
                            waiting = true;
                        }
                        match got {
                            None => blank += 1,
                            Some(g) if !g.2 => old += 1,
                            _ => {}
                        }
                        got.map(|g| (g.0, g.1))
                    } else {
                        // (kept while the room is open: a turn of the camera brings it back)
                        if let Some(lay) = self.layers.get_mut(&(l.d, l.f, 2)) {
                            lay.used = self.frame_no;
                        }
                        None
                    };
                    if !in_sight {
                        continue;
                    }
                    host::xf_id();
                    poly_path(&poly);
                    let tilt = ((eye.o - l.c).unit().dot(l.n)).abs();
                    if front {
                        host::fill(paper(1.0));
                        if let Some((id, la)) = layer {
                            lay_picture(&eye, &l, id, &la, (w, h), if moving { 1.1 } else { 0.6 }, &mut pieces);
                            host::xf_id();
                        }
                        // light falls off towards the side, and with the distance
                        let dim = (0.22 * (1.0 - tilt) + 0.3 * ((*dist - sp.cam.r * 0.6) / far).clamp(0.0, 1.0)).clamp(0.0, 0.5);
                        poly_path(&poly);
                        if dim > 0.01 {
                            host::fill(if day { rgba(120, 108, 88, dim) } else { rgba(8, 9, 12, dim * 1.3) });
                        }
                        // the title of the sheet and its tags, after its pips: they lie on the paper, and are as
                        // large as reads well from where the camera is - within what suits a sheet
                        let title = self.store.dice[l.d].faces[l.f].title.clone();
                        let bits = if title.is_empty() { ITAL } else { BOLD };
                        let tags = [title, crate::app::tag_label(&self.store.dice[l.d].faces[l.f].tags)].join("  ").trim().to_string();
                        if !tags.is_empty() {
                            let (sx0, sy0, sx1, _) = sheet();
                            let (mx, my, ms) = MARK_AT;
                            let pm = pa.max(pb);
                            let high = (13.0 * pm / size.max(1.0)).clamp(0.03, 0.085) * pa.min(pb);
                            let (a0, b0) = (sx0 + mx + ms * 1.4, sy0 + my + ms * 0.5 - high * 0.62);
                            let (o, ex, ey) = (l.point(a0, b0), l.u * (2.0 / pa), l.v * (2.0 / pb));
                            if let (Some(s0), Some(s1), Some(s2)) = (eye.spot(o), eye.spot(o + ex * high), eye.spot(o + ey * high)) {
                                let (along, down) = ((s1.0 - s0.0).hypot(s1.1 - s0.1), (s2.0 - s0.0).hypot(s2.1 - s0.1));
                                // (how high the letters stand above their line on the window, and how
                                // wide they are for their height: not where they would be too small to
                                // read, or the sheet is seen so much from its edge that they are squashed)
                                let area = ((s1.0 - s0.0) * (s2.1 - s0.1) - (s1.1 - s0.1) * (s2.0 - s0.0)).abs();
                                let (tall, broad) = (area / along.max(1e-9), area / down.max(1e-9));
                                if tall >= 7.0 && broad >= 0.45 * down {
                                    let unit = high / EM;
                                    // (no further than the sheet is wide)
                                    let mut room = (sx1 - a0 - 0.03).max(0.05) / unit;
                                    // (the far side of a sheet that is seen at an angle is shorter, and the letters are not)
                                    if let Some(far) = eye.spot(l.point(sx1, b0)) {
                                        room = room.min((far.0 - s0.0).hypot(far.1 - s0.1) / along.max(1e-9) * EM - EM * 0.6).max(EM);
                                    }
                                    let mut label = tags.clone();
                                    while label.chars().count() > 4 && self.meas.width(bits, EM, &label) > room {
                                        let keep = label.chars().count() * room as usize / (self.meas.width(bits, EM, &label) as usize).max(1);
                                        label = format!("{}…", label.chars().take(keep.clamp(3, label.chars().count() - 1) - 1).collect::<String>().trim_end());
                                    }
                                    let tw = self.meas.width(bits, EM, &label);
                                    // (where reading begins at the right, the mark is in that corner, and they go on from it to the left)
                                    let turned = self.rtl().then(|| l.point(sx1 - mx - ms * 1.4 - tw * unit, b0));
                                    let (s0, s1, s2) = turned.and_then(|o| Some((eye.spot(o)?, eye.spot(o + ex * high)?, eye.spot(o + ey * high)?))).unwrap_or((s0, s1, s2));
                                    host::xf(&Aff { a: (s1.0 - s0.0) / EM, b: (s1.1 - s0.1) / EM, c: (s2.0 - s0.0) / EM, d: (s2.1 - s0.1) / EM, e: s0.0, f: s0.1 });
                                    rrect(-EM * 0.3, -EM * 0.08, tw + EM * 0.6, EM * 1.3, EM * 0.3);
                                    host::fill(ground(0.78));
                                    host::font(bits | self.dir(&label), EM);
                                    host::text(&label, 0.0, EM * 0.92, ink(0.9));
                                    tagged.push((l.d, l.f, tall));
                                    host::xf_id();
                                    poly_path(&poly);
                                }
                            }
                        }
                    } else {
                        // from behind: paper, and nothing to read
                        host::fill(if day { rgba(214, 205, 184, 0.6) } else { rgba(52, 56, 66, 0.6) });
                    }
                    host::stroke(ink(if focus { 0.95 } else if hot { 0.8 } else if front { 0.45 } else { 0.28 }), if focus { 2.4 } else if hot { 1.6 } else { 1.0 });
                    seen.push((i, poly, front));
                }
            }
        }
        seen.reverse();
        // -- what can hide a thread: the sheets in sight. A notebook may have hundreds of
        // them and thousands of threads, and each thread is asked about at every step: so
        // the window is cut into patches, and each patch knows the sheets that reach into
        // it - a point is held against those alone.
        let patch = 32.0;
        let (nx, ny) = ((w / patch).ceil().max(1.0) as usize, (h / patch).ceil().max(1.0) as usize);
        let mut reach: Vec<(u32, usize, usize, usize, usize)> = Vec::with_capacity(seen.len());
        let mut from = vec![0u32; nx * ny + 1];
        for (i, poly, _) in &seen {
            if sp.leaves[*i].empty {
                continue;
            }
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            for q in poly {
                x0 = x0.min(q.0);
                y0 = y0.min(q.1);
                x1 = x1.max(q.0);
                y1 = y1.max(q.1);
            }
            if !(x1 >= 0.0 && y1 >= 0.0 && x0 < w && y0 < h) {
                continue;
            }
            let (a0, a1) = (((x0 - 1.0) / patch).floor().max(0.0) as usize, (((x1 + 1.0) / patch).floor().max(0.0) as usize).min(nx - 1));
            let (b0, b1) = (((y0 - 1.0) / patch).floor().max(0.0) as usize, (((y1 + 1.0) / patch).floor().max(0.0) as usize).min(ny - 1));
            for b in b0..=b1 {
                for a in a0..=a1 {
                    from[b * nx + a + 1] += 1;
                }
            }
            reach.push((*i as u32, a0, a1, b0, b1));
        }
        for c in 0..nx * ny {
            from[c + 1] += from[c];
        }
        let mut next = from.clone();
        let mut shade = vec![0u32; from[nx * ny] as usize];
        for &(i, a0, a1, b0, b1) in &reach {
            for b in b0..=b1 {
                for a in a0..=a1 {
                    let c = b * nx + a;
                    shade[next[c] as usize] = i;
                    next[c] += 1;
                }
            }
        }
        sp.seen_leaves = seen;
        sp.pieces = pieces;
        sp.blank = blank;
        sp.old = old;
        sp.tagged = tagged;

        // -- what holds the dice together: from the middle of a sheet to the die that lies on it
        // (what is not on the window is hidden by nothing that matters)
        let hidden = |p: V3| -> bool {
            let Some((x, y, _)) = eye.spot(p) else { return false };
            if !(x >= 0.0 && y >= 0.0 && x < w && y < h) {
                return false;
            }
            let c = ((y / patch) as usize).min(ny - 1) * nx + ((x / patch) as usize).min(nx - 1);
            shade[from[c] as usize..from[c + 1] as usize].iter().any(|&i| sp.leaves[i as usize].hides(eye.o, p))
        };
        host::xf_id();
        for k in &sp.knots {
            let Some(from) = k.stem else { continue };
            let n = 10;
            let mut prev: Option<(f64, f64)> = None;
            for i in 0..=n {
                let p = from + (k.c - from) * (i as f64 / n as f64);
                let here = eye.spot(p).map(|s| (s.0, s.1));
                if let (Some(a), Some(b)) = (prev, here) {
                    let mid = from + (k.c - from) * ((i as f64 - 0.5) / n as f64);
                    host::begin();
                    host::move_to(a.0, a.1);
                    host::line_to(b.0, b.1);
                    host::dash(2.0, 4.0);
                    host::stroke(ink(if hidden(mid) { 0.14 } else { 0.5 }), 1.1);
                }
                prev = here;
            }
        }
        host::dash(0.0, 0.0);

        // -- the threads
        // (They are many. What is drawn alike is drawn at once: one stroke for all the runs
        // of one ink and width, one fill for their rings and arrows - and a thread that is
        // small on the window is drawn in fewer steps than one that crosses it.)
        struct Lot {
            rank: u8,
            ink: u32,
            width: f64,
            dash: bool,
            // (the runs, one after another, and where each of them ends)
            pts: Vec<(f64, f64)>,
            ends: Vec<usize>,
            rings: Vec<(f64, f64, f64)>,
            heads: Vec<[(f64, f64); 3]>,
        }
        let mut lots: Vec<Lot> = Vec::new();
        let mut lot_of: HashMap<(u8, u32, u32, bool), usize> = HashMap::new();
        let mut lot = |lots: &mut Vec<Lot>, rank: u8, ink: u32, width: f64, dash: bool| -> usize {
            *lot_of.entry((rank, ink, (width * 16.0) as u32, dash)).or_insert_with(|| {
                lots.push(Lot { rank, ink, width, dash, pts: Vec::new(), ends: Vec::new(), rings: Vec::new(), heads: Vec::new() });
                lots.len() - 1
            })
        };
        let mut flat: Vec<Option<(f64, f64, f64)>> = vec![None; STEPS + 1];
        let over_strand = if let Over::Strand(i) = sp.over { Some(i) } else { None };
        let mut seen_strands: Vec<(usize, Vec<(f64, f64)>)> = Vec::new();
        for (si, s) in sp.strands.iter().enumerate() {
            // (out of sight: none of them is drawn, and none is there to be taken hold of)
            if self.store.unthreaded {
                break;
            }
            // 1: it leaves the sheet in hand; 2: it arrives there (a backlink); 0: neither
            let kind = match sp.focus {
                Some(fo) if s.a == fo => 1,
                Some(fo) if s.b == fo => 2,
                _ => 0,
            };
            let hot = over_strand == Some(si);
            let n = s.pts.len();
            // (where it is on the window, by a few of its points - and not on the window at all:
            // nothing of it is drawn. Only the steps that are drawn are looked for there.)
            let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
            let mut near = false;
            for i in (0..n).step_by(STEPS / 6) {
                match eye.spot(s.pts[i]) {
                    Some(q) => {
                        x0 = x0.min(q.0);
                        y0 = y0.min(q.1);
                        x1 = x1.max(q.0);
                        y1 = y1.max(q.1);
                    }
                    None => near = true,
                }
            }
            let reach = if near || x0 > x1 { f64::INFINITY } else { (x1 - x0).max(y1 - y0) };
            let slack = 50.0 + 0.2 * reach;
            if !near && !(x1 > -slack && x0 < w + slack && y1 > -slack && y0 < h + slack) {
                continue;
            }
            // (what is far away is fainter: the room has depth - in a few steps, so that
            // threads of one distance are of one ink)
            let depth = eye.see(s.pts[STEPS / 2]).z;
            let haze = (1.2 - 0.55 * (depth - (sp.cam.r - sp.rad)).max(0.0) / (2.0 * sp.rad)).clamp(0.45, 1.0);
            let haze = (haze * 8.0).round() / 8.0;
            let strong = if hot { 1.0 } else if kind != 0 { 0.92 } else if sp.focus.is_some() { 0.34 * haze } else { 0.66 * haze };
            let width = if hot { 3.0 } else if kind != 0 { 2.1 } else { 1.3 };
            let rank = if hot { 2 } else if kind != 0 { 1 } else { 0 };
            let over_lot = lot(&mut lots, rank, thread_ink(kind, strong), width, s.embed);
            let under_lot = lot(&mut lots, rank, thread_ink(kind, strong * 0.3), width, s.embed);
            // (how many of its steps are drawn: by the room it takes on the window)
            let mut stride = if hot || kind != 0 || reach > 420.0 { 1 } else if reach > 180.0 { 2 } else if reach > 70.0 { 3 } else if reach > 24.0 { 6 } else { 12 };
            if moving && stride < 12 && !hot {
                stride = [2, 3, 6, 6, 12, 12][(stride - 1).min(5)];
            }
            let small = stride == 12 && reach <= 24.0;
            for (i, q) in flat.iter_mut().enumerate() {
                *q = if i % stride == 0 || i + 2 == n { eye.spot(s.pts[i]) } else { None };
            }
            // (a run: a stretch of it that is all before the sheets, or all behind one)
            let mut run: Option<(bool, usize)> = None;
            let end_run = |lots: &mut Vec<Lot>, run: &mut Option<(bool, usize)>| {
                if let Some((under, at)) = run.take() {
                    let l = &mut lots[if under { under_lot } else { over_lot }];
                    if l.pts.len() >= at + 2 {
                        l.ends.push(l.pts.len());
                    } else {
                        l.pts.truncate(at);
                    }
                }
            };
            let mut any = false;
            let mut path: Vec<(f64, f64)> = Vec::with_capacity(STEPS / stride + 1);
            let mut i = 0;
            while i + stride < n {
                let j = i + stride;
                let (Some(a), Some(b)) = (flat[i], flat[j]) else {
                    end_run(&mut lots, &mut run);
                    i = j;
                    continue;
                };
                if (a.0 < -50.0 && b.0 < -50.0) || (a.0 > w + 50.0 && b.0 > w + 50.0) || (a.1 < -50.0 && b.1 < -50.0) || (a.1 > h + 50.0 && b.1 > h + 50.0) {
                    end_run(&mut lots, &mut run);
                    i = j;
                    continue;
                }
                let under = hidden((s.pts[i] + s.pts[j]) * 0.5);
                if run.map(|r| r.0) != Some(under) {
                    end_run(&mut lots, &mut run);
                    let l = &mut lots[if under { under_lot } else { over_lot }];
                    run = Some((under, l.pts.len()));
                    l.pts.push((a.0, a.1));
                }
                lots[if under { under_lot } else { over_lot }].pts.push((b.0, b.1));
                if path.last() != Some(&(a.0, a.1)) {
                    path.push((a.0, a.1));
                }
                path.push((b.0, b.1));
                any = true;
                i = j;
            }
            end_run(&mut lots, &mut run);
            if !any {
                continue;
            }
            // where it is written: a ring; where it leads: an arrow (not where the whole
            // thread is no longer than an arrow would be)
            if !small {
                if let Some(a) = flat[0] {
                    let under = hidden(s.pts[0] + (s.pts[1] - s.pts[0]) * 0.5);
                    lots[if under { under_lot } else { over_lot }].rings.push((a.0, a.1, (width + 1.2).min(f * 0.012 * sp.leaves[s.a].s / a.2).max(1.2)));
                }
                if let (Some(a), Some(b)) = (flat[n - 2], flat[n - 1]) {
                    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                    let len = dx.hypot(dy);
                    if len > 0.3 {
                        let (ux, uy) = (dx / len, dy / len);
                        let size = (f * 0.03 * sp.leaves[s.b].s / b.2).clamp(3.0, 9.0) + if hot { 2.0 } else { 0.0 };
                        let under = hidden(s.pts[n - 2]);
                        lots[if under { under_lot } else { over_lot }].heads.push([
                            (b.0, b.1),
                            (b.0 - ux * size * 1.5 - uy * size * 0.6, b.1 - uy * size * 1.5 + ux * size * 0.6),
                            (b.0 - ux * size * 1.5 + uy * size * 0.6, b.1 - uy * size * 1.5 - ux * size * 0.6),
                        ]);
                    }
                }
            }
            seen_strands.push((si, path));
        }
        // (the faint ones first; what belongs to the sheet in hand over them; the one under the pointer last)
        lots.sort_by(|a, b| a.rank.cmp(&b.rank).then((a.ink >> 24).cmp(&(b.ink >> 24))).then(a.ink.cmp(&b.ink)));
        for l in &lots {
            // (a path of very many pieces is slow to stroke: a few hundred runs at a time)
            let mut at = 0;
            for part in l.ends.chunks(400) {
                host::begin();
                for &end in part {
                    let line = &l.pts[at..end];
                    at = end;
                    // (through the middles of its steps, so that it bends and has no corners)
                    host::move_to(line[0].0, line[0].1);
                    for i in 1..line.len() - 1 {
                        host::quad_to(line[i].0, line[i].1, (line[i].0 + line[i + 1].0) / 2.0, (line[i].1 + line[i + 1].1) / 2.0);
                    }
                    host::line_to(line[line.len() - 1].0, line[line.len() - 1].1);
                }
                if l.dash {
                    host::dash(6.0, 4.0);
                }
                host::stroke(l.ink, l.width);
                if l.dash {
                    host::dash(0.0, 0.0);
                }
            }
            for part in l.rings.chunks(600) {
                host::begin();
                for r in part {
                    host::circle(r.0, r.1, r.2);
                }
                host::fill(l.ink);
            }
            for part in l.heads.chunks(600) {
                host::begin();
                for t in part {
                    host::move_to(t[0].0, t[0].1);
                    host::line_to(t[1].0, t[1].1);
                    host::line_to(t[2].0, t[2].1);
                }
                host::fill(l.ink);
            }
        }
        sp.seen_strands = seen_strands;

        // -- where a flight along a thread arrives
        if let Some((p, t0)) = sp.ping {
            let age = now - t0;
            if age > 1900.0 {
                sp.ping = None;
            } else {
                busy = true;
                if sp.flight.is_none() {
                    if let Some((x, y, z)) = eye.spot(p) {
                        let beat = (age / 620.0).fract();
                        let r = (f * 0.05 * sp.rad.min(1.0) / z).clamp(7.0, 30.0) * (0.35 + 0.65 * beat);
                        host::begin();
                        host::circle(x, y, r);
                        host::stroke(ink(0.8 * (1.0 - beat)), 2.0);
                    }
                }
            }
        }

        // -- the names of the dice, over them (never over the sheet in hand: a click there means the sheet)
        let in_hand: Option<Vec<(f64, f64)>> = sp.focus.and_then(|fo| sp.seen_leaves.iter().find(|l| l.0 == fo).map(|l| l.1.clone()));
        for (ki, k) in sp.knots.iter().enumerate() {
            let top = k.c + v3(0.0, 1.0, 0.0) * ((if k.bare { 0.1 } else { pb / pa.max(pb) * 0.5 + GAP + 0.07 }) * k.s);
            let Some((x, y, z)) = eye.spot(top) else { continue };
            let px = (f * 0.085 * k.s / z).clamp(0.0, 16.0);
            if px < 8.5 || x < -80.0 || x > w + 80.0 || y < 20.0 || y > h - self.bar_h {
                continue;
            }
            // (over the name a circle: a press on it opens the menu of the die, and it is the handle
            // the die is carried by. A die with nothing on it is not drawn, and has none - unless it was given a name)
            let own = !self.store.dice[k.d].name.is_empty();
            if !self.store.ro && (!k.bare || own) {
                let r = px * 0.5;
                let (ox, oy) = (x, y - if k.name.is_empty() { px * 0.2 + r } else { px * 1.5 + px * 0.45 + r });
                if oy - r > 0.0 && !in_hand.as_ref().is_some_and(|poly| point_in_poly(ox, oy, poly)) {
                    let half = (if self.fingers { 20.0 } else { 12.0f64 }).max(r + 3.0);
                    // (as much of the room about it as a finger needs - but none of the name beneath it)
                    let foot = if k.name.is_empty() { oy + half } else { y - px * 1.5 };
                    let hot = (self.hover.0 - ox).abs() <= half && self.hover.1 >= oy - half && self.hover.1 <= foot;
                    host::begin();
                    host::circle(ox, oy, r);
                    host::fill(if own { ink(if hot { 0.95 } else { 0.7 }) } else { ground(0.82) });
                    host::begin();
                    host::circle(ox, oy, r);
                    host::stroke(ink(if hot { 0.95 } else { 0.7 }), if hot { 2.2 } else { 1.4 });
                    let label = if own { format!("{}: {}", self.t().die_name_prompt, k.name) } else { self.t().die_name_prompt.to_string() };
                    self.ui.push(Btn { x: ox - half, y: oy - half, w: 2.0 * half, h: foot - oy + half, id: BtnId::Menu(crate::tree::Item::Die(k.d)), label, on: false });
                }
            }
            if k.name.is_empty() {
                continue;
            }
            let tw = self.meas.width(BOLD, px, &k.name);
            let (bx, by, bw, bh) = (x - tw / 2.0 - px * 0.5, y - px * 1.5, tw + px, px * 1.55);
            if in_hand.as_ref().is_some_and(|poly| [(bx, by), (bx + bw, by), (bx, by + bh), (bx + bw, by + bh), (x, by + bh / 2.0)].iter().any(|c| point_in_poly(c.0, c.1, poly))) {
                continue;
            }
            rrect(bx, by, bw, bh, bh * 0.3);
            host::fill(ground(0.82));
            host::font(BOLD | self.dir(&k.name), px);
            host::text(&k.name, x - tw / 2.0, y - px * 0.42, ink(0.95));
            self.ui.push(Btn { x: bx, y: by, w: bw, h: bh, id: BtnId::SpaceDie(ki), label: k.name.clone(), on: false });
        }

        // -- what this is, and the sheet in hand: where it leads, and what leads to it
        let u = self.t();
        let rtl = self.rtl();
        let margin = (w * 0.045).clamp(14.0, 56.0);
        {
            let title = format!("{} · 3D", u.overview);
            let ty = margin + 22.0;
            let tw = self.meas.width(BOLD, 24.0, &title);
            host::font(BOLD | self.dir(&title), 24.0);
            host::text(&title, if rtl { w - margin - tw } else { margin }, ty, ink(0.95));
        }
        if let Some(fo) = sp.focus {
            let l = sp.leaves[fo];
            let small = w < 560.0;
            let room = (w - 2.0 * margin).min(if small { 1000.0 } else { 560.0 });
            let (px, pad, gap) = (13.0, 9.0, 6.0);
            let row = px * 2.2 + gap;
            let mut y = margin + 40.0;
            let die = sp.knots.iter().find(|k| k.d == l.d).map(|k| k.name.clone()).unwrap_or_default();
            let sheet_name = match &self.store.dice[l.d].faces[l.f].title {
                t if !t.is_empty() => t.clone(),
                _ => u.sheet_n.replace("{}", &(l.f + 1).to_string()),
            };
            let head = if die.is_empty() { sheet_name } else { format!("{die} · {sheet_name}") };
            self.chip(margin, y, &head, true, Some(BtnId::SpaceOpen), BOLD, px, pad);
            y += row;
            let most = if small { 3 } else { 7 };
            let lay = |app: &mut App, y: &mut f64, lead: &str, chips: Vec<(String, BtnId)>| {
                if chips.is_empty() {
                    return;
                }
                let mut x = margin;
                if !lead.is_empty() {
                    let lw = app.meas.width(ITAL, px, lead);
                    host::font(ITAL | app.dir(lead), px);
                    host::text(lead, if rtl { w - x - lw } else { x }, *y + px * 1.44, ink(0.8));
                    x += lw + gap + 2.0;
                }
                let more = chips.len().saturating_sub(most);
                for (label, id) in chips.into_iter().take(most) {
                    let cw = app.chip_w(&label, 0, px, pad);
                    if x + cw > margin + room && x > margin {
                        x = margin;
                        *y += row;
                    }
                    app.chip(x, *y, &label, false, Some(id), 0, px, pad);
                    x += cw + gap;
                }
                if more > 0 {
                    let label = format!("+{more}");
                    host::font(0, px);
                    let lw = app.meas.width(0, px, &label);
                    host::text(&label, if rtl { w - x - lw } else { x }, *y + px * 1.44, ink(0.8));
                }
                *y += row;
            };
            let mut seen_names: HashSet<String> = HashSet::new();
            let out: Vec<(String, BtnId)> = sp
                .strands
                .iter()
                .enumerate()
                .filter(|(_, s)| s.a == fo && s.b != fo)
                .filter(|(_, s)| seen_names.insert(format!("{}{}{}", s.embed, if self.index.shared_by(&s.name).is_empty() { 0 } else { s.b }, s.name)))
                .map(|(si, s)| (if s.embed { format!("![[{}]]", s.name) } else { format!("[[{}]]", s.name) }, BtnId::SpaceGo(si, false)))
                .collect();
            lay(self, &mut y, "", out);
            seen_names.clear();
            let back: Vec<(String, BtnId)> = sp
                .strands
                .iter()
                .enumerate()
                .filter(|(_, s)| s.b == fo && s.a != fo && !s.from.is_empty())
                .filter(|(_, s)| seen_names.insert(s.from.clone()))
                .map(|(si, s)| (s.from.clone(), BtnId::SpaceGo(si, true)))
                .collect();
            lay(self, &mut y, u.linked_from, back);
        }
        // -- the whole room again, in the corner beside the way out of it
        {
            let (px, pad) = (14.0, 11.0);
            let bw = self.chip_w("3D", BOLD, px, pad).max(self.chip_w("2D", BOLD, px, pad));
            let hh = px * 2.2;
            let y = h - self.bar_h - hh - 12.0;
            let x = w - margin - bw - hh - 8.0;
            let bx = if rtl { w - x - hh } else { x };
            rrect(bx, y, hh, hh, hh * 0.28);
            host::fill(ground(0.95));
            host::stroke(ink(0.35), 1.0);
            // (four corners: all of it in the window)
            host::begin();
            let (a, b, e) = (hh * 0.3, hh * 0.7, hh * 0.14);
            for (px, py, sx, sy) in [(a, a, 1.0, 1.0), (b, a, -1.0, 1.0), (b, b, -1.0, -1.0), (a, b, 1.0, -1.0)] {
                host::move_to(bx + px + sx * e, y + py);
                host::line_to(bx + px, y + py);
                host::line_to(bx + px, y + py + sy * e);
            }
            host::stroke(ink(0.9), 1.5);
            self.ui.push(Btn { x: bx, y, w: hh, h: hh, id: BtnId::SpaceHome, label: u.overview.to_string(), on: false });
            // -- and beside it: the die that is shown, whole and in the middle
            let x = x - hh - 8.0;
            let bx = if rtl { w - x - hh } else { x };
            rrect(bx, y, hh, hh, hh * 0.28);
            host::fill(ground(0.95));
            host::stroke(ink(0.35), 1.0);
            // (a die, seen from a corner)
            let (mx, my, r) = (bx + hh / 2.0, y + hh / 2.0, hh * 0.27);
            let at = |i: usize| { let a = PI / 3.0 * i as f64 - FRAC_PI_2; (mx + r * a.cos(), my + r * a.sin()) };
            host::begin();
            host::move_to(at(0).0, at(0).1);
            for i in 1..6 {
                host::line_to(at(i).0, at(i).1);
            }
            host::line_to(at(0).0, at(0).1);
            for i in [1, 3, 5] {
                host::move_to(mx, my);
                host::line_to(at(i).0, at(i).1);
            }
            host::stroke(ink(0.9), 1.5);
            self.ui.push(Btn { x: bx, y, w: hh, h: hh, id: BtnId::SpaceShown, label: u.the_die.to_string(), on: false });
        }
        // -- what the room is turned about just now: a point in the middle of that die
        if let Some((_, p)) = sp.about.filter(|_| matches!(sp.hold, Hold::Orbit { moved: true, .. }) || sp.spin != (0.0, 0.0)) {
            if let Some((x, y, _)) = eye.spot(p) {
                host::begin();
                host::circle(x, y, 3.0);
                host::fill(ink(0.55));
                host::begin();
                host::circle(x, y, 8.0);
                host::stroke(ink(0.3), 1.2);
            }
        }
        self.space_button(true);

        if busy || (waiting && paint == 0) || (waiting && !moving) {
            host::frame();
        }
        self.space = Some(sp);
    }

    /// The way into the room and out of it: in the corner of the overview.
    pub fn space_button(&mut self, on: bool) {
        let margin = (self.w * 0.045).clamp(14.0, 56.0);
        let (px, pad) = (14.0, 11.0);
        // (it says where it leads)
        let says = if on { "2D" } else { "3D" };
        let bw = self.chip_w("3D", BOLD, px, pad).max(self.chip_w("2D", BOLD, px, pad));
        let y = self.h - self.bar_h - px * 2.2 - 12.0;
        host::xf_id();
        self.chip(self.w - margin - bw, y, says, false, Some(BtnId::Space), BOLD, px, pad);
        // the threads out of sight, or back: beside it - and in the room, beside the whole room again
        let side = px * 2.2;
        // (the tree, or pictures: where the room has the whole of it, and the die that is shown)
        let x = self.w - margin - bw - (side + 8.0) * if on { 3.0 } else { 2.0 };
        if !on {
            self.tree_button(x + side + 8.0, y, side);
        }
        // (a window that has no room for words has these two under the three dots)
        if !self.compact {
            let beside = if self.threads_button(x, y, side) { side + 8.0 } else { 0.0 };
            self.whole_button(x - beside, y, side);
        }
    }

    /// What a test wants to know of the room.
    pub fn space_probe(&self) -> String {
        let Some(sp) = &self.space else { return "null".to_string() };
        let c = &sp.cam;
        let leaves: Vec<String> = sp
            .seen_leaves
            .iter()
            .map(|(i, poly, front)| {
                let n = poly.len().max(1) as f64;
                let (x, y) = poly.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0 / n, a.1 + p.1 / n));
                // (a finger takes hold of a thread from further off than the pointer does)
                let clear = Self::space_pick(sp, x, y, if self.fingers { 16.0 } else { 7.0 }) == Over::Leaf(*i);
                format!("[{},{},{:.1},{:.1},{},{},{}]", sp.leaves[*i].d, sp.leaves[*i].f, x, y, *front as u8, sp.leaves[*i].empty as u8, clear as u8)
            })
            .collect();
        let strands: Vec<String> = sp
            .seen_strands
            .iter()
            .map(|(si, pts)| {
                let s = &sp.strands[*si];
                let m = pts[pts.len() / 2];
                let clear = Self::space_pick(sp, m.0, m.1, 7.0) == Over::Strand(*si);
                format!("[{},{:.1},{:.1},{},{},{},{},{},{}]", si, m.0, m.1, sp.leaves[s.a].d, sp.leaves[s.a].f, sp.leaves[s.b].d, sp.leaves[s.b].f, s.embed as u8, clear as u8)
            })
            .collect();
        format!(
            "{{\"yaw\":{:.4},\"pitch\":{:.4},\"r\":{:.4},\"t\":[{:.4},{:.4},{:.4}],\"flying\":{},\"busy\":{},\"focus\":{},\"dice\":{},\"sheets\":{},\"threads\":{},\"pieces\":{},\"blank\":{},\"old\":{},\"tagged\":[{}],\"about\":{},\"chosen\":{},\"seen\":[{}],\"lines\":[{}]}}",
            c.yaw,
            c.pitch,
            c.r,
            c.t.x,
            c.t.y,
            c.t.z,
            sp.flight.is_some(),
            sp.flight.is_some() || sp.spin != (0.0, 0.0) || sp.zoom.is_some(),
            sp.focus.map(|i| format!("[{},{}]", sp.leaves[i].d, sp.leaves[i].f)).unwrap_or("null".to_string()),
            sp.knots.len(),
            sp.leaves.iter().filter(|l| !l.empty).count(),
            sp.strands.len(),
            sp.pieces,
            sp.blank,
            sp.old,
            sp.tagged.iter().map(|t| format!("[{},{},{:.1}]", t.0, t.1, t.2)).collect::<Vec<_>>().join(","),
            // (the die the room was last turned about by hand, and where its middle is in the window)
            sp.about
                .and_then(|(ki, p)| {
                    let (f, cx, cy) = self.space_lens();
                    let at = Eye::of(c, f, cx, cy).spot(p).map(|s| (s.0, s.1)).unwrap_or((-1.0, -1.0));
                    sp.knots.get(ki).map(|k| format!("[{},{:.2},{:.2}]", k.d, at.0, at.1))
                })
                .unwrap_or("null".to_string()),
            sp.chosen.map(|d| d.to_string()).unwrap_or("null".to_string()),
            leaves.join(","),
            strands.join(",")
        )
    }
}

/// The picture of a sheet, laid onto the sheet as the camera sees it. A canvas can
/// turn, stretch and shear a picture, but a sheet seen at an angle is none of
/// these: its far side is shorter. So the picture is laid down in pieces, each
/// sheared as well as it can be, and cut into four wherever that would still be
/// off by more than `fine` pixels.
fn lay_picture(eye: &Eye, l: &Leaf, id: u32, la: &Aff, view: (f64, f64), fine: f64, count: &mut u32) {
    let (x0, y0, x1, y1) = sheet();
    let inv = la.inv();
    let mut todo = vec![(x0, y0, x1, y1, 0u8)];
    while let Some((a0, b0, a1, b1, depth)) = todo.pop() {
        let (am, bm) = ((a0 + a1) * 0.5, (b0 + b1) * 0.5);
        let q = [eye.see(l.point(a0, b0)), eye.see(l.point(a1, b0)), eye.see(l.point(a0, b1)), eye.see(l.point(a1, b1)), eye.see(l.point(am, bm))];
        let behind = q.iter().filter(|p| p.z < eye.near).count();
        let split = |todo: &mut Vec<(f64, f64, f64, f64, u8)>| {
            todo.push((a0, b0, am, bm, depth + 1));
            todo.push((am, b0, a1, bm, depth + 1));
            todo.push((a0, bm, am, b1, depth + 1));
            todo.push((am, bm, a1, b1, depth + 1));
        };
        if behind == 5 {
            continue;
        }
        if behind > 0 {
            if depth < 6 {
                split(&mut todo);
            }
            continue;
        }
        let s = [eye.flat(q[0]), eye.flat(q[1]), eye.flat(q[2]), eye.flat(q[3]), eye.flat(q[4])];
        let (lo_x, hi_x) = (s[0].0.min(s[1].0).min(s[2].0).min(s[3].0), s[0].0.max(s[1].0).max(s[2].0).max(s[3].0));
        let (lo_y, hi_y) = (s[0].1.min(s[1].1).min(s[2].1).min(s[3].1), s[0].1.max(s[1].1).max(s[2].1).max(s[3].1));
        if hi_x < 0.0 || lo_x > view.0 || hi_y < 0.0 || lo_y > view.1 {
            continue;
        }
        let (da, db) = (a1 - a0, b1 - b0);
        let ex = (((s[1].0 - s[0].0) + (s[3].0 - s[2].0)) * 0.5 / da, ((s[1].1 - s[0].1) + (s[3].1 - s[2].1)) * 0.5 / da);
        let ey = (((s[2].0 - s[0].0) + (s[3].0 - s[1].0)) * 0.5 / db, ((s[2].1 - s[0].1) + (s[3].1 - s[1].1)) * 0.5 / db);
        let m = Aff { a: ex.0, b: ex.1, c: ey.0, d: ey.1, e: s[4].0 - ex.0 * am - ey.0 * bm, f: s[4].1 - ex.1 * am - ey.1 * bm };
        let mut err: f64 = 0.0;
        for (i, (a, b)) in [(a0, b0), (a1, b0), (a0, b1), (a1, b1)].into_iter().enumerate() {
            let p = m.apply(a, b);
            err = err.max((p.0 - s[i].0).hypot(p.1 - s[i].1));
        }
        if err > fine && depth < 6 && *count < 2500 {
            split(&mut todo);
            continue;
        }
        let (kx, ky) = (ex.0.hypot(ex.1).max(1e-9), ey.0.hypot(ey.1).max(1e-9));
        let (px, py) = (0.75 / kx, 0.75 / ky);
        host::save();
        host::xf(&m);
        host::begin();
        host::rect(a0 - px, b0 - py, da + 2.0 * px, db + 2.0 * py);
        host::clip();
        host::layer_draw(id, &m.after(&inv));
        host::restore();
        *count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_camera_sees_what_it_looks_at_in_the_middle() {
        let cam = Cam { t: v3(1.0, 2.0, 3.0), yaw: 0.7, pitch: -0.4, r: 5.0 };
        let eye = Eye::of(&cam, 900.0, 400.0, 300.0);
        let (x, y, z) = eye.spot(cam.t).unwrap();
        assert!((x - 400.0).abs() < 1e-9 && (y - 300.0).abs() < 1e-9 && (z - 5.0).abs() < 1e-9);
        // right is right and up is up, from wherever it looks
        let r = eye.spot(cam.t + cam.right()).unwrap();
        let u = eye.spot(cam.t + cam.up()).unwrap();
        assert!(r.0 > x && (r.1 - y).abs() < 1e-9 && u.1 < y && (u.0 - x).abs() < 1e-9);
        // and what lies behind it is not seen
        assert!(eye.spot(cam.t + cam.back() * 6.0).is_none());
    }

    #[test]
    fn every_sheet_is_upright_when_the_camera_stands_before_it() {
        for f in 0..6 {
            let n = FN[f];
            let pitch = n.y.asin();
            let yaw = if n.y.abs() > 0.9 { 0.0 } else { n.x.atan2(n.z) };
            let cam = Cam { t: v3(0.0, 0.0, 0.0), yaw, pitch, r: 3.0 };
            assert!((cam.back() - n).len() < 1e-9, "sheet {f}: the camera is not before it");
            assert!((cam.right() - FU[f]).len() < 1e-9, "sheet {f}: its right is not the window's");
            assert!((cam.up() + FV[f]).len() < 1e-9, "sheet {f}: its top is not up");
        }
    }

    #[test]
    fn a_flight_begins_and_ends_where_it_should_and_turns_the_short_way() {
        let from = Cam { t: v3(0.0, 0.0, 0.0), yaw: 3.0, pitch: 0.0, r: 2.0 };
        let to = Cam { t: v3(4.0, 0.0, 0.0), yaw: 3.0 + wrap(-3.0 - 3.0), pitch: 0.5, r: 1.0 };
        let fl = Flight { from, to, t0: 100.0, dur: 1000.0, lift: 1.5 };
        let (begin, _) = fl.at(100.0);
        assert!((begin.t - from.t).len() < 1e-9 && (begin.r - 2.0).abs() < 1e-9 && begin.yaw == from.yaw);
        let (end, done) = fl.at(1100.0);
        assert!(done && (end.t - to.t).len() < 1e-9 && (end.r - 1.0).abs() < 1e-9);
        // from 3 to -3 radians is a short step across the back, not nearly a whole turn
        assert!((to.yaw - from.yaw).abs() < 0.3);
        // half way it has drawn back
        assert!(fl.at(600.0).0.r > 2.0);
    }

    #[test]
    fn a_sheet_hides_what_lies_behind_it_and_nothing_else() {
        let l = Leaf { d: 0, f: 0, c: v3(0.0, 0.0, 0.5), u: v3(0.5, 0.0, 0.0), v: v3(0.0, -0.3, 0.0), n: v3(0.0, 0.0, 1.0), s: 1.0, empty: false };
        let eye = v3(0.0, 0.0, 5.0);
        assert!(l.hides(eye, v3(0.1, 0.1, -1.0)));
        assert!(!l.hides(eye, v3(0.1, 0.1, 1.0)), "in front of it");
        assert!(!l.hides(eye, v3(2.0, 0.0, -1.0)), "beside it");
        assert!(!l.hides(eye, l.c + l.n * 0.004), "on it");
    }

    #[test]
    fn no_die_hangs_inside_another() {
        // a die hangs this far from the die of its sheet, and all that hangs from it in turn stays within `reach`
        let far = EDGE * 2f64.sqrt();
        let reach = far / (1.0 - KID);
        // ... clear of the corner of the die it hangs from
        assert!(far - KID * reach > (0.5 + GAP) * 2f64.sqrt());
        // ... and of what hangs from the other sheets: no two hang less than a sixth of a turn apart
        for a in 0..6 {
            for b in 0..a {
                assert!(hang(a).unit().dot(hang(b).unit()) <= 0.5 + 1e-9, "sheets {a} and {b}");
            }
        }
        assert!(far > 2.0 * KID * reach);
    }
}
