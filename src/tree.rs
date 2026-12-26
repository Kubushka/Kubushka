//! Dice and sheets taken as wholes: the overview as a tree of names, what the menu of a die or
//! a sheet does (how it looks: `menus.rs`), and dragging - in the tree and in the room - what is to lie elsewhere.
//!
//! Nothing here is ever laid over anything: a die goes above another, beneath it or under a
//! sheet, and two sheets change places. Every step is one step for undo.

use crate::app::*;
use crate::geom::*;
use crate::host;
use crate::i18n::fill;
use crate::mark::{BOLD, ITAL};
use crate::model::*;
use crate::view::{cream, first_shown, ground, ink, night, rrect};
use std::collections::HashSet;

/// What a row of the tree is, what a menu is of, and what a hand carries.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Item {
    Die(usize),
    Sheet(usize, usize),
}

/// What the menu of a die or a sheet does with it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act {
    Rename,
    New(Lay),
    Go(Lay),
    /// A level in (true), or out.
    Level(bool),
    Remove,
    /// To another page of the menu.
    Page(Page),
}

/// The pages of the menu of a die: what it can do, in words; and in pictures where a new die
/// can come to be, and where this one can go (see `menus.rs`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    All,
    New,
    Move,
}

/// Where what is carried would go, if it were let go of now.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Drop {
    Lay(Lay),
    Swap(usize, usize),
}

/// The menu that is open: what it is of, the button it hangs on (x, top, foot), whether its
/// last row has been pressed once and asks again, and the page it is on.
#[derive(Clone, Copy, Debug)]
pub struct Menu {
    pub of: Item,
    pub at: (f64, f64, f64),
    pub sure: bool,
    pub page: Page,
}

#[derive(Default)]
pub struct Tree {
    /// The overview is a tree of names, not of pictures.
    pub on: bool,
    /// The dice whose sheets are folded away, and the sheets whose picture is shown all the same.
    pub shut: HashSet<usize>,
    pub pictures: HashSet<(usize, usize)>,
    /// The rows as they were last drawn: what, how far down, how high.
    pub rows: Vec<(Item, f64, f64)>,
    /// Where what is carried would go - and over which row or die that is.
    pub to: Option<(Item, Drop)>,
}

impl App {
    /// Is there something on this die, or has it a name? Then it is a place in the overview.
    pub fn is_place(&self, d: usize) -> bool {
        let die = &self.store.dice[d];
        !die.is_empty() || (!die.name.is_empty() && !self.store.closed(d))
    }

    /// Where a thing with a name lies, as it is read: die, sheet, how far down, and how far from the side where writing
    /// begins - of two at the same height the one there is read first, and is what the sheet and its die are called after.
    pub(crate) fn read_at(&self, t: &Target) -> Option<(usize, usize, f64, f64)> {
        let (die, face, y, x) = match *t {
            Target::Block { die, face, id, .. } => self.store.block(die, face, id).map(|b| (die, face, b.y, b.x)).unwrap_or((die, face, 0.0, 0.0)),
            Target::Sketch { die, face, g } => self.store.sketch_bbox(die, face, g).map(|b| (die, face, b.1, b.0)).unwrap_or((die, face, 0.0, 0.0)),
            Target::Source(_) | Target::Face { .. } => return None,
        };
        Some((die, face, y, if self.rtl() { -x } else { x }))
    }

