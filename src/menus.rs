//! The lists that come up over the paper, one inside the other: what is done less often, in
//! groups; the tools of a window too narrow for words; the languages; the sheets of a die -
//! and the menu of a die, which shows in pictures where a die can go.

use crate::app::*;
use crate::geom::*;
use crate::host;
use crate::i18n::{fill, LANGS};
use crate::mark::BOLD;
use crate::model::*;
use crate::tree::{Act, Item, Menu, Page};
use crate::view::{first_shown, ground, ink, night, rrect};

/// The groups under the three dots.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Group {
    Go,
    Add,
    View,
    File,
    /// What the plugins of the notebook have put there.
    Own,
}

// ---------------------------------------------------------------- signs

/// Signs are lines in a square of 24: M goes to a place, L draws a line there, C a curve, O a
/// circle (its middle and its radius), Z closes what was drawn.
pub(crate) mod signs {
    pub const WRITE: &str = "M5 19 L6 15 L15.5 5.5 L18.5 8.5 L9 18 Z M13.5 7.5 L16.5 10.5";
    pub const DRAW: &str = "M4 17 C7 4 10 5 10 12 C10 21 13 19 14.5 13 C16 8 18 8 20 12";
    pub const LASSO: &str = "M8 16 C1 13 4 5 12.5 5 C21 5 22.5 12 16 14.5 C12.5 15.8 8 15 7.5 17.5 C7.2 19.5 9 20.5 11 20";
    pub const BACK: &str = "M20 12 L4.5 12 M11 5.5 L4.5 12 L11 18.5";
    pub const FIND: &str = "O10.5 10.5 6 M15 15 L20 20";
    pub const MIDDLE: &str = "O12 12 5.5 O12 12 1 M12 3 L12 6.5 M12 17.5 L12 21 M3 12 L6.5 12 M17.5 12 L21 12";
    pub const DIE: &str = "M12 3 L19.8 7.5 L19.8 16.5 L12 21 L4.2 16.5 L4.2 7.5 Z M12 12 L19.8 7.5 M12 12 L4.2 7.5 M12 12 L12 21";
    pub const CARDS: &str = "M4 5 L10.5 5 L10.5 10.5 L4 10.5 Z M13.5 5 L20 5 L20 10.5 L13.5 10.5 Z M4 13.5 L10.5 13.5 L10.5 19 L4 19 Z M13.5 13.5 L20 13.5 L20 19 L13.5 19 Z";
    pub const UNDO: &str = "M9 4.5 L4 9.5 L9 14.5 M4 9.5 L14 9.5 C21.5 9.5 21.5 19 14 19 L9 19";
    pub const SAVE: &str = "M12 4 L12 14.5 M7.5 10 L12 14.5 L16.5 10 M4.5 15 L4.5 19.5 L19.5 19.5 L19.5 15";
    pub const MORE: &str = "O5.5 12 1.1 O12 12 1.1 O18.5 12 1.1";
    pub const GO: &str = "M4 12 L19.5 12 M13 5.5 L19.5 12 L13 18.5";
    pub const ADD: &str = "M12 5 L12 19 M5 12 L19 12";
    pub const TALK: &str = "M4 5 L20 5 L20 16 L4 16 Z M12 16 L12 20 M8 20 L16 20";
    pub const REVIEW: &str = "M7 8 L18 8 L18 19 L7 19 Z M4.5 15.5 L4.5 5.5 L15 5.5";
    pub const VIEW: &str = "M3 12 C7.5 5 16.5 5 21 12 C16.5 19 7.5 19 3 12 Z O12 12 2.6";
    pub const FILE: &str = "M6 3.5 L14 3.5 L18.5 8 L18.5 20.5 L6 20.5 Z M14 3.5 L14 8 L18.5 8";
    pub const OWN: &str = "M9 4 C5 4 8 11 4.5 12 C8 13 5 20 9 20 M15 4 C19 4 16 11 19.5 12 C16 13 19 20 15 20";
    pub const RUN: &str = "M8 5 L19 12 L8 19 Z";
    pub const LANGUAGE: &str = "O12 12 8 M4 12 L20 12 M12 4 C7 8 7 16 12 20 M12 4 C17 8 17 16 12 20";
    pub const HELP: &str = "M8.5 9 C8.5 4 15.5 4 15.5 9 C15.5 12 12 11.5 12 15 O12 19 0.6";
    pub const MOVE: &str = "M12 3 L12 21 M3 12 L21 12 M9.5 5.5 L12 3 L14.5 5.5 M9.5 18.5 L12 21 L14.5 18.5 M5.5 9.5 L3 12 L5.5 14.5 M18.5 9.5 L21 12 L18.5 14.5";
    pub const DELETE: &str = "M5 7 L19 7 M10 7 L10 4 L14 4 L14 7 M7 7 L8 20 L16 20 L17 7 M10.4 10.5 L10.6 16.5 M13.6 10.5 L13.4 16.5";
    pub const OUT: &str = "M14.5 5.5 L8 12 L14.5 18.5";
    pub const IN: &str = "M9.5 5.5 L16 12 L9.5 18.5";
    pub const UP: &str = "M12 20 L12 4.5 M5.5 11 L12 4.5 L18.5 11";
    pub const DOWN: &str = "M12 4 L12 19.5 M5.5 13 L12 19.5 L18.5 13";
    /// Into the die under the middle of a sheet, and out of the one that lies there.
    pub const INTO: &str = "M4 4 L20 4 L20 20 L4 20 Z M9 9 L15 9 L15 15 L9 15 Z";
    pub const OUT_OF: &str = "M11 4 L4 4 L4 20 L20 20 L20 13 M10.5 13.5 L20 4 M14 4 L20 4 L20 10";
    /// To the die beneath this one, and to the one above.
    pub const BENEATH: &str = "M6 3.5 L18 3.5 L18 9.5 L6 9.5 Z M12 12 L12 20.5 M8 16.5 L12 20.5 L16 16.5";
    pub const ABOVE: &str = "M6 14.5 L18 14.5 L18 20.5 L6 20.5 Z M12 12 L12 3.5 M8 7.5 L12 3.5 L16 7.5";
    pub const DAY: &str = "M4.5 6 L19.5 6 L19.5 20 L4.5 20 Z M4.5 10.5 L19.5 10.5 M8.5 3.5 L8.5 7 M15.5 3.5 L15.5 7";
    pub const CLOSER: &str = "O10.5 10.5 6 M15 15 L20 20 M10.5 7.5 L10.5 13.5 M7.5 10.5 L13.5 10.5";
    pub const LINES: &str = "M4.5 6 L13 6 M4.5 12 L19.5 12 M4.5 18 L17 18";
    pub const LINK: &str = "O6 17 2.4 O18 7 2.4 M7.9 15.5 L16.1 8.5";
    pub const CLOSE: &str = "M5 5 L19 19 M19 5 L5 19";
}

