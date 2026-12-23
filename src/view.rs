//! Drawing. Everything on screen is painted from here onto one canvas:
//! the dice, their paper, the text and ink on it, the threads between
//! linked things, and the few buttons.
//!
//! The projection is orthographic, so every sheet of paper is an affine image
//! of a square - text and ink stay crisp vector shapes at any angle and any zoom.

use crate::app::*;
use crate::geom::*;
use crate::host::{self, rgba};
use crate::i18n::{fill, LANGS};
use crate::mark::{self, DecoKind, Kind, Layout, LinkKind, BOLD, DIM, EM, ITAL, LINK, MARK, MONO, STRIKE};
use crate::model::*;
use crate::tree::Item;
use std::collections::BTreeMap;

/// The first line of a note, as it is shown: its days the way the language spoken writes them.
pub(crate) fn first_shown(text: &str, max: usize) -> String {
    let s = first_line(text, max);
    mark::show_dates(&s).unwrap_or(s)
}
/// Digits as some of the languages write them, as the program reads them.
fn ascii_digits(s: &str) -> String {
    let d = |c: char| [0x660u32, 0x6f0, 0x966].iter().find_map(|z| (c as u32).checked_sub(*z).filter(|n| *n < 10)).and_then(|n| char::from_digit(n, 10));
    s.chars().map(|c| d(c).unwrap_or(c)).collect()
}
/// The number asked for with a word - `level 2`, where the language says `level {}` - and
/// what else is asked for.
fn asked_number(q: &str, said: &str) -> (Option<i32>, String) {
    let said = said.to_lowercase();
    let (pre, post) = said.split_once("{}").unwrap_or((&said, ""));
    let (pre, post) = (pre.trim(), post.trim());
    let mut at = 0;
    while let Some(i) = q[at..].find(|c: char| c.is_ascii_digit()).map(|i| i + at) {
        let end = q[i..].find(|c: char| !c.is_ascii_digit()).map_or(q.len(), |n| n + i);
        let before = q[..i].trim_end_matches(['-', '\u{2212}']);
        let less = before.len() < i;
        let (a, b) = (before.trim_end(), q[end..].trim_start());
        if let (Some(a), Some(b)) = (a.strip_suffix(pre), b.strip_prefix(post)) {
            if let Ok(n) = q[i..end].parse::<i32>() {
                return (Some(if less { -n } else { n }), format!("{} {}", a.trim_end(), b.trim_start()).trim().to_string());
            }
        }
        at = end;
    }
    (None, q.to_string())
}
/// A line, cut to so many letters.
fn short_line(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { s.chars().take(max - 1).collect::<String>().trim_end().to_string() + "…" }
}
/// What a block of program is called where it is listed: its kind; what its note is called -
/// where the note begins with words, and not with the block itself -; and what the block
/// makes, by name: its macros, widgets, drawn blocks, filters, commands. (Read from what is
/// written: a block that waits for leave has made nothing yet.)
pub(crate) fn program_label(kind: &str, text: &str) -> String {
    const MAKES: [&str; 10] = ["macro", "widget", "block", "filter", "sorter", "calc", "provide", "command", "exporter", "importer"];
    let title = if text.trim_start().starts_with("```") { String::new() } else { first_shown(text, 26) };
    let mut made: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(i) = rest.find("kubushka.") {
        rest = &rest[i + 9..];
        let Some(what) = MAKES.iter().find(|m| rest.starts_with(**m) && rest[m.len()..].trim_start().starts_with('(')) else { continue };
        let args = rest[what.len()..].trim_start()[1..].trim_start();
        let Some(q) = args.chars().next().filter(|c| matches!(c, '\'' | '"' | '`')) else { continue };
        let Some(end) = args[1..].find(q) else { continue };
        let name = args[1..1 + end].trim();
        if !name.is_empty() && !made.iter().any(|m| m == name) {
            made.push(name.to_string());
        }
    }
    // (a few of them: enough to know the block by)
    let mut names = String::new();
    for (i, m) in made.iter().enumerate() {
        let m: String = if m.chars().count() > 22 { m.chars().take(21).collect::<String>().trim_end().to_string() + "…" } else { m.clone() };
        if i > 0 && names.chars().count() + m.chars().count() > 34 {
            names.push_str(", …");
            break;
        }
        if i > 0 {
            names.push_str(", ");
        }
        names.push_str(&m);
    }
    match (title.is_empty(), names.is_empty()) {
        (false, false) => format!("{kind} · {title}: {names}"),
        (false, true) => format!("{kind} · {title}"),
        (true, false) => format!("{kind} · {names}"),
        // (nothing to call it by: how it begins)
        (true, true) => {
            let first = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("```")).unwrap_or("");
            let first: String = if first.chars().count() > 30 { first.chars().take(29).collect::<String>() + "…" } else { first.to_string() };
            if first.is_empty() { kind.to_string() } else { format!("{kind} · {first}") }
        }
    }
}
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

/// The colour of everything written and drawn.
pub fn ink(a: f64) -> u32 {
    let c = INK.load(Ordering::Relaxed);
    rgba((c >> 24) as u8, (c >> 16) as u8, (c >> 8) as u8, a * (c & 255) as f64 / 255.0)
}
/// The ink in the pen: its own dark blue - or, on dark paper, the colour light
/// paper has - unless a note's style says otherwise.
const DAY_INK: u32 = 0x18203eff;
const NIGHT_INK: u32 = 0xf1e6cdff;
static INK: AtomicU32 = AtomicU32::new(DAY_INK);
/// The ink of the sheet being painted: its notes go back to it after a colour of their own.
static SHEET_INK: AtomicU32 = AtomicU32::new(DAY_INK);
/// Is the paper dark, and the ink light? (Where the reader's device is set to dark, or the reader says so.)
static NIGHT: AtomicBool = AtomicBool::new(false);
pub fn night() -> bool {
    NIGHT.load(Ordering::Relaxed)
}
pub fn set_night(on: bool) {
    NIGHT.store(on, Ordering::Relaxed);
    INK.store(own_ink(), Ordering::Relaxed);
    SHEET_INK.store(own_ink(), Ordering::Relaxed);
}
fn own_ink() -> u32 {
    if night() {
        NIGHT_INK
    } else {
        DAY_INK
    }
}
/// What the search panel has found is marked on the sheet with a yellow marker
/// (a thinner one on dark paper, where the writing over it is light).
/// How an item of a note is written when the notebook's style sheet speaks of the
/// element it belongs to (see `App::paint_pieces`).
#[derive(Clone, Copy, Default)]
struct Piece {
    /// What its writing is given (bold, slanted), and what is taken from it.
    on: u8,
    off: u8,
    /// The style whose ink it is written in, or 0.
    ink: u32,
    /// A line under it: 1 given, -1 taken away. And through it, the same.
    line: i8,
    strike: i8,
    /// The style whose opacity, filter and blending it takes, or 0.
    veil: u32,
    /// It stands in a box of its own, smaller by `fit` about `c`.
    boxed: bool,
    c: f64,
    fit: f64,
    hidden: bool,
    /// A picture or a film: the style of its box, or 0.
    media: u32,
}

fn found_ink() -> u32 {
    if night() {
        0xffc40062
    } else {
        0xffc400a0
    }
}
/// What is written ==so== is marked the way a marker marks: in yellow that the paper
/// shows through, laid under the writing (thinner on dark paper, where the writing is light).
fn marked_ink() -> u32 {
    if night() {
        0xf6c81450
    } else {
        0xf6c81478
    }
}
/// One pixel of a style sheet, on a sheet of paper: as large as in a note written
/// at the size the sheet is first seen in.
const SHEET_PX: f64 = 1.0 / 800.0;
/// How large the tags of a sheet are written beside its pips, in paper units.
const TAG_SIZE: f64 = 0.017;
/// The dark that dice float in, and that pips are holes into: ink, undiluted.
/// The font bit that sets a text from right to left.
pub const RTL: u8 = 8;
pub const VOID: u32 = 0x0b0f1eff;

/// What is light on a dark ground, whatever the paper: a line across the dark between dice, the words of a notice.
pub fn cream(a: f64) -> u32 {
    rgba(245, 237, 218, a)
}

/// The ground of what lies over the paper - buttons, panels, cards: cream under
/// dark ink, and dark where the ink is light.
pub fn ground(a: f64) -> u32 {
    if night() {
        rgba(28, 31, 38, a)
    } else {
        rgba(245, 237, 218, a)
    }
}

/// Where the light comes from, and how light a sheet is that faces the reader squarely.
const LIGHT: V3 = v3(-0.36, 0.52, 0.78);
fn shade_of(n: V3) -> f64 {
    0.80 + 0.20 * n.dot(LIGHT.unit()).max(0.0)
}
fn shade_square() -> f64 {
    shade_of(v3(0.0, 0.0, 1.0))
}

pub(crate) fn paper(shade: f64) -> u32 {
    if night() {
        // (a dark grey with some blue in it: slate, not night sky)
        return rgba((43.0 * shade) as u8, (47.0 * shade) as u8, (56.0 * shade) as u8, 1.0);
    }
    rgba((247.0 * shade) as u8, (239.0 * shade) as u8, (220.0 * shade) as u8, 1.0)
}

pub(crate) fn poly_path(p: &[(f64, f64)]) {
    host::begin();
    for (i, &(x, y)) in p.iter().enumerate() {
        if i == 0 {
            host::move_to(x, y);
        } else {
            host::line_to(x, y);
        }
    }
    host::close();
}

pub(crate) fn rrect(x: f64, y: f64, w: f64, h: f64, r: f64) {
    let r = r.min(w / 2.0).min(h / 2.0);
    host::begin();
    host::move_to(x + r, y);
    host::line_to(x + w - r, y);
    host::quad_to(x + w, y, x + w, y + r);
    host::line_to(x + w, y + h - r);
    host::quad_to(x + w, y + h, x + w - r, y + h);
    host::line_to(x + r, y + h);
    host::quad_to(x, y + h, x, y + h - r);
    host::line_to(x, y + r);
    host::quad_to(x, y, x + r, y);
    host::close();
}

fn hash(a: u32, b: u32, c: u32, d: u32) -> u32 {
    let mut h = a.wrapping_mul(0x9e3779b1) ^ b.wrapping_mul(0x85ebca6b) ^ c.wrapping_mul(0xc2b2ae35) ^ d.wrapping_mul(0x27d4eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a2d39);
    h ^ (h >> 15)
}

/// Draw one stroke of ink. `sc` is screen pixels per paper unit under `aff`.
/// The second colour of writing (what code says in so many words): a rust red on
/// light paper, a sand colour where the ink itself is light.
fn tint(a: f64) -> u32 {
    let c = INK.load(Ordering::Relaxed);
    if ((c >> 24) & 255) + ((c >> 16) & 255) + ((c >> 8) & 255) > 384 {
        rgba(240, 196, 128, a)
    } else {
        rgba(156, 58, 26, a)
    }
}

/// The colour of a line of ink (see `Stroke::c`), as dark as `a` says.
pub fn ink_of(c: u8, a: f64) -> u32 {
    let a = if c & 8 != 0 { a * 0.36 } else { a };
    // (on dark paper the same colours, lighter: a dark blue would be lost there)
    match (c & 7, night()) {
        (1, false) => rgba(196, 52, 43, a),
        (2, false) => rgba(38, 92, 196, a),
        (3, false) => rgba(36, 128, 70, a),
        (4, false) => rgba(226, 128, 18, a),
        (5, false) => rgba(126, 62, 168, a),
        (1, true) => rgba(240, 110, 96, a),
        (2, true) => rgba(118, 166, 255, a),
        (3, true) => rgba(98, 198, 130, a),
        (4, true) => rgba(246, 164, 66, a),
        (5, true) => rgba(196, 146, 236, a),
        // (a marker with no colour of its own is yellow)
        _ if c & 8 != 0 => rgba(246, 200, 20, a * 1.3),
        _ => ink(a),
    }
}

/// The colours of a chart, column by column: the ink of the sheet, then those of the pen.
const TONES: [u8; 6] = [0, 2, 1, 3, 4, 5];

/// The line the pen is drawing, as it will be: made straight once the pen has rested.
fn inked(pts: &[(f64, f64, f64)], w: f64, c: u8, rested: bool) -> Stroke {
    let mut s = if rested { Stroke::from_points(0, &straighten(pts), w) } else { Stroke::from_points(0, pts, w) };
    s.c = c;
    s
}

/// The sign of the pen beside a note, in a box of sixteen by sixteen: a pencil,
/// its point down on the near side.
pub fn pen_sign(at: &Aff, color: u32) {
    host::xf(at);
    host::begin();
    host::move_to(2.2, 13.8);
    host::line_to(3.4, 9.9);
    host::line_to(10.7, 2.6);
    host::line_to(13.4, 5.3);
    host::line_to(6.1, 12.6);
    host::close();
    host::move_to(3.4, 9.9);
    host::line_to(6.1, 12.6);
    host::move_to(9.1, 4.2);
    host::line_to(11.8, 6.9);
    host::stroke(color, 1.25);
}

pub fn draw_stroke(s: &Stroke, aff: &Aff, sc: f64, color: u32, extra_px: f64) {
    if s.pts.is_empty() {
        return;
    }
    let u = (sc * s.q).max(1e-12);
    let lw = s.w / s.q;
    let ex = extra_px / u;
    host::xf(&aff.at(s.ox, s.oy, s.q));
    let n = s.pts.len();
    if n == 1 {
        let r = (lw * s.pts[0][2] as f64 / 128.0 + ex) * 0.5;
        host::begin();
        host::circle(s.pts[0][0] as f64, s.pts[0][1] as f64, r.max(0.4 / u));
        host::fill(color);
        return;
    }
    let step2 = (0.7 / u) * (0.7 / u);
    let mut i = 0;
    while i + 1 < n {
        let w0 = s.pts[i][2];
        let (mut lx, mut ly) = (s.pts[i][0] as f64, s.pts[i][1] as f64);
        host::begin();
        host::move_to(lx, ly);
        let mut j = i + 1;
        let (mut wsum, mut cnt) = (w0 as f64, 1.0);
        loop {
            let p = s.pts[j];
            let (x, y) = (p[0] as f64, p[1] as f64);
            if (x - lx) * (x - lx) + (y - ly) * (y - ly) >= step2 || j == n - 1 {
                host::line_to(x, y);
                lx = x;
                ly = y;
            }
            wsum += p[2] as f64;
            cnt += 1.0;
            if j == n - 1 || (p[2] - w0).abs() * 8 > w0 {
                break;
            }
            j += 1;
        }
        host::stroke(color, (lw * wsum / cnt / 128.0 + ex).max(0.55 / u));
        i = j;
    }
}

/// Minutes and seconds.
fn clock(t: f64) -> String {
    let s = if t.is_finite() && t > 0.0 { t as u64 } else { 0 };
    format!("{}:{:02}", s / 60, s % 60)
}

/// The height of the strip above a page that stays paper: its name, and where to click to close it.
pub const FRAME_HEAD: f64 = 20.0;

/// The mark in the corner of a sheet: which side of the die this is, in small pips.
/// After the pips, the title the sheet was given (and how wide it is), and the tags it carries.
///
/// Between the two, the level of the die (what it says, and how wide that is written at
/// the size of the tags): a number in a small frame, which is pressed for the other levels.
fn draw_mark(title: (&str, f64), tags: &str, styled: &[(String, f64, f64, u32, u32)], level: Option<(&str, f64)>, f: usize, aff: &Aff, k: f64) {
    let (mx, my, ms) = MARK_AT;
    if ms * k < 5.0 {
        return;
    }
    let (x0, y0, _, _) = sheet();
    host::xf(&aff.at(x0 + mx, y0 + my, ms));
    host::begin();
    for &(a, b) in marks(f) {
        host::circle(a, b, 0.11);
    }
    host::fill(ink(0.5));
    let mut after = ms * 1.3;
    if let Some((said, wide)) = level.filter(|_| TAG_SIZE * k >= 4.5) {
        let (bx, by, bw, bh) = level_frame(wide);
        // (in units of which sixteen are the height of the writing)
        let u = EM / TAG_SIZE;
        host::xf(&aff.at(x0 + bx, y0 + by, 1.0 / u));
        rrect(0.0, 0.0, bw * u, bh * u, bh * u * 0.3);
        host::stroke(ink(0.38), EM * 0.07);
        host::font(0, EM);
        host::text(said, (bw - wide) * u / 2.0, (bh * u - EM * 1.1) / 2.0 + EM * 0.85, ink(0.66));
        after = bx - mx + bw + ms * 0.3;
    }
    if !title.0.is_empty() && TAG_SIZE * k >= 4.5 {
        host::xf(&aff.at(x0 + mx + after, y0 + my + (ms - TAG_SIZE * 1.1) / 2.0, TAG_SIZE / EM));
        host::font(BOLD | if mark::reads_rtl(title.0).unwrap_or(false) { RTL } else { 0 }, EM);
        host::text(title.0, 0.0, EM * 0.85, ink(0.85));
        after += title.1 + ms * 0.4;
    }
    if !tags.is_empty() && TAG_SIZE * k >= 4.5 {
        let label = tag_label(tags);
        host::xf(&aff.at(x0 + mx + after, y0 + my + (ms - TAG_SIZE * 1.1) / 2.0, TAG_SIZE / EM));
        if styled.is_empty() {
            host::font(ITAL | if mark::reads_rtl(&label).unwrap_or(false) { RTL } else { 0 }, EM);
            host::text(&label, 0.0, EM * 0.85, ink(0.62));
        } else {
            // (the style sheet speaks of one of them: each is written by itself, where it stands in the row -
            // its name, how far along it begins and how wide it is, its style and what that says of the writing)
            for (said, at, wide, h, how) in styled {
                let bits = ITAL | (how & 1) as u8;
                host::font(bits, EM);
                if how & 16 != 0 {
                    host::style_box(*h, *at, EM * 0.01, *wide, EM * 1.12);
                    host::font(bits, EM);
                }
                let how = how & 255;
                host::text(said, *at, EM * 0.85, if how & 4 != 0 { host::style_color(*h) } else { ink(0.62) });
            }
        }
    }
}

/// The small frame the level of a die is written in, on its sheet beside the pips: where
/// it is from the corner of the sheet and how large, for a number that is `wide` when written.
fn level_frame(wide: f64) -> (f64, f64, f64, f64) {
    let (mx, my, ms) = MARK_AT;
    let h = TAG_SIZE * 1.6;
    (mx + ms * 1.25, my + (ms - h) / 2.0, (wide + TAG_SIZE * 0.9).max(h), h)
}

impl App {
    /// The tags a sheet carries, each with what the style sheet makes of it: what it says,
    /// how far along the row of them it begins and how wide it is (the writing sixteen
    /// high), its style, and what that says of the writing. Empty where no style speaks of any of them - then
    /// they are written in one go, as ever (and so are those that read from the right).
    fn mark_styles(&mut self, d: usize, f: usize, tags: &str) -> Vec<(String, f64, f64, u32, u32)> {
        if !self.tags_styled || tags.is_empty() || mark::reads_rtl(tags).unwrap_or(false) {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut at = 0.0;
        for t in tags.split_whitespace() {
            let h = self.tag_style(t, d, f, 0);
            let said = format!("#{t}");
            let how = if h != 0 { host::style_tag(h) } else { 0 };
            let bits = ITAL | (how & 1) as u8;
            let (wide, step) = (self.meas.width(bits, EM, &said), self.meas.width(bits, EM, &format!("{said} ")));
            // (a tag in a box has the room its box takes at its sides)
            let room = (how >> 8) as f64 / 10.0;
            out.push((said, at + room / 2.0, wide, h, how));
            at += step + room;
        }
        if out.iter().all(|t| t.3 == 0) {
            out.clear();
        }
        out
    }

    /// The level of a die as it stands on its sheets, and how wide it is written there.
    fn level_mark(&mut self, d: usize) -> (String, f64) {
        let said = self.level_said(d);
        let wide = self.meas.width(0, EM, &said) * TAG_SIZE / EM;
        (said, wide)
    }
    /// The frame of the level on a sheet of a die, as a box on the paper.
    pub fn level_box(&mut self, d: usize) -> (f64, f64, f64, f64) {
        let (x0, y0, _, _) = sheet();
        let (bx, by, bw, bh) = level_frame(self.level_mark(d).1);
        (x0 + bx, y0 + by, x0 + bx + bw, y0 + by + bh)
    }

    pub fn draw(&mut self) {
        self.frame_no = self.frame_no.wrapping_add(1);
        // what day is it? (asked now and then: lists of what is due go by it)
        if self.now - self.today_t > 20_000.0 {
            self.today_t = self.now;
            let n = crate::query::day_number(&host::today()).unwrap_or(0);
            let known = self.facts.borrow().today;
            if n != known {
                self.facts.borrow_mut().today = n;
                self.forget_layouts();
            }
        }
        self.keep_read_only();
        // (nobody stays in a die that is out of sight: a way back may have led there)
        if self.store.plain {
            self.leave_closed();
        }
        self.sync_index();
        self.hold_arrows();
        self.sync_css();
        self.sync_code();
        host::clear(if night() { 0x121419ff } else { VOID });
        // (the room is a way of looking at the overview: without the one, the other is gone)
        if !self.map {
            self.space = None;
        }
        self.frames.clear();
        self.threads.clear();
        self.ui.clear();
        self.card_said.clear();
        // down a column of dice, or up: the dice lie exactly beneath each other, so there is
        // no way between them to be flown - for a moment the die that was left is drawn
        // sliding out of the window, and the one that was gone to sliding in
        const STEP_MS: f64 = 300.0;
        self.stepping = self.stepping.filter(|s| self.now - s.2 < STEP_MS && !self.map && s.0 < self.store.dice.len());
        let stepping = self.stepping;
        // (how far the die gone to still is from its place, and how far the one left has gone)
        let slid = stepping.map(|s| {
            let u = ((self.now - s.2) / STEP_MS).clamp(0.0, 1.0);
            let e = u * u * (3.0 - 2.0 * u);
            let far = self.h / self.stretch().1.max(1e-9) * if s.3 { 1.0 } else { -1.0 };
            self.cam.t.y -= (1.0 - e) * far;
            ((1.0 - e) * far, e * far)
        });
        let (top, tf) = self.top_die();
        // is the view on the move? (pictures of sheets may be a little soft while it is)
        let view = (top, tf, self.w, self.h, self.map);
        if self.last_view != Some(view) {
            self.last_view = Some(view);
            self.view_t = self.now;
        }
        // (a die that is turned by hand need not be the one the view hangs on)
        self.moving = self.anim.is_some() || matches!(self.drag, Drag::Rotate { .. }) || self.now - self.view_t < 140.0;
        self.soft = false;
        self.dpr = host::dpr().max(0.25);
        // (what a flight arrives at lights up when it is there - not on the way)
        if self.anim.is_some() {
            if let Some((_, t0)) = &mut self.flash {
                *t0 = self.now;
            }
        }
        // (under the cards no page is live: it would lie over them)
        self.frames_ok = !self.map && self.prompt.is_none() && self.anim.is_none() && self.review.is_none();
        self.playing = false;
        // (the overview covers everything: what lies under it need not be painted)
        if !self.map {
            self.draw_die(Some(top), 0, tf);
            if let (Some(s), Some((_, by))) = (stepping, slid) {
                let mut fr = s.1;
                fr.t.y += by;
                host::xf_id();
                // (a picture of it: nothing of it is there to be taken hold of)
                let (frames, ui) = (self.frames.len(), self.ui.len());
                self.draw_die(Some(s.0), 0, fr);
                self.frames.truncate(frames);
                self.ui.truncate(ui);
            }
            self.frames_ok = false;
            // (a talk shows the sheets without their threads)
            if self.talk.is_none() && !self.store.unthreaded {
                self.draw_threads();
            }
        }
        self.frames_ok = false;
        host::xf_id();
        if self.bare {
            self.ui.clear();
        } else {
            self.draw_overlay();
        }
        host::frames_sweep();
        // the page's text field lies over the note being written in, where this frame laid it - or nowhere.
        // (The buttons that lie over it are cut out of it: they are seen, and pressed, as ever)
        if !self.field_laid {
            self.field_now = None;
        }
        self.field_laid = false;
        let mut cuts = String::new();
        if let Some(at) = self.field_now {
            let (x0, y0, x1, y1) = (at.x, at.y + at.top, at.x + at.w, at.y + at.bot);
            for b in self.ui.iter().filter(|b| b.x < x1 && b.x + b.w > x0 && b.y < y1 && b.y + b.h > y0) {
                cuts.push_str(&format!("{:.1},{:.1},{:.1},{:.1};", b.x, b.y, b.w, b.h));
            }
        }
        host::field(self.field_now.as_ref(), &cuts);
        // pictures of sheets that are no longer in sight are let go
        let frame_no = self.frame_no;
        let gone: Vec<((usize, usize, u8), u32)> = self.layers.iter().filter(|(_, l)| l.used.wrapping_add(2) < frame_no).map(|(k, l)| (*k, l.id)).collect();
        for (key, id) in gone {
            host::layer_drop(id);
            self.layers.remove(&key);
        }
        if self.soft {
            host::wake(170.0);
        }
        if self.playing {
            // a film is running: the next picture, please
            host::frame();
        }
        if self.edit.is_some() || self.prompt.is_some() {
            host::wake(540.0);
        }
        if let Some((_, t0)) = self.flash {
            if self.now - t0 > 1200.0 {
                self.flash = None;
            } else {
                host::frame();
            }
        }
        // (the step is a matter of what is drawn: the view itself is where it was)
        if let Some((off, _)) = slid {
            self.cam.t.y += off;
            host::frame();
        }
    }

    // ------------------------------------------------------------ dice

    fn draw_die(&mut self, real: Option<usize>, seed: u32, fr: Sim) {
        if let Some(d) = real {
            self.frames.push((d, fr));
        }
        let (w, h) = (self.w, self.h);
        let (x0, y0, x1, y1) = sheet();
        let mut shown: Vec<(usize, Aff)> = Vec::new();
        // a die the view lies in is paper around the one it rests on: what is written
        // on it shows on the way out to it, and no longer once the view has come to rest
        let written = match real {
            Some(d) if d != self.here && self.leads_here(d) => self.dive,
            _ => 1.0,
        };
        for f in 0..6 {
            let n = fr.m.mul_v(FN[f]);
            if n.z <= 0.004 {
                continue;
            }
            let aff = self.face_aff(&fr, f);
            let quad = [aff.apply(x0, y0), aff.apply(x1, y0), aff.apply(x1, y1), aff.apply(x0, y1)];
            let poly = clip_poly_rect(&quad, -3.0, -3.0, w + 3.0, h + 3.0);
            if poly.len() < 3 {
                continue;
            }
            shown.push((f, aff));
            host::xf_id();
            poly_path(&poly);
            let shade = shade_of(n);
            let col = paper(shade);
            host::fill(col);
            host::stroke(col, 1.0);
            if fr.k > 20.0 && written < 0.997 {
                // (its grain, at least - and over that, what is written, as much as shows of it)
                host::save();
                host::clip();
                let inv = aff.inv();
                let mut vb = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                for &(x, y) in &poly {
                    let (a, b) = inv.apply(x, y);
                    vb = (vb.0.min(a), vb.1.min(b), vb.2.max(a), vb.3.max(b));
                }
                self.draw_fibres(seed.wrapping_mul(7).wrapping_add(f as u32), &aff, vb);
                host::restore();
            }
            if fr.k > 20.0 && written > 0.003 {
                host::save();
                host::clip();
                if written < 0.997 {
                    host::alpha(written);
                }
                // as a picture that is kept, where that can be - or stroke by stroke
                let kept = match real {
                    Some(d) => self.sheet_layer(d, f, seed, &aff, fr.k, false),
                    None => false,
                };
                if kept {
                    // the picture shows the sheet in full light: one that is turned away is darker
                    let dim = 1.0 - shade / shade_square();
                    if dim > 0.004 {
                        host::xf_id();
                        poly_path(&poly);
                        host::fill(rgba(0, 0, 0, dim));
                    }
                } else {
                    let inv = aff.inv();
                    let mut vb = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                    for &(x, y) in &poly {
                        let (a, b) = inv.apply(x, y);
                        vb = (vb.0.min(a), vb.1.min(b), vb.2.max(a), vb.3.max(b));
                    }
                    self.paint_sheet(real, f, seed, &aff, vb, fr.k, false);
                }
                host::restore();
            }
            // the edge of the sheet (cut to the window: a canvas dislikes very long lines)
            for i in 0..4 {
                if let Some((p0, p1)) = clip_seg(quad[i], quad[(i + 1) % 4], -8.0, -8.0, w + 8.0, h + 8.0) {
                    host::xf_id();
                    host::begin();
                    host::move_to(p0.0, p0.1);
                    host::line_to(p1.0, p1.1);
                    host::stroke(ink(0.3), 1.0);
                }
            }
        }
        // under every sheet, in its middle, lies a smaller die. It shows on the way into
        // it and out of it - and the dice the view lies in show always, or there would
        // be no seeing out of them: under what is written over them on their sheet, which
        // gives way as they come close
        let lair = lair();
        for (f, aff) in shown {
            let size = child_k() * fr.k;
            if size < 3.0 {
                continue;
            }
            let slot = slot_of(f, 0);
            let kid = real.and_then(|d| self.store.kid(d, slot));
            // (beneath the die in the well lie the others of its column, each exactly under
            // the one above: one of them shows - the one the view lies in, or else the topmost)
            let kid = kid.map(|k| self.shown(k));
            let rank = kid.map(|k| self.store.rank(k)).unwrap_or(0);
            for (n, kid) in [(rank, kid)] {
                let shows = if kid.is_some_and(|c| self.leads_here(c)) { 1.0 } else { self.dive };
                if shows <= 0.003 {
                    continue;
                }
                let q = [aff.apply(lair.0, lair.1), aff.apply(lair.2, lair.1), aff.apply(lair.2, lair.3), aff.apply(lair.0, lair.3)];
                let hole = clip_poly_rect(&q, -3.0, -3.0, w + 3.0, h + 3.0);
                if hole.len() < 3 {
                    continue;
                }
                host::save();
                if shows < 0.997 {
                    host::alpha(shows);
                }
                // (a die that is out of sight with how the notebook works: its well is closed - paper, and a faint line around it)
                if kid.is_some_and(|c| self.store.closed(c)) {
                    for i in 0..4 {
                        if let Some((p0, p1)) = clip_seg(q[i], q[(i + 1) % 4], -8.0, -8.0, w + 8.0, h + 8.0) {
                            host::xf_id();
                            host::begin();
                            host::move_to(p0.0, p0.1);
                            host::line_to(p1.0, p1.1);
                            host::stroke(ink(0.16), 1.0);
                        }
                    }
                    host::restore();
                    continue;
                }
                if size >= 9.0 {
                    let rot = kid.map(|c| self.store.dice[c].rot).unwrap_or_else(|| default_rot(slot));
                    let cfr = fr.mul(&column_sim(slot, &rot, n));
                    host::xf_id();
                    poly_path(&hole);
                    host::save();
                    host::clip();
                    self.draw_die(kid, hash(seed, slot as u32, 1, 2), cfr);
                    host::restore();
                }
                // a thin line frames it
                for i in 0..4 {
                    if let Some((p0, p1)) = clip_seg(q[i], q[(i + 1) % 4], -8.0, -8.0, w + 8.0, h + 8.0) {
                        host::xf_id();
                        host::begin();
                        host::move_to(p0.0, p0.1);
                        host::line_to(p1.0, p1.1);
                        host::stroke(ink(0.55), 1.0);
                    }
                }
                host::restore();
                // what is written and drawn over it lies on top of it: all of it while the die
                // is small, and less and less as it comes to fill the window
                let over = written * (1.0 - smooth(size / self.fit_k().max(1e-9), 0.3, 0.75));
                if let (Some(d), true) = (real, over > 0.003 && fr.k > 20.0) {
                    if self.writing_over(d, f, lair) {
                        let inv = aff.inv();
                        let mut vb = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                        for &(x, y) in &hole {
                            let (a, b) = inv.apply(x, y);
                            vb = (vb.0.min(a), vb.1.min(b), vb.2.max(a), vb.3.max(b));
                        }
                        host::save();
                        host::xf_id();
                        poly_path(&hole);
                        host::clip();
                        if over < 0.997 {
                            host::alpha(over);
                        }
                        // (in the ink of its sheet, where the notebook's own style gives it one)
                        let style = self.sheet_style(d, f);
                        if style != 0 {
                            let c = host::style_color(style);
                            SHEET_INK.store(c, Ordering::Relaxed);
                            INK.store(c, Ordering::Relaxed);
                            host::style_on(style);
                        }
                        self.draw_content(d, f, &aff, vb);
                        Self::sheet_off(style);
                        host::restore();
                    }
                }
            }
        }
    }

    /// Is it the paper that is in the window - not the overview, a talk or the cards?
    fn map_off(&self) -> bool {
        !self.map && self.talk.is_none() && self.review.is_none()
    }

    /// Is anything written or drawn on a sheet where the die in its middle lies?
    fn writing_over(&mut self, d: usize, f: usize, r: (f64, f64, f64, f64)) -> bool {
        if self.store.dice[d].faces[f].strokes.iter().any(|s| {
            let b = s.bbox();
            b.0 < r.2 && b.2 > r.0 && b.1 < r.3 && b.3 > r.1
        }) {
            return true;
        }
        (0..self.store.dice[d].faces[f].blocks.len()).any(|bi| {
            let (x, y, w, h) = self.block_box(d, f, bi);
            x < r.2 && x + w > r.0 && y < r.3 && y + h > r.1
        })
    }

    /// Everything that is on a sheet: its ground, its grain, its mark and what is written and drawn on it.
    /// `mini`: as the overview shows it - no grain, no tags, a larger mark.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn paint_sheet(&mut self, real: Option<usize>, f: usize, seed: u32, aff: &Aff, vb: (f64, f64, f64, f64), k: f64, mini: bool) {
        if self.lift.is_some() {
            // in a picture of the sheet, the paper itself comes first: what blends with
            // what lies under it (mix-blend-mode) must find the same there as on the canvas
            let (x0, y0, x1, y1) = sheet();
            let pad = 3.0 / aff.scale().max(1e-9);
            host::xf(aff);
            host::begin();
            host::rect(x0 - pad, y0 - pad, x1 - x0 + 2.0 * pad, y1 - y0 + 2.0 * pad);
            host::fill(paper(if mini { 1.0 } else { shade_square() }));
        }
        let style = real.map(|d| self.sheet_on(d, f, aff)).unwrap_or(0);
        if !mini {
            self.draw_fibres(seed.wrapping_mul(7).wrapping_add(f as u32), aff, vb);
        }
        let tags = if mini { String::new() } else { real.map(|d| self.store.dice[d].faces[f].tags.clone()).unwrap_or_default() };
        if style != 0 {
            host::style_on(style);
        }
        let title = if mini { String::new() } else { real.map(|d| self.store.dice[d].faces[f].title.clone()).unwrap_or_default() };
        let title_w = self.title_width(&title);
        let level = if mini { None } else { real.map(|d| self.level_mark(d)) };
        let styled = match real {
            Some(d) if !mini => self.mark_styles(d, f, &tags),
            _ => Vec::new(),
        };
        draw_mark((&title, title_w), &tags, &styled, level.as_ref().map(|l| (l.0.as_str(), l.1)), f, aff, if mini { k * 1.6 } else { k });
        if let Some(d) = real {
            self.draw_content(d, f, aff, vb);
        }
        Self::sheet_off(style);
    }

