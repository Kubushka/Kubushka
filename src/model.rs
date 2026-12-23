//! What the notebook is made of: dice, their six sheets of paper, the text
//! blocks and ink strokes on them - and the index that knows how they link.

use crate::geom::*;
use crate::json::{self, J};
use crate::mark::{self, LinkKind};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

/// A number no text has had before - not in this notebook, and not in one that was
/// loaded or brought back before it. What is worked out from a text (how it is laid
/// out, what it links to) is kept against it.
pub fn fresh() -> u32 {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// What the notes link to and are called, kept from one index to the next: by note,
/// with the number its text had.
pub type Scans = HashMap<u32, (u32, Rc<mark::Scan>)>;

pub const NONE: u32 = u32::MAX;
/// In the place of a die (see `Store::place`): one die down its column, not into a well.
pub const BENEATH: u8 = 6;

/// A piece of text, written somewhere on a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub id: u32,
    pub x: f64,
    pub y: f64,
    /// Width at which the text wraps, in paper units.
    pub w: f64,
    /// Size of the letters (one em), in paper units.
    pub size: f64,
    pub text: String,
    /// The number of its text (see `fresh`); layouts are cached against it.
    pub rev: u32,
}

/// A line of ink. Points are whole numbers of `q` paper units away from (ox, oy);
/// the third number is the pressure of the pen (128 = the nominal width `w`).
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub id: u32,
    /// The sketch this stroke belongs to, or 0.
    pub g: u32,
    pub ox: f64,
    pub oy: f64,
    pub q: f64,
    pub w: f64,
    pub pts: Vec<[i32; 3]>,
    /// Its colour: 0 the ink of its sheet, 1 to 5 red, blue, green, orange, violet;
    /// and 8 more for a marker - broad, and the paper shows through.
    pub c: u8,
    /// An arrow that holds on: the notes it leads from and to (0: a line like any
    /// other). Its points are worked out from where those notes are.
    pub a: u32,
    pub b: u32,
}

impl Stroke {
    /// A number for the line as it is drawn: the same line, the same number.
    pub fn key(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut eat = |v: u64| h = (h ^ v).wrapping_mul(0x100000001b3);
        for v in [self.ox, self.oy, self.q, self.w] {
            eat((v * 1e6).round() as i64 as u64);
        }
        eat(self.c as u64);
        for p in &self.pts {
            for v in p {
                eat(*v as u64);
            }
        }
        h
    }
}

/// The line of an arrow from one note to another (each: left, top, width, height):
/// from edge to edge along the line between their middles, with a head at its end.
/// Notes that touch have no arrow between them.
pub fn arrow_points(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64), w: f64) -> Vec<(f64, f64, f64)> {
    let (ca, cb) = ((a.0 + a.2 / 2.0, a.1 + a.3 / 2.0), (b.0 + b.2 / 2.0, b.1 + b.3 / 2.0));
    let (dx, dy) = (cb.0 - ca.0, cb.1 - ca.1);
    let len = dx.hypot(dy);
    if len < 1e-9 {
        return Vec::new();
    }
    let (ux, uy) = (dx / len, dy / len);
    let gap = w * 2.5;
    // how far from the middle of a box its edge is, going this way
    let reach = |r: (f64, f64, f64, f64)| {
        let (hw, hh) = (r.2 / 2.0 + gap, r.3 / 2.0 + gap);
        (if ux.abs() > 1e-12 { hw / ux.abs() } else { f64::INFINITY }).min(if uy.abs() > 1e-12 { hh / uy.abs() } else { f64::INFINITY })
    };
    let (ra, rb) = (reach(a), reach(b));
    let run = len - ra - rb;
    if run < w * 4.0 {
        return Vec::new();
    }
    let p = (ca.0 + ux * ra, ca.1 + uy * ra);
    let q = (cb.0 - ux * rb, cb.1 - uy * rb);
    let head = (w * 5.5).min(run * 0.45);
    let barb = |side: f64| (q.0 - ux * head + side * uy * head * 0.5, q.1 - uy * head - side * ux * head * 0.5);
    let (b1, b2) = (barb(1.0), barb(-1.0));
    vec![(p.0, p.1, 1.0), (q.0, q.1, 1.0), (b1.0, b1.1, 1.0), (q.0, q.1, 1.0), (b2.0, b2.1, 1.0)]
}

impl Stroke {
    /// Build a stroke from points (x, y, pressure 0..2) in paper units.
    pub fn from_points(id: u32, pts: &[(f64, f64, f64)], w: f64) -> Stroke {
        let (ox, oy) = pts.first().map(|p| (p.0, p.1)).unwrap_or((0.0, 0.0));
        let q = w / 8.0;
        let mut out: Vec<[i32; 3]> = Vec::with_capacity(pts.len());
        for p in pts {
            let n = [
                ((p.0 - ox) / q).round() as i32,
                ((p.1 - oy) / q).round() as i32,
                (p.2 * 128.0).round().clamp(8.0, 255.0) as i32,
            ];
            if out.last().map(|l| l[0] == n[0] && l[1] == n[1]).unwrap_or(false) {
                continue;
            }
            out.push(n);
        }
        Stroke { id, g: 0, ox, oy, q, w, pts: out, c: 0, a: 0, b: 0 }
    }
    pub fn pt(&self, i: usize) -> (f64, f64) {
        (self.ox + self.pts[i][0] as f64 * self.q, self.oy + self.pts[i][1] as f64 * self.q)
    }
    /// Bounding box (x0, y0, x1, y1) in paper units.
    pub fn bbox(&self) -> (f64, f64, f64, f64) {
        let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        for p in &self.pts {
            x0 = x0.min(p[0]);
            y0 = y0.min(p[1]);
            x1 = x1.max(p[0]);
            y1 = y1.max(p[1]);
        }
        if self.pts.is_empty() {
            return (self.ox, self.oy, self.ox, self.oy);
        }
        let h = self.w * 0.5;
        (
            self.ox + x0 as f64 * self.q - h,
            self.oy + y0 as f64 * self.q - h,
            self.ox + x1 as f64 * self.q + h,
            self.oy + y1 as f64 * self.q + h,
        )
    }
    /// Distance from a point to the stroke, in paper units.
    pub fn dist(&self, x: f64, y: f64) -> f64 {
        let mut best = f64::INFINITY;
        if self.pts.len() == 1 {
            let (px, py) = self.pt(0);
            return ((px - x).powi(2) + (py - y).powi(2)).sqrt();
        }
        for i in 1..self.pts.len() {
            let (ax, ay) = self.pt(i - 1);
            let (bx, by) = self.pt(i);
            best = best.min(dist_seg(x, y, ax, ay, bx, by));
        }
        best
    }
}

/// What is known of a sheet besides what stands on it: when it was first written on
/// and when last changed (seconds since 1970; 0: not known), and by whom ("": not said).
#[derive(Default, Clone, Debug, PartialEq)]
pub struct Meta {
    pub created: f64,
    pub modified: f64,
    pub creator: String,
    pub modifier: String,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub struct Face {
    pub blocks: Vec<Block>,
    pub strokes: Vec<Stroke>,
    /// The tags given to the sheet itself: words, with blanks between them.
    pub tags: String,
    /// The title the sheet was given, or nothing.
    pub title: String,
    pub meta: Meta,
}

impl Face {
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty() && self.strokes.is_empty() && self.tags.is_empty() && self.title.is_empty()
    }

    /// A number that is another one whenever something on the sheet may have changed:
    /// quickly worked out, and now and then another one for nothing.
    fn glance(&self) -> u64 {
        let mut h = text_key(&self.tags) ^ text_key(&self.title).rotate_left(17);
        let mut eat = |v: u64| h = (h ^ v).wrapping_mul(0x100000001b3);
        for b in &self.blocks {
            for v in [b.id as u64, b.rev as u64, b.text.len() as u64, b.x.to_bits(), b.y.to_bits(), b.w.to_bits(), b.size.to_bits()] {
                eat(v);
            }
        }
        for s in &self.strokes {
            for v in [s.id as u64, s.g as u64, s.pts.len() as u64, s.ox.to_bits(), s.oy.to_bits(), s.q.to_bits(), s.w.to_bits(), s.c as u64, s.a as u64, s.b as u64] {
                eat(v);
            }
        }
        h
    }

    /// A number for what the sheet holds: the same for as long as nothing on it has changed.
    fn content(&self) -> u64 {
        let mut h = text_key(&self.tags) ^ text_key(&self.title).rotate_left(17);
        let mut eat = |v: u64| h = (h ^ v).wrapping_mul(0x100000001b3);
        // (a note nothing is written in yet - the paper was only clicked - is no change)
        for b in self.blocks.iter().filter(|b| !b.text.trim().is_empty()) {
            for v in [b.id as u64, text_key(&b.text), b.x.to_bits(), b.y.to_bits(), b.w.to_bits(), b.size.to_bits()] {
                eat(v);
            }
        }
        for s in &self.strokes {
            // (an arrow that holds on to two notes runs where they lie: its points are not its own)
            for v in [s.id as u64, s.g as u64, s.c as u64, s.a as u64, s.b as u64, if s.a != 0 { 0 } else { s.key() }] {
                eat(v);
            }
        }
        h
    }
}

#[derive(Clone, Debug)]
pub struct Die {
    /// The die whose pip this die lives in, and which pip.
    pub parent: Option<(usize, usize)>,
    /// How the die lies in its pip.
    pub rot: Quat,
    pub kids: [u32; SLOTS],
    /// A column of dice: the die this one lies beneath, and the die that lies beneath this
    /// one - as large as it, in the same well (`parent` is the same for all of a column,
    /// and `kids` of that die names the topmost).
    pub above: u32,
    pub below: u32,
    pub faces: [Face; 6],
    /// The name the die was given, or nothing: then it is called after what is on it.
    pub name: String,
    /// What is out of sight (see `Store::hide`): sheet by sheet, where it belongs.
    pub aside: Option<Box<[Face; 6]>>,
}

impl Die {
    fn new(parent: Option<(usize, usize)>, rot: Quat) -> Die {
        Die { parent, rot, kids: [NONE; SLOTS], above: NONE, below: NONE, faces: Default::default(), name: String::new(), aside: None }
    }
    pub fn is_empty(&self) -> bool {
        self.faces.iter().all(|f| f.is_empty())
    }
    /// Empty and without a name, and nothing of it put out of sight either.
    pub fn bare(&self) -> bool {
        self.is_empty() && self.name.is_empty() && self.aside.is_none()
    }
    /// Empty, and nothing known of its sheets either.
    fn void(&self) -> bool {
        self.faces.iter().all(|f| f.is_empty() && f.meta == Meta::default())
    }
}

/// A named group of strokes: a drawing that can be linked to, transcluded, and link onward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sketch {
    pub name: String,
    pub links: Vec<String>,
}

/// The camera as it is written to disk (sizes relative to the window).
#[derive(Clone, Copy, Debug)]
pub struct CamState {
    pub base: usize,
    pub q: Quat,
    pub k: f64,
    pub tx: f64,
    pub ty: f64,
}

/// The notebook as it was at one moment, for undo (see `Store::snapshot`).
pub struct Snap {
    next: u32,
    /// The six sheets of every die (None: an empty die).
    dice: Vec<Option<Rc<[Face; 6]>>>,
    sketches: Rc<BTreeMap<u32, Sketch>>,
    /// The names the dice had been given.
    names: Rc<Vec<String>>,
    /// What was out of sight then, die by die - and whether the notebook hid how it works.
    aside: Rc<Vec<Option<Box<[Face; 6]>>>>,
    plain: bool,
    /// How the dice lay in each other and beneath each other, and how each was turned -
    /// and the die the levels were counted from, with its level.
    shape: Rc<Vec<Lie>>,
    origin: (usize, i32),
}

/// A place for a die: right above another in its column, right beneath it, or under a sheet -
/// in the well of that sheet, or at the foot of the column that lies there already.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lay {
    Above(usize),
    Beneath(usize),
    On(usize, usize),
}

/// Where a die lies: the well it is in, the dice of its own wells, the die above it and
/// the one beneath - and how it is turned.
type Lie = (Option<(usize, usize)>, [u32; SLOTS], u32, u32, Quat);

/// The tag of what belongs to how a notebook works - its program, its explanations:
/// a note that carries it, or a whole sheet, goes out of sight with them (see `Store::hide`).
pub const WORKINGS: &str = "workings";