/// The steps of a sign: which it is, and its numbers.
fn steps(s: &str) -> Vec<(char, [f64; 6])> {
    let mut out = Vec::new();
    let mut words = s.split_ascii_whitespace();
    while let Some(w) = words.next() {
        let op = w.chars().next().unwrap_or(' ');
        let n = match op {
            'C' => 6,
            'O' => 3,
            'M' | 'L' => 2,
            _ => 0,
        };
        let mut v = [0.0; 6];
        for (k, slot) in v.iter_mut().enumerate().take(n) {
            *slot = if k == 0 { w[1..].parse().ok() } else { words.next().and_then(|x| x.parse().ok()) }.unwrap_or(f64::NAN);
        }
        out.push((op, v));
    }
    out
}

/// A sign in a square of the window. (`turned`: as in a mirror.)
pub(crate) fn sign(s: &str, x: f64, y: f64, side: f64, color: u32, turned: bool) {
    let u = side / 24.0;
    let px = |a: f64| x + if turned { side - a * u } else { a * u };
    let py = |b: f64| y + b * u;
    host::begin();
    for (op, v) in steps(s) {
        match op {
            'M' => host::move_to(px(v[0]), py(v[1])),
            'L' => host::line_to(px(v[0]), py(v[1])),
            'C' => host::cubic_to(px(v[0]), py(v[1]), px(v[2]), py(v[3]), px(v[4]), py(v[5])),
            'O' => host::circle(px(v[0]), py(v[1]), v[2] * u),
            _ => host::close(),
        }
    }
    host::stroke(color, (u * 1.8).clamp(1.2, 2.2));
}

/// The side of a die with its pips, as a small square.
pub(crate) fn die_face(f: usize, x: f64, y: f64, side: f64, on: bool) {
    rrect(x, y, side, side, side * 0.2);
    host::fill(if on { ink(0.95) } else { ground(0.9) });
    host::stroke(ink(0.55), 1.0);
    host::begin();
    for &(a, b) in marks(f) {
        host::circle(x + a * side, y + b * side, side * 0.085);
    }
    host::fill(if on { ground(1.0) } else { ink(0.8) });
}

/// How a die of a picture looks: as its edges alone, where it was, as one that lies there, or as the one it is about.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Look {
    Edges,
    Gone,
    There,
    This,
}

/// A die seen from a corner, `r` from its middle to its corners.
pub(crate) fn cube(x: f64, y: f64, r: f64, look: Look) {
    let c = r * 0.866;
    let p = [(x, y - r), (x + c, y - r / 2.0), (x + c, y + r / 2.0), (x, y + r), (x - c, y + r / 2.0), (x - c, y - r / 2.0)];
    let line = |pts: &[(f64, f64)]| {
        host::begin();
        host::move_to(pts[0].0, pts[0].1);
        for q in &pts[1..] {
            host::line_to(q.0, q.1);
        }
    };
    let sides = [[p[0], p[1], (x, y), p[5]], [p[5], (x, y), p[3], p[4]], [(x, y), p[1], p[2], p[3]]];
    for (i, s) in sides.iter().enumerate() {
        let color = match look {
            Look::Edges | Look::Gone => break,
            Look::There => ground([1.0, 0.8, 0.9][i]),
            Look::This => ink([0.62, 0.95, 0.8][i]),
        };
        line(s);
        host::close();
        host::fill(color);
    }
    if look == Look::Gone {
        host::dash(2.5, 2.5);
    }
    line(&p);
    host::close();
    let (edge, wide) = if look == Look::This { (ground(0.9), 1.0) } else { (ink(0.6), 1.2) };
    host::stroke(edge, wide);
    line(&[p[5], (x, y), p[1]]);
    host::move_to(x, y);
    host::line_to(p[3].0, p[3].1);
    host::stroke(edge, wide);
    host::dash(0.0, 0.0);
}

// ---------------------------------------------------------------- rows

/// What stands before the words of a row.
pub(crate) enum Lead {
    None,
    Sign(&'static str),
    /// A sheet: the pips of its side.
    Sheet(usize),
    /// A level: its number in a frame, as on the sheets.
    Level(String),
}

pub(crate) struct Row {
    pub lead: Lead,
    /// What it shows, and what it is called for whoever cannot see it.
    pub text: String,
    pub said: String,
    pub key: &'static str,
    pub id: BtnId,
    pub on: bool,
    /// It opens another list.
    pub leads: bool,
}

impl Row {
    pub fn new(lead: Lead, text: impl Into<String>, id: BtnId) -> Row {
        let text = text.into();
        Row { lead, said: text.clone(), text, key: "", id, on: false, leads: false }
    }
    fn key(mut self, key: &'static str) -> Row {
        self.key = key;
        self
    }
    pub fn on(mut self, on: bool) -> Row {
        self.on = on;
        self
    }
    fn leads(mut self) -> Row {
        self.leads = true;
        self
    }
    fn said(mut self, said: String) -> Row {
        self.said = said;
        self
    }
}

/// The measures of a list: its writing, how high a row is, and the room at its sides.
#[derive(Clone, Copy)]
struct Size {
    px: f64,
    row: f64,
    pad: f64,
}

impl App {
    fn list_size(&self) -> Size {
        if self.fingers {
            Size { px: 15.5, row: 40.0, pad: 12.0 }
        } else {
            Size { px: 13.5, row: 29.0, pad: 10.0 }
        }
    }

    fn row_width(&mut self, r: &Row, z: Size) -> f64 {
        let lead = match r.lead {
            Lead::None => 0.0,
            _ => z.px * 1.35 + 9.0,
        };
        let key = if r.key.is_empty() { 0.0 } else { self.meas.width(crate::mark::MONO, z.px * 0.72, r.key) + 16.0 };
        lead + self.meas.width(0, z.px, &r.text) + key + if r.leads { z.px + 8.0 } else { 0.0 } + 2.0 * z.pad
    }

    /// Is the hand on this button?
    fn touched_now(&self, id: BtnId, b: (f64, f64, f64, f64)) -> bool {
        if self.fingers {
            self.pressed == Some(id)
        } else {
            let (hx, hy) = self.hover;
            hx >= b.0 && hx <= b.0 + b.2 && hy >= b.1 && hy <= b.1 + b.3
        }
    }