    /// What each die is called: the name it was given; or the first thing with a name on it; or
    /// what its first note shows.
    pub fn die_names(&self) -> Vec<String> {
        let mut first: Vec<Option<(usize, f64, f64, usize)>> = vec![None; self.store.dice.len()];
        for (ti, (_, t)) in self.index.titles.iter().enumerate() {
            let Some((die, face, y, x)) = self.read_at(t) else { continue };
            if let Some(slot) = first.get_mut(die) {
                if slot.is_none_or(|s| (face, y, x) < (s.0, s.1, s.2)) {
                    *slot = Some((face, y, x, ti));
                }
            }
        }
        let shown = |die: &Die| {
            let text = die.faces.iter().flat_map(|f| f.blocks.iter()).next().map(|b| b.text.lines().next().unwrap_or("").trim().to_string()).unwrap_or_default();
            match text.strip_prefix("![[$:/") {
                Some(rest) => rest.split([':', ']']).next().unwrap_or("").to_string(),
                None if text.is_empty() => "—".to_string(),
                None => first_shown(&text, 40),
            }
        };
        self.store
            .dice
            .iter()
            .zip(first)
            .map(|(die, n)| match n {
                _ if !die.name.is_empty() => die.name.clone(),
                Some((_, _, _, ti)) => self.index.titles[ti].0.clone(),
                None => shown(die),
            })
            .collect()
    }

    /// What a sheet is called in a list: its title; or what it begins with; or nothing but its number.
    pub fn sheet_called(&self, d: usize, f: usize) -> String {
        let face = &self.store.dice[d].faces[f];
        if !face.title.is_empty() {
            return face.title.clone();
        }
        let note = face.blocks.iter().find(|b| b.text.starts_with('#')).or(face.blocks.first());
        note.map(|b| first_shown(&b.text, 40)).unwrap_or_default()
    }

    /// A label cut to the room it has, and how wide it is then.
    pub(crate) fn cut_to(&mut self, text: &str, bits: u8, px: f64, room: f64) -> (String, f64) {
        let mut label = text.to_string();
        while label.chars().count() > 2 && self.meas.width(bits, px, &label) > room {
            let cut: String = label.chars().take(label.chars().count().saturating_sub(2)).collect();
            label = format!("{}…", cut.trim_end_matches('…').trim_end());
        }
        let lw = self.meas.width(bits, px, &label);
        (label, lw)
    }

    // ------------------------------------------------------------ the tree

    /// The rows of the tree, from the outermost die in: each die, its sheets, and under each
    /// sheet the dice that lie there. (A sheet with nothing on it has a row if a die lies under it.)
    fn tree_items(&self) -> Vec<(Item, usize)> {
        fn walk(app: &App, d: usize, depth: usize, out: &mut Vec<(Item, usize)>) {
            let place = app.is_place(d);
            if place {
                out.push((Item::Die(d), depth));
                if app.tree.shut.contains(&d) {
                    return;
                }
            }
            for f in 0..6 {
                let mut inside = Vec::new();
                if let Some(k) = app.store.kid(d, slot_of(f, 0)) {
                    for c in app.store.column(k) {
                        walk(app, c, depth + if place { 2 } else { 0 }, &mut inside);
                    }
                }
                if place && (!inside.is_empty() || !app.store.dice[d].faces[f].is_empty()) {
                    out.push((Item::Sheet(d, f), depth + 1));
                }
                out.append(&mut inside);
            }
        }
        let mut out = Vec::new();
        for d in 0..self.store.dice.len() {
            if self.store.dice[d].parent.is_none() {
                walk(self, d, 0, &mut out);
            }
        }
        out
    }

