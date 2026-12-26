//! What a notebook says when it is asked how it works: a card over the paper, in three parts - what a sheet
//! and a die are, how to get about, how to write - in the words of the hand that asks (a mouse and keys, or
//! fingers). It belongs to the program and not to the notes: every notebook has it, whatever is written in it.
//! And what a button does, told to the hand that rests on it.

use crate::app::*;
use crate::host;
use crate::mark::{BOLD, ITAL, MONO};
use crate::menus::{cube, sign, signs, Group, Look};
use crate::model::*;
use crate::tree::Item;
use crate::view::{ground, ink, rrect};

/// The card, while it is there: which of its parts shows where there is room for one only, and whether the
/// notebook holds the notes it began with - they tell more.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Helping {
    pub page: usize,
    pub notes: bool,
}

/// What stands before a line of the card.
#[derive(Clone, Copy)]
enum Pic {
    Sheet,
    Die,
    /// A die under the middle of a sheet; and one beneath another.
    Under,
    Beneath,
    /// The number in its frame, as it stands on the sheet.
    Level,
    Sign(&'static str),
}

/// A line of the card: what it is about, how it is done, the key that does it - and what a press on it does.
struct Tell {
    pic: Pic,
    what: &'static str,
    how: &'static str,
    key: &'static str,
    id: Option<BtnId>,
}

/// How the card is laid out: how large its writing is, how many parts or columns stand side by side, how wide
/// each is, and whether all the parts are there at once.
struct Plan {
    px: f64,
    cols: usize,
    each: f64,
    all: bool,
    tall: f64,
}

const GAP: f64 = 18.0;

impl App {
    /// Ask how the notebook works, or have the card put away.
    pub(crate) fn help_press(&mut self) {
        if self.helping.take().is_some() {
            return;
        }
        self.blur();
        self.sync_index();
        let notes = self.first_note().is_some() || (self.store.plain && !self.store.ro);
        self.helping = Some(Helping { page: 0, notes });
        host::frame();
    }

    /// The note a notebook begins with, in whatever language it was written.
    fn first_note(&self) -> Option<Target> {
        std::iter::once(self.language().seed.home).chain(crate::i18n::LANGS.iter().map(|l| l.seed.home)).find_map(|h| self.index.resolve(h))
    }

    /// To the notes the notebook began with.
    pub(crate) fn help_notes(&mut self) {
        self.sync_index();
        // (asked for while they are out of sight: they come back)
        if self.store.plain && !self.store.ro && self.first_note().is_none() {
            self.set_plain(false);
            self.sync_index();
        }
        match self.first_note() {
            Some(t) => {
                self.blur();
                self.go_to(&t);
            }
            None => self.toast(self.t().no_such_name),
        }
    }

    /// What a button does, in a sentence - where its name alone may not say it.
    pub(crate) fn told(&self, id: BtnId) -> Option<&'static str> {
        let h = &self.language().help;
        Some(match id {
            BtnId::Tool(Tool::Write) => h.t_write,
            BtnId::Tool(Tool::Draw) => h.t_draw,
            BtnId::Tool(Tool::Lasso) => h.t_lasso,
            BtnId::Back => h.t_back,
            BtnId::Find => h.t_find,
            BtnId::Today => h.t_today,
            BtnId::Home => h.t_home,
            BtnId::Map => h.t_map,
            BtnId::Talk => h.t_present,
            BtnId::Review => h.t_review,
            BtnId::Attach => h.t_attach,
            BtnId::Save => h.t_save,
            BtnId::Help => h.t_help,
            BtnId::Level => h.t_level,
            BtnId::Threads => h.t_threads,
            BtnId::Into => h.t_into,
            BtnId::Out => h.t_out,
            BtnId::Beneath => h.t_beneath,
            BtnId::Above => h.t_above,
            BtnId::Roll => h.t_roll,
            BtnId::Record => h.t_record,
            BtnId::ImportMd => h.t_import_md,
            BtnId::Workings => h.t_workings,
            BtnId::Share => h.t_share,
            BtnId::History => h.t_history,
            BtnId::Merge => h.t_merge,
            BtnId::Lock => h.t_lock,
            BtnId::ExportMd => h.t_export_md,
            BtnId::ReaderCopy => h.t_reader_copy,
            BtnId::ExportDie => h.t_export_die,
            BtnId::Print => h.t_print,
            BtnId::RunModules => h.t_run_modules,
            BtnId::Room => h.t_room,
            BtnId::Tree => h.t_tree,
            BtnId::Op(Op::Extract) => h.t_extract,
            BtnId::Op(Op::Connect) => h.t_connect,
            BtnId::Op(Op::Name) => h.t_name,
            BtnId::Op(Op::CopyRef) => h.t_reference,
            BtnId::Op(Op::Send) => h.t_send_to,
            BtnId::Group(Some(Group::Own)) => h.t_plugins,
            BtnId::Menu(Item::Die(_)) => h.t_die_menu,
            _ => return None,
        })
    }