    fn draw_row(&mut self, r: &Row, x: f64, y: f64, w: f64, z: Size) {
        let rtl = self.rtl();
        let side = |a: f64, wide: f64| if rtl { x + w - a - wide } else { x + a };
        if r.on || self.touched_now(r.id, (x, y, w, z.row)) {
            rrect(x, y + 1.0, w, z.row - 2.0, 7.0);
            host::fill(ink(if r.on { 0.95 } else { 0.1 }));
        }
        let dark = |a: f64| if r.on { ground(a) } else { ink(a) };
        let (mut a, mid, s) = (z.pad, y + z.row / 2.0, z.px * 1.35);
        match &r.lead {
            Lead::None => {}
            // (what points somewhere points the way the language reads)
            Lead::Sign(p) => sign(p, side(a, s), mid - s / 2.0, s, dark(0.85), rtl && *p == signs::GO),
            Lead::Sheet(f) => die_face(*f, side(a, s) + 1.0, mid - s / 2.0 + 1.0, s - 2.0, false),
            Lead::Level(n) => {
                let tw = self.meas.width(0, z.px * 0.82, n);
                let fw = (tw + 8.0).max(s);
                let fx = side(a, s) + (s - fw) / 2.0;
                rrect(fx, mid - s * 0.45, fw, s * 0.9, 5.0);
                host::stroke(dark(0.55), 1.0);
                host::font(0, z.px * 0.82);
                host::text(n, fx + (fw - tw) / 2.0, mid + z.px * 0.29, dark(0.85));
            }
        }
        if !matches!(r.lead, Lead::None) {
            a += s + 9.0;
        }
        let mut end = z.pad;
        if r.leads {
            let s = z.px;
            sign(signs::IN, side(w - end - s, s), mid - s / 2.0, s, dark(0.5), rtl);
            end += s + 8.0;
        }
        if !r.key.is_empty() {
            let kpx = z.px * 0.72;
            let kw = self.meas.width(crate::mark::MONO, kpx, r.key);
            host::font(crate::mark::MONO, kpx);
            host::text(r.key, side(w - end - kw, kw), mid + kpx * 0.36, dark(0.5));
            end += kw + 16.0;
        }
        let (label, lw) = self.cut_to(&r.text, 0, z.px, w - a - end + 2.0);
        host::font(self.dir(&label), z.px);
        host::text(&label, side(a, lw), mid + z.px * 0.34, dark(0.95));
        self.ui.push(Btn { x, y, w, h: z.row, id: r.id, label: r.said.clone(), on: r.on });
    }

    /// The ground a list lies on, beside the button it hangs on (its side, its top and its foot): under it,
    /// or - where there is no room - above it. Where the list begins.
    fn draw_ground(&mut self, at: (f64, f64, f64), bw: f64, bh: f64, said: &str) -> (f64, f64) {
        let foot = self.h - 6.0;
        let x = at.0.min(self.w - bw - 6.0).max(6.0);
        let y = if at.2 + 5.0 + bh <= foot { at.2 + 5.0 } else { (at.1 - 5.0 - bh).min(foot - bh).max(6.0) };
        host::xf_id();
        // (it lies over the paper, and casts a little shade there)
        rrect(x + 1.0, y + 3.0, bw, bh, 11.0);
        host::fill(ink(if night() { 0.05 } else { 0.16 }));
        rrect(x, y, bw, bh, 11.0);
        host::fill(ground(1.0));
        host::stroke(ink(0.4), 1.1);
        // (the ground itself takes what falls between the rows)
        self.ui.push(Btn { x, y, w: bw, h: bh, id: BtnId::MenuPaper, label: said.to_string(), on: false });
        (x, y)
    }

    /// The head of a list: what it is of - or, pressed, the way back to the list it was opened from.
    fn draw_head(&mut self, title: &str, back: Option<BtnId>, x: f64, y: f64, w: f64, z: Size) {
        let rtl = self.rtl();
        let side = |a: f64, wide: f64| if rtl { x + w - a - wide } else { x + a };
        let mut a = z.pad;
        if let Some(id) = back {
            if self.touched_now(id, (x, y, w, z.row)) {
                rrect(x, y + 1.0, w, z.row - 2.0, 7.0);
                host::fill(ink(0.1));
            }
            let s = z.px * 1.2;
            sign(signs::OUT, side(a - 4.0, s), y + z.row / 2.0 - s / 2.0, s, ink(0.85), rtl);
            a += s + 2.0;
            self.ui.push(Btn { x, y, w, h: z.row, id, label: format!("‹ {title}"), on: false });
        }
        let (label, lw) = self.cut_to(title, BOLD, z.px, w - a - z.pad);
        host::font(BOLD | self.dir(&label), z.px);
        host::text(&label, side(a, lw), y + z.row / 2.0 + z.px * 0.34, ink(0.8));
        host::begin();
        host::move_to(x + 4.0, y + z.row);
        host::line_to(x + w - 4.0, y + z.row);
        host::stroke(ink(0.18), 1.0);
    }

    /// A list with its head, in as many columns as the window asks for.
    fn draw_list(&mut self, head: Option<(&str, Option<BtnId>)>, rows: &[Row], at: (f64, f64, f64)) {
        if rows.is_empty() {
            return;
        }
        let z = self.list_size();
        let top = if head.is_some() { z.row + 4.0 } else { 0.0 };
        // (as high as there is room above the button or below it)
        let room = (at.1 - 11.0).max(self.h - 11.0 - at.2) - top - 10.0;
        let per = ((room / z.row).floor() as usize).clamp(1, rows.len());
        let cols = rows.len().div_ceil(per);
        let per = rows.len().div_ceil(cols);
        let most = (self.w - 12.0 - 10.0) / cols as f64;
        let mut wide = rows.iter().map(|r| self.row_width(r, z)).fold(if cols == 1 { 150.0 } else { 0.0 }, f64::max);
        if let Some((t, _)) = head {
            wide = wide.max((self.meas.width(BOLD, z.px, t) + 2.0 * z.pad + z.px * 1.6).min(300.0) / cols as f64);
        }
        let wide = wide.min(most);
        let (bw, bh) = (wide * cols as f64 + 10.0, top + per as f64 * z.row + 10.0);
        let (x, y) = self.draw_ground(at, bw, bh, head.map(|t| t.0).unwrap_or(""));
        if let Some((t, back)) = head {
            self.draw_head(t, back, x + 5.0, y + 4.0, bw - 10.0, z);
        }
        for (i, r) in rows.iter().enumerate() {
            let col = if self.rtl() { cols - 1 - i / per } else { i / per };
            self.draw_row(r, x + 5.0 + col as f64 * wide, y + 5.0 + top + (i % per) as f64 * z.row, wide, z);
        }
    }

    /// Where a button is: its side, its top and its foot.
    fn hangs_on(&self, id: BtnId) -> Option<(f64, f64, f64)> {
        self.ui.iter().rev().find(|b| b.id == id).map(|b| (b.x, b.y, b.y + b.h))
    }