    pub(crate) fn draw_tree(&mut self) {
        let (w, h) = (self.w, self.h);
        let rtl = self.rtl();
        let side = |x: f64, width: f64| if rtl { w - x - width } else { x };
        let margin = (w * 0.045).clamp(14.0, 56.0);
        let (row, px) = if self.fingers { (42.0, 15.0) } else { (28.0, 14.0) };
        let (hand, indent) = (if self.fingers { 40.0 } else { 26.0 }, if w < 560.0 { 14.0 } else { 22.0 });
        let avail = w - 2.0 * margin;
        let (pa, pb) = shape();
        let (names, items) = (self.die_names(), self.tree_items());
        let on = self.die_in_view();
        let here = (on, Self::facing(&self.frame_of(on).m).0);
        let edits = !self.store.ro;
        // (what is carried close to the head or the foot of the window winds the tree on)
        let carried = match &self.drag {
            Drag::Carry { of, moved: true, .. } => Some(*of),
            _ => None,
        };
        if carried.is_some() {
            let foot = h - self.bar_h;
            let by = if self.hover.1 < 56.0 { (self.hover.1 - 56.0) / 5.0 } else if self.hover.1 > foot - 56.0 { (self.hover.1 - foot + 56.0) / 5.0 } else { 0.0 };
            if by != 0.0 {
                self.map_scroll += by.clamp(-12.0, 12.0);
                host::frame();
            }
        }
        let wide = |depth: usize| (depth as f64 * indent).min(avail * 0.4);
        let picture = |x0: f64| (avail - x0).clamp(60.0, 230.0);
        let mut total = margin + 50.0;
        let mut lies = Vec::with_capacity(items.len());
        for (it, depth) in &items {
            lies.push(total);
            total += row;
            if let Item::Sheet(d, f) = it {
                if self.tree.pictures.contains(&(*d, *f)) {
                    total += picture(wide(*depth) + 26.0) * pb / pa + 12.0;
                }
            }
        }
        let scroll = self.map_slide(total + 90.0);
        self.map_title(scroll);
        self.tree.rows.clear();
        for ((it, depth), y0) in items.into_iter().zip(lies) {
            let y = y0 - scroll;
            let (x0, mid) = (margin + wide(depth), y + row / 2.0);
            let text_y = mid + px * 0.35;
            if let Item::Sheet(d, f) = it {
                if self.tree.pictures.contains(&(d, f)) {
                    let s = picture(wide(depth) + 26.0);
                    if y + row + s * pb / pa > 0.0 && y + row < h {
                        self.paint_card(d, f, side(x0 + 26.0, s), y + row + 2.0, s, (d, f) == here);
                    }
                }
            }
            if y + row < 0.0 || y > h {
                continue;
            }
            self.tree.rows.push((it, y, row));
            host::xf_id();
            let (hx, hy) = self.hover;
            let hot = carried.is_none() && hy >= y && hy < y + row && hx >= margin && hx <= w - margin;
            let front = match it {
                Item::Die(d) => d == here.0,
                Item::Sheet(d, f) => (d, f) == here,
            };
            if hot || front || carried == Some(it) {
                rrect(margin - 6.0, y + 1.0, avail + 12.0, row - 2.0, 6.0);
                host::fill(match (night(), front) {
                    (true, true) => ink(0.17),
                    (true, false) => ink(0.08),
                    (false, true) => cream(0.55),
                    (false, false) => cream(0.28),
                });
            }
            // at the far end: the handle it is carried by, its menu, and - of a sheet - its picture
            let mut end = w - margin;
            if edits {
                for what in 0..2 {
                    end -= hand;
                    let bx = side(end, hand);
                    let (cx, id) = (bx + hand / 2.0, if what == 0 { BtnId::Grip(it) } else { BtnId::Menu(it) });
                    host::begin();
                    if what == 0 {
                        for i in -1..=1 {
                            host::move_to(cx - 6.0, mid + i as f64 * 4.0);
                            host::line_to(cx + 6.0, mid + i as f64 * 4.0);
                        }
                        host::stroke(ink(0.45), 1.3);
                    } else {
                        for i in -1..=1 {
                            host::circle(cx, mid + i as f64 * 5.0, 1.5);
                        }
                        host::fill(ink(0.75));
                    }
                    let label = format!("{} {}", if what == 0 { "≡" } else { "⋮" }, self.item_said(it, &names));
                    self.ui.push(Btn { x: bx, y, w: hand, h: row, id, label, on: false });
                }
            }
            if let Item::Sheet(d, f) = it {
                end -= hand;
                let (bx, open) = (side(end, hand), self.tree.pictures.contains(&(d, f)));
                let (cx, r) = (bx + hand / 2.0, 6.5);
                rrect(cx - r, mid - r * 0.75, 2.0 * r, r * 1.5, 1.5);
                if open {
                    host::fill(ink(0.7));
                }
                host::stroke(ink(0.7), 1.2);
                host::begin();
                host::move_to(cx - r + 2.0, mid + 3.0);
                host::line_to(cx - 1.0, mid - 1.5);
                host::line_to(cx + 1.5, mid + 1.0);
                host::line_to(cx + r - 2.0, mid - 1.5);
                host::stroke(if open { ground(0.95) } else { ink(0.7) }, 1.1);
                let label = format!("▢ {}", self.item_said(it, &names));
                self.ui.push(Btn { x: bx, y, w: hand, h: row, id: BtnId::TreePicture(d, f), label, on: open });
            }
            let mut x = x0;
            match it {
                Item::Die(d) => {
                    // folded or not, its level, its name
                    let shut = self.tree.shut.contains(&d);
                    let c = side(x, 14.0) + 7.0;
                    let r = 4.5;
                    host::begin();
                    if shut {
                        let s = if rtl { -1.0 } else { 1.0 };
                        host::move_to(c - s * r * 0.6, mid - r);
                        host::line_to(c + s * r, mid);
                        host::line_to(c - s * r * 0.6, mid + r);
                    } else {
                        host::move_to(c - r, mid - r * 0.6);
                        host::line_to(c + r, mid - r * 0.6);
                        host::line_to(c, mid + r);
                    }
                    host::close();
                    host::fill(ink(0.7));
                    self.ui.push(Btn { x: side(x - 8.0, 28.0), y, w: 28.0, h: row, id: BtnId::TreeFold(d), label: format!("{} {}", if shut { "▸" } else { "▾" }, names[d]), on: !shut });
                    x += 22.0;
                    let said = self.level_said(d);
                    let tw = self.meas.width(0, 12.0, &said);
                    let fw = (tw + 9.0).max(17.0);
                    let fx = side(x, fw);
                    rrect(fx, mid - 8.5, fw, 17.0, 5.0);
                    host::stroke(ink(0.5), 1.0);
                    host::font(0, 12.0);
                    host::text(&said, fx + (fw - tw) / 2.0, mid + 4.2, ink(0.8));
                    x += fw + 8.0;
                    let (label, lw) = self.cut_to(&names[d], BOLD, px + 1.0, (end - x - 6.0).max(20.0));
                    host::font(BOLD | self.dir(&label), px + 1.0);
                    host::text(&label, side(x, lw), text_y, ink(0.95));
                }
                Item::Sheet(d, f) => {
                    let ms = 15.0;
                    let mx = side(x, ms);
                    rrect(mx, mid - ms / 2.0, ms, ms, 3.0);
                    host::fill(ground(0.9));
                    host::stroke(ink(0.55), 1.0);
                    host::begin();
                    for &(a, b) in marks(f) {
                        host::circle(mx + a * ms, mid - ms / 2.0 + b * ms, ms * 0.085);
                    }
                    host::fill(ink(0.8));
                    x += ms + 9.0;
                    let called = self.sheet_called(d, f);
                    let (said, bits, dark) = if called.is_empty() { (fill(self.t().sheet_n, &(f + 1).to_string()), ITAL, 0.6) } else { (called, 0, 0.95) };
                    let (label, lw) = self.cut_to(&said, bits, px, (end - x - 6.0).max(20.0));
                    host::font(bits | self.dir(&label), px);
                    host::text(&label, side(x, lw), text_y, ink(dark));
                    x += lw + 10.0;
                    let tags = tag_label(&self.store.dice[d].faces[f].tags);
                    if !tags.is_empty() && end - x > 40.0 {
                        let (label, lw) = self.cut_to(&tags, ITAL, 12.0, end - x - 6.0);
                        host::font(ITAL | self.dir(&label), 12.0);
                        host::text(&label, side(x, lw), text_y, ink(0.65));
                    }
                }
            }
            // (the row itself, between what stands before it and what stands behind it)
            let from = x0 + if matches!(it, Item::Die(_)) { 20.0 } else { -4.0 };
            let label = self.item_said(it, &names);
            self.ui.push(Btn { x: side(from, (end - from).max(10.0)), y, w: (end - from).max(10.0), h: row, id: BtnId::TreeGo(it), label, on: front });
            // where what is carried would go
            if let Some((_, to)) = self.tree.to.filter(|t| t.0 == it) {
                let line = match to {
                    Drop::Lay(Lay::Above(_)) => Some(y + 1.0),
                    Drop::Lay(Lay::Beneath(_)) => Some(y + row - 1.0),
                    _ => None,
                };
                match line {
                    Some(ly) => {
                        host::begin();
                        host::move_to(side(x0, 0.0), ly);
                        host::line_to(side(w - margin, 0.0), ly);
                    }
                    None => rrect(side(x0 - 6.0, w - margin - x0 + 6.0), y + 2.0, w - margin - x0 + 6.0, row - 4.0, 6.0),
                }
                host::stroke(ink(0.95), 2.2);
            }
        }
        // (the tree may have been wound on under a hand that rests)
        if let Some(of) = carried {
            self.tree.to = self.drop_at(of, self.hover.0, self.hover.1);
        }
    }

