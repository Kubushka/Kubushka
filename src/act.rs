//! Hands on the notebook: pointer, wheel, touch and keys - and what they do
//! to the paper: writing, drawing, selecting, linking, following.

use crate::app::*;
use crate::geom::*;
use crate::host;
use crate::i18n;
use crate::mark::{self, Kind, LineKind, EM};
use crate::model::*;
use crate::tree::Item;

/// How long each version is shown when they are played one after another (ms).
const FILM_MS: f64 = 1100.0;

pub const SHIFT: u32 = 1;
pub const CTRL: u32 = 2;
pub const ALT: u32 = 4;

/// What lies on the paper under a point.
pub enum CHit {
    None,
    Grip { id: u32, right: bool },
    /// The corner of a picture, a film or a page, to pull at.
    MediaGrip { id: u32, at: u32, x: f64, y: f64, w: f64, h: f64, what: u8, from_right: bool },
    Block { id: u32, off: u32, link: Option<String>, check: Option<u32>, media: Option<MediaHit> },
    Stroke { id: u32 },
}

/// Wrap `t[s..e]` in a pair of marks - or unwrap it when it already is.
/// Returns where the selection is afterwards.
pub fn toggle_wrap(t: &mut String, s: usize, e: usize, open: &str, close: &str) -> (usize, usize) {
    let (mut s, mut e) = (s.min(t.len()), e.min(t.len()));
    if s < e {
        // markup must hug its text
        let inner = &t[s..e];
        s += inner.len() - inner.trim_start().len();
        e -= inner.len() - inner.trim_end().len();
        if s > e {
            e = s;
        }
    }
    let (ol, cl) = (open.len(), close.len());
    let lone = |before: &str| open != "*" || !before.ends_with("**") || before.ends_with("***");
    if s >= ol && t[..s].ends_with(open) && t[e..].starts_with(close) && lone(&t[..s]) {
        t.replace_range(e..e + cl, "");
        t.replace_range(s - ol..s, "");
        return (s - ol, e - ol);
    }
    if e - s >= ol + cl && t[s..e].starts_with(open) && t[s..e].ends_with(close) && (open != "*" || !t[s..e].starts_with("**")) {
        t.replace_range(e - cl..e, "");
        t.replace_range(s..s + ol, "");
        return (s, e - ol - cl);
    }
    t.insert_str(e, close);
    t.insert_str(s, open);
    (s + ol, e + ol)
}