    /// Every list that has come up is put away. Was there one?
    pub(crate) fn close_lists(&mut self) -> bool {
        let was = self.more || self.lang_menu || self.tools || self.levels || self.leave_list || self.helping.is_some() || self.versions.is_some() || self.backs.is_some() || self.several.is_some();
        (self.more, self.more_in, self.lang_menu, self.tools, self.levels, self.leave_list) = (false, None, false, false, false, false);
        (self.versions, self.backs, self.several) = (None, None, None);
        self.helping = None;
        was
    }

    // ------------------------------------------------------------ the tools

    /// The tools of a window that has no room for them in words: a row of signs, and the names a finger
    /// that rests on one is told (see `draw_named`). The tools to write with are behind the first of them.
    pub(crate) fn draw_bar(&mut self) -> f64 {
        let u = self.t();
        let tool = match self.tool {
            Tool::Write => (signs::WRITE, u.write),
            Tool::Draw => (signs::DRAW, u.draw),
            Tool::Lasso => (signs::LASSO, u.lasso),
        };
        let unsaved = self.store.rev != self.saved_rev;
        let mut all: Vec<(&'static str, BtnId, &'static str, bool)> = vec![
            (tool.0, BtnId::Tools, tool.1, self.tools || self.tool != Tool::Write),
            (signs::BACK, BtnId::Back, u.back, false),
            (signs::FIND, BtnId::Find, u.find, false),
            (signs::MIDDLE, BtnId::Home, u.home, false),
            (signs::DIE, BtnId::Map, u.overview, self.map),
            (signs::UNDO, BtnId::Undo, u.undo, false),
            (signs::UNDO, BtnId::Redo, u.redo, false),
            (signs::SAVE, BtnId::Save, u.save, false),
            (signs::MORE, BtnId::More, "⋯", self.more || self.lang_menu || self.recording),
        ];
        if self.store.ro {
            all.retain(|b| !matches!(b.1, BtnId::Tools | BtnId::Undo | BtnId::Redo | BtnId::Save));
        }
        let (w, n) = (self.w, all.len() as f64);
        let (high, gap) = (if self.fingers { 42.0 } else { 32.0 }, 4.0);
        let each = ((w - 12.0 + gap) / n - gap).min(if self.fingers { 54.0 } else { 40.0 });
        let y = self.h - self.cover - high - 6.0;
        let x0 = (w - n * (each + gap) + gap) / 2.0;
        host::xf_id();
        for (i, (s, id, label, on)) in all.into_iter().enumerate() {
            let rtl = self.rtl();
            let x = x0 + (each + gap) * if rtl { n - 1.0 - i as f64 } else { i as f64 };
            rrect(x, y, each, high, 9.0);
            host::fill(if on { ink(0.97) } else { ground(0.95) });
            host::stroke(if on { ground(0.5) } else { ink(0.35) }, 1.0);
            let side = (each - 8.0).min(high - 16.0).min(26.0);
            let color = if on { ground(1.0) } else { ink(0.9) };
            let turned = match id {
                BtnId::Back => rtl,
                BtnId::Redo => true,
                _ => false,
            };
            sign(s, x + (each - side) / 2.0, y + (high - side) / 2.0, side, color, turned);
            // (there is something the file does not hold yet: a point beside the sign)
            let label = if id == BtnId::Save && unsaved {
                host::begin();
                host::circle(x + each - 8.0, y + 8.0, 3.0);
                host::fill(ink(0.9));
                format!("{label} •")
            } else {
                label.to_string()
            };
            self.ui.push(Btn { x, y, w: each, h: high, id, label, on });
        }
        y - 7.0
    }

    /// Is this a button that shows a sign, and no word? (What lies in a list is a row with words - but for the
    /// pictures of where a die can go.)
    fn is_sign(&self, b: &Btn) -> bool {
        let listed = || self.ui.iter().any(|g| g.id == BtnId::MenuPaper && b.x >= g.x && b.y >= g.y && b.x + b.w <= g.x + g.w && b.y + b.h <= g.y + g.h);
        match b.id {
            BtnId::Back | BtnId::Find | BtnId::Home | BtnId::Map | BtnId::Save => self.compact && !listed(),
            BtnId::Tools | BtnId::Undo | BtnId::Redo | BtnId::Tree | BtnId::Threads | BtnId::Whole | BtnId::SpaceHome | BtnId::SpaceShown => !listed(),
            BtnId::MenuDo(Act::New(_) | Act::Go(_) | Act::Level(_)) => self.menu.is_some_and(|m| m.page != Page::All),
            _ => false,
        }
    }

    /// A finger that rested on a sign was told what it does - and does nothing when it is lifted.
    /// (Only if it was told: where the page was busy and the name never came up, it did what a finger there does.)
    pub(crate) fn only_named(&self, id: BtnId, ptype: u32) -> bool {
        ptype == 1 && self.hand_t - self.down_t >= NAMED_MS && self.ui.iter().rev().find(|b| b.id == id).is_some_and(|b| b.label == self.named && (self.is_sign(b) || self.explained(b)))
    }

    /// Is what this button does told in a sentence of its own? (Not on the card that tells how a notebook works:
    /// there it stands in the line.)
    fn explained(&self, b: &Btn) -> bool {
        self.helping.is_none() && self.told(b.id).is_some()
    }