    pub(crate) fn item_said(&self, it: Item, names: &[String]) -> String {
        match it {
            Item::Die(d) => names.get(d).cloned().unwrap_or_default(),
            Item::Sheet(d, f) => {
                let n = fill(self.t().sheet_n, &(f + 1).to_string());
                let called = self.sheet_called(d, f);
                if called.is_empty() { n } else { format!("{n} · {called}") }
            }
        }
    }

    /// The button that makes the overview a tree, or pictures again: lines set in under each other.
    pub(crate) fn tree_button(&mut self, x: f64, y: f64, side: f64) {
        let bx = if self.rtl() { self.w - x - side } else { x };
        let on = self.tree.on;
        rrect(bx, y, side, side, side * 0.28);
        host::fill(if on { ink(0.97) } else { ground(0.95) });
        host::stroke(if on { ground(0.5) } else { ink(0.35) }, 1.0);
        host::begin();
        for (i, dx) in [0.0, 1.0, 2.0, 1.0].into_iter().enumerate() {
            let (ly, l) = (y + side * (0.29 + 0.14 * i as f64), side * (0.25 + 0.1 * dx));
            let (a, b) = (l, side * 0.75);
            let flip = |v: f64| if self.rtl() { side - v } else { v };
            host::move_to(bx + flip(a), ly);
            host::line_to(bx + flip(b), ly);
        }
        host::stroke(if on { ground(1.0) } else { ink(0.9) }, 1.5);
        let label = self.t().tree.to_string();
        self.ui.push(Btn { x: bx, y, w: side, h: side, id: BtnId::Tree, label, on });
    }