    /// What a sheet would look like, painted with `la`: added up, not painted.
    /// None: it cannot be kept as a picture (a live page lies on it, a film is running).
    #[allow(clippy::too_many_arguments)]
    fn sheet_sum(&mut self, d: usize, f: usize, seed: u32, aff: &Aff, la: &Aff, k: f64, mini: bool) -> Option<u64> {
        let was = self.playing;
        self.playing = false;
        self.lift = Some(aff.after(&la.inv()));
        host::dry_on();
        host::mark(&[self.css_gen as f64, self.dpr]);
        self.paint_sheet(Some(d), f, seed, la, sheet(), k, mini);
        let (sum, live) = host::dry_off();
        self.lift = None;
        let live = live || self.playing;
        self.playing |= was;
        (!live).then_some(sum)
    }

    /// The canvas pixels all pictures of sheets together may take: a few windows full.
    pub(crate) fn layer_room(&self) -> f64 {
        (2.5 * self.w * self.h * self.dpr * self.dpr).max(4.0e6)
    }

    /// A sheet is painted once, into a picture of its own, and after that the picture
    /// is laid onto the canvas - turned, moved, enlarged - for as long as the sheet
    /// would not look different. Turning a die or flying to another then costs the
    /// same however much is written on its sheets; so does a frame in which only
    /// something else changes. Whether a picture still holds is not guessed at: the
    /// sheet is painted dry (see `host::dry_on`), which costs little, and the sums
    /// are compared.
    ///
    /// When the view is still, the picture is made at exactly the size and place the
    /// sheet has on the screen, pixel for pixel. While it moves, the picture at hand
    /// is used - within reason: one that would be enlarged too much is made again.
    /// Returns false when the sheet has to be painted the long way: it is far too
    /// large to keep (the view is deep inside it), or something on it is alive.
    pub fn sheet_layer(&mut self, d: usize, f: usize, seed: u32, aff: &Aff, k: f64, mini: bool) -> bool {
        if !self.layers_on || host::is_dry() || self.lift.is_some() {
            return false;
        }
        let (x0, y0, x1, y1) = sheet();
        let m = aff.a.hypot(aff.b).max(aff.c.hypot(aff.d));
        if !m.is_finite() || m < 1e-6 {
            return false;
        }
        let dpr = self.dpr;
        // (the overview does not move: its miniatures are always made to measure)
        let moving = self.moving && !mini;
        // the picture this sheet would get now: as large as the sheet is when it faces
        // the reader squarely - however it is turned just now
        let (sx, sy) = if mini {
            (aff.a, aff.d)
        } else {
            let (stx, sty) = self.stretch();
            let (pa, pb) = shape();
            (k / pa * stx, k / pb * sty)
        };
        if !(sx.is_finite() && sy.is_finite()) || sx < 1e-6 || sy < 1e-6 {
            return false;
        }
        let straight = aff.b.abs() < 1e-7 * m && aff.c.abs() < 1e-7 * m && (aff.a - sx).abs() < 1e-6 * sx && (aff.d - sy).abs() < 1e-6 * sy;
        let (px, py) = if straight && !moving {
            // on the grid of the screen, so that it is laid down pixel for pixel
            let (ox, oy) = aff.apply(x0, y0);
            ((ox * dpr).rem_euclid(1.0) / dpr, (oy * dpr).rem_euclid(1.0) / dpr)
        } else {
            (0.0, 0.0)
        };
        let want = Aff { a: sx, b: 0.0, c: 0.0, d: sy, e: px - sx * x0, f: py - sy * y0 };
        let (w, h) = ((((x1 - x0) * sx + 1.0) * dpr).ceil(), (((y1 - y0) * sy + 1.0) * dpr).ceil());
        let room = w <= 8192.0 && h <= 8192.0 && w * h <= self.layer_room();
        // (a picture that lies a whole pixel further on is as good: it is laid down a pixel back)
        let off = |x: f64| {
            let r = 1.0 / dpr;
            let d = x.abs() % r;
            d.min(r - d)
        };
        let same = |a: &Aff, b: &Aff| (a.a - b.a).abs() < 1e-6 * m && (a.d - b.d).abs() < 1e-6 * m && off(a.e - b.e) < 1e-3 && off(a.f - b.f) < 1e-3;
        let frame_no = self.frame_no;
        let key = (d, f, mini as u8);
        let old = self.layers.get(&key).copied();
        let mut known: Option<u64> = None;
        if let Some(l) = old {
            let exact = room && same(&l.la, &want) && (l.w as f64, l.h as f64) == (w, h);
            let ratio = sx / l.la.a;
            if exact || (moving && (0.5..=2.5).contains(&ratio)) {
                let Some(sum) = self.sheet_sum(d, f, seed, aff, &l.la, k, mini) else { return false };
                if sum == l.sum {
                    host::layer_draw(l.id, &aff.after(&l.la.inv()));
                    if let Some(l) = self.layers.get_mut(&key) {
                        l.used = frame_no;
                    }
                    self.soft |= !exact || moving;
                    self.over_layer(d, f, aff);
                    return true;
                }
                if exact {
                    known = Some(sum);
                }
            }
        }
        if !room {
            return false;
        }
        let sum = match known {
            Some(s) => s,
            None => match self.sheet_sum(d, f, seed, aff, &want, k, mini) {
                Some(s) => s,
                None => return false,
            },
        };
        let id = match old {
            Some(l) => l.id,
            None => {
                self.next_layer += 1;
                self.next_layer
            }
        };
        host::layer_begin(id, w as u32, h as u32);
        self.lift = Some(aff.after(&want.inv()));
        self.paint_sheet(Some(d), f, seed, &want, sheet(), k, mini);
        self.lift = None;
        host::layer_end();
        self.layer_paints = self.layer_paints.wrapping_add(1);
        self.layers.insert(key, Layer { id, la: want, w: w as u32, h: h as u32, sum, used: frame_no });
        host::layer_draw(id, &aff.after(&want.inv()));
        self.soft |= moving || !straight;
        self.over_layer(d, f, aff);
        true
    }

    /// What lies on a sheet but is not in its picture: the line the pen is drawing just now.
    fn over_layer(&mut self, d: usize, f: usize, aff: &Aff) {
        let pen = match &self.drag {
            Drag::Ink { die, face, pts, w, t, .. } if (*die, *face) == (d, f) => Some((pts.clone(), *w, *t)),
            _ => None,
        };
        if let Some((pts, w, t)) = pen {
            {
                let stroke = self.pen_line(d, f, &pts, w, self.now - t >= SNAP_MS);
                let style = self.sheet_style(d, f);
                if style != 0 {
                    INK.store(host::style_color(style), Ordering::Relaxed);
                }
                draw_stroke(&stroke, aff, aff.scale(), ink_of(stroke.c, 0.93), 0.0);
                INK.store(own_ink(), Ordering::Relaxed);
            }
        }
    }