/// A number for a text: the same text, the same number.
pub fn text_key(text: &str) -> u64 {
    text.bytes().fold(0xcbf29ce484222325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

pub struct Store {
    pub dice: Vec<Die>,
    pub sketches: BTreeMap<u32, Sketch>,
    pub next: u32,
    /// Counts every change, for caches.
    pub epoch: u32,
    /// Counts changes of content, for saving.
    pub rev: u32,
    /// The program's own source files, by path. They are part of the page, not of the data.
    pub sources: Vec<(String, String)>,
    /// The language this notebook was told to speak ("" = whatever the reader's browser prefers).
    pub lang: String,
    /// Cards learnt by heart, by note and question: the day each is next due, the
    /// days since it was last shown, and how easy it is (in thousandths).
    pub cards: BTreeMap<String, [i32; 3]>,
    /// The notes last gone to, the latest first.
    pub recent: Vec<u32>,
    /// A copy made for readers: it is looked at, not written in.
    pub ro: bool,
    /// How the notebook works - its first notes, its source, what is tagged so - is out of sight.
    pub plain: bool,
    /// The threads between the notes are not drawn: a way of looking at the notebook, kept with it.
    pub unthreaded: bool,
    /// Told apart from every other notebook that was ever held here.
    pub born: u32,
    /// The notebook's name for links from other notebooks (`[[@name]]`): given once, and kept
    /// whatever the file is called and wherever it lies. Empty until it is given - by the
    /// launcher or the app, or at the first saving.
    pub book: String,
    /// Where the notebooks lie that this one links into: their names for links, and what their files were
    /// called when the launcher or the app last told of them. So a link into another notebook can be
    /// followed where nobody tells of a folder - in a browser alone: the file beside this one is opened.
    pub beside: BTreeMap<String, String>,
    /// The die the levels are counted from, and its level: the die a notebook began with
    /// is level 0. The dice in the middle of its sheets are level 1, those in theirs
    /// level 2 - and the die it lies in is level -1. (A die that is moved to another
    /// level is the one they are counted from, after: the others stay on theirs.)
    pub origin: usize,
    pub origin_level: i32,
    /// The sheets as they were last looked at (see `stamp`), die by die: two numbers each.
    seen: Vec<[(u64, u64); 6]>,
}

impl Default for Store {
    fn default() -> Self {
        Store::new()
    }
}

impl Store {
    pub fn new() -> Store {
        Store {
            dice: vec![Die::new(None, Quat::I)],
            sketches: BTreeMap::new(),
            next: 1,
            epoch: fresh(),
            rev: 0,
            sources: Vec::new(),
            lang: String::new(),
            cards: BTreeMap::new(),
            recent: Vec::new(),
            ro: false,
            plain: false,
            unthreaded: false,
            born: fresh(),
            book: String::new(),
            beside: BTreeMap::new(),
            origin: 0,
            origin_level: 0,
            seen: Vec::new(),
        }
    }
    pub fn id(&mut self) -> u32 {
        let i = self.next;
        self.next += 1;
        i
    }
    /// Call after every change of content.
    pub fn touch(&mut self) {
        self.epoch = fresh();
        self.rev += 1;
    }

    /// Take the sheets as they are now for what was last looked at: whatever has
    /// changed on them up to here is nobody's change.
    pub fn settle(&mut self) {
        self.seen = self.dice.iter().map(|d| std::array::from_fn(|f| (d.faces[f].glance(), d.faces[f].content()))).collect();
    }

    /// Write on every sheet that has changed since it was last looked at when that was
    /// and who did it - and on one that had nothing on it, when it was begun and by
    /// whom. A sheet wiped clean is a new sheet. How many sheets were written on.
    pub fn stamp(&mut self, now: f64, who: &str) -> usize {
        let void = Face::default();
        let void = (void.glance(), void.content());
        self.seen.resize(self.dice.len(), [void; 6]);
        // (what is shown of it - to the minute - is another thing now: lists are made anew)
        let mut shown = false;
        let mut n = 0;
        for (di, d) in self.dice.iter_mut().enumerate() {
            for f in 0..6 {
                let face = &mut d.faces[f];
                let g = face.glance();
                if g == self.seen[di][f].0 {
                    continue;
                }
                let was = std::mem::replace(&mut self.seen[di][f], (g, face.content()));
                if was.1 == self.seen[di][f].1 {
                    continue;
                }
                n += 1;
                if face.is_empty() {
                    // (unless something of it is only out of sight)
                    if d.aside.as_ref().is_none_or(|a| a[f].is_empty()) {
                        face.meta = Meta::default();
                        shown = true;
                    }
                    continue;
                }
                if was.1 == void.1 && face.meta.created == 0.0 {
                    face.meta.created = now;
                    face.meta.creator = who.to_string();
                    shown = true;
                }
                shown |= face.meta.modifier != who || (face.meta.modified / 60.0).floor() != (now / 60.0).floor();
                face.meta.modified = now;
                face.meta.modifier = who.to_string();
            }
        }
        if shown {
            self.epoch = fresh();
        }
        n
    }

    /// Put how the notebook works out of sight: the notes that are its own (`notes`: the
    /// numbers of their texts) with their ink (`ink`), every note tagged `#workings`, and
    /// all that lies on a sheet tagged so. They stay in the notebook, each where it
    /// belongs, and what they hold of program goes on running. How many notes went.
    pub fn hide(&mut self, notes: &std::collections::HashSet<u64>, ink: &std::collections::HashSet<u64>) -> usize {
        let mut n = 0;
        for d in &mut self.dice {
            for f in 0..6 {
                let face = &mut d.faces[f];
                let all = face.tags.split_whitespace().any(|t| t.trim_start_matches('#').eq_ignore_ascii_case(WORKINGS));
                let (gone, stay): (Vec<Block>, Vec<Block>) = std::mem::take(&mut face.blocks)
                    .into_iter()
                    .partition(|b| all || notes.contains(&text_key(&b.text)) || (b.text.contains('#') && crate::query::carries_tag(&b.text, WORKINGS)));
                face.blocks = stay;
                // (an arrow that holds on to a note goes with it)
                let ids: Vec<u32> = gone.iter().map(|b| b.id).collect();
                let (ink_gone, ink_stay): (Vec<Stroke>, Vec<Stroke>) =
                    std::mem::take(&mut face.strokes).into_iter().partition(|s| all || if s.a != 0 { ids.contains(&s.a) || ids.contains(&s.b) } else { ink.contains(&s.key()) });
                face.strokes = ink_stay;
                if gone.is_empty() && ink_gone.is_empty() {
                    continue;
                }
                n += gone.len();
                let aside = d.aside.get_or_insert_with(Default::default);
                aside[f].blocks.extend(gone);
                aside[f].strokes.extend(ink_gone);
            }
        }
        self.plain = true;
        self.epoch = fresh();
        // (what went out of sight was changed by nobody)
        self.settle();
        n
    }

    /// Bring back what was put out of sight, each thing to its sheet.
    pub fn show(&mut self) -> usize {
        let mut n = 0;
        for d in &mut self.dice {
            if let Some(aside) = d.aside.take() {
                for (f, a) in aside.into_iter().enumerate() {
                    n += a.blocks.len();
                    d.faces[f].blocks.extend(a.blocks);
                    d.faces[f].strokes.extend(a.strokes);
                }
            }
        }
        self.plain = false;
        self.epoch = fresh();
        self.settle();
        n
    }

    /// Is this die out of sight? While how the notebook works is put away, a die that
    /// holds nothing else - on its own sheets and in every die within it - is put
    /// away with it: its well is closed. Nothing is to be seen in it, nobody can go
    /// in, and so nothing can be written where what is hidden would come back to.
    pub fn closed(&self, d: usize) -> bool {
        if !self.plain || self.dice[d].parent.is_none() {
            return false;
        }
        // (a well is closed as a whole: the die in it, and those beneath that one)
        let mut hides = false;
        let mut todo = self.column(d);
        while let Some(i) = todo.pop() {
            let die = &self.dice[i];
            if !die.is_empty() {
                return false;
            }
            hides |= die.aside.as_ref().is_some_and(|a| a.iter().any(|f| !f.is_empty()));
            todo.extend(self.inner(i));
        }
        hides
    }

    /// The outermost die around `d` (or `d` itself) that is out of sight - and where
    /// its closed well is: the die it lies in, and the sheet.
    pub fn closed_around(&self, d: usize) -> Option<(usize, usize)> {
        let mut out = None;
        let mut i = d;
        loop {
            let Some((p, slot)) = self.dice[i].parent else { return out };
            if self.closed(i) {
                out = Some((p, slot_face(slot).0));
            }
            i = p;
        }
    }

    /// How many notes are out of sight.
    pub fn aside_count(&self) -> usize {
        self.dice.iter().filter_map(|d| d.aside.as_ref()).flat_map(|a| a.iter()).map(|f| f.blocks.len()).sum()
    }

    /// Every note there is: those on the sheets, and those out of sight.
    pub fn all_blocks(&self) -> impl Iterator<Item = &Block> {
        self.dice.iter().flat_map(|d| d.faces.iter().chain(d.aside.iter().flat_map(|a| a.iter()))).flat_map(|f| f.blocks.iter())
    }
    /// Do two notebooks hold the same notes, drawings and dice? (However the dice are
    /// turned; and numbers that went through a file and back may differ by a hair.)
    pub fn same_notes(&self, o: &Store) -> bool {
        let near = |a: f64, b: f64| (a - b).abs() < 1e-4;
        let face = |a: &Face, b: &Face| {
            a.tags == b.tags
                && a.title == b.title
                && a.blocks.len() == b.blocks.len()
                && a.strokes.len() == b.strokes.len()
                && a.blocks.iter().zip(&b.blocks).all(|(x, y)| x.id == y.id && x.text == y.text && near(x.x, y.x) && near(x.y, y.y) && near(x.w, y.w) && near(x.size, y.size))
                // (an arrow that holds on to two notes runs where they lie: it is the same arrow if they are the same notes)
                && a.strokes.iter().zip(&b.strokes).all(|(x, y)| x.id == y.id && x.g == y.g && x.a == y.a && x.b == y.b && near(x.w, y.w) && (x.a != 0 || x.pts == y.pts && near(x.ox, y.ox) && near(x.oy, y.oy) && near(x.q, y.q)))
        };
        self.dice.len() == o.dice.len()
            && self.sketches == o.sketches
            && self.dice.iter().zip(&o.dice).all(|(a, b)| a.parent == b.parent && a.name == b.name && a.kids == b.kids && a.above == b.above && a.below == b.below && a.faces.iter().zip(&b.faces).all(|(x, y)| face(x, y)))
    }
    /// Where a die lies, told from the first die of the notebook: how many dice up
    /// from it, and from there down through which wells - and (`BENEATH`) down which columns.
    pub fn place(&self, d: usize) -> (usize, Vec<u8>) {
        let mut chain = vec![0usize];
        while let Some((p, _)) = self.dice[chain[chain.len() - 1]].parent {
            chain.push(p);
        }
        let (mut down, mut at) = (Vec::new(), d);
        loop {
            if let Some(k) = chain.iter().position(|c| *c == at) {
                down.reverse();
                return (k, down);
            }
            if let Some(a) = self.above(at) {
                down.push(BENEATH);
                at = a;
                continue;
            }
            match self.dice[at].parent {
                Some((p, s)) => {
                    down.push(s as u8);
                    at = p;
                }
                None => return (chain.len() - 1, Vec::new()),
            }
        }
    }
    /// The die at a place (see `place`): made, with the dice on the way to it, if it is not there.
    pub fn die_at(&mut self, place: &(usize, Vec<u8>)) -> usize {
        let mut d = 0;
        for _ in 0..place.0 {
            d = self.ensure_parent(d, Quat::I);
        }
        for s in &place.1 {
            d = if *s == BENEATH { self.ensure_below(d) } else { self.ensure_child(d, (*s as usize).min(SLOTS - 1)) };
        }
        d
    }

    /// Hold what another state of this notebook holds - its notes, drawings and
    /// tags, die by die. (Dice are never taken away, only emptied; and what was
    /// learnt by heart stays learnt.)
    pub fn take_on(&mut self, o: &Store) {
        let mut held = vec![false; self.dice.len()];
        for d in 0..o.dice.len() {
            let me = self.die_at(&o.place(d));
            if held.len() < self.dice.len() {
                held.resize(self.dice.len(), false);
            }
            held[me] = true;
            if self.dice[me].faces != o.dice[d].faces {
                self.dice[me].faces = o.dice[d].faces.clone();
            }
            self.dice[me].name = o.dice[d].name.clone();
        }
        for (d, h) in held.iter().enumerate() {
            if !h && !self.dice[d].is_empty() {
                self.dice[d].faces = Default::default();
            }
            if !h {
                self.dice[d].name.clear();
            }
        }
        self.sketches = o.sketches.clone();
        self.next = self.next.max(o.next);
        self.touch();
    }

    /// The die `d` and all that lies in it, as a notebook of its own.
    pub fn subtree(&self, d: usize) -> Store {
        let mut out = Store::new();
        out.lang = self.lang.clone();
        out.next = self.next;
        out.ro = self.ro;
        let mut todo = vec![(d, 0usize)];
        while let Some((from, to)) = todo.pop() {
            out.dice[to].faces = self.dice[from].faces.clone();
            out.dice[to].name = self.dice[from].name.clone();
            for s in 0..SLOTS {
                if let Some(k) = self.kid(from, s) {
                    let n = out.ensure_child(to, s);
                    out.dice[n].rot = self.dice[k].rot;
                    todo.push((k, n));
                    // (and the dice beneath the one in the well)
                    let (mut k, mut n) = (k, n);
                    while let Some(b) = self.below(k) {
                        let nb = out.ensure_below(n);
                        out.dice[nb].rot = self.dice[b].rot;
                        todo.push((b, nb));
                        (k, n) = (b, nb);
                    }
                }
            }
        }
        for die in &out.dice {
            for f in &die.faces {
                for s in f.strokes.iter().filter(|s| s.g != 0) {
                    if let Some(k) = self.sketches.get(&s.g) {
                        out.sketches.insert(s.g, k.clone());
                    }
                }
                for b in &f.blocks {
                    let key = format!("{}:", b.id);
                    for (k, v) in self.cards.range(key.clone()..).take_while(|c| c.0.starts_with(&key)) {
                        out.cards.insert(k.clone(), *v);
                    }
                }
            }
        }
        out
    }

    /// Take in what another copy of this notebook holds, note by note. With `base` -
    /// the state both copies come from - a note changed in one copy only is taken as
    /// it was changed, and one deleted in one copy only goes; a note changed in both
    /// is kept twice, the other copy's tagged #conflict. Without a base nothing is
    /// deleted, and whatever differs is kept twice.
    /// Says how many notes were added, changed, taken away, and kept twice.
    pub fn merge(&mut self, base: Option<&Store>, theirs: &Store) -> [usize; 4] {
        // (the name for links the file has is the name it keeps: links into it are written with that one. Given
        // to the file meanwhile - by the launcher, for a link - it is this notebook's from now on, whatever
        // it took itself to be called)
        if !theirs.book.is_empty() {
            self.book = theirs.book.clone();
        }
        for (id, file) in &theirs.beside {
            self.beside.entry(id.clone()).or_insert_with(|| file.clone());
        }
        type Place = (usize, Vec<u8>);
        fn notes(s: &Store) -> BTreeMap<u32, (Place, usize, Block)> {
            let mut m = BTreeMap::new();
            for d in 0..s.dice.len() {
                let p = s.place(d);
                for (f, face) in s.dice[d].faces.iter().enumerate() {
                    for b in &face.blocks {
                        m.insert(b.id, (p.clone(), f, b.clone()));
                    }
                }
            }
            m
        }
        fn lines(s: &Store) -> BTreeMap<u32, (Place, usize, Stroke)> {
            let mut m = BTreeMap::new();
            for d in 0..s.dice.len() {
                let p = s.place(d);
                for (f, face) in s.dice[d].faces.iter().enumerate() {
                    for k in &face.strokes {
                        m.insert(k.id, (p.clone(), f, k.clone()));
                    }
                }
            }
            m
        }
        let near = |a: f64, b: f64| (a - b).abs() < 1e-4 * a.abs().max(b.abs()).max(1e-9);
        let same = |a: &(Place, usize, Block), b: &(Place, usize, Block)| {
            a.0 == b.0 && a.1 == b.1 && a.2.text == b.2.text && near(a.2.x, b.2.x) && near(a.2.y, b.2.y) && near(a.2.w, b.2.w) && near(a.2.size, b.2.size)
        };
        self.next = self.next.max(theirs.next);
        let (mine, there, was) = (notes(self), notes(theirs), base.map(notes));
        let (my_lines, their_lines, old_lines) = (lines(self), lines(theirs), base.map(lines));
        let mut n = [0usize; 4];
        // (the notes that came in, and which of them have a number of this copy now)
        let came: std::cell::RefCell<Vec<(u32, u32)>> = Default::default();
        // 0: with its own number; 1: with a new one; 2: with a new one, beside mine and tagged
        let put = |me: &mut Store, at: &(Place, usize, Block), how: u8| {
            let d = me.die_at(&at.0);
            let mut b = at.2.clone();
            b.rev = fresh();
            if how > 0 {
                b.id = me.id();
            }
            if how == 2 {
                b.text = format!("{}\n#conflict", b.text.trim_end());
                b.x += b.size;
                b.y += b.size;
            }
            // (what was taken in before is not taken in again)
            if how > 0 && me.dice[d].faces[at.1].blocks.iter().any(|x| x.text == b.text) {
                return 0;
            }
            came.borrow_mut().push((if how == 1 { at.2.id } else { b.id }, b.id));
            me.dice[d].faces[at.1].blocks.push(b);
            1
        };
        let drop = |me: &mut Store, at: &(Place, usize, Block)| {
            let d = me.die_at(&at.0);
            me.dice[d].faces[at.1].blocks.retain(|b| b.id != at.2.id);
        };
        for (id, t) in &there {
            let old = was.as_ref().and_then(|w| w.get(id));
            match (mine.get(id), old) {
                // gone here: it stays away, unless the other copy has gone on writing it
                (None, Some(o)) => {
                    if !same(t, o) {
                        n[0] += put(self, t, 0);
                    }
                }
                (None, None) => {
                    n[0] += put(self, t, if my_lines.contains_key(id) || self.sketches.contains_key(id) { 1 } else { 0 });
                }
                (Some(m), _) if same(m, t) => {}
                (Some(m), Some(o)) => {
                    if same(t, o) {
                        // (changed here only)
                    } else if same(m, o) {
                        drop(self, m);
                        n[1] += put(self, t, 0);
                    } else {
                        n[3] += put(self, t, 2);
                    }
                }
                // two notes written since the copies parted, that happen to bear one number
                (Some(_), None) if was.is_some() => {
                    n[0] += put(self, t, 1);
                }
                (Some(_), None) => {
                    n[3] += put(self, t, 2);
                }
            }
        }
        if let Some(w) = &was {
            for (id, m) in &mine {
                if !there.contains_key(id) && w.get(id).is_some_and(|o| same(m, o)) {
                    drop(self, m);
                    n[2] += 1;
                }
            }
        }
        // a link that leads to a note by its number, `[[^b12|Name]]`, goes on leading to that note
        let came = came.into_inner();
        let moved: Vec<(u32, u32)> = came.iter().filter(|c| c.0 != c.1).copied().collect();
        for &(_, id) in came.iter().filter(|_| !moved.is_empty()) {
            let Some(text) = self.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).find(|b| b.id == id).map(|b| b.text.clone()).filter(|t| t.contains("^b")) else { continue };
            let mut now = text.clone();
            for &(old, new) in &moved {
                if let Some((t, _)) = crate::mark::relink(&now, &format!("^b{old}"), &format!("^b{new}")) {
                    now = t;
                }
            }
            if now != text {
                if let Some(b) = self.dice.iter_mut().flat_map(|d| d.faces.iter_mut()).flat_map(|f| f.blocks.iter_mut()).find(|b| b.id == id) {
                    (b.text, b.rev) = (now, fresh());
                }
            }
        }
        // drawings: lines are not changed, only drawn and rubbed out
        let mut groups: BTreeMap<u32, u32> = BTreeMap::new();
        for (id, t) in &their_lines {
            if my_lines.contains_key(id) || old_lines.as_ref().is_some_and(|o| o.contains_key(id)) {
                continue;
            }
            let mut k = t.2.clone();
            if mine.contains_key(id) {
                k.id = self.id();
            }
            if k.g != 0 {
                // (a drawing of the other copy that bears the number of another drawing here)
                let known = base.is_some_and(|b| b.sketches.contains_key(&k.g)) || !my_lines.values().any(|l| l.2.g == k.g);
                if !known {
                    k.g = match groups.get(&k.g) {
                        Some(g) => *g,
                        None => {
                            let g = self.id();
                            groups.insert(t.2.g, g);
                            g
                        }
                    };
                }
                if let Some(sk) = theirs.sketches.get(&t.2.g) {
                    let mine = self.sketches.entry(k.g).or_insert_with(|| sk.clone());
                    if mine.name.is_empty() {
                        mine.name = sk.name.clone();
                    }
                    for l in &sk.links {
                        if !mine.links.contains(l) {
                            mine.links.push(l.clone());
                        }
                    }
                }
            }
            let d = self.die_at(&t.0);
            self.dice[d].faces[t.1].strokes.push(k);
            n[0] += 1;
        }
        if let Some(o) = &old_lines {
            for (id, m) in &my_lines {
                if !their_lines.contains_key(id) && o.contains_key(id) {
                    let d = self.die_at(&m.0);
                    self.dice[d].faces[m.1].strokes.retain(|s| s.id != *id);
                    n[2] += 1;
                }
            }
        }
        // the tags of sheets: the other copy's, where this one has not given its own
        for d in 0..theirs.dice.len() {
            let p = theirs.place(d);
            for f in 0..6 {
                let tags = &theirs.dice[d].faces[f].tags;
                if tags.is_empty() {
                    continue;
                }
                let before = base.map(|b| (0..b.dice.len()).find(|x| b.place(*x) == p).map(|x| b.dice[x].faces[f].tags.clone()).unwrap_or_default());
                let me = self.die_at(&p);
                let own = &mut self.dice[me].faces[f].tags;
                if own.is_empty() || before.as_ref().is_some_and(|b| b == own) {
                    *own = tags.clone();
                }
            }
        }
        // the titles of sheets and the names of dice: in the same way
        for d in 0..theirs.dice.len() {
            let p = theirs.place(d);
            let before = base.and_then(|b| (0..b.dice.len()).find(|x| b.place(*x) == p).map(|x| &b.dice[x]));
            let named = !theirs.dice[d].name.is_empty() || theirs.dice[d].faces.iter().any(|f| !f.title.is_empty());
            if !named {
                continue;
            }
            let me = self.die_at(&p);
            let take = |own: &mut String, new: &String, was: Option<&String>| {
                if !new.is_empty() && (own.is_empty() || base.is_some() && own.as_str() == was.map(|w| w.as_str()).unwrap_or("")) {
                    *own = new.clone();
                }
            };
            take(&mut self.dice[me].name, &theirs.dice[d].name, before.map(|b| &b.name));
            for f in 0..6 {
                take(&mut self.dice[me].faces[f].title, &theirs.dice[d].faces[f].title, before.map(|b| &b.faces[f].title));
            }
        }
        // what is known of the sheets: begun when either copy says it was begun first,
        // and changed when either says it was changed last
        for d in 0..theirs.dice.len() {
            let p = theirs.place(d);
            for f in 0..6 {
                let t = &theirs.dice[d].faces[f].meta;
                if *t == Meta::default() {
                    continue;
                }
                let Some(me) = (0..self.dice.len()).find(|x| self.place(*x) == p) else { continue };
                let face = &mut self.dice[me].faces[f];
                if face.is_empty() {
                    continue;
                }
                if t.modified > face.meta.modified {
                    face.meta.modified = t.modified;
                    face.meta.modifier = t.modifier.clone();
                }
                if t.created > 0.0 && (face.meta.created == 0.0 || t.created < face.meta.created) {
                    face.meta.created = t.created;
                    face.meta.creator = t.creator.clone();
                }
            }
        }
        // what was learnt by heart: of each card, the schedule that reaches further
        for (k, v) in &theirs.cards {
            let e = self.cards.entry(k.clone()).or_insert(*v);
            if v[0] > e[0] {
                *e = *v;
            }
        }
        self.touch();
        n
    }

    pub fn kid(&self, d: usize, slot: usize) -> Option<usize> {
        let k = self.dice[d].kids[slot];
        (k != NONE).then_some(k as usize)
    }
    /// The die this one lies beneath, in a column of dice.
    pub fn above(&self, d: usize) -> Option<usize> {
        let a = self.dice[d].above;
        (a != NONE).then_some(a as usize)
    }
    /// The die that lies beneath this one.
    pub fn below(&self, d: usize) -> Option<usize> {
        let b = self.dice[d].below;
        (b != NONE).then_some(b as usize)
    }
    /// How many dice lie above this one in its column.
    pub fn rank(&self, mut d: usize) -> usize {
        let mut n = 0;
        while let Some(a) = self.above(d) {
            d = a;
            n += 1;
            if n > self.dice.len() {
                break;
            }
        }
        n
    }
    /// The topmost die of the column this one is in: the one that lies in the well.
    pub fn top(&self, mut d: usize) -> usize {
        for _ in 0..self.dice.len() {
            match self.above(d) {
                Some(a) => d = a,
                None => break,
            }
        }
        d
    }
    /// The dice of the column this one is in, from the top down.
    pub fn column(&self, d: usize) -> Vec<usize> {
        let mut v = vec![self.top(d)];
        while let Some(b) = self.below(v[v.len() - 1]) {
            if v.len() > self.dice.len() {
                break;
            }
            v.push(b);
        }
        v
    }
    /// The dice that lie in the wells of this one: one to a sheet, and those beneath them.
    pub fn inner(&self, d: usize) -> Vec<usize> {
        (0..SLOTS).filter_map(|s| self.kid(d, s)).flat_map(|k| self.column(k)).collect()
    }
    /// The die beneath `d`, as large as it. If there is none yet, there is now. (A
    /// column lies under a sheet: the outermost die of all has a die around it first.)
    pub fn ensure_below(&mut self, d: usize) -> usize {
        if let Some(b) = self.below(d) {
            return b;
        }
        if self.dice[d].parent.is_none() {
            let rot = self.dice[d].rot;
            self.ensure_parent(d, rot);
        }
        let k = self.dice.len();
        let mut die = Die::new(self.dice[d].parent, self.dice[d].rot);
        die.above = d as u32;
        self.dice.push(die);
        self.dice[d].below = k as u32;
        k
    }
    pub fn ensure_child(&mut self, d: usize, slot: usize) -> usize {
        if let Some(k) = self.kid(d, slot) {
            return k;
        }
        let k = self.dice.len();
        self.dice.push(Die::new(Some((d, slot)), default_rot(slot)));
        self.dice[d].kids[slot] = k as u32;
        k
    }
    /// The die around `d`. If there is none yet, the world grows by one: `d` turns out
    /// to have been lying in the single pip of a bigger die all along.
    /// How many dice a die lies in. (The dice of a column lie in the same.)
    pub fn depth(&self, mut d: usize) -> i32 {
        let mut n = 0;
        for _ in 0..self.dice.len() {
            match self.dice.get(d).and_then(|x| x.parent) {
                Some((p, _)) => {
                    d = p;
                    n += 1;
                }
                None => break,
            }
        }
        n
    }
    /// The level of a die: 0 for the die the notebook began with and for all that are as
    /// large as it, one more with every step inwards, one less with every step outwards.
    pub fn level(&self, d: usize) -> i32 {
        self.depth(d) - self.depth(self.origin.min(self.dice.len().saturating_sub(1))) + self.origin_level
    }

    /// Take a die out of where it lies - with all that lies in it. The dice of its column
    /// close ranks: the one beneath it comes to lie where it lay.
    fn unlink(&mut self, d: usize) {
        let (a, b) = (self.dice[d].above, self.dice[d].below);
        if a != NONE {
            self.dice[a as usize].below = b;
        } else if let Some((p, slot)) = self.dice[d].parent {
            self.dice[p].kids[slot] = b;
        }
        if b != NONE {
            self.dice[b as usize].above = a;
        }
        (self.dice[d].above, self.dice[d].below) = (NONE, NONE);
    }
    /// Lay a die that lies nowhere directly beneath the die `t`: what lay beneath that one
    /// lies beneath this one now.
    fn lay_beneath(&mut self, d: usize, t: usize) {
        let b = self.dice[t].below;
        self.dice[d].parent = self.dice[t].parent;
        (self.dice[d].above, self.dice[d].below) = (t as u32, b);
        self.dice[t].below = d as u32;
        if b != NONE {
            self.dice[b as usize].above = d as u32;
        }
        self.dice[d].rot = self.dice[t].rot;
    }
    /// Lay a die that lies nowhere directly above the die `t`: it takes the place of that one.
    fn lay_above(&mut self, d: usize, t: usize) {
        let (a, parent) = (self.dice[t].above, self.dice[t].parent);
        (self.dice[d].parent, self.dice[d].above, self.dice[d].below, self.dice[d].rot) = (parent, a, t as u32, self.dice[t].rot);
        self.dice[t].above = d as u32;
        if a != NONE {
            self.dice[a as usize].below = d as u32;
        } else if let Some((p, slot)) = parent {
            self.dice[p].kids[slot] = d as u32;
        }
    }
    /// Lay a die that lies nowhere into a well: as the die of that well - or, where there
    /// is one already, beneath that one. Nothing is ever laid over a die. (But one with nothing
    /// in it is none: it comes to be under every sheet that is looked at, and nobody is to land on it.)
    fn lay_in(&mut self, d: usize, p: usize, slot: usize) {
        match self.kid(p, slot) {
            Some(t) if self.hollow(t) => self.lay_above(d, t),
            Some(t) => self.lay_beneath(d, t),
            None => {
                self.dice[p].kids[slot] = d as u32;
                self.dice[d].parent = Some((p, slot));
                self.dice[d].rot = default_rot(slot);
            }
        }
    }
    /// Move a die one level out, with all that lies in it: out of the die it lies in, to
    /// lie beneath that die - as large as it. (The outermost die lies in none: one comes
    /// to be around it first.)
    pub fn move_out(&mut self, d: usize) {
        let level = self.level(d);
        let rot = self.dice[d].rot;
        let p = self.ensure_parent(d, rot);
        if self.dice[p].parent.is_none() {
            let rot = self.dice[p].rot;
            self.ensure_parent(p, rot);
        }
        self.unlink(d);
        self.lay_beneath(d, p);
        (self.origin, self.origin_level) = (d, level - 1);
        self.touch();
    }
    /// Move a die one level in, with all that lies in it: into the die it lies beneath,
    /// under the sheet `f` of that die - and where it lies beneath none, a die comes to be
    /// where it lay, as it lay, and it goes into that one.
    pub fn move_in(&mut self, d: usize, f: usize) {
        let level = self.level(d);
        let slot = slot_of(f.min(5), 0);
        match self.above(d) {
            Some(a) => {
                self.unlink(d);
                self.lay_in(d, a, slot);
            }
            None => {
                // (the new die takes its place: in the well, at the head of its column)
                let k = self.dice.len();
                let mut die = Die::new(self.dice[d].parent, self.dice[d].rot);
                die.below = self.dice[d].below;
                self.dice.push(die);
                if let Some((p, s)) = self.dice[d].parent {
                    self.dice[p].kids[s] = k as u32;
                }
                if self.dice[k].below != NONE {
                    let b = self.dice[k].below as usize;
                    self.dice[b].above = k as u32;
                }
                self.dice[d].below = NONE;
                self.dice[d].parent = None;
                self.lay_in(d, k, slot);
            }
        }
        (self.origin, self.origin_level) = (d, level + 1);
        self.touch();
    }
    /// The last die there is something in, of the column under a sheet.
    fn foot(&self, p: usize, f: usize) -> Option<usize> {
        self.kid(p, slot_of(f, 0)).and_then(|k| self.column(k).into_iter().rev().find(|c| !self.hollow(*c)))
    }
    /// Can the die `d` be laid there? Not into itself or into what lies in it, and not where it lies anyway.
    pub fn can_lay(&self, d: usize, to: Lay) -> bool {
        let (Lay::Above(t) | Lay::Beneath(t) | Lay::On(t, _)) = to;
        if d >= self.dice.len() || t >= self.dice.len() || t == d || self.is_ancestor(d, t) || self.dice[d].parent.is_none() {
            return false;
        }
        match to {
            Lay::Above(t) => self.below(d) != Some(t),
            Lay::Beneath(t) => self.above(d) != Some(t),
            Lay::On(p, f) => f < 6 && self.foot(p, f) != Some(d) && !(self.hollow(d) && self.dice[d].parent == Some((p, slot_of(f, 0)))),
        }
    }
    /// Lay a die elsewhere, with all that lies in it. The dice of the column it leaves close
    /// ranks, those of the one it comes to make room; no other die changes its level.
    pub fn lay(&mut self, d: usize, to: Lay) -> bool {
        if !self.can_lay(d, to) {
            return false;
        }
        self.put(d, to);
        true
    }
    fn put(&mut self, d: usize, to: Lay) {
        let (Lay::Above(t) | Lay::Beneath(t) | Lay::On(t, _)) = to;
        // (a column lies under a sheet: the outermost die of all has a die around it first)
        if !matches!(to, Lay::On(..)) && self.dice[t].parent.is_none() {
            let rot = self.dice[t].rot;
            self.ensure_parent(t, rot);
        }
        // (the levels are counted from a die that stays where it is)
        (self.origin_level, self.origin) = (self.level(t), t);
        self.unlink(d);
        match to {
            Lay::Beneath(t) => self.lay_beneath(d, t),
            Lay::On(p, f) => match self.foot(p, f) {
                Some(foot) => self.lay_beneath(d, foot),
                None => self.lay_in(d, p, slot_of(f, 0)),
            },
            Lay::Above(t) => self.lay_above(d, t),
        }
        self.touch();
    }
    /// A die that was not there, at a place.
    pub fn new_die(&mut self, to: Lay) -> usize {
        let d = self.dice.len();
        self.dice.push(Die::new(None, Quat::I));
        self.put(d, to);
        d
    }
    /// The first sheet of a die with nothing on it, and the first with no die under it.
    pub fn free_sheet(&self, d: usize) -> Option<usize> {
        self.dice.get(d).and_then(|x| (0..6).find(|&f| x.faces[f].is_empty() && x.aside.as_ref().is_none_or(|a| a[f].is_empty())))
    }
    pub fn free_well(&self, d: usize) -> usize {
        (0..6).find(|&f| self.kid(d, slot_of(f, 0)).is_none_or(|k| self.column(k).iter().all(|c| self.hollow(*c)))).unwrap_or(0)
    }
    /// Nothing in this die, and nothing in what lies in it.
    pub fn hollow(&self, d: usize) -> bool {
        self.dice[d].bare() && self.inner(d).into_iter().all(|k| self.hollow(k))
    }
    /// How many notes and drawn lines a die holds, with all that lies in it.
    pub fn holds(&self, d: usize) -> usize {
        let count = |f: &Face| f.blocks.len() + f.strokes.len();
        let die = &self.dice[d];
        die.faces.iter().map(count).sum::<usize>() + die.aside.iter().flat_map(|a| a.iter()).map(count).sum::<usize>() + self.inner(d).into_iter().map(|k| self.holds(k)).sum::<usize>()
    }
    /// Can a die be taken away? Not the last there is something on.
    pub fn can_remove(&self, d: usize) -> bool {
        d < self.dice.len() && self.dice[d].parent.is_some() && (0..self.dice.len()).any(|i| i != d && !self.is_ancestor(d, i) && !self.dice[i].bare())
    }
    /// Take a die away, with all that lies in it. (Dice are never taken out of the list, only
    /// emptied: it goes to the foot of its column, or - where an empty die lies there - into
    /// that one. Empty dice are not shown, and not saved.)
    pub fn remove(&mut self, d: usize) -> bool {
        if !self.can_remove(d) {
            return false;
        }
        let mates: Vec<usize> = self.column(d).into_iter().filter(|c| *c != d).collect();
        let stays = mates.first().copied().or(self.dice[d].parent.map(|p| p.0)).unwrap_or(0);
        (self.origin_level, self.origin) = (self.level(stays), stays);
        let mut todo = vec![d];
        while let Some(k) = todo.pop() {
            todo.extend(self.inner(k));
            let die = &mut self.dice[k];
            die.faces = Default::default();
            die.name.clear();
            die.aside = None;
        }
        if let Some(foot) = mates.last().copied() {
            self.unlink(d);
            if self.hollow(foot) {
                let mut host = foot;
                while let Some(k) = self.kid(host, 0) {
                    host = k;
                }
                self.lay_in(d, host, 0);
            } else {
                self.lay_beneath(d, foot);
            }
        }
        self.touch();
        true
    }
    /// Can two sheets change places? Not a sheet with one that lies under it.
    pub fn can_swap(&self, a: (usize, usize), b: (usize, usize)) -> bool {
        let under = |x: (usize, usize), d: usize| self.kid(x.0, slot_of(x.1, 0)).is_some_and(|k| self.column(k).iter().any(|c| *c == d || self.is_ancestor(*c, d)));
        a != b && a.0 < self.dice.len() && b.0 < self.dice.len() && a.1 < 6 && b.1 < 6 && !under(a, b.0) && !under(b, a.0)
    }
    /// Two sheets change places: with their titles and tags, and with the dice that lie under them.
    pub fn swap_sheets(&mut self, a: (usize, usize), b: (usize, usize)) -> bool {
        if !self.can_swap(a, b) {
            return false;
        }
        (self.origin_level, self.origin) = (self.level(a.0), a.0);
        let (fa, fb) = (std::mem::take(&mut self.dice[a.0].faces[a.1]), std::mem::take(&mut self.dice[b.0].faces[b.1]));
        self.dice[a.0].faces[a.1] = fb;
        self.dice[b.0].faces[b.1] = fa;
        // (and what is out of sight on them)
        let mut hidden = |x: (usize, usize)| self.dice[x.0].aside.as_mut().map(|s| std::mem::take(&mut s[x.1])).unwrap_or_default();
        let (ha, hb) = (hidden(a), hidden(b));
        for (x, h) in [(a, hb), (b, ha)] {
            if !h.is_empty() {
                self.dice[x.0].aside.get_or_insert_with(Default::default)[x.1] = h;
            }
        }
        for x in [a.0, b.0] {
            if self.dice[x].aside.as_ref().is_some_and(|s| s.iter().all(|f| f.is_empty())) {
                self.dice[x].aside = None;
            }
        }
        let (sa, sb) = (slot_of(a.1, 0), slot_of(b.1, 0));
        let (ka, kb) = (self.dice[a.0].kids[sa], self.dice[b.0].kids[sb]);
        for (k, at, slot) in [(ka, b.0, sb), (kb, a.0, sa)] {
            self.dice[at].kids[slot] = k;
            if k != NONE {
                for c in self.column(k as usize) {
                    self.dice[c].parent = Some((at, slot));
                }
            }
        }
        self.touch();
        true
    }
    pub fn ensure_parent(&mut self, d: usize, rot: Quat) -> usize {
        if let Some((p, _)) = self.dice[d].parent {
            return p;
        }
        let p = self.dice.len();
        self.dice.push(Die::new(None, Quat::I));
        self.dice[p].kids[0] = d as u32;
        self.dice[d].parent = Some((p, 0));
        self.dice[d].rot = rot;
        self.epoch = fresh();
        p
    }
    /// The transform from `d`'s own space into its parent's space.
    pub fn up(&self, d: usize) -> Sim {
        match self.dice[d].parent {
            Some((_, slot)) => match self.rank(d) {
                0 => child_sim(slot, &self.dice[d].rot),
                n => column_sim(slot, &self.dice[d].rot, n),
            },
            None => Sim::I,
        }
    }
    pub fn is_ancestor(&self, a: usize, mut d: usize) -> bool {
        while let Some((p, _)) = self.dice[d].parent {
            if p == a {
                return true;
            }
            d = p;
        }
        false
    }
    fn chain(&self, mut d: usize) -> Vec<usize> {
        let mut v = vec![d];
        while let Some((p, _)) = self.dice[d].parent {
            v.push(p);
            d = p;
        }
        v
    }
    fn to_ancestor(&self, mut d: usize, anc: usize) -> Sim {
        let mut s = Sim::I;
        while d != anc {
            s = self.up(d).mul(&s);
            d = self.dice[d].parent.map(|p| p.0).unwrap_or(anc);
        }
        s
    }
    /// The transform from the space of die `from` into the space of die `to`.
    pub fn rel(&self, from: usize, to: usize) -> Sim {
        if from == to {
            return Sim::I;
        }
        let (a, b) = (self.chain(from), self.chain(to));
        let lca = a.iter().copied().find(|d| b.contains(d)).unwrap_or(*a.last().unwrap());
        self.to_ancestor(to, lca).inv().mul(&self.to_ancestor(from, lca))
    }
    /// The die and the sheet a note lies on.
    pub fn find_block(&self, id: u32) -> Option<(usize, usize)> {
        self.dice.iter().enumerate().find_map(|(d, die)| die.faces.iter().position(|f| f.blocks.iter().any(|b| b.id == id)).map(|f| (d, f)))
    }

    pub fn block_at(&self, d: usize, f: usize, id: u32) -> Option<usize> {
        self.dice.get(d)?.faces[f].blocks.iter().position(|b| b.id == id)
    }
    pub fn block(&self, d: usize, f: usize, id: u32) -> Option<&Block> {
        self.dice.get(d)?.faces[f].blocks.iter().find(|b| b.id == id)
    }
    pub fn block_mut(&mut self, d: usize, f: usize, id: u32) -> Option<&mut Block> {
        self.dice.get_mut(d)?.faces[f].blocks.iter_mut().find(|b| b.id == id)
    }
    /// Replace the text of a block. Returns false when nothing changed.
    pub fn set_text(&mut self, d: usize, f: usize, id: u32, text: &str) -> bool {
        match self.block_mut(d, f, id) {
            Some(b) if b.text != text => {
                b.text = text.to_string();
                b.rev = fresh();
                self.touch();
                true
            }
            _ => false,
        }
    }
    pub fn add_block(&mut self, d: usize, f: usize, x: f64, y: f64, w: f64, size: f64, text: &str) -> u32 {
        let id = self.id();
        self.dice[d].faces[f].blocks.push(Block { id, x, y, w, size, text: text.to_string(), rev: fresh() });
        self.touch();
        id
    }
    /// Bounding box of a sketch (all strokes of group `g` on a face).
    pub fn sketch_bbox(&self, d: usize, f: usize, g: u32) -> Option<(f64, f64, f64, f64)> {
        let mut bb: Option<(f64, f64, f64, f64)> = None;
        for s in self.dice.get(d)?.faces[f].strokes.iter().filter(|s| s.g == g) {
            let b = s.bbox();
            bb = Some(match bb {
                None => b,
                Some(a) => (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
            });
        }
        bb
    }
    pub fn source(&self, name: &str) -> Option<usize> {
        let path = split_range(name).0.strip_prefix("$:/")?;
        self.sources.iter().position(|(p, _)| p.eq_ignore_ascii_case(path))
    }

    // ------------------------------------------------------------ writing

    fn face_json(f: &Face, out: &mut String) {
        let known = f.meta != Meta::default();
        if f.is_empty() && !known {
            out.push('0');
            return;
        }
        out.push('{');
        if known {
            // when it was begun and last changed (whole seconds), and by whom
            out.push_str("\"m\":[");
            json::num(f.meta.created.floor(), out);
            out.push(',');
            json::num(f.meta.modified.floor(), out);
            out.push(',');
            json::esc(&f.meta.creator, out);
            out.push(',');
            json::esc(&f.meta.modifier, out);
            out.push_str("],");
        }
        if !f.tags.is_empty() {
            out.push_str("\"t\":");
            json::esc(&f.tags, out);
            out.push(',');
        }
        if !f.title.is_empty() {
            out.push_str("\"n\":");
            json::esc(&f.title, out);
            out.push(',');
        }
        out.push_str("\"b\":[");
        for (i, b) in f.blocks.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('[');
            json::num(b.id as f64, out);
            for v in [b.x, b.y, b.w, b.size] {
                out.push(',');
                json::num(v, out);
            }
            out.push(',');
            json::esc(&b.text, out);
            out.push(']');
        }
        out.push_str("],\"s\":[");
        for (i, s) in f.strokes.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('[');
            json::num(s.id as f64, out);
            for v in [s.g as f64, s.ox, s.oy, s.q, s.w] {
                out.push(',');
                json::num(v, out);
            }
            out.push_str(",[");
            for (k, p) in s.pts.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                json::num(p[0] as f64, out);
                out.push(',');
                json::num(p[1] as f64, out);
                out.push(',');
                json::num(p[2] as f64, out);
            }
            out.push(']');
            if s.c != 0 || s.a != 0 {
                out.push(',');
                json::num(s.c as f64, out);
            }
            if s.a != 0 {
                out.push(',');
                json::num(s.a as f64, out);
                out.push(',');
                json::num(s.b as f64, out);
            }
            out.push(']');
        }
        out.push_str("]}");
    }

    fn face_from(j: &J) -> Face {
        let m = j.get("m");
        let meta = Meta { created: m.at(0).num(), modified: m.at(1).num(), creator: m.at(2).str().to_string(), modifier: m.at(3).str().to_string() };
        let mut f = Face { tags: j.get("t").str().to_string(), title: j.get("n").str().to_string(), meta, ..Face::default() };
        for b in j.get("b").arr() {
            // (a note with nothing in it is no note: one was kept when a notebook was saved
            // with the caret in a note just begun, and it would lie there for good, unseen)
            if b.at(5).str().trim().is_empty() {
                continue;
            }
            f.blocks.push(Block {
                id: b.at(0).int(),
                x: b.at(1).num(),
                y: b.at(2).num(),
                w: b.at(3).num(),
                size: b.at(4).num().max(1e-12),
                text: b.at(5).str().to_string(),
                rev: fresh(),
            });
        }
        for s in j.get("s").arr() {
            let flat = s.at(6).arr();
            let mut pts = Vec::with_capacity(flat.len() / 3);
            for c in flat.chunks_exact(3) {
                pts.push([c[0].num() as i32, c[1].num() as i32, c[2].num() as i32]);
            }
            f.strokes.push(Stroke {
                id: s.at(0).int(),
                g: s.at(1).int(),
                ox: s.at(2).num(),
                oy: s.at(3).num(),
                q: s.at(4).num().max(1e-15),
                w: s.at(5).num().max(1e-15),
                pts,
                c: s.at(7).num() as u8,
                a: s.at(8).num() as u32,
                b: s.at(9).num() as u32,
            });
        }
        f
    }

    fn sketches_json(&self, out: &mut String) {
        out.push('[');
        for (i, (g, s)) in self.sketches.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            out.push('[');
            json::num(*g as f64, out);
            out.push(',');
            json::esc(&s.name, out);
            out.push_str(",[");
            for (k, l) in s.links.iter().enumerate() {
                if k > 0 {
                    out.push(',');
                }
                json::esc(l, out);
            }
            out.push_str("]]");
        }
        out.push(']');
    }

    fn sketches_from(j: &J) -> BTreeMap<u32, Sketch> {
        let mut m = BTreeMap::new();
        for s in j.arr() {
            m.insert(
                s.at(0).int(),
                Sketch { name: s.at(1).str().to_string(), links: s.at(2).arr().iter().map(|l| l.str().to_string()).collect() },
            );
        }
        m
    }

    /// The whole notebook as JSON. Dice that nobody ever wrote on are left out.
    pub fn to_json(&self, cam: &CamState, stamp: &str) -> String {
        let n = self.dice.len();
        let mut keep = vec![false; n];
        for i in 0..n {
            let d = &self.dice[i];
            // (a die beneath another lies as that one does, until it is turned)
            let turned = match self.above(i) {
                Some(a) => d.rot.angle_to(&self.dice[a].rot) > 1e-6,
                None => d.parent.map(|(_, s)| d.rot.angle_to(&default_rot(s)) > 1e-6).unwrap_or(false),
            };
            if !d.bare() || i == cam.base || turned {
                // (with it, the dice it lies beneath - it is the third of its column
                // only while there is a second -, and the dice all of them lie in)
                let mut todo = vec![i];
                while let Some(j) = todo.pop() {
                    if keep[j] {
                        continue;
                    }
                    keep[j] = true;
                    todo.extend(self.above(j));
                    todo.extend(self.dice[j].parent.map(|p| p.0));
                }
            }
        }
        // (the die the levels are counted from stays, and the dice it lies in)
        let mut zero = self.origin.min(n.saturating_sub(1));
        while n > 0 && !keep[zero] {
            keep[zero] = true;
            match self.dice[zero].parent {
                Some((p, _)) => zero = p,
                None => break,
            }
        }
        let mut map = vec![0usize; n];
        let mut c = 0;
        for i in 0..n {
            map[i] = c;
            if keep[i] {
                c += 1;
            }
        }
        let mut o = String::with_capacity(4096);
        o.push_str("{\"v\":1,\"stamp\":");
        json::esc(stamp, &mut o);
        o.push_str(",\"rev\":");
        json::num(self.rev as f64, &mut o);
        if !self.book.is_empty() {
            o.push_str(",\"id\":");
            json::esc(&self.book, &mut o);
        }
        if !self.beside.is_empty() {
            o.push_str(",\"beside\":{");
            for (i, (id, file)) in self.beside.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                json::esc(id, &mut o);
                o.push(':');
                json::esc(file, &mut o);
            }
            o.push('}');
        }
        if !self.lang.is_empty() {
            o.push_str(",\"lang\":");
            json::esc(&self.lang, &mut o);
        }
        if self.ro {
            o.push_str(",\"ro\":1");
        }
        if self.plain {
            o.push_str(",\"plain\":1");
        }
        if self.unthreaded {
            o.push_str(",\"unthreaded\":1");
        }
        if !self.cards.is_empty() {
            o.push_str(",\"cards\":[");
            for (i, (k, v)) in self.cards.iter().enumerate() {
                o.push_str(if i > 0 { ",[" } else { "[" });
                json::esc(k, &mut o);
                for x in v {
                    o.push(',');
                    json::num(*x as f64, &mut o);
                }
                o.push(']');
            }
            o.push(']');
        }
        if !self.recent.is_empty() {
            o.push_str(",\"recent\":[");
            for (i, id) in self.recent.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                json::num(*id as f64, &mut o);
            }
            o.push(']');
        }
        o.push_str(",\"next\":");
        json::num(self.next as f64, &mut o);
        if n > 0 && (map[self.origin.min(n - 1)] != 0 || self.origin_level != 0) {
            // (the die the levels are counted from, and its level when that is not 0)
            o.push_str(",\"zero\":[");
            json::num(map[self.origin.min(n - 1)] as f64, &mut o);
            if self.origin_level != 0 {
                o.push(',');
                json::num(self.origin_level as f64, &mut o);
            }
            o.push(']');
        }
        o.push_str(",\"cam\":{\"base\":");
        json::num(map[cam.base] as f64, &mut o);
        o.push_str(",\"q\":[");
        for (i, v) in [cam.q.w, cam.q.x, cam.q.y, cam.q.z].iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            json::num(*v, &mut o);
        }
        o.push_str("],\"k\":");
        json::num(cam.k, &mut o);
        o.push_str(",\"t\":[");
        json::num(cam.tx, &mut o);
        o.push(',');
        json::num(cam.ty, &mut o);
        o.push_str("]},\"dice\":[");
        let mut first = true;
        for i in 0..n {
            if !keep[i] {
                continue;
            }
            if !first {
                o.push(',');
            }
            first = false;
            let d = &self.dice[i];
            o.push('{');
            if let Some((p, s)) = d.parent {
                o.push_str("\"p\":[");
                json::num(map[p] as f64, &mut o);
                o.push(',');
                json::num(s as f64, &mut o);
                o.push_str("],\"q\":[");
                for (k, v) in [d.rot.w, d.rot.x, d.rot.y, d.rot.z].iter().enumerate() {
                    if k > 0 {
                        o.push(',');
                    }
                    json::num(*v, &mut o);
                }
                o.push_str("],");
            }
            // (the die it lies beneath, in a column)
            if let Some(a) = self.above(i) {
                o.push_str("\"a\":");
                json::num(map[a] as f64, &mut o);
                o.push(',');
            }
            if !d.name.is_empty() {
                o.push_str("\"n\":");
                json::esc(&d.name, &mut o);
                o.push(',');
            }
            o.push_str("\"f\":[");
            for (k, f) in d.faces.iter().enumerate() {
                if k > 0 {
                    o.push(',');
                }
                Store::face_json(f, &mut o);
            }
            o.push(']');
            // (what is out of sight, sheet by sheet)
            if let Some(aside) = &d.aside {
                o.push_str(",\"h\":[");
                for (k, f) in aside.iter().enumerate() {
                    if k > 0 {
                        o.push(',');
                    }
                    Store::face_json(f, &mut o);
                }
                o.push(']');
            }
            o.push('}');
        }
        o.push_str("],\"sk\":");
        self.sketches_json(&mut o);
        o.push('}');
        o
    }

    pub fn from_json(j: &J) -> Option<(Store, Option<CamState>)> {
        let dice = j.get("dice").arr();
        if dice.is_empty() {
            return None;
        }
        let mut s = Store::new();
        s.dice.clear();
        s.ro = j.get("ro").num() != 0.0;
        s.plain = j.get("plain").num() != 0.0;
        s.unthreaded = j.get("unthreaded").num() != 0.0;
        for d in dice {
            let p = d.get("p");
            let parent = if p.is_null() { None } else { Some((p.at(0).int() as usize, (p.at(1).int() as usize).min(SLOTS - 1))) };
            let q = d.get("q");
            let rot = if q.is_null() {
                Quat::I
            } else {
                Quat { w: q.at(0).num(), x: q.at(1).num(), y: q.at(2).num(), z: q.at(3).num() }.norm()
            };
            let mut die = Die::new(parent, rot);
            die.name = d.get("n").str().to_string();
            if !d.get("a").is_null() {
                die.above = d.get("a").int();
            }
            for (k, f) in d.get("f").arr().iter().take(6).enumerate() {
                die.faces[k] = Store::face_from(f);
            }
            let hidden = d.get("h").arr();
            if !hidden.is_empty() {
                let mut aside: Box<[Face; 6]> = Default::default();
                for (k, f) in hidden.iter().take(6).enumerate() {
                    aside[k] = Store::face_from(f);
                }
                die.aside = Some(aside);
            }
            s.dice.push(die);
        }
        let n = s.dice.len();
        for i in 0..n {
            // (a die beneath another: in the same well as that one, and the only one beneath it)
            if let Some(a) = s.above(i) {
                if a >= n || a == i || s.dice[a].below != NONE || s.dice[a].parent != s.dice[i].parent || s.dice[i].parent.is_none() {
                    return None;
                }
                s.dice[a].below = i as u32;
                continue;
            }
            match s.dice[i].parent {
                Some((p, slot)) if p < n && p != i && s.dice[p].kids[slot] == NONE => s.dice[p].kids[slot] = i as u32,
                Some(_) => return None,
                None => {}
            }
        }
        // (no column goes round in a ring: each has a topmost die)
        for i in 0..n {
            let (mut d, mut steps) = (i, 0);
            while let Some(a) = s.above(d) {
                d = a;
                steps += 1;
                if steps > n {
                    return None;
                }
            }
        }
        // exactly one die may be without a parent, and there must be no loops
        if s.dice.iter().filter(|d| d.parent.is_none()).count() != 1 {
            return None;
        }
        for i in 0..n {
            let (mut d, mut steps) = (i, 0);
            while let Some((p, _)) = s.dice[d].parent {
                d = p;
                steps += 1;
                if steps > n {
                    return None;
                }
            }
        }
        s.sketches = Store::sketches_from(j.get("sk"));
        s.rev = j.get("rev").int();
        s.book = book_of(j);
        s.beside = beside_of(j);
        s.lang = j.get("lang").str().to_string();
        for c in j.get("cards").arr() {
            if !c.at(0).str().is_empty() {
                s.cards.insert(c.at(0).str().to_string(), [c.at(1).num() as i32, c.at(2).num() as i32, c.at(3).num() as i32]);
            }
        }
        s.recent = j.get("recent").arr().iter().map(|x| x.int()).collect();
        let mut top = j.get("next").int().max(1);
        for d in &s.dice {
            for f in d.faces.iter().chain(d.aside.iter().flat_map(|a| a.iter())) {
                for b in &f.blocks {
                    top = top.max(b.id + 1);
                }
                for st in &f.strokes {
                    top = top.max(st.id + 1).max(st.g + 1);
                }
            }
        }
        s.next = top;
        // (the die the levels are counted from: the first, unless another is named)
        let zero = j.get("zero");
        if (zero.at(0).int() as usize) < s.dice.len() {
            (s.origin, s.origin_level) = (zero.at(0).int() as usize, zero.at(1).num() as i32);
        }
        let c = j.get("cam");
        let cam = if c.is_null() || c.get("base").int() as usize >= n || c.get("k").num() <= 0.0 {
            None
        } else {
            let q = c.get("q");
            Some(CamState {
                base: c.get("base").int() as usize,
                q: Quat { w: q.at(0).num(), x: q.at(1).num(), y: q.at(2).num(), z: q.at(3).num() }.norm(),
                k: c.get("k").num(),
                tx: c.get("t").at(0).num(),
                ty: c.get("t").at(1).num(),
            })
        };
        Some((s, cam))
    }

    /// Everything that undo must be able to bring back. What has not changed since
    /// `prev` was taken is shared with it and not copied: a memory of a large notebook
    /// costs what was changed, not what there is.
    pub fn snapshot(&self, prev: Option<&Snap>) -> Snap {
        let dice = self
            .dice
            .iter()
            .enumerate()
            .map(|(i, d)| {
                if d.void() {
                    return None;
                }
                match prev.and_then(|p| p.dice.get(i)).and_then(|x| x.as_ref()) {
                    Some(old) if **old == d.faces => Some(old.clone()),
                    _ => Some(Rc::new(d.faces.clone())),
                }
            })
            .collect();
        let sketches = match prev {
            Some(p) if *p.sketches == self.sketches => p.sketches.clone(),
            _ => Rc::new(self.sketches.clone()),
        };
        let names = match prev {
            Some(p) if p.names.len() == self.dice.len() && p.names.iter().zip(&self.dice).all(|(n, d)| *n == d.name) => p.names.clone(),
            _ => Rc::new(self.dice.iter().map(|d| d.name.clone()).collect()),
        };
        let aside: Vec<Option<Box<[Face; 6]>>> = self.dice.iter().map(|d| d.aside.clone()).collect();
        let aside = match prev {
            Some(p) if *p.aside == aside => p.aside.clone(),
            _ => Rc::new(aside),
        };
        let lies = |d: &Die| (d.parent, d.kids, d.above, d.below);
        let shape = match prev {
            Some(p) if p.shape.len() == self.dice.len() && p.shape.iter().zip(&self.dice).all(|(l, d)| (l.0, l.1, l.2, l.3) == lies(d)) => p.shape.clone(),
            _ => Rc::new(self.dice.iter().map(|d| (d.parent, d.kids, d.above, d.below, d.rot)).collect()),
        };
        Snap { next: self.next, dice, sketches, names, aside, plain: self.plain, shape, origin: (self.origin, self.origin_level) }
    }

    /// Notes with nothing in them go - but for the one that is being written in. A
    /// note is begun empty, and thrown away if it is left so; but going back to the
    /// moment before its first letter, or opening what was saved at that moment, finds
    /// it empty with nobody writing in it: nothing shows of it, and it would stay. How
    /// many went.
    pub fn drop_empty(&mut self, keep: Option<u32>) -> usize {
        let mut n = 0;
        for d in &mut self.dice {
            for f in d.faces.iter_mut().chain(d.aside.iter_mut().flat_map(|a| a.iter_mut())) {
                if f.blocks.iter().any(|b| Some(b.id) != keep && b.text.trim().is_empty()) {
                    let was = f.blocks.len();
                    f.blocks.retain(|b| Some(b.id) == keep || !b.text.trim().is_empty());
                    n += was - f.blocks.len();
                }
            }
        }
        n
    }

    /// Is the notebook as it was then?
    pub fn is_as(&self, snap: &Snap) -> bool {
        self.dice.iter().enumerate().all(|(i, d)| match snap.dice.get(i).and_then(|x| x.as_ref()) {
            Some(f) => **f == d.faces,
            None => d.void(),
        }) && *snap.sketches == self.sketches
            && self.dice.iter().enumerate().all(|(i, d)| d.name == snap.names.get(i).map(|n| n.as_str()).unwrap_or(""))
            && self.dice.iter().enumerate().all(|(i, d)| d.aside.as_ref() == snap.aside.get(i).and_then(|a| a.as_ref()))
    }

    /// (Notes that come back carry the number their text had: what was worked out
    /// from it then still holds.)
    pub fn restore(&mut self, snap: &Snap) {
        for (i, d) in self.dice.iter_mut().enumerate() {
            match snap.dice.get(i).and_then(|x| x.as_ref()) {
                Some(f) => {
                    if **f != d.faces {
                        d.faces = (**f).clone();
                    }
                }
                None => {
                    if !d.void() {
                        d.faces = Default::default();
                    }
                }
            }
        }
        if *snap.sketches != self.sketches {
            self.sketches = (*snap.sketches).clone();
        }
        for (i, d) in self.dice.iter_mut().enumerate() {
            let name = snap.names.get(i).map(|n| n.as_str()).unwrap_or("");
            if d.name != name {
                d.name = name.to_string();
            }
            let then = snap.aside.get(i).and_then(|a| a.as_ref());
            if d.aside.as_ref() != then {
                d.aside = then.cloned();
            }
        }
        self.plain = snap.plain;
        self.next = self.next.max(snap.next);
        self.reshape(snap);
        self.touch();
    }

    /// The dice lie as they lay then - where a die was moved since. Dice that have come
    /// to be since stay: each where it is, if that place is still free, and else beneath
    /// the die that lies there (nothing is ever laid over a die).
    fn reshape(&mut self, snap: &Snap) {
        let n = snap.shape.len().min(self.dice.len());
        if snap.origin.0 < self.dice.len() {
            (self.origin, self.origin_level) = snap.origin;
        }
        // (told by the dice of then alone: that a die of since lies where nothing lay is no move)
        let since = |x: u32| x != NONE && x as usize >= n;
        let other = |now: u32, then: u32| now != then && !(then == NONE && since(now));
        let moved: Vec<bool> = (0..n)
            .map(|i| {
                let (l, d) = (&snap.shape[i], &self.dice[i]);
                let around = d.parent != l.0 && !(l.0.is_none() && d.parent.is_some_and(|p| p.0 >= n));
                around || (0..SLOTS).any(|s| other(d.kids[s], l.1[s])) || other(d.above, l.2) || other(d.below, l.3)
            })
            .collect();
        if !moved.contains(&true) {
            return;
        }
        // the dice of then, as they lay then (the outermost of then stays in a die that has come to be around it)
        for i in 0..n {
            let l = &snap.shape[i];
            let d = &mut self.dice[i];
            if l.0.is_some() || d.parent.is_none_or(|p| p.0 < n) {
                d.parent = l.0;
            }
            (d.kids, d.above, d.below) = (l.1, l.2, l.3);
            if moved[i] {
                d.rot = l.4;
            }
        }
        // the dice of since lie nowhere for a moment - but for the one around the outermost of then
        let total = self.dice.len();
        let was: Vec<(Option<(usize, usize)>, u32)> = (n..total).map(|k| (self.dice[k].parent, self.dice[k].above)).collect();
        for k in n..total {
            (self.dice[k].kids, self.dice[k].above, self.dice[k].below) = ([NONE; SLOTS], NONE, NONE);
        }
        for i in 0..n {
            if let Some((p, slot)) = self.dice[i].parent.filter(|p| p.0 >= n && p.0 < total) {
                self.dice[p].kids[slot] = i as u32;
            }
        }
        // then each goes back: beneath the die it lay beneath, or into the well it lay in -
        // once that die lies somewhere itself
        let foot = |s: &Store, mut t: usize| {
            for _ in 0..s.dice.len() {
                match s.below(t) {
                    Some(b) => t = b,
                    None => break,
                }
            }
            t
        };
        let mut placed = vec![true; total];
        for k in n..total {
            placed[k] = false;
        }
        for _ in n..total {
            let mut any = false;
            for k in n..total {
                if placed[k] {
                    continue;
                }
                let (parent, above) = was[k - n];
                let above = Some(above as usize).filter(|a| above != NONE && *a < total && *a != k);
                match (parent, above) {
                    (None, _) => {}
                    (Some(_), Some(a)) if !placed[a] => continue,
                    (Some(_), Some(a)) if self.dice[a].parent.is_some() => {
                        let (t, rot) = (foot(self, a), self.dice[k].rot);
                        self.lay_beneath(k, t);
                        self.dice[k].rot = rot;
                    }
                    (Some((p, _)), _) if p >= total || p == k => self.dice[k].parent = None,
                    (Some((p, _)), _) if !placed[p] => continue,
                    (Some((p, slot)), _) => match self.kid(p, slot) {
                        Some(t) => {
                            let (t, rot) = (foot(self, t), self.dice[k].rot);
                            self.lay_beneath(k, t);
                            self.dice[k].rot = rot;
                        }
                        None => {
                            self.dice[p].kids[slot] = k as u32;
                            self.dice[k].parent = Some((p, slot));
                        }
                    },
                }
                placed[k] = true;
                any = true;
            }
            if !any {
                break;
            }
        }
        // (one die is the outermost, as ever: whatever else lies in nothing - or was not laid
        // anywhere - goes into the middle of its first sheet, beneath what lies there)
        let Some(top) = (0..total).find(|i| self.dice[*i].parent.is_none() && placed[*i]) else { return };
        for k in 0..total {
            if k != top && (self.dice[k].parent.is_none() || !placed[k]) {
                self.dice[k].parent = None;
                match self.kid(top, 0) {
                    Some(t) => {
                        let (t, rot) = (foot(self, t), self.dice[k].rot);
                        self.lay_beneath(k, t);
                        self.dice[k].rot = rot;
                    }
                    None => {
                        self.dice[top].kids[0] = k as u32;
                        self.dice[k].parent = Some((top, 0));
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the index

/// Something a link can point at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Target {
    /// A block; `off` is the byte offset of the heading that was named (0: the whole block).
    Block { die: usize, face: usize, id: u32, off: u32 },
    Sketch { die: usize, face: usize, g: u32 },
    /// One of the program's own source files.
    Source(usize),
    /// A sheet as a whole: what the search finds by the tags a sheet carries.
    Face { die: usize, face: usize },
}

impl Target {
    /// Do two targets mean the same thing on paper?
    pub fn same(&self, o: &Target) -> bool {
        match (self, o) {
            (Target::Block { id: a, .. }, Target::Block { id: b, .. }) => a == b,
            (Target::Sketch { g: a, .. }, Target::Sketch { g: b, .. }) => a == b,
            (Target::Source(a), Target::Source(b)) => a == b,
            (Target::Face { die: a, face: f }, Target::Face { die: b, face: g }) => a == b && f == g,
            _ => false,
        }
    }
}

/// Where a link starts.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Origin {
    Block { id: u32, s: u32, e: u32 },
    Sketch { g: u32 },
}

#[derive(Clone, Debug)]
pub struct LinkRec {
    pub die: usize,
    pub face: usize,
    pub from: Origin,
    pub name: String,
    pub embed: bool,
    pub to: Option<Target>,
    /// Several notes bear the name: the link is written down once for each of them (see
    /// `Index::bearers`), and this is not the first time.
    pub again: bool,
}

/// How many of the notes that bear one name a link is written down for.
const FAN: usize = 8;

/// A name a notebook's file can have, to be opened beside this one: a page, and nothing that leads elsewhere.
pub fn file_beside(name: &str) -> bool {
    let low = name.to_lowercase();
    (low.ends_with(".html") || low.ends_with(".htm")) && !name.starts_with('.') && name.chars().count() <= 200 && !name.chars().any(|c| matches!(c, '/' | '\\' | ':' | '?' | '#' | '%' | '<' | '>' | '"') || c.is_control())
}

/// Where the notebooks lie that a file's notebook links into, as the file says it.
pub fn beside_of(j: &crate::json::J) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let crate::json::J::Obj(pairs) = j.get("beside") {
        for (id, file) in pairs.iter().take(500) {
            if crate::mark::valid_book(id) && file_beside(file.str()) {
                out.insert(id.clone(), file.str().to_string());
            }
        }
    }
    out
}

/// The notebook's name for links, as a file says it - or nothing, where it says none that can be one.
pub fn book_of(j: &crate::json::J) -> String {
    let id = j.get("id").str();
    if crate::mark::valid_book(id) {
        id.to_string()
    } else {
        String::new()
    }
}

#[derive(Default)]
pub struct Index {
    pub epoch: u32,
    /// For every name the note that bears it - the first, where there are several -, and
    /// whether it is the title of that note (and not a heading further down in it).
    names: HashMap<String, (Target, bool)>,
    /// The names that several notes bear, and all of these notes.
    shared: HashMap<String, Vec<Target>>,
    /// A heading has given way to the title of another note (see `bears`).
    gave_way: bool,
    /// Every name as it was written, for searching: once for each note that bears it.
    pub titles: Vec<(String, Target)>,
    pub blocks: HashMap<u32, (usize, usize)>,
    pub sketches: HashMap<u32, (usize, usize)>,
    pub links: Vec<LinkRec>,
}

impl Index {
    pub fn build(store: &Store) -> Index {
        Index::build_with(store, &mut Scans::new())
    }

    /// The index, reading only the notes that changed since `scans` was last filled.
    pub fn build_with(store: &Store, scans: &mut Scans) -> Index {
        let mut ix = Index { epoch: store.epoch, ..Default::default() };
        let mut raw: Vec<(usize, usize, Origin, String, bool)> = Vec::new();
        for (di, d) in store.dice.iter().enumerate() {
            for (fi, f) in d.faces.iter().enumerate() {
                for b in &f.blocks {
                    ix.blocks.insert(b.id, (di, fi));
                    let sc = match scans.get(&b.id) {
                        Some((rev, sc)) if *rev == b.rev => sc.clone(),
                        _ => {
                            let sc = Rc::new(mark::scan(&b.text));
                            scans.insert(b.id, (b.rev, sc.clone()));
                            sc
                        }
                    };
                    for (_, title, off) in &sc.heads {
                        if title.is_empty() {
                            continue;
                        }
                        ix.bears(title, Target::Block { die: di, face: fi, id: b.id, off: *off }, *off == 0);
                    }
                    for l in &sc.links {
                        // (a link into another notebook leads nowhere in this one: it has no thread here)
                        if l.kind != LinkKind::Url && mark::book_link(&l.name).is_none() {
                            raw.push((di, fi, Origin::Block { id: b.id, s: l.s, e: l.e }, l.name.clone(), l.kind == LinkKind::Embed));
                        }
                    }
                }
                for s in &f.strokes {
                    if s.g != 0 && store.sketches.contains_key(&s.g) {
                        ix.sketches.entry(s.g).or_insert((di, fi));
                    }
                }
            }
        }
        for (g, sk) in &store.sketches {
            let Some(&(di, fi)) = ix.sketches.get(g) else { continue };
            let t = Target::Sketch { die: di, face: fi, g: *g };
            if !sk.name.trim().is_empty() {
                ix.bears(sk.name.trim(), t, true);
            }
            for l in &sk.links {
                raw.push((di, fi, Origin::Sketch { g: *g }, l.clone(), false));
            }
        }
        for (i, (path, _)) in store.sources.iter().enumerate() {
            ix.names.insert(format!("$:/{}", path.to_lowercase()), (Target::Source(i), true));
            ix.titles.push((format!("$:/{path}"), Target::Source(i)));
        }
        // (a heading that gives way to the title of another note is not found by its name)
        if ix.gave_way {
            let mut titles = std::mem::take(&mut ix.titles);
            titles.retain(|(name, t)| ix.bearers(name).iter().any(|b| b == t));
            ix.titles = titles;
        }
        ix.titles.sort_by_cached_key(|t| t.0.to_lowercase());
        // (notes that are gone need not be remembered)
        if scans.len() > ix.blocks.len() * 2 + 256 {
            scans.retain(|id, _| ix.blocks.contains_key(id));
        }
        for (die, face, from, name, embed) in raw {
            let to = ix.resolve(&name);
            // (a transclusion shows one note, whoever else bears the name)
            let others: Vec<Target> = if embed { Vec::new() } else { ix.shared_by(&name).iter().skip(1).take(FAN - 1).copied().collect() };
            for t in others {
                ix.links.push(LinkRec { die, face, from, name: name.clone(), embed, to: Some(t), again: true });
            }
            ix.links.push(LinkRec { die, face, from, name, embed, to, again: false });
        }
        ix
    }

    /// `t` bears the name `title`. The title of a note comes before a heading further down in
    /// another one; among equals all of them bear it, in the order they lie in the notebook -
    /// and a note bears a name once, however often it is written in it.
    fn bears(&mut self, title: &str, t: Target, top: bool) {
        let key = title.to_lowercase();
        match self.names.get(&key).copied() {
            Some((_, true)) if !top => return,
            Some((first, was)) if was == top => {
                let all = self.shared.entry(key).or_insert_with(|| vec![first]);
                if all.iter().any(|x| x.same(&t)) {
                    return;
                }
                all.push(t);
            }
            was => {
                self.gave_way |= was.is_some();
                self.shared.remove(&key);
                self.names.insert(key, (t, top));
            }
        }
        self.titles.push((title.to_string(), t));
    }

    /// All the notes that bear a name, if there are several: the one a link leads to first.
    pub fn shared_by(&self, name: &str) -> &[Target] {
        // (as a rule there are none, and this is asked for every link that is painted)
        if self.shared.is_empty() {
            return &[];
        }
        self.shared.get(&name.trim().to_lowercase()).map(|v| v.as_slice()).filter(|v| v.len() > 1).unwrap_or(&[])
    }

    /// The notes a name can mean: none, one, or all that bear it.
    pub fn bearers(&self, name: &str) -> Vec<Target> {
        match self.shared_by(name) {
            [] => self.resolve(name).into_iter().collect(),
            all => all.to_vec(),
        }
    }

    pub fn resolve(&self, name: &str) -> Option<Target> {
        let name = name.trim();
        if let Some(r) = name.strip_prefix('^') {
            // (`^b12.340`: the line of block 12 that begins at byte 340)
            let (n, off): (u32, u32) = match r.get(1..)?.split_once('.') {
                Some((n, off)) => (n.parse().ok()?, off.parse().ok()?),
                None => (r.get(1..)?.parse().ok()?, 0),
            };
            return match r.as_bytes().first()? {
                b'b' => self.blocks.get(&n).map(|&(die, face)| Target::Block { die, face, id: n, off }),
                b's' => self.sketches.get(&n).map(|&(die, face)| Target::Sketch { die, face, g: n }),
                _ => None,
            };
        }
        let name = if name.starts_with("$:/") { split_range(name).0 } else { name };
        self.names.get(&name.to_lowercase()).map(|n| n.0)
    }

    /// All links that arrive at `t`.
    pub fn backlinks(&self, t: &Target) -> Vec<usize> {
        (0..self.links.len()).filter(|&i| self.links[i].to.map(|x| x.same(t)).unwrap_or(false)).collect()
    }
}

/// Split "$:/path:10-20" into the path and the range of lines (counted from 1).
pub fn split_range(name: &str) -> (&str, Option<(usize, usize)>) {
    if let Some((head, tail)) = name.rsplit_once(':') {
        if let Some((a, b)) = tail.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                return (head, Some((a, b)));
            }
        }
    }
    (name, None)
}