    // ------------------------------------------------------------ the menu

    pub fn open_menu(&mut self, of: Item) {
        if self.store.ro {
            self.toast(self.t().read_only);
            return;
        }
        let at = self.ui.iter().rev().find(|b| b.id == BtnId::Menu(of) || b.id == BtnId::Grip(of)).map(|b| (b.x, b.y, b.y + b.h)).unwrap_or((self.w / 2.0, 60.0, 80.0));
        self.menu = Some(Menu { of, at, sure: false, page: Page::All });
    }

    pub fn menu_do(&mut self, act: Act) {
        let Some(m) = self.menu.take() else { return };
        match (act, m.of) {
            (Act::Page(page), _) => self.menu = Some(Menu { page, sure: false, ..m }),
            (Act::Rename, Item::Die(d)) => self.edit_die_name(d),
            (Act::Rename, Item::Sheet(d, f)) => self.edit_sheet_name(d, f),
            (Act::New(to), _) => self.open_prompt(PromptKind::NewDie(to), ""),
            (Act::Go(to), Item::Die(d)) => {
                self.rearrange(Some(d), |s| s.lay(d, to));
            }
            (Act::Level(up), Item::Die(d)) => {
                let into = self.store.above(d).map(|a| self.store.free_well(a)).unwrap_or(0);
                self.rearrange(Some(d), |s| {
                    if up { s.move_in(d, into) } else { s.move_out(d) }
                    true
                });
            }
            (Act::Remove, Item::Die(d)) => {
                // (what holds something is asked about once more)
                if m.sure || self.store.holds(d) == 0 {
                    self.rearrange(None, |s| s.remove(d));
                } else {
                    self.menu = Some(Menu { sure: true, ..m });
                }
            }
            _ => {}
        }
        host::frame();
    }