/// The word a second click takes: the letters and digits around the place clicked at
/// (the word after it, or else the one before it) - or, where no word is, what stands
/// there instead: the run of blanks, or the one sign.
pub fn word_at(text: &str, at: usize) -> (usize, usize) {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    // (what holds a word together: letters, digits, the marks that belong to a letter, `_`, and
    // an apostrophe or a hyphen with a letter on either side)
    let wordy = |c: char| c.is_alphanumeric() || c == '_' || ('\u{300}'..='\u{36f}').contains(&c) || ('\u{64b}'..='\u{65f}').contains(&c) || ('\u{591}'..='\u{5c7}').contains(&c) || ('\u{900}'..='\u{903}').contains(&c) || ('\u{93a}'..='\u{94f}').contains(&c);
    let joins = |c: char| matches!(c, '\'' | '\u{2019}' | '-');
    let (next, prev) = (text[at..].chars().next(), text[..at].chars().next_back());
    let class = |c: char| if wordy(c) { 2 } else if c == '\n' { 3 } else if c.is_whitespace() { 1 } else { 0 };
    let kind = match (next, prev) {
        (Some(c), _) if wordy(c) => 2,
        (_, Some(c)) if wordy(c) => 2,
        (Some(c), _) => class(c),
        (None, Some(c)) => class(c),
        (None, None) => return (0, 0),
    };
    if kind == 0 || kind == 3 {
        // one sign (or the end of a line: nothing but the place itself)
        return match next {
            Some(c) if kind == 0 => (at, at + c.len_utf8()),
            _ if kind == 0 => (at - prev.map(|c| c.len_utf8()).unwrap_or(0), at),
            _ => (at, at),
        };
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let here = chars.partition_point(|(i, _)| *i < at);
    let fits = |i: usize| -> bool {
        let c = chars[i].1;
        if kind == 1 {
            return c != '\n' && c.is_whitespace();
        }
        wordy(c) || (joins(c) && i > 0 && i + 1 < chars.len() && wordy(chars[i - 1].1) && wordy(chars[i + 1].1))
    };
    let (mut a, mut b) = (here, here);
    while a > 0 && fits(a - 1) {
        a -= 1;
    }
    while b < chars.len() && fits(b) {
        b += 1;
    }
    (chars.get(a).map(|c| c.0).unwrap_or(text.len()), chars.get(b).map(|c| c.0).unwrap_or(text.len()))
}

/// The parts of a text that carry words (not markers), line by line.
pub fn content_ranges(text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut fence = false;
    let mut off = 0;
    for line in text.split('\n') {
        let (ls, le) = (off, off + line.len());
        off = le + 1;
        let cls = mark::classify(line, fence);
        match cls.kind {
            LineKind::Fence => fence = !fence,
            LineKind::Code | LineKind::Blank | LineKind::Rule | LineKind::Embed(_) | LineKind::Media(..) | LineKind::Row(_) => {}
            LineKind::Task(_) => out.push(((ls + cls.ind + cls.mark + 4).min(le), le)),
            _ => out.push(((ls + cls.ind + cls.mark).min(le), le)),
        }
    }
    out.retain(|r| r.1 > r.0);
    out
}

/// Does this pointer tell how hard it is pressed? Pens do. Mice and plain touch
/// screens report a constant one half (or nothing), which is no information.
pub fn feels_pressure(ptype: u32, pressure: f64) -> bool {
    ptype == 2 || (ptype == 1 && pressure > 0.0 && pressure < 1.0 && (pressure - 0.5).abs() > 1e-3)
}

/// How broad the nib is at a given pressure (0..1): a hairline when the pen
/// barely touches, nearly twice the nominal width when it is pressed hard.
/// The name of the file a note is handed out as: its heading (or what it begins
/// with) without the signs a file's name must not hold; a note that says nothing
/// to be called by is `note-` and its number. No two alike.
pub fn file_name(text: &str, id: u32, used: &mut Vec<String>) -> String {
    let headed = text.lines().find(|l| !l.trim().is_empty()).is_some_and(|l| matches!(mark::classify(l, false).kind, mark::LineKind::Heading(_)));
    let mut name: String = if headed { first_line(text, 80) } else { String::new() };
    name = name.chars().map(|c| if c.is_control() || "\\/:*?\"<>|#^[]".contains(c) { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ");
    let name = name.trim_matches('.').trim().to_string();
    let mut name = if name.is_empty() { format!("note-{id}") } else { name };
    let base = name.clone();
    let mut n = 2;
    while used.contains(&name.to_lowercase()) {
        name = format!("{base} {n}");
        n += 1;
    }
    used.push(name.to_lowercase());
    name
}

/// A file of Markdown as a note. What stands before the text between lines of
/// dashes (its tags, and whatever else is said there) is kept: the tags as tags,
/// all of it as code at the end. The note is called what the file is called -
/// links to it go by that name - unless it says its name itself.
pub fn note_of_file(name: &str, raw: &str) -> String {
    let text = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n").replace('\r', "\n");
    let stem = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let stem = stem.strip_suffix(".md").or(stem.strip_suffix(".markdown")).or(stem.strip_suffix(".txt")).unwrap_or(stem).trim();
    let (mut front, mut body) = ("", text.as_str());
    if let Some(rest) = text.strip_prefix("---\n") {
        if let Some(end) = rest.find("\n---\n").or_else(|| rest.strip_suffix("\n---").map(|r| r.len())) {
            front = &rest[..end];
            body = rest.get(end + 5..).unwrap_or("");
        }
    }
    // the tags it was given: `tags: [a, b]`, `tags: a, b`, or a line for each
    let mut tags: Vec<String> = Vec::new();
    let mut listing = false;
    for line in front.lines() {
        let tr = line.trim();
        if let Some(rest) = tr.strip_prefix("tags:").or(tr.strip_prefix("tag:")) {
            listing = rest.trim().is_empty();
            tags.extend(rest.trim().trim_matches(['[', ']']).split(',').map(|t| t.to_string()));
        } else if listing && tr.starts_with("- ") {
            tags.push(tr[2..].to_string());
        } else {
            listing = false;
        }
    }
    let tags: Vec<String> = tags.iter().map(|t| t.trim().trim_matches(['"', '\'', '#']).split_whitespace().collect::<Vec<_>>().join("-")).filter(|t| !t.is_empty()).map(|t| format!("#{t}")).collect();
    let body = body.trim_matches('\n');
    let first = body.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let says = matches!(mark::classify(first, false).kind, mark::LineKind::Heading(_)) && first_line(first, 400).to_lowercase() == stem.to_lowercase();
    let unnamed = stem.strip_prefix("note-").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
    let mut out = String::new();
    if !says && !unnamed && !stem.is_empty() {
        out.push_str(&format!("# {stem}\n\n"));
    }
    out.push_str(body);
    if !tags.is_empty() {
        out.push_str(&format!("\n\n{}", tags.join(" ")));
    }
    if !front.trim().is_empty() {
        out.push_str(&format!("\n\n```yaml\n{}\n```", front.trim_matches('\n')));
    }
    out.trim().to_string()
}

pub fn nib(pressure: f64) -> f64 {
    0.18 + 1.72 * pressure.clamp(0.0, 1.0).powf(0.85)
}

/// A press on a film, a sound or a page: which one, and what the press means.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MediaHit {
    pub id: u32,
    pub cmd: u32,
    pub v: f64,
}

/// What a press on a piece of media does. `fx`, `fy` say where in its box
/// (0..1) the press fell; `w`, `h` are the box in layout units.
pub fn media_press(id: u32, what: u8, fx: f64, fy: f64, w: f64, h: f64) -> Option<MediaHit> {
    match what {
        // a film: its reel along the bottom seeks, the rest starts and stops
        mark::VIDEO if fy > 0.88 => Some(MediaHit { id, cmd: host::SEEK, v: fx.clamp(0.0, 1.0) }),
        mark::VIDEO => Some(MediaHit { id, cmd: host::PLAY, v: 0.0 }),
        mark::AUDIO => {
            let x = fx * w;
            if x < h * 1.0 {
                Some(MediaHit { id, cmd: host::PLAY, v: 0.0 })
            } else {
                Some(MediaHit { id, cmd: host::SEEK, v: ((x - h * 1.1) / (w - h * 3.6).max(1.0)).clamp(0.0, 1.0) })
            }
        }
        mark::FRAME => Some(MediaHit { id, cmd: host::OPEN, v: 0.0 }),
        // what a module has drawn is told where it was clicked
        mark::WIDGET => Some(MediaHit { id, cmd: host::CLICK, v: (fx.clamp(0.0, 0.9999) * 10000.0).floor() + fy.clamp(0.0, 0.9999) }),
        // a picture is paper: a click on it edits the note
        _ => None,
    }
}

fn order(anchor: usize, head: usize) -> (usize, usize, bool) {
    if head < anchor {
        (head, anchor, true)
    } else {
        (anchor, head, false)
    }
}

impl App {
    // ------------------------------------------------------------ what is under the pointer

    pub fn hit_content(&mut self, d: usize, f: usize, a: f64, b: f64, k: f64) -> CHit {
        if let Some(e) = self.edit.clone().filter(|e| e.die == d && e.face == f) {
            if let Some(bi) = self.store.block_at(d, f, e.id) {
                let lay = self.layout_for(d, f, bi, true);
                let sn = self.seen(d, f, bi, lay.h);
                let bl = &self.store.dice[d].faces[f].blocks[bi];
                let unit = bl.size / EM;
                // (a finger is broader than a pointer)
                let tol = (if self.fingers { 18.0 } else { 7.0 } / k).max(6.0 * unit);
                let (fl, fr, _) = self.bar_sides(bl.w / unit, sn.long);
                if b >= bl.y - 4.0 * unit && b <= bl.y + (sn.h + 4.0) * unit {
                    if (a - (bl.x + (fl - 5.5) * unit)).abs() < tol {
                        return CHit::Grip { id: e.id, right: false };
                    }
                    if (a - (bl.x + (fr + 5.5) * unit)).abs() < tol {
                        return CHit::Grip { id: e.id, right: true };
                    }
                }
            }
        }
        let n = self.store.dice[d].faces[f].blocks.len();
        for bi in (0..n).rev() {
            let (id, bx, by, bw, size) = {
                let bl = &self.store.dice[d].faces[f].blocks[bi];
                (bl.id, bl.x, bl.y, bl.w, bl.size)
            };
            if a < bx - 0.4 * size || a > bx + bw + 0.4 * size || b < by - 0.3 * size {
                continue;
            }
            let editing = self.is_editing(id);
            let unit = size / EM;
            let lay = self.layout_for(d, f, bi, editing);
            let wv = if editing { bw } else { lay.w * unit };
            let sn = self.seen(d, f, bi, lay.h);
            if a > bx + wv + 0.4 * size || b > by + sn.h * unit + 0.3 * size {
                continue;
            }
            // (the height in the note's layout that the pointer is at: of what shows of it)
            let ly = ((b - by) / unit).clamp(0.0, sn.h) + sn.at;
            // A note is where it is written: beside a short line, and under the last
            // one, the paper is free - a click there begins a new note. (One that is
            // being written in, or that a style sheet gives a ground of its own, is
            // its whole box.)
            if !editing && !sn.long && self.note_style(d, f, bi) == 0 {
                let lx = (a - bx) / unit;
                let reach = 1.6 * EM;
                let on_line = lay.lines.iter().filter(|l| ly >= l.top - 0.25 * l.h && ly <= l.top + 1.25 * l.h).any(|l| {
                    let (mut x0, mut x1) = (f64::INFINITY, f64::NEG_INFINITY);
                    for it in lay.items.get(l.i0 as usize..l.i1 as usize).unwrap_or(&[]) {
                        x0 = x0.min(it.x);
                        x1 = x1.max(it.x + it.w);
                    }
                    if x0 > x1 {
                        (x0, x1) = (l.x, l.x);
                    }
                    lx >= x0 - reach && lx <= x1 + reach
                });
                let on_ground = lay.decos.iter().any(|g| lx >= g.x - 2.0 && lx <= g.x + g.w + 2.0 && ly >= g.y - 2.0 && ly <= g.y + g.h + 2.0);
                let on_thing = lay.items.iter().any(|it| match it.kind {
                    Kind::Media { h, .. } => lx >= it.x - reach * 0.5 && lx <= it.x + it.w + reach * 0.5 && ly >= it.y - 4.0 && ly <= it.y + h + reach * 0.5,
                    _ => false,
                });
                if !on_line && !on_ground && !on_thing {
                    continue;
                }
            }
            if !editing {
                // the corner of something set into the note
                let from_right = self.rtl();
                let lx = (a - bx) / unit;
                let tol = (9.0 / (k * unit)).clamp(5.0, 12.0);
                for it in lay.items.iter().filter(|it| it.depth == 0) {
                    if let Kind::Media { what, h, .. } = it.kind {
                        if what == mark::WIDGET {
                            continue;
                        }
                        let cx = if from_right { it.x } else { it.x + it.w };
                        if (lx - cx).abs() <= tol && (ly - (it.y + h)).abs() <= tol {
                            return CHit::MediaGrip { id, at: it.s, x: it.x, y: it.y, w: it.w, h, what, from_right };
                        }
                    }
                }
            }
            self.type_of(d, f, bi);
            let meas = &mut self.meas;
            let (off, item) = mark::hit(&lay, (a - bx) / unit, ly, &mut |bt, p, s| meas.raw(bt, p, s));
            self.type_off();
            let (mut link, mut check, mut media) = (None, None, None);
            if let Some(it) = item.map(|i| &lay.items[i]) {
                if let Kind::Media { id: mid, what, h } = it.kind {
                    let lx = (a - bx) / unit;
                    if ly >= it.y && ly <= it.y + h {
                        media = media_press(mid, what, (lx - it.x) / it.w.max(1e-9), (ly - it.y) / h.max(1e-9), it.w, h);
                    }
                }
                if let Kind::Check(_) = it.kind {
                    if it.depth == 0 {
                        check = Some(it.s);
                    }
                }
                if it.link != 0 && (!editing || it.depth > 0) {
                    link = lay.links.get(it.link as usize - 1).map(|l| l.name.clone());
                }
            }
            // the head of a column of a table: a click there puts its rows in order
            // (it travels as a check does: a place in the text to act on)
            if !editing && link.is_none() && check.is_none() {
                let lx = (a - bx) / unit;
                check = lay.heads.iter().find(|z| lx >= z.0 && lx <= z.0 + z.2 && ly >= z.1 && ly <= z.1 + z.3).map(|z| z.4);
            }
            return CHit::Block { id, off, link, check, media };
        }
        let tol = 5.0 / k;
        for s in self.store.dice[d].faces[f].strokes.iter().rev() {
            let bb = s.bbox();
            if a < bb.0 - tol || a > bb.2 + tol || b < bb.1 - tol || b > bb.3 + tol {
                continue;
            }
            if s.dist(a, b) < (s.w * 0.6).max(tol) {
                return CHit::Stroke { id: s.id };
            }
        }
        CHit::None
    }

    /// Where a point of the screen lies in the layout of a note: the layout, and x and y in it.
    fn lay_pos(&mut self, d: usize, f: usize, id: u32, x: f64, y: f64) -> Option<(std::rc::Rc<mark::Layout>, f64, f64)> {
        let bi = self.store.block_at(d, f, id)?;
        let (a, b) = self.paper_pos(d, f, x, y);
        let lay = self.layout_for(d, f, bi, self.is_editing(id));
        let sn = self.seen(d, f, bi, lay.h);
        let bl = &self.store.dice[d].faces[f].blocks[bi];
        let unit = bl.size / EM;
        Some((lay, (a - bl.x) / unit, (b - bl.y) / unit + sn.at))
    }

    /// The columns of the board written at `at` in a note, by their tags.
    fn board_of(&self, d: usize, f: usize, id: u32, at: u32) -> Option<Vec<String>> {
        let text = &self.store.block(d, f, id)?.text;
        let line = text.get(at as usize..)?.split('\n').next()?;
        let (what, filter) = mark::brace_line(line.trim())?;
        (what == "board").then(|| crate::query::board_columns(filter).0)
    }

    /// Is the link pressed at this point of the screen a card of a board? Then: the line
    /// the board is written in, and the column the card stands in.
    pub fn card_at(&mut self, d: usize, f: usize, id: u32, x: f64, y: f64, name: &str) -> Option<(u32, String)> {
        if !name.starts_with("^b") || self.store.ro {
            return None;
        }
        let (lay, lx, ly) = self.lay_pos(d, f, id, x, y)?;
        let col = *lay.cols.iter().find(|c| lx >= c.0 && lx <= c.0 + c.2 && ly >= c.1 && ly <= c.3)?;
        let from = self.board_of(d, f, id, col.4)?.get(col.5 as usize)?.clone();
        Some((col.4, from))
    }

    /// The column of the board written at `at` that a point of the screen lies over.
    pub fn column_at(&mut self, d: usize, f: usize, id: u32, x: f64, y: f64, at: u32) -> Option<String> {
        let (lay, lx, ly) = self.lay_pos(d, f, id, x, y)?;
        let col = *lay.cols.iter().find(|c| c.4 == at && lx >= c.0 && lx <= c.0 + c.2 && ly >= c.1 - 2.0 * EM && ly <= c.3 + 3.0 * EM)?;
        self.board_of(d, f, id, at)?.get(col.5 as usize).cloned()
    }

    /// The byte of a block's source that a screen point is nearest to.
    fn offset_at(&mut self, d: usize, f: usize, id: u32, x: f64, y: f64) -> usize {
        let Some(bi) = self.store.block_at(d, f, id) else { return 0 };
        let (a, b) = self.paper_pos(d, f, x, y);
        let lay = self.layout_for(d, f, bi, self.is_editing(id));
        let sn = self.seen(d, f, bi, lay.h);
        let bl = &self.store.dice[d].faces[f].blocks[bi];
        let unit = bl.size / EM;
        let (lx, ly) = ((a - bl.x) / unit, ((b - bl.y) / unit).clamp(0.0, sn.h) + sn.at);
        self.type_of(d, f, bi);
        let meas = &mut self.meas;
        let at = mark::hit(&lay, lx, ly, &mut |bt, p, s| meas.raw(bt, p, s)).0 as usize;
        self.type_off();
        at
    }

    /// The bar of a long note under a point of its sheet: the note.
    pub fn bar_at(&mut self, d: usize, f: usize, a: f64, b: f64, k: f64) -> Option<u32> {
        for bi in (0..self.store.dice[d].faces[f].blocks.len()).rev() {
            let (id, bx, by, bw, size) = {
                let bl = &self.store.dice[d].faces[f].blocks[bi];
                (bl.id, bl.x, bl.y, bl.w, bl.size)
            };
            if b < by - size {
                continue;
            }
            let editing = self.is_editing(id);
            let lay = self.layout_for(d, f, bi, editing);
            let sn = self.seen(d, f, bi, lay.h);
            if !sn.long {
                continue;
            }
            let unit = size / EM;
            let (_, _, bar) = self.bar_sides(if editing { bw / unit } else { (bw / unit).max(lay.w) }, true);
            let tol = (7.0 / k).max(4.5 * unit);
            if (a - (bx + bar * unit)).abs() <= tol && b >= by - 3.0 * unit && b <= by + (sn.h + 3.0) * unit {
                return Some(id);
            }
        }
        None
    }

    /// The long note that a point of its sheet lies in (frame and bar included).
    fn long_at(&mut self, d: usize, f: usize, a: f64, b: f64) -> Option<usize> {
        for bi in (0..self.store.dice[d].faces[f].blocks.len()).rev() {
            let (id, bx, by, bw, size) = {
                let bl = &self.store.dice[d].faces[f].blocks[bi];
                (bl.id, bl.x, bl.y, bl.w, bl.size)
            };
            if b < by - size {
                continue;
            }
            let editing = self.is_editing(id);
            let lay = self.layout_for(d, f, bi, editing);
            let sn = self.seen(d, f, bi, lay.h);
            let unit = size / EM;
            let (fl, fr, _) = self.bar_sides(if editing { bw / unit } else { (bw / unit).max(lay.w) }, true);
            if sn.long && a >= bx + fl * unit && a <= bx + fr * unit && b <= by + (sn.h + 4.0) * unit {
                return Some(bi);
            }
        }
        None
    }

    /// Wind a long note on by so much of its own measure (or to a place, when `to` is given).
    fn wind(&mut self, d: usize, f: usize, bi: usize, by: f64, to: Option<f64>) {
        let id = self.store.dice[d].faces[f].blocks[bi].id;
        let lay = self.layout_for(d, f, bi, self.is_editing(id));
        let sn = self.seen(d, f, bi, lay.h);
        if sn.long {
            self.scrolls.insert((d, f, id), (to.unwrap_or(sn.at) + by).clamp(0.0, lay.h - sn.h));
        }
    }

    // ------------------------------------------------------------ pointer

    #[allow(clippy::too_many_arguments)]
    pub fn pointer(&mut self, kind: u32, id: i32, x: f64, y: f64, pressure: f64, ptype: u32, button: i32, mods: u32) {
        self.caret_t = self.now;
        self.hand_t = self.felt.take().unwrap_or(self.now);
        if kind == 0 && self.press_beside(x, y) {
            (self.drag, self.pressed) = (Drag::None, None);
            host::frame();
            return;
        }
        // (in the room of the overview the pointer turns the room; only a press on a button goes on from here)
        if self.space.is_some() && self.space_pointer(kind, id, x, y, ptype, button, mods) {
            return;
        }
        match kind {
            0 => self.down(id, x, y, pressure, ptype, button, mods),
            1 => self.moved(id, x, y, pressure, ptype, mods),
            _ => self.up(id, x, y, kind == 3, ptype),
        }
        host::frame();
    }

    /// A press into the field that is being typed in puts the caret there: the field stays open.
    fn press_field(&mut self, x: f64, y: f64) -> bool {
        let (Some(text), Some((bb, r0, r1, from_right))) = (self.prompt.as_ref().map(|p| p.text.clone()), self.prompt_at) else { return false };
        if x < bb[0] || x > bb[2] || y < bb[1] || y > bb[3] {
            return false;
        }
        let at = self.caret_in_field(&text, if from_right { r1 - x } else { x - r0 });
        if let Some(p) = self.prompt.as_mut() {
            (p.s, p.e) = (at, at);
        }
        self.caret_t = self.now;
        host::edit(&text, at, at);
        true
    }

    /// A press in the overview or in the room while a name is asked for there, or a menu is open: into
    /// the field, or beside it - then the name is kept -, or beside the menu, which closes it. `true`:
    /// and that is all the press does.
    fn press_beside(&mut self, x: f64, y: f64) -> bool {
        if !self.map {
            return false;
        }
        let on = self.ui.iter().rev().find(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h).map(|b| b.id);
        if self.menu.is_some() && !matches!(on, Some(BtnId::MenuDo(_) | BtnId::MenuPaper)) {
            self.menu = None;
            return on.is_none() || matches!(on, Some(BtnId::TreeGo(_) | BtnId::Face(..) | BtnId::Go(_) | BtnId::SpaceDie(_)));
        }
        if self.prompt.is_some() && !matches!(on, Some(BtnId::SheetField(_) | BtnId::Me)) {
            if self.press_field(x, y) {
                return true;
            }
            self.keep_names();
            self.close_prompt();
            return true;
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    fn down(&mut self, id: i32, x: f64, y: f64, pressure: f64, ptype: u32, button: i32, mods: u32) {
        // (a second finger while something is carried: it is let go of where it was)
        if matches!(self.drag, Drag::Carry { .. }) {
            (self.drag, self.pressed, self.tree.to) = (Drag::None, None, None);
            return;
        }
        if ptype == 1 {
            self.ptrs.retain(|p| p.0 != id);
            self.ptrs.push((id, x, y));
            if self.map && self.space.is_none() && self.ptrs.len() >= 2 {
                // (what lies under the overview is not turned by two fingers on it: the first one slides on, and presses nothing)
                if let Drag::Map { moved, .. } = &mut self.drag {
                    *moved = true;
                }
                self.pressed = None;
                return;
            }
            if self.ptrs.len() >= 2 {
                self.drag = Drag::None;
                self.begin_gesture();
                return;
            }
        }
        self.hover = (x, y);
        self.hover_link = None;
        self.down_at = self.now;
        (self.down_t, self.down_xy) = (self.hand_t, (x, y));
        if ptype == 1 {
            // (a finger that rests takes hold of what it rests on: see `rest_check`)
            host::wake(REST_MS + 20.0);
        }
        // a handle in the overview, or the circle over a die of the room: what it belongs to can be carried elsewhere
        let on = self.ui.iter().rev().find(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h).map(|b| b.id);
        if let Some((by, of)) = on.and_then(|b| self.carries(b, ptype == 0).map(|of| (b, of))) {
            self.map_glide = None;
            self.pressed = Some(by);
            self.drag = Drag::Carry { of, id, x, y, by, moved: false };
            return;
        }
        // a finger on the overview slides it, wherever it goes down; only one that is lifted where it went down
        // presses what is there - and beside the sheets there is nothing to press
        if self.map && self.space.is_none() && ptype != 0 && self.review.is_none() {
            self.map_glide = None;
            let on = self.ui.iter().rev().find(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h).map(|b| b.id);
            self.pressed = on;
            self.drag = Drag::Map { id, y, t: self.hand_t, v: 0.0, on, moved: false };
            return;
        }
        // (what was drawn last lies on top: a list that has come up over the buttons is what a press there means)
        if let Some(i) = self.ui.iter().rposition(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h) {
            self.pressed = Some(self.ui[i].id);
            self.drag = Drag::Press(i);
            return;
        }
        // (cards lie over everything: nothing under them is touched)
        if self.review.is_some() {
            return;
        }
        if self.press_field(x, y) {
            return;
        }
        self.lang_menu = false;
        self.more = false;
        self.levels = false;
        self.leave_list = false;
        self.versions = None;
        self.backs = None;
        self.several = None;
        if self.map {
            self.map = false;
            return;
        }
        // (a title, a name or tags being typed are kept by a click beside the field; what is looked for is not)
        self.keep_names();
        if self.prompt.is_some() {
            self.close_prompt();
        }
        let (shift, ctrl, alt) = (mods & SHIFT != 0, mods & CTRL != 0, mods & ALT != 0);
        if button == 1 || alt {
            self.drag = Drag::Pan { x, y };
            return;
        }
        if ctrl {
            let p = self.pick(x, y);
            let die = self.realize(&p);
            // a die turns about its own middle, and only ever squarely. One that
            // was left half turned (Ctrl is still held) goes on about the same axis.
            let _ = shift;
            self.anim = None;
            let now = self.frame_of(die).m;
            let m0 = square(&now);
            let r = now.mul(&m0.t());
            let (ex, ey) = (r.mul_v(v3(1.0, 0.0, 0.0)), r.mul_v(v3(0.0, 1.0, 0.0)));
            let (mut axis, mut th) = (0u8, 0.0);
            if (ey - v3(0.0, 1.0, 0.0)).len() < 1e-6 {
                th = (-ex.z).atan2(ex.x);
                axis = if th.abs() > 1e-4 { 1 } else { 0 };
            } else if (ex - v3(1.0, 0.0, 0.0)).len() < 1e-6 {
                th = ey.z.atan2(ey.y);
                axis = if th.abs() > 1e-4 { 2 } else { 0 };
            }
            // where the hand would have had to start to have turned it this far
            let per = self.hand_turn(die, axis, 1.0, 1.0);
            let (x0, y0) = match axis {
                1 => (x - th / per, y),
                2 => (x, y - th / per),
                _ => (x, y),
            };
            self.drag = Drag::Rotate { die, m0, x: x0, y: y0, axis, lx: x, ly: y };
            return;
        }
        if self.connect.is_some() {
            self.finish_connect(x, y);
            return;
        }
        if button == 2 {
            self.drag = Drag::Lasso { pts: vec![(x, y)] };
            return;
        }
        if self.tool != Tool::Draw {
            if let Some((i, _)) = self.thread_at(x, y) {
                self.drag = Drag::Thread { i, x, y };
                return;
            }
        }
        let p = self.pick(x, y);
        let Some((f, a, b)) = p.face else {
            self.drag = if self.tool == Tool::Draw { Drag::None } else { Drag::Paper { x, y, pick: p } };
            return;
        };
        if p.virt.is_empty() && !p.in_pip {
            if let Some(id) = self.bar_at(p.real, f, a, b, p.fr.k) {
                // the bar of a long note: take the handle - or, beside it, bring it here first
                if let Some(bi) = self.store.block_at(p.real, f, id) {
                    let lay = self.layout_for(p.real, f, bi, self.is_editing(id));
                    let sn = self.seen(p.real, f, bi, lay.h);
                    let bl = &self.store.dice[p.real].faces[f].blocks[bi];
                    let at = ((b - bl.y) / (bl.size / EM)).clamp(0.0, sn.h);
                    let (ty, th) = sn.thumb(lay.h);
                    if at < ty || at > ty + th {
                        let to = (at - th / 2.0) / (sn.h - th).max(1e-9) * (lay.h - sn.h);
                        self.wind(p.real, f, bi, 0.0, Some(to));
                    }
                    let at0 = self.seen(p.real, f, bi, lay.h).at;
                    self.drag = Drag::Wind { die: p.real, face: f, id, b0: b, at0 };
                    host::frame();
                    return;
                }
            }
        }
        if self.tool == Tool::Draw {
            if p.in_pip || self.beside_the_sheet(&p) {
                return;
            }
            let die = self.realize(&p);
            let pen = feels_pressure(ptype, pressure);
            let m = if pen { nib(pressure) } else { 1.0 };
            self.blur();
            self.sel = Sel::default();
            // the rubber - chosen, or the other end of a pen - takes lines away
            if self.nib == 2 || button == 5 {
                self.drag = Drag::Rub { die, face: f, cut: false };
                self.rub(x, y);
                return;
            }
            // (a marker is broad, and as broad everywhere)
            let (w, m, pen) = if self.nib == 1 { (16.0 / p.fr.k, 1.0, false) } else { (2.3 / p.fr.k, m, pen) };
            self.drag = Drag::Ink { die, face: f, pts: vec![(a, b, m)], w, sx: x, sy: y, t: self.now, m, pen };
            return;
        }
        let real = p.virt.is_empty();
        if real && !self.sel.is_empty() && p.real == self.sel.die && f == self.sel.face && (!self.sel.blocks.is_empty() || !self.sel.strokes.is_empty()) {
            if let Some(bb) = self.sel_bbox() {
                let pad = 6.0 / p.fr.k;
                if a >= bb.0 - pad && a <= bb.2 + pad && b >= bb.1 - pad && b <= bb.3 + pad {
                    self.drag = Drag::MoveSel { a, b, moved: false };
                    return;
                }
            }
        }
        if real && !p.in_pip && self.tool == Tool::Write {
            // the pen beside a note
            if let Some(id) = self.pen_at(p.real, f, a, b, p.fr.k) {
                self.drag = Drag::Pen { die: p.real, face: f, id, x, y };
                return;
            }
            match self.hit_content(p.real, f, a, b, p.fr.k) {
                CHit::Grip { id, right } => {
                    self.drag = if right {
                        Drag::SizeBlock { die: p.real, face: f, id, moved: false }
                    } else {
                        Drag::MoveBlock { die: p.real, face: f, id, a, b, moved: false }
                    };
                    return;
                }
                CHit::MediaGrip { id, at, x, y, w, h, what, from_right } => {
                    self.blur();
                    self.drag = Drag::SizeMedia { die: p.real, face: f, id, at, x, y, w0: w, h0: h, what, from_right, moved: false };
                    return;
                }
                CHit::Block { id, off, link, check, media } => {
                    self.drag = Drag::Text { die: p.real, face: f, id, anchor: off, x, y, moved: false, link, check, media };
                    return;
                }
                CHit::Stroke { id } => {
                    self.blur();
                    self.select_stroke(p.real, f, id);
                    self.drag = Drag::MoveSel { a, b, moved: false };
                    return;
                }
                CHit::None => {
                    // the pips in the corner, with the title of the sheet and its tags beside them: a click asks for them
                    let bb = self.mark_box(p.real, f);
                    if a >= bb.0 && a <= bb.2 && b >= bb.1 && b <= bb.3 {
                        // (a click on the tags is for them; anywhere else in the corner it asks for the title)
                        if a >= self.tags_from(p.real, f) {
                            self.edit_sheet_tags(p.real, f);
                        } else {
                            self.edit_sheet_name(p.real, f);
                        }
                        return;
                    }
                }
            }
        }
        self.drag = if self.tool == Tool::Lasso { Drag::Lasso { pts: vec![(x, y)] } } else { Drag::Paper { x, y, pick: p } };
    }

    fn moved(&mut self, id: i32, x: f64, y: f64, pressure: f64, ptype: u32, mods: u32) {
        if ptype == 1 {
            if let Some(p) = self.ptrs.iter_mut().find(|p| p.0 == id) {
                p.1 = x;
                p.2 = y;
            }
            if self.gesture.is_some() {
                self.do_gesture();
                return;
            }
        }
        if self.hover != (x, y) {
            if let Some(t) = &mut self.talk {
                t.stir = self.now;
            }
        }
        if let Drag::Carry { of, id: own, x: x0, y: y0, moved, .. } = &mut self.drag {
            if *own != id || (!*moved && (x - *x0).hypot(y - *y0) <= 6.0) {
                return;
            }
            *moved = true;
            let of = *of;
            self.pressed = None;
            self.hover = (x, y);
            self.tree.to = self.drop_at(of, x, y);
            host::cursor(4);
            host::frame();
            return;
        }
        if let Drag::Map { id: own, y: y0, t, v, moved, .. } = &mut self.drag {
            if *own != id || (!*moved && (x - self.down_xy.0).hypot(y - self.down_xy.1) <= 7.0) {
                return;
            }
            let (by, dt) = (*y0 - y, self.hand_t - *t);
            if dt > 0.0 {
                // (as fast as it has gone of late: not by its last step alone)
                *v = *v * 0.4 + by / dt.max(1.0) * 0.6;
            }
            (*y0, *t, *moved) = (y, self.hand_t, true);
            self.map_scroll += by;
            self.pressed = None;
            self.hover = (-1.0, -1.0);
            host::frame();
            return;
        }
        self.hover = (x, y);
        let mut drag = std::mem::replace(&mut self.drag, Drag::None);
        let mut lasso: Option<Vec<(f64, f64)>> = None;
        // (the pen beside a note is clicked, not dragged: a hand that goes on from it slides the view)
        if let Drag::Pen { x: x0, y: y0, .. } = drag {
            if (x - x0).hypot(y - y0) <= 7.0 {
                self.drag = drag;
                return;
            }
            drag = Drag::Pan { x: x0, y: y0 };
        }
        // a finger that sets off at once slides the view - over the paper and over a note, be it
        // one that is chosen or the one being written in: close to a sheet a note is all there
        // is under the finger. One that has rested first does what the pointer does: it chooses
        // words, and carries what is chosen. (Whether it rested is told by when the hand moved,
        // not by when the page got to hear of it.) Over the page's own text field, which lies on the
        // note being written in under fingers, a finger only ever slides: the words in it are the
        // field's to choose, as in any field of the device.
        let in_field = matches!(&drag, Drag::Text { id, moved: false, .. } if self.field_of(*id).is_some());
        if ptype == 1 && (self.hand_t - self.down_t < REST_MS || in_field) {
            let from = match &drag {
                Drag::Paper { x: x0, y: y0, .. } => Some((*x0, *y0)),
                Drag::Text { x: x0, y: y0, moved: false, .. } => Some((*x0, *y0)),
                Drag::Thread { x: x0, y: y0, .. } => Some((*x0, *y0)),
                Drag::MoveSel { moved: false, .. } if self.tool != Tool::Lasso => Some(self.down_xy),
                _ => None,
            };
            if let Some((x0, y0)) = from {
                if (x - x0).hypot(y - y0) <= 7.0 {
                    self.drag = drag;
                    return;
                }
                drag = Drag::Pan { x: x0, y: y0 };
            }
        }
        // a note that is not being written in is picked up and moved when it is dragged -
        // unless what is taken hold of is a card on a board: then the card goes, not the note
        if let Drag::Text { die, face, id, x: x0, y: y0, moved: false, link, .. } = &drag {
            if (x - *x0).hypot(y - *y0) > 4.0 && !self.is_editing(*id) {
                let card = link.as_ref().and_then(|name| self.card_at(*die, *face, *id, *x0, *y0, name));
                drag = match card {
                    Some((at, from)) => Drag::Card { die: *die, face: *face, id: *id, at, name: link.clone().unwrap_or_default(), from },
                    None => {
                        let (a, b) = self.paper_pos(*die, *face, *x0, *y0);
                        Drag::MoveBlock { die: *die, face: *face, id: *id, a, b, moved: false }
                    }
                };
            }
        }
        if let Drag::Card { .. } = &drag {
            host::cursor(5);
            host::frame();
        }
        // (on Android a finger that has rested on a note chooses it, and lifted where it went down leaves
        // it where it was - a finger is never quite still: it carries the note only once it has set off)
        if self.own_field() && ptype == 1 && matches!(drag, Drag::MoveSel { moved: false, .. }) && (x - self.down_xy.0).hypot(y - self.down_xy.1) <= 7.0 {
            self.drag = drag;
            return;
        }
        match &mut drag {
            Drag::None => self.hover_cursor(x, y, mods, ptype),
            Drag::Card { .. } | Drag::Pen { .. } | Drag::Map { .. } | Drag::Carry { .. } => {}
            Drag::Rotate { die, m0, x: x0, y: y0, axis, lx, ly } => {
                // turning a corner: once a side lies square again, the hand may go on the other way
                let (step_x, step_y) = ((x - *lx).abs(), (y - *ly).abs());
                *lx = x;
                *ly = y;
                if *axis != 0 {
                    let th = self.hand_turn(*die, *axis, x - *x0, y - *y0);
                    let quarter = std::f64::consts::FRAC_PI_2;
                    let near = ((th / quarter).round() * quarter - th).abs() < 0.1;
                    let across = if *axis == 1 { step_y > 2.5 * step_x + 1.0 } else { step_x > 2.5 * step_y + 1.0 };
                    if near && across {
                        let turned = if *axis == 1 { M3::rot(v3(0.0, 1.0, 0.0), th) } else { M3::rot(v3(1.0, 0.0, 0.0), th) };
                        *m0 = square(&turned.mul(m0));
                        *x0 = x;
                        *y0 = y;
                        *axis = 0;
                    }
                }
                if *axis == 0 && (x - *x0).hypot(y - *y0) >= 4.0 {
                    *axis = if (x - *x0).abs() >= (y - *y0).abs() { 1 } else { 2 };
                }
                let th = self.hand_turn(*die, *axis, x - *x0, y - *y0);
                let to = match *axis {
                    1 => M3::rot(v3(0.0, 1.0, 0.0), th).mul(m0),
                    2 => M3::rot(v3(1.0, 0.0, 0.0), th).mul(m0),
                    _ => *m0,
                };
                let now = self.frame_of(*die).m;
                self.rotate_die(*die, &to.mul(&now.t()), None);
                host::cursor(4);
            }
            Drag::Pan { x: lx, y: ly } => {
                self.pan(x - *lx, y - *ly);
                *lx = x;
                *ly = y;
            }
            Drag::Rub { .. } => {
                self.drag = drag;
                self.rub(x, y);
                return;
            }
            Drag::Ink { die, face, pts, sx, sy, t, m, pen, .. } => {
                let d = (x - *sx).hypot(y - *sy);
                // (held still at its end, a line is made straight: see `up`)
                host::wake(SNAP_MS + 30.0);
                if d >= 1.1 {
                    let (a, b) = self.paper_pos(*die, *face, x, y);
                    let dt = (self.now - *t).max(1.0);
                    // a pen gives its pressure; a mouse makes a broader line when it moves slowly
                    *pen = *pen || feels_pressure(ptype, pressure);
                    if self.nib == 1 {
                        *m = 1.0;
                    } else if *pen {
                        *m = *m * 0.45 + nib(pressure) * 0.55;
                    } else {
                        *m = *m * 0.72 + (1.34 - 0.26 * d / dt).clamp(0.5, 1.34) * 0.28;
                    }
                    // ink stays on its sheet
                    let (s0, s1, s2, s3) = sheet();
                    let q = (a.clamp(s0, s2), b.clamp(s1, s3));
                    if pts.last().map(|l| (l.0 - q.0).hypot(l.1 - q.1) > 1e-9).unwrap_or(true) {
                        pts.push((q.0, q.1, *m));
                    }
                    *sx = x;
                    *sy = y;
                    *t = self.now;
                }
            }
            Drag::Lasso { pts } => {
                if pts.last().map(|l| (x - l.0).hypot(y - l.1) >= 2.0).unwrap_or(true) {
                    pts.push((x, y));
                }
            }
            Drag::Paper { x: x0, y: y0, .. } => {
                if (x - *x0).hypot(y - *y0) > 5.0 {
                    lasso = Some(vec![(*x0, *y0), (x, y)]);
                }
            }
            Drag::Text { die, face, id, anchor, x: x0, y: y0, moved, .. } => {
                if !*moved && (x - *x0).hypot(y - *y0) > 4.0 {
                    *moved = true;
                    if !self.is_editing(*id) {
                        self.focus_block(*die, *face, *id, *anchor as usize, *anchor as usize);
                    }
                }
                if *moved {
                    let head = self.offset_at(*die, *face, *id, x, y);
                    let (s, e, back) = order(*anchor as usize, head);
                    if let Some(ed) = &mut self.edit {
                        ed.s = s;
                        ed.e = e;
                        ed.back = back;
                        ed.goal_x = None;
                    }
                    host::edit_sel(s, e, back);
                }
            }
            Drag::MoveSel { a, b, moved } => {
                let (na, nb) = self.paper_pos(self.sel.die, self.sel.face, x, y);
                if !*moved {
                    self.checkpoint(0);
                    *moved = true;
                }
                self.move_sel(na - *a, nb - *b);
                (*a, *b) = (na, nb);
                host::cursor(5);
            }
            Drag::MoveBlock { die, face, id, a, b, moved } => {
                let (na, nb) = self.paper_pos(*die, *face, x, y);
                if !*moved {
                    self.checkpoint(0);
                    *moved = true;
                }
                // ... but not off its sheet
                let (x0, y0, x1, y1) = sheet();
                if let Some((ox, oy, size)) = self.store.block(*die, *face, *id).map(|bl| (bl.x, bl.y, bl.size)) {
                    let tx = (ox + na - *a).clamp(x0 + 0.004, (x1 - size * 2.0).max(x0 + 0.004));
                    let ty = (oy + nb - *b).clamp(y0 + 0.004, (y1 - size * 1.5).max(y0 + 0.004));
                    if let Some(bl) = self.store.block_mut(*die, *face, *id) {
                        (bl.x, bl.y) = (tx, ty);
                    }
                    *a += tx - ox;
                    *b += ty - oy;
                }
                self.store.touch();
                host::cursor(5);
            }
            Drag::SizeBlock { die, face, id, moved } => {
                let (na, _) = self.paper_pos(*die, *face, x, y);
                if !*moved {
                    self.checkpoint(0);
                    *moved = true;
                }
                if let Some(bl) = self.store.block_mut(*die, *face, *id) {
                    bl.w = (na - bl.x - 12.5 * bl.size / EM).max(4.0 * bl.size);
                }
                self.store.touch();
            }
            Drag::SizeMedia { die, face, id, at, x: ix, y: iy, w0, h0, what, from_right, moved } => {
                let (pa, pb) = self.paper_pos(*die, *face, x, y);
                let Some((bx, by, bw, size, text)) = self.store.block(*die, *face, *id).map(|bl| (bl.x, bl.y, bl.w, bl.size, bl.text.clone())) else { return };
                let unit = size / EM;
                // (in a long note that is wound on, the hand is further down the note than down the window)
                let wound = match self.store.block_at(*die, *face, *id) {
                    Some(bi) => {
                        let whole = self.layout_for(*die, *face, bi, false).h;
                        self.seen(*die, *face, bi, whole).at
                    }
                    None => 0.0,
                };
                let (lx, ly) = ((pa - bx) / unit, (pb - by) / unit + wound);
                // how wide the hand asks for, and how high
                let wide = if *from_right { *ix + *w0 - lx } else { lx - *ix };
                let high = ly - *iy;
                let framed = *what == mark::FRAME;
                let (nw, nh) = if framed {
                    (wide.max(60.0), Some(high.max(40.0)))
                } else if *what == mark::AUDIO {
                    (wide.max(120.0), None)
                } else {
                    // a picture keeps its shape: the corner follows the hand along its diagonal
                    let shape = *w0 / h0.max(1e-9);
                    (((wide + high * shape) / 2.0).max(24.0), None)
                };
                // (no wider than the sheet lets the note become)
                let room = if *from_right { *ix + *w0 } else { (sheet().2 - 0.01 - bx) / unit - *ix };
                let nw = nw.min(room.max(24.0)).round();
                let Some(new) = mark::resize_media(&text, *at as usize, nw as u32, nh.map(|v| v.round() as u32)) else { return };
                if new != text {
                    if !*moved {
                        self.checkpoint(0);
                        *moved = true;
                    }
                    self.store.set_text(*die, *face, *id, &new);
                    // the note grows with what it holds
                    let need = (*ix + nw) * unit;
                    if !*from_right && need > bw {
                        if let Some(bl) = self.store.block_mut(*die, *face, *id) {
                            bl.w = need;
                        }
                        self.store.touch();
                    }
                }
                host::cursor(6);
            }
            Drag::Wind { die, face, id, b0, at0 } => {
                let (_, pb) = self.paper_pos(*die, *face, x, y);
                if let Some(bi) = self.store.block_at(*die, *face, *id) {
                    let lay = self.layout_for(*die, *face, bi, self.is_editing(*id));
                    let sn = self.seen(*die, *face, bi, lay.h);
                    let unit = self.store.dice[*die].faces[*face].blocks[bi].size / EM;
                    let (_, th) = sn.thumb(lay.h);
                    let by = (pb - *b0) / unit * (lay.h - sn.h) / (sn.h - th).max(1e-9);
                    self.wind(*die, *face, bi, by, Some(*at0));
                }
                host::cursor(3);
            }
            // (a finger or a pointer drawn along the versions shows each it comes over)
            Drag::Press(i) => {
                if matches!(self.ui.get(*i).map(|b| b.id), Some(BtnId::FilmAt(_))) {
                    let over = self.ui.iter().position(|b| matches!(b.id, BtnId::FilmAt(_)) && x >= b.x && x <= b.x + b.w && y >= b.y - 14.0 && y <= b.y + b.h + 14.0);
                    if let Some(j) = over {
                        if let BtnId::FilmAt(to) = self.ui[j].id {
                            *i = j;
                            if let Some(f) = &mut self.film {
                                f.playing = false;
                            }
                            self.film_go(to);
                        }
                    }
                }
            }
            Drag::Thread { .. } => {}
        }
        self.drag = match lasso {
            Some(pts) => Drag::Lasso { pts },
            None => drag,
        };
    }

    fn up(&mut self, id: i32, x: f64, y: f64, cancel: bool, ptype: u32) {
        if ptype == 1 {
            let had = self.gesture.is_some();
            self.ptrs.retain(|p| p.0 != id);
            if had {
                if self.ptrs.len() >= 2 {
                    self.begin_gesture();
                } else if let Some(g) = self.gesture.take() {
                    // two fingers have brought the middle of a sheet so close that the die lying
                    // there - it has come into sight under them - nearly fills the window: in they go
                    // - into that die, however large the sheet around it still is, and whatever a finger
                    // that is slower to lift does on its way off the glass
                    if g.mode == 1 && !self.diving && self.child_size() >= INTO {
                        let d = self.die_in_view();
                        let f = Self::facing(&self.frame_of(d).m).0;
                        let c = self.store.ensure_child(d, slot_of(f, 0));
                        self.dive_on();
                        self.loose = None;
                        self.snap(c, (0.0, f64::INFINITY));
                        host::frame();
                        return;
                    }
                    // closer than the whole sheet, and not turned: that was a magnifying glass, and the view stays as it is
                    // (on the die the view rested on: fingers that have gone out of it, or into
                    // the one in its middle, arrive where they went)
                    let d = self.die_in_view();
                    if g.mode != 2 && d == self.here && self.frame_of(d).k > self.fit_k() * 1.0005 {
                        self.rest_on_sheet();
                        // (of two fingers one has stayed: it slides the view from where it is)
                        if let [(_, fx, fy)] = self.ptrs[..] {
                            self.drag = Drag::Pan { x: fx, y: fy };
                        }
                        host::frame();
                        return;
                    }
                    // fingers off: the die settles on a sheet - the small one that was
                    // turned in its well, or else the one we have arrived on
                    self.loose = Some(g.die);
                    self.let_go();
                }
                return;
            }
        }
        if matches!(self.drag, Drag::Map { id: own, .. } | Drag::Carry { id: own, .. } if own != id) {
            return;
        }
        let drag = std::mem::replace(&mut self.drag, Drag::None);
        if let Drag::Carry { of, by, moved, .. } = drag {
            self.pressed = None;
            // (where the list has been wound on under the hand, what lies there now)
            let to = if moved { self.drop_at(of, x, y) } else { None };
            self.tree.to = None;
            host::cursor(0);
            if !cancel {
                match to {
                    Some((_, to)) => self.let_drop(of, to),
                    None if !moved => self.activate(by),
                    None => {}
                }
            }
            host::frame();
            return;
        }
        if let Drag::Map { t, v, on, moved, .. } = drag {
            self.pressed = None;
            if cancel {
                return;
            }
            if moved {
                // let go of on the way it slides on, and comes to rest; a finger that stood still first leaves it there
                if v.abs() > 0.08 && self.hand_t - t < 60.0 {
                    self.map_glide = Some((v.clamp(-6.0, 6.0), self.now));
                }
            } else if let Some(b) = on.filter(|b| self.ui.iter().any(|u| u.id == *b)) {
                self.activate(b);
            } else {
                // (a tap beside everything: a list that is open is closed, and that is all)
                self.lang_menu = false;
                self.more = false;
                self.levels = false;
                self.leave_list = false;
                self.versions = None;
                self.backs = None;
                self.several = None;
                if self.prompt.is_some() {
                    self.close_prompt();
                }
            }
            host::frame();
            return;
        }
        if let Drag::Rotate { die, .. } = drag {
            // let go of a spinning die and it settles: a sheet square to the window
            // ... but not before the hand has let go of Ctrl as well
            self.loose = Some(die);
            if !self.ctrl_held {
                self.let_go();
            }
            return;
        }
        if cancel {
            return;
        }
        // On Android a tap does not write in a note, nor on paper: a long press on free paper - a finger
        // that rested and is lifted where it went down - begins a note there, and a tap on a note that
        // is chosen writes in it (a finger that rests on a note chooses it, as on any phone).
        if self.own_field() && ptype == 1 && (x - self.down_xy.0).hypot(y - self.down_xy.1) <= 10.0 {
            let long = self.hand_t - self.down_t >= REST_MS;
            let (x0, y0) = self.down_xy;
            let wrote = match &drag {
                Drag::Paper { .. } if long => self.write_held(x0, y0),
                Drag::MoveSel { moved: false, .. } if !long && self.tool != Tool::Lasso => self.write_chosen(x0, y0),
                _ => false,
            };
            if wrote {
                return;
            }
        }
        match drag {
            Drag::Press(i) => {
                // (the button that was pressed, where it is now: it may have moved in the
                // list since - what comes and goes with the pointer is drawn before it)
                let inside = |b: &Btn| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h;
                let was = self.pressed.take();
                let hit = match self.ui.get(i).filter(|b| inside(b) && was.is_none_or(|p| p == b.id)) {
                    Some(b) => Some(b.id),
                    None => was.filter(|p| self.ui.iter().any(|b| b.id == *p && inside(b))),
                };
                if let Some(id) = hit {
                    self.activate(id);
                }
            }
            Drag::Ink { die, face, pts, w, t, .. } => {
                self.checkpoint(0);
                let sid = self.store.id();
                // the pen was held still before it was lifted: the line is made what it was meant
                // to be - and one that leads from a note to another is an arrow that holds on to both
                let rested = self.now - t >= SNAP_MS;
                let arrow = if rested { self.arrow_of(die, face, &pts, w) } else { None };
                let mut s = match &arrow {
                    Some((_, _, line)) => Stroke::from_points(sid, line, w),
                    None => Stroke::from_points(sid, &if rested { straighten(&pts) } else { pts }, w),
                };
                if let Some((a, b, _)) = arrow {
                    (s.a, s.b) = (a, b);
                }
                s.c = self.ink_now();
                self.store.dice[die].faces[face].strokes.push(s);
                self.store.touch();
            }
            Drag::Rub { .. } => {}
            Drag::Lasso { pts } => self.finish_lasso(pts, x, y),
            Drag::Paper { pick, .. } => {
                if self.close_to_paper(&pick, x, y) {
                } else if self.own_field() && ptype == 1 {
                    // (on Android a tap does not write: it leaves the note being written in, and lets go of what is chosen)
                    self.blur();
                    self.sel = Sel::default();
                } else {
                    self.click_paper(pick);
                }
            }
            // the pen beside a note: the caret goes to the end of what is written there
            Drag::Pen { die, face, id, .. } => {
                if self.close_to_note(die, face, id, x, y) {
                } else if let Some(n) = self.store.block(die, face, id).map(|b| b.text.len()) {
                    self.focus_block(die, face, id, n, n);
                    // (on Android the note opens in the device's own text field: the view comes to it)
                    if self.own_field() && ptype == 1 && self.is_editing(id) {
                        self.field_close(die, face, id, y);
                    }
                    host::frame();
                }
            }
            Drag::Text { die, face, id, anchor, moved, link, check, media, .. } => {
                if !moved && self.close_to_note(die, face, id, x, y) {
                } else if !moved && ptype == 1 && self.field_of(id).is_some() {
                    // (the text field over the note puts its caret where it is tapped, itself)
                } else if !moved {
                    if let Some(m) = media {
                        host::media_cmd(m.id, m.cmd, m.v);
                        host::frame();
                    } else if let Some(name) = link {
                        self.follow(&name, Some((die, face, id)));
                    } else if let Some(off) = check {
                        self.toggle_check(die, face, id, off as usize);
                    } else if self.own_field() && ptype == 1 && !self.is_editing(id) {
                        // (on Android a tap on a note that is not chosen does not write in it: it leaves the
                        // note being written in, and lets go of what is chosen)
                        self.blur();
                        self.sel = Sel::default();
                    } else {
                        // one click sets the caret; a second one at the same place takes the word
                        // there, a third all that the note says (a fourth is a first again)
                        let (was, cx, cy, t, n) = self.clicks;
                        let slack = if ptype == 0 { 6.0 } else { 24.0 };
                        let again = was == id && self.is_editing(id) && self.now - t < 450.0 && (x - cx).hypot(y - cy) <= slack;
                        let n = if again && n < 3 { n + 1 } else { 1 };
                        self.clicks = (id, x, y, self.now, n);
                        let (s, e) = match (n, self.store.block(die, face, id)) {
                            (2, Some(b)) => word_at(&b.text, anchor as usize),
                            (3, Some(b)) => (0, b.text.len()),
                            _ => (anchor as usize, anchor as usize),
                        };
                        self.focus_block(die, face, id, s, e);
                    }
                }
            }
            Drag::Thread { i, x: x0, y: y0 } => {
                if (x - x0).hypot(y - y0) < 5.0 {
                    self.follow_thread(i, x, y);
                }
            }
            // a card is let go: over another column of its board, it now belongs there
            Drag::Card { die, face, id, at, name, from } => {
                if let Some(to) = self.column_at(die, face, id, x, y, at).filter(|to| *to != from) {
                    self.board_move(&name, &from, &to);
                }
                host::frame();
            }
            _ => {}
        }
    }

    fn hover_cursor(&mut self, x: f64, y: f64, mods: u32, ptype: u32) {
        // (the pen the pointer is on stands out; the one it has left does no longer)
        let was = self.pen_hot.take();
        self.hover_cursor_at(x, y, mods, ptype);
        if self.pen_hot != was {
            host::frame();
        }
    }

    fn hover_cursor_at(&mut self, x: f64, y: f64, mods: u32, ptype: u32) {
        let was = self.hover_link.take();
        if ptype != 0 {
            return;
        }
        let over_ui = self.ui.iter().any(|b| x >= b.x && x <= b.x + b.w && y >= b.y && y <= b.y + b.h);
        let hot = if over_ui { None } else { self.thread_at(x, y).and_then(|t| self.threads.get(t.0)).map(|t| t.link) };
        if hot != self.hot {
            self.hot = hot;
            host::frame();
        }
        if over_ui || hot.is_some() {
            // (the thread of a link says where it leads, as the link does)
            // (where several notes bear the name, each has a thread of its own)
            let leads = |l: &LinkRec| match l.to {
                Some(Target::Block { id, off, .. }) if !self.index.shared_by(&l.name).is_empty() => format!("^b{id}.{off}"),
                _ => l.name.clone(),
            };
            if let Some(name) = hot.and_then(|li| self.index.links.get(li)).filter(|l| l.to.is_some()).map(leads) {
                let since = was.as_ref().filter(|w| w.0 == name).map(|w| w.1).unwrap_or(self.now);
                self.hover_link = Some((name, since));
                host::wake(480.0);
            }
            host::cursor(3);
            return;
        }
        if mods & CTRL != 0 {
            host::cursor(4);
            return;
        }
        let p = self.pick(x, y);
        if let (Some((f, a, b)), true) = (p.face, p.virt.is_empty() && !p.in_pip) {
            // the bar of a long note
            if self.bar_at(p.real, f, a, b, p.fr.k).is_some() {
                host::cursor(3);
                return;
            }
            // the pen beside a note
            if let Some(id) = self.pen_at(p.real, f, a, b, p.fr.k) {
                self.pen_hot = Some((p.real, f, id));
                host::cursor(3);
                return;
            }
        }
        if self.connect.is_some() || self.tool != Tool::Write {
            host::cursor(2);
            return;
        }
        let c = match p.face {
            Some((f, a, b)) if p.virt.is_empty() && !p.in_pip => match {
                let h = self.hit_content(p.real, f, a, b, p.fr.k);
                // a link the pointer rests on shows, after a moment, what it leads to
                if let CHit::Block { link: Some(name), .. } = &h {
                    let since = was.filter(|w| w.0 == *name).map(|w| w.1).unwrap_or(self.now);
                    self.hover_link = Some((name.clone(), since));
                    host::wake(480.0);
                }
                h
            } {
                CHit::Grip { right, .. } => {
                    if right {
                        6
                    } else {
                        5
                    }
                }
                CHit::MediaGrip { .. } => 6,
                CHit::None if self.over_mark(p.real, f, a, b) => 3,
                CHit::Block { link: Some(_), .. } | CHit::Block { check: Some(_), .. } | CHit::Block { media: Some(_), .. } => 3,
                // ink, and a note that is not being written in, can be picked up and moved
                CHit::Stroke { .. } => 5,
                CHit::Block { id, .. } if !self.is_editing(id) => 5,
                _ => 1,
            },
            Some(_) if !p.in_pip => 1,
            _ => 0,
        };
        host::cursor(c);
    }

    // ------------------------------------------------------------ touch

    fn gesture_now(&self) -> (f64, f64, f64, f64) {
        let n = self.ptrs.len().max(1) as f64;
        let (cx, cy) = (self.ptrs.iter().map(|p| p.1).sum::<f64>() / n, self.ptrs.iter().map(|p| p.2).sum::<f64>() / n);
        let (dist, ang) = if self.ptrs.len() >= 2 {
            let (a, b) = (self.ptrs[0], self.ptrs[1]);
            ((b.1 - a.1).hypot(b.2 - a.2).max(1.0), (b.2 - a.2).atan2(b.1 - a.1))
        } else {
            (1.0, 0.0)
        };
        (cx, cy, dist, ang)
    }

    /// How far a hand that has moved by (dx, dy) pixels has turned a die: dragging
    /// across half a side brings the next side to the front.
    fn hand_turn(&self, die: usize, axis: u8, dx: f64, dy: f64) -> f64 {
        let k = self.frame_of(die).k;
        let (sx, sy) = self.stretch();
        let quarter = std::f64::consts::FRAC_PI_2;
        match axis {
            1 => dx * (quarter / (0.5 * k * sx)).min(0.03),
            2 => dy * (quarter / (0.5 * k * sy)).min(0.03),
            _ => 0.0,
        }
    }

    /// A finger that rests on a note has taken hold of it: the note is chosen - with all
    /// that can be done to a chosen note - and goes where the finger goes.
    pub fn rest_check(&mut self) {
        if self.ptrs.len() != 1 || self.now - self.down_at < REST_MS {
            return;
        }
        let Drag::Text { die, face, id, x, y, moved: false, link, .. } = &self.drag else { return };
        let (die, face, id, x, y, link) = (*die, *face, *id, *x, *y, link.clone());
        if self.is_editing(id) {
            return;
        }
        // (a finger that has set off, with the page yet to hear of it, has not rested)
        if host::input_pending() {
            host::wake(40.0);
            return;
        }
        // (resting on a card of a board, the finger has taken hold of the card)
        if let Some((name, (at, from))) = link.and_then(|name| self.card_at(die, face, id, x, y, &name).map(|c| (name, c))) {
            self.drag = Drag::Card { die, face, id, at, name, from };
            host::frame();
            return;
        }
        self.blur();
        self.sel = Sel { die, face, blocks: vec![id], ..Default::default() };
        let (a, b) = self.paper_pos(die, face, x, y);
        self.drag = Drag::MoveSel { a, b, moved: false };
        host::frame();
    }

    fn begin_gesture(&mut self) {
        let (cx, cy, dist, ang) = self.gesture_now();
        let p = self.pick(cx, cy);
        let die = self.realize(&p);
        let m0 = square(&self.frame_of(die).m);
        self.anim = None;
        self.gesture = Some(Gesture { die, mode: 0, m0, x0: cx, y0: cy, dist0: dist, axis: 0, cx, cy, dist, ang, n: self.ptrs.len() });
    }

    /// Two fingers: a pinch goes in and out, moving together turns the die. Three fingers slide.
    fn do_gesture(&mut self) {
        let (cx, cy, dist, ang) = self.gesture_now();
        let Some(g) = &self.gesture else { return };
        let (die, pcx, pcy, pdist, n) = (g.die, g.cx, g.cy, g.dist, g.n);
        let (mut mode, m0, x0, y0, dist0, mut axis) = (g.mode, g.m0, g.x0, g.y0, g.dist0, g.axis);
        if n != self.ptrs.len() {
            self.begin_gesture();
            return;
        }
        if n >= 3 {
            self.pan(cx - pcx, cy - pcy);
        } else {
            if mode == 0 {
                // which is it? whatever shows first
                if (dist / dist0.max(1.0)).ln().abs() > 0.09 {
                    mode = 1;
                } else if (cx - x0).hypot(cy - y0) > 10.0 {
                    mode = 2;
                }
            }
            if mode == 1 {
                let f = dist / pdist.max(1.0);
                let d = self.die_in_view();
                let k = self.frame_of(d).k;
                let fit = self.fit_k();
                if k >= fit * 0.999 && k * f >= fit {
                    // closer than the whole sheet, it is a magnifying glass: what lies
                    // between the fingers stays between them, and goes where they go
                    // (in a narrow window, where a sheet is read a part at a time, that leaves nothing unsaved)
                    let touched = self.touched;
                    self.zoom_at(cx, cy, f);
                    self.keep(true);
                    self.normalize();
                    self.pan_by(cx - pcx, cy - pcy, true);
                    if self.narrow() {
                        self.touched = touched;
                    }
                } else {
                    // a pinch goes straight in and out, like the wheel
                    if !self.diving {
                        self.dive_on();
                    }
                    self.zoom_at(self.w / 2.0, self.h / 2.0, f);
                }
            } else if mode == 2 {
                if axis == 0 {
                    axis = if (cx - x0).abs() >= (cy - y0).abs() { 1 } else { 2 };
                }
                let th = self.hand_turn(die, axis, cx - x0, cy - y0);
                let to = if axis == 1 { M3::rot(v3(0.0, 1.0, 0.0), th).mul(&m0) } else { M3::rot(v3(1.0, 0.0, 0.0), th).mul(&m0) };
                let now = self.frame_of(die).m;
                self.rotate_die(die, &to.mul(&now.t()), None);
            }
        }
        if let Some(g) = &mut self.gesture {
            g.cx = cx;
            g.cy = cy;
            g.dist = dist;
            g.ang = ang;
            g.mode = mode;
            g.axis = axis;
        }
        host::frame();
    }

    pub fn wheel(&mut self, x: f64, y: f64, dx: f64, dy: f64, mods: u32) {
        if self.space.is_some() {
            self.space_wheel(x, y, if dy != 0.0 { dy } else { dx });
            return;
        }
        if self.map {
            self.map_glide = None;
            self.map_scroll += dy + dx;
            host::frame();
            return;
        }
        if mods & CTRL != 0 {
            // straight in and out: from this sheet into the die that lies in its
            // middle, or out to the sheet this die lies on - wherever the pointer is
            // (the dice in the middle of the sheets open for it: they show, under what is written over them)
            if !self.diving {
                self.dive_on();
            }
            let (cx, cy) = (self.w / 2.0, self.h / 2.0);
            self.zoom_at(cx, cy, (-dy.clamp(-60.0, 60.0) * 0.0125).exp());
            // it comes to rest when Ctrl is let go; a pinch on a trackpad has no key
            // to let go of and comes to rest a moment after it stops
            if !self.ctrl_held {
                self.settle = self.now + 380.0;
                host::wake(400.0);
            }
        } else if mods & ALT != 0 {
            // a magnifying glass for small print: closer to the paper under the pointer,
            // and never further away than the whole sheet
            let f = (-dy.clamp(-60.0, 60.0) * 0.0125).exp();
            let d = self.die_in_view();
            let k = self.frame_of(d).k;
            let f = f.max(self.fit_k() / k.max(1e-9));
            if (f - 1.0).abs() > 1e-9 {
                self.zoom_at(x, y, f);
                self.keep_on_sheet();
                self.normalize();
            }
        } else if mods & SHIFT != 0 && dx == 0.0 {
            self.pan(-dy, 0.0);
        } else {
            // over a long note the wheel winds the note
            let p = self.pick(x, y);
            if let (Some((f, a, b)), true) = (p.face, p.virt.is_empty()) {
                if let Some(bi) = self.long_at(p.real, f, a, b) {
                    let unit = self.store.dice[p.real].faces[f].blocks[bi].size / EM;
                    self.wind(p.real, f, bi, (if dy != 0.0 { dy } else { dx }) / (p.fr.k * unit).max(1e-9), None);
                    host::frame();
                    return;
                }
            }
            self.pan(-dx, -dy);
        }
        host::frame();
    }

    // ------------------------------------------------------------ writing

    pub fn focus_block(&mut self, d: usize, f: usize, id: u32, s: usize, e: usize) {
        if self.store.ro {
            return;
        }
        if !self.is_editing(id) {
            self.blur();
        }
        let Some(b) = self.store.block(d, f, id) else { return };
        let (s, e) = (s.min(b.text.len()), e.min(b.text.len()));
        host::edit(&b.text, s, e);
        let names = match self.edit.take() {
            Some(old) if old.id == id => old.names,
            _ => mark::scan(&b.text).heads.into_iter().map(|h| h.1).collect(),
        };
        self.edit = Some(Edit { die: d, face: f, id, s, e, back: false, goal_x: None, names });
        self.sel = Sel::default();
        self.forget_typing();
        self.caret_t = self.now;
    }

    /// Stop editing. A block that was left empty is thrown away.
    pub fn blur(&mut self) {
        let Some(ed) = self.edit.take() else { return };
        (self.suggest, self.suggest_live, self.suggest_off) = (None, None, None);
        host::blur();
        self.lower();
        self.forget_typing();
        let empty = self.store.block(ed.die, ed.face, ed.id).map(|b| b.text.trim().is_empty()).unwrap_or(false);
        if empty {
            self.store.dice[ed.die].faces[ed.face].blocks.retain(|b| b.id != ed.id);
            self.store.touch();
            return;
        }
        // (a plugin may have something to say about a note that has been left)
        host::module_event(1, ed.id);
        // a day written the way the language spoken writes it is kept the way every language reads it
        if let Some(fixed) = self.store.block(ed.die, ed.face, ed.id).and_then(|b| crate::query::days_as_kept(&b.text, host::date_order())) {
            self.checkpoint(0);
            self.store.set_text(ed.die, ed.face, ed.id, &fixed);
        }
        // headings that read differently now: the links to them follow
        let now: Vec<String> = self.store.block(ed.die, ed.face, ed.id).map(|b| mark::scan(&b.text).heads.into_iter().map(|h| h.1).collect()).unwrap_or_default();
        if now.len() == ed.names.len() {
            let mut n = 0;
            for (old, new) in ed.names.iter().zip(&now) {
                n += self.rename(old, new, Some(ed.id));
            }
            if n > 0 {
                self.toast(&i18n::fill(self.t().relinked, &n.to_string()));
            }
        }
    }

    /// A note or drawing that was called `old` is called `new` now: every link to
    /// it is rewritten - unless the old name still means something, or the new one
    /// means something else already. Returns how many links were changed.
    pub fn rename(&mut self, old: &str, new: &str, of: Option<u32>) -> usize {
        let (old, new) = (old.trim(), new.trim());
        if old.is_empty() || new.is_empty() || old.to_lowercase() == new.to_lowercase() || old.starts_with("$:/") || new.contains("]]") || new.contains('|') || new.contains('\n') {
            return 0;
        }
        self.sync_index();
        let mine = |t: Option<Target>| match (t, of) {
            (Some(Target::Block { id, .. }), Some(me)) => id == me,
            (Some(Target::Sketch { .. }), None) => true,
            _ => false,
        };
        if self.index.resolve(old).is_some() || !mine(self.index.resolve(new)) {
            return 0;
        }
        let mut changes: Vec<(usize, usize, u32, String)> = Vec::new();
        let mut n = 0;
        for (di, d) in self.store.dice.iter().enumerate() {
            for (fi, f) in d.faces.iter().enumerate() {
                for b in &f.blocks {
                    if let Some((text, k)) = mark::relink(&b.text, old, new) {
                        changes.push((di, fi, b.id, text));
                        n += k;
                    }
                }
            }
        }
        let low = old.to_lowercase();
        let inked = self.store.sketches.values().any(|s| s.links.iter().any(|l| l.trim().to_lowercase() == low));
        if changes.is_empty() && !inked {
            return 0;
        }
        self.checkpoint(0);
        for (di, fi, id, text) in changes {
            self.store.set_text(di, fi, id, &text);
        }
        for s in self.store.sketches.values_mut() {
            for l in s.links.iter_mut().filter(|l| l.trim().to_lowercase() == low) {
                *l = new.to_string();
                n += 1;
            }
        }
        self.store.touch();
        n
    }

    /// How large notes are written in this notebook as a rule, in paper units: the
    /// middle one of the sizes of all its notes. Small print and headlines as large as
    /// posters do not count. (None: nothing is written yet that could be a measure.)
    pub fn usual_size(&self) -> Option<f64> {
        let mut v: Vec<f64> = self.store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter().map(|b| b.size)).filter(|s| (0.006..=0.05).contains(s)).collect();
        v.sort_by(f64::total_cmp);
        (!v.is_empty()).then(|| v[(v.len() - 1) / 2])
    }

    /// In a narrow window a whole sheet is an overview, and a tap on small print brings
    /// it close instead of doing what a tap does. Is that so here, for something that
    /// would be read `to` pixels to a unit of paper and is seen `k` to one now? Only
    /// if it comes a good deal closer by it: a note as wide as the sheet is not read
    /// much better for a tap.
    fn comes_close(&self, k: f64, to: f64) -> bool {
        self.narrow() && self.talk.is_none() && self.space.is_none() && to >= k * CLOSER
    }

    /// Fly close to a sheet of a die that is seen squarely: the point (a, b) of its
    /// paper comes to lie at (x, y) of the window, `k` pixels to a unit of paper - or
    /// as near to there as the edge of the sheet allows.
    fn fly_close(&mut self, d: usize, f: usize, (a, b): (f64, f64), (x, y): (f64, f64), k: f64) {
        let k = k.min(MAX_K);
        let m = toward(&self.frame_of(d).m, f);
        let p = sheet_point(&m, f, a, b);
        let at = self.view(x, y);
        let mut t = -(m.mul_v(p) * k);
        t.x += at.x;
        t.y += at.y;
        let (rx, ry, up) = self.slack(k);
        t.x = t.x.clamp(-rx, rx);
        t.y = t.y.clamp(-ry, up);
        self.start_anim(d, Sim { m, k, t }, p);
        host::frame();
    }

    /// In a narrow window, seen whole: is this a place beside the sheet in view - on
    /// the paper of another die?
    fn beside_the_sheet(&mut self, p: &Pick) -> bool {
        self.narrow() && (!p.virt.is_empty() || p.real != self.die_in_view())
    }

    /// A tap on paper where writing would be small print (see `comes_close`): the
    /// view comes close to where the finger is, as close as notes are read at. Was it?
    fn close_to_paper(&mut self, p: &Pick, x: f64, y: f64) -> bool {
        let Some((f, a, b)) = p.face else { return false };
        if p.in_pip || !p.virt.is_empty() || p.real != self.die_in_view() {
            return false;
        }
        // (as close as a sheet is read in this window: it fills the window then)
        let k = self.rest_k();
        if !self.comes_close(p.fr.k, k) {
            return false;
        }
        self.blur();
        self.sel = Sel::default();
        self.fly_close(p.real, f, (a, b), (x, y), k);
        true
    }

    /// A tap on a note that is small print in this window: the view comes close to
    /// it. The note is then as wide as the window, if its letters can be read that way
    /// - or begins at the edge of the window, and is slid along. Was it?
    fn close_to_note(&mut self, d: usize, f: usize, id: u32, x: f64, y: f64) -> bool {
        let Some(bi) = self.store.block_at(d, f, id) else { return false };
        let size = self.store.dice[d].faces[f].blocks[bi].size;
        if !self.narrow() || d != self.die_in_view() {
            return false;
        }
        let fr = self.frame_of(d);
        let lay = self.layout_for(d, f, bi, self.is_editing(id));
        let bl = &self.store.dice[d].faces[f].blocks[bi];
        let wide = (lay.w * size / EM).max(6.0 * size);
        let (left, top) = (bl.x, bl.y);
        let edge = 12.0;
        // (never so far away that the sheet no longer fills the window)
        let k = ((self.w - 2.0 * edge) / wide).clamp(READ_LEAST / size, READ_PX / size).max(self.cover_k());
        if !self.comes_close(fr.k, k) {
            return false;
        }
        // (the line under the finger stays under it; the note begins where reading begins)
        let b = self.pick(x, y).face.filter(|h| h.0 == f).map(|h| h.2).unwrap_or(top);
        let free = (self.w - wide * k).max(2.0 * edge) / 2.0;
        let (a, to_x) = if self.rtl() { (left + wide, self.w - free) } else { (left, free) };
        self.blur();
        self.fly_close(d, f, (a, b), (to_x, y), k);
        true
    }

    /// On Android, a long press on free paper, lifted where it went down (`x`, `y`): a new note begins
    /// there, in the device's own text field, and the view comes to it (see `field_close`). Did it?
    fn write_held(&mut self, x: f64, y: f64) -> bool {
        let p = self.pick(x, y);
        let Some((f, a, b)) = p.face else { return false };
        if !p.virt.is_empty() || p.in_pip || self.tool != Tool::Write || self.store.ro || self.connect.is_some() {
            return false;
        }
        if !matches!(self.hit_content(p.real, f, a, b, p.fr.k), CHit::None) {
            return false;
        }
        // (the pips in the corner ask for the title of the sheet: a long press there is a tap there)
        let bb = self.mark_box(p.real, f);
        if a >= bb.0 && a <= bb.2 && b >= bb.1 && b <= bb.3 {
            return false;
        }
        self.sel = Sel::default();
        self.click_paper(p);
        if let Some((d, f, id)) = self.edit.as_ref().map(|e| (e.die, e.face, e.id)) {
            self.field_close(d, f, id, y);
        }
        host::frame();
        true
    }

    /// On Android, a tap (`x`, `y`) on a note that is chosen: it is written in, in the device's own text
    /// field, with the caret where the finger was, and the view comes to it (see `field_close`). Was it?
    fn write_chosen(&mut self, x: f64, y: f64) -> bool {
        let p = self.pick(x, y);
        let Some((f, a, b)) = p.face else { return false };
        if !p.virt.is_empty() || p.in_pip || self.tool != Tool::Write || self.connect.is_some() || p.real != self.sel.die || f != self.sel.face {
            return false;
        }
        let CHit::Block { id, off, .. } = self.hit_content(p.real, f, a, b, p.fr.k) else { return false };
        if !self.sel.blocks.contains(&id) {
            return false;
        }
        self.sel = Sel::default();
        self.focus_block(p.real, f, id, off as usize, off as usize);
        if self.is_editing(id) {
            self.field_close(p.real, f, id, y);
        }
        host::frame();
        true
    }

    /// On Android, the field that opens on a note is to be written in: the view glides to the note,
    /// so that its writing can be read comfortably and the whole width of it is in the window - closer
    /// where its letters would be too small, further away only where the note is wider than the window -
    /// and so that the line under the finger stays clear of the keyboard that comes up. A note that is
    /// read well where it is, and is in sight, stays where it is.
    fn field_close(&mut self, d: usize, f: usize, id: u32, y: f64) {
        let Some(bi) = self.store.block_at(d, f, id) else { return };
        let fr = self.frame_of(d);
        if d != self.die_in_view() || fr.m.mul_v(FN[f]).z < 0.999 || self.map || self.talk.is_some() {
            return;
        }
        let style = self.note_style(d, f, bi);
        let fc = self.face_of(style);
        let (bx, by, bw, bs) = {
            let bl = &self.store.dice[d].faces[f].blocks[bi];
            (bl.x, bl.y, bl.w, bl.size)
        };
        // (the letters as large as a style sheet makes them; the note with its frame and the grips at its sides)
        let size = bs * if fc.any { fc.k } else { 1.0 };
        let (left, wide) = (bx - 10.0 * bs / EM, bw + 22.0 * bs / EM);
        let edge = 6.0;
        let room = (self.w - 2.0 * edge).max(40.0);
        let (now_k, fit) = (fr.k, room / wide);
        // (never further away than a sheet is read at in this window - in a narrow one that is where the view comes
        // to rest - nor in letters too small to be read; as large as notes are read, and a little more, is comfortable)
        let least = (READ_LEAST / size).max(self.rest_k());
        let comfy = READ_PX * 1.2 / size;
        let readable = size * now_k >= READ_PX * 0.95;
        let k = if wide * now_k <= room {
            // (in the window: closer where its letters are small - as wide as the window at most)
            if readable { now_k } else { comfy.min(fit).max(now_k) }
        } else if wide * least <= room {
            // (wider than the window: as wide as it)
            fit
        } else if readable {
            // (wider than the window even in the least letters - a note from a desk, on a phone: it stays as large
            // as it is, and begins at the edge; a finger slides to the rest)
            now_k
        } else {
            comfy.max(least)
        };
        let k = k.max(self.rest_k()).min(MAX_K);
        // (the line under the finger: where it is, unless that is where the keyboard will lie)
        let b = self.pick(self.w / 2.0, y).face.filter(|h| h.0 == f).map(|h| h.2).unwrap_or(by);
        let to_y = y.min(self.h * 0.36);
        let aff = self.face_aff(&fr, f);
        let (x0, _) = aff.apply(left, b);
        let (x1, _) = aff.apply(left + wide, b);
        // (in sight: all of it - or, where it is wider than the window, where it begins)
        let in_sight = if wide * k <= room {
            x0 >= 0.0 && x1 <= self.w
        } else if self.rtl() {
            x1 <= self.w && x1 > self.w * 0.5
        } else {
            x0 >= 0.0 && x0 < self.w * 0.5
        };
        if (k / now_k - 1.0).abs() < 1e-3 && in_sight && (y - to_y).abs() < 2.0 {
            return;
        }
        // (the note is in the middle of the window, or begins at its edge where it is as wide as the window)
        let free = ((self.w - wide * k) / 2.0).max(edge);
        let (a, to_x) = if self.rtl() { (left + wide, self.w - free) } else { (left, free) };
        // (a narrow window shows a part of a sheet, and to come close to a note in order to write in it leaves
        // nothing unsaved - as sliding there does not; what is written does)
        let was = self.touched;
        self.fly_close(d, f, (a, b), (to_x, to_y), k);
        if self.narrow() {
            self.touched = was;
        }
    }

    fn click_paper(&mut self, p: Pick) {
        self.blur();
        self.sel = Sel::default();
        let Some((f, a, b)) = p.face else { return };
        if p.in_pip || self.tool != Tool::Write || self.store.ro {
            return;
        }
        // (in a narrow window the sheet does not fill the window, and the paper around
        // it is that of the die it lies on: a slip of the finger does not write there)
        if self.beside_the_sheet(&p) {
            return;
        }
        let die = self.realize(&p);
        // as large as it looks right now: zoom in to write small
        let mut size = (17.0 / p.fr.k).clamp(1e-10, 0.09);
        // (a sheet seen whole is as large as the window happens to be, and that is no
        // measure for writing: there a note is as large as the notes around it - what
        // is written at one desk is not larger than what is written at another)
        // (and where a narrow window shows a sheet as it is read, the letters of a new note
        // are those of the notebook)
        let read = self.narrow() && (p.fr.k / self.rest_k() - 1.0).abs() < 0.02;
        if read || (p.fr.k / self.fit_k() - 1.0).abs() < 0.02 {
            // (at a desk about as large is as good; twice as large or half as large was meant)
            if let Some(usual) = self.usual_size().filter(|u| (*u >= size * 0.5 && *u <= size * 2.0) && (read || !(*u >= size / 1.3 && *u <= size * 1.3))) {
                size = usual;
            }
        }
        let rtl = self.rtl();
        // anywhere on the sheet, as wide as it is in this window: the note begins
        // where the click was, and is as wide as the paper beyond it allows
        let (s0, _, s2, _) = sheet();
        let (mut lo, mut hi) = (s0 + 0.02, s2 - 0.02);
        // (a narrow window shows a part of the sheet: the note ends where the window does)
        if self.narrow() && p.fr.k > self.fit_k() * 1.0005 {
            let aff = self.face_aff(&p.fr, f);
            let inv = aff.inv();
            let (l, r) = (inv.apply(10.0, self.h / 2.0).0, inv.apply(self.w - 10.0, self.h / 2.0).0);
            if l.is_finite() && r.is_finite() && (r - l).abs() > 4.0 * size {
                (lo, hi) = (lo.max(l.min(r)), hi.min(l.max(r)));
            }
        }
        let mut w = (28.0 * size).min(if rtl { a - lo } else { hi - a });
        let mut x = if rtl { a - w } else { a };
        if w < 9.0 * size {
            w = (9.0 * size).min(hi - lo);
            x = if rtl { lo } else { (hi - w).max(lo) };
        }
        self.checkpoint(0);
        let id = self.store.add_block(die, f, x, b - size * 0.71, w, size, "");
        self.focus_block(die, f, id, 0, 0);
    }

    /// The text field of the host has changed.
    pub fn editor_input(&mut self, text: &str, s: usize, e: usize, back: bool) {
        self.caret_t = self.now;
        if let Some(p) = &mut self.prompt {
            let text = text.replace('\n', " ");
            // (other words are asked for: what the arrows had chosen is no longer among them)
            if text != p.text {
                p.pick = None;
            }
            p.text = text;
            p.s = s.min(p.text.len());
            p.e = e.min(p.text.len());
            host::frame();
            return;
        }
        let Some(ed) = self.edit.clone() else { return };
        if self.store.block(ed.die, ed.face, ed.id).map(|b| b.text != text).unwrap_or(false) {
            self.checkpoint(0x1_0000_0000 | ed.id as u64);
            self.store.set_text(ed.die, ed.face, ed.id, text);
        }
        if let Some(ed) = &mut self.edit {
            ed.s = s.min(text.len());
            ed.e = e.min(text.len());
            ed.back = back;
            ed.goal_x = None;
        }
        self.sync_index();
        self.suggest_wake();
        self.caret_into_view();
        host::frame();
    }

    // ------------------------------------------------------------ names offered while a link is written

    /// The link or transclusion that is being written, if the caret stands in one that
    /// is not closed yet: the note, where the name begins in its text, and what stands
    /// there so far. (Not in code: there two brackets are two brackets.)
    fn link_being_written(&self) -> Option<(u32, usize, String)> {
        let ed = self.edit.as_ref().filter(|e| e.s == e.e)?;
        let text = &self.store.block(ed.die, ed.face, ed.id)?.text;
        let at = ed.s.min(text.len());
        if !text.is_char_boundary(at) {
            return None;
        }
        let ls = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let line = &text[ls..at];
        let i = line.rfind("[[")?;
        let said = &line[i + 2..];
        if said.contains([']', '[', '|']) || said.starts_with(' ') || said.chars().count() > 60 {
            return None;
        }
        if line[..i].matches('`').count() % 2 == 1 || text[..ls].lines().filter(|l| l.trim_start().starts_with("```")).count() % 2 == 1 {
            return None;
        }
        Some((ed.id, ls + i + 2, said.to_string()))
    }

    /// What there is to link to that goes with `said`: the names that begin with it,
    /// then those in which a word begins with it, then those that hold it anywhere -
    /// each once, the short before the long. Before anything is said: the notes by
    /// their names (not every heading in them) - those last gone to, then those of
    /// this sheet, then the others. The note that is written in is not offered to
    /// itself, and the files of the program only when they are asked for: by a name
    /// that begins with `$`.
    fn names_like(&mut self, said: &str, id: u32) -> Vec<(String, String)> {
        let low = said.trim().to_lowercase();
        // (of a file, what is looked at is its path: `$:/act` finds `$:/src/act.rs`)
        let path = low.strip_prefix('$').map(|p| p.trim_start_matches([':', '/']).to_string());
        let here = self.edit.as_ref().map(|e| (e.die, e.face));
        let mut first: std::collections::HashMap<u32, u32> = std::collections::HashMap::new();
        if low.is_empty() {
            for (_, to) in &self.index.titles {
                if let Target::Block { id: b, off, .. } = to {
                    let e = first.entry(*b).or_insert(*off);
                    *e = (*e).min(*off);
                }
            }
        }
        let mut seen: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut found: Vec<(usize, usize, String, Target)> = Vec::new();
        for (name, to) in &self.index.titles {
            if matches!(to, Target::Block { id: b, .. } if *b == id) {
                continue;
            }
            let source = matches!(to, Target::Source(_));
            if source && path.is_none() {
                continue;
            }
            let n = name.to_lowercase();
            let (rank, len) = if low.is_empty() {
                let near = |die: &usize, face: &usize| if here == Some((*die, *face)) { 1000 } else { 2000 };
                let rank = match to {
                    Target::Block { die, face, id: b, off } => {
                        if first.get(b) != Some(off) {
                            continue;
                        }
                        self.store.recent.iter().position(|r| r == b).unwrap_or_else(|| near(die, face))
                    }
                    Target::Sketch { die, face, .. } => near(die, face),
                    Target::Source(_) | Target::Face { .. } => continue,
                };
                (rank, 0)
            } else {
                let (m, low) = match &path {
                    Some(p) if source => (n.trim_start_matches("$:/"), p.as_str()),
                    _ => (n.as_str(), low.as_str()),
                };
                let rank = if m.starts_with(low) {
                    0
                } else if m.split(|c: char| !c.is_alphanumeric()).any(|w| !w.is_empty() && w.starts_with(low)) {
                    1
                } else if m.contains(low) {
                    2
                } else {
                    continue;
                };
                (rank + if source { 3 } else { 0 }, name.chars().count())
            };
            // (of the notes that bear one name a few - and all, when it is that very name)
            let all = n == low;
            let times = seen.entry(n).or_insert(0);
            *times += 1;
            if all || *times <= SAME_NAME {
                found.push((rank, len, name.clone(), *to));
            }
        }
        found.sort_by(|a, b| (a.0, a.1, a.2.to_lowercase()).cmp(&(b.0, b.1, b.2.to_lowercase())));
        // (after `@`, the other notebooks of the folder alone: see `books_like`)
        if said.trim_start().starts_with('@') {
            return self.books_like(said.trim_start()[1..].trim_start());
        }
        let mut out: Vec<(String, String)> = found
            .into_iter()
            .take(8)
            .map(|(_, _, name, to)| match (self.index.shared_by(&name).is_empty(), to) {
                (false, Target::Block { id, .. }) => (format!("^b{id}|{name}"), format!("{name} · {}", self.whereabouts(&to))),
                (false, Target::Sketch { g, .. }) => (format!("^s{g}|{name}"), format!("{name} · {}", self.whereabouts(&to))),
                _ => (name.clone(), name),
            })
            .collect();
        // (and where there is room after the notes of this notebook: the other notebooks whose names go with
        // what is written, and then the notes of other notebooks whose names do)
        if !low.is_empty() && out.len() < 8 {
            let more = self.books_like(said.trim());
            out.extend(more.into_iter().take(8 - out.len()));
        }
        if low.chars().count() >= 2 && out.len() < 8 && !said.contains('/') {
            let more = self.notes_elsewhere(&low);
            out.extend(more.into_iter().take(8 - out.len()));
        }
        out
    }

    /// How well a name goes with what is written: it begins with it, a word of it does, or it holds it.
    fn goes_with(name: &str, low: &str) -> Option<u8> {
        let n = name.to_lowercase();
        if low.is_empty() || n.starts_with(low) {
            Some(0)
        } else if n.split(|c: char| !c.is_alphanumeric()).any(|w| !w.is_empty() && w.starts_with(low)) {
            Some(1)
        } else if n.contains(low) {
            Some(2)
        } else {
            None
        }
    }

    /// The notes of the other notebooks of the folder whose names go with what is written. What the notes of a
    /// notebook are called is asked of the launcher or the app the first time it is needed: they are offered
    /// once it is known.
    fn notes_elsewhere(&mut self, low: &str) -> Vec<(String, String)> {
        if !self.library.here {
            return Vec::new();
        }
        let others: Vec<(String, String)> = self.library.books.iter().filter(|b| !b.id.is_empty() && b.id != self.store.book && b.id != self.library.me).map(|b| (b.id.clone(), b.title.clone())).collect();
        let mut found: Vec<(u8, usize, String, String)> = Vec::new();
        for (id, title) in others {
            match self.library.names.get(&id) {
                Some(notes) => {
                    for (n, name) in notes {
                        if let Some(r) = Self::goes_with(name, low) {
                            found.push((r, name.chars().count(), format!("@{id}/^b{n}|{name}"), format!("{name} · ⧉ {title}")));
                        }
                    }
                }
                None => {
                    if self.library.asked.insert(id.clone()) {
                        host::library(2, &id);
                    }
                }
            }
        }
        found.sort();
        found.into_iter().take(8).map(|(_, _, w, shown)| (w, shown)).collect()
    }

    /// The other notebooks of the folder whose names go with `said` - or, once `said` is a notebook's name for links
    /// and a stroke (`k3f9…/`), the notes of that notebook whose names go with what follows. A notebook is written by
    /// its name for links and shown by what it is called; one that has no name for links yet is given one when it is
    /// chosen (`@+` and its file).
    fn books_like(&mut self, said: &str) -> Vec<(String, String)> {
        let lib = &self.library;
        if !lib.here {
            return Vec::new();
        }
        let rank = |name: &str, low: &str| -> Option<u8> { Self::goes_with(name, low) };
        // (before the stroke stands a notebook: its name for links - or what it is called, as it was typed or chosen)
        let named = said.split_once('/').and_then(|(book, rest)| {
            let book = book.trim();
            if lib.books.iter().any(|b| b.id == book) && mark::valid_book(book) {
                return Some((book.to_string(), rest.to_string()));
            }
            let low = book.to_lowercase();
            let mut same = lib.books.iter().filter(|b| !b.id.is_empty() && (b.title.to_lowercase() == low || b.file.to_lowercase() == low));
            match (same.next(), same.next()) {
                (Some(b), None) => Some((b.id.clone(), rest.to_string())),
                _ => None,
            }
        });
        if let Some((id, rest)) = named.as_ref().map(|(a, b)| (a.as_str(), b.as_str())) {
            let Some(notes) = lib.names.get(id) else {
                if !self.library.asked.contains(id) {
                    self.library.asked.insert(id.to_string());
                    host::library(2, id);
                }
                return Vec::new();
            };
            let title = lib.title_of(id).unwrap_or(id).to_string();
            let low = rest.trim().to_lowercase();
            let mut found: Vec<(u8, usize, String, u32)> = notes.iter().filter_map(|(n, name)| rank(name, &low).map(|r| (r, name.chars().count(), name.clone(), *n))).collect();
            found.sort();
            return found.into_iter().take(8).map(|(_, _, name, n)| (format!("@{id}/^b{n}|{name}"), format!("{name} · ⧉ {title}"))).collect();
        }
        let low = said.trim().to_lowercase();
        let mut found: Vec<(u8, String, String)> = lib
            .books
            .iter()
            .filter(|b| b.id.is_empty() || (b.id != self.store.book && b.id != lib.me))
            .filter_map(|b| rank(&b.title, &low).or_else(|| rank(&b.file, &low).map(|r| r + 3)).map(|r| (r, b.title.clone(), if b.id.is_empty() { format!("+{}", b.file) } else { b.id.clone() })))
            .collect();
        found.sort_by(|a, b| (a.0, a.1.to_lowercase()).cmp(&(b.0, b.1.to_lowercase())));
        found.into_iter().take(8).map(|(_, title, id)| (format!("@{id}|{}", title.replace(['|', ']', '['], " ")), format!("⧉ {title}"))).collect()
    }

    /// A notebook that has just been given a name for links is linked to where it was chosen - if the note is
    /// still being written in there, and what was typed after the `[[` still stands before the caret.
    pub fn write_link_to_book(&mut self, note: u32, start: usize, said: &str, id: &str) {
        let Some(ed) = self.edit.clone().filter(|e| e.id == note) else { return };
        let Some(text) = self.store.block(ed.die, ed.face, ed.id).map(|b| b.text.clone()) else { return };
        let at = ed.s.min(text.len());
        if start > at || !text.is_char_boundary(start) || !text.is_char_boundary(at) || text[start..at] != *said {
            return;
        }
        let title = self.library.books.iter().find(|b| b.id == id).map(|b| b.title.replace(['|', ']', '['], " ")).unwrap_or_default();
        self.suggest = Some(Suggest { id: note, start, prefix: said.to_string(), items: vec![(format!("@{id}|{title}"), title)], pick: 0 });
        self.suggest_accept(0);
    }

    /// What the host has told may change what is offered for the link being written: it is asked anew.
    pub fn suggest_live_again(&mut self) {
        if let Some(sg) = &mut self.suggest {
            sg.prefix.push('\u{0}');
        }
        if self.suggest.is_none() && self.suggest_live.is_none() {
            self.suggest_live = self.link_being_written().map(|c| (c.0, c.1));
        }
        self.suggest_update();
    }

    /// Something was typed: if that was in a link, names are offered for it from now on.
    fn suggest_wake(&mut self) {
        self.suggest_live = self.link_being_written().map(|c| (c.0, c.1));
        self.suggest_update();
    }

    /// Bring what is offered in line with what is written.
    pub fn suggest_update(&mut self) {
        let Some((id, start, said)) = self.link_being_written() else {
            self.suggest = None;
            self.suggest_live = None;
            self.suggest_off = None;
            return;
        };
        if self.suggest_live != Some((id, start)) {
            self.suggest_live = None;
        }
        if self.suggest_live.is_none() || self.suggest_off == Some((id, start)) {
            self.suggest = None;
            return;
        }
        // (asked once for what stands there, not with every frame)
        if self.suggest.as_ref().is_some_and(|s| s.id == id && s.start == start && s.prefix == said) {
            return;
        }
        let items = self.names_like(&said, id);
        if items.is_empty() {
            self.suggest = None;
            return;
        }
        let pick = match &self.suggest {
            Some(s) if s.id == id && s.start == start && s.prefix == said => s.pick.min(items.len() - 1),
            _ => 0,
        };
        self.suggest = Some(Suggest { id, start, prefix: said, items, pick });
    }

    /// Write out one of the names that are offered: the name, and the brackets that close it.
    pub fn suggest_accept(&mut self, i: usize) {
        let Some(sg) = self.suggest.take() else { return };
        let (Some((name, _)), Some(ed)) = (sg.items.get(i), self.edit.clone()) else { return };
        if let Some(file) = name.strip_prefix("@+") {
            let file = file.split('|').next().unwrap_or("").to_string();
            self.library.naming = Some((file.clone(), sg.id, sg.start, sg.prefix.clone()));
            self.suggest_live = None;
            host::library(3, &file);
            host::frame();
            return;
        }
        let Some(text) = self.store.block(ed.die, ed.face, ed.id).map(|b| b.text.clone()) else { return };
        let at = ed.s.min(text.len());
        if ed.id != sg.id || sg.start > at || !text.is_char_boundary(sg.start) {
            return;
        }
        // (what stood there of a name goes, up to the brackets that close it: they are taken,
        // not doubled - and a link that says something else than its name, `[[name|words]]`,
        // goes on saying it)
        let rest = &text[at..];
        let line = &rest[..rest.find('\n').unwrap_or(rest.len())];
        let close = line.find("]]").filter(|&c| !line[..c].contains('['));
        let (close_with, after) = match close {
            Some(c) => match line[..c].find('|') {
                Some(bar) => ("", &rest[bar..]),
                None => ("]]", &rest[c + 2..]),
            },
            None => ("]]", rest),
        };
        let name = if close_with.is_empty() { name.split('|').next().unwrap_or(name) } else { name.as_str() };
        let t = format!("{}{}{}{}", &text[..sg.start], name, close_with, after);
        let c = sg.start + name.len() + close_with.len();
        self.set_edit_text(&t, c, c);
        self.suggest = None;
        self.suggest_live = None;
        host::frame();
    }

    /// The caret or selection in the text field of the host has moved.
    pub fn editor_sel(&mut self, s: usize, e: usize, back: bool) {
        self.caret_t = self.now;
        if let Some(p) = &mut self.prompt {
            p.s = s.min(p.text.len());
            p.e = e.min(p.text.len());
        } else if let Some(ed) = &mut self.edit {
            let head = if back { s } else { e };
            if head != ed.head() {
                ed.goal_x = None;
            }
            ed.s = s;
            ed.e = e;
            ed.back = back;
            self.suggest_update();
            self.caret_into_view();
        }
        host::frame();
    }

    /// Replace the text of the block being edited, from our side.
    fn set_edit_text(&mut self, text: &str, s: usize, e: usize) {
        let Some(ed) = self.edit.clone() else { return };
        self.checkpoint(0);
        self.store.set_text(ed.die, ed.face, ed.id, text);
        if let Some(ed) = &mut self.edit {
            ed.s = s;
            ed.e = e;
            ed.back = false;
            ed.goal_x = None;
        }
        host::edit(text, s, e);
        self.sync_index();
        self.suggest_wake();
    }

    /// Slide the view when the caret is about to leave the window.
    pub(crate) fn caret_into_view(&mut self) {
        // (on Android the view may be on its way to the note that has just been opened: the caret is
        // brought into view where the view comes to rest - see `step_anim`)
        if self.own_field() && self.anim.is_some() {
            self.caret_owed = true;
            return;
        }
        let Some(ed) = self.edit.clone() else { return };
        let Some(bi) = self.store.block_at(ed.die, ed.face, ed.id) else { return };
        let fr = self.frame_of(ed.die);
        if fr.m.mul_v(FN[ed.face]).z <= 0.05 {
            return;
        }
        let lay = self.layout_for(ed.die, ed.face, bi, true);
        // (where the caret is: in the page's text field, where that shows the note - or in the note's own lines)
        let (cx, top, high) = match self.field_lu() {
            Some((_, cx, ct, cb, ..)) => (cx, ct, cb - ct),
            None => {
                let head = ed.head() as u32;
                let li = mark::line_of(&lay, head);
                let Some(line) = lay.lines.get(li) else { return };
                self.type_of(ed.die, ed.face, bi);
                let meas = &mut self.meas;
                let cx = mark::caret_x(&lay, li, head, &mut |b, p, s| meas.raw(b, p, s));
                self.type_off();
                (cx, line.top, line.h)
            }
        };
        // (in a long note, the note is wound on first)
        self.show_part(ed.die, ed.face, bi, lay.h, top, high);
        let sn = self.seen(ed.die, ed.face, bi, lay.h);
        let b = &self.store.dice[ed.die].faces[ed.face].blocks[bi];
        let unit = b.size / EM;
        let (x, y) = self.face_aff(&fr, ed.face).apply(b.x + cx * unit, b.y + sn.y(top + high * 0.5) * unit);
        let (mut dx, mut dy) = (0.0, 0.0);
        if x < 30.0 {
            dx = 60.0 - x;
        } else if x > self.w - 30.0 {
            dx = self.w - 60.0 - x;
        }
        if y < 30.0 {
            dy = 60.0 - y;
        } else if y > self.h - 90.0 {
            dy = self.h - 120.0 - y;
        }
        if (dx != 0.0 || dy != 0.0) && dx.abs() < self.w * 2.0 && dy.abs() < self.h * 2.0 {
            self.pan(dx, dy);
        }
    }

    fn caret_vertical(&mut self, dir: i32, shift: bool) -> bool {
        let Some(ed) = self.edit.clone() else { return false };
        let Some(bi) = self.store.block_at(ed.die, ed.face, ed.id) else { return false };
        let lay = self.layout_for(ed.die, ed.face, bi, true);
        let len = self.store.dice[ed.die].faces[ed.face].blocks[bi].text.len();
        let head = ed.head() as u32;
        let li = mark::line_of(&lay, head);
        self.type_of(ed.die, ed.face, bi);
        let meas = &mut self.meas;
        let x = ed.goal_x.unwrap_or_else(|| mark::caret_x(&lay, li, head, &mut |b, p, s| meas.raw(b, p, s)));
        let nl = li as i32 + dir;
        let to = if nl < 0 {
            0
        } else if nl as usize >= lay.lines.len() {
            len
        } else {
            let l = &lay.lines[nl as usize];
            mark::hit(&lay, x, l.top + l.h * 0.5, &mut |b, p, s| meas.raw(b, p, s)).0 as usize
        };
        self.type_off();
        let (s, e, back) = if shift { order(ed.anchor(), to) } else { (to, to, false) };
        if let Some(ed) = &mut self.edit {
            ed.s = s;
            ed.e = e;
            ed.back = back;
            ed.goal_x = Some(x);
        }
        host::edit_sel(s, e, back);
        self.caret_into_view();
        true
    }

    /// Enter inside a list continues the list; on an empty item it ends it.
    fn enter(&mut self) -> bool {
        let Some(ed) = self.edit.clone() else { return false };
        if ed.s != ed.e {
            return false;
        }
        let Some(text) = self.store.block(ed.die, ed.face, ed.id).map(|b| b.text.clone()) else { return false };
        let at = ed.s.min(text.len());
        let ls = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let le = text[at..].find('\n').map(|i| at + i).unwrap_or(text.len());
        let line = &text[ls..le];
        let cls = mark::classify(line, false);
        let task = matches!(cls.kind, LineKind::Task(_));
        if !matches!(cls.kind, LineKind::Bullet | LineKind::Task(_) | LineKind::Ordered) {
            return false;
        }
        let body = ls + cls.ind + cls.mark + if task { 4 } else { 0 };
        if at < body.min(le) {
            return false;
        }
        if text[body.min(le)..le].trim().is_empty() {
            let t = format!("{}{}", &text[..ls], &text[le..]);
            self.set_edit_text(&t, ls, ls);
            return true;
        }
        let mut lead = line[..cls.ind].to_string();
        match cls.kind {
            LineKind::Ordered => {
                let digits: String = line[cls.ind..].chars().take_while(|c| c.is_ascii_digit()).collect();
                let n: u32 = digits.parse().unwrap_or(0);
                lead.push_str(&format!("{}{} ", n + 1, &line[cls.ind + digits.len()..cls.ind + digits.len() + 1]));
            }
            _ => {
                lead.push_str(&line[cls.ind..cls.ind + cls.mark]);
                if task {
                    lead.push_str("[ ] ");
                }
            }
        }
        let t = format!("{}\n{}{}", &text[..at], lead, &text[at..]);
        let c = at + 1 + lead.len();
        self.set_edit_text(&t, c, c);
        true
    }

    /// Tab moves a line of an outline in, Shift+Tab out.
    fn tab(&mut self, out: bool) {
        let Some(ed) = self.edit.clone() else { return };
        let Some(text) = self.store.block(ed.die, ed.face, ed.id).map(|b| b.text.clone()) else { return };
        let at = ed.s.min(text.len());
        let ls = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if out {
            let n = text[ls..].bytes().take(2).take_while(|&c| c == b' ').count();
            if n > 0 {
                let t = format!("{}{}", &text[..ls], &text[ls + n..]);
                let fix = |o: usize| if o >= ls + n { o - n } else { ls.min(o) };
                self.set_edit_text(&t, fix(ed.s), fix(ed.e));
            }
        } else {
            let t = format!("{}  {}", &text[..ls], &text[ls..]);
            self.set_edit_text(&t, ed.s + 2, ed.e + 2);
        }
    }

    /// A box ticked among the words kept beside the picture (see `mirror`).
    pub fn mirror_box(&mut self, id: u32, at: usize) {
        if self.store.ro {
            return;
        }
        if let Some((d, f)) = self.store.find_block(id) {
            self.toggle_check(d, f, id, at);
        }
    }

    fn toggle_check(&mut self, d: usize, f: usize, id: u32, off: usize) {
        let Some(mut t) = self.store.block(d, f, id).map(|b| b.text.clone()) else { return };
        // (in the head of a table: its rows are put in the order of that column)
        let ls = t[..off.min(t.len())].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if t[ls..].trim_start().starts_with('|') {
            if let Some(sorted) = mark::sort_table(&t, off) {
                self.checkpoint(0);
                self.store.set_text(d, f, id, &sorted);
            }
            return;
        }
        let Some(cur) = t.get(off..off + 3) else { return };
        if cur == "[ ]" {
            // a task that comes round again is not done for good: it moves on to its next day
            let le = t[off..].find('\n').map(|i| off + i).unwrap_or(t.len());
            if let Some((at, day, Some(every), _)) = crate::query::dated(&t[off..le]) {
                let today = self.facts.borrow().today;
                let mut next = crate::query::next_from(day, every, today + 1);
                if next == day {
                    next = crate::query::step(day, every, 1);
                }
                let name = crate::query::day_name(next);
                self.checkpoint(0);
                t.replace_range(off + at..off + at + 10, &name);
                self.store.set_text(d, f, id, &t);
                self.toast(&format!("↻ {}", host::date(&name)));
                return;
            }
        }
        let new = if cur == "[ ]" { "[x]" } else { "[ ]" };
        self.checkpoint(0);
        t.replace_range(off..off + 3, new);
        self.store.set_text(d, f, id, &t);
    }

    // ------------------------------------------------------------ keys

    /// A key came up.
    pub fn key_up(&mut self, key: &str) {
        if key == "Control" || key == "Meta" {
            self.ctrl_held = false;
            self.let_go();
        }
    }

    pub fn key(&mut self, key: &str, mods: u32) -> bool {
        if key == "Control" || key == "Meta" {
            self.ctrl_held = true;
            return false;
        }
        let (shift, ctrl, alt) = (mods & SHIFT != 0, mods & CTRL != 0, mods & ALT != 0);
        self.caret_t = self.now;
        host::frame();
        let low = key.to_lowercase();
        // (Esc: what is carried is put back, or the menu is closed - and no more than that)
        if key == "Escape" && (matches!(self.drag, Drag::Carry { .. }) || self.menu.is_some()) {
            if matches!(self.drag, Drag::Carry { .. }) {
                self.drag = Drag::None;
            }
            (self.menu, self.tree.to, self.pressed) = (None, None, None);
            host::frame();
            return true;
        }
        if self.space.is_some() && self.prompt.is_none() && !ctrl && !alt && self.space_key(&low, shift) {
            return true;
        }
        if ctrl && !alt {
            match low.as_str() {
                "s" => {
                    self.activate(BtnId::Save);
                    return true;
                }
                "p" => {
                    self.activate(BtnId::Print);
                    return true;
                }
                "z" => {
                    if shift {
                        self.redo()
                    } else {
                        self.undo()
                    }
                    return true;
                }
                "y" => {
                    self.redo();
                    return true;
                }
                "o" | "f" => {
                    self.open_prompt(PromptKind::Find, "");
                    return true;
                }
                "0" => {
                    self.fit();
                    return true;
                }
                _ => {}
            }
        }
        if alt && key == "ArrowLeft" {
            self.back();
            return true;
        }
        if alt && !ctrl {
            // the tools, even in the middle of writing
            let tool = match low.as_str() {
                "w" => Some(Tool::Write),
                "d" => Some(Tool::Draw),
                "l" => Some(Tool::Lasso),
                _ => None,
            };
            if let Some(t) = tool {
                self.close_prompt();
                self.activate(BtnId::Tool(t));
                return true;
            }
        }
        if self.prompt.is_some() {
            // the arrows go through what the search offers, round and round
            if matches!(key, "ArrowDown" | "ArrowUp") && !ctrl && !alt && self.prompt.as_ref().is_some_and(|p| matches!(p.kind, PromptKind::Find | PromptKind::Send)) {
                let (total, pick) = if self.prompt.as_ref().is_some_and(|p| p.kind == PromptKind::Send) {
                    let (res, pick) = self.send_offer();
                    (res.len(), pick)
                } else {
                    let (res, make, pick) = self.find_offer();
                    (res.len() + make as usize, pick)
                };
                if total > 0 {
                    let next = match (pick, key) {
                        (None, "ArrowDown") => 0,
                        (None, _) => total - 1,
                        (Some(i), "ArrowDown") => (i + 1) % total,
                        (Some(i), _) => (i + total - 1) % total,
                    };
                    if let Some(p) = &mut self.prompt {
                        p.pick = Some(next);
                    }
                }
                return true;
            }
            // (a sheet has two fields, one above the other: its title, and its tags)
            if let (false, "Tab" | "ArrowDown" | "ArrowUp", Some(Prompt { kind: PromptKind::SheetName(..) | PromptKind::SheetTags(..), .. })) = (ctrl || alt, key, &self.prompt) {
                self.other_field();
                return true;
            }
            return match key {
                "Enter" => {
                    self.accept_prompt();
                    true
                }
                "Escape" => {
                    self.close_prompt();
                    true
                }
                _ => false,
            };
        }
        if self.review.is_some() {
            let shown = self.review.as_ref().is_some_and(|r| r.shown);
            match key {
                "Escape" => {
                    self.card_quiet();
                    self.review = None;
                }
                " " | "Enter" => self.grade(if shown { 3 } else { 0 }),
                "1" | "2" | "3" | "4" if shown => self.grade(key.as_bytes()[0] - b'0'),
                _ => {}
            }
            return true;
        }
        if key == "Escape" && (self.connect.is_some() || self.lang_menu || self.map || self.backs.is_some() || self.more || self.levels || self.leave_list || self.versions.is_some()) {
            self.more = false;
            self.levels = false;
            self.leave_list = false;
            self.versions = None;
            self.backs = None;
            self.connect = None;
            self.lang_menu = false;
            self.map = false;
            return true;
        }
        // several notes bear the name of the link that was followed: the arrows go through
        // them, Enter goes to one, Esc - or anything else - sends them away
        if let Some(sv) = self.several.as_mut() {
            let n = self.index.shared_by(&sv.name).len();
            match key {
                "ArrowDown" | "ArrowUp" if n > 0 => {
                    sv.pick = (sv.pick + if key == "ArrowDown" { 1 } else { n - 1 }) % n;
                    return true;
                }
                "Enter" | " " if n > 0 => {
                    let i = sv.pick;
                    self.several_go(i);
                    return true;
                }
                "Shift" | "Control" | "Alt" | "Meta" => {}
                _ => {
                    self.several = None;
                    if key == "Escape" {
                        return true;
                    }
                }
            }
        }
        if self.edit.is_some() {
            // names are offered for the link that is being written: the arrows go through
            // them, Enter or Tab writes one out, Esc sends them away (and only them)
            self.suggest_update();
            if let Some(sg) = self.suggest.as_mut().filter(|_| !ctrl && !alt) {
                let n = sg.items.len();
                match key {
                    "ArrowDown" | "ArrowUp" => {
                        sg.pick = (sg.pick + if key == "ArrowDown" { 1 } else { n - 1 }) % n;
                        return true;
                    }
                    "Enter" | "Tab" if !shift => {
                        let i = sg.pick;
                        self.suggest_accept(i);
                        return true;
                    }
                    "Escape" => {
                        self.suggest_off = Some((sg.id, sg.start));
                        self.suggest = None;
                        return true;
                    }
                    _ => {}
                }
            }
            return match key {
                "Escape" => {
                    self.blur();
                    true
                }
                "ArrowUp" if !ctrl && !alt => self.caret_vertical(-1, shift),
                "ArrowDown" if !ctrl && !alt => self.caret_vertical(1, shift),
                "Enter" if ctrl => {
                    self.follow_at_caret();
                    true
                }
                "Enter" if !shift && !alt => self.enter(),
                "Tab" => {
                    self.tab(shift);
                    true
                }
                _ if ctrl && low == "b" => {
                    self.op(Op::Bold);
                    true
                }
                _ if ctrl && low == "i" => {
                    self.op(Op::Ital);
                    true
                }
                _ if ctrl && low == "k" => {
                    self.op(Op::Link);
                    true
                }
                _ => false,
            };
        }
        if self.talk.is_some() && !ctrl && !alt {
            let n = self.talk.as_ref().map(|t| t.slides.len() as i32).unwrap_or(0);
            match key {
                "ArrowRight" | "ArrowDown" | "PageDown" | " " | "Enter" => {
                    self.talk_step(if shift && key == " " { -1 } else { 1 });
                    return true;
                }
                "ArrowLeft" | "ArrowUp" | "PageUp" | "Backspace" => {
                    self.talk_step(-1);
                    return true;
                }
                "Home" => {
                    self.talk_step(-n);
                    return true;
                }
                "End" => {
                    self.talk_step(n);
                    return true;
                }
                "Escape" => {
                    self.talk_end();
                    return true;
                }
                _ => {}
            }
        }
        let quarter = std::f64::consts::FRAC_PI_2;
        match key {
            "Escape" => {
                // pages laid open on the paper are put away - by an Escape that has nothing
                // nearer to do. One that leaves a note, a list or the map does that and no
                // more: a film goes on playing while the note beside it is left.
                host::media_cmd(0, host::CLOSE_ALL, 0.0);
                self.sel = Sel::default();
                true
            }
            "Delete" | "Backspace" => {
                if !self.sel.is_empty() {
                    self.op(Op::Delete);
                }
                true
            }
            "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown" => {
                let (dx, dy) = match key {
                    "ArrowLeft" => (-1.0, 0.0),
                    "ArrowRight" => (1.0, 0.0),
                    "ArrowUp" => (0.0, -1.0),
                    _ => (0.0, 1.0),
                };
                if ctrl && shift && dy != 0.0 {
                    // down the column of dice, or up
                    self.go_column(dy > 0.0);
                } else if ctrl {
                    // turn the die a quarter, so that the sheet next door comes to the front
                    let d = self.die_in_view();
                    let fr = self.frame_of(d);
                    let m = square(&M3::rot(v3(-dy, -dx, 0.0), quarter).mul(&square(&fr.m)));
                    let fit = self.rest(m);
                    self.start_anim(d, fit, v3(0.0, 0.0, 0.0));
                } else {
                    self.pan(-dx * 70.0, -dy * 70.0);
                }
                true
            }
            "PageDown" | "PageUp" if !ctrl && !alt => {
                // to the die beneath this one, or the one above
                self.go_column(key == "PageDown");
                true
            }
            "Home" => {
                self.fit();
                true
            }
            "/" => {
                self.open_prompt(PromptKind::Find, "");
                true
            }
            _ if ctrl && low == "k" => {
                self.open_prompt(PromptKind::Find, "");
                true
            }
            // (the notes or words chosen go along: copied, or cut out of their sheet - and
            // Ctrl + V puts them down, on this sheet or another)
            _ if ctrl && (low == "c" || low == "x") => {
                if !self.sel.is_empty() {
                    self.op(if low == "x" { Op::Cut } else { Op::Copy });
                }
                true
            }
            _ if ctrl || alt => false,
            "#" => {
                let d = self.die_in_view();
                let f = Self::facing(&self.frame_of(d).m).0;
                self.edit_sheet_tags(d, f);
                true
            }
            "?" => {
                self.activate(BtnId::Help);
                true
            }
            _ => {
                // every button of the tool bar has its key
                let id = match low.as_str() {
                    "w" | "1" => BtnId::Tool(Tool::Write),
                    "d" | "2" => BtnId::Tool(Tool::Draw),
                    "l" | "3" => BtnId::Tool(Tool::Lasso),
                    "b" => BtnId::Back,
                    "f" => BtnId::Find,
                    "t" => BtnId::Today,
                    "h" => BtnId::Home,
                    "m" => BtnId::Map,
                    "a" => BtnId::Attach,
                    "p" => BtnId::Talk,
                    "r" => BtnId::Review,
                    "y" => BtnId::History,
                    "x" => BtnId::Roll,
                    "g" => BtnId::Lang,
                    _ => return false,
                };
                self.activate(id);
                true
            }
        }
    }

    fn follow_at_caret(&mut self) {
        let Some(ed) = self.edit.clone() else { return };
        let Some(bi) = self.store.block_at(ed.die, ed.face, ed.id) else { return };
        let lay = self.layout_for(ed.die, ed.face, bi, true);
        let head = ed.head() as u32;
        if let Some(l) = lay.links.iter().find(|l| l.s <= head && head <= l.e) {
            let name = l.name.clone();
            let at = self.caret_screen().map(|c| (c.0, c.2)).unwrap_or(self.hover);
            self.follow_at(&name, Some((ed.die, ed.face, ed.id)), at);
        }
    }

    // ------------------------------------------------------------ keeping and sharing

    /// The host says which earlier versions the page carries.
    pub fn versions_are(&mut self, text: &str) {
        // (a version without a time is the notebook as it first was)
        let first = self.t().original;
        let v: Vec<(String, String)> = text.lines().filter_map(|l| l.split_once('\t')).map(|(a, b)| (a.to_string(), if b.is_empty() { first.to_string() } else { b.to_string() })).collect();
        if v.is_empty() {
            self.toast(self.t().no_versions);
        } else {
            self.versions = Some(v);
        }
    }

    /// Look at an earlier version: the notebook as it is now is put aside, and
    /// comes back when the looking is over - unless the earlier one is taken back.
    /// Show another of the earlier versions (see `Film`): the page is asked for it.
    pub fn film_go(&mut self, to: usize) {
        let Some(f) = &mut self.film else { return };
        if to >= f.list.len() || to == f.at || self.looking.is_none() {
            return;
        }
        f.at = to;
        f.asked = true;
        self.look_label = f.list[to].1.clone();
        let id = f.list[to].0.clone();
        host::version(&id);
    }

    /// A film of the versions that is running shows the next one when its time has come.
    pub fn film_check(&mut self) {
        let now = self.now;
        let Some(f) = &mut self.film else { return };
        if !f.playing || self.looking.is_none() {
            return;
        }
        if f.at + 1 >= f.list.len() {
            f.playing = false;
            host::frame();
            return;
        }
        if !f.asked && now >= f.next {
            let to = f.at + 1;
            self.film_go(to);
        }
        host::wake(120.0);
    }

    pub fn look_back(&mut self, json: &str) {
        if crate::json::parse(json).as_ref().and_then(Store::from_json).is_none() {
            return;
        }
        // another of the earlier versions, while one is looked at: the view stays where it is,
        // so that a sheet is seen as it was then, and then, and then
        if let Some(l) = self.looking.take() {
            let (at, cam, on) = (self.store.place(self.base), self.cam, self.store.place(self.here));
            self.load(json);
            self.base = self.store.die_at(&at);
            self.cam = cam;
            (self.here, self.diving) = (self.store.die_at(&on), false);
            self.normalize();
            self.arrive_now();
            self.looking = Some(Looking { label: std::mem::take(&mut self.look_label), ..l });
            if let Some(f) = &mut self.film {
                f.asked = false;
                f.next = self.now + FILM_MS;
            }
            host::frame();
            return;
        }
        let (at, cam, on) = (self.store.place(self.base), self.cam, self.store.place(self.here));
        self.blur();
        self.close_prompt();
        self.review = None;
        self.talk = None;
        let now = self.store.to_json(&self.cam_state(), &self.stamp);
        let l = Looking {
            now,
            rev: self.store.rev,
            saved_rev: self.saved_rev,
            touched: self.touched,
            stamp: self.stamp.clone(),
            label: std::mem::take(&mut self.look_label),
            undo: std::mem::take(&mut self.undo),
            redo: std::mem::take(&mut self.redo),
        };
        self.load(json);
        // (looked at from where one stands: the same sheet, as it was)
        self.base = self.store.die_at(&at);
        self.cam = cam;
        (self.here, self.diving) = (self.store.die_at(&on), false);
        self.normalize();
        self.arrive_now();
        self.looking = Some(l);
        if let Some(f) = &mut self.film {
            f.asked = false;
        }
    }

    fn look_end(&mut self, keep: bool) {
        let Some(l) = self.looking.take() else { return };
        self.film = None;
        self.blur();
        // the present comes back, with all that could be undone in it
        let then = std::mem::take(&mut self.store);
        let (at, cam, on) = (then.place(self.base), self.cam, then.place(self.here));
        self.store.sources = then.sources.clone();
        self.load(&l.now);
        self.undo = l.undo;
        self.redo = l.redo;
        self.touched = l.touched;
        self.saved_rev = l.saved_rev;
        self.stamp = l.stamp;
        if keep {
            // what was, is again: a change like any other - to be saved like any
            // other, and undone like any other
            self.checkpoint(0);
            self.store.take_on(&then);
            self.forget_layouts();
            self.sync_index();
            self.base = self.store.die_at(&at);
            self.cam = cam;
            (self.here, self.diving) = (self.store.die_at(&on), false);
            self.normalize();
            self.arrive_now();
        }
        host::frame();
    }

    /// Another copy of this notebook is taken in, note by note (see `Store::merge`).
    /// Put how the notebook works out of sight - its first notes, its source, what is
    /// tagged `#workings` - or bring it back. Like any change it can be taken back.
    pub fn set_plain(&mut self, on: bool) {
        if self.store.ro || on == self.store.plain {
            return;
        }
        self.blur();
        self.sel = Sel::default();
        self.checkpoint(0);
        let n = if on { self.hide_now() } else { self.store.show() };
        self.store.touch();
        self.touched = true;
        self.forget_layouts();
        // (a die that went out of sight with it is left)
        self.leave_closed();
        let u = self.t();
        let said = format!("{} · {}", if on { u.hide_workings } else { u.show_workings }, crate::query::show_number(n as f64));
        self.toast(&said);
        host::frame();
    }

    pub fn merge_with(&mut self, text: &str) {
        if self.merge_in(text, false).is_none() {
            self.toast(self.t().not_a_notebook);
            return;
        }
        let said = self.last_merge.clone();
        self.toast(&said);
    }

    /// What was saved elsewhere while the notebook lay open here is taken in, unasked:
    /// as a copy is, but nothing is said if nothing came of it, and nothing is there to
    /// take back. `how` - 1: nothing was unsaved here, so the notebook is what the file
    /// is now, and nothing is to be saved; 2: it is that if nothing came of what was
    /// taken in (a draft, laid on a file that turns out to hold all of it already);
    /// 0: it holds more than the file, and is to be saved.
    pub fn taken(&mut self, text: &str, how: u32) {
        let touched = self.touched;
        let Some(n) = self.merge_in(text, true) else { return };
        let came = n.iter().sum::<usize>() > 0;
        if how == 1 || (how == 2 && !came) {
            self.saved_rev = self.store.rev;
            self.touched = touched;
        }
        if came {
            let said = i18n::fill(self.t().saved_elsewhere, &self.last_merge);
            self.toast(&said);
        }
    }

    /// Would taking one state of the notes into another bring anything - both come from
    /// a third? (The three, a line each: where both come from, the one that would take,
    /// the one that would be taken.) How many notes and lines it would be about; what
    /// cannot be read counts as something. Nothing is changed.
    pub fn brings(text: &str) -> usize {
        let mut lines = text.splitn(3, '\n');
        let mut read = || lines.next().and_then(|s| crate::json::parse(s)).as_ref().and_then(Store::from_json).map(|x| x.0);
        let (base, mine, theirs) = (read(), read(), read());
        match (mine, theirs) {
            (Some(mut mine), Some(theirs)) => mine.merge(base.as_ref(), &theirs).iter().sum(),
            _ => 1,
        }
    }

    /// Is the reader in the middle of something - writing a note, drawing, holding
    /// something, looking at what was, giving a talk - that must not change under
    /// their hands? (What is saved elsewhere meanwhile waits until they are through.)
    pub fn busy(&self) -> bool {
        self.edit.is_some() || self.busy_else()
    }
    /// … with something other than writing a note? (A note that is being written can be
    /// saved as far as it has got; a stroke half drawn, or an earlier version, cannot.)
    pub fn busy_else(&self) -> bool {
        !matches!(self.drag, Drag::None) || self.looking.is_some() || self.talk.is_some()
    }

    /// (`quiet`: a merge nothing comes of is no step to take back.) How many notes
    /// and lines were added, changed, taken away and kept twice - or nothing, if
    /// what was to be taken in is no notebook.
    fn merge_in(&mut self, text: &str, quiet: bool) -> Option<[usize; 4]> {
        let (base, theirs) = text.split_once('\n').unwrap_or(("", text));
        let read = |s: &str| {
            crate::json::parse(s).as_ref().and_then(Store::from_json).map(|mut x| {
                // (what a copy keeps out of sight is taken in like the rest)
                x.0.show();
                x.0
            })
        };
        let theirs = read(theirs)?;
        let base = read(base);
        self.blur();
        let before = quiet.then(|| self.store.snapshot(self.undo.last()));
        if !quiet {
            self.checkpoint(0);
        }
        let plain = self.store.plain;
        if plain {
            self.store.show();
        }
        // (whatever is written here from now on is later than what the other copy holds:
        // a draft of it counts as the later of the two)
        self.store.rev = self.store.rev.max(theirs.rev);
        let n = self.store.merge(base.as_ref(), &theirs);
        if let Some(snap) = before {
            if n.iter().sum::<usize>() > 0 {
                self.touched = true;
                self.undo.push(snap);
                if self.undo.len() > 80 {
                    self.undo.remove(0);
                }
                self.redo.clear();
            }
        }
        // (what comes from the other copy was written there, by whoever it says)
        self.store.settle();
        if plain {
            self.hide_now();
        }
        // (the other copy may have been written in a wider window)
        self.forget_layouts();
        if self.make_room(true) {
            self.normalize();
            self.arrive_now();
        }
        self.last_merge = i18n::fill(self.t().merged, &format!("+{} ~{} −{} ⚠{}", n[0], n[1], n[2], n[3]));
        Some(n)
    }

    /// The die in view, and all that lies in it, as files of Markdown: every note
    /// one, named after its heading. (Drawings stay behind: they are no text.)
    fn export_md(&mut self) {
        self.blur();
        let d = self.die_in_view();
        let f = Self::facing(&self.frame_of(d).m).0;
        let sub = self.store.subtree(d);
        // (notes that are chosen go out by themselves: so a single note - a module, say - is carried to another notebook)
        let chosen: Vec<u32> = if self.sel.is_empty() { Vec::new() } else { self.sel.blocks.clone() };
        let blocks: Vec<&Block> = if chosen.is_empty() { sub.dice[0].faces[f].blocks.iter().collect() } else { self.store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).filter(|b| chosen.contains(&b.id)).collect() };
        let title = blocks.iter().find(|b| b.text.starts_with('#')).or(blocks.first()).map(|b| first_line(&b.text, 40)).unwrap_or_default();
        let mut out = title.replace(['\n', '\u{1e}', '\u{1f}'], " ");
        out.push('\n');
        let mut used: Vec<String> = Vec::new();
        let all: Vec<&Block> = if chosen.is_empty() { sub.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).collect() } else { blocks.clone() };
        for b in all {
            // (the program's own source is the page's, not the notes')
            if b.text.trim().is_empty() || b.text.starts_with("![[$:/") {
                continue;
            }
            let name = file_name(&b.text, b.id, &mut used);
            out.push_str(&name);
            out.push('\u{1f}');
            out.push_str(&b.text.replace(['\u{1e}', '\u{1f}'], " "));
            out.push('\u{1e}');
        }
        host::export_md(&out);
    }

    /// Files of Markdown, taken in as notes: of each its name and its text. They get
    /// a die of their own - in the well of the sheet in front, or the nearest well
    /// that is free - two to a sheet, and where one die is full, on into the dice
    /// in its wells.
    pub fn import_notes(&mut self, list: &str) {
        self.take_notes(list, false);
    }

    /// What another program hands the notebook - words, a link, files, each as a note
    /// already: they are laid on a die of their own that holds nothing yet, the nearest
    /// to what is in view. Even a single one: it did not come to the sheet in front, it
    /// came to the notebook - and is not to lie among what is being written there.
    pub fn shared(&mut self, list: &str) {
        self.take_notes(list, true);
    }

    fn take_notes(&mut self, list: &str, own: bool) {
        let notes: Vec<String> = list.split('\u{1e}').filter_map(|r| r.split_once('\u{1f}')).map(|(name, text)| note_of_file(name, text)).filter(|t| !t.trim().is_empty()).collect();
        if notes.is_empty() || self.store.ro {
            self.toast(&i18n::fill(self.t().imported, "0"));
            return;
        }
        self.blur();
        self.sel = Sel::default();
        self.checkpoint(0);
        let here = self.die_in_view();
        let front = Self::facing(&self.frame_of(here).m).0;
        // (a single note needs no die of its own: it is laid on the sheet in front, where there is room)
        if notes.len() == 1 && !own {
            let size = (16.0 / self.frame_of(here).k).clamp(1e-10, 0.05);
            let (a, b) = self.free_spot(here, front, 18.0 * size, 6.0 * size, (0.08, 0.08));
            let w = (18.0 * size).min(0.97 - a).max(6.0 * size);
            let id = self.store.add_block(here, front, a.min(0.97 - w).max(0.0), b, w, size, &notes[0]);
            self.store.touch();
            self.forget_layouts();
            self.sync_index();
            self.go_to(&Target::Block { die: here, face: front, id, off: 0 });
            self.toast(&i18n::fill(self.t().imported, "1"));
            return;
        }
        // (a die that holds nothing, and nothing in its wells, is as good as none)
        let free = |s: &Store, d: usize, slot: usize| s.kid(d, slot).is_none_or(|k| s.dice[k].bare() && (0..SLOTS).all(|x| s.kid(k, x).is_none()));
        let mut queue = vec![here];
        let mut found = None;
        let mut qi = 0;
        while qi < queue.len() && found.is_none() {
            let d = queue[qi];
            qi += 1;
            for slot in (0..SLOTS).map(|i| (front + i) % SLOTS) {
                if free(&self.store, d, slot) {
                    found = Some((d, slot));
                    break;
                }
                // (not into a die that is out of sight)
                if let Some(k) = self.store.kid(d, slot).filter(|&k| !self.store.closed(k)) {
                    queue.push(k);
                }
            }
        }
        let Some((d, slot)) = found else { return };
        let mut dice = vec![self.store.ensure_child(d, slot)];
        let mut first = None;
        // (what is handed over is written as large as what is written by hand in this window, with a sheet filling
        // it: on a phone that is a note to a sheet, as wide as the sheet)
        let size = if own { (16.0 / self.w.min(self.h).max(1.0)).clamp(0.0185, 0.05) } else { 0.0185 };
        let per = if size > 0.03 { 1 } else { 2 };
        for (i, text) in notes.iter().enumerate() {
            while dice.len() <= i / (6 * per) {
                let n = dice.len();
                let next = self.store.ensure_child(dice[(n - 1) / SLOTS], (n - 1) % SLOTS);
                dice.push(next);
            }
            let k = i % (6 * per);
            let (x, w) = if per == 1 { (0.05, 0.9) } else if k % 2 == 1 { (0.6, 0.35) } else { (0.05, 0.36) };
            let id = self.store.add_block(dice[i / (6 * per)], k / per, x, 0.08, w, size, text);
            first.get_or_insert(id);
        }
        self.store.touch();
        self.forget_layouts();
        self.sync_index();
        if let Some(id) = first {
            self.go_to(&Target::Block { die: dice[0], face: 0, id, off: 0 });
        }
        self.toast(&i18n::fill(self.t().imported, &notes.len().to_string()));
    }

    /// The die in view, and all that lies in it, as a notebook of its own - or
    /// (`reader`) as a copy that is looked at and not written in.
    fn export_die(&mut self, reader: bool) {
        self.blur();
        let d = self.die_in_view();
        let f = Self::facing(&self.frame_of(d).m).0;
        let mut sub = self.store.subtree(d);
        sub.ro |= reader;
        let blocks = &sub.dice[0].faces[f].blocks;
        let name = blocks.iter().find(|b| b.text.starts_with('#')).or(blocks.first()).map(|b| first_line(&b.text, 40)).unwrap_or_default();
        let cam = CamState { base: 0, q: Quat::I, k: 1.0, tx: 0.0, ty: 0.0 };
        host::export_page(&format!("{}\n{}", name.replace('\n', " "), sub.to_json(&cam, "")));
    }

    /// Print a talk - the one that is on, or the one that would begin here - a slide a page.
    fn print_talk(&mut self) {
        if self.bare {
            return;
        }
        self.print_was = self.talk.as_ref().map(|t| t.at);
        if self.talk.is_none() {
            self.talk_begin(false);
        }
        let n = self.talk.as_ref().map(|t| t.slides.len()).unwrap_or(0).min(400);
        if n == 0 {
            self.talk = None;
            return;
        }
        self.bare = true;
        host::print(n);
    }

    /// A slide, as it is to be printed; or (-1) all are printed.
    pub fn print_page(&mut self, i: i32) {
        if i >= 0 {
            if let Some(t) = &mut self.talk {
                t.at = (i as usize).min(t.slides.len().saturating_sub(1));
            }
            self.talk_show();
            self.land();
            return;
        }
        self.bare = false;
        match self.print_was.take() {
            Some(at) => {
                if let Some(t) = &mut self.talk {
                    t.at = at;
                }
                self.talk_show();
            }
            None => {
                self.talk = None;
                self.back();
            }
        }
        self.land();
        host::frame();
    }

    // ------------------------------------------------------------ the pen

    /// The colour the pen writes in just now (see `Stroke::c`).
    pub fn ink_now(&self) -> u8 {
        (self.pen_c & 7) | if self.nib == 1 { 8 } else { 0 }
    }

    /// The rubber at a point of the window: lines it touches are taken away.
    fn rub(&mut self, x: f64, y: f64) {
        let Drag::Rub { die, face, cut } = self.drag else { return };
        let (a, b) = self.paper_pos(die, face, x, y);
        let reach = 7.0 / self.frame_of(die).k.max(1e-12);
        let hit: Vec<u32> = self.store.dice[die].faces[face].strokes.iter().filter(|s| s.dist(a, b) < (s.w * 0.6).max(reach)).map(|s| s.id).collect();
        if hit.is_empty() {
            return;
        }
        if !cut {
            self.checkpoint(0);
            self.drag = Drag::Rub { die, face, cut: true };
        }
        self.store.dice[die].faces[face].strokes.retain(|s| !hit.contains(&s.id));
        self.store.touch();
        host::frame();
    }

    // ------------------------------------------------------------ cards

    /// Go through the cards that are due today or earlier, and those never seen
    /// (twenty new ones at a time): what is due first.
    pub fn review_start(&mut self) {
        let today = self.facts.borrow().today;
        let all = crate::query::cards(&self.store);
        let mut due: Vec<(i32, crate::query::CardAt)> = Vec::new();
        let mut fresh = Vec::new();
        for c in all {
            match self.store.cards.get(&c.key) {
                Some(s) if s[0] <= today => due.push((s[0], c)),
                Some(_) => {}
                None if fresh.len() < 20 => fresh.push(c),
                None => {}
            }
        }
        due.sort_by_key(|d| d.0);
        let cards: Vec<_> = due.into_iter().map(|d| d.1).chain(fresh).collect();
        if cards.is_empty() {
            self.toast(self.t().nothing_due);
            return;
        }
        self.blur();
        self.close_prompt();
        self.sel = Sel::default();
        self.backs = None;
        self.several = None;
        self.lang_menu = false;
        self.map = false;
        self.review = Some(Review { cards, at: 0, shown: false });
    }

    /// 0: show the answer. Else what the card was like - 1 again (it comes back at
    /// the end of this round), 2 hard, 3 good, 4 easy - and on to the next.
    pub fn grade(&mut self, g: u8) {
        let today = self.facts.borrow().today;
        if g != 0 {
            // (what was playing on this card is quiet for the next)
            self.card_quiet();
        }
        let Some(r) = &mut self.review else { return };
        if g == 0 {
            r.shown = true;
        } else if let Some(c) = r.cards.get(r.at).cloned() {
            let next = crate::query::reschedule(self.store.cards.get(&c.key).copied(), g.min(4), today);
            self.store.cards.insert(c.key.clone(), next);
            if g == 1 {
                r.cards.push(c);
            }
            r.at += 1;
            r.shown = false;
            if r.at >= r.cards.len() {
                self.review = None;
            }
            self.store.touch();
        }
        host::frame();
    }

    /// Pin the notes that are selected - tag them `#pin` - or, if they all are, let them go.
    fn pin_sel(&mut self) {
        let s = self.sel.clone();
        let pinned = |t: &str| t.split(|c: char| c.is_whitespace()).any(|w| w.eq_ignore_ascii_case("#pin"));
        let texts: Vec<(u32, String)> = s.blocks.iter().filter_map(|&id| self.store.block(s.die, s.face, id).map(|b| (id, b.text.clone()))).collect();
        if texts.is_empty() {
            return;
        }
        let all = texts.iter().all(|t| pinned(&t.1));
        self.checkpoint(0);
        for (id, text) in texts {
            let new = if all {
                // (the tag, and the blank before it)
                let low = text.to_lowercase();
                match low.find("#pin").filter(|_| low.len() == text.len()) {
                    Some(at) => format!("{}{}", text[..at].trim_end_matches(' '), &text[at + 4..]),
                    None => text,
                }
            } else if pinned(&text) {
                text
            } else {
                let (first, rest) = text.split_once('\n').map(|(a, b)| (a, Some(b))).unwrap_or((&text, None));
                match rest {
                    Some(r) => format!("{} #pin\n{}", first.trim_end(), r),
                    None => format!("{} #pin", first.trim_end()),
                }
            };
            self.store.set_text(s.die, s.face, id, &new);
        }
    }

    // ------------------------------------------------------------ mentions

    /// The names of the note in hand, in lower case: its headings.
    fn names_in_hand(&self) -> (Option<u32>, Vec<String>) {
        match self.subject() {
            Some(Target::Block { die, face, id, .. }) => {
                let heads = self.store.block(die, face, id).map(|b| mark::scan(&b.text).heads).unwrap_or_default();
                (Some(id), heads.into_iter().map(|h| h.1.to_lowercase()).filter(|n| n.chars().count() >= 3).collect())
            }
            _ => (None, Vec::new()),
        }
    }

    /// Notes that name the note in hand in plain words, without linking to it.
    /// (Looked up once for a note and a state of the notebook.)
    pub fn mentions(&mut self) -> Vec<Target> {
        let (Some(me), names) = self.names_in_hand() else { return Vec::new() };
        if self.mentioned.0 == (me, self.store.epoch) {
            return self.mentioned.1.clone();
        }
        let mut out = Vec::new();
        if !names.is_empty() {
            self.sync_index();
            let said = self.facts.borrow_mut().saying(&self.store, &names);
            for (die, face, id) in said {
                if id == me || out.len() >= 8 {
                    continue;
                }
                // (nor is a note that is called the same)
                if names.iter().any(|n| self.index.shared_by(n).iter().any(|t| matches!(t, Target::Block { id: b, .. } if *b == id))) {
                    continue;
                }
                let Some(b) = self.store.block(die, face, id) else { continue };
                // (a note that links here already is no news)
                let links = self.index.links.iter().any(|l| matches!(l.from, Origin::Block { id: from, .. } if from == id) && matches!(l.to, Some(Target::Block { id: to, .. }) if to == me));
                if !links && names.iter().any(|n| mark::mention(&b.text, n).is_some()) {
                    out.push(Target::Block { die, face, id, off: 0 });
                }
            }
        }
        self.mentioned = ((me, self.store.epoch), out.clone());
        out
    }

    /// Make a link of the first plain mention of the note in hand, in note `id`.
    fn link_mention(&mut self, id: u32) {
        let (me, names) = self.names_in_hand();
        let Some(&(die, face)) = self.index.blocks.get(&id) else { return };
        let Some(text) = self.store.block(die, face, id).map(|b| b.text.clone()) else { return };
        let Some((s, e)) = names.iter().find_map(|n| mark::mention(&text, n)) else { return };
        self.checkpoint(0);
        // (other notes are called the same: the one in hand is meant, and is named by its number)
        let words = &text[s..e];
        let name = match me {
            Some(me) if !self.index.shared_by(words).is_empty() => format!("^b{me}|{words}"),
            _ => words.to_string(),
        };
        let linked = format!("{}[[{name}]]{}", &text[..s], &text[e..]);
        self.store.set_text(die, face, id, &linked);
        host::frame();
    }

    // ------------------------------------------------------------ talks

    /// What a link shows in a talk: the note at the head of a sheet stands for the whole sheet.
    fn slide_for(&self, t: Target) -> Slide {
        if let Target::Block { die, face, id, off: 0 } = t {
            let f = &self.store.dice[die].faces[face];
            let head = f.blocks.iter().find(|b| b.text.starts_with('#')).or(f.blocks.first());
            if head.map(|b| b.id) == Some(id) {
                return Slide::Sheet(die, face);
            }
        }
        Slide::At(t)
    }

    /// The slides a note lists: what its links lead to, in the order they are written.
    /// A list gives one for each of its lines; tags and addresses of the web are passed over.
    pub fn slides_of(&mut self, die: usize, face: usize, id: u32) -> Vec<Slide> {
        self.sync_index();
        let Some(text) = self.store.block(die, face, id).map(|b| b.text.clone()) else { return Vec::new() };
        let (mut full, mut fence) = (String::new(), false);
        for line in text.split('\n') {
            let tr = line.trim();
            if tr.starts_with("```") {
                fence = !fence;
            }
            match mark::brace_line(tr).filter(|b| matches!(b.0, "list" | "agenda")).map(|b| b.1) {
                Some(filter) if !fence => full.push_str(&crate::query::list(&self.store, filter, (die, face, id), &self.facts)),
                _ => full.push_str(line),
            }
            full.push('\n');
        }
        let mut out: Vec<Slide> = Vec::new();
        for l in mark::scan(&full).links {
            if matches!(l.kind, mark::LinkKind::Url) || full.as_bytes().get(l.s as usize) == Some(&b'#') {
                continue;
            }
            let Some(t) = self.index.resolve(&l.name) else { continue };
            if matches!(t, Target::Block { id: to, .. } if to == id) {
                continue;
            }
            let s = self.slide_for(t);
            if out.last() != Some(&s) {
                out.push(s);
            }
        }
        out
    }

    /// The sheets of a die that have something on them (and `keep`, whatever is on it) -
    /// and after each sheet those of the die that lies on it, all the way down.
    fn sheets_under(&self, d: usize, keep: (usize, usize), out: &mut Vec<Slide>) {
        for f in 0..6 {
            if out.len() >= 5000 {
                return;
            }
            if (d, f) == keep || !self.store.dice[d].faces[f].is_empty() {
                out.push(Slide::Sheet(d, f));
            }
            // (the die that lies on it, and those beneath that one)
            if let Some(k) = self.store.kid(d, slot_of(f, 0)) {
                for c in self.store.column(k) {
                    self.sheets_under(c, keep, out);
                }
            }
        }
    }

    /// Begin a talk. With a note in hand its links are the slides; otherwise the
    /// sheets of the die in view follow each other - after each one those of the die
    /// that lies on it - and the talk begins with the sheet that faces us.
    pub fn talk_start(&mut self) {
        self.talk_begin(true);
    }

    fn talk_begin(&mut self, full: bool) {
        let mut slides = match self.subject() {
            Some(Target::Block { die, face, id, .. }) => self.slides_of(die, face, id),
            _ => Vec::new(),
        };
        let mut at = 0;
        if slides.is_empty() {
            let d = self.die_in_view();
            let f = Self::facing(&self.frame_of(d).m).0;
            self.sheets_under(d, (d, f), &mut slides);
            at = slides.iter().position(|s| *s == Slide::Sheet(d, f)).unwrap_or(0);
        }
        self.blur();
        self.close_prompt();
        self.sel = Sel::default();
        self.backs = None;
        self.several = None;
        self.connect = None;
        self.lang_menu = false;
        self.map = false;
        // (back, after the talk, leads to where it began)
        self.history.push((self.base, self.cam, self.store.dice[self.base].rot, self.here));
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        self.talk = Some(Talk { slides, at, stir: self.now, had_whole: self.whole == 2 });
        if full {
            host::fullscreen(true);
        }
        self.talk_show();
    }

    pub fn talk_end(&mut self) {
        if let Some(talk) = self.talk.take() {
            if !talk.had_whole {
                host::fullscreen(false);
            }
            host::frame();
        }
    }

    /// A slide on (or back): at either end the talk stays where it is.
    pub fn talk_step(&mut self, by: i32) {
        let now = self.now;
        let Some(t) = &mut self.talk else { return };
        t.at = (t.at as i32 + by).clamp(0, t.slides.len() as i32 - 1) as usize;
        t.stir = now;
        self.talk_show();
    }

    /// Fly to the slide the talk is at.
    pub fn talk_show(&mut self) {
        let Some(slide) = self.talk.as_ref().and_then(|t| t.slides.get(t.at).copied()) else { return };
        let kept = self.history.len();
        self.backs = None;
        self.several = None;
        match slide {
            Slide::Sheet(d, f) => self.go_whole(d, f),
            Slide::At(t) => {
                let Some((d, f, mut a, mut b, mut k)) = self.spot(&t) else { return };
                // a note fills the window - as far as its letters stay letters
                if let Target::Block { die, face, id, off: 0 } = t {
                    if let Some(bi) = self.store.block_at(die, face, id) {
                        let lay = self.layout_for(die, face, bi, self.is_editing(id));
                        let sn = self.seen(die, face, bi, lay.h);
                        let blk = &self.store.dice[die].faces[face].blocks[bi];
                        let unit = blk.size / EM;
                        let (wv, hv) = ((lay.w * unit).max(blk.size * 2.0), (sn.h * unit).max(blk.size));
                        k = (0.8 * self.w / wv).min(0.74 * self.h / hv).min(self.h / 13.0 / blk.size).min(MAX_K);
                        a = blk.x + wv / 2.0;
                        b = blk.y + hv / 2.0;
                    }
                }
                if k <= self.fit_k() * 1.05 {
                    self.go_whole(d, f);
                } else {
                    self.look_at(d, f, a, b, k);
                }
            }
        }
        self.history.truncate(kept);
        host::frame();
    }

    // ------------------------------------------------------------ buttons

    pub fn activate(&mut self, id: BtnId) {
        // (something else is pressed than one of the notes that are laid out to choose from)
        if !matches!(id, BtnId::Several(_) | BtnId::SeveralMore(_)) {
            self.several = None;
        }
        // (a copy for readers is looked at: what would change it is not done)
        if self.store.ro && matches!(id, BtnId::Tool(_) | BtnId::Today | BtnId::Save | BtnId::Attach | BtnId::Record | BtnId::History | BtnId::Merge | BtnId::Lock | BtnId::ImportMd | BtnId::ReaderCopy) {
            self.more = false;
            self.toast(self.t().read_only);
            return;
        }
        if id != BtnId::SheetField(true) && id != BtnId::SheetField(false) {
            self.keep_names();
        }
        match id {
            BtnId::SheetField(_) => self.other_field(),
            BtnId::Tree => {
                self.tree.on = !self.tree.on;
                (self.map_scroll, self.map_glide) = (0.0, None);
            }
            BtnId::TreeFold(d) => {
                if !self.tree.shut.remove(&d) {
                    self.tree.shut.insert(d);
                }
            }
            BtnId::TreePicture(d, f) => {
                if !self.tree.pictures.remove(&(d, f)) {
                    self.tree.pictures.insert((d, f));
                }
            }
            BtnId::TreeGo(Item::Sheet(d, f)) => self.activate(BtnId::Face(d, f)),
            BtnId::TreeGo(Item::Die(d)) => {
                // (the first of its sheets there is something on)
                let f = (0..6).find(|&f| !self.store.dice[d].faces[f].is_empty()).unwrap_or(0);
                self.activate(BtnId::Face(d, f));
            }
            BtnId::Grip(of) | BtnId::Menu(of) => self.open_menu(of),
            BtnId::MenuDo(act) => self.menu_do(act),
            BtnId::MenuPaper => {}
            BtnId::Room => {
                self.levels = false;
                self.map = true;
                self.map_glide = None;
                self.space_open();
            }
            BtnId::Tool(t) => {
                self.tool = t;
                if t != Tool::Write {
                    self.blur();
                }
            }
            BtnId::Back => self.back(),
            BtnId::Find => self.open_prompt(PromptKind::Find, ""),
            BtnId::Today => {
                let day = host::today();
                self.follow(&day, None);
            }
            BtnId::Home => self.fit(),
            BtnId::Save => {
                if self.looking.is_some() {
                    self.toast(self.t().looking_back);
                } else {
                    host::save_file();
                }
            }
            BtnId::Undo => self.undo(),
            BtnId::Redo => self.redo(),
            BtnId::More => {
                self.more = !self.more;
                self.leave_list = false;
                self.lang_menu = false;
                self.versions = None;
            }
            BtnId::History => {
                self.more = false;
                if self.versions.take().is_none() && self.looking.is_none() {
                    host::versions();
                }
            }
            BtnId::Version(i) => {
                self.more = false;
                if let Some(v) = self.versions.take().filter(|v| i < v.len()) {
                    // (all of them are kept at hand, the earliest first: from here on they can be gone through)
                    let (id, label) = v[i].clone();
                    let at = v.len() - 1 - i;
                    self.film = Some(Film { list: v.into_iter().rev().collect(), at, playing: false, next: 0.0, asked: true });
                    self.look_label = label;
                    host::version(&id);
                }
            }
            BtnId::Film(step) => {
                if let Some(f) = &mut self.film {
                    f.playing = false;
                    let to = (f.at as i64 + step as i64).clamp(0, f.list.len() as i64 - 1) as usize;
                    self.film_go(to);
                }
            }
            BtnId::FilmAt(i) => {
                if let Some(f) = &mut self.film {
                    f.playing = false;
                    self.film_go(i);
                }
            }
            BtnId::FilmPlay => {
                if let Some(f) = &mut self.film {
                    f.playing = !f.playing;
                    f.next = self.now + FILM_MS;
                    // (from the last one there is nowhere to go on to: it begins again)
                    if f.playing && f.at + 1 >= f.list.len() {
                        self.film_go(0);
                    }
                    host::frame();
                }
            }
            BtnId::Restore => self.look_end(true),
            BtnId::LookEnd => self.look_end(false),
            BtnId::Merge => {
                self.more = false;
                if self.looking.is_some() {
                    self.toast(self.t().looking_back);
                } else {
                    host::merge();
                }
            }
            BtnId::ExportDie => {
                self.more = false;
                self.export_die(false);
            }
            BtnId::ReaderCopy => {
                self.more = false;
                self.export_die(true);
            }
            BtnId::Lock => {
                self.more = false;
                host::lock();
            }
            BtnId::Paper => {
                self.more = false;
                host::paper();
            }
            BtnId::Share => {
                self.more = false;
                host::share();
            }
            BtnId::Module(i) => {
                self.more = false;
                host::module_command(i as u32);
            }
            BtnId::RunModules => {
                // (which of them? the list says what waits, and each can be looked at first)
                self.more = false;
                self.versions = None;
                self.leave_list = !self.leave_list;
            }
            BtnId::Roll => {
                self.more = false;
                self.roll("");
            }
            BtnId::ColumnGo(c) => {
                let d = self.die_in_view();
                if c < self.store.dice.len() && c != d && self.anim.is_none() && self.store.top(c) == self.store.top(d) {
                    self.blur();
                    self.step_to(d, c);
                }
            }
            BtnId::Level => {
                self.blur();
                self.levels = !self.levels;
                self.more = false;
            }
            BtnId::LevelGo(d, f) => {
                self.levels = false;
                if d < self.store.dice.len() && (d != self.here || f != Self::facing(&self.frame_of(d).m).0) {
                    self.go_face(d, f);
                }
            }
            BtnId::LevelMove(up) => {
                self.levels = false;
                self.move_level(up);
            }
            BtnId::Beneath | BtnId::Above => {
                self.more = false;
                self.go_column(id == BtnId::Beneath);
            }
            BtnId::Paste => {
                self.more = false;
                if let Some(text) = self.clip.as_ref().map(|c| c.text.clone()) {
                    self.pasted(&text, None);
                }
            }
            BtnId::Me => {
                let me = self.me.clone();
                self.open_prompt(PromptKind::Me, &me);
            }
            BtnId::Whole => {
                // (the page says when it has the screen, or has given it back: see `whole` in lib.rs)
                host::fullscreen(self.whole != 2);
                host::frame();
            }
            BtnId::Threads => {
                // (a way of looking at the notebook: nothing in it changes, and it is kept with it)
                self.store.unthreaded = !self.store.unthreaded;
                if !self.store.ro {
                    self.touched = true;
                }
                if let Some(sp) = self.space.as_mut() {
                    sp.over = crate::space::Over::None;
                }
                host::frame();
            }
            BtnId::Workings => {
                self.more = false;
                let on = !self.store.plain;
                self.set_plain(on);
            }
            BtnId::RunAll => {
                self.leave_list = false;
                host::module_command(u32::MAX);
            }
            BtnId::RunModule(i) => host::module_command(0x8000_0000 | i as u32),
            BtnId::SeeModule(i) => {
                if let Some(id) = self.waiting.get(i).map(|w| w.0) {
                    if let Some((die, face)) = self.store.find_block(id) {
                        self.blur();
                        self.go_to(&Target::Block { die, face, id, off: 0 });
                    }
                }
            }
            BtnId::ImportMd => {
                self.more = false;
                if self.looking.is_some() {
                    self.toast(self.t().looking_back);
                } else {
                    host::import_md();
                }
            }
            BtnId::ExportMd => {
                self.more = false;
                self.export_md();
            }
            BtnId::Print => {
                self.more = false;
                self.print_talk();
            }
            BtnId::Help => {
                // the first note, whatever language it was written in
                self.sync_index();
                let mut homes = vec![self.language().seed.home];
                homes.extend(crate::i18n::LANGS.iter().map(|l| l.seed.home));
                // (asked how it works while that is out of sight: it comes back)
                if self.store.plain && !self.store.ro && !homes.iter().any(|h| self.index.resolve(h).is_some()) {
                    self.set_plain(false);
                    self.sync_index();
                }
                match homes.into_iter().find_map(|h| self.index.resolve(h)) {
                    Some(t) => {
                        self.blur();
                        self.go_to(&t);
                    }
                    None => self.toast(self.t().no_such_name),
                }
            }
            BtnId::Attach => host::attach(),
            BtnId::Record => host::record(!self.recording),
            BtnId::Talk => {
                if self.talk.is_some() {
                    self.talk_end()
                } else {
                    self.talk_start()
                }
            }
            BtnId::Step(by) => self.talk_step(by),
            BtnId::Map => {
                self.map = !self.map;
                self.levels = false;
                self.map_glide = None;
                if self.map {
                    self.blur();
                    self.close_prompt();
                }
            }
            BtnId::Face(d, f) => {
                self.map = false;
                self.levels = false;
                self.blur();
                self.go_face(d, f);
            }
            BtnId::Space | BtnId::SpaceHome | BtnId::SpaceShown | BtnId::SpaceOpen | BtnId::SpaceGo(..) | BtnId::SpaceDie(_) => self.space_press(id),
            BtnId::Lang => self.lang_menu = !self.lang_menu,
            BtnId::SetLang(i) => self.set_lang(i),
            BtnId::Op(o) => self.op(o),
            BtnId::Mention(id) => self.link_mention(id),
            BtnId::Suggest(i) => self.suggest_accept(i),
            BtnId::Several(i) => self.several_go(i),
            BtnId::SendTo(to) => {
                self.close_prompt();
                self.send(to);
            }
            BtnId::SeveralMore(i) => {
                if let Some(sv) = &mut self.several {
                    sv.pick = i;
                }
            }
            BtnId::Review => {
                self.card_quiet();
                if self.review.take().is_none() {
                    self.review_start();
                }
            }
            BtnId::CardMedia(id, what) => {
                // (where in its box the press fell says what is meant: the reel of a film, the start of a sound)
                if let Some(b) = self.ui.iter().find(|b| b.id == BtnId::CardMedia(id, what)).cloned() {
                    let (fx, fy) = ((self.hover.0 - b.x) / b.w.max(1.0), (self.hover.1 - b.y) / b.h.max(1.0));
                    if let Some(m) = media_press(id, what, fx, fy, b.w, b.h) {
                        host::media_cmd(m.id, m.cmd, m.v);
                        host::frame();
                    }
                }
            }
            BtnId::Grade(g) => self.grade(g),
            BtnId::Ink(c) => {
                self.pen_c = c;
                if self.nib == 2 {
                    self.nib = 0;
                }
            }
            BtnId::Nib(n) => self.nib = n,
            BtnId::GoBook(i) => {
                if let Some(inc) = self.library.incoming.get(i).cloned() {
                    self.go_book(&inc.book, &format!("^b{}", inc.from));
                }
            }
            BtnId::Go(t) => {
                self.map = false;
                self.close_prompt();
                self.blur();
                if !self.go_to(&t) {
                    self.toast(self.t().not_on_sheet);
                }
            }
            BtnId::Make => {
                let name = self.prompt.as_ref().map(|p| p.text.trim().to_string()).unwrap_or_default();
                self.close_prompt();
                if !name.is_empty() {
                    self.make_note(&name, None);
                }
            }
        }
    }

    pub fn open_prompt(&mut self, kind: PromptKind, text: &str) {
        self.blur();
        self.several = None;
        // (names are given in the overview and in the room, too: one stays there)
        if !matches!(kind, PromptKind::DieName(_) | PromptKind::NewDie(_) | PromptKind::SheetName(..) | PromptKind::SheetTags(..)) {
            self.map = false;
        }
        self.prompt_at = None;
        self.prompt = Some(Prompt { kind, text: text.to_string(), s: 0, e: text.len(), pick: None });
        host::edit(text, 0, text.len());
    }

    /// Where in the words of the field a press `dx` from where they begin falls: between the two letters nearest to it.
    fn caret_in_field(&mut self, text: &str, dx: f64) -> usize {
        let mut best = (0usize, dx.abs());
        for (i, ch) in text.char_indices() {
            let end = i + ch.len_utf8();
            let d = (self.meas.raw(0, 15.0, &text[..end]) - dx).abs();
            if d < best.1 {
                best = (end, d);
            }
        }
        best.0
    }

    /// Ask for the tags of a sheet.
    pub fn edit_sheet_tags(&mut self, d: usize, f: usize) {
        let tags = tag_label(&self.store.dice[d].faces[f].tags);
        self.open_prompt(PromptKind::SheetTags(d, f), &tags);
    }

    /// Ask for the title of a sheet.
    pub fn edit_sheet_name(&mut self, d: usize, f: usize) {
        let title = self.store.dice[d].faces[f].title.clone();
        self.open_prompt(PromptKind::SheetName(d, f), &title);
    }

    /// Ask for the name of a die.
    pub fn edit_die_name(&mut self, d: usize) {
        if d < self.store.dice.len() && !self.store.ro {
            let name = self.store.dice[d].name.clone();
            self.open_prompt(PromptKind::DieName(d), &name);
        }
    }

    /// From the title of the sheet to its tags, or back: what was typed is kept.
    fn other_field(&mut self) {
        let Some(kind) = self.prompt.as_ref().map(|p| p.kind) else { return };
        self.accept_prompt();
        match kind {
            PromptKind::SheetName(d, f) => self.edit_sheet_tags(d, f),
            PromptKind::SheetTags(d, f) => self.edit_sheet_name(d, f),
            _ => {}
        }
    }

    /// A title, a name or tags being typed are kept when something else is pressed.
    pub fn keep_names(&mut self) {
        if self.prompt.as_ref().is_some_and(|p| matches!(p.kind, PromptKind::SheetName(..) | PromptKind::SheetTags(..) | PromptKind::DieName(_) | PromptKind::NewDie(_))) {
            self.accept_prompt();
        }
    }

    fn over_mark(&mut self, d: usize, f: usize, a: f64, b: f64) -> bool {
        let bb = self.mark_box(d, f);
        a >= bb.0 && a <= bb.2 && b >= bb.1 && b <= bb.3
    }

    pub fn close_prompt(&mut self) {
        self.prompt_at = None;
        if self.prompt.take().is_some() {
            host::blur();
        }
    }

    fn accept_prompt(&mut self) {
        let Some(p) = self.prompt.clone() else { return };
        match p.kind {
            PromptKind::Find => {
                let (res, _, pick) = self.find_offer();
                let exact = self.index.resolve(&p.text);
                self.close_prompt();
                // (what the arrows have chosen comes before the note of that very name)
                let chosen = p.pick.and(pick);
                if let Some(t) = chosen.and_then(|i| res.get(i)).map(|r| r.1) {
                    if !self.go_to(&t) {
                        self.toast(self.t().not_on_sheet);
                    }
                } else if chosen.is_some() {
                    self.make_note(p.text.trim(), None);
                } else if let Some(t) = exact.or(res.first().map(|r| r.1)) {
                    if !self.go_to(&t) {
                        self.toast(self.t().not_on_sheet);
                    }
                } else if !p.text.trim().is_empty() {
                    self.make_note(p.text.trim(), None);
                }
            }
            PromptKind::Send => {
                let (res, pick) = self.send_offer();
                // (nothing of that name: the field stays, to say it otherwise)
                match pick.and_then(|i| res.get(i)) {
                    Some(r) => {
                        self.close_prompt();
                        self.send(r.1);
                    }
                    None => self.toast(self.t().no_such_name),
                }
            }
            PromptKind::SheetTags(d, f) => {
                self.close_prompt();
                let tags = clean_tags(&p.text);
                if d < self.store.dice.len() && self.store.dice[d].faces[f].tags != tags {
                    self.checkpoint(0);
                    self.store.dice[d].faces[f].tags = tags;
                    self.store.touch();
                }
            }
            PromptKind::SheetName(d, f) => {
                self.close_prompt();
                let title = crate::app::clean_name(&p.text);
                if d < self.store.dice.len() && self.store.dice[d].faces[f].title != title {
                    self.checkpoint(0);
                    self.store.dice[d].faces[f].title = title;
                    self.store.touch();
                }
            }
            PromptKind::DieName(d) => {
                self.close_prompt();
                let name = crate::app::clean_name(&p.text);
                if d < self.store.dice.len() && self.store.dice[d].name != name {
                    self.checkpoint(0);
                    self.store.dice[d].name = name;
                    self.store.touch();
                }
            }
            PromptKind::NewDie(to) => {
                self.close_prompt();
                self.make_die(to, crate::app::clean_name(&p.text));
            }
            PromptKind::Me => {
                self.close_prompt();
                // (a name of one line, and not an endless one)
                self.me = p.text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
                host::set_me(&self.me);
                crate::query::set_me(&self.me);
                // (lists that ask for `creator:me` are made anew)
                self.forget_layouts();
                host::frame();
            }
            PromptKind::Name(g) => {
                self.close_prompt();
                self.checkpoint(0);
                let old = self.store.sketches.get(&g).map(|s| s.name.clone()).unwrap_or_default();
                let new = p.text.trim().to_string();
                if let Some(s) = self.store.sketches.get_mut(&g) {
                    s.name = new.clone();
                }
                self.store.touch();
                let n = self.rename(&old, &new, None);
                if n > 0 {
                    self.toast(&i18n::fill(self.t().relinked, &n.to_string()));
                }
            }
        }
    }

    // ------------------------------------------------------------ following links

    /// Land on one of the things a filter finds (all notes, if it says nothing):
    /// whichever the die says - but not where it has landed of late, as long as there
    /// is somewhere else, and never on the program's own source.
    pub fn roll(&mut self, filter: &str) {
        self.sync_index();
        let here = self.edit.as_ref().map(|e| (e.die, e.face, e.id)).unwrap_or((usize::MAX, usize::MAX, 0));
        let rows = crate::query::list(&self.store, &format!("{filter} limit:20000"), here, &self.facts);
        let mut names: Vec<String> = rows.lines().filter_map(|l| l.strip_prefix("[[")?.split_once('|').map(|x| x.0.to_string())).collect();
        names.retain(|n| match self.index.resolve(n) {
            Some(Target::Block { die, face, id, .. }) => self.store.block(die, face, id).is_some_and(|b| !b.text.starts_with("![[$:/") && !b.text.trim().is_empty()),
            Some(_) => true,
            None => false,
        });
        names.dedup();
        if names.is_empty() {
            self.toast(self.t().nothing_to_roll);
            return;
        }
        self.rolled.retain(|n| names.contains(n));
        if self.rolled.len() >= names.len() {
            // (it has been everywhere: only where it lies now is left out)
            self.rolled.drain(..self.rolled.len() - 1.min(names.len() - 1));
        }
        let pool: Vec<&String> = names.iter().filter(|n| !self.rolled.contains(n)).collect();
        // (how the die lies comes of the moment it is thrown)
        if self.rng == 0 {
            self.rng = self.now.to_bits() ^ 0x9e37_79b9_7f4a_7c15;
        }
        self.rng ^= self.now.to_bits().rotate_left(17);
        for shift in [13, 7, 17] {
            self.rng ^= if shift == 7 { self.rng >> 7 } else { self.rng << shift };
        }
        let name = pool[(self.rng >> 11) as usize % pool.len()].clone();
        self.rolled.push(name.clone());
        if let Some(t) = self.index.resolve(&name) {
            self.blur();
            if !self.go_to(&t) {
                self.toast(self.t().not_on_sheet);
            }
        }
    }

    /// On a board, a thing goes to another column: where it is written, the tag of the one
    /// column becomes that of the other. `what` names a note (`^b12`) or the line of a
    /// task in it (`^b12.340`).
    pub fn board_move(&mut self, what: &str, from: &str, to: &str) -> bool {
        self.sync_index();
        if self.store.ro {
            self.toast(self.t().read_only);
            return false;
        }
        let Some(Target::Block { die, face, id, off }) = self.index.resolve(what) else { return false };
        if self.is_editing(id) {
            self.blur();
        }
        let Some(text) = self.store.block(die, face, id).map(|b| b.text.clone()) else { return false };
        // (a task: its own line; a note: wherever in it the tag is written)
        let (s, e) = if what.contains('.') {
            let s = (off as usize).min(text.len());
            (s, text[s..].find('\n').map(|i| s + i).unwrap_or(text.len()))
        } else {
            (0, text.len())
        };
        let Some((a, b)) = crate::query::tag_at(&text, from, s, e) else { return false };
        self.checkpoint(0);
        self.store.set_text(die, face, id, &format!("{}#{}{}", &text[..a], to, &text[b..]));
        self.forget_layouts();
        self.sync_index();
        host::frame();
        true
    }

    pub fn follow(&mut self, name: &str, from: Option<(usize, usize, u32)>) {
        let at = self.hover;
        self.follow_at(name, from, at);
    }

    /// Go where a link leads. `at` is where on the screen it is: where several notes bear
    /// its name, they are laid out there to choose from.
    fn follow_at(&mut self, name: &str, from: Option<(usize, usize, u32)>, at: (f64, f64)) {
        if name.starts_with("http://") || name.starts_with("https://") {
            host::open(name);
            return;
        }
        if let Some((id, to)) = mark::book_link(name) {
            let (id, to) = (id.to_string(), to.to_string());
            self.go_book(&id, &to);
            return;
        }
        // (a roll of the die, and a step on a board, are links that do something)
        if let Some(filter) = crate::query::rolled_filter(name) {
            self.roll(&filter);
            return;
        }
        if let Some(step) = name.strip_prefix('⇄') {
            let mut w = step.split_whitespace();
            if let (Some(what), Some(a), Some(b)) = (w.next(), w.next(), w.next()) {
                self.board_move(what, a, b);
            }
            return;
        }
        self.sync_index();
        if !self.index.shared_by(name).is_empty() {
            self.blur();
            self.sel = Sel::default();
            self.several = Some(Several { name: name.trim().to_string(), at, pick: 0 });
            host::frame();
            return;
        }
        match self.index.resolve(name) {
            Some(t) => {
                self.blur();
                if !self.go_to(&t) {
                    self.toast(self.t().not_on_sheet);
                }
            }
            None if name.starts_with('^') || name.starts_with("$:/") => self.toast(self.t().no_such_name),
            // (a tag that only marks its notes: show the notes that bear it)
            None if mark::marker_tag(name) => self.open_prompt(PromptKind::Find, &format!("#{}", name.trim())),
            None => self.make_note(name, from),
        }
    }

    /// Follow a link into another notebook: the launcher or the app opens it, where the link leads.
    /// (Opened in a browser alone there is nobody to open it: that is said.)
    pub fn go_book(&mut self, id: &str, to: &str) {
        if id == self.store.book || (self.library.here && id == self.library.me) {
            // (a link into this very notebook)
            if to.is_empty() {
                self.go_deep("");
            } else {
                let to = to.to_string();
                self.follow(&to, None);
            }
        } else if !self.library.here {
            // (nobody has told of a folder - a browser alone: the file that was last known to be that notebook
            // is opened beside this one, if any is known. Or nobody has told of it *yet*, in a notebook just
            // opened: the page knows whether it still waits for that answer, and then asks the folder itself.
            // Where the link leads nowhere, it says so: see `library_says`, "nowhere")
            let file = self.store.beside.get(id).cloned().unwrap_or_default();
            self.blur();
            host::library(4, &format!("{file}\t{to}\t{id}"));
        } else if !self.library.books.iter().any(|b| b.id == id) {
            self.toast(self.t().no_such_book);
        } else {
            self.blur();
            host::library(1, &format!("{id}\t{to}"));
        }
    }

    /// Go to what an address says after its `#go=`: a note (`^b12`, or a name), a sheet (`§^b12`: the sheet that
    /// note lies on; `§3.2`: sheet 2 of die 3), a die (`⬡^b12`, `⬡3`: its first sheet that holds something) - or,
    /// with nothing, the first sheet. What is not there is not made: nothing happens.
    pub fn go_deep(&mut self, what: &str) {
        self.sync_index();
        let what = what.trim();
        let face_of = |app: &Self, s: &str| -> Option<(usize, usize)> {
            if s.starts_with('^') {
                return match app.index.resolve(s)? {
                    Target::Block { die, face, .. } | Target::Sketch { die, face, .. } => Some((die, face)),
                    Target::Face { die, face } => Some((die, face)),
                    Target::Source(_) => None,
                };
            }
            let mut p = s.split('.');
            let d: usize = p.next()?.trim().parse().ok()?;
            let f: usize = p.next().map(|f| f.trim().parse().ok()).unwrap_or(Some(usize::MAX))?;
            (d < app.store.dice.len()).then_some((d, f))
        };
        let t = if what.is_empty() {
            let d = self.store.origin.min(self.store.dice.len().saturating_sub(1));
            Some(Target::Face { die: d, face: 0 })
        } else if let Some(s) = what.strip_prefix('§') {
            face_of(self, s).filter(|f| f.1 < 6).map(|(die, face)| Target::Face { die, face })
        } else if let Some(s) = what.strip_prefix('⬡') {
            face_of(self, s).map(|(die, face)| {
                let face = if s.starts_with('^') && face < 6 { face } else { (0..6).find(|&f| !self.store.dice[die].faces[f].blocks.is_empty()).unwrap_or(0) };
                Target::Face { die, face }
            })
        } else {
            self.index.resolve(what)
        };
        self.close_prompt();
        self.map = false;
        self.review = None;
        if let Some(t) = t {
            self.blur();
            if !self.go_to(&t) {
                self.toast(self.t().not_on_sheet);
            }
        }
        host::frame();
    }

    /// One of the notes that bear a name has been chosen.
    fn several_go(&mut self, i: usize) {
        let Some(sv) = self.several.take() else { return };
        self.sync_index();
        let Some(t) = self.index.shared_by(&sv.name).get(i).copied() else { return };
        if !self.go_to(&t) {
            self.toast(self.t().not_on_sheet);
        }
    }

    fn follow_thread(&mut self, i: usize, x: f64, y: f64) {
        let Some(t) = self.threads.get(i) else { return };
        let back = t.back;
        let Some(l) = self.index.links.get(t.link).cloned() else { return };
        if let (true, Some(to)) = (back, l.to) {
            self.follow_back(to);
            return;
        }
        // the line of a link leads where the link leads, wherever it is taken hold of
        // (the way back is the mark at the far corner of the note it arrives at)
        let _ = (x, y);
        let origin = match l.from {
            Origin::Block { id, .. } => Target::Block { die: l.die, face: l.face, id, off: 0 },
            Origin::Sketch { g } => Target::Sketch { die: l.die, face: l.face, g },
        };
        let to = l.to.unwrap_or(origin);
        self.blur();
        self.go_to(&to);
    }

    /// The mark of links from elsewhere was clicked: go to the note that links
    /// here - or, when several do, lay them out to choose from.
    fn follow_back(&mut self, to: Target) {
        self.sync_index();
        let to = match to {
            Target::Block { die, face, id, .. } => Target::Block { die, face, id, off: 0 },
            other => other,
        };
        let mut origins: Vec<Target> = Vec::new();
        for li in self.index.backlinks(&to) {
            let l = &self.index.links[li];
            let o = match l.from {
                Origin::Block { id, .. } => Target::Block { die: l.die, face: l.face, id, off: 0 },
                Origin::Sketch { g } => Target::Sketch { die: l.die, face: l.face, g },
            };
            if !o.same(&to) && !origins.iter().any(|x| x.same(&o)) {
                origins.push(o);
            }
        }
        self.blur();
        self.sel = Sel::default();
        match origins.len() {
            0 => {}
            1 => {
                self.go_to(&origins[0]);
            }
            _ => self.backs = Some(to),
        }
    }

    /// A file has been put into the notebook (dropped, pasted or chosen): write
    /// the line that shows it, where it was dropped or, without such a place, on
    /// a free spot of the sheet in front.
    pub fn attached(&mut self, name: &str, at: Option<(f64, f64)>) {
        if self.store.ro {
            self.toast(self.t().read_only);
            return;
        }
        let line = format!("![]({})", name.replace(' ', "%20"));
        self.blur();
        self.sel = Sel::default();
        let dropped = at.map(|(x, y)| self.pick(x, y)).filter(|p| p.face.is_some() && !p.in_pip);
        self.checkpoint(0);
        let (die, f, a, b, size) = match dropped {
            Some(p) => {
                let (f, a, b) = p.face.unwrap_or((0, 0.5, 0.5));
                let size = (16.0 / p.fr.k).clamp(1e-10, 0.05);
                (self.realize(&p), f, a, b, size)
            }
            None => {
                let d = self.die_in_view();
                let fr = self.frame_of(d);
                let f = Self::facing(&fr.m).0;
                let size = (16.0 / fr.k).clamp(1e-10, 0.05);
                let (a, b) = self.free_spot(d, f, 18.0 * size, 13.0 * size, (0.08, 0.08));
                (d, f, a, b, size)
            }
        };
        let w = (18.0 * size).min(0.97 - a).max(6.0 * size);
        self.store.add_block(die, f, a.min(0.97 - w).max(0.0), b, w, size, &line);
        self.sync_index();
        self.toast(&i18n::fill(self.t().attached, name));
        host::frame();
    }

    /// Words have been dropped on the paper - marked on a page of the web, say, and
    /// dragged here: they are a note where they were let go, as large and as wide as
    /// one begun there by a click. Where no sheet is under them, on a free spot of the
    /// sheet in front.
    pub fn dropped_text(&mut self, text: &str, at: Option<(f64, f64)>) {
        if self.store.ro {
            self.toast(self.t().read_only);
            return;
        }
        // (lines as the notebook keeps them, and no more empty ones than part paragraphs)
        let mut words = String::new();
        let mut gaps = 0;
        for line in text.replace("\r\n", "\n").replace('\r', "\n").trim().lines() {
            let line = line.trim_end();
            gaps = if line.trim().is_empty() { gaps + 1 } else { 0 };
            if gaps < 2 {
                words.push_str(line);
                words.push('\n');
            }
        }
        let words = words.trim_end();
        if words.is_empty() {
            return;
        }
        self.blur();
        self.sel = Sel::default();
        // (begun as a click begins a note, whatever tool is in hand)
        let mut spot = None;
        if let Some(at) = at {
            let p = self.pick(at.0, at.1);
            spot = p.face;
            let tool = std::mem::replace(&mut self.tool, Tool::Write);
            self.click_paper(p);
            self.tool = tool;
        }
        match self.edit.as_ref().map(|e| (e.die, e.face, e.id)) {
            Some((d, f, id)) => {
                // (let go over a note, they are not written across it: they lie below it,
                // or as near to there as the sheet has room)
                let mut under = None;
                if let Some((_, a, b)) = spot.filter(|h| h.0 == f) {
                    for bi in 0..self.store.dice[d].faces[f].blocks.len() {
                        if self.store.dice[d].faces[f].blocks[bi].id == id {
                            continue;
                        }
                        let r = self.block_box(d, f, bi);
                        if a >= r.0 && a <= r.0 + r.2 && b >= r.1 && b <= r.1 + r.3 {
                            under = Some(r);
                            break;
                        }
                    }
                }
                if let (Some(r), Some((w, size))) = (under, self.store.block(d, f, id).map(|b| (b.w, b.size))) {
                    let lines = words.lines().count() as f64 + 1.0;
                    let (x, y) = self.free_spot(d, f, w.min(0.9), (lines * 1.5 * size).min(0.5), (r.0, r.1 + r.3 + 1.6 * size));
                    if let Some(bl) = self.store.block_mut(d, f, id) {
                        (bl.x, bl.y) = (x, y);
                    }
                }
                self.store.set_text(d, f, id, words);
                self.blur();
            }
            None => {
                let d = self.die_in_view();
                let fr = self.frame_of(d);
                let f = Self::facing(&fr.m).0;
                let size = self.usual_size().unwrap_or((17.0 / fr.k).clamp(1e-10, 0.09));
                let w = 28.0 * size;
                let (a, b) = self.free_spot(d, f, w, 6.0 * size, (0.08, 0.08));
                self.checkpoint(0);
                self.store.add_block(d, f, a.min(0.97 - w).max(0.0), b, w, size, words);
            }
        }
        self.sync_index();
        host::frame();
    }

    /// A place on a sheet where a new note of the given size would not sit on anything.
    pub fn free_spot(&mut self, d: usize, f: usize, w: f64, h: f64, prefer: (f64, f64)) -> (f64, f64) {
        let _ = f;
        let mut taken: Vec<(f64, f64, f64, f64)> = Vec::new();
        for bi in 0..self.store.dice[d].faces[f].blocks.len() {
            let lay = self.layout_for(d, f, bi, false);
            let b = &self.store.dice[d].faces[f].blocks[bi];
            let unit = b.size / EM;
            taken.push((b.x, b.y, b.x + lay.w.max(EM) * unit, b.y + self.seen(d, f, bi, lay.h).h * unit));
        }
        taken.extend(self.store.dice[d].faces[f].strokes.iter().map(|s| s.bbox()));
        let m = h * 0.12;
        let ok = |x: f64, y: f64| {
            x >= 0.03 && y >= 0.03 && x + w <= 0.97 && y + h <= 0.97 && !taken.iter().any(|r| x < r.2 + m && x + w > r.0 - m && y < r.3 + m && y + h > r.1 - m)
        };
        if ok(prefer.0, prefer.1) {
            return prefer;
        }
        let mut best: Option<(f64, f64, f64)> = None;
        for j in 0..40 {
            for i in 0..40 {
                let (x, y) = (0.03 + i as f64 * 0.0235, 0.03 + j as f64 * 0.0235);
                if ok(x, y) {
                    let dist = (x - prefer.0).hypot(y - prefer.1);
                    if best.map(|b| dist < b.2).unwrap_or(true) {
                        best = Some((x, y, dist));
                    }
                }
            }
        }
        best.map(|b| (b.0, b.1)).unwrap_or((prefer.0.clamp(0.03, (0.97 - w).max(0.03)), prefer.1.clamp(0.03, 0.9)))
    }

    /// Start the note that a dangling link has been promising.
    pub fn make_note(&mut self, name: &str, from: Option<(usize, usize, u32)>) {
        self.blur();
        let near = from.and_then(|(d, f, id)| self.store.block_at(d, f, id).map(|bi| (d, f, bi)));
        let (d, f, x, y, w, size) = match near {
            Some((d, f, bi)) => {
                let lay = self.layout_for(d, f, bi, false);
                let (bx, by, bw, size) = {
                    let b = &self.store.dice[d].faces[f].blocks[bi];
                    (b.x, b.y, b.w, b.size)
                };
                let w = bw.min(24.0 * size);
                let shown = self.seen(d, f, bi, lay.h).h;
                let (x, y) = self.free_spot(d, f, w, 6.0 * size, (bx, by + shown * size / EM + 1.6 * size));
                (d, f, x, y, w, size)
            }
            None => {
                let mut f = 0;
                for i in 1..6 {
                    if self.cam.m.mul_v(FN[i]).z > self.cam.m.mul_v(FN[f]).z {
                        f = i;
                    }
                }
                let size = (17.0 / self.cam.k).clamp(1e-10, 0.03);
                let w = (26.0 * size).min(0.9);
                let (a, b) = self.paper_pos(self.base, f, self.w / 2.0, self.h / 2.0);
                let (x, y) = self.free_spot(self.base, f, w, 6.0 * size, (a.clamp(0.05, 0.9) - w / 2.0, b.clamp(0.05, 0.9)));
                (self.base, f, x, y, w, size)
            }
        };
        self.checkpoint(0);
        // (a note may be the template for notes of such a name)
        let text = match crate::query::template_for(&self.store, name, &host::today()) {
            Some(body) if !body.is_empty() => format!("# {name}\n{body}\n"),
            _ => format!("# {name}\n"),
        };
        let id = self.store.add_block(d, f, x, y, w, size, &text);
        self.sync_index();
        self.go_to(&Target::Block { die: d, face: f, id, off: 0 });
        self.focus_block(d, f, id, text.len(), text.len());
    }

    // ------------------------------------------------------------ selecting

    fn select_stroke(&mut self, d: usize, f: usize, id: u32) {
        let face = &self.store.dice[d].faces[f];
        let g = face.strokes.iter().find(|s| s.id == id).map(|s| s.g).unwrap_or(0);
        let strokes = if g != 0 { face.strokes.iter().filter(|s| s.g == g).map(|s| s.id).collect() } else { vec![id] };
        self.sel = Sel { die: d, face: f, strokes, ..Default::default() };
    }

    fn tap_select(&mut self, x: f64, y: f64) {
        self.blur();
        self.sel = Sel::default();
        let p = self.pick(x, y);
        let Some((f, a, b)) = p.face else { return };
        if !p.virt.is_empty() {
            return;
        }
        match self.hit_content(p.real, f, a, b, p.fr.k) {
            CHit::Block { id, .. } | CHit::Grip { id, .. } | CHit::MediaGrip { id, .. } => self.sel = Sel { die: p.real, face: f, blocks: vec![id], ..Default::default() },
            CHit::Stroke { id } => self.select_stroke(p.real, f, id),
            CHit::None => {}
        }
    }

    /// A loop has been drawn on screen: select the ink and the words inside it.
    fn finish_lasso(&mut self, pts: Vec<(f64, f64)>, x: f64, y: f64) {
        let mut bb = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for p in &pts {
            bb = (bb.0.min(p.0), bb.1.min(p.1), bb.2.max(p.0), bb.3.max(p.1));
        }
        if pts.len() < 3 || (bb.2 - bb.0).max(bb.3 - bb.1) < 6.0 {
            self.tap_select(x, y);
            return;
        }
        self.blur();
        let mut best: Option<(Sel, usize)> = None;
        for (d, fr) in self.frames.clone() {
            if fr.k < 30.0 || d >= self.store.dice.len() {
                continue;
            }
            for f in 0..6 {
                if fr.m.mul_v(FN[f]).z <= 0.02 {
                    continue;
                }
                let aff = self.face_aff(&fr, f);
                let inside = |a: f64, b: f64| {
                    let (sx, sy) = aff.apply(a, b);
                    sx >= bb.0 && sx <= bb.2 && sy >= bb.1 && sy <= bb.3 && point_in_poly(sx, sy, &pts)
                };
                let mut s = Sel { die: d, face: f, ..Default::default() };
                let mut n = 0;
                for st in &self.store.dice[d].faces[f].strokes {
                    let step = (st.pts.len() / 48).max(1);
                    let (mut hit, mut cnt) = (0, 0);
                    for i in (0..st.pts.len()).step_by(step) {
                        let (a, b) = st.pt(i);
                        cnt += 1;
                        if inside(a, b) {
                            hit += 1;
                        }
                    }
                    if cnt > 0 && hit * 10 >= cnt * 6 {
                        s.strokes.push(st.id);
                        n += 1;
                    }
                }
                for bi in 0..self.store.dice[d].faces[f].blocks.len() {
                    let lay = self.layout_for(d, f, bi, false);
                    let (id, bx, by, unit) = {
                        let b = &self.store.dice[d].faces[f].blocks[bi];
                        (b.id, b.x, b.y, b.size / EM)
                    };
                    // every word: its source range, and whether the loop caught it
                    let mut words: Vec<(u32, u32, bool)> = Vec::new();
                    // (of a long note, what shows)
                    let sn = self.seen(d, f, bi, lay.h);
                    let by = by - sn.at * unit;
                    for it in &lay.items {
                        if sn.long && (it.y < sn.at || it.y - it.px > sn.at + sn.h) {
                            continue;
                        }
                        let cy = by + (it.y - it.px * 0.3) * unit;
                        match it.kind {
                            Kind::Text if it.exact => {
                                let mut at = 0;
                                for word in it.text.split_inclusive(char::is_whitespace) {
                                    let core = word.trim_end();
                                    if !core.is_empty() {
                                        let x0 = self.meas.raw(it.style & 7, it.px, &it.text[..at]);
                                        let x1 = self.meas.raw(it.style & 7, it.px, &it.text[..at + core.len()]);
                                        let mid = (x0 + x1) / 2.0;
                                        let cx = bx + (if it.rtl { it.x + it.w - mid } else { it.x + mid }) * unit;
                                        words.push((it.s + at as u32, it.s + (at + core.len()) as u32, inside(cx, cy)));
                                    }
                                    at += word.len();
                                }
                            }
                            Kind::Text if !it.text.trim().is_empty() => {
                                words.push((it.s, it.e, inside(bx + (it.x + it.w / 2.0) * unit, cy)));
                            }
                            Kind::Sketch { h, .. } => {
                                words.push((it.s, it.e, inside(bx + (it.x + it.w / 2.0) * unit, by + (it.y + h / 2.0) * unit)));
                            }
                            _ => {}
                        }
                    }
                    let got = words.iter().filter(|w| w.2).count();
                    if got == 0 {
                        continue;
                    }
                    n += got;
                    if got == words.len() {
                        s.blocks.push(id);
                        continue;
                    }
                    let mut run: Option<(u32, u32)> = None;
                    for w in &words {
                        if w.2 {
                            run = Some(match run {
                                Some(r) => (r.0.min(w.0), r.1.max(w.1)),
                                None => (w.0, w.1),
                            });
                        } else if let Some(r) = run.take() {
                            s.ranges.push((id, r.0, r.1));
                        }
                    }
                    if let Some(r) = run {
                        s.ranges.push((id, r.0, r.1));
                    }
                }
                if n > 0 && best.as_ref().map(|b| n > b.1).unwrap_or(true) {
                    best = Some((s, n));
                }
            }
        }
        self.sel = best.map(|b| b.0).unwrap_or_default();
    }

    fn move_sel(&mut self, da: f64, db: f64) {
        let s = self.sel.clone();
        let Some(die) = self.store.dice.get_mut(s.die) else { return };
        let face = &mut die.faces[s.face];
        for st in face.strokes.iter_mut().filter(|st| s.strokes.contains(&st.id)) {
            st.ox += da;
            st.oy += db;
        }
        for b in face.blocks.iter_mut().filter(|b| s.blocks.contains(&b.id)) {
            b.x += da;
            b.y += db;
        }
        self.store.touch();
    }

    /// The selected words as plain text, for the clipboard.
    fn sel_text(&self) -> String {
        let s = &self.sel;
        let mut out: Vec<String> = Vec::new();
        let Some(die) = self.store.dice.get(s.die) else { return String::new() };
        for b in &die.faces[s.face].blocks {
            if s.blocks.contains(&b.id) {
                out.push(b.text.clone());
            }
            for r in s.ranges.iter().filter(|r| r.0 == b.id) {
                if let Some(t) = b.text.get(r.1 as usize..r.2 as usize) {
                    out.push(t.to_string());
                }
            }
        }
        out.join("\n")
    }

    // ------------------------------------------------------------ doing things to the selection

    pub fn op(&mut self, op: Op) {
        match op {
            Op::Bold => self.wrap("**", "**"),
            Op::Ital => self.wrap("*", "*"),
            Op::Strike => self.wrap("~~", "~~"),
            Op::Mark => self.wrap("==", "=="),
            Op::Code => self.wrap("`", "`"),
            Op::Link => self.wrap("[[", "]]"),
            Op::Connect => self.begin_connect(),
            Op::Extract => self.extract(),
            Op::Bigger => self.scale_sel(1.2),
            Op::Smaller => self.scale_sel(1.0 / 1.2),
            Op::Name => self.name_sel(),
            Op::CopyRef => self.copy_ref(),
            Op::Pin => self.pin_sel(),
            Op::Delete => self.delete_sel(),
            Op::Copy => self.copy_sel(false),
            Op::Cut => self.copy_sel(true),
            Op::Send => {
                if self.store.ro {
                    self.toast(self.t().read_only);
                } else {
                    self.open_prompt(PromptKind::Send, "");
                }
            }
        }
        self.sync_index();
        host::frame();
    }

    /// The stretches of text that an operation applies to: (block, from, to, came from a range).
    fn text_targets(&self) -> (usize, usize, Vec<(u32, usize, usize, bool)>) {
        if let Some(e) = &self.edit {
            return (e.die, e.face, vec![(e.id, e.s, e.e, true)]);
        }
        let s = &self.sel;
        let mut out: Vec<(u32, usize, usize, bool)> = s.ranges.iter().map(|r| (r.0, r.1 as usize, r.2 as usize, true)).collect();
        for &id in &s.blocks {
            if let Some(b) = self.store.block(s.die, s.face, id) {
                out.extend(content_ranges(&b.text).into_iter().map(|r| (id, r.0, r.1, false)));
            }
        }
        (s.die, s.face, out)
    }

    fn wrap(&mut self, open: &str, close: &str) {
        let (d, f, mut rs) = self.text_targets();
        if rs.is_empty() {
            return;
        }
        self.checkpoint(0);
        rs.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
        let mut done: Vec<(u32, u32, u32)> = Vec::new();
        for (id, s, e, ranged) in rs {
            let Some(mut t) = self.store.block(d, f, id).map(|b| b.text.clone()) else { continue };
            if e > t.len() || !t.is_char_boundary(s) || !t.is_char_boundary(e) {
                continue;
            }
            let before = t.len() as i64;
            let (ns, ne) = toggle_wrap(&mut t, s, e, open, close);
            let delta = t.len() as i64 - before;
            self.store.set_text(d, f, id, &t);
            if self.is_editing(id) {
                if let Some(ed) = &mut self.edit {
                    ed.s = ns;
                    ed.e = ne;
                    ed.back = false;
                }
                host::edit(&t, ns, ne);
            } else if ranged {
                for r in done.iter_mut().filter(|r| r.0 == id) {
                    r.1 = (r.1 as i64 + delta) as u32;
                    r.2 = (r.2 as i64 + delta) as u32;
                }
                done.push((id, ns as u32, ne as u32));
            }
        }
        if self.edit.is_none() {
            self.sel.ranges = done;
        }
    }

    /// Gather strokes into one sketch, so that they can carry a name and links.
    fn group(&mut self, d: usize, f: usize, ids: &[u32]) -> u32 {
        let face = &self.store.dice[d].faces[f];
        let gs: Vec<u32> = face.strokes.iter().filter(|s| ids.contains(&s.id)).map(|s| s.g).collect();
        if let Some(&g) = gs.first() {
            let whole = face.strokes.iter().filter(|s| s.g == g).count() == gs.len();
            if g != 0 && whole && gs.iter().all(|&x| x == g) && self.store.sketches.contains_key(&g) {
                return g;
            }
        }
        let g = self.store.id();
        for s in self.store.dice[d].faces[f].strokes.iter_mut().filter(|s| ids.contains(&s.id)) {
            s.g = g;
        }
        self.store.sketches.insert(g, Sketch::default());
        self.prune_sketches();
        self.store.touch();
        g
    }

    /// Forget sketches whose last stroke is gone.
    fn prune_sketches(&mut self) {
        let mut alive: Vec<u32> = Vec::new();
        for d in &self.store.dice {
            for f in &d.faces {
                alive.extend(f.strokes.iter().map(|s| s.g).filter(|&g| g != 0));
            }
        }
        self.store.sketches.retain(|g, _| alive.contains(g));
    }

    fn begin_connect(&mut self) {
        let c = if let Some(e) = self.edit.clone().filter(|e| e.s != e.e) {
            Connect { die: e.die, face: e.face, ranges: vec![(e.id, e.s as u32, e.e as u32)], blocks: vec![], strokes: vec![] }
        } else if !self.sel.is_empty() {
            let s = self.sel.clone();
            Connect { die: s.die, face: s.face, ranges: s.ranges, blocks: s.blocks, strokes: s.strokes }
        } else {
            return;
        };
        self.blur();
        self.sel = Sel::default();
        self.connect = Some(c);
    }

    /// The name under which a block can be linked to: its heading, or else its number.
    fn name_of_block(&self, d: usize, f: usize, id: u32) -> Option<String> {
        let b = self.store.block(d, f, id)?;
        let sc = mark::scan(&b.text);
        match sc.heads.first() {
            Some((_, title, 0)) if !title.is_empty() && self.index.shared_by(title).is_empty() && matches!(self.index.resolve(title), Some(Target::Block { id: i, .. }) if i == id) => Some(title.clone()),
            _ => Some(format!("^b{id}")),
        }
    }

    fn finish_connect(&mut self, x: f64, y: f64) {
        let Some(c) = self.connect.take() else { return };
        self.sync_index();
        let p = self.pick(x, y);
        let mut name: Option<String> = None;
        let mut target_block = 0;
        if let (Some((f, a, b)), true) = (p.face, p.virt.is_empty()) {
            match self.hit_content(p.real, f, a, b, p.fr.k) {
                CHit::Block { id, .. } | CHit::Grip { id, .. } | CHit::MediaGrip { id, .. } => {
                    name = self.name_of_block(p.real, f, id);
                    target_block = id;
                }
                CHit::Stroke { id } => {
                    let ids: Vec<u32> = {
                        let face = &self.store.dice[p.real].faces[f];
                        let g = face.strokes.iter().find(|s| s.id == id).map(|s| s.g).unwrap_or(0);
                        if g != 0 { face.strokes.iter().filter(|s| s.g == g).map(|s| s.id).collect() } else { vec![id] }
                    };
                    self.checkpoint(0);
                    let g = self.group(p.real, f, &ids);
                    let n = self.store.sketches.get(&g).map(|s| s.name.trim().to_string()).unwrap_or_default();
                    name = Some(if n.is_empty() { format!("^s{g}") } else { n });
                }
                CHit::None => {}
            }
        }
        let Some(name) = name else {
            self.toast(self.t().nothing_to_link);
            return;
        };
        self.checkpoint(0);
        let mut made = 0;
        let mut rs = c.ranges.clone();
        rs.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
        for (id, s, e) in rs {
            if id == target_block {
                continue;
            }
            let Some(mut t) = self.store.block(c.die, c.face, id).map(|b| b.text.clone()) else { continue };
            let (s, e) = (s as usize, e as usize);
            let Some(words) = t.get(s..e).map(|w| w.to_string()) else { continue };
            let link = if words.trim().eq_ignore_ascii_case(&name) { format!("[[{name}]]") } else { format!("[[{name}|{}]]", words.replace(['[', ']', '|'], "")) };
            t.replace_range(s..e, &link);
            self.store.set_text(c.die, c.face, id, &t);
            made += 1;
        }
        for id in &c.blocks {
            if *id == target_block {
                continue;
            }
            let Some(mut t) = self.store.block(c.die, c.face, *id).map(|b| b.text.clone()) else { continue };
            match name.strip_prefix('^') {
                Some(r) => t.push_str(&format!("\n(({r}))")),
                None => t.push_str(&format!("\n[[{name}]]")),
            }
            self.store.set_text(c.die, c.face, *id, &t);
            made += 1;
        }
        if !c.strokes.is_empty() {
            let g = self.group(c.die, c.face, &c.strokes);
            if let Some(s) = self.store.sketches.get_mut(&g) {
                if !s.links.contains(&name) {
                    s.links.push(name.clone());
                }
            }
            self.store.touch();
            made += 1;
        }
        self.toast(if made > 0 { self.t().connected } else { self.t().self_link });
    }

    /// Move the selected words into a note of their own, and leave a link behind.
    fn extract(&mut self) {
        let (d, f, rs) = self.text_targets();
        let Some(&(id, s, e, _)) = rs.first() else { return };
        if rs.len() != 1 || s >= e {
            return;
        }
        let Some(text) = self.store.block(d, f, id).map(|b| b.text.clone()) else { return };
        let Some(words) = text.get(s..e).map(|w| w.trim().to_string()) else { return };
        let title = first_line(&words, 48).trim_end_matches('…').trim().to_string();
        if title.is_empty() {
            return;
        }
        self.sync_index();
        if self.index.resolve(&title).is_some() {
            self.toast(self.t().note_exists);
            return;
        }
        let rest = words.split_once('\n').map(|x| x.1.trim().to_string()).unwrap_or_default();
        let (body, stub) = if rest.is_empty() { (format!("# {title}\n"), format!("[[{title}]]")) } else { (format!("# {title}\n{rest}"), format!("![[{title}]]")) };
        self.blur();
        self.checkpoint(0);
        let Some(bi) = self.store.block_at(d, f, id) else { return };
        let lay = self.layout_for(d, f, bi, false);
        let (bx, by, bw, size) = {
            let b = &self.store.dice[d].faces[f].blocks[bi];
            (b.x, b.y, b.w, b.size)
        };
        let w = bw.min(24.0 * size);
        let lines = body.lines().count() as f64 + 2.0;
        let shown = self.seen(d, f, bi, lay.h).h;
        let (x, y) = self.free_spot(d, f, w, lines * 1.5 * size, (bx, by + shown * size / EM + 1.6 * size));
        let mut t = text.clone();
        t.replace_range(s..e, &stub);
        self.store.set_text(d, f, id, &t);
        self.store.add_block(d, f, x, y, w, size, &body);
        self.sel = Sel::default();
    }

    fn scale_sel(&mut self, k: f64) {
        self.scale_sel_by(k);
    }

    fn scale_sel_by(&mut self, k: f64) {
        let Some(bb) = self.sel_bbox() else { return };
        let (cx, cy) = ((bb.0 + bb.2) / 2.0, (bb.1 + bb.3) / 2.0);
        self.checkpoint(0x2_0000_0000);
        let s = self.sel.clone();
        let face = &mut self.store.dice[s.die].faces[s.face];
        for st in face.strokes.iter_mut().filter(|st| s.strokes.contains(&st.id)) {
            st.ox = cx + (st.ox - cx) * k;
            st.oy = cy + (st.oy - cy) * k;
            st.q *= k;
            st.w *= k;
        }
        for b in face.blocks.iter_mut().filter(|b| s.blocks.contains(&b.id)) {
            b.x = cx + (b.x - cx) * k;
            b.y = cy + (b.y - cy) * k;
            b.size *= k;
            b.w *= k;
        }
        self.store.touch();
    }

    fn name_sel(&mut self) {
        let s = self.sel.clone();
        if s.strokes.is_empty() {
            return;
        }
        self.checkpoint(0);
        let g = self.group(s.die, s.face, &s.strokes);
        let name = self.store.sketches.get(&g).map(|k| k.name.clone()).unwrap_or_default();
        self.open_prompt(PromptKind::Name(g), &name);
    }

    /// The notes or words chosen go to the clipboard, as words - and whole notes are
    /// remembered here as they lie, to be put down again as they were. Cut, they leave
    /// their sheet. (Ink stays where it is: it is not taken along.)
    fn copy_sel(&mut self, cut: bool) {
        let s = self.sel.clone();
        let text = self.sel_text();
        if text.trim().is_empty() || s.die >= self.store.dice.len() {
            return;
        }
        if cut && self.store.ro {
            self.toast(self.t().read_only);
            return;
        }
        // (whole notes, and nothing but whole notes: they keep their shape. Words out of
        // notes are words, and make a note of their own where they are put down)
        let mut notes = Vec::new();
        let mut bb: Option<(f64, f64, f64, f64)> = None;
        if s.ranges.is_empty() {
            for bi in 0..self.store.dice[s.die].faces[s.face].blocks.len() {
                let b = &self.store.dice[s.die].faces[s.face].blocks[bi];
                if !s.blocks.contains(&b.id) {
                    continue;
                }
                notes.push((b.id, b.x, b.y, b.w, b.size, b.text.clone()));
                let r = self.block_box(s.die, s.face, bi);
                bb = Some(match bb {
                    Some(o) => (o.0.min(r.0), o.1.min(r.1), o.2.max(r.0 + r.2), o.3.max(r.1 + r.3)),
                    None => (r.0, r.1, r.0 + r.2, r.1 + r.3),
                });
            }
        }
        let bb = bb.unwrap_or_default();
        for n in &mut notes {
            n.1 -= bb.0;
            n.2 -= bb.1;
        }
        host::copy(&text);
        self.clip = Some(Clip { text, cut, notes, span: (bb.2 - bb.0, bb.3 - bb.1) });
        if cut {
            // (what goes is what was taken: the notes and the words)
            self.sel.strokes.clear();
            self.delete_sel();
        } else {
            self.toast(self.t().copied);
        }
    }

    /// What is chosen - whole notes and ink - goes to another sheet: to the same place there if
    /// that is free, as wide and as large as it is, all of it lying to each other as it lay. The
    /// notes keep their numbers: what refers to them still does. The view stays where it is.
    fn send(&mut self, to: Dest) {
        let s = self.sel.clone();
        let Some(bb) = self.sel_bbox().filter(|_| s.ranges.is_empty() && !self.store.ro) else { return };
        let (d, f) = match to {
            Dest::Sheet(d, f) if d < self.store.dice.len() && f < 6 && (d, f) != (s.die, s.face) => (d, f),
            Dest::Sheet(..) => return,
            Dest::Inside => {
                self.checkpoint(0);
                let k = self.store.ensure_child(s.die, slot_of(s.face, 0));
                (k, Self::facing(&self.frame_of(k).m).0)
            }
        };
        let said = self.place_said(d, f);
        let (w, h) = (bb.2 - bb.0, bb.3 - bb.1);
        let (x0, y0, x1, y1) = sheet();
        let (x, y) = self.free_spot(d, f, w.min(0.9), h.min(0.6), (bb.0.clamp(0.03, 0.97), bb.1.clamp(0.03, 0.97)));
        // (and not off the sheet)
        let x = x.clamp(x0 + 0.004, (x1 - w - 0.004).max(x0 + 0.004));
        let y = y.clamp(y0 + 0.004, (y1 - h - 0.004).max(y0 + 0.004));
        let (da, db) = (x - bb.0, y - bb.1);
        if to != Dest::Inside {
            self.checkpoint(0);
        }
        // (of a drawing that is taken apart, what goes is a drawing of its own)
        let ink = &self.store.dice[s.die].faces[s.face].strokes;
        let mut torn: Vec<u32> = ink.iter().filter(|st| st.g != 0 && s.strokes.contains(&st.id)).map(|st| st.g).collect();
        torn.sort_unstable();
        torn.dedup();
        torn.retain(|g| ink.iter().any(|st| st.g == *g && !s.strokes.contains(&st.id)));
        for g in torn {
            let ids: Vec<u32> = self.store.dice[s.die].faces[s.face].strokes.iter().filter(|st| st.g == g && s.strokes.contains(&st.id)).map(|st| st.id).collect();
            self.group(s.die, s.face, &ids);
        }
        let face = &mut self.store.dice[s.die].faces[s.face];
        let (mut notes, stay): (Vec<Block>, Vec<Block>) = std::mem::take(&mut face.blocks).into_iter().partition(|b| s.blocks.contains(&b.id));
        face.blocks = stay;
        // (an arrow between two notes that go goes with them)
        let goes = |st: &Stroke| if st.a != 0 { s.blocks.contains(&st.a) && s.blocks.contains(&st.b) } else { s.strokes.contains(&st.id) };
        let (mut ink, stay): (Vec<Stroke>, Vec<Stroke>) = std::mem::take(&mut face.strokes).into_iter().partition(goes);
        face.strokes = stay;
        for b in &mut notes {
            b.x += da;
            b.y += db;
            b.rev = fresh();
        }
        for st in &mut ink {
            st.ox += da;
            st.oy += db;
        }
        let face = &mut self.store.dice[d].faces[f];
        face.blocks.append(&mut notes);
        face.strokes.append(&mut ink);
        self.store.touch();
        self.sel = Sel::default();
        self.sync_index();
        self.toast(&i18n::fill(self.t().sent_to, &said));
        host::frame();
    }

    /// Words from the clipboard are put down - at `at` in the window, or without such
    /// a place on a free spot of the sheet in front. If they
    /// are what was last copied or cut here as whole notes, the notes are there again
    /// as they were: as wide, as large, lying to each other as they lay. Notes that were
    /// cut keep their numbers - what refers to them still does. Anything else is a new note.
    pub fn pasted(&mut self, text: &str, at: Option<(f64, f64)>) {
        if self.store.ro {
            self.toast(self.t().read_only);
            return;
        }
        let same = |a: &str, b: &str| a.replace("\r\n", "\n").trim() == b.replace("\r\n", "\n").trim();
        let whole = self.clip.as_ref().is_some_and(|c| !c.notes.is_empty() && same(&c.text, text));
        if !whole {
            self.dropped_text(text, at);
            return;
        }
        self.blur();
        let Some(clip) = self.clip.take() else { return };
        // on the sheet under the pointer, with the corner of them where the pointer is ...
        let (mut d, mut f, mut spot) = (usize::MAX, 0, None);
        if let Some(at) = at {
            let p = self.pick(at.0, at.1);
            if let Some((pf, a, b)) = p.face.filter(|_| !p.in_pip && !self.beside_the_sheet(&p)) {
                (d, f, spot) = (self.realize(&p), pf, Some((a, b)));
            }
        }
        // ... or on the sheet in front
        if d == usize::MAX {
            d = self.die_in_view();
            f = Self::facing(&self.frame_of(d).m).0;
        }
        let (w, h) = clip.span;
        let (x0, y0, x1, y1) = sheet();
        let (mut x, mut y) = match spot {
            // (not written across a note that lies there: below it, or as near as there is room)
            Some((a, b)) => match self.note_at(d, f, a, b) {
                Some(r) => self.free_spot(d, f, w.min(0.9), h.min(0.6), (r.0, r.1 + r.3 + 0.03)),
                None => (a, b),
            },
            None => self.free_spot(d, f, w.min(0.9), h.min(0.6), (0.08, 0.08)),
        };
        // (and not off the sheet)
        x = x.clamp(x0 + 0.004, (x1 - w - 0.004).max(x0 + 0.004));
        y = y.clamp(y0 + 0.004, (y1 - h - 0.004).max(y0 + 0.004));
        self.checkpoint(0);
        let mut ids = Vec::new();
        for (id, dx, dy, bw, size, words) in &clip.notes {
            // (a note that was cut is the same note where it is put down)
            let kept = clip.cut && self.store.find_block(*id).is_none();
            let new = self.store.add_block(d, f, x + dx, y + dy, *bw, *size, words);
            if kept {
                if let Some(bl) = self.store.block_mut(d, f, new) {
                    bl.id = *id;
                }
            }
            ids.push(if kept { *id } else { new });
        }
        // (put down again, they are copies: the notes themselves are on a sheet now)
        self.clip = Some(Clip { cut: false, ..clip });
        self.sel = Sel { die: d, face: f, blocks: ids, ..Sel::default() };
        self.sync_index();
        host::frame();
    }

    /// The note that is written where `(a, b)` is on a sheet: its box.
    fn note_at(&mut self, d: usize, f: usize, a: f64, b: f64) -> Option<(f64, f64, f64, f64)> {
        for bi in 0..self.store.dice[d].faces[f].blocks.len() {
            let r = self.block_box(d, f, bi);
            if a >= r.0 && a <= r.0 + r.2 && b >= r.1 && b <= r.1 + r.3 {
                return Some(r);
            }
        }
        None
    }

    fn copy_ref(&mut self) {
        let r = match self.subject() {
            Some(Target::Block { id, .. }) => format!("((b{id}))"),
            Some(Target::Sketch { g, .. }) => format!("((s{g}))"),
            _ => return,
        };
        host::copy(&r);
        self.toast(&crate::i18n::fill(self.t().copied_ref, &r));
    }

    fn delete_sel(&mut self) {
        let s = self.sel.clone();
        if s.is_empty() || s.die >= self.store.dice.len() {
            return;
        }
        self.checkpoint(0);
        let mut rs = s.ranges.clone();
        rs.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
        for (id, a, b) in rs {
            let Some(mut t) = self.store.block(s.die, s.face, id).map(|b| b.text.clone()) else { continue };
            if t.get(a as usize..b as usize).is_some() {
                t.replace_range(a as usize..b as usize, "");
                self.store.set_text(s.die, s.face, id, &t);
            }
        }
        let face = &mut self.store.dice[s.die].faces[s.face];
        face.strokes.retain(|st| !s.strokes.contains(&st.id));
        face.blocks.retain(|b| !s.blocks.contains(&b.id) && !b.text.trim().is_empty());
        self.prune_sketches();
        self.store.touch();
        self.sel = Sel::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_go_out_as_files_and_come_in_again() {
        let mut used = Vec::new();
        assert_eq!(file_name("# The **Budget**: what/when?\nmore", 7, &mut used), "The Budget what when");
        assert_eq!(file_name("# The Budget: what when", 8, &mut used), "The Budget what when 2");
        assert_eq!(file_name("just some words\nand more", 9, &mut used), "note-9");
        assert_eq!(file_name("## [[Link]] here", 10, &mut used), "Link here");
        // a file that says its own name stays as it is; another is called what its file is called
        assert_eq!(note_of_file("dir/The Budget.md", "# The Budget\n\nrent [[Costs]]"), "# The Budget\n\nrent [[Costs]]");
        assert_eq!(note_of_file("Costs.md", "\u{feff}Rent is due.\r\n- [ ] pay\r\n"), "# Costs\n\nRent is due.\n- [ ] pay");
        assert_eq!(note_of_file("Plan.md", "# Other heading\ntext"), "# Plan\n\n# Other heading\ntext");
        assert_eq!(note_of_file("note-9.md", "just some words"), "just some words");
        // what stands before the text: the tags are tags, and nothing is lost
        let n = note_of_file("Tea.md", "---\ntags: [drink, hot water]\ndate: 2026-01-01\n---\n\nGreen.\n");
        assert_eq!(n, "# Tea\n\nGreen.\n\n#drink #hot-water\n\n```yaml\ntags: [drink, hot water]\ndate: 2026-01-01\n```");
        let n = note_of_file("Tea.md", "---\ntags:\n  - drink\n  - \"#hot\"\nalias: x\n---\nGreen.");
        assert!(n.contains("\n\n#drink #hot\n\n```yaml"), "{n}");
        assert_eq!(note_of_file("a.md", "---\nnot closed\ntext"), "# a\n\n---\nnot closed\ntext");
    }

    #[test]
    fn wrapping_toggles() {
        let mut t = String::from("one two three");
        let (s, e) = toggle_wrap(&mut t, 4, 7, "**", "**");
        assert_eq!((t.as_str(), s, e), ("one **two** three", 6, 9));
        let (s, e) = toggle_wrap(&mut t, s, e, "**", "**");
        assert_eq!((t.as_str(), s, e), ("one two three", 4, 7));
        // a selection that includes the marks unwraps too
        let mut t = String::from("a ==b== c");
        assert_eq!(toggle_wrap(&mut t, 2, 7, "==", "=="), (2, 3));
        assert_eq!(t, "a b c");
        // spaces at the ends are left outside
        let mut t = String::from("say  hello  now");
        toggle_wrap(&mut t, 3, 12, "*", "*");
        assert_eq!(t, "say  *hello*  now");
        // italic inside bold does not eat the bold
        let mut t = String::from("**x**");
        toggle_wrap(&mut t, 2, 3, "*", "*");
        assert_eq!(t, "***x***");
        // an empty selection gets an empty pair with the caret inside
        let mut t = String::from("ab");
        assert_eq!(toggle_wrap(&mut t, 1, 1, "[[", "]]"), (3, 3));
        assert_eq!(t, "a[[]]b");
    }

    #[test]
    fn a_second_click_takes_the_word() {
        let t = "say ==marked== words, don't  stop\nnext: zeile-zwei übergrößen 日本語 x";
        let at = |w: &str| t.find(w).unwrap();
        let took = |o: usize| { let (s, e) = word_at(t, o); &t[s..e] };
        assert_eq!(took(at("say") + 1), "say");
        assert_eq!(took(at("say")), "say");
        assert_eq!(took(at("say") + 3), "say");
        // (the signs of the markup are not of the word)
        assert_eq!(took(at("marked") + 2), "marked");
        assert_eq!(took(at("marked")), "marked");
        assert_eq!(took(at("==")), "=");
        assert_eq!(took(at("words") + 5), "words");
        assert_eq!(took(at("don't") + 4), "don't");
        assert_eq!(took(at("  stop") + 1), "  ");
        assert_eq!(took(at("stop") + 4), "stop");
        assert_eq!(took(at("zeile") + 2), "zeile-zwei");
        assert_eq!(took(at("übergrößen") + 3), "übergrößen");
        assert_eq!(took(at("日本語") + 3), "日本語");
        assert_eq!(took(t.len()), "x");
        assert_eq!(word_at("", 0), (0, 0));
        assert_eq!(word_at("a\n\nb", 2), (2, 2));
        // (never in the middle of a letter)
        let (s, e) = word_at("größe", 3);
        assert_eq!(&"größe"[s..e], "größe");
    }

    #[test]
    fn content_ranges_skip_markers() {
        let t = "# Head\n- item\n- [ ] task\n\n```\ncode\n```\n> quote\nplain";
        let got: Vec<&str> = content_ranges(t).into_iter().map(|r| &t[r.0..r.1]).collect();
        assert_eq!(got, vec!["Head", "item", "task", "quote", "plain"]);
    }
}