    /// What the hand rests on is told: the name of a sign, and what a button does. A finger is told after a moment;
    /// a pointer has the name of a sign at once, and the rest when it has stayed.
    pub(crate) fn draw_named(&mut self) {
        self.named.clear();
        self.telling = "";
        let (hx, hy) = self.hover;
        let on = if self.fingers {
            self.pressed.and_then(|id| self.ui.iter().rev().find(|b| b.id == id)).cloned()
        } else {
            self.ui.iter().rev().find(|b| hx >= b.x && hx <= b.x + b.w && hy >= b.y && hy <= b.y + b.h).cloned()
        };
        // (since when the pointer is on this button; one that has been pressed says no more until it is left)
        if on.as_ref().map(|b| b.id) != self.rest_on.map(|r| r.0) {
            self.rest_on = on.as_ref().map(|b| (b.id, self.now));
        }
        let Some(b) = on.filter(|b| self.is_sign(b) || self.explained(b)) else { return };
        let since = if self.fingers { self.down_at } else { self.rest_on.map_or(self.now, |r| r.1) };
        let left = if self.fingers { NAMED_MS } else { TOLD_MS } - (self.now - since);
        if left > 0.0 && left < 1e9 {
            host::wake(left + 10.0);
        }
        let tell = if left <= 0.0 && self.helping.is_none() { self.told(b.id) } else { None };
        // (what is written on the button itself is not said again - but a finger lies over it)
        let name = self.is_sign(&b) || (self.fingers && tell.is_some());
        if (self.fingers && left > 0.0) || !(name || tell.is_some()) {
            return;
        }
        let (px, pad) = (13.5, 9.0);
        let most = (self.w - 40.0).min(300.0);
        let mut lines: Vec<(String, u8)> = Vec::new();
        if name {
            let bits = if tell.is_some() { BOLD } else { 0 };
            lines.push((self.cut_to(&b.label, bits, px, self.w - 40.0).0, bits));
        }
        if let Some(t) = tell {
            self.telling = t;
            lines.extend(self.fold(t, 0, px, most, 4).into_iter().map(|l| (l, 0)));
        }
        let wide: Vec<f64> = lines.iter().map(|l| self.meas.width(l.1, px, &l.0)).collect();
        let cw = wide.iter().copied().fold(0.0, f64::max) + 2.0 * pad;
        let high = px * 0.84 + lines.len() as f64 * px * 1.36;
        // (over the finger, not under it)
        let x = (b.x + b.w / 2.0 - cw / 2.0).clamp(4.0, (self.w - cw - 4.0).max(4.0));
        let off = if self.fingers { 14.0 } else { 6.0 };
        let y = if b.y - high - off > 4.0 { b.y - high - off } else { b.y + b.h + 6.0 };
        host::xf_id();
        rrect(x, y, cw, high, 8.0);
        host::fill(ink(0.95));
        let rtl = self.rtl();
        for (i, ((l, bits), lw)) in lines.iter().zip(wide).enumerate() {
            host::font(bits | self.dir(l), px);
            host::text(l, if rtl { x + cw - pad - lw } else { x + pad }, y + px * 1.44 + i as f64 * px * 1.36, ground(1.0));
        }
        self.named = b.label;
    }

    // ------------------------------------------------------------ what is done less often

    /// What is under the three dots: first what stands there by itself, then the groups.
    fn more_rows(&mut self) -> (Vec<Row>, Vec<(Group, Vec<Row>)>) {
        let u = self.t();
        let ro = self.store.ro;
        let row = |text: &str, id: BtnId| Row::new(Lead::None, text, id);
        let d = self.die_in_view();
        let mut go = Vec::new();
        let way = |s: &'static str, text: &str, id: BtnId| Row::new(Lead::Sign(s), text, id);
        if self.compact && !ro {
            go.push(way(signs::DAY, u.today, BtnId::Today));
        }
        // (into the die under the sheet in view, and out of the one it is a sheet of: what the wheel and two fingers do)
        if self.can_into() {
            go.push(way(signs::INTO, u.die_into, BtnId::Into).key("I"));
        }
        if self.can_out() {
            go.push(way(signs::OUT_OF, u.die_out, BtnId::Out).key("O"));
        }
        // (down the column of dice, and up - where there is a way)
        if d < self.store.dice.len() && self.map_off() {
            if self.store.below(d).is_some() || !(self.store.dice[d].bare() || ro) {
                go.push(way(signs::BENEATH, u.die_beneath, BtnId::Beneath).key("PgDn"));
            }
            if self.store.above(d).is_some() {
                go.push(way(signs::ABOVE, u.die_above, BtnId::Above).key("PgUp"));
            }
        }
        go.push(Row::new(Lead::Sheet(4), u.roll, BtnId::Roll).key("X"));
        let mut add = Vec::new();
        if !ro {
            // (what was copied or cut here is put down here: for hands that have no keys)
            if self.clip.is_some() {
                add.push(row(u.paste, BtnId::Paste).key("^V"));
            }
            if self.compact {
                add.push(row(u.attach, BtnId::Attach));
            }
            add.push(row(u.record, BtnId::Record).on(self.recording));
            add.push(row(u.import_md, BtnId::ImportMd));
        }
        let mut view = Vec::new();
        if self.compact {
            if self.whole == 2 || (self.whole == 1 && self.fingers) {
                view.push(row(if self.whole == 2 { u.whole_screen_off } else { u.whole_screen }, BtnId::Whole));
            }
            if self.has_threads() {
                view.push(row(if self.store.unthreaded { u.show_threads } else { u.hide_threads }, BtnId::Threads));
            }
        }
        view.push(row(if night() { u.light_paper } else { u.dark_paper }, BtnId::Paper));
        if !ro {
            view.push(row(if self.store.plain { u.show_workings } else { u.hide_workings }, BtnId::Workings));
        }
        let mut file = Vec::new();
        if self.can_share {
            file.push(row(u.share, BtnId::Share));
        }
        if !ro {
            file.push(row(u.history, BtnId::History).key("Y"));
            file.push(row(u.merge, BtnId::Merge));
            file.push(row(u.lock, BtnId::Lock).on(self.locked));
        }
        file.push(row(u.export_md, BtnId::ExportMd));
        if !ro {
            file.push(row(u.reader_copy, BtnId::ReaderCopy));
        }
        file.push(row(u.export_die, BtnId::ExportDie));
        file.push(row(u.print, BtnId::Print).key("^P"));
        let own = self.commands.iter().enumerate().map(|(i, c)| row(c, BtnId::Module(i))).collect();
        let mut top = Vec::new();
        if self.modules_waiting > 0 {
            top.push(Row::new(Lead::Sign(signs::RUN), u.run_modules, BtnId::RunModules));
        }
        if self.compact {
            top.push(Row::new(Lead::Sign(signs::TALK), u.present, BtnId::Talk));
            top.push(Row::new(Lead::Sign(signs::REVIEW), u.review, BtnId::Review));
        }
        let mut groups = vec![(Group::Go, go), (Group::Add, add), (Group::View, view), (Group::File, file), (Group::Own, own)];
        groups.retain(|g| !g.1.is_empty());
        if self.fingers {
            // (a finger has no keys: no row names one)
            for r in groups.iter_mut().flat_map(|g| g.1.iter_mut()) {
                r.key = "";
            }
        }
        (top, groups)
    }

    fn group_said(&self, g: Group) -> (&'static str, &'static str) {
        let u = self.t();
        match g {
            Group::Go => (signs::GO, u.go),
            Group::Add => (signs::ADD, u.add),
            Group::View => (signs::VIEW, u.view),
            Group::File => (signs::FILE, u.file),
            Group::Own => (signs::OWN, u.plugins),
        }
    }