    /// The parts of the card. (A copy for readers is not written in.)
    fn help_parts(&mut self) -> Vec<(&'static str, Vec<Tell>)> {
        let (u, h) = (self.t(), &self.language().help);
        let touch = self.fingers;
        let field = self.fingers && self.android;
        // (as a mouse does it, as fingers do - and on Android, where a finger that rests begins a note)
        let by = |m: &'static str, t: &'static str| if touch { t } else { m };
        let say = |pic: Pic, what: &'static str, how: &'static str| Tell { pic, what, how, key: "", id: None };
        let act = |s: &'static str, what: &'static str, how: &'static str, key: &'static str, id: BtnId| Tell { pic: Pic::Sign(s), what, how, key: if touch { "" } else { key }, id: Some(id) };
        let idea = vec![
            say(Pic::Sheet, h.sheet, h.sheet_is),
            say(Pic::Die, h.die, h.die_is),
            say(Pic::Under, h.under, h.under_is),
            say(Pic::Beneath, h.beneath, h.beneath_is),
            say(Pic::Level, h.level, h.level_is),
        ];
        let mut about = vec![Tell { pic: Pic::Level, what: h.six, how: h.six_how, key: "", id: self.map_off().then_some(BtnId::Level) }, say(Pic::Sign(signs::GO), h.next, by(h.next_m, h.next_t))];
        if self.can_into() {
            about.push(act(signs::INTO, u.die_into, by(h.wheel_in, h.into_t), "I", BtnId::Into));
        }
        if self.can_out() {
            about.push(act(signs::OUT_OF, u.die_out, by(h.wheel_out, h.out_t), "O", BtnId::Out));
        }
        about.push(say(Pic::Sign(signs::CLOSER), h.small, by(h.small_m, h.small_t)));
        about.push(act(signs::DIE, u.overview, h.t_map, "M", BtnId::Map));
        about.push(act(signs::BACK, u.back, h.t_back, "B", BtnId::Back));
        about.push(act(signs::FIND, u.find, h.t_find, "^F", BtnId::Find));
        about.push(act(signs::MIDDLE, u.home, h.t_home, "H", BtnId::Home));
        let mut parts = vec![(h.idea, idea), (h.about, about)];
        if !self.store.ro {
            parts.push((
                h.writing,
                vec![
                    say(Pic::Sign(signs::ADD), h.new_note, if field { h.new_a } else { by(h.new_m, h.new_t) }),
                    say(Pic::Sign(signs::WRITE), h.change, if field { h.change_a } else { by(h.change_m, h.change_t) }),
                    say(Pic::Sign(signs::LINES), h.shape, "#  ·  -  ·  - [ ]  ·  **…**"),
                    say(Pic::Sign(signs::LINK), h.link, h.link_how),
                    say(Pic::Sign(signs::MORE), h.menu, by(h.menu_m, h.menu_t)),
                    say(Pic::Sign(signs::MOVE), h.moving, by(h.moving_m, h.moving_t)),
                    say(Pic::Sign(signs::LASSO), h.several, by(h.several_m, h.several_t)),
                    act(signs::UNDO, u.undo, by(h.undo_m, h.undo_t), "", BtnId::Undo),
                    act(signs::SAVE, u.save, h.t_save, "^S", BtnId::Save),
                ],
            ));
        }
        parts
    }