    /// A die with a name of its own, where there was none.
    pub fn make_die(&mut self, to: Lay, name: String) {
        let (Lay::Above(t) | Lay::Beneath(t) | Lay::On(t, _)) = to;
        if name.is_empty() || t >= self.store.dice.len() {
            return;
        }
        self.tree.shut.remove(&t);
        self.rearrange(None, |s| {
            let d = s.new_die(to);
            s.dice[d].name = name;
            true
        });
    }

    /// Change how the dice lie, in one step for undo. The view stays on the die it is on - and
    /// where that one is taken away, goes to one beside it, or to the die it lay in.
    pub fn rearrange(&mut self, moved: Option<usize>, change: impl FnOnce(&mut Store) -> bool) -> bool {
        if self.store.ro {
            self.toast(self.t().read_only);
            return false;
        }
        self.blur();
        let was = self.die_in_view();
        let fr = self.frame_of(was);
        // (the dice to go to, from the nearest on)
        let mut beside: Vec<usize> = vec![was];
        let mut at = Some(was);
        while let Some(d) = at {
            beside.extend(self.store.column(d));
            at = self.store.dice[d].parent.map(|p| p.0);
            beside.extend(at);
        }
        let there = !self.store.hollow(was);
        self.checkpoint(0);
        if !change(&mut self.store) {
            self.undo.pop();
            return false;
        }
        let d = if there && self.store.hollow(was) { beside.into_iter().find(|d| !self.store.hollow(*d)).unwrap_or(was) } else { was };
        if moved == Some(d) {
            // (the die it lies in or beneath now lies squarely behind it)
            self.store.dice[d].rot = Quat::from_m3(&fr.m);
        }
        (self.base, self.cam) = (d, fr);
        self.cam.t.z = 0.0;
        (self.here, self.diving) = (d, false);
        self.stand(d);
        self.forget_layouts();
        self.sel = Sel::default();
        self.sync_index();
        self.arrive_now();
        if let Some(sp) = self.space.as_mut() {
            (sp.focus, sp.over) = (None, crate::space::Over::None);
        }
        host::frame();
        true
    }

    // ------------------------------------------------------------ carrying

    /// What a press on this button takes hold of: in the tree the handle of a row - and with a
    /// mouse the row -, in the room the circle over a die.
    pub fn carries(&self, id: BtnId, mouse: bool) -> Option<Item> {
        if self.store.ro || !self.map {
            return None;
        }
        match id {
            BtnId::Grip(it) => Some(it),
            BtnId::TreeGo(it) if mouse => Some(it),
            BtnId::Menu(it) if self.space.is_some() => Some(it),
            _ => None,
        }
    }

    /// Where a thing that is carried would go if it were let go of here.
    pub fn drop_at(&self, of: Item, x: f64, y: f64) -> Option<(Item, Drop)> {
        let lay = |d: usize, over: Item, to: Lay| self.store.can_lay(d, to).then_some((over, Drop::Lay(to)));
        if let Some(sp) = &self.space {
            let Item::Die(d) = of else { return None };
            // (on the circle or the name of a die: beneath it; on a sheet: under that)
            let over = self.ui.iter().rev().filter(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h).find_map(|b| match b.id {
                BtnId::Menu(Item::Die(t)) => Some(t),
                BtnId::SpaceDie(ki) => sp.knots.get(ki).map(|k| k.d),
                _ => None,
            });
            if let Some(t) = over {
                return lay(d, Item::Die(t), Lay::Beneath(t));
            }
            let (i, _, _) = sp.seen_leaves.iter().find(|(_, poly, _)| point_in_poly(x, y, poly))?;
            let l = sp.leaves[*i];
            return lay(d, Item::Sheet(l.d, l.f), Lay::On(l.d, l.f));
        }
        let (over, y0, high) = *self.tree.rows.iter().find(|r| y >= r.1 && y < r.1 + r.2)?;
        let part = (y - y0) / high;
        match (of, over) {
            (Item::Die(d), Item::Sheet(t, f)) => lay(d, over, Lay::On(t, f)),
            (Item::Die(d), Item::Die(t)) => match part {
                p if p < 0.3 => lay(d, over, Lay::Above(t)),
                p if p > 0.7 => lay(d, over, Lay::Beneath(t)),
                _ => lay(d, over, Lay::On(t, self.store.free_well(t))),
            },
            (Item::Sheet(d, f), Item::Sheet(t, g)) => self.store.can_swap((d, f), (t, g)).then_some((over, Drop::Swap(t, g))),
            // (on a die: onto its first empty sheet)
            (Item::Sheet(d, f), Item::Die(t)) => self.store.free_sheet(t).filter(|g| t != d && self.store.can_swap((d, f), (t, *g))).map(|g| (over, Drop::Swap(t, g))),
        }
    }