    /// The lists that hang on the tools: one of them at a time, and over everything else.
    pub(crate) fn draw_lists(&mut self) {
        if self.cover > 0.0 {
            return;
        }
        let u = self.t();
        if self.tools {
            let Some(at) = self.hangs_on(BtnId::Tools) else { return };
            let rows: Vec<Row> = [(signs::WRITE, u.write, Tool::Write), (signs::DRAW, u.draw, Tool::Draw), (signs::LASSO, u.lasso, Tool::Lasso)]
                .into_iter()
                .map(|(s, label, t)| Row::new(Lead::Sign(s), label, BtnId::Tool(t)).on(self.tool == t))
                .collect();
            self.draw_list(None, &rows, at);
        } else if self.lang_menu {
            let rows: Vec<Row> = LANGS.iter().enumerate().map(|(i, l)| Row::new(Lead::None, l.name, BtnId::SetLang(i)).on(i == self.lang)).collect();
            if let Some(at) = self.hangs_on(BtnId::Lang) {
                self.draw_list(None, &rows, at);
            } else if let Some(at) = self.hangs_on(BtnId::More) {
                self.draw_list(Some((u.language, Some(BtnId::Group(None)))), &rows, at);
            }
        } else if self.more {
            let Some(at) = self.hangs_on(BtnId::More) else { return };
            let (mut top, mut groups) = self.more_rows();
            if !self.compact && self.draw_groups(&top, &groups, at) {
                return;
            }
            if let Some(i) = groups.iter().position(|g| Some(g.0) == self.more_in) {
                let (g, rows) = groups.swap_remove(i);
                let title = self.group_said(g).1;
                self.draw_list(Some((title, Some(BtnId::Group(None)))), &rows, at);
                return;
            }
            self.more_in = None;
            for (g, _) in &groups {
                let (s, label) = self.group_said(*g);
                top.push(Row::new(Lead::Sign(s), label, BtnId::Group(Some(*g))).leads());
            }
            if self.compact {
                top.push(Row::new(Lead::Sign(signs::LANGUAGE), self.language().name, BtnId::Lang).leads());
                top.push(Row::new(Lead::Sign(signs::HELP), u.help_me, BtnId::Help));
            }
            self.draw_list(None, &top, at);
        }
    }

    /// All the groups at once, side by side, each under its name - where the window has the room. `true` if it has.
    fn draw_groups(&mut self, top: &[Row], groups: &[(Group, Vec<Row>)], at: (f64, f64, f64)) -> bool {
        let z = self.list_size();
        let tall = |n: usize| (n + 1) as f64 * z.row + 8.0;
        let above = if top.is_empty() { 0.0 } else { top.len() as f64 * z.row + 6.0 };
        let most = groups.iter().map(|g| tall(g.1.len())).fold(0.0, f64::max);
        // (a short group stands under the one before it, where the longest leaves room for both)
        let mut cols: Vec<(Vec<usize>, f64, f64)> = Vec::new();
        for (i, (g, rows)) in groups.iter().enumerate() {
            let name = self.group_said(*g).1;
            let named = self.meas.width(BOLD, z.px, name) + 2.0 * z.pad + z.px * 1.6;
            let wide = rows.iter().map(|r| self.row_width(r, z)).fold(named, f64::max);
            match cols.last_mut() {
                Some(c) if c.1 + tall(rows.len()) <= most + 0.5 => {
                    c.0.push(i);
                    c.1 += tall(rows.len());
                    c.2 = c.2.max(wide);
                }
                _ => cols.push((vec![i], tall(rows.len()), wide)),
            }
        }
        let gap = 10.0;
        let bw = cols.iter().map(|c| c.2 + gap).sum::<f64>() + 6.0;
        let bh = above + most + 8.0;
        if bw > self.w - 12.0 || bh > (at.1 - 11.0).max(self.h - 11.0 - at.2) {
            return false;
        }
        let (x, y) = self.draw_ground(at, bw, bh, "⋯");
        for (i, r) in top.iter().enumerate() {
            self.draw_row(r, x + 5.0, y + 5.0 + i as f64 * z.row, bw - 10.0, z);
        }
        let rtl = self.rtl();
        let mut a = 5.0;
        for (which, _, wide) in cols {
            let cx = if rtl { x + bw - a - wide } else { x + a };
            let mut cy = y + 5.0 + above;
            for i in which {
                let (sg, name) = self.group_said(groups[i].0);
                let s = z.px * 1.15;
                let side = |b: f64, w: f64| if rtl { cx + wide - b - w } else { cx + b };
                sign(sg, side(z.pad, s), cy + z.row / 2.0 - s / 2.0, s, ink(0.55), rtl && sg == signs::GO);
                let nw = self.meas.width(BOLD, z.px, name);
                host::font(BOLD | self.dir(name), z.px);
                host::text(name, side(z.pad + s + 7.0, nw), cy + z.row / 2.0 + z.px * 0.34, ink(0.6));
                cy += z.row;
                for r in &groups[i].1 {
                    self.draw_row(r, cx, cy, wide, z);
                    cy += z.row;
                }
                cy += 8.0;
            }
            a += wide + gap;
        }
        true
    }

    // ------------------------------------------------------------ the sheets of a die