/// Lines `a..=b` of a text, counted from 1.
pub fn lines_of(text: &str, range: Option<(usize, usize)>) -> String {
    match range {
        None => text.trim_end_matches('\n').to_string(),
        Some((a, b)) => text.lines().skip(a.saturating_sub(1)).take((b + 1).saturating_sub(a.max(1))).collect::<Vec<_>>().join("\n"),
    }
}

/// The part of a text that a heading at byte `off` governs.
pub fn section(text: &str, off: u32) -> &str {
    let off = off as usize;
    if off == 0 || off >= text.len() || !text.is_char_boundary(off) {
        return text;
    }
    let rest = &text[off..];
    let level = rest.bytes().take_while(|&c| c == b'#').count();
    let mut end = rest.len();
    let mut at = 0;
    let mut fence = false;
    for (i, line) in rest.split('\n').enumerate() {
        if line.trim_start().starts_with("```") {
            fence = !fence;
        }
        if i > 0 && !fence {
            let n = line.bytes().take_while(|&c| c == b'#').count();
            if n >= 1 && n <= level && line.as_bytes().get(n) == Some(&b' ') {
                end = at;
                break;
            }
        }
        at += line.len() + 1;
    }
    rest[..end.min(rest.len())].trim_end()
}

/// A line drawn by hand, made what it was meant to be: a straight line, a rectangle,
/// an ellipse or circle, or a figure of a few straight sides. A line that is none
/// of these comes back as it was. (Points are x, y and the pressure of the pen.)
pub fn straighten(pts: &[(f64, f64, f64)]) -> Vec<(f64, f64, f64)> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let d = |a: (f64, f64, f64), b: (f64, f64, f64)| (a.0 - b.0).hypot(a.1 - b.1);
    let len: f64 = pts.windows(2).map(|w| d(w[0], w[1])).sum();
    let (first, last) = (pts[0], pts[n - 1]);
    let (x0, y0, x1, y1) = pts.iter().fold((f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)));
    let diag = (x1 - x0).hypot(y1 - y0);
    if diag < 1e-12 || len < 1e-12 {
        return pts.to_vec();
    }
    let off = |p: (f64, f64, f64), a: (f64, f64, f64), b: (f64, f64, f64)| dist_seg(p.0, p.1, a.0, a.1, b.0, b.1);
    // a straight line: nowhere far from the way between its ends
    let chord = d(first, last);
    if chord > 0.8 * len && pts.iter().all(|p| off(*p, first, last) < 0.07 * chord) {
        return vec![(first.0, first.1, 1.0), (last.0, last.1, 1.0)];
    }
    let closed = chord < 0.22 * diag.max(len / 4.0);
    if closed {
        let (cx, cy, rx, ry) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0);
        if rx > 1e-12 && ry > 1e-12 {
            // how far it is from the ellipse in its frame, and from the frame itself
            let round: f64 = pts.iter().map(|p| ((((p.0 - cx) / rx).powi(2) + ((p.1 - cy) / ry).powi(2)).sqrt() - 1.0).abs()).sum::<f64>() / n as f64;
            let square: f64 = pts.iter().map(|p| (p.0 - x0).min(x1 - p.0).min(p.1 - y0).min(y1 - p.1).max(0.0)).sum::<f64>() / n as f64 / rx.min(ry);
            if round < 0.12 && round <= square {
                let (rx, ry) = if (rx - ry).abs() < 0.16 * rx.max(ry) { ((rx + ry) / 2.0, (rx + ry) / 2.0) } else { (rx, ry) };
                return (0..=56).map(|i| i as f64 / 56.0 * std::f64::consts::TAU).map(|a| (cx + rx * a.cos(), cy + ry * a.sin(), 1.0)).collect();
            }
            if square < 0.13 {
                return vec![(x0, y0, 1.0), (x1, y0, 1.0), (x1, y1, 1.0), (x0, y1, 1.0), (x0, y0, 1.0)];
            }
        }
    }
    // a figure of a few straight sides: its corners are the points farthest from the straight way
    fn corners(p: &[(f64, f64, f64)], eps: f64, out: &mut Vec<(f64, f64, f64)>) {
        let (a, b) = (p[0], p[p.len() - 1]);
        let far = (1..p.len() - 1).map(|i| (i, dist_seg(p[i].0, p[i].1, a.0, a.1, b.0, b.1))).fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
        if p.len() > 2 && far.1 > eps {
            corners(&p[..=far.0], eps, out);
            corners(&p[far.0..], eps, out);
        } else {
            out.push((b.0, b.1, 1.0));
        }
    }
    let mut out = vec![(first.0, first.1, 1.0)];
    if closed {
        // (begin at the point farthest from where the pen set down: a closed line has no ends)
        let far = (0..n).fold(0, |m, i| if d(pts[i], first) > d(pts[m], first) { i } else { m });
        corners(&pts[..=far], 0.06 * diag, &mut out);
        corners(&pts[far..], 0.06 * diag, &mut out);
        let begun = out[0];
        if let Some(l) = out.last_mut() {
            *l = begun;
        }
    } else {
        corners(pts, 0.06 * diag, &mut out);
    }
    let sides = out.len() - 1;
    let true_to_it = pts.iter().all(|p| out.windows(2).any(|w| off(*p, w[0], w[1]) < 0.09 * diag));
    if (2..=8).contains(&sides) && true_to_it {
        out
    } else {
        pts.to_vec()
    }
}