    pub fn let_drop(&mut self, of: Item, to: Drop) {
        match (of, to) {
            (Item::Die(d), Drop::Lay(l)) => {
                self.rearrange(Some(d), |s| s.lay(d, l));
            }
            (Item::Sheet(d, f), Drop::Swap(t, g)) => {
                self.rearrange(None, |s| s.swap_sheets((d, f), (t, g)));
            }
            _ => {}
        }
    }

    /// What is carried, beside the hand that carries it - and in the room, where it would go.
    pub(crate) fn draw_carried(&mut self) {
        let Drag::Carry { of, moved: true, .. } = self.drag else { return };
        let (hx, hy) = self.hover;
        if let (Some(sp), Some((over, _))) = (&self.space, self.tree.to) {
            match over {
                Item::Sheet(d, f) => {
                    if let Some((_, poly, _)) = sp.seen_leaves.iter().find(|(i, _, _)| (sp.leaves[*i].d, sp.leaves[*i].f) == (d, f)) {
                        crate::view::poly_path(poly);
                        host::stroke(ink(0.95), 3.0);
                    }
                }
                Item::Die(_) => {
                    if let Some(b) = self.ui.iter().rev().find(|b| b.id == BtnId::Menu(over)) {
                        host::begin();
                        host::circle(b.x + b.w / 2.0, b.y + b.w / 2.0, b.w / 2.0 + 2.0);
                        host::stroke(ink(0.95), 3.0);
                    }
                }
            }
        }
        let names = self.die_names();
        let said = self.item_said(of, &names);
        let (label, _) = self.cut_to(&said, 0, 13.0, 200.0);
        let cw = self.chip_w(&label, 0, 13.0, 9.0);
        let x = (hx + 12.0).min(self.w - cw - 4.0);
        let x = if self.rtl() { self.w - x - cw } else { x };
        self.chip(x, hy - 36.0, &label, self.tree.to.is_some(), None, 0, 13.0, 9.0);
    }

    /// What a test wants to know of the tree, and of the menu that is open.
    pub fn tree_probe(&self) -> String {
        let kind = |it: &Item| match it {
            Item::Die(d) => format!("{d},-1"),
            Item::Sheet(d, f) => format!("{d},{f}"),
        };
        let rows: Vec<String> = if self.map && self.tree.on && self.space.is_none() { self.tree.rows.iter().map(|(it, y, h)| format!("[{},{:.1},{:.1}]", kind(it), y, h)).collect() } else { Vec::new() };
        let mut out = format!("\"tree\":[{}],\"menu\":[", rows.join(","));
        let mut some = false;
        for b in self.ui.iter().filter(|b| matches!(b.id, BtnId::MenuDo(_))) {
            if some {
                out.push(',');
            }
            some = true;
            out.push('[');
            crate::json::esc(&b.label, &mut out);
            out.push_str(&format!(",{:.1},{:.1}]", b.x + b.w / 2.0, b.y + b.h / 2.0));
        }
        out.push(']');
        out
    }
}