    /// The list that hangs on the frame beside the pips. It leads somewhere, and changes nothing: the six sheets
    /// of the die, by their pips and by what they are called; the overview, lying flat and in space; and the levels
    /// on the way through this sheet, where there are others.
    pub(crate) fn draw_sheets(&mut self, d: usize, f: usize, at: (f64, f64, f64)) {
        let z = self.list_size();
        let u = self.t();
        let mut rows: Vec<Row> = Vec::new();
        for i in 0..6 {
            let (called, n) = (self.sheet_called(d, i), fill(u.sheet_n, &(i + 1).to_string()));
            let row = if called.is_empty() { Row::new(Lead::Sheet(i), n, BtnId::Face(d, i)) } else { Row::new(Lead::Sheet(i), called.clone(), BtnId::Face(d, i)).said(format!("{}  ·  {called}", i + 1)) };
            rows.push(row.on(i == f));
        }
        rows.push(Row::new(Lead::Sign(signs::CARDS), "2D", BtnId::Map));
        rows.push(Row::new(Lead::Sign(signs::DIE), "3D", BtnId::Room));
        let line = self.level_line(d, f);
        let here = line.iter().position(|l| l.0 == d).unwrap_or(0);
        let foot = self.h - self.bar_h - 6.0;
        let each = (if self.fingers { 180.0 } else { 160.0f64 }).min((self.w - 22.0) / 2.0);
        let high = 4.0 * z.row + 6.0;
        // (a low window - a phone on its side - has the levels beside the sheets, not under the tools)
        let under = ((foot - at.2 - 21.0 - high) / z.row).floor().max(0.0) as usize;
        let beside = under < line.len().min(4) && self.w > 2.0 * each + 230.0;
        let room = if beside { 4 } else { under.max(1) };
        let shown = if line.len() > 1 { room.min(line.len()) } else { 0 };
        let lo = here.saturating_sub(room / 2).min(line.len() - shown);
        let bw = 2.0 * each + 10.0 + if beside && shown > 0 { 206.0 } else { 0.0 };
        let bh = high + 10.0 + if beside || shown == 0 { 0.0 } else { shown as f64 * z.row + 6.0 };
        let (x, y) = self.draw_ground((at.0, at.1, at.2), bw, bh, u.the_die);
        let rtl = self.rtl();
        let side = |a: f64, w: f64| if rtl { x + bw - a - w } else { x + a };
        let rule = |ax: f64, ay: f64, bx: f64, by: f64| {
            host::begin();
            host::move_to(ax, ay);
            host::line_to(bx, by);
            host::stroke(ink(0.18), 1.0);
        };
        for (i, r) in rows.iter().enumerate() {
            let ry = y + 5.0 + (i / 2) as f64 * z.row + if i > 5 { 6.0 } else { 0.0 };
            self.draw_row(r, side(5.0 + (i % 2) as f64 * each, each), ry, each, z);
        }
        rule(side(9.0, 0.0), y + 8.0 + 3.0 * z.row, side(2.0 * each + 1.0, 0.0), y + 8.0 + 3.0 * z.row);
        let (a, mut ry, wide) = if beside { (2.0 * each + 11.0, y + 5.0, 190.0) } else { (5.0, y + 11.0 + high, 2.0 * each) };
        if shown > 0 {
            if beside {
                rule(side(a - 3.0, 0.0), y + 9.0, side(a - 3.0, 0.0), y + bh - 9.0);
            } else {
                rule(side(9.0, 0.0), ry - 3.0, side(2.0 * each + 1.0, 0.0), ry - 3.0);
            }
        }
        for &(die, face, n) in &line[lo..lo + shown] {
            // (a level is called by its number and by the name of its die - or by what the sheet there begins with)
            let blocks = &self.store.dice[die].faces[face].blocks;
            let about = match blocks.iter().find(|b| b.text.starts_with('#')).or(blocks.first()) {
                _ if !self.store.dice[die].name.is_empty() => self.store.dice[die].name.clone(),
                Some(b) => first_shown(&b.text, 26),
                None => String::new(),
            };
            let said = Self::level_text(n);
            let label = if about.is_empty() { fill(u.level_n, &said) } else { format!("{said}  ·  {about}") };
            let r = Row::new(Lead::Level(said), about, BtnId::LevelGo(die, face)).said(label).on(die == d);
            self.draw_row(&r, side(a, wide), ry, wide, z);
            ry += z.row;
        }
    }

    // ------------------------------------------------------------ the menu of a die

    /// The menu of a die or a sheet, beside the button it was opened with. What it can do stands in words; where a
    /// die can go is shown.
    pub(crate) fn draw_menu(&mut self) {
        let Some(m) = self.menu else { return };
        let (Item::Die(d) | Item::Sheet(d, _)) = m.of;
        if !self.map || d >= self.store.dice.len() || self.prompt.is_some() {
            self.menu = None;
            return;
        }
        let u = self.t();
        if let (Item::Die(d), Page::New | Page::Move) = (m.of, m.page) {
            self.draw_places(&m, d);
            return;
        }
        let act = |s: &'static str, text: String, a: Act| Row::new(Lead::Sign(s), text, BtnId::MenuDo(a));
        let mut rows = vec![act(signs::WRITE, u.rename.to_string(), Act::Rename)];
        match m.of {
            Item::Sheet(d, f) => rows.push(act(signs::ADD, fill(u.new_on_sheet, &(f + 1).to_string()), Act::New(Lay::On(d, f)))),
            Item::Die(d) => {
                rows.push(act(signs::ADD, u.new_die.to_string(), Act::Page(Page::New)).leads());
                rows.push(act(signs::MOVE, u.move_to.to_string(), Act::Page(Page::Move)).leads());
                if self.store.can_remove(d) {
                    let said = if m.sure { fill(u.delete_sure, &self.store.holds(d).to_string()) } else { u.delete.to_string() };
                    rows.push(act(signs::DELETE, said, Act::Remove).on(m.sure));
                }
            }
        }
        let names = self.die_names();
        let title = self.item_said(m.of, &names);
        self.draw_list(Some((&title, None)), &rows, m.at);
    }