/// The first line of a text without its markup: what a reference to the block shows.
pub fn first_line(text: &str, max: usize) -> String {
    let line = text.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let cls = mark::classify(line, false);
    let body = &line[(cls.ind + cls.mark).min(line.len())..];
    // (of a link that says words of its own - `[[^b12|the song]]` - the words)
    let (mut said, mut rest) = (String::new(), body);
    while let Some((i, n)) = rest.find("[[").and_then(|i| Some((i, rest[i..].find("]]")?))) {
        let link = &rest[i + 2..i + n];
        said.push_str(&rest[..i]);
        said.push_str(link.split_once('|').map_or(link, |x| x.1));
        rest = &rest[i + n + 2..];
    }
    said.push_str(rest);
    let mut s = mark::plain_title(&said).replace("[[", "").replace("]]", "");
    if s.chars().count() > max {
        s = s.chars().take(max.saturating_sub(1)).collect::<String>().trim_end().to_string() + "…";
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_earlier_state_is_taken_on_and_given_back() {
        let mut now = Store::new();
        let a = now.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# A");
        let kid = now.ensure_child(0, 2);
        now.add_block(kid, 1, 0.1, 0.1, 0.3, 0.02, "# Inside");
        let mut then = Store::new();
        then.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# A as it was");
        let deep = then.ensure_child(0, 4);
        then.add_block(deep, 0, 0.1, 0.1, 0.3, 0.02, "# Gone since");
        let snap = now.snapshot(None);
        now.take_on(&then);
        let text = |s: &Store, d: usize, f: usize| s.dice[d].faces[f].blocks.iter().map(|b| b.text.clone()).collect::<Vec<_>>();
        assert_eq!(text(&now, 0, 0), vec!["# A as it was"]);
        assert!(now.dice[kid].is_empty());
        let d4 = now.kid(0, 4).unwrap();
        assert_eq!(text(&now, d4, 0), vec!["# Gone since"]);
        // undo: the snapshot brings the present back
        now.restore(&snap);
        assert_eq!((text(&now, 0, 0), text(&now, kid, 1)), (vec!["# A".to_string()], vec!["# Inside".to_string()]));
        assert!(now.dice[d4].is_empty());
        assert_eq!(now.block(0, 0, a).map(|b| b.text.as_str()), Some("# A"));
    }

    #[test]
    fn copies_are_merged_note_by_note() {
        let mut base = Store::new();
        let a = base.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# A");
        let b = base.add_block(0, 0, 0.1, 0.3, 0.3, 0.02, "# B");
        let c = base.add_block(0, 1, 0.1, 0.1, 0.3, 0.02, "# C");
        let d = base.add_block(0, 1, 0.1, 0.3, 0.3, 0.02, "# D");
        let copy = |s: &Store| {
            let cam = CamState { base: 0, q: crate::geom::Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
            Store::from_json(&crate::json::parse(&s.to_json(&cam, "x")).unwrap()).unwrap().0
        };
        let (mut mine, mut theirs) = (copy(&base), copy(&base));
        // here: A is rewritten, D too, and a note is added
        mine.set_text(0, 0, a, "# A\nmine");
        mine.set_text(0, 1, d, "# D\nmine");
        let m_new = mine.add_block(0, 2, 0.1, 0.1, 0.3, 0.02, "# Mine");
        // there: B is rewritten, C deleted, D rewritten too, and a note added on a die of its own
        theirs.set_text(0, 0, b, "# B\ntheirs");
        theirs.dice[0].faces[1].blocks.retain(|x| x.id != c);
        theirs.set_text(0, 1, d, "# D\ntheirs");
        let kid = theirs.ensure_child(0, 3);
        let t_new = theirs.add_block(kid, 0, 0.1, 0.1, 0.3, 0.02, "# Theirs");
        assert_eq!(m_new, t_new, "two notes with one number");
        let n = mine.merge(Some(&base), &theirs);
        assert_eq!(n, [1, 1, 1, 1]);
        let text = |s: &Store, d: usize, f: usize| s.dice[d].faces[f].blocks.iter().map(|b| b.text.clone()).collect::<Vec<_>>();
        assert_eq!(text(&mine, 0, 0), vec!["# A\nmine", "# B\ntheirs"]);
        assert_eq!(text(&mine, 0, 1), vec!["# D\nmine", "# D\ntheirs\n#conflict"]);
        assert_eq!(text(&mine, 0, 2), vec!["# Mine"]);
        let k = mine.kid(0, 3).unwrap();
        assert_eq!(text(&mine, k, 0), vec!["# Theirs"]);
        let mut ids: Vec<u32> = mine.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter().map(|b| b.id)).collect();
        let all = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), all, "every note has a number of its own");
        // merged once more, nothing more happens
        assert_eq!(mine.merge(Some(&base), &theirs)[..3], [0, 0, 0]);
        // without a common state nothing goes, and what differs is kept twice
        let mut alone = copy(&base);
        alone.set_text(0, 0, a, "# A\nalone");
        let n = alone.merge(None, &theirs);
        assert_eq!((n[2], n[3]), (0, 3));
        assert_eq!(text(&alone, 0, 1).len(), 3);
        // a die as a notebook of its own
        let sub = mine.subtree(k);
        assert_eq!((sub.dice.len(), text(&sub, 0, 0)), (1, vec!["# Theirs".to_string()]));
        let whole = mine.subtree(0);
        assert_eq!(whole.dice.len(), mine.dice.len());
    }

    #[test]
    fn an_arrow_runs_from_edge_to_edge() {
        let (a, b) = ((0.1, 0.1, 0.2, 0.1), (0.6, 0.1, 0.2, 0.1));
        let p = arrow_points(a, b, 0.004);
        assert_eq!(p.len(), 5);
        // it leaves the first note at its right edge and reaches the second at its left, level
        assert!(p[0].0 > 0.3 && p[0].0 < 0.32 && p[1].0 < 0.6 && p[1].0 > 0.58 && (p[0].1 - 0.15).abs() < 1e-9 && (p[1].1 - 0.15).abs() < 1e-9, "{p:?}");
        // the head: two barbs behind the point, one on each side
        assert!(p[2].0 < p[1].0 && p[4].0 < p[1].0 && (p[2].1 - 0.15) * (p[4].1 - 0.15) < 0.0 && p[3] == p[1]);
        // from above to below it leaves at the foot
        let p = arrow_points(a, (0.1, 0.6, 0.2, 0.1), 0.004);
        assert!(p[0].1 > 0.2 && p[1].1 < 0.6 && (p[0].0 - 0.2).abs() < 1e-9);
        // notes that lie on each other have none
        assert!(arrow_points(a, (0.15, 0.12, 0.2, 0.1), 0.004).is_empty());
        // it is written down with the notes it holds on to, and read again
        let mut s = Store::new();
        let (x, y) = (s.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "one"), s.add_block(0, 0, 0.6, 0.1, 0.2, 0.02, "two"));
        let id = s.id();
        let mut st = Stroke::from_points(id, &arrow_points(a, b, 0.004), 0.004);
        (st.a, st.b) = (x, y);
        s.dice[0].faces[0].strokes.push(st.clone());
        let text = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        let got = &back.dice[0].faces[0].strokes[0];
        assert_eq!((got.a, got.b, got.c, &got.pts), (x, y, 0, &st.pts));
    }

    #[test]
    fn levels_are_counted_from_the_die_a_notebook_began_with() {
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let mut s = Store::new();
        assert_eq!(s.level(0), 0);
        // inwards the levels go up, under whichever sheet; outwards they go down
        let a = s.ensure_child(0, slot_of(0, 0));
        let b = s.ensure_child(0, slot_of(3, 0));
        let aa = s.ensure_child(a, slot_of(1, 0));
        let out = s.ensure_parent(0, Quat::I);
        let far = s.ensure_parent(out, Quat::I);
        assert_eq!((s.level(0), s.level(a), s.level(b), s.level(aa), s.level(out), s.level(far)), (0, 1, 1, 2, -1, -2));
        // a die beneath a die is on the level of that die
        let under = s.ensure_below(a);
        let beside = s.ensure_below(0);
        assert_eq!((s.level(under), s.level(beside)), (1, 0));
        // saved with nothing on the die of level 0 - it is kept, with the dice it lies in -, and opened again
        s.add_block(aa, 0, 0.1, 0.1, 0.2, 0.02, "two in");
        s.add_block(far, 0, 0.1, 0.1, 0.2, 0.02, "two out");
        let text = s.to_json(&cam, "");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        let find = |t: &str| back.dice.iter().position(|d| d.faces[0].blocks.iter().any(|b| b.text == t)).unwrap();
        assert_eq!((back.level(back.origin), back.level(find("two in")), back.level(find("two out"))), (0, 2, -2));
        // a notebook whose first die is not the one it began with says which one is
        let mut t = Store::new();
        let inner = t.ensure_child(0, slot_of(0, 0));
        t.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "outside");
        t.add_block(inner, 0, 0.1, 0.1, 0.2, 0.02, "the beginning");
        t.origin = inner;
        let text = t.to_json(&cam, "");
        assert!(text.contains("\"zero\":[1]"), "{text}");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        assert_eq!((back.origin, back.level(0), back.level(1)), (1, -1, 0));
        // and one that says nothing of it - every notebook from before there were levels - began with its first
        let (old, _) = Store::from_json(&json::parse(&text.replace(",\"zero\":[1]", "")).unwrap()).unwrap();
        assert_eq!((old.origin, old.level(0), old.level(1)), (0, 0, 1));
    }

    /// Every die but one lies in a die, every die is the die of its well or lies beneath one
    /// that is, and the links say the same from both ends.
    fn sound(s: &Store) -> bool {
        let tops = s.dice.iter().filter(|d| d.parent.is_none()).count();
        tops == 1
            && (0..s.dice.len()).all(|i| {
                let d = &s.dice[i];
                let in_well = match (d.parent, s.above(i)) {
                    (None, a) => a.is_none() && d.below == NONE,
                    (Some((p, slot)), None) => s.kid(p, slot) == Some(i),
                    (Some(p), Some(a)) => s.dice[a].parent == Some(p) && s.below(a) == Some(i),
                };
                let kids = (0..SLOTS).all(|slot| s.kid(i, slot).is_none_or(|c| s.dice[c].parent == Some((i, slot)) && s.dice[c].above == NONE));
                in_well && kids && s.below(i).is_none_or(|b| s.above(b) == Some(i)) && s.depth(i) < s.dice.len() as i32
            })
    }

    #[test]
    fn a_die_is_moved_a_level_out_or_in_and_never_laid_over_another() {
        let mut s = Store::new();
        let a = s.ensure_child(0, slot_of(0, 0));
        let aa = s.ensure_child(a, slot_of(0, 0));
        s.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "zero");
        s.add_block(a, 0, 0.1, 0.1, 0.2, 0.02, "one");
        s.add_block(aa, 0, 0.1, 0.1, 0.2, 0.02, "two");
        assert_eq!((s.level(0), s.level(a), s.level(aa)), (0, 1, 2));
        let before = s.snapshot(None);
        // out: beneath the die it lay in, with what lies in it - and the others stay on their levels
        s.move_out(a);
        assert!(sound(&s));
        assert_eq!((s.level(0), s.level(a), s.level(aa)), (0, 0, 1));
        assert_eq!((s.above(a), s.kid(0, slot_of(0, 0)), s.kid(a, slot_of(0, 0))), (Some(0), None, Some(aa)));
        // a second one out of the same die: directly beneath that die, the first beneath it
        let b = s.ensure_child(0, slot_of(2, 0));
        s.add_block(b, 0, 0.1, 0.1, 0.2, 0.02, "another");
        s.move_out(b);
        assert!(sound(&s));
        assert_eq!((s.column(0), s.level(b)), (vec![0, b, a], 0));
        // in again: into the die it lies beneath, under the sheet named; where a die lies there already, beneath that one
        s.move_in(b, 0);
        assert!(sound(&s));
        assert_eq!((s.level(b), s.kid(0, slot_of(0, 0)), s.column(0)), (1, Some(b), vec![0, a]));
        s.move_in(a, 0);
        assert!(sound(&s));
        assert_eq!((s.level(a), s.level(aa), s.column(b), s.column(0)), (1, 2, vec![b, a], vec![0]));
        // a die that lies beneath none: a die comes to be where it lay, and it goes into that one
        let dice = s.dice.len();
        s.move_in(b, 3);
        assert!(sound(&s));
        let n = s.dice[b].parent.unwrap().0;
        assert_eq!((s.dice.len(), n, s.level(b), s.level(n), s.column(n), s.level(a), s.level(0)), (dice + 1, dice, 2, 1, vec![n, a], 1, 0));
        // the outermost die, moved out: a die around it, and it beneath that one - one level out
        let top = (0..s.dice.len()).find(|i| s.dice[*i].parent.is_none()).unwrap();
        let level = s.level(top);
        s.move_out(top);
        assert!(sound(&s));
        // (and all that lies in it with it: the die the notebook began with among them)
        assert_eq!((level, s.level(top), s.level(0), s.level(a)), (-1, -2, -1, 0));
        // saved and opened: every die on its level
        let levels: Vec<i32> = [0, a, aa, b].iter().map(|d| s.level(*d)).collect();
        let text = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        let find = |t: &str| back.dice.iter().position(|d| d.faces[0].blocks.iter().any(|b| b.text == t)).unwrap();
        assert!(sound(&back));
        assert_eq!(vec![back.level(find("zero")), back.level(find("one")), back.level(find("two"))], levels[..3].to_vec());
        // a step back to before the first move: the dice of then lie as they lay, the dice of since lie somewhere
        s.restore(&before);
        assert!(sound(&s));
        assert_eq!((s.level(0), s.level(a), s.level(aa), s.kid(0, slot_of(0, 0)), s.kid(a, slot_of(0, 0)), s.below(0)), (0, 1, 2, Some(a), Some(aa), None));
        assert!(s.dice[b].parent.is_some() && s.dice[n].parent.is_some());
    }

    #[test]
    fn dice_are_laid_anywhere_and_sheets_change_places() {
        let mut s = Store::new();
        let on = |s: &Store, t: &str| s.dice.iter().position(|d| d.faces.iter().any(|f| f.blocks.iter().any(|b| b.text == t)));
        let a = s.ensure_child(0, slot_of(0, 0));
        let aa = s.ensure_child(a, slot_of(0, 0));
        let b = s.ensure_child(0, slot_of(2, 0));
        for (d, f, t) in [(0, 0, "zero"), (a, 0, "one"), (aa, 0, "two"), (b, 1, "three")] {
            s.add_block(d, f, 0.1, 0.1, 0.2, 0.02, t);
        }
        let before = s.snapshot(None);
        // (an empty die that has come to be since stays, beneath the others: it is not to be seen)
        let lie = |s: &Store| [a, aa, b].map(|d| (s.dice[d].parent, s.above(d), s.below(d).filter(|k| !s.hollow(*k))));
        let then = lie(&s);
        // not into itself, nor into what lies in it, nor where it is; and the outermost die is laid nowhere
        assert!(!s.can_lay(a, Lay::On(a, 1)) && !s.can_lay(a, Lay::On(aa, 0)) && !s.can_lay(a, Lay::Beneath(aa)) && !s.can_lay(a, Lay::Above(a)) && !s.can_lay(a, Lay::On(0, 0)) && !s.can_lay(0, Lay::On(b, 0)));
        // under a sheet that has none; above a die; beneath it; and at the foot of the column under a sheet
        assert!(s.lay(aa, Lay::On(b, 3)) && sound(&s));
        assert_eq!((s.dice[aa].parent, s.level(aa), s.level(0), s.level(b)), (Some((b, 3)), 2, 0, 1));
        assert!(s.lay(aa, Lay::Above(a)) && sound(&s));
        assert_eq!((s.column(a), s.kid(0, 0), s.level(aa), s.level(a)), (vec![aa, a], Some(aa), 1, 1));
        assert!(!s.can_lay(aa, Lay::Above(a)) && s.lay(aa, Lay::Beneath(a)) && sound(&s));
        assert_eq!(s.column(a), vec![a, aa]);
        assert!(s.lay(b, Lay::On(0, 0)) && sound(&s));
        assert_eq!((s.column(a), s.kid(0, 2)), (vec![a, aa, b], None));
        assert!(s.lay(b, Lay::Above(aa)) && sound(&s));
        assert_eq!(s.column(a), vec![a, b, aa]);
        // an empty die that came to be under a sheet that was looked at is in nobody's way
        let empty = s.ensure_child(0, slot_of(4, 0));
        assert!(s.lay(b, Lay::On(0, 4)) && sound(&s));
        assert_eq!(s.column(b), vec![b, empty]);
        assert!(!s.can_lay(b, Lay::On(0, 4)) && s.lay(b, Lay::Above(aa)));
        let into = s.ensure_child(a, slot_of(5, 0));
        s.move_in(b, 5);
        assert!(sound(&s));
        assert_eq!((s.column(b), s.level(b)), (vec![b, into], 2));
        // above the outermost die: a die comes to be around it first
        let n = s.new_die(Lay::Above(0));
        assert!(sound(&s) && s.dice[n].bare());
        assert_eq!((s.column(0), s.level(n), s.level(0), s.level(a)), (vec![n, 0], 0, 0, 1));
        // back to where they lay
        s.restore(&before);
        assert!(sound(&s));
        assert_eq!(lie(&s), then);
        // a sheet and its die go to another sheet, and what was there comes back
        assert!(!s.can_swap((0, 0), (a, 1)) && !s.can_swap((aa, 4), (0, 0)) && !s.can_swap((b, 1), (b, 1)));
        assert!(s.swap_sheets((0, 0), (b, 1)) && sound(&s));
        assert_eq!((on(&s, "zero"), on(&s, "three"), s.dice[a].parent, s.kid(0, 0)), (Some(b), Some(0), Some((b, 1)), None));
        assert!(s.swap_sheets((b, 1), (b, 4)) && sound(&s));
        assert_eq!((s.dice[b].faces[4].blocks.len(), s.dice[a].parent), (1, Some((b, 4))));
        s.restore(&before);
        assert_eq!((lie(&s), on(&s, "zero"), on(&s, "three")), (then, Some(0), Some(b)));
    }

    #[test]
    fn a_die_is_taken_away_and_comes_back() {
        let mut s = Store::new();
        let a = s.ensure_child(0, slot_of(0, 0));
        let b = s.ensure_below(a);
        let c = s.ensure_below(b);
        let bb = s.ensure_child(b, slot_of(1, 0));
        for (d, t) in [(0, "zero"), (a, "one"), (b, "two"), (bb, "in two"), (c, "three")] {
            s.add_block(d, 0, 0.1, 0.1, 0.2, 0.02, t);
        }
        s.dice[bb].name = "Inner".into();
        let before = s.snapshot(None);
        assert_eq!((s.holds(b), s.holds(0), s.can_remove(0)), (2, 5, false));
        assert!(s.remove(b) && sound(&s));
        // the column closes ranks; what is empty is not saved
        assert_eq!((s.column(a), s.all_blocks().count(), s.dice[bb].name.as_str(), s.level(c), s.hollow(b)), (vec![a, c, b], 3, "", 1, true));
        assert!(s.remove(c) && sound(&s));
        assert_eq!(s.column(a)[..2], [a, b]);
        assert_eq!(s.column(a).len(), 2);
        let text = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        assert!(sound(&back));
        assert_eq!((back.dice.len(), back.all_blocks().count()), (2, 2));
        s.restore(&before);
        assert!(sound(&s));
        assert_eq!((s.column(a), s.all_blocks().count(), s.dice[bb].name.as_str()), (vec![a, b, c], 5, "Inner"));
        // a new die has a name before it has anything else, and is saved with it
        let n = s.new_die(Lay::On(bb, 2));
        s.dice[n].name = "Trip".into();
        let text = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (back, _) = Store::from_json(&json::parse(&text).unwrap()).unwrap();
        assert_eq!(back.dice.iter().filter(|d| d.name == "Trip" && d.parent.is_some()).count(), 1);
        assert_eq!((s.free_well(bb), s.free_sheet(bb)), (0, Some(1)));
    }

    #[test]
    fn dice_lie_beneath_dice_as_large_as_they_are() {
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "top");
        // beneath the first die of all: a die comes to be around both
        let b = s.ensure_below(0);
        let c = s.ensure_below(b);
        let d = s.ensure_below(c);
        assert_eq!(s.ensure_below(0), b);
        let p = s.dice[0].parent.unwrap();
        assert!(s.dice[p.0].parent.is_none() && s.dice.iter().filter(|x| x.parent.is_none()).count() == 1);
        assert_eq!((s.dice[b].parent, s.dice[c].parent, s.kid(p.0, p.1)), (Some(p), Some(p), Some(0)));
        assert_eq!((s.rank(0), s.rank(b), s.rank(c), s.top(c), s.column(b)), (0, 1, 2, 0, vec![0, b, c, d]));
        // as large as the one above, and a step further down under the paper: exactly beneath it
        let (ab, ac) = (s.rel(b, 0), s.rel(c, 0));
        assert!((ab.k - 1.0).abs() < 1e-9 && (ac.k - 1.0).abs() < 1e-9);
        assert!((ab.t - v3(0.0, 0.0, -COLUMN_STEP)).len() < 1e-9 && (ac.t - v3(0.0, 0.0, -2.0 * COLUMN_STEP)).len() < 1e-9, "{:?} {:?}", ab.t, ac.t);
        // the one above is turned in its well: the one beneath stays where it is, and as it lies
        let before = s.rel(b, p.0);
        s.dice[0].rot = Quat::from_m3(&M3::rot(v3(0.0, 1.0, 0.0), std::f64::consts::FRAC_PI_2));
        let after = s.rel(b, p.0);
        assert!((before.t - after.t).len() < 1e-9 && (before.m.mul_v(v3(1.0, 2.0, 3.0)) - after.m.mul_v(v3(1.0, 2.0, 3.0))).len() < 1e-9);
        s.dice[0].rot = Quat::I;
        // a place is told down the column, and found again
        assert_eq!((s.place(b), s.place(c)), ((0, vec![BENEATH]), (0, vec![BENEATH, BENEATH])));
        let inner = s.ensure_child(c, 2);
        let under = s.ensure_below(inner);
        assert_eq!(s.place(under), (0, vec![BENEATH, BENEATH, 2, BENEATH]));
        let mut t = Store::new();
        let there = t.die_at(&s.place(under));
        assert_eq!(t.place(there), s.place(under));
        assert_eq!(s.inner(c), vec![inner, under]);
        // saved and opened: the column is there - the third die, which carries something,
        // and the empty second it lies beneath; the empty one at its foot is not kept
        s.add_block(c, 1, 0.1, 0.1, 0.2, 0.02, "third");
        s.add_block(under, 0, 0.1, 0.1, 0.2, 0.02, "under");
        let (back, _) = Store::from_json(&json::parse(&s.to_json(&cam, "")).unwrap()).unwrap();
        let col = back.column(0);
        assert_eq!(col.len(), 3, "{:?}", col);
        assert!(back.dice[col[1]].is_empty() && back.dice[col[2]].faces[1].blocks[0].text == "third");
        let deep = back.inner(col[2]);
        assert_eq!(deep.len(), 2);
        assert_eq!(back.dice[deep[1]].faces[0].blocks[0].text, "under");
        assert!((back.rel(col[2], 0).t - v3(0.0, 0.0, -2.0 * COLUMN_STEP)).len() < 1e-9);
        // a die taken out with all that lies in it takes the columns in its wells along
        let part = s.subtree(c);
        assert_eq!(part.inner(0).len(), 2);
        assert_eq!(part.dice[part.inner(0)[1]].faces[0].blocks[0].text, "under");
        // two dice in one well, and neither beneath the other: no notebook
        let bad = s.to_json(&cam, "").replacen("\"a\":", "\"x\":", 1);
        assert!(Store::from_json(&json::parse(&bad).unwrap()).is_none());
    }

    #[test]
    fn a_note_with_nothing_in_it_is_no_note() {
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let mut s = Store::new();
        let one = s.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "one");
        let none = s.add_block(0, 0, 0.5, 0.4, 0.2, 0.02, "");
        let blank = s.add_block(0, 2, 0.5, 0.4, 0.2, 0.02, " \n ");
        // as it was before the note was begun, and with it: for undo
        let before = { let mut t = Store::new(); t.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "one"); t };
        // saved with the caret in a note just begun, and opened again: the note is not there
        let (back, _) = Store::from_json(&json::parse(&s.to_json(&cam, "")).unwrap()).unwrap();
        assert_eq!(back.dice[0].faces[0].blocks.iter().map(|b| b.id).collect::<Vec<_>>(), vec![one]);
        assert!(back.dice[0].faces[2].blocks.is_empty());
        // while it is written in it stays, whatever else goes
        let mut t = Store::from_json(&json::parse(&before.to_json(&cam, "")).unwrap()).unwrap().0;
        let kept = t.add_block(0, 0, 0.5, 0.4, 0.2, 0.02, "");
        t.add_block(0, 1, 0.5, 0.4, 0.2, 0.02, "");
        assert_eq!(t.drop_empty(Some(kept)), 1);
        assert_eq!(t.dice[0].faces[0].blocks.len(), 2);
        assert_eq!(t.drop_empty(None), 1);
        assert_eq!(t.dice[0].faces[0].blocks.len(), 1);
        // ... and here both go, and nothing else
        assert_eq!(s.drop_empty(None), 2);
        assert_eq!(s.drop_empty(None), 0);
        assert_eq!(s.dice[0].faces[0].blocks.iter().map(|b| b.id).collect::<Vec<_>>(), vec![one]);
        let _ = (none, blank);
        // what is left is the notebook as it was before the empty note was begun
        let mut u = Store::new();
        u.add_block(0, 0, 0.1, 0.1, 0.2, 0.02, "one");
        let snap = u.snapshot(None);
        assert!(u.is_as(&snap));
        u.add_block(0, 0, 0.5, 0.4, 0.2, 0.02, "");
        assert!(!u.is_as(&snap));
        u.drop_empty(None);
        assert!(u.is_as(&snap));
    }

    #[test]
    fn rough_shapes_are_made_straight() {
        // a wobbly line
        let line: Vec<_> = (0..=20).map(|i| (i as f64 * 0.01, 0.3 + if i % 2 == 0 { 0.002 } else { -0.002 }, 1.0)).collect();
        let s = straighten(&line);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].0, s[1].0), (0.0, 0.2));
        // a rough circle, not quite closed
        let circle: Vec<_> = (0..=38).map(|i| i as f64 / 40.0 * std::f64::consts::TAU).map(|a| (0.5 + (0.1 + 0.006 * (a * 5.0).sin()) * a.cos(), 0.5 + (0.1 + 0.006 * (a * 5.0).sin()) * a.sin(), 1.0)).collect();
        let s = straighten(&circle);
        assert_eq!(s.len(), 57);
        let r: Vec<f64> = s.iter().map(|p| (p.0 - s.iter().map(|q| q.0).sum::<f64>() / 57.0).hypot(p.1 - 0.5)).collect();
        assert!(r.iter().all(|x| (x - r[0]).abs() < 0.01), "{r:?}");
        // a rough rectangle
        let mut rect = Vec::new();
        for i in 0..=10 {
            rect.push((0.1 + i as f64 * 0.03, 0.1 + 0.003 * (i as f64).sin(), 1.0));
        }
        for i in 1..=10 {
            rect.push((0.4 + 0.003 * (i as f64).cos(), 0.1 + i as f64 * 0.02, 1.0));
        }
        for i in 1..=10 {
            rect.push((0.4 - i as f64 * 0.03, 0.3 + 0.003 * (i as f64).sin(), 1.0));
        }
        for i in 1..=9 {
            rect.push((0.1 + 0.003 * (i as f64).cos(), 0.3 - i as f64 * 0.02, 1.0));
        }
        let s = straighten(&rect);
        assert_eq!(s.len(), 5, "{s:?}");
        assert_eq!(s[0], s[4]);
        // a triangle
        let mut tri = Vec::new();
        for i in 0..=10 {
            let t = i as f64 / 10.0;
            tri.push((0.1 + 0.2 * t, 0.4 - 0.3 * t, 1.0));
        }
        for i in 1..=10 {
            let t = i as f64 / 10.0;
            tri.push((0.3 + 0.2 * t, 0.1 + 0.3 * t, 1.0));
        }
        for i in 1..=10 {
            let t = i as f64 / 10.0;
            tri.push((0.5 - 0.4 * t, 0.4, 1.0));
        }
        let s = straighten(&tri);
        assert_eq!(s.len(), 4, "{s:?}");
        // handwriting stays as it is
        let scrawl: Vec<_> = (0..60).map(|i| (i as f64 * 0.004, 0.5 + 0.03 * (i as f64 * 0.9).sin(), 1.0)).collect();
        assert_eq!(straighten(&scrawl).len(), 60);
        // and the colour of a line is kept
        let mut st = Store::new();
        let mut k = Stroke::from_points(7, &line, 0.003);
        k.c = 9;
        st.dice[0].faces[0].strokes.push(k);
        let cam = CamState { base: 0, q: crate::geom::Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let (t, _) = Store::from_json(&crate::json::parse(&st.to_json(&cam, "x")).unwrap()).unwrap();
        assert_eq!(t.dice[0].faces[0].strokes[0].c, 9);
    }

    fn sample() -> Store {
        let mut s = Store::new();
        let a = s.add_block(0, 0, 0.1, 0.1, 0.5, 0.02, "# Alpha\nsee [[Beta]] and ![[doodle]] and [[Nowhere]]\n## Part\nmore");
        let c = s.ensure_child(0, 5);
        let b = s.add_block(c, 2, 0.2, 0.2, 0.5, 0.02, "# Beta\nback to [[alpha]] ((b1)) #Part");
        assert_eq!((a, b), (1, 2));
        let id = s.id();
        let mut st = Stroke::from_points(id, &[(0.5, 0.5, 1.0), (0.6, 0.55, 0.5), (0.7, 0.5, 1.5)], 0.004);
        let g = s.id();
        st.g = g;
        s.dice[0].faces[1].strokes.push(st);
        s.sketches.insert(g, Sketch { name: "Doodle".into(), links: vec!["Beta".into()] });
        s.touch();
        s
    }

    #[test]
    fn index_links_and_backlinks() {
        let s = sample();
        let ix = Index::build(&s);
        let alpha = ix.resolve("ALPHA").unwrap();
        let beta = ix.resolve("beta").unwrap();
        assert!(matches!(alpha, Target::Block { die: 0, face: 0, id: 1, off: 0 }));
        assert!(matches!(beta, Target::Block { face: 2, id: 2, .. }));
        assert!(matches!(ix.resolve("doodle"), Some(Target::Sketch { die: 0, face: 1, .. })));
        assert!(matches!(ix.resolve("^b2"), Some(Target::Block { id: 2, .. })));
        assert!(matches!(ix.resolve("^b2.17"), Some(Target::Block { id: 2, off: 17, .. })));
        assert!(matches!(ix.resolve("part"), Some(Target::Block { id: 1, off, .. }) if off > 0));
        assert!(ix.resolve("Nowhere").is_none());
        // Beta is linked from the block Alpha and from the sketch
        let back = ix.backlinks(&beta);
        assert_eq!(back.len(), 2);
        assert!(back.iter().any(|&i| matches!(ix.links[i].from, Origin::Sketch { .. })));
        // Alpha is linked three times from Beta: by name, by block reference, by tag of its section
        assert_eq!(ix.backlinks(&alpha).len(), 3);
        let embeds: Vec<_> = ix.links.iter().filter(|l| l.embed).collect();
        assert_eq!(embeds.len(), 1);
        assert!(embeds[0].to.is_some());
    }

    #[test]
    fn a_name_that_several_notes_bear() {
        let mut s = Store::new();
        let a = s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Berlin\nthe city\n## Food");
        let b = s.add_block(0, 1, 0.1, 0.1, 0.3, 0.02, "# berlin\nthe song\n## Berlin");
        let c = s.add_block(0, 2, 0.1, 0.1, 0.3, 0.02, "see [[Berlin]] and [[Food]], [[^b2|the song]]\n![[Berlin]]");
        // a heading gives way to a title, wherever they lie
        let d = s.add_block(0, 3, 0.1, 0.1, 0.3, 0.02, "# Cities\n## Rome\n## Berlin");
        let e = s.add_block(0, 4, 0.1, 0.1, 0.3, 0.02, "# Rome");
        let f = s.add_block(0, 5, 0.1, 0.1, 0.3, 0.02, "# Meals\n## Food\n## Food");
        s.touch();
        let ix = Index::build(&s);
        let ids = |v: &[Target]| v.iter().map(|t| if let Target::Block { id, .. } = t { *id } else { 0 }).collect::<Vec<_>>();
        assert_eq!(ids(ix.shared_by(" BERLIN")), [a, b]);
        assert_eq!(ids(&ix.bearers("rome")), [e]);
        assert!(ix.shared_by("rome").is_empty());
        assert_eq!(ids(ix.shared_by("food")), [a, f]);
        assert_eq!(ids(&ix.bearers("nowhere")), [0u32; 0]);
        // what is found by its name: each note once
        assert_eq!(ix.titles.iter().filter(|t| t.0.to_lowercase() == "berlin").count(), 2);
        assert_eq!(ids(&ix.titles.iter().filter(|t| t.0 == "Rome").map(|t| t.1).collect::<Vec<_>>()), [e]);
        // the link is known at both notes; what is shown is the first, and is known there only
        let at = |id| ix.backlinks(&Target::Block { die: 0, face: 0, id, off: 0 }).into_iter().map(|i| &ix.links[i]).collect::<Vec<_>>();
        assert_eq!((at(a).iter().filter(|l| l.embed).count(), at(a).iter().filter(|l| l.name == "Berlin").count()), (1, 2));
        assert_eq!((at(b).iter().filter(|l| l.embed).count(), at(b).iter().filter(|l| l.name == "Berlin").count()), (0, 1));
        assert!(at(b).iter().any(|l| l.name == "^b2") == (b == 2));
        assert_eq!(ix.links.iter().filter(|l| !l.again).count(), 4);
        assert!(at(c).is_empty() && at(d).is_empty());
    }

    #[test]
    fn a_link_by_number_goes_along_when_its_note_gets_another_one() {
        let base = Store::new();
        let (mut mine, mut theirs) = (Store::new(), Store::new());
        let m = mine.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Mine");
        let t = theirs.add_block(0, 0, 0.5, 0.5, 0.3, 0.02, "# Theirs");
        assert_eq!(m, t);
        theirs.add_block(0, 0, 0.5, 0.7, 0.3, 0.02, &format!("see [[^b{t}|Theirs]]"));
        mine.merge(Some(&base), &theirs);
        let all = &mine.dice[0].faces[0].blocks;
        let now = all.iter().find(|b| b.text == "# Theirs").unwrap().id;
        assert!(now != t && all.iter().any(|b| b.text == format!("see [[^b{now}|Theirs]]")), "{:?}", all.iter().map(|b| (b.id, &b.text)).collect::<Vec<_>>());
    }

    #[test]
    fn threads_out_of_sight_are_kept_with_the_notebook() {
        let mut s = sample();
        let cam = CamState { base: 0, q: Quat::axis(v3(0.0, 1.0, 0.0), 0.0), k: 1.0, tx: 0.0, ty: 0.0 };
        assert!(!s.to_json(&cam, "x").contains("unthreaded"));
        s.unthreaded = true;
        let (t, _) = Store::from_json(&json::parse(&s.to_json(&cam, "x")).unwrap()).unwrap();
        assert!(t.unthreaded);
    }

    #[test]
    fn json_round_trip_is_a_fixed_point() {
        let mut s = sample();
        s.ensure_child(0, 4); // untouched, must not be written
        let cam = CamState { base: 1, q: Quat::axis(v3(1.0, 2.0, 3.0), 0.3), k: 0.7, tx: 0.01, ty: -0.2 };
        let a = s.to_json(&cam, "x");
        assert!(!a.contains('<'));
        let (t, c) = Store::from_json(&json::parse(&a).unwrap()).unwrap();
        assert_eq!(t.dice.len(), 2);
        let b = t.to_json(&c.unwrap(), "x");
        assert_eq!(a, b);
        assert_eq!(t.dice[1].parent, Some((0, 5)));
        assert_eq!(t.kid(0, 5), Some(1));
        assert_eq!(t.next, s.next);
        assert_eq!(t.dice[0].faces[1].strokes[0].pts, s.dice[0].faces[1].strokes[0].pts);
    }

    #[test]
    fn sheets_know_when_they_were_written_and_by_whom() {
        let mut s = Store::new();
        s.settle();
        assert_eq!(s.stamp(100.0, "ada"), 0);
        let id = s.add_block(0, 2, 0.1, 0.1, 0.3, 0.02, "# First");
        s.touch();
        assert_eq!(s.stamp(1000.5, "ada"), 1);
        let m = s.dice[0].faces[2].meta.clone();
        assert_eq!((m.created, m.modified, m.creator.as_str(), m.modifier.as_str()), (1000.5, 1000.5, "ada", "ada"));
        // nothing changed: nothing written; a change by somebody else: theirs
        assert_eq!(s.stamp(2000.0, "bo"), 0);
        s.set_text(0, 2, id, "# First\nand more");
        assert_eq!(s.stamp(3000.0, "bo"), 1);
        let m = s.dice[0].faces[2].meta.clone();
        assert_eq!((m.created, m.modified, m.creator.as_str(), m.modifier.as_str()), (1000.5, 3000.0, "ada", "bo"));
        assert_eq!(s.dice[0].faces[1].meta, Meta::default());
        // it goes into the file and comes back out of it
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let copy = |s: &Store| Store::from_json(&json::parse(&s.to_json(&cam, "")).unwrap()).unwrap().0;
        let json = s.to_json(&cam, "");
        assert!(json.contains("\"m\":[1000,3000,\"ada\",\"bo\"]"), "{json}");
        let mut back = copy(&s);
        assert_eq!(back.dice[0].faces[2].meta, Meta { created: 1000.0, modified: 3000.0, creator: "ada".into(), modifier: "bo".into() });
        // what is taken as it is - a notebook just opened - is nobody's change
        back.settle();
        assert_eq!(back.stamp(4000.0, "cy"), 0);
        // undo takes back what was known then; putting how it works aside changes nothing
        let snap = s.snapshot(None);
        s.set_text(0, 2, id, "# First");
        s.stamp(5000.0, "cy");
        s.restore(&snap);
        s.settle();
        assert_eq!(s.dice[0].faces[2].meta.modifier, "bo");
        s.add_block(0, 2, 0.5, 0.5, 0.3, 0.02, "about it #workings");
        s.stamp(6000.0, "bo");
        s.hide(&Default::default(), &Default::default());
        s.settle();
        assert_eq!(s.stamp(7000.0, "cy"), 0);
        s.show();
        s.settle();
        assert_eq!(s.dice[0].faces[2].meta.modified, 6000.0);
        // a click on the paper - a note with nothing in it yet - is no change; its first word is
        let mut blank = Store::new();
        blank.settle();
        let e = blank.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "");
        assert_eq!(blank.stamp(100.0, "ada"), 0);
        assert_eq!(blank.dice[0].faces[0].meta, Meta::default());
        blank.set_text(0, 0, e, "a");
        assert_eq!(blank.stamp(200.0, "ada"), 1);
        assert_eq!(blank.dice[0].faces[0].meta.created, 200.0);
        // an old sheet, of which nothing is known, is changed - not begun - today
        let mut old = Store::new();
        let o = old.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "old");
        old.settle();
        old.set_text(0, 0, o, "older");
        old.stamp(8000.0, "ada");
        assert_eq!((old.dice[0].faces[0].meta.created, old.dice[0].faces[0].meta.modified), (0.0, 8000.0));
        // a sheet wiped clean is a new sheet
        old.dice[0].faces[0].blocks.clear();
        old.stamp(9000.0, "ada");
        assert_eq!(old.dice[0].faces[0].meta, Meta::default());
        // two copies: begun when it was first begun, changed when it was last changed
        let (mut mine, mut theirs) = (copy(&s), copy(&s));
        theirs.settle();
        theirs.set_text(0, 2, id, "# First, theirs");
        theirs.stamp(9500.0, "dee");
        mine.merge(Some(&s), &theirs);
        assert!(mine.dice[0].faces[2].blocks.iter().any(|b| b.text == "# First, theirs"));
        assert_eq!((mine.dice[0].faces[2].meta.modified, mine.dice[0].faces[2].meta.modifier.as_str(), mine.dice[0].faces[2].meta.creator.as_str()), (9500.0, "dee", "ada"));
    }

    #[test]
    fn how_it_works_goes_out_of_sight_and_comes_back() {
        let mut s = Store::new();
        let own = s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# What this is");
        let mine = s.add_block(0, 0, 0.5, 0.1, 0.3, 0.02, "# Mine #tag");
        let tagged = s.add_block(0, 1, 0.1, 0.1, 0.3, 0.02, "the machine room #workings\n```module\nkubushka.macro('x', () => 1);\n```");
        let kid = s.ensure_child(0, 2);
        s.dice[kid].faces[3].tags = "workings".into();
        let deep = s.add_block(kid, 3, 0.1, 0.1, 0.3, 0.02, "on a sheet of workings");
        let before = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let snap = s.snapshot(None);
        let notes: std::collections::HashSet<u64> = [text_key("# What this is")].into_iter().collect();
        let n = s.hide(&notes, &Default::default());
        assert_eq!(n, 3);
        assert!(s.plain && s.aside_count() == 3);
        // only what is not of the workings is on the sheets; all of it is still in the notebook
        let seen: Vec<u32> = s.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).map(|b| b.id).collect();
        assert_eq!(seen, vec![mine]);
        let mut all: Vec<u32> = s.all_blocks().map(|b| b.id).collect();
        all.sort();
        assert_eq!(all, vec![own, mine, tagged, deep]);
        assert!(s.dice[kid].faces[3].blocks.is_empty() && !s.dice[kid].bare());
        // it goes through a file and back, die by die and sheet by sheet
        let json = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (mut back, _) = Store::from_json(&crate::json::parse(&json).unwrap()).unwrap();
        assert!(back.plain && back.aside_count() == 3 && back.dice.len() == s.dice.len());
        assert!(back.next > deep);
        assert_eq!(back.show(), 3);
        assert!(!back.plain && back.aside_count() == 0);
        assert_eq!(back.block(kid, 3, deep).map(|b| b.text.as_str()), Some("on a sheet of workings"));
        assert_eq!(back.block(0, 0, own).map(|b| b.x), Some(0.1));
        // hiding twice hides nothing more; and undo brings back what was there before
        assert_eq!(s.hide(&notes, &Default::default()), 0);
        let hidden = s.snapshot(Some(&snap));
        s.restore(&snap);
        assert!(!s.plain && s.aside_count() == 0);
        let after = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        assert_eq!(after.split("\"next\"").nth(1), before.split("\"next\"").nth(1));
        s.restore(&hidden);
        assert!(s.plain && s.aside_count() == 3);
    }

    /// A die that holds nothing but how the notebook works goes out of sight with it - and
    /// with it every die within. One that holds something of the reader's, anywhere in it, stays.
    #[test]
    fn dice_of_workings_only_are_closed_while_it_is_out_of_sight() {
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.3, 0.02, "# Mine");
        // a shelf of workings with a die within; a die of the reader's; one with workings above and the reader's within; one nobody wrote on
        let shelf = s.ensure_child(0, 5);
        s.add_block(shelf, 0, 0.1, 0.1, 0.3, 0.02, "an index #workings");
        let book = s.ensure_child(shelf, 0);
        s.add_block(book, 2, 0.1, 0.1, 0.3, 0.02, "a file #workings");
        let page = s.ensure_child(book, 2);
        let own = s.ensure_child(0, 1);
        s.add_block(own, 0, 0.1, 0.1, 0.3, 0.02, "# Also mine");
        let mixed = s.ensure_child(0, 2);
        s.add_block(mixed, 0, 0.1, 0.1, 0.3, 0.02, "explained #workings");
        let within = s.ensure_child(mixed, 3);
        s.add_block(within, 0, 0.1, 0.1, 0.3, 0.02, "mine, deep down");
        let blank = s.ensure_child(0, 3);
        let all = [0, shelf, book, page, own, mixed, within, blank];
        assert!(all.iter().all(|&d| !s.closed(d)), "nothing is closed while everything is shown");
        s.hide(&Default::default(), &Default::default());
        let closed: Vec<usize> = all.iter().copied().filter(|&d| s.closed(d)).collect();
        assert_eq!(closed, vec![shelf, book]);
        // (where one stands, deep in what went: the well to come out at is the outermost one that is closed)
        assert_eq!(s.closed_around(page), Some((0, 5)));
        assert_eq!(s.closed_around(book), Some((0, 5)));
        assert_eq!(s.closed_around(within), None);
        assert_eq!(s.closed_around(0), None);
        // written on, a die is the reader's - and what holds it is open again
        s.add_block(book, 4, 0.1, 0.1, 0.3, 0.02, "a remark of mine");
        assert!(!s.closed(shelf) && !s.closed(book));
        s.dice[book].faces[4].blocks.clear();
        assert!(s.closed(shelf));
        // through a file and back, it is closed as before; shown again, nothing is
        let json = s.to_json(&CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 }, "");
        let (mut back, _) = Store::from_json(&crate::json::parse(&json).unwrap()).unwrap();
        let shelf2 = back.kid(0, 5).unwrap();
        assert!(back.closed(shelf2) && back.closed(back.kid(shelf2, 0).unwrap()));
        back.show();
        assert!((0..back.dice.len()).all(|d| !back.closed(d)));
    }

    #[test]
    fn snapshots_restore_content() {
        let mut s = sample();
        let snap = s.snapshot(None);
        s.set_text(0, 0, 1, "changed");
        s.dice[0].faces[1].strokes.clear();
        s.sketches.clear();
        s.add_block(0, 3, 0.0, 0.0, 0.1, 0.01, "new");
        s.restore(&snap);
        assert!(s.block(0, 0, 1).unwrap().text.starts_with("# Alpha"));
        assert_eq!(s.dice[0].faces[1].strokes.len(), 1);
        assert!(s.dice[0].faces[3].blocks.is_empty());
        assert_eq!(s.sketches.len(), 1);
    }

    #[test]
    fn dice_relations() {
        let mut s = Store::new();
        let a = s.ensure_child(0, 3);
        let b = s.ensure_child(a, 5);
        let c = s.ensure_child(0, 2);
        let p = v3(0.1, -0.2, 0.3);
        // going from b to c directly equals going up to the root and down again
        let via = s.rel(0, c).apply(s.rel(b, 0).apply(p));
        assert!((s.rel(b, c).apply(p) - via).len() < 1e-12);
        assert!((s.rel(c, b).apply(s.rel(b, c).apply(p)) - p).len() < 1e-9);
        assert!(s.is_ancestor(0, b) && s.is_ancestor(a, b) && !s.is_ancestor(c, b) && !s.is_ancestor(b, b));
        // the world can grow outwards
        let top = s.ensure_parent(0, Quat::axis(v3(0.0, 1.0, 0.0), 0.5));
        assert_eq!(s.dice[0].parent, Some((top, 0)));
        assert!(s.is_ancestor(top, b));
        assert_eq!(s.ensure_parent(0, Quat::I), top);
    }

    #[test]
    fn sections_and_first_lines() {
        let t = "# A\nintro\n## B\nbody\n### C\ndeep\n## D\nend";
        let off = t.find("## B").unwrap() as u32;
        assert_eq!(section(t, off), "## B\nbody\n### C\ndeep");
        assert_eq!(section(t, 0), t);
        assert_eq!(first_line("\n  - **bold** [[x]] thing", 40), "bold x thing");
        assert_eq!(first_line("see [[^b1|it]], [[A|*b*]] and [[c]] | [[d", 40), "see it, b and c | d");
        assert_eq!(first_line("## A very long heading indeed", 10), "A very lo…");
        assert_eq!(split_range("$:/src/lib.rs:3-4"), ("$:/src/lib.rs", Some((3, 4))));
        assert_eq!(split_range("$:/src/lib.rs"), ("$:/src/lib.rs", None));
        assert_eq!(lines_of("a\nb\nc\nd\n", Some((2, 3))), "b\nc");
        assert_eq!(lines_of("a\nb\n", None), "a\nb");
    }

    #[test]
    fn strokes_quantise_and_measure() {
        let s = Stroke::from_points(1, &[(0.2, 0.2, 1.0), (0.2, 0.2, 1.0), (0.3, 0.2, 1.0)], 0.008);
        assert_eq!(s.pts.len(), 2);
        let (x, y) = s.pt(1);
        assert!((x - 0.3).abs() < 0.001 && (y - 0.2).abs() < 1e-9);
        assert!(s.dist(0.25, 0.21) < 0.011 && s.dist(0.25, 0.21) > 0.009);
        let b = s.bbox();
        assert!(b.0 < 0.2 && b.2 > 0.3);
    }

    /// The name of a die and the title of a sheet are kept in the file, come back with undo,
    /// and go along into another notebook.
    #[test]
    fn names_of_dice_and_titles_of_sheets() {
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        let again = |s: &Store| Store::from_json(&json::parse(&s.to_json(&cam, "")).unwrap()).unwrap().0;
        let mut s = Store::new();
        s.add_block(0, 0, 0.1, 0.1, 0.5, 0.02, "# Outer");
        let kid = s.ensure_child(0, 2);
        s.add_block(kid, 1, 0.1, 0.1, 0.5, 0.02, "# Inner");
        let before = s.snapshot(None);
        s.dice[kid].name = "The \"inner\" die".into();
        s.dice[kid].faces[4].title = "Nothing on it yet".into();
        assert!(!s.is_as(&before) && !s.dice[kid].faces[4].is_empty());
        let after = s.snapshot(Some(&before));
        let back = again(&s);
        assert!(back.same_notes(&s) && back.dice[kid].name == "The \"inner\" die" && back.dice[kid].faces[4].title == "Nothing on it yet");
        // a die without a name writes none
        assert!(!again(&Store::new()).to_json(&cam, "").contains("\"n\":"));
        // undo and redo
        s.restore(&before);
        assert!(s.is_as(&before) && s.dice[kid].name.is_empty() && s.dice[kid].faces[4].title.is_empty());
        s.restore(&after);
        assert!(s.is_as(&after) && s.dice[kid].name == "The \"inner\" die");
        // the die by itself, and as another state of the notebook
        assert_eq!(s.subtree(kid).dice[0].name, "The \"inner\" die");
        let mut t = back.subtree(0);
        t.dice[0].name = "Around".into();
        s.take_on(&t);
        assert!(s.dice[0].name == "Around" && s.dice[kid].name == "The \"inner\" die");
        // two copies: a name given in the other comes over, one that was given here stays
        let was = again(&s);
        let (mut mine, mut theirs) = (again(&s), again(&s));
        theirs.dice[kid].name = "Theirs".into();
        theirs.dice[0].faces[0].title = "Their title".into();
        mine.dice[0].name = "Mine".into();
        theirs.dice[0].name = "Also theirs".into();
        mine.merge(Some(&was), &theirs);
        assert_eq!((mine.dice[kid].name.as_str(), mine.dice[0].name.as_str(), mine.dice[0].faces[0].title.as_str()), ("Theirs", "Mine", "Their title"));
        // a die with nothing but a name is kept
        let mut e = Store::new();
        let k = e.ensure_child(0, 3);
        e.dice[k].name = "Alone".into();
        assert!(again(&e).dice.iter().any(|d| d.name == "Alone"));
    }
}