    /// How tall a line of the card is, and what is written in it: its words, broken to the width there is.
    fn tell_lines(&mut self, t: &Tell, px: f64, each: f64) -> (f64, Vec<String>, Vec<String>) {
        let room = each - px * 2.3 - 20.0;
        let key = if t.key.is_empty() { 0.0 } else { px * 2.2 };
        let what = self.fold(t.what, BOLD, px, room - key, 3);
        let how = self.fold(t.how, 0, px * 0.92, room, 5);
        let lines = (what.len() + how.len()) as f64 * px * 1.34;
        let least = if matches!(t.pic, Pic::Sign(_)) { px * 1.6 } else { px * 2.5 };
        (lines.max(least) + if self.fingers { 13.0 } else { 9.0 }, what, how)
    }

    /// The largest writing the card has room for, all its parts side by side or one at a time.
    /// (One part at a time, the foot stands under the first of them: the longer ones have its room.)
    fn help_plan(&mut self, parts: &[(&'static str, Vec<Tell>)], foot: f64, room: f64) -> Plan {
        let base = if self.fingers { 15.5 } else { 14.0 };
        let mut last = None;
        for k in [1.0, 0.93, 0.86, 0.8, 0.74, 0.68] {
            let px = base * k;
            let frame = px * 3.1 + px * 2.4 + 18.0;
            // (the parts side by side; one of them; one of them in two columns)
            for (cols, all) in [(parts.len(), true), (1, false), (2, false)] {
                let wide = if all { 1080.0 } else if cols == 1 { 500.0 } else { 820.0f64 }.min(self.w - 12.0);
                let each = (wide - 24.0 - (cols - 1) as f64 * GAP) / cols as f64;
                if each < if cols == 1 { 200.0 } else { px * 18.0 } {
                    continue;
                }
                let tall = if all {
                    parts.iter().map(|p| p.1.iter().map(|t| self.tell_lines(t, px, each).0).sum::<f64>()).fold(0.0, f64::max) + foot
                } else {
                    // (a part no taller than the tallest: the card stays as it is when another part is asked for)
                    (0..parts.len()).map(|p| self.column_cut(&parts[p].1, px, each, cols).1 + if p == 0 { foot } else { 0.0 }).fold(0.0, f64::max)
                };
                let plan = Plan { px, cols, each, all, tall };
                if tall + frame <= room {
                    return plan;
                }
                if cols == 1 || last.is_none() {
                    last = Some(plan);
                }
            }
        }
        last.unwrap_or(Plan { px: base * 0.68, cols: 1, each: self.w - 36.0, all: false, tall: room })
    }

    /// Where a part is cut into two columns, and how tall the taller of them is.
    fn column_cut(&mut self, part: &[Tell], px: f64, each: f64, cols: usize) -> (usize, f64) {
        let tall: Vec<f64> = part.iter().map(|t| self.tell_lines(t, px, each).0).collect();
        let sum: f64 = tall.iter().sum();
        if cols == 1 {
            return (part.len(), sum);
        }
        (1..=part.len()).map(|n| (n, tall[..n].iter().sum::<f64>().max(tall[n..].iter().sum()))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((part.len(), sum))
    }

    /// The card.
    pub(crate) fn draw_help(&mut self) {
        let Some(on) = self.helping else { return };
        if self.cover > 0.0 || self.talk.is_some() {
            return;
        }
        let h = &self.language().help;
        let parts = self.help_parts();
        let page = on.page.min(parts.len() - 1);
        let rtl = self.rtl();
        let foot_h = self.h - self.bar_h;
        // (the foot: that a button tells what it does, and the way to the notes that tell more)
        let hint = if self.fingers { h.rest_t } else { h.rest_m };
        let hpx = if self.fingers { 13.5 } else { 12.5 };
        let chip = if on.notes { self.chip_w(h.more, 0, hpx, 11.0) + 10.0 } else { 0.0 };
        let stacked = self.w < 620.0;
        let inner = (self.w - 12.0).min(500.0) - 28.0;
        let hints = self.fold(hint, ITAL, hpx, if stacked { inner } else { (self.w - 60.0 - chip).min(1040.0 - chip) }, 4);
        let foot = hints.len() as f64 * hpx * 1.35 + 14.0 + if stacked && on.notes { hpx * 2.2 + 8.0 } else { 0.0 };
        let foot = foot.max(if on.notes { hpx * 2.2 + 10.0 } else { 0.0 });
        let plan = self.help_plan(&parts, foot, foot_h - 12.0);
        let px = plan.px;
        let bw = plan.cols as f64 * plan.each + (plan.cols - 1) as f64 * GAP + 24.0;
        let bh = px * 3.1 + px * 2.4 + plan.tall + 12.0;
        let (x, y) = ((self.w - bw) / 2.0, ((foot_h - bh) / 2.0).max(6.0));
        host::xf_id();
        // (the paper steps back)
        rrect(0.0, 0.0, self.w, foot_h, 0.0);
        host::fill(ground(0.55));
        rrect(x + 1.0, y + 3.0, bw, bh, 13.0);
        host::fill(ink(0.16));
        rrect(x, y, bw, bh, 13.0);
        host::fill(ground(1.0));
        host::stroke(ink(0.4), 1.1);
        // (whoever cannot see the card is told all that stands on it, a line for each thing - see `mirror`)
        self.card_said = parts.iter().flat_map(|p| std::iter::once(p.0.to_string()).chain(p.1.iter().map(|t| format!("{}: {}", t.what, t.how)))).collect::<Vec<_>>().join("\n");
        self.ui.push(Btn { x, y, w: bw, h: bh, id: BtnId::MenuPaper, label: h.title.to_string(), on: false });
        let side = |a: f64, w: f64| if rtl { x + bw - a - w } else { x + a };
        // its head, and what puts it away
        let (title, tw) = self.cut_to(h.title, BOLD, px * 1.25, bw - 40.0 - px * 2.6);
        host::font(BOLD | self.dir(&title), px * 1.25);
        host::text(&title, side(15.0, tw), y + px * 2.0, ink(0.95));
        let s = px * 2.5;
        let cx = side(bw - s - 7.0, s);
        if self.touched(BtnId::Help, (cx, y + 6.0, s, s)) {
            rrect(cx, y + 6.0, s, s, 8.0);
            host::fill(ink(0.1));
        }
        sign(signs::CLOSE, cx + s * 0.24, y + 6.0 + s * 0.24, s * 0.52, ink(0.8), false);
        self.ui.push(Btn { x: cx, y: y + 6.0, w: s, h: s, id: BtnId::Help, label: "×".to_string(), on: false });
        let top = y + px * 3.1;
        if plan.all {
            // every part under its name
            for (i, (name, part)) in parts.iter().enumerate() {
                let px0 = side(12.0 + i as f64 * (plan.each + GAP), plan.each);
                let (name, nw) = self.cut_to(name, BOLD, px, plan.each - 8.0);
                host::font(BOLD | self.dir(&name), px);
                host::text(&name, if rtl { px0 + plan.each - 6.0 - nw } else { px0 + 6.0 }, top + px * 1.2, ink(0.55));
                host::begin();
                host::move_to(px0, top + px * 1.9);
                host::line_to(px0 + plan.each, top + px * 1.9);
                host::stroke(ink(0.2), 1.0);
                let mut ty = top + px * 2.4;
                for t in part {
                    ty += self.draw_tell(t, px0, ty, plan.each, px);
                }
            }
        } else {
            // the names of the parts side by side: one of them is open
            let n = parts.len() as f64;
            let each = (bw - 24.0) / n;
            rrect(x + 12.0, top - 2.0, bw - 24.0, px * 2.1, 9.0);
            host::stroke(ink(0.35), 1.0);
            for (i, (name, _)) in parts.iter().enumerate() {
                let tx = side(12.0 + i as f64 * each, each);
                if i == page {
                    rrect(tx, top - 2.0, each, px * 2.1, 9.0);
                    host::fill(ink(0.95));
                }
                let mut npx = px;
                while npx > 9.0 && self.meas.width(0, npx, name) > each - 10.0 {
                    npx -= 0.5;
                }
                let (label, nw) = self.cut_to(name, 0, npx, each - 6.0);
                host::font(self.dir(&label), npx);
                host::text(&label, tx + (each - nw) / 2.0, top - 2.0 + px * 1.05 + npx * 0.34, if i == page { ground(1.0) } else { ink(0.9) });
                self.ui.push(Btn { x: tx, y: top - 5.0, w: each, h: px * 2.1 + 6.0, id: BtnId::HelpPage(i), label: name.to_string(), on: i == page });
            }
            let part = &parts[page].1;
            let (cut, _) = self.column_cut(part, px, plan.each, plan.cols);
            for (c, some) in [&part[..cut], &part[cut..]].into_iter().enumerate() {
                let mut ty = top + px * 2.4 + 2.0;
                for t in some {
                    ty += self.draw_tell(t, side(12.0 + c as f64 * (plan.each + GAP), plan.each), ty, plan.each, px);
                }
            }
        }
        if !plan.all && page > 0 {
            return;
        }
        let mut fy = y + bh - foot;
        host::begin();
        host::move_to(x + 12.0, fy);
        host::line_to(x + bw - 12.0, fy);
        host::stroke(ink(0.2), 1.0);
        fy += 6.0;
        if on.notes {
            let cw = chip - 10.0;
            let cy = if stacked { fy + hints.len() as f64 * hpx * 1.35 + 6.0 } else { fy };
            // (the chip finds its own side in a language written from the right)
            let cx = if stacked { (bw - cw) / 2.0 } else { bw - cw - 12.0 };
            self.chip(if rtl { self.w - x - bw + cx } else { x + cx }, cy, h.more, false, Some(BtnId::HelpNotes), 0, hpx, 11.0);
        }
        for l in hints {
            let lw = self.meas.width(ITAL, hpx, &l);
            host::font(ITAL | self.dir(&l), hpx);
            host::text(&l, side(15.0, lw), fy + hpx * 1.15, ink(0.65));
            fy += hpx * 1.35;
        }
    }

    /// Is the hand on a button that lies there?
    fn touched(&self, id: BtnId, b: (f64, f64, f64, f64)) -> bool {
        if self.fingers {
            self.pressed == Some(id)
        } else {
            let (hx, hy) = self.hover;
            hx >= b.0 && hx <= b.0 + b.2 && hy >= b.1 && hy <= b.1 + b.3
        }
    }

    /// A line of the card, and how tall it was.
    fn draw_tell(&mut self, t: &Tell, x: f64, y: f64, w: f64, px: f64) -> f64 {
        let (high, what, how) = self.tell_lines(t, px, w);
        let rtl = self.rtl();
        let side = |a: f64, wide: f64| if rtl { x + w - a - wide } else { x + a };
        let gap = if self.fingers { 13.0 } else { 9.0 };
        if let Some(id) = t.id {
            // (a line that does what it tells of has a ground, as a button has)
            rrect(x, y, w, high - 3.0, 8.0);
            host::fill(ink(if self.touched(id, (x, y, w, high - 3.0)) { 0.14 } else { 0.045 }));
            self.ui.push(Btn { x, y, w, h: high - 3.0, id, label: format!("{} — {}", t.what, t.how), on: false });
        }
        let s = px * 2.0;
        let (sx, mid) = (side(5.0, s), y + (high - 3.0) / 2.0);
        self.draw_pic(t.pic, sx + s / 2.0, mid, s, rtl);
        let a = px * 2.3 + 10.0;
        let lines = (what.len() + how.len()) as f64 * px * 1.34;
        let mut ty = y + (high - gap - lines).max(0.0) / 2.0 + (gap - 3.0) / 2.0;
        for l in &what {
            let lw = self.meas.width(BOLD, px, l);
            host::font(BOLD | self.dir(l), px);
            host::text(l, side(a, lw), ty + px * 1.02, ink(0.95));
            ty += px * 1.34;
        }
        for l in &how {
            let lw = self.meas.width(0, px * 0.92, l);
            host::font(self.dir(l), px * 0.92);
            host::text(l, side(a, lw), ty + px * 0.98, ink(0.72));
            ty += px * 1.34;
        }
        if !t.key.is_empty() {
            let kpx = px * 0.76;
            let kw = self.meas.width(MONO, kpx, t.key);
            host::font(MONO, kpx);
            host::text(t.key, side(w - 9.0 - kw, kw), y + (gap - 3.0) / 2.0 + px, ink(0.55));
        }
        high
    }

    /// What a line of the card shows, about its middle.
    fn draw_pic(&mut self, pic: Pic, x: f64, y: f64, s: f64, rtl: bool) {
        let page = |x: f64, y: f64, s: f64| {
            rrect(x - s / 2.0, y - s / 2.0, s, s, s * 0.1);
            host::fill(ground(1.0));
            host::stroke(ink(0.6), 1.2);
            host::begin();
            for (i, end) in [0.72, 0.84, 0.6].into_iter().enumerate() {
                let ly = y - s * 0.28 + i as f64 * s * 0.2;
                let (a, b) = if rtl { (x + s * 0.34, x + s * (0.34 - end * 0.8)) } else { (x - s * 0.34, x - s * (0.34 - end * 0.8)) };
                host::move_to(a, ly);
                host::line_to(b, ly);
            }
            host::stroke(ink(0.35), 1.1);
        };
        match pic {
            Pic::Sheet => page(x, y, s),
            Pic::Die => {
                cube(x, y, s * 0.58, Look::There);
                // (its pips: one on the side above, two and three on the others)
                let (r, c) = (s * 0.58, s * 0.58 * 0.866);
                host::begin();
                for (a, b) in [(0.0, -0.5), (-0.68, -0.02), (-0.32, 0.52), (0.72, -0.1), (0.5, 0.25), (0.28, 0.6)] {
                    host::circle(x + a * c, y + b * r, r * 0.085);
                }
                host::fill(ink(0.75));
            }
            Pic::Under => {
                page(x, y, s);
                cube(x, y + s * 0.05, s * 0.27, Look::This);
            }
            Pic::Beneath => {
                cube(x, y + s * 0.2, s * 0.4, Look::This);
                cube(x, y - s * 0.2, s * 0.4, Look::There);
            }
            Pic::Level => {
                let d = self.die_in_view();
                let n = self.level_said(d);
                let px = s * 0.5;
                let nw = self.meas.width(0, px, &n);
                let fw = (nw + s * 0.34).max(s * 0.78);
                rrect(x - fw / 2.0, y - s * 0.39, fw, s * 0.78, s * 0.22);
                host::stroke(ink(0.6), 1.2);
                host::font(0, px);
                host::text(&n, x - nw / 2.0, y + px * 0.34, ink(0.85));
            }
            Pic::Sign(p) => {
                let side = s * 0.72;
                sign(p, x - side / 2.0, y - side / 2.0, side, ink(0.85), rtl && matches!(p, signs::GO | signs::BACK | signs::OUT_OF));
            }
        }
    }
}