    /// Where a die can go, in pictures: above this one, beneath it, a level in or out - and under a sheet, each
    /// sheet by its pips. For a new one: the sheets of this die, and those of the die it lies in.
    fn draw_places(&mut self, m: &Menu, d: usize) {
        let z = self.list_size();
        let u = self.t();
        let new = m.page == Page::New;
        let lri = |s: String| if self.rtl() { format!("\u{2066}{s}\u{2069}") } else { s };
        // (the pictures: what stands under each, what it is called, and what it does)
        let mut tiles: Vec<(String, String, Act)> = Vec::new();
        if new {
            tiles.push((u.above.to_string(), u.new_above.to_string(), Act::New(Lay::Above(d))));
            tiles.push((u.beneath.to_string(), u.new_beneath.to_string(), Act::New(Lay::Beneath(d))));
        } else {
            if let Some(a) = self.store.above(d) {
                tiles.push((u.above.to_string(), u.move_up.to_string(), Act::Go(Lay::Above(a))));
            }
            // (an empty die at the foot of a column is none to go beneath)
            if let Some(b) = self.store.below(d).filter(|b| !self.store.hollow(*b)) {
                tiles.push((u.beneath.to_string(), u.move_down.to_string(), Act::Go(Lay::Beneath(b))));
            }
            for (up, n) in [(true, self.store.level(d) + 1), (false, self.store.level(d) - 1)] {
                let n = lri(Self::level_text(n));
                tiles.push((fill(u.level_n, &n), fill(u.die_to_level, &n), Act::Level(up)));
            }
        }
        // (the sheets: of which die, and the one this die lies on)
        // (not of a die there is nothing on, and that has no name: it is no place yet)
        let around = self.store.dice[d].parent.map(|(p, slot)| (p, Some(slot_face(slot).0))).filter(|a| self.is_place(a.0));
        let rows: Vec<(usize, Option<usize>)> = if new { std::iter::once((d, None)).chain(around).collect() } else { around.into_iter().collect() };
        let most = self.w - 22.0;
        let fs = (if self.fingers { 46.0 } else { 36.0f64 }).min(most / 6.0 - 6.0);
        let (tw, th) = ((if self.fingers { 86.0 } else { 78.0f64 }).min(most / 4.0 - 4.0), 78.0);
        let (sheets, tiled) = (if rows.is_empty() { 0.0 } else { 6.0 * (fs + 6.0) }, tiles.len() as f64 * (tw + 4.0));
        let wide = sheets.max(tiled).max(170.0);
        let line = 24.0 + fs + 8.0;
        let title = if new { u.new_die } else { u.move_to };
        let (x, y) = self.draw_ground(m.at, wide + 14.0, z.row + 8.0 + th + 6.0 + rows.len() as f64 * line + 4.0, title);
        self.draw_head(title, Some(BtnId::MenuDo(Act::Page(Page::All))), x + 5.0, y + 4.0, wide + 4.0, z);
        let rtl = self.rtl();
        let x = x + 7.0;
        let mut y = y + z.row + 8.0;
        let n = tiles.len() as f64;
        let each = (wide - (n - 1.0) * 4.0) / n;
        for (i, (caption, label, act)) in tiles.into_iter().enumerate() {
            let tx = x + (each + 4.0) * if rtl { n - 1.0 - i as f64 } else { i as f64 };
            let id = BtnId::MenuDo(act);
            if self.touched_now(id, (tx, y, each, th)) {
                rrect(tx, y, each, th, 8.0);
                host::fill(ink(0.1));
            }
            picture(act, tx + each / 2.0, y + 30.0);
            let (shown, lw) = self.cut_to(&caption, 0, z.px * 0.88, each - 4.0);
            host::font(self.dir(&shown), z.px * 0.88);
            host::text(&shown, tx + (each - lw) / 2.0, y + th - 6.0, ink(0.9));
            self.ui.push(Btn { x: tx, y, w: each, h: th, id, label, on: false });
        }
        y += th + 6.0;
        let names = self.die_names();
        for (p, lies) in rows {
            // whose sheets these are: its level, and its name
            let level = self.level_said(p);
            let tw = self.meas.width(0, 12.0, &level);
            let fw = (tw + 9.0).max(17.0);
            let side = |a: f64, w: f64| if rtl { x + wide - a - w } else { x + a };
            host::begin();
            host::move_to(x, y - 1.0);
            host::line_to(x + wide, y - 1.0);
            host::stroke(ink(0.18), 1.0);
            rrect(side(3.0, fw), y + 4.0, fw, 17.0, 5.0);
            host::stroke(ink(0.5), 1.0);
            host::font(0, 12.0);
            host::text(&level, side(3.0, fw) + (fw - tw) / 2.0, y + 16.6, ink(0.8));
            let (name, lw) = self.cut_to(&names[p], BOLD, z.px * 0.9, wide - fw - 16.0);
            host::font(BOLD | self.dir(&name), z.px * 0.9);
            host::text(&name, side(fw + 10.0, lw), y + 17.0, ink(0.8));
            y += 24.0;
            for f in 0..6 {
                let pitch = wide / 6.0;
                let fx = x + pitch * if rtl { 5 - f } else { f } as f64 + (pitch - fs) / 2.0;
                let n = (f + 1).to_string();
                let to = Lay::On(p, f);
                let (label, act) = if new { (fill(u.new_on_sheet, &n), Act::New(to)) } else { (fill(u.move_to_sheet, &n), Act::Go(to)) };
                let (id, on, can) = (BtnId::MenuDo(act), lies == Some(f), new || self.store.can_lay(d, to));
                die_face(f, fx, y, fs, false);
                if can && self.touched_now(id, (fx, y, fs, fs)) {
                    rrect(fx, y, fs, fs, fs * 0.2);
                    host::fill(ink(0.12));
                }
                // (a die lies there already: a new one comes to lie beneath it. Where this one lies, in a frame)
                let there = self.store.kid(p, slot_of(f, 0)).is_some_and(|k| self.store.column(k).iter().any(|c| !self.store.hollow(*c)));
                if there {
                    cube(fx + fs - 5.0, y + fs - 5.0, fs * 0.19, if on { Look::This } else { Look::There });
                }
                if on {
                    rrect(fx - 2.5, y - 2.5, fs + 5.0, fs + 5.0, fs * 0.24);
                    host::stroke(ink(0.9), 1.8);
                }
                if can {
                    self.ui.push(Btn { x: fx, y, w: fs, h: fs, id, label, on });
                } else if !on {
                    rrect(fx - 1.0, y - 1.0, fs + 2.0, fs + 2.0, fs * 0.2);
                    host::fill(ground(0.6));
                }
            }
            y += fs + 8.0;
        }
    }
}

/// Where a die goes, as a picture about a point: the die it is about dark, the others light.
fn picture(act: Act, x: f64, y: f64) {
    let (r, s) = (15.0, 15.0);
    let c = r * 0.866;
    let dark = ink(0.9);
    match act {
        Act::New(to) | Act::Go(to) => {
            let above = matches!(to, Lay::Above(_));
            // (the lower one first: the upper one stands on it)
            cube(x, y + r / 2.0, r, if above { Look::There } else { Look::This });
            cube(x, y - r / 2.0, r, if above { Look::This } else { Look::There });
            let what = match act {
                Act::New(_) => signs::ADD,
                _ if above => signs::UP,
                _ => signs::DOWN,
            };
            sign(what, x + c + 5.0, if above { y - r / 2.0 } else { y + r / 2.0 } - s / 2.0, s, dark, false);
        }
        // into a die, and out of one
        Act::Level(true) => {
            cube(x + 9.0, y, 25.0, Look::Edges);
            cube(x + 9.0, y + 2.0, 9.0, Look::This);
            sign(signs::GO, x - 33.0, y - s / 2.0 + 2.0, s, dark, false);
        }
        Act::Level(false) => {
            cube(x - 13.0, y, 22.0, Look::Edges);
            cube(x - 13.0, y + 2.0, 8.0, Look::Gone);
            sign(signs::GO, x + 7.0, y - s / 2.0 + 2.0, s, dark, false);
            cube(x + 32.0, y + 2.0, 9.0, Look::This);
        }
        _ => {}
    }
}

/// How long a finger rests on a sign before it is told its name.
pub(crate) const NAMED_MS: f64 = 480.0;
/// How long a pointer rests on a button before it is told what the button does.
const TOLD_MS: f64 = 650.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sign_is_drawn_within_its_square() {
        use signs::*;
        for s in [WRITE, DRAW, LASSO, BACK, FIND, MIDDLE, DIE, CARDS, UNDO, SAVE, MORE, GO, ADD, TALK, REVIEW, VIEW, FILE, OWN, RUN, LANGUAGE, HELP, MOVE, DELETE, OUT, IN, UP, DOWN, INTO, OUT_OF, BENEATH, ABOVE, DAY, CLOSER, LINES, LINK, CLOSE] {
            let all = steps(s);
            assert!(matches!(all[0].0, 'M' | 'O'), "{s}: it begins somewhere");
            for (op, v) in all {
                assert!(matches!(op, 'M' | 'L' | 'C' | 'O' | 'Z'), "{s}: {op}");
                assert!(v.iter().all(|a| (0.0..=24.0).contains(a)), "{s}: {v:?}");
            }
        }
    }
}