    /// Paper has fibres, and it has them at every scale: however far one zooms
    /// in, there is always some grain to see and to measure the zoom against.
    fn draw_fibres(&mut self, seed: u32, aff: &Aff, vb: (f64, f64, f64, f64)) {
        let sc = aff.scale();
        if sc < 150.0 {
            return;
        }
        let fine = ((sc / 150.0).ln() / 4f64.ln()).floor() as i32;
        for level in (fine - 2).max(0)..=fine {
            let c = 0.25f64.powi(level);
            let on_screen = sc * c;
            let t = (on_screen / 150.0 - 1.0).clamp(0.0, 1.0);
            let alpha = if level == fine {
                t
            } else if level == fine - 2 {
                1.0 - t
            } else {
                1.0
            };
            if alpha < 0.03 {
                continue;
            }
            let (i0, i1) = ((vb.0 / c).floor().max(0.0) as i64, (vb.2 / c).floor().min(1.0 / c - 1.0) as i64);
            let (j0, j1) = ((vb.1 / c).floor().max(0.0) as i64, (vb.3 / c).floor().min(1.0 / c - 1.0) as i64);
            if (i1 - i0 + 1) * (j1 - j0 + 1) > 400 {
                continue;
            }
            for i in i0..=i1 {
                for j in j0..=j1 {
                    host::xf(&aff.at(i as f64 * c, j as f64 * c, c));
                    for pass in 0..2u32 {
                        host::begin();
                        for n in 0..3u32 {
                            let hsh = hash(seed, (i as u32) ^ ((level as u32) << 24), j as u32, n + pass * 16);
                            let r = |s: u32| ((hsh >> s) & 0xff) as f64 / 255.0;
                            let (x, y) = (r(0), r(8));
                            let ang = r(16) * std::f64::consts::TAU;
                            let len = 0.12 + 0.3 * r(24);
                            let (dx, dy) = (ang.cos() * len, ang.sin() * len);
                            let bend = (r(4) - 0.5) * 0.5;
                            host::move_to(x, y);
                            host::quad_to(x + dx * 0.5 - dy * bend, y + dy * 0.5 + dx * bend, x + dx, y + dy);
                        }
                        let col = match (pass, night()) {
                            (0, false) => rgba(120, 96, 60, 0.10 * alpha),
                            (_, false) => rgba(255, 252, 240, 0.35 * alpha),
                            (0, true) => rgba(0, 0, 0, 0.16 * alpha),
                            (_, true) => rgba(205, 212, 230, 0.05 * alpha),
                        };
                        host::stroke(col, 0.9 / on_screen);
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------ what is on the paper

    /// What the notebook's style sheet makes of a sheet: its ground is painted, and
    /// its ink is in the pen until `sheet_off`.
    fn sheet_on(&mut self, d: usize, f: usize, aff: &Aff) -> u32 {
        let style = self.sheet_style(d, f);
        if style != 0 {
            let (x0, y0, x1, y1) = sheet();
            host::xf(&aff.at(x0, y0, SHEET_PX));
            host::style_sheet(style, 0.0, 0.0, (x1 - x0) / SHEET_PX, (y1 - y0) / SHEET_PX);
            let c = host::style_color(style);
            SHEET_INK.store(c, Ordering::Relaxed);
            INK.store(c, Ordering::Relaxed);
        }
        style
    }

    fn sheet_off(style: u32) {
        if style != 0 {
            host::style_off();
            SHEET_INK.store(own_ink(), Ordering::Relaxed);
            INK.store(own_ink(), Ordering::Relaxed);
        }
    }

    /// How wide the title of a sheet is written beside its pips, in paper units.
    fn title_width(&mut self, title: &str) -> f64 {
        if title.is_empty() { 0.0 } else { self.meas.width(BOLD, EM, title) * TAG_SIZE / EM }
    }

    /// Where the tags of a sheet begin in its corner, after its title: a click from there on
    /// is for them. (A sheet without tags: nowhere.)
    pub fn tags_from(&mut self, d: usize, f: usize) -> f64 {
        if self.store.dice[d].faces[f].tags.is_empty() {
            return f64::INFINITY;
        }
        let (mx, _, ms) = MARK_AT;
        let (bx, _, bw, _) = level_frame(self.level_mark(d).1);
        let title = self.store.dice[d].faces[f].title.clone();
        let tw = self.title_width(&title);
        sheet().0 + bx.max(mx) + bw + ms * 0.15 + if tw > 0.0 { tw + ms * 0.4 } else { 0.0 }
    }

    /// The corner mark of a sheet with its title and its tags, as a box on the paper: a click
    /// there asks for them.
    pub fn mark_box(&mut self, d: usize, f: usize) -> (f64, f64, f64, f64) {
        let (mx, my, ms) = MARK_AT;
        let (x0, y0, _, _) = sheet();
        let tags = tag_label(&self.store.dice[d].faces[f].tags);
        let mut tw = if tags.is_empty() { 0.0 } else { ms * 0.3 + self.meas.width(ITAL, EM, &tags) * TAG_SIZE / EM };
        // (tags in boxes of their own stand further apart)
        let own = self.store.dice[d].faces[f].tags.clone();
        if let Some(last) = self.mark_styles(d, f, &own).last() {
            tw = tw.max(ms * 0.3 + (last.1 + last.2 + (last.4 >> 8) as f64 / 20.0) * TAG_SIZE / EM);
        }
        // (the title stands before them)
        let title = self.store.dice[d].faces[f].title.clone();
        if !title.is_empty() {
            tw += self.title_width(&title) + ms * if tags.is_empty() { 0.3 } else { 0.4 };
        }
        // (between the pips and the tags stands the level of the die, in its frame)
        let (bx, _, bw, _) = level_frame(self.level_mark(d).1);
        (x0 + mx - ms * 0.2, y0 + my - ms * 0.2, x0 + bx + bw + tw.max(ms * 0.1), y0 + my + ms * 1.2)
    }

    /// The line the pen is drawing, as it will be: an arrow, once it has rested between two notes.
    fn pen_line(&mut self, d: usize, f: usize, pts: &[(f64, f64, f64)], w: f64, rested: bool) -> Stroke {
        let c = self.ink_now();
        if rested {
            if let Some((_, _, line)) = self.arrow_of(d, f, pts, w) {
                let mut s = Stroke::from_points(0, &line, w);
                s.c = c;
                return s;
            }
        }
        inked(pts, w, c, rested)
    }

    fn draw_content(&mut self, d: usize, f: usize, aff: &Aff, vb: (f64, f64, f64, f64)) {
        let sc = aff.scale();
        let sought = self.sought();
        let sel = if self.sel.die == d && self.sel.face == f && !self.sel.is_empty() { Some(self.sel.clone()) } else { None };
        let con = self.connect.clone().filter(|c| c.die == d && c.face == f);
        let flash = self.flash.map(|(t, t0)| (t, (1.0 - (self.now - t0) / 1100.0).clamp(0.0, 1.0)));

        // ink first, so that writing sits on top of drawing
        let mut boxes: BTreeMap<u32, (f64, f64, f64, f64)> = BTreeMap::new();
        {
            let face = &self.store.dice[d].faces[f];
            for s in &face.strokes {
                let bb = s.bbox();
                if s.g != 0 {
                    let e = boxes.entry(s.g).or_insert(bb);
                    *e = (e.0.min(bb.0), e.1.min(bb.1), e.2.max(bb.2), e.3.max(bb.3));
                }
                if bb.0 > vb.2 || bb.2 < vb.0 || bb.1 > vb.3 || bb.3 < vb.1 {
                    continue;
                }
                if (bb.2 - bb.0).max(bb.3 - bb.1) * sc < 0.5 {
                    continue;
                }
                let picked = sel.as_ref().map(|x| x.strokes.contains(&s.id)).unwrap_or(false)
                    || con.as_ref().map(|x| x.strokes.contains(&s.id)).unwrap_or(false);
                if picked {
                    draw_stroke(s, aff, sc, ink(0.2), 8.0);
                }
                if let Some((Target::Sketch { g, .. }, a)) = flash {
                    if g == s.g && g != 0 {
                        draw_stroke(s, aff, sc, ink(0.3 * a), 10.0);
                    }
                }
                draw_stroke(s, aff, sc, ink_of(s.c, 0.93), 0.0);
            }
        }
        // the names of drawings that have one
        for (g, bb) in &boxes {
            let Some(name) = self.store.sketches.get(g).map(|s| s.name.trim().to_string()).filter(|n| !n.is_empty()) else { continue };
            let fs = ((bb.2 - bb.0).max(bb.3 - bb.1) * 0.075).max(1e-9);
            if fs * sc < 5.0 || bb.3 < vb.1 || bb.1 > vb.3 {
                continue;
            }
            host::xf(&aff.at(bb.0, bb.3 + fs * 0.2, fs / EM));
            host::font(ITAL, EM);
            host::text(&name, 0.0, EM, ink(0.55));
        }
        // (the line the pen is drawing: on a sheet that is kept as a picture it is laid over the picture)
        let pen = match (&self.drag, self.lift) {
            (Drag::Ink { die, face, pts, w, t, .. }, None) if *die == d && *face == f => Some((pts.clone(), *w, *t)),
            _ => None,
        };
        if let Some((pts, w, t)) = pen {
            let s = self.pen_line(d, f, &pts, w, self.now - t >= SNAP_MS);
            draw_stroke(&s, aff, sc, ink_of(s.c, 0.93), 0.0);
        }

        let nb = self.store.dice[d].faces[f].blocks.len();
        for bi in 0..nb {
            let (id, bx, by, bw, size) = {
                let b = &self.store.dice[d].faces[f].blocks[bi];
                (b.id, b.x, b.y, b.w, b.size)
            };
            let editing = self.is_editing(id);
            if !editing && (bx > vb.2 || bx + bw < vb.0 || by > vb.3) {
                continue;
            }
            let unit = size / EM;
            let lay = self.layout_for(d, f, bi, editing);
            let sn = self.seen(d, f, bi, lay.h);
            let (top, tall) = (sn.at, sn.h);
            let bh = tall * unit;
            if !editing && by + bh < vb.1 {
                continue;
            }
            let px = sc * unit;
            if bh * sc < 0.8 {
                continue;
            }
            // (a long note is wound on: its first line may be above what shows)
            let xf = aff.at(bx, by - top * unit, unit);
            host::xf(&xf);
            let whole = sel.as_ref().map(|x| x.blocks.contains(&id)).unwrap_or(false)
                || con.as_ref().map(|x| x.blocks.contains(&id)).unwrap_or(false);
            if whole {
                rrect(-5.0, top - 3.0, lay.w.max(EM) + 10.0, tall + 6.0, 4.0);
                host::fill(ink(0.11));
                host::stroke(ink(0.3), 1.0 / px.max(0.05));
            }
            if let Some((Target::Block { id: fid, .. }, a)) = flash {
                if fid == id {
                    rrect(-6.0, top - 4.0, lay.w.max(EM) + 12.0, tall + 8.0, 5.0);
                    host::fill(ink(0.2 * a));
                }
            }
            // what the notebook's own style sheet makes of this note
            let style = self.note_style(d, f, bi);
            if style != 0 {
                host::style_box(style, 0.0, top, lay.w.max(EM), tall);
                INK.store(host::style_color(style), Ordering::Relaxed);
                host::style_on(style);                self.type_on(style);
            }
            if px * EM < 1.1 {
                // too small to tell lines apart: a grey smudge where the text is
                host::begin();
                host::rect(0.0, top, lay.w.max(EM), tall);
                host::fill(ink(0.22));
                if style != 0 {
                    host::style_off();
                    self.type_off();
                    INK.store(SHEET_INK.load(Ordering::Relaxed), Ordering::Relaxed);
                }
                continue;
            }
            let mut hl: Vec<(u32, u32)> = Vec::new();
            let mut caret = None;
            if editing {
                if let Some(e) = &self.edit {
                    if e.s != e.e {
                        hl.push((e.s as u32, e.e as u32));
                    }
                    caret = Some(e.head() as u32);
                }
            }
            for x in sel.iter().map(|x| &x.ranges).chain(con.iter().map(|x| &x.ranges)) {
                hl.extend(x.iter().filter(|r| r.0 == id).map(|r| (r.1, r.2)));
            }
            let (mut ylo, mut yhi) = ((vb.1 - by) / unit + top, (vb.3 - by) / unit + top);
            let found = if sought.is_empty() { Vec::new() } else { find_all(&self.store.dice[d].faces[f].blocks[bi].text, &sought) };
            let wl = if editing { bw / unit } else { (bw / unit).max(lay.w) };
            let (fl, fr, bar) = self.bar_sides(wl, sn.long);
            // under fingers the note being written in is the page's own text field, laid over it: then
            // its words, its caret and its selection are the field's, and only its frame is painted here
            let field = if editing { self.field_here(d, f, id, style, &xf, wl, top, tall) } else { None };
            if let Some(at) = field {
                self.field_now = Some(at);
                self.field_laid = true;
                // (the line being written stays above a keyboard on the screen - with a line to spare, for the
                // one that Enter begins: the browser would push the page to show the caret otherwise)
                if let Some((_, _, _, cb, ..)) = self.field_lu() {
                    self.caret_y = Some(at.y + cb * at.px + at.lh);
                }
            }
            if sn.long {
                // too long for its sheet: a thin frame that ends above the buttons, and a bar to wind it by
                let thin = 1.0 / px.max(0.05);
                if !editing {
                    rrect(fl, top - 4.0, fr - fl, tall + 8.0, 4.0);
                    host::stroke(ink(0.3), thin);
                }
                let (ty, th) = sn.thumb(lay.h);
                host::begin();
                host::rect(bar - 0.5, top, 1.0, tall);
                host::fill(ink(0.14));
                rrect(bar - 2.5, top + ty, 5.0, th, 2.5);
                host::fill(ink(0.5));
                host::save();
                host::begin();
                host::rect(fl, top - 3.0, fr - fl, tall + 6.0);
                host::clip();
                (ylo, yhi) = (ylo.max(top - 3.0), yhi.min(top + tall + 3.0));
                self.clip_y = (top, top + tall);
            }
            if field.is_none() {
                self.paint_els = self.note_els(d, f, bi, editing, &lay);
                self.paint(&lay, &xf, px, ylo, yhi, &hl, &found, caret);
                self.paint_els = std::rc::Rc::new(Vec::new());
            }
            if sn.long {
                host::restore();
                self.clip_y = (f64::NEG_INFINITY, f64::INFINITY);
            }
            if style != 0 {
                host::style_off();
                    self.type_off();
                INK.store(SHEET_INK.load(Ordering::Relaxed), Ordering::Relaxed);
            }
            if editing {
                // a faint frame with two grips: left to move, right to set the width
                host::xf(&xf);
                host::dash(4.0, 4.0);
                rrect(fl, top - 4.0, fr - fl, tall + 8.0, 4.0);
                host::stroke(ink(0.22), 1.0 / px.max(0.05));
                host::dash(0.0, 0.0);
                let gh = tall.min(22.0);
                for gx in [fl - 8.0, fr + 3.0] {
                    rrect(gx, top + tall / 2.0 - gh / 2.0, 5.0, gh, 2.5);
                    host::fill(ink(0.4));
                }
            }
        }

        // beside every note a small pen, faint: a click on it writes in the note
        // (beside a note shown too small to be read there is none)
        let shown = sc * self.lift.as_ref().map(|l| l.scale()).unwrap_or(1.0);
        if nb > 0 && self.pens() {
            let boxes = self.note_boxes(d, f);
            for bi in 0..nb {
                let Some((px, py, s)) = self.pen_spot(d, f, bi, &boxes, shown) else { continue };
                if px > vb.2 || px + s < vb.0 || py > vb.3 || py + s < vb.1 {
                    continue;
                }
                pen_sign(&aff.at(px, py, s / 16.0), ink(0.4));
            }
        }
    }

    /// Is the note being written in the page's own text field in this frame - and where does the field lie?
    /// It is under fingers, where the note is seen squarely and upright - not on a die that turns, not
    /// in the overview, a talk or the cards, not while a small field of the notebook's own asks for
    /// something - and with letters large enough to be read. Elsewhere the note is painted as ever.
    /// (`xf`: the note's layout to the canvas; `wl`: its width, `top`, `tall`: the part of it that shows -
    /// all in units of its layout.)
    #[allow(clippy::too_many_arguments)]
    fn field_here(&mut self, d: usize, f: usize, id: u32, style: u32, xf: &Aff, wl: f64, top: f64, tall: f64) -> Option<FieldAt> {
        if !self.own_field() || self.map || self.talk.is_some() || self.review.is_some() || self.prompt.is_some() || !self.is_editing(id) {
            return None;
        }
        // (in a picture of the sheet: where that lies on the screen)
        let scr = match self.lift {
            Some(up) => up.after(xf),
            None => *xf,
        };
        let m = scr.a.abs().max(1e-12);
        if !(scr.a > 0.0 && (scr.d - scr.a).abs() < 1e-6 * m && scr.b.abs() < 1e-6 * m && scr.c.abs() < 1e-6 * m) {
            return None;
        }
        if self.frame_of(d).m.mul_v(FN[f]).z < 0.999 {
            return None;
        }
        let fc = self.face_of(style);
        let (k, lead, face_id) = if fc.any { (fc.k, if fc.leading > 0.0 { fc.leading } else { 1.42 }, fc.id) } else { (1.0, 1.42, 0) };
        let px = scr.a;
        let font = EM * k * px;
        if !font.is_finite() || font < FIELD_LEAST || !(scr.e.is_finite() && scr.f.is_finite()) {
            return None;
        }
        Some(FieldAt { die: d, face: f, id, x: scr.e, y: scr.f, w: wl * px, px, font, lh: lead * font, ink: ink(0.93), rtl: self.rtl(), face_id, k, top: top * px, bot: (top + tall) * px })
    }

    /// Paint a laid out block. The transform `xf` maps layout units to the screen;
    /// `px` is screen pixels per layout unit, and decides between letters and smudges.
    #[allow(clippy::too_many_arguments)]
    /// What the style sheet makes of the pieces of a note (`els`: see `note_els`), for the
    /// lines that are in sight: the boxes of its blocks and of the words in boxes are
    /// painted here, under all the writing, and for each item it says how it is written.
    ///
    /// Nothing is moved by it: a box takes its room outward from the lines it holds - but
    /// words in a box of their own are written smaller by what the box takes at its
    /// sides, so that it lies over none of the words beside it.
    fn paint_pieces(&mut self, lay: &Layout, els: &[[u32; 4]], first: usize, yhi: f64) -> std::collections::HashMap<u32, Piece> {
        let mut pieces: std::collections::HashMap<u32, Piece> = std::collections::HashMap::new();
        let end = first + lay.lines[first..].partition_point(|l| l.top <= yhi);
        if end <= first {
            return pieces;
        }
        let (lo, hi) = (lay.lines[first].i0, lay.lines[end - 1].i1);
        let line_of = |i: u32| lay.lines.partition_point(|l| l.i1 <= i).min(lay.lines.len() - 1);
        let room = |h: u32| -> [f64; 4] { [host::style_num(h, 0), host::style_num(h, 1), host::style_num(h, 2), host::style_num(h, 3)] };
        for &[a, b, h, how] in els {
            if b < a || a as usize >= lay.items.len() {
                continue;
            }
            let b = b.min(lay.items.len() as u32 - 1);
            // a block in a box: around all its lines, as wide as the note - an entry of a list from
            // where it begins, a cell of a table as wide as its column
            if how & 16 != 0 && how & (32 | 2048) != 0 && how & 1024 == 0 {
                let (l0, l1) = (line_of(a), line_of(b));
                let (top, bottom) = (lay.lines[l0].top, lay.lines[l1].top + lay.lines[l1].h);
                if bottom >= lay.lines[first].top && top <= yhi {
                    let its = &lay.items[a as usize..=b as usize];
                    let (ix0, ix1) = its.iter().filter(|i| i.w > 0.0).fold((f64::INFINITY, f64::NEG_INFINITY), |m, i| (m.0.min(i.x), m.1.max(i.x + i.w)));
                    let (mut x0, mut x1) = (0.0, lay.w);
                    // (the room a style sheet gives it at its sides is not part of its box)
                    if let Some(ins) = lay.insets.iter().find(|i| i.0 as usize <= l0 && l0 < i.1 as usize) {
                        (x0, x1) = (x0 + ins.2, (x1 - ins.3).max(x0 + ins.2));
                    }
                    // (lines of code: as wide as the ground they stand on)
                    if let Some(g) = lay.decos.iter().find(|g| g.kind == mark::DecoKind::Code && g.y <= top + 0.5 && bottom <= g.y + g.h + 0.5 && g.w > 0.0) {
                        (x0, x1) = (g.x, g.x + g.w);
                    }
                    if how & 2048 != 0 && ix0 <= ix1 {
                        // (the column: the head of the table above it says how wide it is)
                        let mid = (ix0 + ix1) / 2.0;
                        match lay.heads.iter().filter(|c| c.1 <= top + 0.5 && c.0 <= mid && mid <= c.0 + c.2).max_by(|p, q| p.1.total_cmp(&q.1)) {
                            Some(c) => (x0, x1) = (c.0, c.0 + c.2),
                            None => (x0, x1) = (ix0, ix1),
                        }
                    } else if how & 16384 != 0 && ix0 <= ix1 {
                        if its[0].rtl {
                            x1 = ix1;
                        } else {
                            x0 = ix0;
                        }
                    }
                    host::style_box(h, x0, top, x1 - x0, bottom - top);
                }
            }
            if b < lo || a >= hi {
                continue;
            }
            // words in a box: the box of each line they stand in
            let inline = how & 16 != 0 && how & (32 | 2048 | 1024) == 0;
            let mut fits: Vec<(u32, u32, f64, f64)> = Vec::new();
            if inline {
                let sides = room(h);
                for li in line_of(a.max(lo))..=line_of(b.min(hi - 1)) {
                    let line = &lay.lines[li];
                    let (s0, s1) = (a.max(line.i0), b.min(line.i1.saturating_sub(1)));
                    if li < first || li >= end || s1 < s0 || line.i1 <= line.i0 {
                        continue;
                    }
                    let seg = &lay.items[s0 as usize..=s1 as usize];
                    let shown = |i: &&mark::Item| i.w > 0.0 && !matches!(i.kind, Kind::Indent) && !(matches!(i.kind, Kind::Text) && i.text.trim().is_empty());
                    let Some(last) = seg.iter().rev().find(shown) else { continue };
                    let (mut x0, mut x1) = seg.iter().filter(shown).fold((f64::INFINITY, f64::NEG_INFINITY), |m, i| (m.0.min(i.x), m.1.max(i.x + i.w)));
                    // (not the blank its last word ends with)
                    if matches!(last.kind, Kind::Text) && last.text.ends_with(' ') {
                        let blank = last.w - self.meas.raw(last.style & 7, last.px, last.text.trim_end());
                        if last.rtl {
                            x0 += blank;
                        } else {
                            x1 -= blank;
                        }
                    }
                    let was = x1 - x0;
                    if was <= 0.0 {
                        continue;
                    }
                    let words = seg.iter().all(|i| matches!(i.kind, Kind::Text | Kind::Indent));
                    let tall = seg.iter().filter(shown).fold(0.0f64, |m, i| m.max(i.px));
                    let (c, mut fit) = ((x0 + x1) / 2.0, 1.0);
                    if words {
                        // (a box that would make them less than three quarters reaches out beyond them)
                        // (... unless the note was laid out with room for the box: then the words are as they are)
                        fit = if lay.roomy && seg.iter().all(|i| i.depth == 0) { 1.0 } else { ((was - sides[1] - sides[3]) / was).clamp(0.75, 1.0) };
                        host::style_box(h, c - was * fit / 2.0, last.y - tall * fit * 0.84, was * fit, tall * fit * 1.12);
                    } else {
                        // (a formula, a box to tick: as it is, in the line it stands in)
                        host::style_box(h, x0, line.top + line.h * 0.08, was, line.h * 0.84);
                    }
                    fits.push((s0, s1, c, fit));
                }
            }
            for i in a.max(lo)..=b.min(hi - 1) {
                let p = pieces.entry(i).or_default();
                if how & 1 != 0 {
                    (p.on, p.off) = (p.on | BOLD, p.off & !BOLD);
                }
                if how & 256 != 0 {
                    (p.on, p.off) = (p.on & !BOLD, p.off | BOLD);
                }
                if how & 2 != 0 {
                    (p.on, p.off) = (p.on | ITAL, p.off & !ITAL);
                }
                if how & 512 != 0 {
                    (p.on, p.off) = (p.on & !ITAL, p.off | ITAL);
                }
                if how & 4 != 0 {
                    p.ink = h;
                }
                if how & 8 != 0 {
                    p.line = -1;
                }
                if how & 64 != 0 {
                    p.line = 1;
                }
                if how & 128 != 0 {
                    p.strike = 1;
                }
                if how & 8192 != 0 {
                    p.strike = -1;
                }
                if how & 4096 != 0 && how & 1024 == 0 {
                    p.veil = h;
                }
                if how & 32768 != 0 {
                    p.hidden = true;
                }
                if how & 1024 != 0 {
                    p.media = h;
                }
                if inline {
                    if let Some(f) = fits.iter().find(|f| f.0 <= i && i <= f.1) {
                        (p.boxed, p.c, p.fit) = (true, f.2, f.3);
                    }
                }
            }
        }
        pieces
    }

    fn paint(&mut self, lay: &Layout, xf: &Aff, px: f64, ylo: f64, yhi: f64, hl: &[(u32, u32)], found: &[(u32, u32)], caret: Option<u32>) {
        host::xf(xf);
        for d in &lay.decos {
            if d.y > yhi || d.y + d.h < ylo {
                continue;
            }
            host::begin();
            host::rect(d.x, d.y, d.w, d.h);
            host::fill(match d.kind {
                DecoKind::Quote => ink(0.5),
                DecoKind::Code => ink(0.055),
                DecoKind::Embed => ink(0.28),
                DecoKind::Head => ink(0.07),
                DecoKind::Rule => ink(0.3),
                DecoKind::Grid => ink(0.11),
            });
        }
        let first = lay.lines.partition_point(|l| l.top + l.h < ylo);
        // what the notebook's style sheet makes of the pieces of this note: their boxes lie under
        // all the writing, and each item is written as its piece is styled
        let els = self.paint_els.clone();
        let pieces = if els.is_empty() { std::collections::HashMap::new() } else { self.paint_pieces(lay, &els, first, yhi) };
        let mut sketches: Vec<(u32, Aff, f64)> = Vec::new();
        for line in &lay.lines[first..] {
            if line.top > yhi {
                break;
            }
            for (nth, it) in lay.items[line.i0 as usize..line.i1 as usize].iter().enumerate() {
                let bits = it.style & 7;
                let piece = if pieces.is_empty() { Piece::default() } else { pieces.get(&(line.i0 + nth as u32)).copied().unwrap_or_default() };
                // (an ink of its own; what is written faintly - a caption, the signs of the markup - stays faint)
                let own_ink = |otherwise: u32| match piece.ink {
                    0 => otherwise,
                    h if it.style & DIM != 0 => {
                        let c = host::style_color(h);
                        (c & !0xff) | ((c & 0xff) * 45 / 100)
                    }
                    h => host::style_color(h),
                };
                if it.depth == 0 {
                    for (&(hs, he), colour) in hl.iter().map(|r| (r, ink(0.17))).chain(found.iter().map(|r| (r, found_ink()))) {
                        if hs < it.e && he > it.s {
                            let cut = |o: u32, meas: &mut Meas| -> f64 {
                                if o <= it.s {
                                    0.0
                                } else if o >= it.e {
                                    it.w
                                } else if it.kind == Kind::Text && it.exact && it.text.is_char_boundary((o - it.s) as usize) {
                                    meas.raw(bits, it.px, &it.text[..(o - it.s) as usize])
                                } else {
                                    it.w * (o - it.s) as f64 / (it.e - it.s).max(1) as f64
                                }
                            };
                            let (x0, x1) = (cut(hs, &mut self.meas), cut(he, &mut self.meas));
                            host::begin();
                            host::rect(if it.rtl { it.x + it.w - x1 } else { it.x + x0 }, line.top, x1 - x0, line.h);
                            host::fill(colour);
                        }
                    }
                }
                if piece.hidden && !matches!(it.kind, Kind::Media { what, .. } if what != mark::IMAGE) {
                    continue;
                }
                // (veiled: what is painted of it takes its element's opacity, filter and blending)
                let veiled = piece.veil != 0 && !matches!(it.kind, Kind::Media { .. } | Kind::Sketch { .. } | Kind::Indent);
                if veiled {
                    host::style_on(piece.veil);
                }
                'item: {
                match it.kind {
                    Kind::Indent => {}
                    Kind::Bullet => {
                        host::begin();
                        host::circle(it.x + it.w * if it.rtl { 0.62 } else { 0.38 }, it.y - it.px * 0.3, it.px * 0.11);
                        host::fill(own_ink(ink(0.9)));
                    }
                    Kind::Check(on) => {
                        let s = it.px * 0.74;
                        let (x, y) = (if it.rtl { it.x + it.w - s - it.px * 0.04 } else { it.x + it.px * 0.04 }, it.y - s * 0.9);
                        rrect(x, y, s, s, s * 0.14);
                        host::stroke(own_ink(ink(0.8)), it.px * 0.07);
                        if on {
                            host::begin();
                            host::move_to(x + 0.2 * s, y + 0.52 * s);
                            host::line_to(x + 0.43 * s, y + 0.76 * s);
                            host::line_to(x + 0.85 * s, y + 0.18 * s);
                            host::stroke(own_ink(ink(0.95)), it.px * 0.11);
                        }
                    }
                    Kind::Rule => {
                        host::begin();
                        host::rect(it.x, it.y - 0.6, it.w, 1.2);
                        host::fill(own_ink(ink(0.45)));
                    }
                    Kind::Bar { h } => {
                        host::begin();
                        host::rect(it.x, it.y, it.w, h);
                        host::fill(ink(0.93));
                    }
                    Kind::Surd { h } => {
                        // the sign of a root: a tick, down, up to the top, and along over what it holds
                        let (k, th) = (it.px * 0.5, (it.px * 0.06).max(0.6));
                        host::begin();
                        host::move_to(it.x, it.y + h * 0.62);
                        host::line_to(it.x + k * 0.22, it.y + h * 0.56);
                        host::line_to(it.x + k * 0.5, it.y + h - th);
                        host::line_to(it.x + k * 0.92, it.y + th * 0.5);
                        host::line_to(it.x + it.w, it.y + th * 0.5);
                        host::stroke(ink(0.93), th);
                    }
                    Kind::Block { h, tone } => {
                        host::begin();
                        host::rect(it.x, it.y, it.w, h);
                        host::fill(ink_of(TONES[tone as usize % TONES.len()], if tone == 0 { 0.62 } else { 0.8 }));
                    }
                    Kind::Seg { dx, dy, tone } => {
                        let colour = ink_of(TONES[tone as usize % TONES.len()], 0.85);
                        if dx != 0.0 || dy != 0.0 {
                            host::begin();
                            host::move_to(it.x + dx, it.y + dy);
                            host::line_to(it.x, it.y);
                            host::stroke(colour, 1.7);
                        }
                        host::begin();
                        host::circle(it.x, it.y, 2.6);
                        host::fill(colour);
                    }
                    Kind::Fence { h } => {
                        // a bracket as high as what it holds, drawn rather than written
                        let (x, y, w, th) = (it.x, it.y, it.w, (it.px * 0.065).max(0.6));
                        let open = matches!(it.text.as_str(), "(" | "[" | "{" | "⟨" | "⌊" | "⌈");
                        // (a closing bracket is the opening one, seen from the other side)
                        let at = |u: f64| if open { x + w * u } else { x + w * (1.0 - u) };
                        host::begin();
                        match it.text.as_str() {
                            "|" => {
                                host::move_to(x + w / 2.0, y);
                                host::line_to(x + w / 2.0, y + h);
                            }
                            "‖" => {
                                host::move_to(x + w * 0.3, y);
                                host::line_to(x + w * 0.3, y + h);
                                host::move_to(x + w * 0.7, y);
                                host::line_to(x + w * 0.7, y + h);
                            }
                            "⟨" | "⟩" => {
                                host::move_to(at(0.9), y);
                                host::line_to(at(0.15), y + h / 2.0);
                                host::line_to(at(0.9), y + h);
                            }
                            "⌊" | "⌋" => {
                                host::move_to(at(0.3), y);
                                host::line_to(at(0.3), y + h);
                                host::line_to(at(0.95), y + h);
                            }
                            "⌈" | "⌉" => {
                                host::move_to(at(0.95), y);
                                host::line_to(at(0.3), y);
                                host::line_to(at(0.3), y + h);
                            }
                            "[" | "]" => {
                                host::move_to(at(0.95), y);
                                host::line_to(at(0.3), y);
                                host::line_to(at(0.3), y + h);
                                host::line_to(at(0.95), y + h);
                            }
                            "(" | ")" => {
                                host::move_to(at(0.9), y);
                                host::cubic_to(at(0.1), y + h * 0.22, at(0.1), y + h * 0.78, at(0.9), y + h);
                            }
                            _ => {
                                let r = (w * 0.9).min(h * 0.16);
                                host::move_to(at(0.95), y);
                                host::quad_to(at(0.52), y, at(0.52), y + r);
                                host::line_to(at(0.52), y + h / 2.0 - r);
                                host::quad_to(at(0.52), y + h / 2.0, at(0.08), y + h / 2.0);
                                host::quad_to(at(0.52), y + h / 2.0, at(0.52), y + h / 2.0 + r);
                                host::line_to(at(0.52), y + h - r);
                                host::quad_to(at(0.52), y + h, at(0.95), y + h);
                            }
                        }
                        host::stroke(ink(0.93), th);
                    }
                    Kind::Sketch { g, k, ox, oy, .. } => {
                        sketches.push((g, xf.at(it.x - ox * k, it.y - oy * k, k), px * k));
                    }
                    Kind::Media { id, what, h } => {
                        // a picture, a film, a page may have a style of its own (`img`, `video`, `.frame` in the
                        // notebook's CSS): a border with round corners, room inside, a shadow, and how it is shown
                        let styled = if h > 0.0 && it.w > 0.0 { piece.media } else { 0 };
                        if styled != 0 {
                            // (it keeps to the room it was laid out in: its box takes what it needs of that)
                            let room: Vec<f64> = (0..4).map(|i| host::style_num(styled, i)).collect();
                            let fit = ((it.w - room[1] - room[3]) / it.w).min((h - room[0] - room[2]) / h).clamp(0.4, 1.0);
                            let (iw, ih) = (it.w * fit, h * fit);
                            let (ix, iy) = (it.x + (it.w - iw) / 2.0, it.y + (h - ih) / 2.0);
                            host::style_box(styled, ix, iy, iw, ih);
                            host::style_on(styled);
                            // (and is cut to its corners)
                            let round = (host::style_num(styled, 4) - room[0].max(room[3])).max(0.0);
                            if round > 0.0 {
                                rrect(ix, iy, iw, ih, round);
                                host::clip();
                            }
                            self.paint_media(id, what, &it.text, ix, iy, iw, ih, xf, px);
                            host::style_off();
                        } else {
                            self.paint_media(id, what, &it.text, it.x, it.y, it.w, h, xf, px);
                        }
                        host::xf(xf);
                        if it.depth == 0 && !self.on_card && what != mark::WIDGET && px * 10.0 >= 4.0 && it.w * px >= 30.0 {
                            // the corner to pull at: at the far end, a little outside
                            let (cx, cy, dir) = if self.rtl() { (it.x, it.y + h, -1.0) } else { (it.x + it.w, it.y + h, 1.0) };
                            let (o, l) = (3.0, 9.0);
                            host::begin();
                            host::move_to(cx + dir * (o - l), cy + o);
                            host::line_to(cx + dir * o, cy + o);
                            host::line_to(cx + dir * o, cy + o - l);
                            host::stroke(ink(0.45), 1.4);
                        }
                    }
                    Kind::Text => {
                        let blank = it.text.trim().is_empty();
                        if it.px * px < 3.0 {
                            if !blank {
                                host::begin();
                                host::rect(it.x, it.y - it.px * 0.5, it.w, it.px * 0.4);
                                host::fill(ink(if it.style & DIM != 0 { 0.2 } else { 0.42 }));
                            }
                            break 'item;
                        }
                        let (mut missing, mut several) = (false, false);
                        if it.link != 0 && it.style & LINK != 0 {
                            if let Some(l) = lay.links.get(it.link as usize - 1) {
                                missing = l.kind != LinkKind::Url && !mark::marker_tag(&l.name) && self.index.resolve(&l.name).is_none()
                                    && mark::book_link(&l.name).is_none_or(|(id, _)| self.library.here && !self.library.books.iter().any(|b| b.id == id));
                                several = !self.index.shared_by(&l.name).is_empty();
                            }
                        }
                        // as its element is styled (see `paint_pieces`): bold or slanted or neither, and - in a
                        // box - smaller by what the box takes at its sides, about the middle of the box.
                        // Bold writing is wider: it is written smaller by as much, and keeps to its room
                        let tbits = (bits | piece.on) & !piece.off;
                        let (mut dpx, mut dx, mut dw) = (it.px, it.x, it.w);
                        if piece.fit > 0.0 && piece.fit < 1.0 {
                            dpx *= piece.fit;
                            dw *= piece.fit;
                            dx = piece.c + (it.x - piece.c) * piece.fit;
                        }
                        if tbits != bits && !blank {
                            let now = self.meas.raw(tbits, dpx, &it.text).max(1e-6);
                            if now > dw {
                                dpx *= (dw / now).max(0.75);
                            }
                            if it.rtl {
                                // (written from the right, it ends where it would have begun)
                                dx = dx + dw - self.meas.raw(tbits, dpx, &it.text);
                            }
                        }
                        if it.style & MARK != 0 {
                            // (as a marker does it: yellow that the paper shows through, under the writing)
                            // (not the blank a line ends with)
                            let last = std::ptr::eq(it, &lay.items[line.i1 as usize - 1]);
                            let mw = if last && it.text.ends_with(' ') { self.meas.raw(bits, it.px, it.text.trim_end()) } else { it.w };
                            // (a marked word the style sheet has given a ground has that one)
                            if !piece.boxed {
                                host::begin();
                                host::rect(if it.rtl { it.x + it.w - mw } else { it.x }, it.y - it.px * 0.84, mw, it.px * 1.12);
                                host::fill(marked_ink());
                            }
                        } else if piece.boxed {
                        } else if it.style & MONO != 0 && (it.style & DIM == 0 || it.style & ITAL != 0) && it.px > 13.5 && !lay.decos.iter().any(|d| d.kind == DecoKind::Code && it.y > d.y && it.y < d.y + d.h) {
                            // (a block of code has its ground already: only code within a line gets one)
                            host::begin();
                            host::rect(it.x - 1.0, it.y - it.px * 0.84, it.w + 2.0, it.px * 1.12);
                            host::fill(ink(0.06));
                        }
                        let alpha = if it.style & DIM != 0 {
                            0.4
                        } else if missing {
                            0.62
                        } else {
                            0.93
                        };
                        let colour = own_ink(if it.style & mark::TINT != 0 { tint(alpha) } else { ink(alpha) });
                        if !blank {
                            // (code is written from the left wherever it stands: `=sum`, not `sum=`)
                            host::font(tbits | if it.rtl && it.style & MONO == 0 { RTL } else { 0 }, dpx);
                            host::text(&it.text, dx, it.y, colour);
                        }
                        let lined = if it.style & LINK != 0 { it.style & DIM == 0 && (piece.line >= 0 || several) } else { piece.line > 0 && !blank };
                        if lined {
                            let tw = if it.text.ends_with(' ') { self.meas.raw(tbits, dpx, it.text.trim_end()).min(dw) } else { dw };
                            let ux = if it.rtl { dx + self.meas.raw(tbits, dpx, &it.text).min(dw) - tw } else { dx };
                            if missing {
                                host::dash(it.px * 0.14, it.px * 0.14);
                                host::begin();
                                host::move_to(ux, it.y + it.px * 0.15);
                                host::line_to(ux + tw, it.y + it.px * 0.15);
                                host::stroke(own_ink(ink(0.55)), it.px * 0.055);
                                host::dash(0.0, 0.0);
                            } else {
                                host::begin();
                                host::rect(ux, it.y + it.px * 0.12, tw, it.px * 0.055);
                                // (a double line: several notes bear this name)
                                if several {
                                    host::rect(ux, it.y + it.px * 0.23, tw, it.px * 0.055);
                                }
                                host::fill(own_ink(ink(0.7)));
                            }
                        }
                        if (it.style & STRIKE != 0 && piece.strike >= 0 || piece.strike > 0) && !blank {
                            host::begin();
                            host::rect(dx, it.y - dpx * 0.3, dw, dpx * 0.06);
                            host::fill(own_ink(ink(0.8)));
                        }
                    }
                }
                }
                if veiled {
                    host::style_off();
                }
            }
        }
        for (g, a2, sc2) in sketches {
            if let Some(&(die, face)) = self.index.sketches.get(&g) {
                for s in self.store.dice[die].faces[face].strokes.iter().filter(|s| s.g == g) {
                    draw_stroke(s, &a2, sc2, ink_of(s.c, 0.93), 0.0);
                }
            }
        }
        if let Some(o) = caret {
            let li = mark::line_of(lay, o);
            if let Some(line) = lay.lines.get(li) {
                let meas = &mut self.meas;
                let x = mark::caret_x(lay, li, o, &mut |b, p, s| meas.raw(b, p, s));
                let (sx, sy) = xf.apply(x, line.top + line.h);
                // (in a picture of the sheet: where that lies on the screen)
                let (sx, sy) = match self.lift {
                    Some(up) => up.apply(sx, sy),
                    None => (sx, sy),
                };
                host::edit_at(sx, sy);
                self.caret_y = Some(sy);
                if (self.now - self.caret_t) % 1060.0 < 530.0 {
                    let cw = (1.5 / px).max(0.7);
                    host::xf(xf);
                    host::begin();
                    host::rect(x - cw / 2.0, line.top + line.h * 0.1, cw, line.h * 0.8);
                    host::fill(ink(0.95));
                }
            }
        }
    }

    // ------------------------------------------------------------ threads

    /// Where a link starts on paper.
    pub fn origin_anchor(&mut self, l: &LinkRec) -> Option<(usize, usize, f64, f64)> {
        match l.from {
            Origin::Block { id, s, e } => {
                let bi = self.store.block_at(l.die, l.face, id)?;
                let lay = self.layout_for(l.die, l.face, bi, self.is_editing(id));
                let sn = self.seen(l.die, l.face, bi, lay.h);
                let b = &self.store.dice[l.die].faces[l.face].blocks[bi];
                let unit = b.size / EM;
                if let Some(it) = lay.items.iter().find(|it| it.depth == 0 && it.s >= s && it.e <= e) {
                    return Some((l.die, l.face, b.x + (it.x + it.w * 0.5) * unit, b.y + sn.y(it.y + it.px * 0.2) * unit));
                }
                // a transclusion: at the bar that stands beside it
                let it = lay.items.iter().find(|it| it.s == s && it.e == e)?;
                let y = it.y - it.px * 0.3;
                let bar = lay.decos.iter().find(|d| d.kind == mark::DecoKind::Embed && d.y <= y && y <= d.y + d.h).map(|d| d.x + d.w * 0.5).unwrap_or(3.0);
                Some((l.die, l.face, b.x + bar * unit, b.y + sn.y(y) * unit))
            }
            Origin::Sketch { g } => {
                let bb = self.store.sketch_bbox(l.die, l.face, g)?;
                Some((l.die, l.face, (bb.0 + bb.2) / 2.0, bb.3))
            }
        }
    }

    /// Where a link arrives on paper.
    pub fn target_anchor(&mut self, t: &Target) -> Option<(usize, usize, f64, f64)> {
        match *t {
            Target::Block { die, face, id, off } => {
                let bi = self.store.block_at(die, face, id)?;
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let b = &self.store.dice[die].faces[face].blocks[bi];
                let unit = b.size / EM;
                let line = lay.lines.iter().find(|l| l.s <= off && off <= l.e).or(lay.lines.first())?;
                // just before the line begins: to its left, or to its right where it reads from the right
                let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
                for it in lay.items.get(line.i0 as usize..line.i1 as usize).unwrap_or(&[]) {
                    x0 = x0.min(it.x);
                    x1 = x1.max(it.x + it.w);
                }
                if x0 > x1 {
                    (x0, x1) = (line.x, line.x);
                }
                let gap = 0.45 * line.h;
                let x = if line.rtl { x1 + gap } else { x0 - gap };
                Some((die, face, b.x + x * unit, b.y + self.seen(die, face, bi, lay.h).y(line.top + line.h * 0.5) * unit))
            }
            Target::Sketch { die, face, g } => {
                let bb = self.store.sketch_bbox(die, face, g)?;
                Some((die, face, (bb.0 + bb.2) / 2.0, bb.1))
            }
            Target::Source(_) | Target::Face { .. } => None,
        }
    }

    /// Where the mark of a link from another sheet stands: at the far end of the
    /// line it means - top right of a note, top left where it reads from the right.
    /// (Where the line begins is kept for the threads that arrive on this sheet.)
    pub fn back_anchor(&mut self, t: &Target) -> Option<(usize, usize, f64, f64)> {
        match *t {
            Target::Block { die, face, id, off } => {
                let bi = self.store.block_at(die, face, id)?;
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let b = &self.store.dice[die].faces[face].blocks[bi];
                let unit = b.size / EM;
                let line = lay.lines.iter().find(|l| l.s <= off && off <= l.e).or(lay.lines.first())?;
                let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
                for it in lay.items.get(line.i0 as usize..line.i1 as usize).unwrap_or(&[]) {
                    x0 = x0.min(it.x);
                    x1 = x1.max(it.x + it.w);
                }
                if x0 > x1 {
                    (x0, x1) = (line.x, line.x);
                }
                let gap = 0.45 * line.h;
                // (the first line of a note: the corner of the whole note, however short that line is)
                let first = lay.lines.first().map(|l| l.s == line.s).unwrap_or(false);
                let x = if line.rtl {
                    (if first { x0.min(0.0) } else { x0 }) - gap
                } else {
                    (if first { x1.max(lay.w) } else { x1 }) + gap
                };
                Some((die, face, b.x + x * unit, b.y + self.seen(die, face, bi, lay.h).y(line.top + line.h * 0.5) * unit))
            }
            _ => self.target_anchor(t),
        }
    }

    /// Which way a thread travels as it arrives, on the screen: into the line from
    /// where the line begins, or down onto a drawing.
    fn arrival(&mut self, t: &Target) -> (f64, f64) {
        match *t {
            Target::Block { die, face, id, off } => {
                let Some(bi) = self.store.block_at(die, face, id) else { return (1.0, 0.0) };
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let rtl = lay.lines.iter().find(|l| l.s <= off && off <= l.e).or(lay.lines.first()).map(|l| l.rtl).unwrap_or(false);
                (if rtl { -1.0 } else { 1.0 }, 0.0)
            }
            _ => (0.0, 1.0),
        }
    }

    /// How far the word (or the drawing) a link starts from reaches above the
    /// point where its thread is tied on, in paper units.
    fn origin_rise(&mut self, l: &LinkRec) -> f64 {
        match l.from {
            Origin::Block { id, s, e } => {
                let Some(bi) = self.store.block_at(l.die, l.face, id) else { return 0.0 };
                let lay = self.layout_for(l.die, l.face, bi, self.is_editing(id));
                let unit = self.store.dice[l.die].faces[l.face].blocks[bi].size / EM;
                lay.items.iter().find(|it| it.depth == 0 && it.s >= s && it.e <= e).map(|it| it.px * 1.05 * unit).unwrap_or(0.0)
            }
            Origin::Sketch { g } => self.store.sketch_bbox(l.die, l.face, g).map(|bb| bb.3 - bb.1).unwrap_or(0.0),
        }
    }

    /// Seen from sheet `fc` of the drawn die `d` at `fr`, standing at `p`: which
    /// way (in view space) does one set off to get to sheet `face` of die `die`?
    /// Towards the edge behind which that sheet lies; towards the die in the
    /// middle, if it is in there; outwards, if it is further out.
    fn way(&self, fr: &Sim, d: usize, fc: usize, p: V3, die: usize, face: usize) -> V3 {
        let centre = fr.apply(sheet_point(&fr.m, fc, 0.5, 0.5));
        // the sheet of `d` on (or under) which the other end lies
        let mut side = if die == d { Some(face) } else { None };
        let mut at = die;
        while side.is_none() {
            let Some((par, slot)) = self.store.dice.get(at).and_then(|x| x.parent) else { break };
            if par == d {
                side = Some(slot_face(slot).0);
            }
            at = par;
        }
        let mut v = match side {
            Some(f) if f == fc => centre - p,
            Some(f) => {
                let n = fr.m.mul_v(FN[f]);
                if n.z < -0.5 {
                    // on the back: round the nearer edge
                    v3(if p.x >= centre.x { 1.0 } else { -1.0 }, 0.0, 0.0)
                } else {
                    n
                }
            }
            None => p - centre,
        };
        v.z = 0.0;
        if v.len() < 1e-9 {
            v = v3(0.6, 0.8, 0.0);
        }
        v.unit()
    }

    /// The drawn die on which a place on paper can be shown. For dice too small
    /// or too deep to be drawn, that is the pip they are in.
    fn seat(&self, die: usize, face: usize, a: f64, b: f64) -> Option<(Sim, usize, usize, f64, f64)> {
        let (mut d, mut f, mut a, mut b) = (die, face, a, b);
        loop {
            if let Some(fr) = self.frames.iter().find(|x| x.0 == d).map(|x| x.1) {
                if fr.k >= 14.0 {
                    return Some((fr, d, f, a, b));
                }
            }
            let (p, slot) = self.store.dice.get(d)?.parent?;
            let (pf, pi) = slot_face(slot);
            (a, b) = pips(pf)[pi];
            d = p;
            f = pf;
        }
    }

    /// Is a point in view space hidden behind the die at `fr`?
    fn hidden_by(fr: &Sim, p: V3) -> bool {
        let inv = fr.inv();
        let l = inv.apply(p);
        let dir = fr.m.t().mul_v(v3(0.0, 0.0, 1.0));
        let Some((t0, t1)) = ray_cube(l, dir) else { return false };
        if t1 <= 1e-7 {
            return false;
        }
        if t0 < -1e-7 {
            // inside the die: visible only when looking out through the recess in a sheet
            let (_, a, b) = face_at(l + dir * t1);
            return (a - 0.5).abs() > child_k() / 2.0 || (b - 0.5).abs() > child_k() / 2.0;
        }
        true
    }

    fn over_paper(fr: &Sim, p: V3) -> bool {
        let l = fr.inv().apply(p);
        let dir = fr.m.t().mul_v(v3(0.0, 0.0, -1.0));
        matches!(ray_cube(l, dir), Some((_, t1)) if t1 > 1e-7)
    }

    fn draw_threads(&mut self) {
        let n = self.index.links.len();
        let subject = self.subject();
        let big: Vec<(usize, Sim)> = self.frames.iter().filter(|f| f.1.k >= 14.0).cloned().collect();
        if big.is_empty() {
            return;
        }
        // The dice that are drawn; and for the others - too small, or too deep - the pip
        // they are seen as (looked up once a frame; None: not to be seen at all).
        let nd = self.store.dice.len();
        let mut drawn = vec![false; nd];
        for b in &big {
            if b.0 < nd {
                drawn[b.0] = true;
            }
        }
        let mut pip: Vec<Option<Option<(usize, usize, f64, f64)>>> = vec![None; nd];
        for li in 0..n {
            let (ldie, lface, from, to) = {
                let l = &self.index.links[li];
                (l.die, l.face, l.from, l.to)
            };
            let Some(to) = to else { continue };
            if let (Origin::Block { id, .. }, Target::Block { id: tid, .. }) = (from, to) {
                if id == tid {
                    continue;
                }
            }
            let (tdie, tface) = match to {
                Target::Block { die, face, .. } | Target::Sketch { die, face, .. } => (die, face),
                Target::Source(_) | Target::Face { .. } => continue,
            };
            if ldie >= nd || tdie >= nd {
                continue;
            }
            // Most links of a large notebook lie wholly on dice that are not drawn. Both their
            // ends are pips then: nowhere, or one and the same - and there is nothing to draw,
            // and no need to lay out either note to find that out.
            if !drawn[ldie] && !drawn[tdie] {
                let mut at = |d: usize, f: usize| *pip[d].get_or_insert_with(|| self.seat(d, f, 0.0, 0.0).map(|s| (s.1, s.2, s.3, s.4)));
                let (a, b) = (at(ldie, lface), at(tdie, tface));
                if a == b {
                    continue;
                }
            }
            let l = self.index.links[li].clone();
            let (sx, sy) = self.stretch();
            // a step on the screen (right, down), as a step in view space
            let step = |dx: f64, dy: f64| v3(dx / sx, -dy / sy, 0.0);
            // (where on its sheet an end lies only matters when that sheet is drawn)
            let sa = if drawn[ldie] {
                let Some((ad, af, aa, ab)) = self.origin_anchor(&l) else { continue };
                self.seat(ad, af, aa, ab)
            } else {
                self.seat(ldie, lface, 0.0, 0.0)
            };
            let sb = if drawn[tdie] {
                let Some((bd, bf, ba, bb)) = self.target_anchor(&to) else { continue };
                self.seat(bd, bf, ba, bb)
            } else {
                self.seat(tdie, tface, 0.0, 0.0)
            };
            if sa.is_none() && sb.is_none() {
                continue;
            }
            // an end is in sight when its sheet faces us and it lies inside the window
            let (w, h) = (self.w, self.h);
            let sight = |s: &Option<(Sim, usize, usize, f64, f64)>| match s {
                Some((fr, _, fc, a, b)) => {
                    let p = fr.apply(sheet_point(&fr.m, *fc, *a, *b));
                    // (a die too small to read is out of sight too: its threads would only be a tangle)
                    let (sx, sy) = self.screen(p);
                    fr.k > 110.0 && fr.m.mul_v(FN[*fc]).z > 0.06 && sx > -24.0 && sx < w + 24.0 && sy > -24.0 && sy < h + 24.0
                }
                None => false,
            };
            let (va, vb) = (sight(&sa), sight(&sb));
            let pts3: Vec<V3>;
            let mut boxes: Vec<Sim> = Vec::new();
            let ends: (bool, bool);
            let mut back = false;
            match (sa, sb) {
                (Some((fa, da, fca, a1, a2)), Some((fb, db, fcb, b1, b2))) if va && vb => {
                    if da == db && fca == fcb && (a1 - b1).hypot(a2 - b2) < 1e-9 {
                        continue;
                    }
                    let (pa, pb) = (fa.apply(sheet_point(&fa.m, fca, a1, a2)), fb.apply(sheet_point(&fb.m, fcb, b1, b2)));
                    let (na, nb) = (fa.m.mul_v(FN[fca]), fb.m.mul_v(FN[fcb]));
                    let dist = (pb - pa).len();
                    let (c1, c2) = if da == db && fca == fcb {
                        // on one sheet: a shallow bow that comes in to where the line begins
                        let bow = na.cross(pb - pa) * 0.13 + na * (0.16 * dist);
                        let (tx, ty) = self.arrival(&to);
                        let run = 0.3 * dist + 14.0;
                        (pa + (pb - pa) * 0.3 + bow, pb - step(tx * run, ty * run) + na * (0.1 * dist))
                    } else {
                        let lift = 0.3 * dist + 0.03 * fa.k.min(fb.k);
                        (pa + na * lift, pb + nb * lift)
                    };
                    pts3 = (0..=32)
                        .map(|i| {
                            let t = i as f64 / 32.0;
                            let u = 1.0 - t;
                            pa * (u * u * u) + c1 * (3.0 * u * u * t) + c2 * (3.0 * u * t * t) + pb * (t * t * t)
                        })
                        .collect();
                    for d in [da, db] {
                        for b in &big {
                            if (b.0 == d || self.store.is_ancestor(b.0, d)) && !boxes.iter().any(|x| x == &b.1) {
                                boxes.push(b.1);
                            }
                        }
                    }
                    ends = (true, true);
                }
                _ if va || vb => {
                    // the other end is out of sight: a short thread that sets off the way it lies
                    let from_here = va;
                    if !from_here {
                        // one mark for a note, however many link to it from elsewhere: a click on it goes
                        // there, or lays them out to choose from
                        if self.threads.iter().any(|t| t.back && self.index.links[t.link].to.map(|x| x.same(&to)).unwrap_or(false)) {
                            continue;
                        }
                        back = true;
                    }
                    // (what comes from another sheet is marked at the far corner: where the
                    // line begins, the threads of this sheet arrive)
                    let sb = if from_here { sb } else { self.back_anchor(&to).and_then(|(d, f, a, b)| self.seat(d, f, a, b)) };
                    let near = if from_here { sa } else { sb };
                    let Some((fr, d, fc, a1, a2)) = near else { continue };
                    let p = fr.apply(sheet_point(&fr.m, fc, a1, a2));
                    let nrm = fr.m.mul_v(FN[fc]);
                    let (odie, oface) = if from_here { (tdie, tface) } else { (l.die, l.face) };
                    let v = self.way(&fr, d, fc, p, odie, oface);
                    // the same, as a direction on the screen
                    let (mut ux, mut uy) = (v.x * sx, -v.y * sy);
                    let n = ux.hypot(uy).max(1e-9);
                    (ux, uy) = (ux / n, uy / n);
                    let len = (0.03 * fr.k).clamp(13.0, 24.0);
                    let (from, to_pt) = if from_here {
                        // it leaves the word through the gap between the lines; upwards, from the top of the word
                        let mut start = p;
                        if uy < -0.3 {
                            start = p + step(0.0, -self.origin_rise(&l) * fr.k);
                        } else if uy < 0.42 {
                            uy = 0.42;
                            let n = ux.hypot(uy);
                            (ux, uy) = (ux / n, uy / n);
                        }
                        (start, start + step(ux * len, uy * len))
                    } else {
                        // it comes in to where the line begins, from the side its origin lies on
                        let (tx, ty) = self.arrival(&to);
                        let (mut wx, mut wy) = if ty == 0.0 { (-tx, -0.8 * uy) } else { (-0.6 * ux, ty) };
                        let n = wx.hypot(wy).max(1e-9);
                        (wx, wy) = (wx / n, wy / n);
                        (ux, uy) = (wx, wy);
                        (p - step(wx * len, wy * len), p)
                    };
                    let c = from + step((ux - uy * 0.2) * 0.5 * len, (uy + ux * 0.2) * 0.5 * len);
                    let lift = nrm * 2.0;
                    pts3 = (0..=8)
                        .map(|i| {
                            let t = i as f64 / 8.0;
                            let u = 1.0 - t;
                            from * (u * u) + c * (2.0 * u * t) + to_pt * (t * t) + lift
                        })
                        .collect();
                    for b in &big {
                        if b.0 == d || self.store.is_ancestor(b.0, d) {
                            boxes.push(b.1);
                        }
                    }
                    ends = (from_here, !from_here);
                }
                _ => continue,
            }
            let pts: Vec<(f64, f64)> = pts3.iter().map(|p| self.screen(*p)).collect();
            let mut st = Vec::with_capacity(pts.len());
            for i in 0..pts3.len() - 1 {
                let mid = (pts3[i] + pts3[i + 1]) * 0.5;
                st.push(if boxes.iter().any(|b| Self::hidden_by(b, mid)) {
                    2
                } else if boxes.iter().any(|b| Self::over_paper(b, mid)) {
                    1
                } else {
                    0
                });
            }
            if st.iter().all(|&s| s == 2) {
                continue;
            }
            // quiet by default; loud when pointed at, or when it belongs to the note in hand
            let origin = match l.from {
                Origin::Block { id, .. } => Target::Block { die: l.die, face: l.face, id, off: 0 },
                Origin::Sketch { g } => Target::Sketch { die: l.die, face: l.face, g },
            };
            let loud = self.hot == Some(li) || subject.map(|s| s.same(&origin) || s.same(&to)).unwrap_or(false);
            let tone = if loud { 0.97 } else { 0.5 };
            host::xf_id();
            let mut i = 0;
            while i < st.len() {
                let mut j = i;
                while j + 1 < st.len() && st[j + 1] == st[i] {
                    j += 1;
                }
                let run = |dash: (f64, f64), col: u32, wd: f64| {
                    host::dash(dash.0, dash.1);
                    host::begin();
                    host::move_to(pts[i].0, pts[i].1);
                    for p in &pts[i + 1..=j + 1] {
                        host::line_to(p.0, p.1);
                    }
                    host::stroke(col, wd);
                };
                let dashed = if l.embed { (5.0, 4.0) } else { (0.0, 0.0) };
                match (st[i], loud) {
                    (0, false) => run(dashed, cream(0.55), 1.1),
                    (0, true) => run(dashed, cream(0.98), 2.0),
                    (1, false) => {
                        run((0.0, 0.0), ground(0.4), 2.6);
                        run(dashed, ink(0.42), 1.0);
                    }
                    (1, true) => {
                        run((0.0, 0.0), ground(0.92), 4.6);
                        run(dashed, ink(0.97), 2.0);
                    }
                    (_, false) => {}
                    (_, true) => run((1.5, 4.0), ink(0.5), 1.4),
                }
                i = j + 1;
            }
            host::dash(0.0, 0.0);
            let last = pts.len() - 1;
            if ends.0 && st[0] != 2 {
                host::begin();
                host::circle(pts[0].0, pts[0].1, if loud { 3.4 } else { 2.3 });
                host::fill(if st[0] == 1 { ink(tone) } else { cream(tone) });
            } else if st[0] != 2 {
                host::begin();
                host::circle(pts[0].0, pts[0].1, 2.6);
                host::stroke(if st[0] == 1 { ink(tone) } else { cream(tone) }, 1.2);
            }
            if st[last - 1] != 2 {
                let col = if st[last - 1] == 1 { ink(tone) } else { cream(tone) };
                if ends.1 {
                    let (dx, dy) = (pts[last].0 - pts[last - 1].0, pts[last].1 - pts[last - 1].1);
                    let len = dx.hypot(dy).max(1e-9);
                    let (ux, uy) = (dx / len, dy / len);
                    host::begin();
                    host::move_to(pts[last].0 - ux * 8.0 - uy * 3.4, pts[last].1 - uy * 8.0 + ux * 3.4);
                    host::line_to(pts[last].0, pts[last].1);
                    host::line_to(pts[last].0 - ux * 8.0 + uy * 3.4, pts[last].1 - uy * 8.0 - ux * 3.4);
                    host::stroke(col, if loud { 2.0 } else { 1.2 });
                } else {
                    host::begin();
                    host::circle(pts[last].0, pts[last].1, 2.6);
                    host::stroke(col, 1.2);
                }
            }
            self.threads.push(Thread { pts, st, link: li, back });
        }
    }

    /// The thread under a point, and whether the point is nearer to its start.
    pub fn thread_at(&self, x: f64, y: f64) -> Option<(usize, bool)> {
        let mut best: Option<(usize, bool, f64)> = None;
        for (ti, t) in self.threads.iter().enumerate() {
            for i in 0..t.st.len() {
                if t.st[i] == 2 {
                    continue;
                }
                let d = dist_seg(x, y, t.pts[i].0, t.pts[i].1, t.pts[i + 1].0, t.pts[i + 1].1);
                // (the mark of a backlink is small: it is easier to hit than it looks)
                if d < (if t.back { 10.0 } else { 6.5 }) && best.map(|b| d < b.2).unwrap_or(true) {
                    best = Some((ti, i * 2 < t.st.len(), d));
                }
            }
        }
        best.map(|b| (b.0, b.1))
    }

    // ------------------------------------------------------------ buttons and notices

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn chip(&mut self, x: f64, y: f64, label: &str, on: bool, id: Option<BtnId>, bits: u8, px: f64, pad: f64) -> f64 {
        let h = px * 2.2;
        let w = self.meas.width(bits, px, label) + pad * 2.0;
        // where languages read from the right, the whole interface changes sides
        let x = if self.rtl() { self.w - x - w } else { x };
        rrect(x, y, w, h, h * 0.28);
        host::fill(if on { ink(0.97) } else { ground(0.95) });
        host::stroke(if on { ground(0.5) } else { ink(0.35) }, 1.0);
        host::font(bits | self.dir(label), px);
        host::text(label, x + pad, y + h * 0.5 + px * 0.34, if on { ground(1.0) } else { ink(0.95) });
        if let Some(id) = id {
            self.ui.push(Btn { x, y, w, h, id, label: label.to_string(), on });
        }
        w
    }

    /// A button of the tool bar: what it does, and - small - the key that does the same.
    #[allow(clippy::too_many_arguments)]
    fn key_chip(&mut self, x: f64, y: f64, label: &str, key: &str, on: bool, id: BtnId, px: f64, pad: f64) -> f64 {
        if key.is_empty() {
            return self.chip(x, y, label, on, Some(id), 0, px, pad);
        }
        let h = px * 2.2;
        let kpx = px * 0.72;
        let (lw, kw) = (self.meas.width(0, px, label), self.meas.width(MONO, kpx, key));
        let w = lw + kw + pad * 2.0 + 6.0;
        let rtl = self.rtl();
        let x = if rtl { self.w - x - w } else { x };
        rrect(x, y, w, h, h * 0.28);
        host::fill(if on { ink(0.97) } else { ground(0.95) });
        host::stroke(if on { ground(0.5) } else { ink(0.35) }, 1.0);
        let (lx, kx) = if rtl { (x + pad + kw + 6.0, x + pad) } else { (x + pad, x + pad + lw + 6.0) };
        host::font(self.dir(label), px);
        host::text(label, lx, y + h * 0.5 + px * 0.34, if on { ground(1.0) } else { ink(0.95) });
        host::font(MONO, kpx);
        host::text(key, kx, y + h * 0.5 + px * 0.34, if on { ground(0.6) } else { ink(0.5) });
        self.ui.push(Btn { x, y, w, h, id, label: label.to_string(), on });
        w
    }

    fn key_chip_w(&mut self, label: &str, key: &str, px: f64, pad: f64) -> f64 {
        let lw = self.meas.width(0, px, label) + pad * 2.0;
        if key.is_empty() {
            lw
        } else {
            lw + self.meas.width(MONO, px * 0.72, key) + 6.0
        }
    }

    /// The font bit for the direction a text is to be set in.
    pub(crate) fn dir(&self, text: &str) -> u8 {
        if mark::reads_rtl(text).unwrap_or(self.rtl()) {
            RTL
        } else {
            0
        }
    }

    /// The threads out of sight, or back: a small square with a thread on it - struck out where
    /// there are none to be seen. (Not where the notebook has no thread at all.)
    /// The whole screen for the notebook, or the screen given back: a square in the corner, where a finger
    /// works the page (a phone, a tablet: there the browser's own bars take what the sheet needs) and the
    /// page may have the screen - and wherever it has it, so that there is a way back. `true` if drawn.
    pub(crate) fn whole_button(&mut self, x: f64, y: f64, side: f64) -> bool {
        let on = self.whole == 2;
        if !(on || (self.whole == 1 && self.fingers)) {
            return false;
        }
        let x = if self.rtl() { self.w - x - side } else { x };
        host::xf_id();
        rrect(x, y, side, side, side * 0.28);
        host::fill(ground(0.95));
        host::stroke(ink(0.35), 1.0);
        // (four corners: of the screen, when it is to be had; turned inward, when it is to be given back)
        let (near, far, arm) = (side * 0.27, side * 0.73, side * 0.17);
        for (cx, cy, sx, sy) in [(near, near, 1.0, 1.0), (far, near, -1.0, 1.0), (near, far, 1.0, -1.0), (far, far, -1.0, -1.0)] {
            // the corner stands at (cx, cy) and opens to the middle; turned inward it stands nearer the middle and opens outward
            let (px, py, dx, dy) = if on { (x + cx + sx * arm, y + cy + sy * arm, -sx, -sy) } else { (x + cx, y + cy, sx, sy) };
            host::begin();
            host::move_to(px + dx * arm, py);
            host::line_to(px, py);
            host::line_to(px, py + dy * arm);
            host::stroke(ink(0.85), 1.6);
        }
        let u = self.t();
        self.ui.push(Btn { x, y, w: side, h: side, id: BtnId::Whole, label: (if on { u.whole_screen_off } else { u.whole_screen }).to_string(), on });
        true
    }

    /// (`true` if drawn)
    pub(crate) fn threads_button(&mut self, x: f64, y: f64, side: f64) -> bool {
        if !self.store.unthreaded && !self.index.links.iter().any(|l| l.to.is_some()) {
            return false;
        }
        let off = self.store.unthreaded;
        let x = if self.rtl() { self.w - x - side } else { x };
        host::xf_id();
        rrect(x, y, side, side, side * 0.28);
        host::fill(ground(0.95));
        host::stroke(ink(0.35), 1.0);
        // (a thread: where it is written a ring, where it leads an arrow)
        let (a, b) = ((x + side * 0.27, y + side * 0.7), (x + side * 0.73, y + side * 0.3));
        let strong = if off { 0.4 } else { 0.85 };
        host::begin();
        host::move_to(a.0, a.1);
        host::quad_to(x + side * 0.3, y + side * 0.24, b.0 - side * 0.04, b.1);
        host::stroke(ink(strong), 1.5);
        host::begin();
        host::circle(a.0, a.1, side * 0.075);
        host::fill(ink(strong));
        host::begin();
        host::move_to(b.0 + side * 0.03, b.1);
        host::line_to(b.0 - side * 0.14, b.1 - side * 0.1);
        host::line_to(b.0 - side * 0.14, b.1 + side * 0.1);
        host::fill(ink(strong));
        if off {
            host::begin();
            host::move_to(x + side * 0.22, y + side * 0.22);
            host::line_to(x + side * 0.78, y + side * 0.78);
            host::stroke(ink(0.9), 1.8);
        }
        let u = self.t();
        self.ui.push(Btn { x, y, w: side, h: side, id: BtnId::Threads, label: (if off { u.show_threads } else { u.hide_threads }).to_string(), on: off });
        true
    }

    pub(crate) fn chip_w(&mut self, label: &str, bits: u8, px: f64, pad: f64) -> f64 {
        self.meas.width(bits, px, label) + pad * 2.0
    }

    /// A note or a drawing as a box on the screen (a note being written in: its
    /// whole frame, grips included).
    pub fn target_box(&mut self, t: &Target) -> Option<(f64, f64, f64, f64)> {
        let (die, face, bb) = match *t {
            Target::Block { die, face, id, .. } => {
                let bi = self.store.block_at(die, face, id)?;
                let editing = self.is_editing(id);
                let lay = self.layout_for(die, face, bi, editing);
                let sn = self.seen(die, face, bi, lay.h);
                let b = &self.store.dice[die].faces[face].blocks[bi];
                let unit = b.size / EM;
                let (fl, fr, _) = self.bar_sides(if editing { b.w / unit } else { (b.w / unit).max(lay.w) }, sn.long);
                if editing {
                    (die, face, (b.x + (fl - 9.0) * unit, b.y - 4.0 * unit, b.x + (fr + 9.0) * unit, b.y + (sn.h + 4.0) * unit))
                } else if sn.long {
                    (die, face, (b.x + fl * unit, b.y - 4.0 * unit, b.x + fr * unit, b.y + (sn.h + 4.0) * unit))
                } else {
                    (die, face, (b.x, b.y, b.x + lay.w.max(EM) * unit, b.y + lay.h * unit))
                }
            }
            Target::Sketch { die, face, g } => (die, face, self.store.sketch_bbox(die, face, g)?),
            Target::Source(_) | Target::Face { .. } => return None,
        };
        let aff = self.face_aff(&self.frame_of(die), face);
        let (p, q) = (aff.apply(bb.0, bb.1), aff.apply(bb.2, bb.3));
        Some((p.0.min(q.0), p.1.min(q.1), p.0.max(q.0), p.1.max(q.1)))
    }

    /// Where the caret is on the screen: its x, and the top and the foot of its line.
    pub fn caret_screen(&mut self) -> Option<(f64, f64, f64)> {
        let ed = self.edit.clone()?;
        // (in the page's text field, where that lies over the note: within what shows of it)
        if let (Some(at), Some((_, cx, ct, cb, ..))) = (self.field_of(ed.id), self.field_lu()) {
            let band = |v: f64| at.y + v.clamp(at.top, at.bot);
            return Some((at.x + cx * at.px, band(ct * at.px), band(cb * at.px)));
        }
        let bi = self.store.block_at(ed.die, ed.face, ed.id)?;
        let fr = self.frame_of(ed.die);
        if fr.m.mul_v(FN[ed.face]).z <= 0.05 {
            return None;
        }
        let lay = self.layout_for(ed.die, ed.face, bi, true);
        let head = ed.head() as u32;
        let li = mark::line_of(&lay, head);
        let (top, h) = lay.lines.get(li).map(|l| (l.top, l.h))?;
        self.type_of(ed.die, ed.face, bi);
        let meas = &mut self.meas;
        let cx = mark::caret_x(&lay, li, head, &mut |b, p, s| meas.raw(b, p, s));
        self.type_off();
        let sn = self.seen(ed.die, ed.face, bi, lay.h);
        let b = &self.store.dice[ed.die].faces[ed.face].blocks[bi];
        let unit = b.size / EM;
        let aff = self.face_aff(&fr, ed.face);
        let (x, y0) = aff.apply(b.x + cx * unit, b.y + sn.y(top) * unit);
        let (_, y1) = aff.apply(b.x + cx * unit, b.y + sn.y(top + h) * unit);
        Some((x, y0.min(y1), y0.max(y1)))
    }

    /// The selection as a box on screen, to hang the tools on.
    pub fn sel_screen_box(&mut self) -> Option<(f64, f64, f64, f64)> {
        if let Some(e) = self.edit.clone().filter(|e| e.s != e.e) {
            if let (Some(at), Some((.., st, sb))) = (self.field_of(e.id), self.field_lu()) {
                let band = |v: f64| at.y + v.clamp(at.top, at.bot);
                return Some((at.x, band(st * at.px), at.x + at.w, band(sb * at.px)));
            }
        }
        let (die, face, bb) = if let Some(e) = self.edit.clone().filter(|e| e.s != e.e) {
            let bi = self.store.block_at(e.die, e.face, e.id)?;
            let lay = self.layout_for(e.die, e.face, bi, true);
            let sn = self.seen(e.die, e.face, bi, lay.h);
            let b = &self.store.dice[e.die].faces[e.face].blocks[bi];
            let unit = b.size / EM;
            let (l0, l1) = (mark::line_of(&lay, e.s as u32), mark::line_of(&lay, e.e as u32));
            let (a, z) = (lay.lines.get(l0)?, lay.lines.get(l1)?);
            (e.die, e.face, (b.x, b.y + sn.y(a.top) * unit, b.x + lay.w.max(EM) * unit, b.y + sn.y(z.top + z.h) * unit))
        } else {
            (self.sel.die, self.sel.face, self.sel_bbox()?)
        };
        let fr = self.frame_of(die);
        if fr.m.mul_v(FN[face]).z <= 0.02 {
            return None;
        }
        let aff = self.face_aff(&fr, face);
        let mut out = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for (a, b) in [(bb.0, bb.1), (bb.2, bb.1), (bb.2, bb.3), (bb.0, bb.3)] {
            let (x, y) = aff.apply(a, b);
            out = (out.0.min(x), out.1.min(y), out.2.max(x), out.3.max(y));
        }
        Some(out)
    }

    /// The selection as a box on its sheet of paper.
    pub fn sel_bbox(&mut self) -> Option<(f64, f64, f64, f64)> {
        if self.sel.is_empty() {
            return None;
        }
        let s = self.sel.clone();
        let mut bb: Option<(f64, f64, f64, f64)> = None;
        let mut add = |b: (f64, f64, f64, f64)| {
            bb = Some(match bb {
                None => b,
                Some(a) => (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)),
            });
        };
        for st in self.store.dice.get(s.die)?.faces[s.face].strokes.iter().filter(|st| s.strokes.contains(&st.id)) {
            add(st.bbox());
        }
        for &id in s.blocks.iter().chain(s.ranges.iter().map(|r| &r.0)) {
            let Some(bi) = self.store.block_at(s.die, s.face, id) else { continue };
            let lay = self.layout_for(s.die, s.face, bi, self.is_editing(id));
            let sn = self.seen(s.die, s.face, bi, lay.h);
            let b = &self.store.dice[s.die].faces[s.face].blocks[bi];
            let unit = b.size / EM;
            if s.blocks.contains(&id) {
                add((b.x, b.y, b.x + lay.w.max(EM) * unit, b.y + sn.h * unit));
            }
            for r in s.ranges.iter().filter(|r| r.0 == id) {
                for it in lay.items.iter().filter(|it| it.depth == 0 && it.s < r.2 && it.e > r.1) {
                    add((b.x + it.x * unit, b.y + sn.y(it.y - it.px) * unit, b.x + (it.x + it.w) * unit, b.y + sn.y(it.y + it.px * 0.3) * unit));
                }
            }
        }
        bb
    }

    /// What the backlink list is about right now.
    pub fn subject(&self) -> Option<Target> {
        if let Some(t) = self.backs {
            return Some(t);
        }
        if let Some(e) = &self.edit {
            return Some(Target::Block { die: e.die, face: e.face, id: e.id, off: 0 });
        }
        let s = &self.sel;
        if s.blocks.len() + s.ranges.len() == 1 && s.strokes.is_empty() {
            let id = s.blocks.first().copied().unwrap_or_else(|| s.ranges[0].0);
            return Some(Target::Block { die: s.die, face: s.face, id, off: 0 });
        }
        if !s.strokes.is_empty() && s.blocks.is_empty() && s.ranges.is_empty() {
            let face = &self.store.dice.get(s.die)?.faces[s.face];
            let g = face.strokes.iter().find(|x| x.id == s.strokes[0])?.g;
            if g != 0 && face.strokes.iter().filter(|x| s.strokes.contains(&x.id)).all(|x| x.g == g) {
                return Some(Target::Sketch { die: s.die, face: s.face, g });
            }
        }
        None
    }

    /// A short description of where a link comes from: the note, and the line the link is on.
    fn origin_label(&self, l: &LinkRec) -> (String, Target) {
        match l.from {
            Origin::Block { id, s, .. } => {
                let t = Target::Block { die: l.die, face: l.face, id, off: 0 };
                let Some(b) = self.store.block(l.die, l.face, id) else { return (String::from("?"), t) };
                let title = first_shown(&b.text, 26);
                let s = (s as usize).min(b.text.len());
                let ls = b.text[..s].rfind('\n').map(|i| i + 1).unwrap_or(0);
                let le = b.text[s..].find('\n').map(|i| s + i).unwrap_or(b.text.len());
                let ctx = first_shown(&b.text[ls..le], 34);
                (if ctx == title || ctx.is_empty() { title } else { format!("{title} · {ctx}") }, t)
            }
            Origin::Sketch { g } => {
                let n = self.store.sketches.get(&g).map(|s| s.name.trim().to_string()).unwrap_or_default();
                (if n.is_empty() { self.t().a_sketch.into() } else { fill(self.t().sketch_named, &n) }, Target::Sketch { die: l.die, face: l.face, g })
            }
        }
    }

    /// Where a note lies that is not the only one of its name, and how it begins: what
    /// tells it from the others where they are laid out to choose from.
    pub fn whereabouts(&self, t: &Target) -> String {
        let (die, face, id) = match *t {
            Target::Block { die, face, id, .. } => (die, face, id),
            Target::Sketch { die, face, .. } => (die, face, 0),
            Target::Source(_) | Target::Face { .. } => return String::new(),
        };
        let Some(d) = self.store.dice.get(die) else { return String::new() };
        let f = &d.faces[face];
        let mut place: Vec<String> = [&d.name, &f.title].into_iter().filter(|n| !n.is_empty()).cloned().collect();
        // (a sheet without a name is known by its tags, by the note at its head, or by its number)
        if f.title.is_empty() {
            // (not by one that is called the same)
            let name = |b: &Block| first_shown(&b.text, 26);
            let mine = f.blocks.iter().find(|b| b.id == id).map(name);
            let head = || f.blocks.iter().find(|b| b.text.starts_with('#') && b.id != id && Some(name(b).to_lowercase()) != mine.as_ref().map(|m| m.to_lowercase())).map(name);
            place.push(if !f.tags.is_empty() { tag_label(&f.tags) } else { head().unwrap_or_else(|| fill(self.t().sheet_n, &(face + 1).to_string())) });
        }
        match *t {
            Target::Block { off, .. } => {
                let text = self.store.block(die, face, id).map(|b| b.text.as_str()).unwrap_or("");
                if off > 0 {
                    place.push(first_shown(text, 26));
                }
                let plain = |l: &&str| {
                    let l = l.trim();
                    !l.is_empty() && !l.starts_with("![") && !l.starts_with("```") && mark::brace_line(l).is_none() && !l.starts_with("{{")
                };
                if let Some(l) = section(text, off).lines().skip(1).find(plain) {
                    place.push(first_shown(l, 34));
                }
            }
            _ => place.push(self.t().a_sketch.into()),
        }
        place.join(" · ")
    }

    /// The notes that bear the name of the link that was followed, laid out to choose from:
    /// beside the link - with as many at a time as there is room for, above `top`.
    fn draw_several(&mut self, top: f64) {
        let Some(sv) = self.several.clone() else { return };
        let all: Vec<Target> = self.index.shared_by(&sv.name).to_vec();
        if all.is_empty() {
            self.several = None;
            return;
        }
        let (px, pad) = if self.fingers { (14.5, 11.0) } else { (13.0, 9.0) };
        let step = px * 2.2 + 4.0;
        // (the name above them, and beneath them the way to those there is no room for)
        let fit = (((top - 12.0) / step).floor() as usize).saturating_sub(2).clamp(1, 12);
        let pick = sv.pick.min(all.len() - 1);
        let from = pick / fit * fit;
        let most = self.w - 16.0;
        let mut rows: Vec<(String, Option<BtnId>, bool)> = vec![(format!("{} ×{}", sv.name, all.len()), None, false)];
        for (i, t) in all.iter().enumerate().skip(from).take(fit) {
            rows.push((self.whereabouts(t), Some(BtnId::Several(i)), i == pick));
        }
        if all.len() > fit {
            let next = if from + fit < all.len() { from + fit } else { 0 };
            rows.push((format!("{}–{} / {} …", from + 1, (from + fit).min(all.len()), all.len()), Some(BtnId::SeveralMore(next)), false));
        }
        for r in &mut rows {
            while r.0.chars().count() > 8 && self.chip_w(&r.0, 0, px, pad) > most {
                r.0 = r.0.chars().take(r.0.chars().count() - 3).collect::<String>().trim_end_matches('…').to_string() + "…";
            }
        }
        let wide = rows.iter().map(|r| self.chip_w(&r.0, if r.1.is_none() { ITAL } else { 0 }, px, pad)).fold(0.0, f64::max);
        let tall = rows.len() as f64 * step;
        let (hx, hy) = if sv.at.0 < 0.0 || sv.at.1 < 0.0 { ((self.w - wide) / 2.0, 60.0) } else { sv.at };
        let x = (hx - 10.0).clamp(8.0, (self.w - wide - 8.0).max(8.0));
        let y = if hy + 14.0 + tall <= top - 4.0 { hy + 14.0 } else { (hy - 14.0 - tall).clamp(6.0, (top - tall - 4.0).max(6.0)) };
        for (i, (label, id, on)) in rows.into_iter().enumerate() {
            let bits = if id.is_none() { ITAL } else { 0 };
            // (`chip` counts from the side where reading begins: there the rows are in line)
            let x = if self.rtl() { self.w - x - wide } else { x };
            self.chip(x, y + i as f64 * step, &label, on, id, bits, px, pad);
        }
    }

    /// Notes whose title or text contains the query.
    /// What the search panel offers: the notes found, whether beginning a new note is
    /// offered after them, and which of all these Enter goes to - the one the arrows
    /// have chosen; before they have, the note of exactly the name that is asked for,
    /// or else the first (none where the note of that name is not among those listed:
    /// Enter goes to it all the same).
    pub fn find_offer(&self) -> (Vec<(String, Target)>, bool, Option<usize>) {
        let Some(p) = self.prompt.as_ref().filter(|p| p.kind == PromptKind::Find) else { return (Vec::new(), false, None) };
        let res = self.find_results(&p.text);
        let q = p.text.trim();
        let exact = self.index.resolve(q);
        let make = !q.is_empty() && exact.is_none();
        let total = res.len() + make as usize;
        let pick = match (p.pick, exact) {
            _ if total == 0 => None,
            (Some(i), _) => Some(i.min(total - 1)),
            (None, Some(t)) => res.iter().position(|r| r.1 == t),
            (None, None) => Some(0),
        };
        (res, make, pick)
    }

    /// What a sheet is called where one is chosen: by its title, by its tags and the note at
    /// its head, or by its number; then the name of its die, and the level that is on.
    pub fn place_said(&self, d: usize, f: usize) -> String {
        let u = self.t();
        let die = &self.store.dice[d];
        let face = &die.faces[f];
        let mut said: Vec<String> = Vec::new();
        if !face.title.is_empty() {
            said.push(face.title.clone());
        } else {
            said.push(if face.tags.is_empty() { fill(u.sheet_n, &(f + 1).to_string()) } else { tag_label(&face.tags) });
            if let Some(b) = face.blocks.iter().find(|b| b.text.starts_with('#')).or(face.blocks.first()) {
                said.push(first_shown(&b.text, 28));
            }
        }
        if !die.name.is_empty() {
            said.push(die.name.clone());
        }
        said.push(fill(u.level_n, &self.level_said(d)));
        said.join(" · ")
    }

    /// The sheets that what is chosen can be sent to, for what was typed, and the one Enter
    /// sends it to. A sheet answers to its title and its tags, to the name of its die, to its
    /// number and to its level, and to the names of the notes on it: to all the words at once.
    pub fn send_offer(&mut self) -> (Vec<(String, Dest)>, Option<usize>) {
        let Some(p) = self.prompt.clone().filter(|p| p.kind == PromptKind::Send) else { return (Vec::new(), None) };
        let (d, f) = (self.sel.die, self.sel.face);
        if self.sel.is_empty() || d >= self.store.dice.len() {
            return (Vec::new(), None);
        }
        let u = self.t();
        let room = (((self.h - 60.0) / 31.6).floor() as usize).clamp(3, if self.fingers { 8 } else { 12 });
        let level = self.store.level(d);
        let line = self.level_line(d, f);
        // (the die under this sheet comes to be when something is sent into it)
        let inside = self.store.kid(d, slot_of(f, 0)).is_none().then(|| (fill(u.level_n, &Self::level_text(level + 1)), Dest::Inside));
        // (a sheet that is out of sight is not sent to)
        let open = |d: usize, f: usize| {
            let away = self.store.plain && self.store.dice[d].faces[f].tags.split_whitespace().any(|t| t.trim_start_matches('#').eq_ignore_ascii_case(WORKINGS));
            !away && self.store.closed_around(d).is_none()
        };
        let mut out: Vec<(String, Dest)> = Vec::new();
        let q = ascii_digits(&p.text.trim().to_lowercase());
        if q.is_empty() {
            // nothing asked for yet: a level in and a level out, the other sheets of this die, and
            // the sheets one has been on of late
            let mut near: Vec<(usize, usize)> = Vec::new();
            for n in [level + 1, level - 1] {
                near.extend(line.iter().filter(|x| x.2 == n).map(|x| (x.0, x.1)));
            }
            near.extend((0..6).map(|i| (d, i)));
            near.extend(self.store.recent.iter().filter_map(|id| self.index.blocks.get(id).copied()));
            out.extend(inside);
            let mut seen = std::collections::HashSet::new();
            for (a, b) in near {
                if (a, b) != (d, f) && a < self.store.dice.len() && seen.insert((a, b)) && open(a, b) {
                    out.push((self.place_said(a, b), Dest::Sheet(a, b)));
                }
            }
        } else {
            let (on_level, rest) = asked_number(&q, u.level_n);
            let (number, rest) = asked_number(&rest, u.sheet_n);
            let words: Vec<&str> = rest.split_whitespace().filter(|w| *w != "·").collect();
            let mut found: Vec<((u8, bool, bool, u32, usize, usize), String, Dest)> = Vec::new();
            if let Some((label, to)) = inside.filter(|_| number.is_none() && on_level.map_or(q == (level + 1).to_string(), |n| n == level + 1) && (words.is_empty() || on_level.is_none())) {
                found.push(((0, false, false, 1, 0, 0), label, to));
            }
            for a in 0..self.store.dice.len() {
                let n = self.store.level(a);
                if on_level.is_some_and(|x| x != n) || (self.store.dice[a].bare() && a != d) {
                    continue;
                }
                let name = self.store.dice[a].name.to_lowercase();
                for b in 0..6 {
                    if (a, b) == (d, f) || number.is_some_and(|x| x != b as i32 + 1) || !open(a, b) {
                        continue;
                    }
                    let face = &self.store.dice[a].faces[b];
                    let (title, tags) = (face.title.to_lowercase(), tag_label(&face.tags).to_lowercase());
                    let label = self.place_said(a, b);
                    let low = label.to_lowercase();
                    // (a number by itself is the number of a sheet or of a level, or stands in a name)
                    let is = |w: &&str, also: &str| match w.replace('\u{2212}', "-").parse::<i32>() {
                        Ok(x) => x == n || x == b as i32 + 1 || title.contains(w) || name.contains(w) || tags.contains(w),
                        Err(_) => low.contains(*w) || tags.contains(w) || also.contains(w),
                    };
                    // (the names of its notes are gone through only where what is nearer at hand does not do)
                    let mut notes = String::new();
                    if !words.iter().all(|w| is(w, "")) {
                        notes = face.blocks.iter().flat_map(|b| b.text.lines()).filter(|l| l.starts_with('#')).collect::<Vec<_>>().join("\n").to_lowercase();
                    }
                    if !words.iter().all(|w| is(w, &notes)) {
                        continue;
                    }
                    let asked = words.join(" ");
                    let rank = match () {
                        _ if words.is_empty() => 3,
                        _ if title == asked => 0,
                        _ if !title.is_empty() && title.starts_with(&asked) => 1,
                        _ if !title.is_empty() && words.iter().all(|w| title.contains(w)) => 2,
                        _ if words.iter().all(|w| tags.contains(w) || name.contains(w)) => 3,
                        _ => 4,
                    };
                    let on_way = line.iter().any(|x| (x.0, x.1) == (a, b)) || a == d;
                    found.push(((rank, face.is_empty(), !on_way, n.abs_diff(level), a, b), label, Dest::Sheet(a, b)));
                }
            }
            found.sort_by(|x, y| x.0.cmp(&y.0));
            out.extend(found.into_iter().map(|x| (x.1, x.2)));
        }
        out.truncate(room);
        let pick = if out.is_empty() { None } else { Some(p.pick.unwrap_or(0).min(out.len() - 1)) };
        (out, pick)
    }

    pub fn find_results(&self, q: &str) -> Vec<(String, Target)> {
        let q = q.trim().to_lowercase();
        let mut out: Vec<(String, Target)> = Vec::new();
        if q.is_empty() {
            // nothing asked for yet: the notes that are pinned, then those last gone to
            for (di, d) in self.store.dice.iter().enumerate() {
                for (fi, f) in d.faces.iter().enumerate() {
                    for b in f.blocks.iter().filter(|b| b.text.to_lowercase().split(|c: char| c.is_whitespace()).any(|w| w == "#pin")) {
                        if out.len() < 6 {
                            out.push((format!("★ {}", first_shown(&b.text.replace("#pin", ""), 36)), Target::Block { die: di, face: fi, id: b.id, off: 0 }));
                        }
                    }
                }
            }
            for id in &self.store.recent {
                let Some(&(die, face)) = self.index.blocks.get(id) else { continue };
                let t = Target::Block { die, face, id: *id, off: 0 };
                if out.len() < 10 && !out.iter().any(|o| o.1.same(&t)) {
                    if let Some(b) = self.store.block(die, face, *id) {
                        out.push((format!("↺ {}", first_shown(&b.text, 36)), t));
                    }
                }
            }
            return out;
        }
        // sheets, by the title they were given and the tags they carry: every word that is asked for is in one of them
        // (`death song`, `#death #song`: the sheets tagged with both)
        let words: Vec<&str> = q.split_whitespace().map(|w| w.trim_start_matches('#')).filter(|w| !w.is_empty()).collect();
        let mut sheets: Vec<(String, Target)> = Vec::new();
        if !words.is_empty() {
            for (di, d) in self.store.dice.iter().enumerate() {
                // (a die that was given a name: its first sheet with something on it)
                let name = d.name.to_lowercase();
                if !name.is_empty() && !q.contains('#') && words.iter().all(|w| name.contains(w)) && sheets.len() < 8 {
                    sheets.push((format!("⬡ {}", d.name), Target::Face { die: di, face: d.faces.iter().position(|f| !f.is_empty()).unwrap_or(0) }));
                }
                for (fi, f) in d.faces.iter().enumerate() {
                    if f.tags.is_empty() && f.title.is_empty() {
                        continue;
                    }
                    let tags: Vec<String> = f.tags.split_whitespace().map(|t| t.to_lowercase()).collect();
                    // (asked for with a #, a word is a tag)
                    let title = if q.contains('#') { String::new() } else { f.title.to_lowercase() };
                    if !words.iter().all(|w| title.contains(w) || tags.iter().any(|t| t.contains(w))) {
                        continue;
                    }
                    if !f.title.is_empty() {
                        if sheets.len() < 8 {
                            let tags = tag_label(&f.tags);
                            sheets.push((format!("▢ {}{}{tags}", f.title, if tags.is_empty() { "" } else { " · " }), Target::Face { die: di, face: fi }));
                        }
                        continue;
                    }
                    // (called by its tags and by what it begins with - or, with no note on it, by its number)
                    let about = match f.blocks.iter().find(|b| b.text.starts_with('#')).or(f.blocks.first()) {
                        Some(b) => first_shown(&b.text, 30),
                        None => fill(self.t().sheet_n, &(fi + 1).to_string()),
                    };
                    if sheets.len() < 8 {
                        sheets.push((format!("▢ {} · {}", tag_label(&f.tags), about), Target::Face { die: di, face: fi }));
                    }
                }
            }
        }
        // (asked for with a #, it is tags that are meant: the sheets come first. Asked for in
        // plain words, the notes of that name do - and leave room for some sheets)
        let by_tag = q.contains('#');
        if by_tag {
            out.append(&mut sheets);
            if out.len() >= 8 {
                return out;
            }
        }
        let room = 8 - sheets.len().min(3);
        let mut before: (String, usize) = Default::default();
        for (name, t) in &self.index.titles {
            if out.len() >= room {
                break;
            }
            let low = name.to_lowercase();
            if !low.contains(&q) {
                continue;
            }
            if self.index.shared_by(name).is_empty() {
                out.push((name.clone(), *t));
                continue;
            }
            // (several notes bear this name: each says where it lies - a few of them, and as
            // many as there is room for when it is this very name that is asked for)
            before = if before.0 == low { (low, before.1 + 1) } else { (low, 1) };
            if before.1 <= SAME_NAME || before.0 == q {
                out.push((format!("{name} · {}", self.whereabouts(t)), *t));
            }
        }
        for s in sheets {
            if out.len() < 8 {
                out.push(s);
            }
        }
        if out.len() >= 8 {
            return out;
        }
        for (di, d) in self.store.dice.iter().enumerate() {
            for (fi, f) in d.faces.iter().enumerate() {
                for b in &f.blocks {
                    let low = b.text.to_lowercase();
                    let Some(at) = low.find(&q) else { continue };
                    let t = Target::Block { die: di, face: fi, id: b.id, off: 0 };
                    if out.iter().any(|o| o.1.same(&t)) {
                        continue;
                    }
                    let ls = low[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
                    let line = b.text.get(ls..).unwrap_or("").lines().next().unwrap_or("");
                    out.push((format!("… {}", first_shown(line, 44)), t));
                    if out.len() >= 8 {
                        return out;
                    }
                }
            }
        }
        out
    }

    /// Paint what is not ink: a picture, a film, a sound, a page. Coordinates are
    /// layout units under `xf`; `px` is how many pixels one of them is.
    #[allow(clippy::too_many_arguments)]
    fn paint_media(&mut self, id: u32, what: u8, src: &str, x: f64, y: f64, w: f64, h: f64, xf: &Aff, px: f64) {
        let u = self.t();
        if h * px < 7.0 {
            // too small to see: a grey patch
            host::begin();
            host::rect(x, y, w, h);
            host::fill(ink(0.18));
            return;
        }
        let info = host::media_info(id);
        let word = |app: &mut App, s: &str, size: f64, cy: f64, color: u32| {
            if size * px < 5.0 {
                return;
            }
            let tw = app.meas.width(0, size, s);
            if tw > w {
                return;
            }
            host::font(if mark::reads_rtl(s).unwrap_or(false) { RTL } else { 0 }, size);
            host::text(s, x + (w - tw) / 2.0, cy, color);
        };
        let triangle = |cx: f64, cy: f64, r: f64, color: u32| {
            host::begin();
            host::move_to(cx - r * 0.42, cy - r * 0.58);
            host::line_to(cx + r * 0.62, cy);
            host::line_to(cx - r * 0.42, cy + r * 0.58);
            host::close();
            host::fill(color);
        };
        let bars = |cx: f64, cy: f64, r: f64, color: u32| {
            host::begin();
            host::rect(cx - r * 0.46, cy - r * 0.52, r * 0.32, r * 1.04);
            host::rect(cx + r * 0.14, cy - r * 0.52, r * 0.32, r * 1.04);
            host::fill(color);
        };
        self.playing |= info.playing;
        // (whether it has arrived, and what it shows, is part of what the sheet looks like)
        host::mark(&[info.state as f64, info.w, info.h, info.time, info.open as u8 as f64, info.scripts as f64]);
        match what {
            mark::IMAGE => {
                if info.state == 1 {
                    host::media_draw(id, x, y, w, h);
                } else {
                    host::begin();
                    host::rect(x, y, w, h);
                    host::fill(ink(0.06));
                    host::dash(4.0, 4.0);
                    host::stroke(ink(0.4), 1.0);
                    host::dash(0.0, 0.0);
                    word(self, if info.state == 2 { u.unloadable } else { u.loading }, 12.0, y + h / 2.0 + 4.0, ink(0.6));
                }
            }
            mark::WIDGET => {
                // what a module of the notebook draws - in the ink of the place, and by the page
                if info.state == 1 {
                    host::widget_draw(id, x, y, w, h, ink(1.0));
                } else {
                    host::begin();
                    host::rect(x, y, w, h);
                    host::dash(3.0, 3.0);
                    host::stroke(ink(if info.state == 2 { 0.6 } else { 0.3 }), 1.0);
                    host::dash(0.0, 0.0);
                }
            }
            mark::VIDEO => {
                host::begin();
                host::rect(x, y, w, h);
                host::fill(rgba(11, 15, 30, 1.0));
                if info.state == 1 {
                    host::media_draw(id, x, y, w, h);
                }
                if info.state == 2 {
                    word(self, u.unloadable, 12.0, y + h / 2.0 + 4.0, cream(0.8));
                    return;
                }
                // the reel at the bottom: how far the film has run
                let bar = (h * 0.045).clamp(3.0, 7.0);
                host::begin();
                host::rect(x, y + h - bar, w, bar);
                host::fill(rgba(11, 15, 30, 0.55));
                if info.duration > 0.0 {
                    host::begin();
                    host::rect(x, y + h - bar, w * (info.time / info.duration).clamp(0.0, 1.0), bar);
                    host::fill(cream(0.95));
                }
                if !info.playing {
                    let r = (h * 0.13).clamp(9.0, 30.0);
                    host::begin();
                    host::circle(x + w / 2.0, y + h / 2.0, r);
                    host::fill(rgba(11, 15, 30, 0.62));
                    triangle(x + w / 2.0, y + h / 2.0, r * 0.72, cream(0.96));
                }
            }
            mark::AUDIO => {
                rrect(x, y + 1.0, w, h - 2.0, (h - 2.0) / 2.0);
                host::fill(ink(0.05));
                rrect(x, y + 1.0, w, h - 2.0, (h - 2.0) / 2.0);
                host::stroke(ink(0.55), 1.1);
                let (cx, cy, r) = (x + h * 0.56, y + h / 2.0, h * 0.26);
                if info.state == 2 {
                    word(self, u.unloadable, 12.0, cy + 4.0, ink(0.6));
                    return;
                }
                if info.playing {
                    bars(cx, cy, r, ink(0.9));
                } else {
                    triangle(cx, cy, r, ink(0.9));
                }
                let times = format!("{} / {}", clock(info.time), clock(info.duration));
                let tw = self.meas.width(0, 11.0, &times);
                let (t0, t1) = (x + h * 1.1, x + w - tw - h * 0.6);
                if t1 > t0 + 10.0 {
                    host::begin();
                    host::move_to(t0, cy);
                    host::line_to(t1, cy);
                    host::stroke(ink(0.28), 1.6);
                    let at = if info.duration > 0.0 { (info.time / info.duration).clamp(0.0, 1.0) } else { 0.0 };
                    host::begin();
                    host::move_to(t0, cy);
                    host::line_to(t0 + (t1 - t0) * at, cy);
                    host::stroke(ink(0.9), 2.2);
                    host::begin();
                    host::circle(t0 + (t1 - t0) * at, cy, 3.4);
                    host::fill(ink(0.95));
                    if px * 11.0 >= 5.0 {
                        host::font(0, 11.0);
                        host::text(&times, t1 + h * 0.3, cy + 3.8, ink(0.75));
                    }
                }
            }
            _ => {
                // a page: a card on the paper, and - once opened - the living thing laid over it
                let head = FRAME_HEAD.min(h * 0.3);
                host::begin();
                host::rect(x, y, w, h);
                host::fill(ink(0.045));
                host::begin();
                host::rect(x, y, w, head);
                host::fill(ink(0.1));
                host::begin();
                host::rect(x, y, w, h);
                host::stroke(ink(0.5), 1.0);
                // head: what it is; when open, a cross to close it
                if px * 10.5 >= 5.0 {
                    let mut name = if src.starts_with("html:") {
                        match info.scripts {
                            1 => format!("html · {}", u.scripts_off),
                            2 => format!("html · {}", u.scripts_on),
                            _ => "html".to_string(),
                        }
                    } else {
                        src.to_string()
                    };
                    while name.chars().count() > 6 && self.meas.width(4, 10.5, &name) > w - head * 2.4 {
                        let keep = name.chars().count() * 4 / 5;
                        name = name.chars().take(keep.saturating_sub(1)).collect::<String>() + "…";
                    }
                    host::font(4, 10.5);
                    host::text(&name, x + head * 0.4, y + head * 0.7, ink(0.7));
                }
                if info.open && !src.starts_with("html:") {
                    let (cx, cy, r) = (x + w - head * 0.5, y + head * 0.5, head * 0.2);
                    host::begin();
                    host::move_to(cx - r, cy - r);
                    host::line_to(cx + r, cy + r);
                    host::move_to(cx + r, cy - r);
                    host::line_to(cx - r, cy + r);
                    host::stroke(ink(0.85), 1.4);
                }
                // (a page lies over the paper: of one in a long note, what is wound out of sight is cut off)
                let (cut_top, cut_bottom) = ((self.clip_y.0 - (y + head)).max(0.0), (y + h - self.clip_y.1).max(0.0));
                let live = info.open && self.frames_ok && w * px >= 150.0 && cut_top + cut_bottom < h - head - 12.0;
                if live {
                    // the page thinks it is 960 pixels wide, however large it lies on the paper
                    // (what a note says in HTML is set as large as the note's own writing)
                    let k = if src.starts_with("html:") { 1.0 } else { w / 960.0 };
                    host::frame_place(id, &xf.at(x, y + head, k), w / k, (h - head) / k, cut_top / k, cut_bottom / k);
                } else {
                    let (cx, cy) = (x + w / 2.0, y + head + (h - head) / 2.0);
                    let r = ((h - head) * 0.16).clamp(8.0, 26.0);
                    host::begin();
                    host::circle(cx, cy - r * 0.5, r);
                    host::stroke(ink(0.6), 1.3);
                    triangle(cx, cy - r * 0.5, r * 0.62, ink(0.7));
                    word(self, if info.outside { u.open_tab } else { u.open_here }, 12.0, cy + r * 0.5 + 18.0, ink(0.7));
                }
            }
        }
    }

    /// The dice that carry something - or have a name -, outermost first, each with how deep it lies.
    pub fn map_rows(&self) -> Vec<(usize, usize)> {
        fn walk(app: &App, d: usize, depth: usize, out: &mut Vec<(usize, usize)>) {
            let (s, has) = (&app.store, app.is_place(d));
            if has {
                out.push((d, depth));
            }
            // (the dice in its wells - and after each, those that lie beneath it)
            for k in s.inner(d) {
                walk(app, k, depth + has as usize, out);
            }
        }
        let mut out = Vec::new();
        for (i, d) in self.store.dice.iter().enumerate() {
            if d.parent.is_none() {
                walk(self, i, 0, &mut out);
            }
        }
        out
    }

    /// How far the overview is wound, on whole pixels - so that the miniatures can be laid down as they were
    /// painted -, `total` being how long it is: a finger that let go of it on the way has left it sliding.
    pub(crate) fn map_slide(&mut self, total: f64) -> f64 {
        let h = self.h;
        if let Some((v, t)) = self.map_glide {
            // (slower by the same share in every moment, whatever time lies between two pictures)
            const SLOWS: f64 = 0.0024;
            let dt = (self.now - t).clamp(0.0, 64.0);
            let left = v * (-SLOWS * dt).exp();
            self.map_scroll += (v - left) / SLOWS;
            let on = (0.0..=(total - h).max(0.0)).contains(&self.map_scroll) && left.abs() > 0.02;
            self.map_glide = on.then_some((left, self.now));
            if on {
                host::frame();
            }
        }
        self.map_scroll = self.map_scroll.clamp(0.0, (total - h).max(0.0));
        (self.map_scroll * self.dpr).round() / self.dpr
    }

    /// What this is: written over the overview, with a line under it.
    pub(crate) fn map_title(&mut self, scroll: f64) {
        let (u, w) = (self.t(), self.w);
        let margin = (w * 0.045).clamp(14.0, 56.0);
        let ty = margin + 22.0 - scroll;
        let tw = self.meas.width(BOLD, 24.0, u.overview);
        host::font(BOLD | self.dir(u.overview), 24.0);
        host::text(u.overview, if self.rtl() { w - margin - tw } else { margin }, ty, ink(0.95));
        host::begin();
        host::move_to(margin, ty + 12.0);
        host::line_to(w - margin, ty + 12.0);
        host::stroke(ink(0.35), 1.0);
    }

    /// A sheet in miniature, `s` wide, lying on the darker paper of the overview.
    pub(crate) fn paint_card(&mut self, d: usize, f: usize, x: f64, y: f64, s: f64, here: bool) {
        let (pa, pb) = shape();
        let (sheet_x, sheet_y, _, _) = sheet();
        let th = s * pb / pa;
        let k = s / pa;
        let aff = Aff { a: k, b: 0.0, c: 0.0, d: k, e: x - sheet_x * k, f: y - sheet_y * k };
        host::xf_id();
        // the sheet, lying on the darker paper
        host::begin();
        host::rect(x + 1.5, y + 3.0, s, th);
        host::fill(ink(0.2));
        host::save();
        host::begin();
        host::rect(x, y, s, th);
        host::fill(paper(1.0));
        host::clip();
        if !self.sheet_layer(d, f, 0, &aff, k, true) {
            self.paint_sheet(Some(d), f, 0, &aff, sheet(), k, true);
        }
        // the die that lies on this sheet, if there is one with something on it
        if self.store.kid(d, slot_of(f, 0)).map(|c| !self.store.dice[c].is_empty()).unwrap_or(false) {
            let l = lair();
            host::xf(&aff);
            host::begin();
            host::rect(l.0, l.1, l.2 - l.0, l.3 - l.1);
            host::fill(paper(0.93));
            host::stroke(ink(0.7), 1.0 / k);
        }
        host::restore();
        host::xf_id();
        host::begin();
        host::rect(x, y, s, th);
        host::stroke(ink(0.5), 1.0);
        if here {
            host::begin();
            host::rect(x - 3.0, y - 3.0, s + 6.0, th + 6.0);
            host::stroke(ink(0.95), 2.2);
        }
    }

    /// The overview: every die that carries something, and of it the sheets that
    /// do, in miniature - each with its tags and the names of its notes. A die that
    /// lies in the well of another is set in under it, and says where it lies.
    /// A click goes there.
    fn draw_map(&mut self) {
        self.frames_ok = false;
        let (w, h) = (self.w, self.h);
        host::xf_id();
        // a mask of darker paper over the sheet
        host::begin();
        host::rect(0.0, 0.0, w, h);
        host::fill(if night() { rgba(24, 26, 32, 1.0) } else { rgba(178, 168, 148, 1.0) });
        if self.tree.on {
            self.draw_tree();
            return;
        }
        let rtl = self.rtl();
        let side = |x: f64, width: f64| if rtl { w - x - width } else { x };
        let rows = self.map_rows();
        let margin = (w * 0.045).clamp(14.0, 56.0);
        let gap = (w * 0.02).clamp(12.0, 22.0);
        let indent = (w * 0.035).clamp(14.0, 36.0);
        let (pa, pb) = shape();
        let avail = w - 2.0 * margin;
        let cols = ((avail + gap) / (200.0 + gap)).floor().clamp(2.0, 6.0);
        let s = ((avail - (cols - 1.0) * gap) / cols).clamp(60.0, 250.0);
        let th = s * pb / pa;
        let lh = 16.0;
        let on = self.die_in_view();
        let here = (on, Self::facing(&self.frame_of(on).m).0);
        // names of the notes, by die and sheet, from the top of the sheet down
        // (die, sheet, how far down, which name)
        let mut names: Vec<(usize, usize, f64, usize)> = Vec::new();
        for (ti, (_, t)) in self.index.titles.iter().enumerate() {
            let (die, face, y) = match *t {
                Target::Block { die, face, id, .. } => (die, face, self.store.block(die, face, id).map(|b| b.y).unwrap_or(0.0)),
                Target::Sketch { die, face, g } => (die, face, self.store.sketch_bbox(die, face, g).map(|b| b.1).unwrap_or(0.0)),
                Target::Source(_) | Target::Face { .. } => continue,
            };
            names.push((die, face, y, ti));
        }
        names.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        let titles = &self.index.titles;
        let called = self.die_names();
        let die_name = |d: usize| called[d].clone();

        // first where everything goes, then - knowing how long the whole is - the painting
        struct Card {
            f: usize,
            x: f64,
            y: f64,
            title: String,
            tags: String,
            names: Vec<(String, Target)>,
        }
        struct Group {
            d: usize,
            x: f64,
            y: f64,
            cards: Vec<Card>,
        }
        let mut groups: Vec<Group> = Vec::new();
        let mut y = margin + 54.0;
        for &(d, depth) in &rows {
            let x0 = margin + (depth as f64 * indent).min(avail * 0.3);
            let per = (((w - margin - x0 + gap) / (s + gap)).floor() as usize).max(1);
            let mut g = Group { d, x: x0, y, cards: Vec::new() };
            y += 30.0;
            let faces: Vec<usize> = (0..6).filter(|&f| !self.store.dice[d].faces[f].is_empty()).collect();
            for row in faces.chunks(per) {
                let mut tallest = 0;
                for (i, &f) in row.iter().enumerate() {
                    let from = names.partition_point(|n| (n.0, n.1) < (d, f));
                    let mine: Vec<(String, Target)> = names[from..].iter().take_while(|n| n.0 == d && n.1 == f).take(4).map(|n| titles[n.3].clone()).collect();
                    let tags = tag_label(&self.store.dice[d].faces[f].tags);
                    let title = self.store.dice[d].faces[f].title.clone();
                    tallest = tallest.max(mine.len() + usize::from(!tags.is_empty()) + usize::from(!title.is_empty()));
                    g.cards.push(Card { f, x: x0 + i as f64 * (s + gap), y, title, tags, names: mine });
                }
                y += th + 10.0 + tallest as f64 * lh + 20.0;
            }
            y += 14.0;
            groups.push(g);
        }
        let total = y + 90.0;
        let scroll = self.map_slide(total);
        self.map_title(scroll);
        for g in &groups {
            let d = g.d;
            let gy = g.y - scroll;
            let bottom = g.cards.last().map(|c| c.y + th + 100.0).unwrap_or(g.y + 30.0) - scroll;
            if bottom < 0.0 || gy > h {
                continue;
            }
            // the die: where it lies (the die that holds it, and the pips of that sheet), and its name
            host::xf_id();
            let mut cx = g.x;
            // (a die that holds nothing is not in the overview: what lies in it stands for itself)
            if let Some((p, slot)) = self.store.dice[d].parent.filter(|(p, _)| rows.iter().any(|r| r.0 == *p)) {
                let lx = side(g.x - indent * 0.5, 0.0);
                host::begin();
                host::move_to(lx, gy - 14.0);
                host::line_to(lx, gy + 10.0);
                host::line_to(side(g.x - 4.0, 0.0), gy + 10.0);
                host::stroke(ink(0.45), 1.2);
                let (label, lw) = self.cut_to(&die_name(p), ITAL, 14.0, (w - margin - cx) * 0.4);
                host::font(ITAL | self.dir(&label), 14.0);
                host::text(&label, side(cx, lw), gy + 15.0, ink(0.62));
                cx += lw + 8.0;
                // the sheet of that die this one lies on
                let ms = 15.0;
                let mx = side(cx, ms);
                rrect(mx, gy + 2.5, ms, ms, 3.0);
                host::fill(ground(0.9));
                host::stroke(ink(0.55), 1.0);
                host::begin();
                for &(a, b) in marks(slot_face(slot).0) {
                    host::circle(mx + a * ms, gy + 2.5 + b * ms, ms * 0.085);
                }
                host::fill(ink(0.8));
                cx += ms + 8.0;
            }
            // its level, in a frame as on its sheets
            {
                let said = self.level_said(d);
                let tw = self.meas.width(0, 12.5, &said);
                let (fw, fh) = ((tw + 10.0).max(17.0), 17.0);
                let fx = side(cx, fw);
                rrect(fx, gy + 2.0, fw, fh, 5.0);
                host::stroke(ink(0.5), 1.0);
                host::font(0, 12.5);
                host::text(&said, fx + (fw - tw) / 2.0, gy + 15.0, ink(0.8));
                cx += fw + 8.0;
            }
            let (label, lw) = self.cut_to(&die_name(d), BOLD, 16.0, (w - margin - cx - 34.0).max(40.0));
            host::font(BOLD | self.dir(&label), 16.0);
            host::text(&label, side(cx, lw), gy + 15.5, ink(0.95));
            if !self.store.ro {
                // (its menu: three dots after the name)
                let (bw, bh) = if self.fingers { (40.0, 36.0) } else { (26.0, 24.0) };
                let bx = side((cx + lw + 4.0).min(w - margin - bw + 8.0), bw);
                host::begin();
                for i in -1..=1 {
                    host::circle(bx + bw / 2.0, gy + 10.0 + i as f64 * 5.0, 1.5);
                }
                host::fill(ink(0.7));
                self.ui.push(Btn { x: bx, y: gy + 10.0 - bh / 2.0, w: bw, h: bh, id: BtnId::Menu(Item::Die(d)), label: format!("⋮ {label}"), on: false });
            }

            for c in &g.cards {
                let (x, y, f) = (side(c.x, s), c.y - scroll, c.f);
                if y + th + 100.0 < 0.0 || y > h {
                    continue;
                }
                self.paint_card(d, f, x, y, s, (d, f) == here);
                // (said to whoever cannot see it: which sheet, and what is on it)
                let said = {
                    let name = self.sheet_said(d, f);
                    let about = if !c.tags.is_empty() { c.tags.clone() } else { c.names.first().map(|n| n.0.clone()).unwrap_or_default() };
                    if about.is_empty() { name } else { format!("{name}: {about}") }
                };
                self.ui.push(Btn { x, y, w: s, h: th, id: BtnId::Face(d, f), label: said, on: (d, f) == here });
                // beneath it: its title, its tags, and the names of what is written and drawn on it
                let mut ty = y + th + 8.0 + lh * 0.8;
                if !c.title.is_empty() {
                    let (label, lw) = self.cut_to(&c.title, BOLD, 13.0, s);
                    host::font(BOLD | self.dir(&label), 13.0);
                    host::text(&label, if rtl { x + s - lw } else { x }, ty, ink(0.95));
                    ty += lh;
                }
                if !c.tags.is_empty() {
                    let (label, lw) = self.cut_to(&c.tags, ITAL, 12.0, s);
                    host::font(ITAL | self.dir(&label), 12.0);
                    host::text(&label, if rtl { x + s - lw } else { x }, ty, ink(0.7));
                    ty += lh;
                }
                for (name, t) in &c.names {
                    let (label, lw) = self.cut_to(name, 0, 13.0, s);
                    host::font(self.dir(&label), 13.0);
                    host::text(&label, if rtl { x + s - lw } else { x }, ty, ink(0.95));
                    self.ui.push(Btn { x, y: ty - lh + 3.5, w: s, h: lh, id: BtnId::Go(*t), label: name.clone(), on: false });
                    ty += lh;
                }
            }
        }
    }

    /// Words set in lines no wider than `width` - `most` lines of them, the last ending in dots.
    fn fold(&mut self, text: &str, bits: u8, px: f64, width: f64, most: usize) -> Vec<String> {
        let mut lines: Vec<String> = Vec::new();
        'all: for para in text.lines() {
            let mut line = String::new();
            for word in para.split_whitespace() {
                let mut word = word.to_string();
                loop {
                    let trial = if line.is_empty() { word.clone() } else { format!("{line} {word}") };
                    if self.meas.width(bits, px, &trial) <= width {
                        line = trial;
                        break;
                    }
                    if !line.is_empty() {
                        lines.push(std::mem::take(&mut line));
                        continue;
                    }
                    // a word longer than a line (or writing without blanks): as much of it as fits
                    let mut n = word.chars().count();
                    while n > 1 && self.meas.width(bits, px, &word.chars().take(n).collect::<String>()) > width {
                        n -= 1;
                    }
                    lines.push(word.chars().take(n).collect());
                    word = word.chars().skip(n).collect();
                    if word.is_empty() {
                        break;
                    }
                }
                if lines.len() >= most {
                    break 'all;
                }
            }
            if !line.is_empty() {
                lines.push(line);
            }
        }
        if lines.len() > most {
            lines.truncate(most);
            if let Some(l) = lines.last_mut() {
                l.push('…');
            }
        }
        lines
    }

    /// The pointer rests on a link: a card beside it shows where the link leads.
    fn draw_preview(&mut self) {
        self.previewed = None;
        let Some((name, since)) = self.hover_link.clone() else { return };
        if self.now - since < 450.0 || self.review.is_some() || !matches!(self.drag, Drag::None) || self.map || self.several.is_some() {
            return;
        }
        // (several notes bear this name: where each of them lies)
        let shared = self.index.shared_by(&name);
        let text = if shared.is_empty() {
            let Some(Target::Block { die, face, id, off }) = self.index.resolve(&name) else { return };
            let Some(text) = self.store.block(die, face, id).map(|b| b.text.clone()) else { return };
            section(&text, off).to_string()
        } else {
            let rows: Vec<String> = shared.iter().take(5).map(|t| format!("• {}", short_line(&self.whereabouts(t), 40))).collect();
            format!("{name} ×{}\n{}{}", shared.len(), rows.join("\n"), if shared.len() > 5 { "\n…" } else { "" })
        };
        self.previewed = Some(name);
        let mut lines = text.lines().filter(|l| !l.trim().is_empty());
        let title = first_shown(lines.next().unwrap_or(""), 44);
        let body: Vec<String> = lines.take(8).map(|l| if mark::brace_line(l.trim()).is_some() || l.trim_start().starts_with("![") { "…".to_string() } else { first_shown(l, 400).replace("[ ] ", "☐ ").replace("[x] ", "☑ ") }).collect();
        let (cw, px) = (300.0f64.min(self.w - 24.0), 13.0);
        let body = self.fold(&body.join("\n"), 0, px, cw - 24.0, 6);
        let ch = 18.0 + 24.0 + body.len() as f64 * px * 1.45;
        let (hx, hy) = self.hover;
        let x = (hx + 14.0).min(self.w - cw - 8.0).max(8.0);
        let y = if hy + 22.0 + ch < self.h - 50.0 { hy + 22.0 } else { (hy - ch - 12.0).max(8.0) };
        rrect(x, y, cw, ch, 7.0);
        host::fill(ground(0.97));
        host::stroke(ink(0.35), 1.0);
        host::font(BOLD | self.dir(&title), 14.5);
        let tw = self.meas.width(BOLD, 14.5, &title);
        let side = mark::reads_rtl(&title).unwrap_or(self.rtl());
        host::text(&title, if side { x + cw - 12.0 - tw } else { x + 12.0 }, y + 24.0, ink(0.95));
        for (i, l) in body.iter().enumerate() {
            let lw = self.meas.width(0, px, l);
            host::font(self.dir(l), px);
            host::text(l, if side { x + cw - 12.0 - lw } else { x + 12.0 }, y + 44.0 + i as f64 * px * 1.45, ink(0.8));
        }
    }

    /// Cards being gone through: the question, then - asked for - the answer, and how it went.
    fn draw_review(&mut self) {
        let Some((c, at, n, shown)) = self.review.as_ref().and_then(|r| r.cards.get(r.at).map(|c| (c.clone(), r.at, r.cards.len(), r.shown))) else { return };
        let (w, h) = (self.w, self.h);
        let u = self.t();
        // nothing under the cards can be clicked
        self.ui.clear();
        host::begin();
        host::rect(0.0, 0.0, w, h);
        host::fill(ground(0.86));
        let cw = (w - 40.0).min(620.0);
        let px = if w < 600.0 { 19.0 } else { 24.0 };
        // (the card as words, for whoever cannot see it)
        self.card_said = if shown { format!("{}\n{}", c.q, c.a) } else { c.q.clone() };
        // both sides are laid out as a note is: with the pictures, films, sounds and pages
        // they hold, and over as many lines as they are written in. A card too tall for
        // the window is shown smaller
        let here = (c.die, c.face, c.id);
        let (inner, room) = (cw - 56.0, (h - self.bar_h.min(60.0) - 190.0).max(120.0));
        let mut k = px / EM;
        let mut sides;
        loop {
            let q = self.card_layout(&c.q_src, true, here, inner / k);
            let a = if shown { Some(self.card_layout(&c.a_src, false, here, inner / k)) } else { None };
            let tall = (q.h + a.as_ref().map(|a| a.h).unwrap_or(0.0)) * k;
            sides = (q, a);
            if tall <= room || k <= px / EM * 0.42 {
                break;
            }
            k = (k * (room / tall).max(0.6)).max(px / EM * 0.42);
        }
        let (ql, al) = sides;
        let gap = if shown { 30.0 } else { 0.0 };
        let ch = 78.0 + (ql.h + al.as_ref().map(|a| a.h).unwrap_or(0.0)) * k + gap;
        let (x, y) = ((w - cw) / 2.0, ((h - ch) / 2.0 - 30.0).max(10.0));
        rrect(x, y, cw, ch, 12.0);
        host::fill(ground(1.0));
        host::stroke(ink(0.4), 1.2);
        self.card_box = (x, y, cw, ch);
        let count = format!("{} / {}", at + 1, n);
        host::font(ITAL, 12.5);
        host::text(&count, x + 16.0, y + 24.0, ink(0.5));
        self.card_seen.clear();
        self.card_media.clear();
        let mut ty = y + 44.0;
        let set = |me: &mut Self, lay: &Layout, ty: &mut f64| {
            // (what is written stands in the middle of the card, as wide as it is)
            let wide = lay.items.iter().map(|it| it.x + it.w).fold(0.0, f64::max).min(inner / k);
            let x0 = x + 28.0 + ((inner - wide * k) / 2.0).max(0.0);
            // (a page that was opened on the card is live there)
            (me.on_card, me.frames_ok) = (true, true);
            me.paint(lay, &Aff { a: k, b: 0.0, c: 0.0, d: k, e: x0, f: *ty }, k, 0.0, lay.h, &[], &[], None);
            (me.on_card, me.frames_ok) = (false, false);
            host::xf_id();
            for it in &lay.items {
                if let mark::Kind::Media { id, what, h } = it.kind {
                    let (bx, by, bw, bh) = (x0 + it.x * k, *ty + it.y * k, it.w * k, h * k);
                    me.card_seen.push((id, what, bx, by, bw, bh));
                    // (what a note says in HTML is always open: there is nothing to shut)
                    if what == mark::VIDEO || what == mark::AUDIO || what == mark::FRAME && !it.text.starts_with("html:") {
                        me.card_media.push(id);
                    }
                    // (a picture is looked at; the rest is pressed, as in a note)
                    if what != mark::IMAGE {
                        me.ui.push(Btn { x: bx, y: by, w: bw, h: bh, id: BtnId::CardMedia(id, what), label: it.text.clone(), on: false });
                    }
                }
            }
            *ty += lay.h * k;
        };
        set(self, &ql, &mut ty);
        if let Some(al) = &al {
            host::begin();
            host::rect(x + cw * 0.3, ty + gap / 2.0, cw * 0.4, 1.0);
            host::fill(ink(0.3));
            ty += gap;
            set(self, al, &mut ty);
        }
        // what to do next: show the answer, or say how it went
        let (bpx, pad, gap) = (14.0, 12.0, 6.0);
        let chips: Vec<(String, BtnId, &str)> = if shown {
            vec![(u.again.to_string(), BtnId::Grade(1), "1"), (u.hard.to_string(), BtnId::Grade(2), "2"), (u.good.to_string(), BtnId::Grade(3), "3"), (u.easy.to_string(), BtnId::Grade(4), "4")]
        } else {
            vec![(u.show_answer.to_string(), BtnId::Grade(0), "␣")]
        };
        let mut all: Vec<(String, BtnId, &str)> = chips;
        all.push(("×".to_string(), BtnId::Review, ""));
        let sum: f64 = all.iter().map(|c| self.key_chip_w(&c.0, c.2, bpx, pad) + gap).sum::<f64>() - gap;
        let mut bx = (w - sum) / 2.0;
        let by = y + ch + 14.0;
        for (label, id, key) in all {
            bx += self.key_chip(bx, by, &label, key, false, id, bpx, pad) + gap;
        }
    }

    /// The buttons that take a step back and bring it again: an arrow that turns round.
    fn turn_chip(&mut self, x: f64, y: f64, w: f64, px: f64, again: bool) {
        let h = px * 2.2;
        let x = if self.rtl() { self.w - x - w } else { x };
        rrect(x, y, w, h, h * 0.28);
        host::fill(ground(0.95));
        host::stroke(ink(0.35), 1.0);
        // (the one that brings back is the mirror of the one that takes away)
        let (cx, cy, r) = (x + w / 2.0, y + h * 0.5, h * 0.25);
        let s = if again { -1.0 } else { 1.0 };
        host::begin();
        host::move_to(cx - s * r, cy - r * 0.35);
        host::line_to(cx + s * r * 0.25, cy - r * 0.35);
        host::cubic_to(cx + s * r * 1.25, cy - r * 0.35, cx + s * r * 1.25, cy + r, cx + s * r * 0.25, cy + r);
        host::line_to(cx - s * r * 0.55, cy + r);
        host::stroke(ink(0.9), 1.6);
        host::begin();
        host::move_to(cx - s * r * 0.4, cy - r);
        host::line_to(cx - s * r, cy - r * 0.35);
        host::line_to(cx - s * r * 0.4, cy + r * 0.3);
        host::stroke(ink(0.9), 1.6);
        let label = if again { self.t().redo } else { self.t().undo }.to_string();
        self.ui.push(Btn { x, y, w, h, id: if again { BtnId::Redo } else { BtnId::Undo }, label, on: false });
    }

    /// The tools at the bottom of the window, and the languages.
    fn draw_tools(&mut self) -> f64 {
        // (a keyboard on the screen covers the foot of the window, and leaves little above it: while it is there the
        // tools are put away, and what is being written has all that is left. They are back when the keyboard goes)
        let (w, h) = (self.w, self.h - self.cover);
        if self.cover > 0.0 {
            self.bar_h = 0.0;
            return h;
        }
        let fingers = self.fingers;
        // tools: bottom centre, in as many rows as the window needs
        let unsaved = self.store.rev != self.saved_rev;
        let u = self.t();
        let save = if unsaved { format!("{} •", u.save) } else { u.save.to_string() };
        // (each with the key that does the same when nothing is being written)
        let mut items: Vec<(&str, BtnId, bool, &str)> = vec![
            (u.write, BtnId::Tool(Tool::Write), self.tool == Tool::Write, "W"),
            (u.draw, BtnId::Tool(Tool::Draw), self.tool == Tool::Draw, "D"),
            (u.lasso, BtnId::Tool(Tool::Lasso), self.tool == Tool::Lasso, "L"),
            (u.back, BtnId::Back, false, "B"),
            (u.find, BtnId::Find, false, "F"),
            (u.today, BtnId::Today, false, "T"),
            (u.home, BtnId::Home, false, "H"),
            (u.overview, BtnId::Map, self.map, "M"),
            (u.present, BtnId::Talk, false, "P"),
            (u.review, BtnId::Review, false, "R"),
            (u.attach, BtnId::Attach, false, "A"),
            ("", BtnId::Undo, false, ""),
            ("", BtnId::Redo, false, ""),
            ("⋯", BtnId::More, self.more || self.recording, ""),
            (&save, BtnId::Save, false, "^S"),
            (self.language().name, BtnId::Lang, self.lang_menu, "G"),
            (u.help, BtnId::Help, false, ""),
        ];
        if self.store.ro {
            // (a copy for readers has no tools to write with, and nothing to save)
            items.retain(|it| !matches!(it.1, BtnId::Tool(_) | BtnId::Today | BtnId::Attach | BtnId::Save | BtnId::Undo | BtnId::Redo));
        }
        if fingers {
            // a finger has no keys: no button names one - and the steps back and on again, which are keys, are buttons
            for it in items.iter_mut() {
                it.3 = "";
            }
        } else {
            items.retain(|it| !matches!(it.1, BtnId::Undo | BtnId::Redo));
        }
        let gap = 5.0;
        let (px, pad) = if fingers {
            (15.0, if w < 520.0 { 8.5 } else { 11.0 })
        } else if w < 760.0 {
            (11.5, 6.5)
        } else {
            (13.5, 11.0)
        };
        let turn_w = px * 2.2 * 1.15;
        let widths: Vec<f64> = items
            .iter()
            .enumerate()
            .map(|(i, it)| if matches!(it.1, BtnId::Undo | BtnId::Redo) { turn_w + gap } else { self.key_chip_w(it.0, it.3, px, pad) + gap + if it.1 == BtnId::Back && i > 0 { 10.0 } else { 0.0 } })
            .collect();
        let mut rows: Vec<(usize, usize, f64)> = Vec::new();
        let (mut from, mut sum) = (0, 0.0);
        for (i, cw) in widths.iter().enumerate() {
            if i > from && sum + cw > w - 8.0 {
                rows.push((from, i, sum));
                from = i;
                sum = 0.0;
            }
            sum += cw;
        }
        rows.push((from, items.len(), sum));
        let row_h = px * 2.2 + 5.0;
        let top = h - 7.0 - row_h * rows.len() as f64;
        self.bar_h = h - top;
        // the pen has a tray of its own: its colours, and whether it is a pen, a marker or a rubber
        let tray = if self.tool == Tool::Draw && !self.lang_menu { top - row_h } else { top };
        if tray < top {
            let side = px * 2.2;
            let total = 6.0 * (side + 4.0) + 12.0 + 3.0 * (side + 12.0 + 4.0);
            let mut x = ((w - total) / 2.0).max(4.0);
            for c in 0..6u8 {
                let on = self.pen_c == c && self.nib != 2;
                // (on the side the language reads from, like every button)
                let sx = if self.rtl() { w - x - side } else { x };
                rrect(sx, tray, side, side, side * 0.28);
                host::fill(if on { ink(0.97) } else { ground(0.95) });
                host::stroke(if on { ground(0.5) } else { ink(0.35) }, 1.0);
                host::begin();
                host::circle(sx + side / 2.0, tray + side / 2.0, side * 0.24);
                host::fill(if c == 0 && on { ground(1.0) } else { ink_of(c, 1.0) });
                self.ui.push(Btn { x: sx, y: tray, w: side, h: side, id: BtnId::Ink(c), label: format!("● {}", c + 1), on });
                x += side + 4.0;
            }
            x += 12.0;
            for (n, label) in ["✎", "▮", "⌫"].iter().enumerate() {
                let pad = (side + 12.0 - self.meas.width(0, px, label)) / 2.0;
                x += self.chip(x, tray, label, self.nib == n as u8, Some(BtnId::Nib(n as u8)), 0, px, pad) + 4.0;
            }
        }
        let mut lang_at = (0.0, top);
        let mut more_at = (0.0, top);
        for (ri, &(a, b, sum)) in rows.iter().enumerate() {
            let mut x = ((w - sum + gap) / 2.0).max(4.0);
            let y = top + ri as f64 * row_h;
            for i in a..b {
                if items[i].1 == BtnId::Back && i > a {
                    x += 10.0;
                }
                if items[i].1 == BtnId::Lang {
                    lang_at = (x, y);
                }
                if items[i].1 == BtnId::More {
                    more_at = (x, y);
                }
                if matches!(items[i].1, BtnId::Undo | BtnId::Redo) {
                    self.turn_chip(x, y, turn_w, px, items[i].1 == BtnId::Redo);
                    x += turn_w + gap;
                    continue;
                }
                x += self.key_chip(x, y, items[i].0, items[i].3, items[i].2, items[i].1, px, pad) + gap;
            }
        }
        // what is done less often
        let commands = self.commands.clone();
        if self.more {
            let mut rows: Vec<(&str, BtnId, bool, &str)> = vec![
                (u.share, BtnId::Share, false, ""),
                (u.record, BtnId::Record, self.recording, ""),
                (u.history, BtnId::History, false, "Y"),
                (u.roll, BtnId::Roll, false, "X"),
                (if self.store.plain { u.show_workings } else { u.hide_workings }, BtnId::Workings, false, ""),
                (u.merge, BtnId::Merge, false, ""),
                (u.lock, BtnId::Lock, self.locked, ""),
                (u.import_md, BtnId::ImportMd, false, ""),
                (u.export_md, BtnId::ExportMd, false, ""),
                (u.reader_copy, BtnId::ReaderCopy, false, ""),
                (u.export_die, BtnId::ExportDie, false, ""),
                (u.print, BtnId::Print, false, "^P"),
                (if night() { u.light_paper } else { u.dark_paper }, BtnId::Paper, false, ""),
            ];
            // (down the column of dice, and up - where there is a way)
            {
                let d = self.die_in_view();
                if d < self.store.dice.len() && self.map_off() {
                    if self.store.above(d).is_some() {
                        rows.insert(0, (u.die_above, BtnId::Above, false, "PgUp"));
                    }
                    if self.store.below(d).is_some() || !(self.store.dice[d].bare() || self.store.ro) {
                        rows.insert(0, (u.die_beneath, BtnId::Beneath, false, "PgDn"));
                    }
                }
            }
            // (what was copied or cut here is put down here: for hands that have no keys)
            if self.clip.is_some() {
                rows.insert(0, (u.paste, BtnId::Paste, false, "^V"));
            }
            // what the plugins of the notebook have put here; and the leave to run what waits
            for (i, c) in commands.iter().enumerate() {
                rows.push((c.as_str(), BtnId::Module(i), false, ""));
            }
            if self.modules_waiting > 0 {
                rows.insert(0, (u.run_modules, BtnId::RunModules, false, ""));
            }
            if self.store.ro {
                rows.retain(|r| matches!(r.1, BtnId::ExportMd | BtnId::ExportDie | BtnId::Print | BtnId::Paper | BtnId::Share | BtnId::Roll | BtnId::Module(_) | BtnId::RunModules | BtnId::SeeModule(_) | BtnId::RunModule(_) | BtnId::RunAll));
            }
            if !self.can_share {
                rows.retain(|r| r.1 != BtnId::Share);
            }
            if fingers {
                for r in rows.iter_mut() {
                    r.3 = "";
                }
            }
            let step = px * 2.2 + 3.0;
            let wide = rows.iter().map(|r| self.key_chip_w(r.0, r.3, px, pad)).fold(0.0, f64::max);
            // (in as many columns as the window needs, each standing on the buttons)
            let per = (((more_at.1 - 10.0) / step).floor() as usize).clamp(1, rows.len());
            let n_cols = rows.len().div_ceil(per);
            let x0 = more_at.0.min(w - 6.0 - (wide + 4.0) * n_cols as f64 + 4.0).max(4.0);
            for (i, r) in rows.iter().enumerate() {
                let (col, row) = (i / per, i % per);
                let y = more_at.1 - 6.0 - (per.min(rows.len() - col * per) - row) as f64 * step;
                self.key_chip(x0 + col as f64 * (wide + 4.0), y, r.0, r.3, r.2, r.1, px, pad);
            }
        }
        // the blocks of program that wait for leave: each can be looked at, and let run by itself
        if self.leave_list && !self.waiting.is_empty() {
            let step = px * 2.2 + 3.0;
            let waiting = self.waiting.clone();
            let room = ((more_at.1 - 14.0) / step).floor() as usize;
            let shown = waiting.len().min(room.saturating_sub(1).max(1));
            let run_w = self.chip_w(u.run_one, 0, px, pad);
            // (each by its name - see `program_label` -, and no wider than leaves **run** beside it in the window)
            let most = (w - 12.0 - run_w).max(60.0);
            let mut names: Vec<String> = Vec::with_capacity(shown);
            for (id, kind) in waiting.iter().take(shown) {
                let text = self.store.find_block(*id).and_then(|(d, f)| self.store.block(d, f, *id)).map(|b| b.text.clone()).unwrap_or_default();
                let mut label = program_label(kind, &text);
                while label.chars().count() > 8 && self.chip_w(&label, 0, px, pad) > most {
                    let keep = label.chars().count() - 2;
                    label = format!("{}…", label.chars().take(keep).collect::<String>().trim_end_matches(['…', ' ', ',', ':']));
                }
                names.push(label);
            }
            let all_w = self.chip_w(&format!("{} ({})", u.run_all, waiting.len()), 0, px, pad);
            let wide = names.iter().map(|l| self.chip_w(l, 0, px, pad)).fold(all_w, f64::max);
            let x0 = more_at.0.min(w - 6.0 - wide - 4.0 - run_w).max(4.0);
            for (i, l) in names.iter().enumerate() {
                let y = more_at.1 - 6.0 - (shown - i + 1) as f64 * step;
                self.chip(x0, y, l, false, Some(BtnId::SeeModule(i)), 0, px, pad);
                self.chip(x0 + wide + 4.0, y, u.run_one, false, Some(BtnId::RunModule(i)), 0, px, pad);
            }
            let all = format!("{} ({})", u.run_all, waiting.len());
            self.chip(x0, more_at.1 - 6.0 - step, &all, false, Some(BtnId::RunAll), 0, px, pad);
        }
        // the earlier versions, the latest at the bottom
        if let Some(v) = self.versions.clone() {
            let step = px * 2.2 + 3.0;
            let per = (((more_at.1 - 14.0) / step).floor() as usize).clamp(1, v.len().max(1));
            let wide = v.iter().map(|l| self.chip_w(&l.1, 0, px, pad)).fold(0.0, f64::max) + 4.0;
            let n_cols = v.len().div_ceil(per);
            let x0 = more_at.0.min(w - 6.0 - wide * n_cols as f64).max(4.0);
            for (i, l) in v.iter().enumerate() {
                let (col, row) = (i / per, i % per);
                let y = more_at.1 - 6.0 - (row + 1) as f64 * step;
                self.chip(x0 + col as f64 * wide, y, &l.1, false, Some(BtnId::Version(i)), 0, px, pad);
            }
        }
        // the languages, each under its own name
        if self.lang_menu {
            // (in as many columns as the window needs)
            let step = px * 2.2 + 3.0;
            let per = (((lang_at.1 - 14.0) / step).floor() as usize).clamp(1, LANGS.len());
            let wide = LANGS.iter().map(|l| self.chip_w(l.name, 0, px, pad)).fold(0.0, f64::max) + 4.0;
            let n_cols = LANGS.len().div_ceil(per);
            let x0 = lang_at.0.min(w - 6.0 - wide * n_cols as f64).max(4.0);
            for (i, l) in LANGS.iter().enumerate() {
                let (col, row) = (i / per, i % per);
                let y = lang_at.1 - 6.0 - (per - row) as f64 * step;
                self.chip(x0 + col as f64 * wide, y, l.name, i == self.lang, Some(BtnId::SetLang(i)), 0, px, pad);
            }
        }
        tray
    }

    /// A talk: where it is, and the steps on and back. They show while a hand is
    /// on the pointer or the keys, and leave the slide alone after.
    fn draw_talk(&mut self) -> f64 {
        let (px, pad, gap) = (15.0, 11.0, 5.0);
        let y = self.h - 9.0 - px * 2.2;
        let Some((at, n, stir)) = self.talk.as_ref().map(|t| (t.at, t.slides.len(), t.stir)) else { return y };
        let age = self.now - stir;
        if age > 2600.0 {
            return y;
        }
        host::wake(2650.0 - age.max(0.0));
        let count = format!("{} / {}", at + 1, n);
        let parts: [(&str, Option<BtnId>, bool); 4] = [("‹", Some(BtnId::Step(-1)), false), (&count, None, false), ("›", Some(BtnId::Step(1)), false), ("×", Some(BtnId::Talk), false)];
        let sum: f64 = parts.iter().map(|p| self.chip_w(p.0, 0, px, pad) + gap).sum::<f64>() - gap;
        let mut x = (self.w - sum) / 2.0;
        for (label, id, on) in parts {
            x += self.chip(x, y, label, on, id, 0, px, pad) + gap;
        }
        y
    }

    fn draw_overlay(&mut self) {
        let (w, h) = (self.w, self.h);

        // the column the die in view is one of: a small square for each of its dice at the
        // edge of the window, the one in view in full ink - and a click on one goes there
        // (not while a note is written in: nothing lies over what is being written)
        if self.map_off() && self.edit.is_none() && (self.anim.is_none() || self.stepping.is_some()) && self.here < self.store.dice.len() {
            let d = self.here;
            if self.store.dice[d].above != NONE || self.store.dice[d].below != NONE {
                let col = self.store.column(d);
                let at = col.iter().position(|c| *c == d).unwrap_or(0);
                let lo = at.saturating_sub(7).min(col.len().saturating_sub(15));
                let hi = (lo + 15).min(col.len());
                let (s, gap) = (9.0, 6.0);
                let x = if self.rtl() { 7.0 } else { w - 7.0 - s };
                let mut y = (h - self.bar_h) / 2.0 - ((hi - lo) as f64 * (s + gap) - gap) / 2.0;
                let name = self.t().the_die;
                host::xf_id();
                for (i, &c) in col.iter().enumerate().take(hi).skip(lo) {
                    rrect(x, y, s, s, 2.0);
                    if i == at {
                        host::fill(ink(0.8));
                    } else {
                        host::fill(ground(0.9));
                        host::stroke(ink(0.5), 1.0);
                    }
                    self.ui.push(Btn { x: x - 9.0, y: y - gap / 2.0, w: s + 18.0, h: s + gap, id: BtnId::ColumnGo(c), label: format!("{} {}", name, i + 1), on: i == at });
                    y += s + gap;
                }
            }
        }

        // the level of the die in view, in its frame on the sheet in front: pressed, it lists the
        // levels there are on the way through this sheet - a press on one goes there - and
        // offers to move the die a level in or out
        if self.map_off() && self.anim.is_none() && self.stepping.is_none() && self.here < self.store.dice.len() && !self.diving {
            let d = self.here;
            let fr = self.frame_of(d);
            let f = Self::facing(&fr.m).0;
            let aff = self.face_aff(&fr, f);
            let bb = self.level_box(d);
            let (ax, ay) = aff.apply(bb.0, bb.1);
            let (bx, by) = aff.apply(bb.2, bb.3);
            // (upright, large enough to be read, and in the window)
            let seen = bx - ax >= 7.0 && by - ay >= 7.0 && ax > -2.0 && ay > -2.0 && bx < w && by < h - self.bar_h;
            if !seen {
                self.levels = false;
            } else {
                let u = self.t();
                // (for a finger the frame is larger than it looks)
                let grow = if self.fingers { ((30.0 - (by - ay)) / 2.0).max(3.0) } else { 3.0 };
                let side = grow.min((bx - ax) * 0.35 + 3.0);
                let said = fill(u.level_n, &self.level_said(d));
                self.ui.push(Btn { x: ax - side, y: ay - grow, w: bx - ax + 2.0 * side, h: by - ay + 2.0 * grow, id: BtnId::Level, label: said, on: self.levels });
                if self.levels {
                    host::xf_id();
                    let (px, pad) = if self.fingers { (15.0, 11.0) } else { (13.0, 9.0) };
                    let step = px * 2.2 + 3.0;
                    let line = self.level_line(d, f);
                    let at = line.iter().position(|l| l.0 == d).unwrap_or(0);
                    let moves = !self.store.ro && !self.store.closed(d);
                    let (mut y0, mut beside) = (by + grow + 4.0, ax - side);
                    // first the six sheets of this die, two and two, by what they are called - and the two overviews
                    {
                        let each = if self.fingers { 168.0 } else { 150.0f64 }.min((w - 16.0) / 2.0);
                        let from = (ax - side).min(w - 2.0 * each - 9.0).max(4.0);
                        for i in 0..6 {
                            let called = self.sheet_called(d, i);
                            let label = if called.is_empty() { fill(u.sheet_n, &(i + 1).to_string()) } else { format!("{}  ·  {called}", i + 1) };
                            let col = if self.rtl() { 1 - i % 2 } else { i % 2 };
                            self.cell(from + col as f64 * (each + 3.0), y0 + (i / 2) as f64 * step, each, &label, i == f, BtnId::Face(d, i), px, pad);
                        }
                        y0 += 3.0 * step + 5.0;
                        for (i, (label, id)) in [("2D", BtnId::Map), ("3D", BtnId::Room)].into_iter().enumerate() {
                            let col = if self.rtl() { 1 - i } else { i };
                            self.cell(from + col as f64 * (each + 3.0), y0, each, label, false, id, px, pad);
                        }
                        y0 += step + 5.0;
                        // (a low window - a phone on its side - has the levels beside the sheets, not under the tools)
                        if y0 + (if moves { 3.0 } else { 1.0 }) * step + 5.0 > h - self.bar_h && w > 2.0 * each + 260.0 {
                            (y0, beside) = (by + grow + 4.0, from + 2.0 * each + 12.0);
                        }
                    }
                    // (as many as the window has room for: those around this one)
                    let room = (((h - self.bar_h - 6.0 - y0) / step).floor() as usize).saturating_sub(if moves { 2 } else { 0 }).max(1);
                    let lo = at.saturating_sub(room / 2).min(line.len().saturating_sub(room));
                    let hi = (lo + room).min(line.len());
                    let level = self.store.level(d);
                    let lri = |s: String| if self.rtl() { format!("\u{2066}{s}\u{2069}") } else { s };
                    let mut rows: Vec<(String, BtnId, bool)> = Vec::new();
                    for &(die, face, n) in &line[lo..hi] {
                        // (a level is called by its number and by what the sheet there begins with)
                        let blocks = &self.store.dice[die].faces[face].blocks;
                        let about = match blocks.iter().find(|b| b.text.starts_with('#')).or(blocks.first()) {
                            Some(b) => first_shown(&b.text, 26),
                            None => String::new(),
                        };
                        let said = lri(Self::level_text(n));
                        rows.push((if about.is_empty() { said } else { format!("{said}  ·  {about}") }, BtnId::LevelGo(die, face), die == d));
                    }
                    if moves {
                        rows.push((fill(u.die_to_level, &lri(Self::level_text(level + 1))), BtnId::LevelMove(true), false));
                        rows.push((fill(u.die_to_level, &lri(Self::level_text(level - 1))), BtnId::LevelMove(false), false));
                    }
                    let wide = rows.iter().map(|r| self.chip_w(&r.0, 0, px, pad)).fold(0.0, f64::max);
                    let x = beside.min(w - 6.0 - wide).max(4.0);
                    let mut y = y0;
                    for (i, (label, id, on)) in rows.iter().enumerate() {
                        // (the two that move the die stand a little apart from the levels)
                        if moves && i + 2 == rows.len() {
                            y += 5.0;
                        }
                        let cw = self.chip_w(label, 0, px, pad);
                        // (`chip` changes sides where a language reads from the right: this list hangs on the sheet)
                        let cx = if self.rtl() { w - x - cw } else { x };
                        self.chip(cx, y, label, *on, Some(*id), 0, px, pad);
                        y += step;
                    }
                }
            }
        } else {
            self.levels = false;
        }

        // the pen the pointer is on, in full ink
        if let Some((d, f, id)) = self.pen_hot.filter(|_| self.pens()) {
            if let Some(bi) = self.store.block_at(d, f, id) {
                let boxes = self.note_boxes(d, f);
                let fr = self.frame_of(d);
                if let Some((px, py, s)) = self.pen_spot(d, f, bi, &boxes, fr.k) {
                    let aff = self.face_aff(&fr, f);
                    let at = aff.at(px, py, s / 16.0);
                    host::xf(&at);
                    host::begin();
                    host::circle(8.0, 8.0, 12.5);
                    host::fill(ink(0.1));
                    pen_sign(&at, ink(0.95));
                    host::xf_id();
                }
            }
        }

        // the lasso while it is being drawn
        if let Drag::Lasso { pts } = &self.drag {
            if pts.len() > 1 {
                for (col, wd, dash) in [(ground(0.9), 2.6, 0.0), (ink(0.9), 1.2, 5.0)] {
                    host::dash(dash, dash);
                    host::begin();
                    host::move_to(pts[0].0, pts[0].1);
                    for p in &pts[1..] {
                        host::line_to(p.0, p.1);
                    }
                    host::close();
                    host::stroke(col, wd);
                }
                host::dash(0.0, 0.0);
            }
        }

        // a card of a board on its way: it says which column it is over
        if let Drag::Card { die, face, id, at, from, .. } = self.drag.clone() {
            let (hx, hy) = self.hover;
            let over = self.column_at(die, face, id, hx, hy, at);
            let label = format!("#{}", over.as_deref().unwrap_or(&from));
            let cw = self.chip_w(&label, 0, 13.0, 9.0);
            let x = (hx + 12.0).min(self.w - cw - 4.0);
            // (set where it is said, whatever side the interface is on)
            let x = if self.rtl() { self.w - x - cw } else { x };
            self.chip(x, hy - 34.0, &label, over.is_some_and(|o| o != from), None, 0, 13.0, 9.0);
        }

        if self.map {
            if self.space.is_some() {
                self.draw_space();
            } else {
                self.draw_map();
                self.space_button(false);
            }
            self.draw_carried();
        } else if self.talk.is_none() {
            // the threads out of sight, or back: in the corner (the overview has it beside its own - see `space_button`)
            let margin = (self.w * 0.045).clamp(14.0, 56.0);
            let side = 14.0 * 2.2;
            let (x, y) = (self.w - margin - side, self.h - self.bar_h - side - 12.0);
            // and the whole screen, where a finger works the page: beside it
            let beside = if self.threads_button(x, y, side) { side + 8.0 } else { 0.0 };
            self.whole_button(x - beside, y, side);
        }
        let map = self.map;

        // (what is said at the bottom is said above `top`)
        let top = if self.talk.is_some() { self.draw_talk() } else { self.draw_tools() };
        self.draw_menu();
        self.clear_caret(top);
        let u = self.t();

        // names for the link that is being written: under the caret (above it, where there
        // is no room below), the one that Enter would write out in full ink
        self.suggest_update();
        if let Some(sg) = self.suggest.clone().filter(|_| !map) {
            if let Some((cx, cy0, cy1)) = self.caret_screen() {
                let (px, pad, step) = (13.0, 9.0, 31.0);
                let n = sg.items.len() as f64;
                let y0 = if cy1 + 6.0 + n * step <= top - 4.0 { cy1 + 6.0 } else { (cy0 - 4.0 - n * step).max(4.0) };
                for (i, (_, name)) in sg.items.iter().enumerate() {
                    let label = if name.chars().count() > 44 { format!("{}…", name.chars().take(43).collect::<String>()) } else { name.clone() };
                    let cw = self.chip_w(&label, 0, px, pad);
                    let x = (cx - 10.0).clamp(4.0, (self.w - cw - 4.0).max(4.0));
                    // (set where the caret is, whatever side the interface is on)
                    let x = if self.rtl() { self.w - x - cw } else { x };
                    self.chip(x, y0 + i as f64 * step, &label, i == sg.pick, Some(BtnId::Suggest(i)), 0, px, pad);
                }
            }
        }

        if !map {
            self.draw_several(top);
        }

        // things to do with the selection: above it
        let ed_sel = self.edit.as_ref().map(|e| e.s != e.e).unwrap_or(false);
        let s = self.sel.clone();
        // (not while it is asked where to send it: the sheets to choose from have the room)
        let sending = self.prompt.as_ref().is_some_and(|p| p.kind == PromptKind::Send);
        if (ed_sel || !s.is_empty()) && !map && !sending && self.connect.is_none() && !matches!(self.drag, Drag::MoveSel { moved: true, .. }) {
            if let Some(bb) = self.sel_screen_box() {
                let text = ed_sel || !s.ranges.is_empty() || !s.blocks.is_empty();
                let mut ops: Vec<(&str, Op, u8)> = Vec::new();
                if text {
                    ops.extend([(u.bold, Op::Bold, BOLD), (u.italic, Op::Ital, ITAL), (u.strike, Op::Strike, 0), (u.mark, Op::Mark, 0), (u.code, Op::Code, MONO), ("[[ ]]", Op::Link, 0)]);
                }
                if ed_sel || (s.ranges.len() == 1 && s.blocks.is_empty() && s.strokes.is_empty()) {
                    ops.push((u.extract, Op::Extract, 0));
                }
                ops.push((u.connect, Op::Connect, 0));
                if !ed_sel && (!s.blocks.is_empty() || !s.strokes.is_empty()) {
                    ops.extend([(u.bigger, Op::Bigger, 0), (u.smaller, Op::Smaller, 0)]);
                }
                if !ed_sel && !s.strokes.is_empty() {
                    ops.push((u.name, Op::Name, 0));
                }
                if !ed_sel && self.subject().is_some() {
                    ops.push((u.reference, Op::CopyRef, 0));
                }
                if !ed_sel && !s.blocks.is_empty() {
                    ops.push(("★", Op::Pin, 0));
                }
                // (whole notes, and ink: to another sheet)
                if !ed_sel && s.ranges.is_empty() && !self.store.ro {
                    ops.push((u.send_to, Op::Send, 0));
                }
                // (whole notes, or words of them: taken along to be put down elsewhere)
                if !ed_sel && (!s.blocks.is_empty() || !s.ranges.is_empty()) {
                    ops.extend([(u.copy, Op::Copy, 0), (u.cut, Op::Cut, 0)]);
                }
                if !ed_sel {
                    ops.push((u.delete, Op::Delete, 0));
                }
                let (px, pad) = if self.fingers { (14.5, 10.0) } else { (12.5, 8.0) };
                // (in one row where the window is wide enough for them, and else in as many as it takes:
                // none of them lies beyond the edge of a narrow window)
                let wide: Vec<f64> = ops.iter().map(|o| self.chip_w(o.0, o.2, px, pad) + 4.0).collect();
                let mut rows: Vec<(usize, usize, f64)> = Vec::new();
                let (mut from, mut tw) = (0, 0.0);
                for (i, cw) in wide.iter().enumerate() {
                    if i > from && tw + cw > w - 12.0 {
                        rows.push((from, i, tw));
                        (from, tw) = (i, 0.0);
                    }
                    tw += cw;
                }
                rows.push((from, ops.len(), tw));
                let step = px * 2.2 + 6.0;
                let more = (rows.len() - 1) as f64 * step;
                let mid = (bb.0 + bb.2) / 2.0;
                let mid = if self.rtl() { w - mid } else { mid };
                let mut y = bb.1 - px * 2.2 - 12.0 - more;
                // (words chosen in the page's text field have the device's own menu above them, and its handles
                // below: the row goes under the handles - or, where there is no room for it there, above after all)
                let in_field = ed_sel && self.edit.as_ref().is_some_and(|e| self.field_of(e.id).is_some());
                if in_field && bb.3 + 34.0 + px * 2.2 + more <= top - 6.0 {
                    y = bb.3 + 34.0;
                } else if y < 6.0 {
                    y = (bb.3 + 12.0).min(h - 90.0 - more);
                }
                for (a, z, tw) in rows {
                    let mut x = (mid - tw / 2.0).clamp(6.0, (w - tw - 6.0).max(6.0));
                    for o in &ops[a..z] {
                        x += self.chip(x, y, o.0, false, Some(BtnId::Op(o.1)), o.2, px, pad) + 4.0;
                    }
                    y += step;
                }
            }
        }

        // backlinks: where the thing in hand is linked from. They hang at its top
        // corner on the far side - the near side is where its threads arrive.
        // (while names are offered for a link that is being written, they have the room)
        self.back_at = None;
        if let Some(t) = self.subject().filter(|_| !map && !sending && self.suggest.is_none()) {
            let back = self.index.backlinks(&t);
            // (and where it is spoken of without a link: one click makes the link)
            let said = self.mentions();
            // (and the notes of other notebooks that link here)
            let outside = match t {
                Target::Block { id, .. } => self.incoming_to(id),
                _ => Vec::new(),
            };
            if !back.is_empty() || !said.is_empty() || !outside.is_empty() {
                let (px, pad) = (12.5, 9.0);
                let mut chips: Vec<(String, Option<BtnId>, Option<u32>)> = Vec::new();
                if !back.is_empty() {
                    chips.push((u.linked_from.to_string(), None, None));
                }
                let mut seen: Vec<Target> = Vec::new();
                for li in back.into_iter().take(12) {
                    let (label, origin) = self.origin_label(&self.index.links[li].clone());
                    if seen.iter().any(|s| s.same(&origin)) {
                        continue;
                    }
                    seen.push(origin);
                    chips.push((label, Some(BtnId::Go(origin)), None));
                }
                if !outside.is_empty() {
                    chips.push((u.in_other_books.to_string(), None, None));
                }
                let mut met: Vec<(String, u32)> = Vec::new();
                for i in outside.into_iter().take(12) {
                    let inc = &self.library.incoming[i];
                    if met.iter().any(|m| m.0 == inc.book && m.1 == inc.from) {
                        continue;
                    }
                    met.push((inc.book.clone(), inc.from));
                    let (a, b) = (first_shown(&inc.title, 22), first_shown(&inc.head, 30));
                    chips.push((format!("⧉ {a} · {b}"), Some(BtnId::GoBook(i)), None));
                }
                if !said.is_empty() {
                    chips.push((u.mentioned_in.to_string(), None, None));
                }
                for o in said {
                    if let Target::Block { die, face, id, .. } = o {
                        let label = self.store.block(die, face, id).map(|b| first_shown(&b.text, 30)).unwrap_or_default();
                        chips.push((label, Some(BtnId::Go(o)), Some(id)));
                    }
                }
                let step = px * 2.2 + 4.0;
                let room = (((h - 76.0) / step).floor() as usize).max(2);
                chips.truncate(room);
                let wide = chips.iter().map(|c| self.chip_w(&c.0, if c.1.is_none() { ITAL } else { 0 }, px, pad)).fold(0.0, f64::max);
                // (`chip` counts from the side where reading begins, so the far side is the same sum both ways)
                let hand = self.target_box(&t);
                let (x, y) = match hand {
                    Some(bb) => {
                        let far = if self.rtl() { w - bb.0 } else { bb.2 };
                        if far + 14.0 + wide + 8.0 <= w {
                            ((far + 14.0).max(8.0), bb.1.clamp(8.0, (h - 70.0 - step * chips.len() as f64).max(8.0)))
                        } else {
                            // A narrow window - or a wide note - leaves no room beside the thing in hand: then they go
                            // below it, or above it, wherever there is more paper free, and only as many as fit there.
                            // Never upon it: what is being written is to be seen. (Down to the tools, or to a keyboard.)
                            let foot = self.h - self.cover - if self.cover > 0.0 { 0.0 } else { self.bar_h.max(62.0) } - 8.0;
                            let (below, above) = (foot - (bb.3 + 10.0), bb.1 - 10.0 - 8.0);
                            let under = below >= step * chips.len() as f64 || below >= above;
                            let fit = ((if under { below } else { above }) / step).floor().max(0.0) as usize;
                            // (a heading alone says nothing: with room for less than one name, none are shown)
                            chips.truncate(if fit < 2 { 0 } else { fit });
                            if chips.last().is_some_and(|c| c.1.is_none()) {
                                chips.pop();
                            }
                            let wide = chips.iter().map(|c| self.chip_w(&c.0, if c.1.is_none() { ITAL } else { 0 }, px, pad)).fold(0.0, f64::max)
                                + if chips.iter().any(|c| c.2.is_some()) { self.chip_w("[[ ]]", MONO, px * 0.9, 6.0) + 4.0 } else { 0.0 };
                            let x = (far - wide).clamp(8.0, (w - wide - 8.0).max(8.0));
                            (x, if under { bb.3 + 10.0 } else { bb.1 - 10.0 - step * chips.len() as f64 })
                        }
                    }
                    None => ((w - wide - 12.0).max(8.0), 12.0),
                };
                if let (Some(bb), false) = (hand, chips.is_empty()) {
                    let wide = chips.iter().map(|c| self.chip_w(&c.0, if c.1.is_none() { ITAL } else { 0 }, px, pad)).fold(0.0, f64::max);
                    let x0 = if self.rtl() { w - x - wide } else { x };
                    self.back_at = Some([x0, y, x0 + wide, y + step * chips.len() as f64 - 4.0, bb.0, bb.1, bb.2, bb.3]);
                }
                let mut y = y;
                for (label, origin, say) in chips {
                    let cw = match origin {
                        None => self.chip(x, y, &label, true, None, ITAL, px, pad),
                        Some(o) => self.chip(x, y, &label, false, Some(o), 0, px, pad),
                    };
                    if let Some(id) = say {
                        self.chip(x + cw + 4.0, y, "[[ ]]", false, Some(BtnId::Mention(id)), MONO, px * 0.9, 6.0);
                    }
                    y += step;
                }
            }
        }

        // the small text field for finding notes and naming drawings
        if let Some(p) = self.prompt.clone() {
            // (the search panel keeps to the far corner: what it finds is marked on the sheet)
            let finding = p.kind == PromptKind::Find;
            let bw = (w - 24.0).min(if finding { 340.0 } else { 430.0 });
            let (x, y, px) = (if !finding { (w - bw) / 2.0 } else if self.rtl() { 12.0 } else { w - bw - 12.0 }, 14.0, 15.0);
            let chips_x = if finding { w - bw - 12.0 } else { x };
            // (a sheet has two fields, one above the other: its title, and beneath it its tags - the one that is
            // not being written in shows what it holds, and a press on it goes there)
            let sheet = match p.kind {
                PromptKind::SheetName(d, f) | PromptKind::SheetTags(d, f) if d < self.store.dice.len() => Some((d, f)),
                _ => None,
            };
            let below = if sheet.is_some() { 46.0 } else { 0.0 };
            let top_y = y;
            let y = if matches!(p.kind, PromptKind::SheetTags(..)) { y + below } else { y };
            if let Some((d, f)) = sheet {
                let naming = matches!(p.kind, PromptKind::SheetName(..));
                let (oy, what, held) = if naming { (top_y + below, u.sheet_tags_prompt, tag_label(&self.store.dice[d].faces[f].tags)) } else { (top_y, u.sheet_name_prompt, self.store.dice[d].faces[f].title.clone()) };
                rrect(x, oy, bw, 40.0, 9.0);
                host::fill(ground(0.98));
                host::stroke(ink(0.25), 1.0);
                let rtl = self.rtl();
                let lw = self.meas.width(ITAL, 12.5, what);
                host::font(ITAL | self.dir(what), 12.5);
                host::text(what, if rtl { x + bw - 12.0 - lw } else { x + 12.0 }, oy + 25.0, ink(0.45));
                let room = bw - lw - 40.0;
                let mut shown = held.clone();
                while shown.chars().count() > 2 && self.meas.width(0, px, &shown) > room {
                    shown = shown.chars().take(shown.chars().count() - 2).collect::<String>().trim_end_matches('…').trim_end().to_string() + "…";
                }
                let tw = self.meas.width(0, px, &shown);
                host::font(self.dir(&shown), px);
                host::text(&shown, if rtl { x + bw - 22.0 - lw - tw } else { x + 22.0 + lw }, oy + 25.5, ink(0.75));
                self.ui.push(Btn { x, y: oy, w: bw, h: 40.0, id: BtnId::SheetField(!naming), label: if held.is_empty() { what.to_string() } else { format!("{what}: {held}") }, on: false });
            }
            rrect(x, y, bw, 40.0, 9.0);
            host::fill(ground(0.98));
            host::stroke(ink(0.5), 1.2);
            let label = match p.kind {
                PromptKind::Find => u.find_prompt,
                PromptKind::Send => u.send_to,
                PromptKind::Name(_) => u.name_prompt,
                PromptKind::SheetTags(..) => u.sheet_tags_prompt,
                PromptKind::SheetName(..) => u.sheet_name_prompt,
                PromptKind::DieName(_) | PromptKind::NewDie(_) => u.die_name_prompt,
                PromptKind::Me => u.your_name,
            };
            // the label stands where reading begins; the text is set the way it reads
            let side = self.rtl();
            let lw = self.meas.width(ITAL, 12.5, label);
            host::font(ITAL | self.dir(label), 12.5);
            host::text(label, if side { x + bw - 12.0 - lw } else { x + 12.0 }, y + 25.0, ink(0.5));
            let (r0, r1) = if side { (x + 12.0, x + bw - 22.0 - lw) } else { (x + 22.0 + lw, x + bw - 12.0) };
            let from_right = mark::reads_rtl(&p.text).unwrap_or(side);
            self.prompt_at = Some(([x, y, x + bw, y + 40.0], r0, r1, from_right));
            let tw = self.meas.raw(0, px, &p.text);
            host::font(if from_right { RTL } else { 0 }, px);
            host::text(&p.text, if from_right { r1 - tw } else { r0 }, y + 25.5, ink(0.95));
            let (s, e) = (p.s.min(p.text.len()), p.e.min(p.text.len()));
            if p.text.is_char_boundary(s) && p.text.is_char_boundary(e) {
                let (cs, ce) = (self.meas.raw(0, px, &p.text[..s]), self.meas.raw(0, px, &p.text[..e]));
                let at = |c: f64| if from_right { r1 - c } else { r0 + c };
                host::begin();
                if s != e {
                    host::rect(at(cs).min(at(ce)), y + 9.0, ce - cs, 22.0);
                    host::fill(ink(0.17));
                } else if (self.now - self.caret_t) % 1060.0 < 530.0 {
                    host::rect(at(ce) - 0.7, y + 9.0, 1.4, 22.0);
                    host::fill(ink(0.95));
                }
                host::edit_at(at(ce), y + 34.0);
            }
            if let Some((d, f)) = sheet {
                // under the two, what is known of the sheet - and who writes here
                let mut ry = top_y + below + 46.0;
                if d < self.store.dice.len() {
                    for line in self.meta_lines(d, f) {
                        self.chip(x, ry, &line, false, None, ITAL, 13.0, 10.0);
                        ry += 13.0 * 2.2 + 3.0;
                    }
                }
                let me = if self.me.is_empty() { format!("{} …", u.your_name) } else { format!("{}: {}", u.your_name, self.me) };
                self.chip(x, ry, &me, false, Some(BtnId::Me), 0, 13.0, 10.0);
            }
            if p.kind == PromptKind::Send {
                let (res, pick) = self.send_offer();
                let mut ry = y + 46.0;
                for (i, (label, to)) in res.into_iter().enumerate() {
                    let mut label = label;
                    while label.chars().count() > 8 && self.chip_w(&label, 0, 13.0, 10.0) > bw {
                        label = label.chars().take(label.chars().count() - 3).collect::<String>().trim_end_matches('…').to_string() + "…";
                    }
                    self.chip(chips_x, ry, &label, pick == Some(i), Some(BtnId::SendTo(to)), 0, 13.0, 10.0);
                    ry += 13.0 * 2.2 + 3.0;
                }
                if pick.is_none() {
                    self.chip(chips_x, ry, u.no_such_name, false, None, ITAL, 13.0, 10.0);
                }
            }
            if p.kind == PromptKind::Find {
                // (the one Enter goes to stands in full ink: the arrows move it)
                let (res, _, pick) = self.find_offer();
                let mut ry = y + 46.0;
                for (i, (label, t)) in res.iter().enumerate() {
                    let mut label = label.clone();
                    while label.chars().count() > 8 && self.chip_w(&label, 0, 13.0, 10.0) > bw {
                        label = label.chars().take(label.chars().count() - 3).collect::<String>().trim_end_matches('…').to_string() + "…";
                    }
                    self.chip(chips_x, ry, &label, pick == Some(i), Some(BtnId::Go(*t)), 0, 13.0, 10.0);
                    ry += 13.0 * 2.2 + 3.0;
                }
                let q = p.text.trim();
                if !q.is_empty() && self.index.resolve(q).is_none() {
                    self.chip(chips_x, ry, &fill(u.new_note, q), pick == Some(res.len()), Some(BtnId::Make), ITAL, 13.0, 10.0);
                }
            }
        }

        self.draw_preview();
        self.draw_review();
        // the microphone is on: said plainly, and a click ends it
        if self.recording {
            let label = format!("● {}", self.t().record);
            let cw = self.chip_w(&label, 0, 14.0, 11.0);
            self.chip((self.w - cw) / 2.0, if self.film.is_some() { 124.0 } else if self.looking.is_some() { 46.0 } else { 10.0 }, &label, true, Some(BtnId::Record), 0, 14.0, 11.0);
        }
        // an earlier version is being looked at: which, and what to do with it
        if let Some(label) = self.looking.as_ref().map(|l| l.label.clone()) {
            let (px, pad, gap) = (14.0, 11.0, 5.0);
            let u = self.t();
            // (with the other versions at hand: one back, one on, and all of them as a film)
            let film = self.film.as_ref().filter(|f| f.list.len() > 1).map(|f| (f.at, f.list.len(), f.playing, f.list.iter().map(|v| v.1.clone()).collect::<Vec<String>>()));
            let play = if film.as_ref().is_some_and(|f| f.2) { "❚❚" } else { "▶" };
            let turn = if film.is_some() { self.chip_w("‹", 0, px, pad) + self.chip_w("›", 0, px, pad) + self.chip_w(play, 0, px, pad) + 3.0 * gap } else { 0.0 };
            let sum = self.chip_w(&label, ITAL, px, pad) + turn + self.chip_w(u.restore, 0, px, pad) + self.chip_w("×", 0, px, pad) + 2.0 * gap;
            // (a narrow window: the name of the version stands on a line of its own)
            let narrow = sum > self.w - 8.0;
            let (mut x, mut y) = ((self.w - if narrow { sum - self.chip_w(&label, ITAL, px, pad) - gap } else { sum }) / 2.0, 10.0);
            if narrow {
                let lw = self.chip_w(&label, ITAL, px, pad);
                self.chip((self.w - lw) / 2.0, y, &label, true, None, ITAL, px, pad);
                y += px * 2.2 + 4.0;
            } else {
                x += self.chip(x, y, &label, true, None, ITAL, px, pad) + gap;
            }
            if let Some((at, n, playing, _)) = &film {
                let i0 = self.ui.len();
                x += self.chip(x, y, "‹", false, Some(BtnId::Film(-1)), 0, px, pad) + gap;
                x += self.chip(x, y, play, *playing, Some(BtnId::FilmPlay), 0, px, pad) + gap;
                x += self.chip(x, y, "›", false, Some(BtnId::Film(1)), 0, px, pad) + gap;
                // (said to whoever cannot see the signs)
                let said = [u.earlier, if *playing { u.pause } else { u.play }, u.later];
                for (b, s) in self.ui[i0..].iter_mut().zip(said) {
                    b.label = s.to_string();
                }
                let _ = (at, n);
            }
            x += self.chip(x, y, u.restore, false, Some(BtnId::Restore), 0, px, pad) + gap;
            self.chip(x, y, "×", false, Some(BtnId::LookEnd), 0, px, pad);
            // all the versions in a row, the earliest first: a tap on one shows it, and so does a
            // finger drawn along them
            if let Some((at, n, _, names)) = film {
                let high = if self.fingers { 30.0 } else { 20.0 };
                let step = ((self.w - 24.0).min(520.0) / n as f64).clamp(6.0, 30.0);
                let (x0, ty) = ((self.w - step * n as f64) / 2.0, y + px * 2.2 + 8.0);
                rrect(x0 - 6.0, ty - 4.0, step * n as f64 + 12.0, high + 8.0, 8.0);
                host::fill(ground(0.9));
                host::stroke(ink(0.3), 1.0);
                let rtl = self.rtl();
                for (i, name) in names.into_iter().enumerate() {
                    let tx = if rtl { x0 + step * (n - 1 - i) as f64 } else { x0 + step * i as f64 };
                    let tall = if i == at { high } else { high * 0.55 };
                    rrect(tx + step * 0.2, ty + (high - tall) / 2.0, (step * 0.6).max(2.0), tall, 2.0);
                    host::fill(ink(if i == at { 0.95 } else if i < at { 0.55 } else { 0.25 }));
                    self.ui.push(Btn { x: tx, y: ty, w: step, h: high, id: BtnId::FilmAt(i), label: name, on: i == at });
                }
            }
        }

        // notices
        let mut note: Option<(String, f64)> = None;
        if self.connect.is_some() {
            note = Some((u.connect_hint.to_string(), 1.0));
        } else if let Some((s, t0)) = &self.toast {
            let age = self.now - t0;
            if age < 2400.0 {
                note = Some((s.clone(), ((2400.0 - age) / 500.0).clamp(0.0, 1.0)));
            } else {
                self.toast = None;
            }
        }
        if let Some((s, a)) = note {
            let px = 13.0;
            let tw = self.meas.width(ITAL, px, &s) + 24.0;
            let (x, y) = ((w - tw) / 2.0, top - 40.0);
            rrect(x, y, tw, 30.0, 9.0);
            host::fill(rgba(24, 32, 62, 0.92 * a));
            host::stroke(cream(0.4 * a), 1.0);
            host::font(ITAL | self.dir(&s), px);
            host::text(&s, x + 12.0, y + 19.5, cream(a));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::program_label;

    #[test]
    fn a_number_is_asked_for_with_its_word() {
        use super::{ascii_digits, asked_number};
        let ask = |q: &str, said: &str| asked_number(q, said);
        assert_eq!(ask("level 2", "level {}"), (Some(2), "".into()));
        assert_eq!(ask("songs level -1 sheet 3", "level {}"), (Some(-1), "songs sheet 3".into()));
        assert_eq!(ask("songs level \u{2212}1 sheet 3", "sheet {}"), (Some(3), "songs level \u{2212}1".into()));
        assert_eq!(ask("ebene2", "Ebene {}"), (Some(2), "".into()));
        assert_eq!(ask("3번 장", "{}번 장"), (Some(3), "".into()));
        assert_eq!(ask("第 12 页", "第 {} 页"), (Some(12), "".into()));
        assert_eq!(ask("plan 9", "level {}"), (None, "plan 9".into()));
        assert_eq!(ask("level", "level {}"), (None, "level".into()));
        assert_eq!(ask(&ascii_digits("سطح ۲"), "سطح {}"), (Some(2), "".into()));
    }

    #[test]
    fn a_block_of_program_is_listed_by_its_note_and_by_what_it_makes() {
        let f = "```";
        // a note that begins with words: its name, and what the block makes
        assert_eq!(program_label("module", &format!("# Hello\n{{{{hello: you}}}}\n\n{f}module\nkubushka.macro('hello', (w) => 'hello ' + w);\n{f}")), "module · Hello: hello");
        // a note that is the block and nothing else: what it makes, each name once
        assert_eq!(
            program_label("module", &format!("{f}module\nkubushka.widget(\"span\", f);\nkubushka.filter ( 'lived', g);\nkubushka.macro(`n`, h); kubushka.macro('n', h);\nkubushka.notes('is:note');\n{f}")),
            "module · span, lived, n"
        );
        // many of them: a few, and a sign that there are more; a long one is cut short
        let many = program_label("plugin", &format!("{f}plugin\nkubushka.command('Reading note for this thinker', a);\nkubushka.command('Cards from the bold lines', b);\nkubushka.exporter('Thinkers as CSV', c);\n{f}"));
        assert_eq!(many, "plugin · Reading note for this…, …");
        // nothing to call it by: how it begins
        assert_eq!(program_label("module", &format!("{f}module\nconst x = 1;\n{f}")), "module · const x = 1;");
        assert_eq!(program_label("module", &format!("{f}module\n{f}")), "module");
    }
}
