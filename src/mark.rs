//! Markdown, as it is understood on these sheets of paper.
//!
//! The dialect is line oriented, the way one writes by hand: every line of
//! source is a line on paper (wrapped when it is too long). On top of plain
//! markdown it knows the hypertext of wikis:
//!
//!   [[Note]]  [[Note|shown text]]    a link to a note, by its heading
//!   ![[Note]]                        a transclusion: the note itself, shown in place
//!   ((b12))                          a reference to one particular block
//!   #tag                             the same as [[tag]]
//!   [text](https://...)              a link out into the world
//!   ![caption](address)              on a line of its own: a picture, a film, a sound,
//!                                    a PDF or a page - from the web, from a file next
//!                                    to the notebook, or from a file kept inside it
//!   <iframe src="..."></iframe>      the same, as film sites hand it out for embedding
//!   ```html ... ```                  a block of HTML, shown alive in a frame of its own
//!
//! The same engine lays a block out twice: as finished text, and - while it is
//! being edited - with all its markup still visible, so that every byte of the
//! source has a place on paper where the caret can stand.

pub const BOLD: u8 = 1;
pub const ITAL: u8 = 2;
pub const MONO: u8 = 4;
pub const STRIKE: u8 = 8;
pub const MARK: u8 = 16;
pub const LINK: u8 = 32;
pub const DIM: u8 = 64;
/// In a colour of its own: in code, what is said in so many words, and numbers.
pub const TINT: u8 = 128;

/// The size of ordinary text in layout units. A block's own size scales everything.
pub const EM: f64 = 16.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Text,
    Indent,
    Bullet,
    Check(bool),
    Rule,
    /// In a formula: a stroke so thick (`y` is its top), and the sign of a root so high.
    Bar { h: f64 },
    Surd { h: f64 },
    /// A bracket as high as what it holds - a matrix, a set of cases; `text` says which.
    Fence { h: f64 },
    /// In a chart: a bar (`y` is its top), and a stretch of a line with a point at
    /// each end. `tone` says which column of the table it stands for.
    Block { h: f64, tone: u8 },
    Seg { dx: f64, dy: f64, tone: u8 },
    /// A transcluded drawing: sketch id, scale, and the corner of its bounding box.
    Sketch { g: u32, k: f64, ox: f64, oy: f64, h: f64 },
    /// Something that is not ink: a picture, a film, a sound, a page. `id` is the
    /// host's handle for it, `what` one of IMAGE, VIDEO, AUDIO, FRAME; `y` is its top.
    Media { id: u32, what: u8, h: f64 },
}

pub const IMAGE: u8 = 1;
pub const VIDEO: u8 = 2;
pub const AUDIO: u8 = 3;
/// A PDF, a web page, or anything else a browser can show in a frame.
pub const FRAME: u8 = 4;
/// What a module of the notebook draws (see `host::module`): its address begins `module:`.
pub const WIDGET: u8 = 5;

/// What an address is likely to hold, judged by its ending.
pub fn media_kind(src: &str) -> u8 {
    if src.starts_with("html:") {
        return FRAME;
    }
    if src.starts_with("module:") {
        return WIDGET;
    }
    let lower = src.to_ascii_lowercase();
    for (head, what) in [("data:image/", IMAGE), ("data:video/", VIDEO), ("data:audio/", AUDIO)] {
        if lower.starts_with(head) {
            return what;
        }
    }
    let path = lower.split(['?', '#']).next().unwrap_or("");
    let ext = path.rsplit('/').next().unwrap_or("").rsplit_once('.').map(|x| x.1).unwrap_or("");
    match ext {
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "svg" | "avif" | "bmp" | "ico" | "apng" => IMAGE,
        "mp4" | "webm" | "ogv" | "mov" | "m4v" | "mkv" => VIDEO,
        "mp3" | "ogg" | "oga" | "wav" | "flac" | "m4a" | "aac" | "opus" | "weba" => AUDIO,
        _ => FRAME,
    }
}

/// Height over width of the frame an address is shown in.
fn frame_shape(src: &str) -> f64 {
    let lower = src.to_ascii_lowercase();
    if lower.split(['?', '#']).next().unwrap_or("").ends_with(".pdf") {
        1.25
    } else if ["youtube.com/", "youtu.be/", "vimeo.com/", "youtube-nocookie.com/"].iter().any(|h| lower.contains(h)) {
        0.5625
    } else {
        0.7
    }
}

/// Chinese and Japanese writing: no blanks between words, a line may break anywhere.
fn cjk(c: char) -> bool {
    matches!(c as u32, 0x2E80..=0x9FFF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFFEF | 0x20000..=0x3FFFF)
}

/// Signs that do not begin a line.
fn closes(c: char) -> bool {
    "、。，．！？：；）」』】〉》〕］｝・ー,.!?:;)]}".contains(c)
}

/// Signs that do not end a line.
fn opens(c: char) -> bool {
    "（「『【〈《〔［｛([{".contains(c)
}

/// Rewrite the line of a note that sets a picture, a film, a page or a piece of
/// HTML, so that it asks for a size. `at` is any byte of that line; pictures and
/// films keep their shape and are given a width only.
pub fn resize_media(text: &str, at: usize, w: u32, h: Option<u32>) -> Option<String> {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    let ls = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let le = text[ls..].find('\n').map(|i| ls + i).unwrap_or(text.len());
    // one of several on a line: only that one is written anew
    if at > ls + (text[ls..le].len() - text[ls..le].trim_start().len()) && text[at..le].starts_with("![") && !text[at..le].starts_with("![[") {
        let mid = at + text[at..le].find("](")?;
        let end = mid + text[mid..le].find(')')? + 1;
        let size = match h {
            Some(h) => format!("{w}x{h}"),
            None => w.to_string(),
        };
        let (says, _) = sized(&text[at + 2..mid]);
        return Some(format!("{}![{says}|{size}{}{}", &text[..at], &text[mid..end], &text[end..]));
    }
    let line = &text[ls..le];
    let tr = line.trim();
    let lead = &line[..line.len() - line.trim_start().len()];
    let size = match h {
        Some(h) => format!("{w}x{h}"),
        None => w.to_string(),
    };
    let starts = |word: &[u8]| tr.len() >= word.len() && tr.as_bytes()[..word.len()].eq_ignore_ascii_case(word);
    let new = if starts(b"```html") {
        format!("{} {size}", &tr[..7])
    } else if starts(b"<iframe") {
        let t = drop_attr(&drop_attr(tr, "width"), "height");
        match h {
            Some(h) => format!("{} width=\"{w}\" height=\"{h}\"{}", &t[..7], &t[7..]),
            None => format!("{} width=\"{w}\"{}", &t[..7], &t[7..]),
        }
    } else if tr.starts_with("![") && !tr.starts_with("![[") {
        let mid = tr.find("](")?;
        let (says, _) = sized(&tr[2..mid]);
        format!("![{says}|{size}{}", &tr[mid..])
    } else {
        return None;
    };
    Some(format!("{}{lead}{new}{}", &text[..ls], &text[le..]))
}

/// An HTML tag without one of its attributes.
fn drop_attr(tag: &str, name: &str) -> String {
    let low = tag.to_ascii_lowercase();
    let Some(i) = low.find(&format!(" {name}=")) else { return tag.to_string() };
    let from = i + name.len() + 2;
    let rest = &tag[from..];
    let end = match rest.chars().next() {
        Some(q @ ('"' | '\'')) => rest[1..].find(q).map(|j| j + 2).unwrap_or(rest.len()),
        _ => rest.find([' ', '>', '\t']).unwrap_or(rest.len()),
    };
    format!("{}{}", &tag[..i], &rest[end..])
}

/// `{{list: filter}}` on a line of its own: the filter. (`{{count: …}}`, `{{sum: …}}`,
/// `{{agenda: …}}` and their like are lists too: see `brace_line`.)
pub fn list_line(tr: &str) -> Option<&str> {
    brace_line(tr).map(|b| b.1)
}

/// What a line in double braces asks for, and of what: `{{list: filter}}` shows what the
/// filter finds, `{{count: filter}}` how many they are, `{{sum: …}}` (avg, min, max) what
/// their numbers come to, and `{{agenda: …}}` what is due, day by day.
pub fn chart_line(tr: &str) -> Option<&str> {
    let rest = tr.strip_prefix("{{")?.strip_suffix("}}")?.trim_start();
    if rest.len() < 5 || !rest.as_bytes()[..5].eq_ignore_ascii_case(b"chart") {
        return None;
    }
    let rest = rest[5..].trim_start();
    if rest.is_empty() {
        return Some("");
    }
    rest.strip_prefix(':').map(|r| r.trim())
}

pub fn brace_line(tr: &str) -> Option<(&'static str, &str)> {
    let inner = tr.strip_prefix("{{")?.strip_suffix("}}")?;
    let rest = inner.trim_start();
    for word in ["list", "count", "sum", "avg", "min", "max", "agenda", "calendar", "board", "roll", "sheet"] {
        let n = word.len();
        if rest.len() >= n && rest.as_bytes()[..n].eq_ignore_ascii_case(word.as_bytes()) {
            let rest = rest[n..].trim_start();
            if rest.is_empty() {
                return Some((word, ""));
            }
            if let Some(f) = rest.strip_prefix(':') {
                return Some((word, f.trim()));
            }
        }
    }
    None
}

/// The number an attribute of an HTML tag gives: `width="560"`.
fn tag_number(tag: &str, name: &str) -> Option<u32> {
    let low = tag.to_ascii_lowercase();
    let i = low.find(&format!(" {name}="))? + name.len() + 2;
    let digits: String = low[i..].trim_start_matches(['"', '\'']).chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok().filter(|n| *n > 0)
}

/// A caption may end in the size its picture is to be shown at: `caption|300`
/// (so wide) or `caption|300x200` (so wide and so high), in the units notes are
/// set in - sixteen to the height of a line of writing.
pub fn sized(alt: &str) -> (&str, Option<(f64, Option<f64>)>) {
    if let Some((says, size)) = alt.rsplit_once('|') {
        let (w, h) = size.split_once(['x', 'X']).map(|(w, h)| (w, Some(h))).unwrap_or((size, None));
        let num = |t: &str| t.trim().parse::<f64>().ok().filter(|n| *n >= 1.0 && *n < 100_000.0 && t.trim().bytes().all(|b| b.is_ascii_digit()));
        if let Some(w) = num(w) {
            match h {
                None => return (says, Some((w, None))),
                Some(h) => {
                    if let Some(h) = num(h) {
                        return (says, Some((w, Some(h))));
                    }
                }
            }
        }
    }
    (alt, None)
}

/// `![caption](address)` on a line of its own: the caption and the address.
/// Several pictures (films, sounds, pages) written on one line, with blanks
/// between them: caption, address, and where in the line each is written.
pub fn media_row(tr: &str) -> Option<Vec<(String, String, usize, usize)>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < tr.len() {
        let rest = &tr[i..];
        if rest.starts_with(char::is_whitespace) {
            i += rest.len() - rest.trim_start().len();
            continue;
        }
        if !rest.starts_with("![") || rest.starts_with("![[") {
            return None;
        }
        let mid = rest.find("](")?;
        let end = mid + rest[mid..].find(')')? + 1;
        let (alt, src) = media_line(&rest[..end])?;
        out.push((alt.to_string(), src.to_string(), i, i + end));
        i += end;
    }
    (out.len() >= 2).then_some(out)
}

pub fn media_line(tr: &str) -> Option<(&str, &str)> {
    // the code that film sites hand out for embedding: a frame and its address
    if tr.len() > 8 && tr.as_bytes()[..7].eq_ignore_ascii_case(b"<iframe") && tr.ends_with('>') {
        for quote in ['"', '\''] {
            if let Some(i) = tr.find(&format!(" src={quote}")) {
                let rest = &tr[i + 6..];
                let src = &rest[..rest.find(quote)?];
                let src = src.trim();
                if !src.is_empty() && !src.contains(char::is_whitespace) {
                    return Some(("", src));
                }
            }
        }
        return None;
    }
    if !tr.starts_with("![") || tr.starts_with("![[") || !tr.ends_with(')') {
        return None;
    }
    let mid = tr.find("](")?;
    let (alt, mut src) = (&tr[2..mid], tr[mid + 2..tr.len() - 1].trim());
    if alt.contains(']') || alt.contains('[') {
        return None;
    }
    // an address may carry a title in quotes, as in markdown
    if let Some(q) = src.find(" \"") {
        if src.ends_with('"') {
            src = src[..q].trim();
        }
    }
    if src.is_empty() || src.contains(char::is_whitespace) && !src.starts_with("data:") {
        // (file names with blanks are written with %20, or the blanks are kept when nothing else follows)
        if src.is_empty() || src.contains(['(', ')', '\n']) {
            return None;
        }
    }
    Some((alt.trim(), src))
}

#[derive(Clone, Debug)]
pub struct Item {
    pub x: f64,
    /// Baseline (for a sketch: the top).
    pub y: f64,
    pub w: f64,
    pub px: f64,
    pub style: u8,
    pub kind: Kind,
    /// The source bytes this item stands for.
    pub s: u32,
    pub e: u32,
    pub text: String,
    /// Index + 1 into `Layout::links`, or 0.
    pub link: u16,
    /// How deep inside transclusions this item sits; 0 is the block's own text.
    pub depth: u8,
    /// True when `text` is exactly the source bytes `s..e`.
    pub exact: bool,
    /// Reads from right to left: its first byte is at its right edge.
    pub rtl: bool,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub top: f64,
    pub h: f64,
    pub x: f64,
    pub s: u32,
    pub e: u32,
    pub i0: u32,
    pub i1: u32,
    /// A line of a paragraph that reads from right to left.
    pub rtl: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DecoKind {
    Quote,
    Code,
    Embed,
    /// The head of a table, and the lines between its rows.
    Head,
    Rule,
    /// A line of a chart that says how much a height is.
    Grid,
}

#[derive(Clone, Debug)]
pub struct Deco {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub kind: DecoKind,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LinkKind {
    Wiki,
    Url,
    Embed,
}

#[derive(Clone, Debug)]
pub struct LinkSpan {
    pub name: String,
    pub kind: LinkKind,
    pub s: u32,
    pub e: u32,
    pub depth: u8,
}

#[derive(Clone, Default, Debug)]
pub struct Layout {
    pub items: Vec<Item>,
    pub lines: Vec<Line>,
    pub decos: Vec<Deco>,
    pub links: Vec<LinkSpan>,
    pub w: f64,
    pub h: f64,
    /// True when the layout shows content of other notes and must follow their changes.
    pub live: bool,
    /// The heads of the columns of tables - x, y, w, h, and where in the source the
    /// cell is written: a click there puts the rows in the order of that column.
    pub heads: Vec<(f64, f64, f64, f64, u32)>,
    /// The columns of tables that a list has set up (a board): x, top, w, bottom, the
    /// line of the note the list is written in, and which column it is.
    pub cols: Vec<(f64, f64, f64, f64, u32, u16)>,
    /// Lines that a style sheet has given room at their sides (see `Room`): the first of
    /// them, the one after the last, and how far their box lies in from the left edge of
    /// the note and from its right one.
    pub insets: Vec<(u32, u32, f64, f64)>,
    /// A style sheet has given pieces of the note room, or a size (see `Room`): the room
    /// its words need in their boxes is theirs already.
    pub roomy: bool,
}

impl Layout {
    /// The same, k times as large: writing a style sheet has given a size of its own.
    pub fn scale(&mut self, k: f64) {
        for it in &mut self.items {
            it.x *= k;
            it.y *= k;
            it.w *= k;
            it.px *= k;
            match &mut it.kind {
                Kind::Bar { h } | Kind::Surd { h } | Kind::Fence { h } | Kind::Block { h, .. } | Kind::Media { h, .. } => *h *= k,
                Kind::Seg { dx, dy, .. } => {
                    *dx *= k;
                    *dy *= k;
                }
                Kind::Sketch { k: sk, h, .. } => {
                    *sk *= k;
                    *h *= k;
                }
                _ => {}
            }
        }
        for l in &mut self.lines {
            l.top *= k;
            l.h *= k;
            l.x *= k;
        }
        for d in &mut self.decos {
            d.x *= k;
            d.y *= k;
            d.w *= k;
            d.h *= k;
        }
        for h in &mut self.heads {
            *h = (h.0 * k, h.1 * k, h.2 * k, h.3 * k, h.4);
        }
        for c in &mut self.cols {
            *c = (c.0 * k, c.1 * k, c.2 * k, c.3 * k, c.4, c.5);
        }
        for i in &mut self.insets {
            *i = (i.0, i.1, i.2 * k, i.3 * k);
        }
        self.w *= k;
        self.h *= k;
    }

    /// Between which sides something is written from `from` down - words, pictures,
    /// rules, the ground of a piece of code: left and right, in the note's own measure.
    /// None where nothing is.
    pub fn sides_below(&self, from: f64) -> Option<(f64, f64)> {
        let (mut l, mut r) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut take = |x: f64, w: f64| {
            l = l.min(x);
            r = r.max(x + w.max(0.0));
        };
        for ln in &self.lines {
            if ln.top + ln.h > from {
                for it in self.items.get(ln.i0 as usize..ln.i1 as usize).unwrap_or(&[]) {
                    take(it.x, it.w);
                }
            }
        }
        // (and what stands on no line of its own)
        for it in &self.items {
            if it.y >= from {
                take(it.x, it.w);
            }
        }
        for d in &self.decos {
            if d.y + d.h > from {
                take(d.x, d.w);
            }
        }
        (l <= r).then_some((l, r))
    }
}

/// What a transclusion resolves to.
pub enum Embed {
    Text(String),
    Code(String),
    Sketch { g: u32, x: f64, y: f64, w: f64, h: f64 },
    None,
}

/// What the host knows of a piece of media: its handle and, once it has loaded,
/// its own size in pixels (0 until then).
#[derive(Clone, Copy, Default, Debug)]
pub struct MediaBox {
    pub id: u32,
    pub w: f64,
    pub h: f64,
}

/// Can these letters be a notebook's name for links? Six to thirty-two of `a`-`z` and `0`-`9`.
pub fn valid_book(id: &str) -> bool {
    (6..=32).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// A link into another notebook - `@name`, `@name/Note` or `@name/^b12` - as the name
/// of that notebook, and what in it is meant (nothing: the notebook itself).
pub fn book_link(name: &str) -> Option<(&str, &str)> {
    let rest = name.trim().strip_prefix('@')?;
    let (id, to) = match rest.find('/') {
        Some(i) => (&rest[..i], rest[i + 1..].trim()),
        None => (rest, ""),
    };
    valid_book(id).then_some((id, to))
}

/// What the layout engine needs from the rest of the world.
pub trait Ctx {
    /// The handle and size of the media at an address.
    fn media(&mut self, src: &str, what: u8) -> MediaBox;
    fn width(&mut self, bits: u8, px: f64, s: &str) -> f64;
    fn embed(&self, name: &str) -> Embed;
    /// Do several notes bear this name?
    fn several(&self, _name: &str) -> bool {
        false
    }
    /// The text to show for a block reference like ((b12)).
    fn label(&self, name: &str) -> Option<String>;
    /// The lines of a list (see `query`), as text to lay out.
    fn list(&self, filter: &str) -> String;
    /// What a module of the notebook makes of `{{name: args}}` in the line that begins at `at`.
    fn module(&mut self, _name: &str, _args: &str, _at: usize) -> Called {
        Called::None
    }
}

/// What came of calling a module.
pub enum Called {
    /// Nothing goes by that name: the line is text like any other.
    None,
    /// It is not known yet.
    Wait,
    /// Text, to be set in place of the call.
    Text(String),
    /// A drawing, kept under this address.
    Widget(String),
}

/// `{{name}}` or `{{name: args}}`, and nothing else: the name, and what follows the colon.
pub fn module_call(tr: &str) -> Option<(&str, &str)> {
    let inner = tr.strip_prefix("{{")?.strip_suffix("}}")?;
    if inner.contains("{{") || inner.contains("}}") {
        return None;
    }
    let inner = inner.trim();
    let (name, args) = match inner.split_once(':') {
        Some((n, a)) => (n.trim_end(), a.trim()),
        None => (inner, ""),
    };
    let ok = name.chars().next().is_some_and(|c| c.is_alphabetic()) && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_');
    ok.then_some((name, args))
}

pub struct Opts {
    /// Wrap width in layout units.
    pub width: f64,
    /// Show the markup (the block is being edited).
    pub edit: bool,
    /// Paper units per layout unit, to show transcluded drawings at their true size.
    pub unit: f64,
    /// The direction of text that has no direction of its own (no letters).
    pub rtl: bool,
}

// ---------------------------------------------------------------- lines

#[derive(Clone, PartialEq, Debug)]
pub enum LineKind {
    Blank,
    Heading(u8),
    Rule,
    Quote,
    Bullet,
    Task(bool),
    Ordered,
    Fence,
    Code,
    Embed(String),
    /// A picture, film, sound or page: caption and address.
    Media(String, String),
    /// Several of them on one line, side by side: caption, address, and where in the line each is written.
    Row(Vec<(String, String, usize, usize)>),
    /// `{{list: filter}}`: everything the filter lets through, a line for each.
    List(String),
    /// `{{chart}}`: the table above it, drawn - what stands after the colon says how.
    Chart(String),
    Para,
}

pub struct Cls {
    pub kind: LineKind,
    /// Bytes of leading white space.
    pub ind: usize,
    /// Bytes of the marker that follows the indent ("## ", "- ", "> ", "1. ").
    pub mark: usize,
}

pub fn classify(line: &str, in_fence: bool) -> Cls {
    let b = line.as_bytes();
    let mut ind = 0;
    while ind < b.len() && (b[ind] == b' ' || b[ind] == b'\t') {
        ind += 1;
    }
    let rest = &line[ind..];
    let rb = rest.as_bytes();
    let c = |kind, mark| Cls { kind, ind, mark };
    if rest.starts_with("```") {
        return c(LineKind::Fence, 0);
    }
    if in_fence {
        return Cls { kind: LineKind::Code, ind: 0, mark: 0 };
    }
    if rest.is_empty() {
        return c(LineKind::Blank, 0);
    }
    let hashes = rb.iter().take_while(|&&ch| ch == b'#').count();
    if (1..=6).contains(&hashes) && rb.get(hashes) == Some(&b' ') {
        return c(LineKind::Heading(hashes as u8), hashes + 1);
    }
    let tr = rest.trim_end();
    if tr.len() >= 3 && [b'-', b'*', b'_'].iter().any(|&ch| tr.bytes().all(|x| x == ch)) {
        return c(LineKind::Rule, 0);
    }
    if rest.starts_with("> ") {
        return c(LineKind::Quote, 2);
    }
    if tr == ">" {
        return c(LineKind::Quote, 1);
    }
    if rb.len() >= 2 && matches!(rb[0], b'-' | b'*' | b'+') && rb[1] == b' ' {
        let after = &rest[2..];
        if after.starts_with("[ ] ") {
            return c(LineKind::Task(false), 2);
        }
        if after.starts_with("[x] ") || after.starts_with("[X] ") {
            return c(LineKind::Task(true), 2);
        }
        return c(LineKind::Bullet, 2);
    }
    let digits = rb.iter().take_while(|ch| ch.is_ascii_digit()).count();
    if (1..=4).contains(&digits)
        && matches!(rb.get(digits), Some(b'.') | Some(b')'))
        && rb.get(digits + 1) == Some(&b' ')
    {
        return c(LineKind::Ordered, digits + 2);
    }
    if tr.starts_with("![[") && tr.ends_with("]]") && tr.len() > 5 && !tr[3..tr.len() - 2].contains("]]") {
        let inner = &tr[3..tr.len() - 2];
        let name = inner.split('|').next().unwrap_or("").trim();
        if !name.is_empty() {
            return c(LineKind::Embed(name.to_string()), 0);
        }
    }
    if let Some((alt, src)) = media_line(tr) {
        // the code film sites hand out says how large it wants to be shown
        let alt = if alt.is_empty() && tr.starts_with('<') {
            match (tag_number(tr, "width"), tag_number(tr, "height")) {
                (Some(w), Some(h)) => format!("|{w}x{h}"),
                (Some(w), None) => format!("|{w}"),
                _ => String::new(),
            }
        } else {
            alt.to_string()
        };
        return c(LineKind::Media(alt, src.to_string()), 0);
    }
    if let Some(parts) = media_row(tr) {
        return c(LineKind::Row(parts), 0);
    }
    if let Some(how) = chart_line(tr) {
        return c(LineKind::Chart(how.to_string()), 0);
    }
    if let Some((what, filter)) = brace_line(tr) {
        // (what is asked for is said in the filter's own words)
        return c(LineKind::List(if what == "list" { filter.to_string() } else { format!("{filter} as:{what}") }), 0);
    }
    c(LineKind::Para, 0)
}

// ---------------------------------------------------------------- inline

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TK {
    Text,
    Indent,
    Bullet,
    Check(bool),
    /// A block reference; shown as the text of the block it points to.
    Ref,
    /// A formula between dollar signs; shown in the signs of mathematics.
    Math,
    /// A day, written 2027-03-01; shown the way the language spoken writes it.
    Day,
}

/// Is a day written at `i` - ten signs, and neither part of a longer word or
/// number, nor of an address or the name of a file?
fn day_here(t: &str, i: usize) -> bool {
    if !t.is_char_boundary(i) || t.get(i..i + 10).and_then(crate::query::day_number).is_none() {
        return false;
    }
    // (writing that sets no blanks between its words may set a day right beside them;
    // and a mark that is not seen may stand before it)
    let joins = |c: char| c.is_ascii_alphanumeric() || (!c.is_ascii() && c.is_alphanumeric() && !cjk(c));
    let before = t[..i].chars().next_back().unwrap_or(' ');
    let after = t[i + 10..].chars().next().unwrap_or(' ');
    !joins(before) && !matches!(before, '-' | '/' | '.' | '_' | '=') && !joins(after) && !matches!(after, '-' | '/' | '_')
}

/// Words with the days in them written the way the language spoken writes them -
/// or nothing, if no day is among them.
pub fn show_dates(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out: Option<String> = None;
    let (mut i, mut from) = (0, 0);
    while i + 10 <= b.len() {
        if b[i].is_ascii_digit() && day_here(s, i) {
            let o = out.get_or_insert_with(String::new);
            o.push_str(&s[from..i]);
            o.push_str(&crate::host::date(&s[i..i + 10]));
            i += 10;
            from = i;
        } else {
            i += 1;
        }
    }
    out.map(|mut o| {
        o.push_str(&s[from..]);
        o
    })
}

#[derive(Clone, Copy, Debug)]
pub struct Tok {
    pub s: usize,
    pub e: usize,
    pub style: u8,
    pub link: u16,
    /// Markup: shown (dimmed) only while editing.
    pub hidden: bool,
    pub kind: TK,
}

fn tok(s: usize, e: usize, style: u8, link: u16) -> Tok {
    Tok { s, e, style, link, hidden: false, kind: TK::Text }
}
fn marker(s: usize, e: usize, style: u8) -> Tok {
    Tok { s, e, style, link: 0, hidden: true, kind: TK::Text }
}
fn has(b: &[u8], i: usize, hi: usize, pat: &[u8]) -> bool {
    i + pat.len() <= hi && &b[i..i + pat.len()] == pat
}
fn find(b: &[u8], from: usize, hi: usize, pat: &[u8]) -> Option<usize> {
    let mut i = from;
    while i + pat.len() <= hi {
        if &b[i..i + pat.len()] == pat {
            return Some(i);
        }
        i += 1;
    }
    None
}
pub fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c >= 0x80
}

/// Split `t[lo..hi]` into styled tokens and collect the links found on the way.
pub fn inline(
    t: &str,
    lo: usize,
    hi: usize,
    style: u8,
    link: u16,
    toks: &mut Vec<Tok>,
    links: &mut Vec<LinkSpan>,
) {
    let b = t.as_bytes();
    let mut i = lo;
    let mut plain = lo;
    macro_rules! flush {
        ($to:expr) => {
            if $to > plain {
                toks.push(tok(plain, $to, style, link));
            }
        };
    }
    while i < hi {
        let c = b[i];
        let prev = if i > lo { b[i - 1] } else { b' ' };
        match c {
            b'\\' if i + 1 < hi && b[i + 1].is_ascii_punctuation() => {
                flush!(i);
                toks.push(marker(i, i + 1, style));
                toks.push(tok(i + 1, i + 2, style, link));
                i += 2;
                plain = i;
            }
            // a formula: $a^2 + b^2$ (a price is none: "$5 and $10" has blanks inside the signs)
            b'$' if !prev.is_ascii_alphanumeric() => {
                let n = if has(b, i, hi, b"$$") { 2 } else { 1 };
                let open = i + n;
                match find(b, open, hi, &b"$$"[..n]) {
                    Some(j) if j > open && !b[open].is_ascii_whitespace() && !b[j - 1].is_ascii_whitespace() && !b.get(j + n).is_some_and(|c| c.is_ascii_alphanumeric()) => {
                        flush!(i);
                        toks.push(marker(i, open, style));
                        let mut tk = tok(open, j, style | ITAL, link);
                        tk.kind = TK::Math;
                        toks.push(tk);
                        toks.push(marker(j, j + n, style));
                        i = j + n;
                        plain = i;
                    }
                    _ => i += 1,
                }
            }
            b'`' => {
                if let Some(j) = find(b, i + 1, hi, b"`") {
                    flush!(i);
                    toks.push(marker(i, i + 1, style | MONO));
                    toks.push(tok(i + 1, j, style | MONO, link));
                    toks.push(marker(j, j + 1, style | MONO));
                    i = j + 1;
                    plain = i;
                } else {
                    i += 1;
                }
            }
            b'[' | b'!' if has(b, i, hi, b"[[") || has(b, i, hi, b"![[") => {
                let embed = c == b'!';
                let open = if embed { i + 1 } else { i };
                let mut done = false;
                if let Some(j) = find(b, open + 2, hi, b"]]") {
                    let inner = &t[open + 2..j];
                    let bar = inner.find('|');
                    let name = inner[..bar.unwrap_or(inner.len())].trim();
                    if !name.is_empty() && !inner.contains('[') {
                        links.push(LinkSpan {
                            name: name.to_string(),
                            kind: if embed { LinkKind::Embed } else { LinkKind::Wiki },
                            s: i as u32,
                            e: (j + 2) as u32,
                            depth: 0,
                        });
                        let li = links.len() as u16;
                        flush!(i);
                        match bar {
                            Some(p) if open + 2 + p + 1 < j => {
                                toks.push(marker(i, open + 2 + p + 1, style));
                                toks.push(tok(open + 2 + p + 1, j, style | LINK, li));
                            }
                            _ => {
                                // (into another notebook: what is meant in it is shown - or, of the notebook
                                // itself, what it is called; the name it goes by for links is not)
                                let skip = match book_link(name) {
                                    Some((id, to)) if !to.is_empty() => inner.find('/').map(|k| k + 1).filter(|_| inner.trim_start().starts_with('@') && id.len() < inner.len()),
                                    _ => None,
                                };
                                let from = open + 2 + skip.unwrap_or(0);
                                toks.push(marker(i, from, style));
                                let mut tk = tok(from, j, style | LINK, li);
                                if name.starts_with('^') || book_link(name).is_some_and(|(_, to)| to.is_empty() || to.starts_with('^')) {
                                    tk.kind = TK::Ref;
                                }
                                toks.push(tk);
                            }
                        }
                        toks.push(marker(j, j + 2, style));
                        i = j + 2;
                        plain = i;
                        done = true;
                    }
                }
                if !done {
                    i += 1;
                }
            }
            b'(' if has(b, i, hi, b"((") => {
                let mut done = false;
                if let Some(j) = find(b, i + 2, hi, b"))") {
                    let inner = &t[i + 2..j];
                    if !inner.is_empty() && inner.bytes().all(|ch| ch.is_ascii_alphanumeric()) {
                        links.push(LinkSpan {
                            name: format!("^{inner}"),
                            kind: LinkKind::Wiki,
                            s: i as u32,
                            e: (j + 2) as u32,
                            depth: 0,
                        });
                        flush!(i);
                        let mut tk = tok(i, j + 2, style | LINK, links.len() as u16);
                        tk.kind = TK::Ref;
                        toks.push(tk);
                        i = j + 2;
                        plain = i;
                        done = true;
                    }
                }
                if !done {
                    i += 2;
                }
            }
            b'[' => {
                let mut done = false;
                if let Some(m) = find(b, i + 1, hi, b"](") {
                    if let Some(n) = find(b, m + 2, hi, b")") {
                        let url = &t[m + 2..n];
                        if m > i + 1 && !url.is_empty() && !url.contains(' ') && !t[i + 1..m].contains('[') {
                            links.push(LinkSpan {
                                name: url.to_string(),
                                kind: LinkKind::Url,
                                s: i as u32,
                                e: (n + 1) as u32,
                                depth: 0,
                            });
                            let li = links.len() as u16;
                            flush!(i);
                            toks.push(marker(i, i + 1, style));
                            inline(t, i + 1, m, style | LINK, li, toks, links);
                            toks.push(marker(m, n + 1, style));
                            i = n + 1;
                            plain = i;
                            done = true;
                        }
                    }
                }
                if !done {
                    i += 1;
                }
            }
            b'h' if !is_word(prev) && (has(b, i, hi, b"http://") || has(b, i, hi, b"https://")) => {
                let mut j = i;
                while j < hi && !b[j].is_ascii_whitespace() {
                    j += 1;
                }
                while j > i && matches!(b[j - 1], b'.' | b',' | b';' | b':' | b'!' | b'?' | b')') {
                    j -= 1;
                }
                if j > i + 8 && link == 0 {
                    links.push(LinkSpan {
                        name: t[i..j].to_string(),
                        kind: LinkKind::Url,
                        s: i as u32,
                        e: j as u32,
                        depth: 0,
                    });
                    flush!(i);
                    toks.push(tok(i, j, style | LINK, links.len() as u16));
                    plain = j;
                }
                i = j.max(i + 1);
            }
            // a day something is due: @2026-12-10
            b'@' if !is_word(prev) && link == 0 && t.get(i + 1..i + 11).and_then(crate::query::day_number).is_some() => {
                flush!(i);
                let mut tk = tok(i, i + 11, style | ITAL, 0);
                tk.kind = TK::Day;
                toks.push(tk);
                i += 11;
                plain = i;
            }
            // a day wherever it is written: 2026-12-10 (the words of a link are shown their own way)
            b'0'..=b'9' if link == 0 && i + 10 <= hi && day_here(t, i) => {
                flush!(i);
                let mut tk = tok(i, i + 10, style, 0);
                tk.kind = TK::Day;
                toks.push(tk);
                i += 10;
                plain = i;
            }
            b'#' if !is_word(prev)
                && prev != b'#'
                && i + 1 < hi
                && is_word(b[i + 1])
                && !b[i + 1].is_ascii_digit()
                && link == 0 =>
            {
                let mut j = i + 1;
                while j < hi && (is_word(b[j]) || matches!(b[j], b'-' | b'_' | b'/')) {
                    j += 1;
                }
                links.push(LinkSpan {
                    name: t[i + 1..j].to_string(),
                    kind: LinkKind::Wiki,
                    s: i as u32,
                    e: j as u32,
                    depth: 0,
                });
                flush!(i);
                toks.push(tok(i, j, style | LINK, links.len() as u16));
                i = j;
                plain = i;
            }
            b'*' | b'~' | b'=' | b'_' => {
                let (d, bit): (&[u8], u8) = if has(b, i, hi, b"**") {
                    (b"**", BOLD)
                } else if has(b, i, hi, b"~~") {
                    (b"~~", STRIKE)
                } else if has(b, i, hi, b"==") {
                    (b"==", MARK)
                } else if c == b'*' {
                    (b"*", ITAL)
                } else if c == b'_' && !is_word(prev) {
                    (b"_", ITAL)
                } else {
                    i += 1;
                    continue;
                };
                let st = i + d.len();
                if st >= hi || b[st] == b' ' {
                    i = st;
                    continue;
                }
                let mut j = st;
                let mut close = None;
                while let Some(k) = find(b, j, hi, d) {
                    if d.len() == 1 && k + 1 < hi && b[k + 1] == d[0] {
                        j = k + 2;
                        continue;
                    }
                    let ok = k > st
                        && b[k - 1] != b' '
                        && (d != b"_" || k + 1 >= hi || !is_word(b[k + 1]));
                    if ok {
                        close = Some(k);
                        break;
                    }
                    j = k + 1;
                }
                if let Some(k) = close {
                    flush!(i);
                    toks.push(marker(i, st, style | bit));
                    inline(t, st, k, style | bit, link, toks, links);
                    toks.push(marker(k, k + d.len(), style | bit));
                    i = k + d.len();
                    plain = i;
                } else {
                    i = st;
                }
            }
            _ => i += 1,
        }
    }
    flush!(hi);
}

/// Everything in a text that the index wants to know: its links and its headings.
pub struct Scan {
    pub links: Vec<LinkSpan>,
    /// (level, title, byte offset of the line)
    pub heads: Vec<(u8, String, u32)>,
}

pub fn scan(text: &str) -> Scan {
    let mut out = Scan { links: Vec::new(), heads: Vec::new() };
    let mut toks = Vec::new();
    let mut fence = false;
    let mut off = 0;
    for line in text.split('\n') {
        let (ls, le) = (off, off + line.len());
        off = le + 1;
        let cls = classify(line, fence);
        match cls.kind {
            LineKind::Fence => fence = !fence,
            LineKind::Code | LineKind::Blank | LineKind::Rule | LineKind::List(_) | LineKind::Chart(_) => {}
            LineKind::Embed(name) => out.links.push(LinkSpan {
                name,
                kind: LinkKind::Embed,
                s: (ls + cls.ind) as u32,
                e: le as u32,
                depth: 0,
            }),
            ref k => {
                let cs = ls + cls.ind + cls.mark;
                if let LineKind::Heading(n) = k {
                    out.heads.push((*n, plain_title(&text[cs..le]), ls as u32));
                }
                toks.clear();
                inline(text, cs.min(le), le, 0, 0, &mut toks, &mut out.links);
            }
        }
    }
    out
}

/// A line of text as plain words: no marks of emphasis, and of a link what it shows.
pub fn plain(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(a) = rest.find("[[") {
        out.push_str(&rest[..a]);
        match rest[a..].find("]]") {
            Some(z) => {
                let inner = &rest[a + 2..a + z];
                out.push_str(inner.rsplit('|').next().unwrap_or(inner));
                rest = &rest[a + z + 2..];
            }
            None => {
                rest = &rest[a + 2..];
            }
        }
    }
    out.push_str(rest);
    plain_title(&out)
}

/// The family a language of code belongs to, by how it sets off its remarks:
/// 1 with `//`, 2 with `#`, 3 with `--`; 0 is a language not known here.
fn code_family(lang: &str) -> u8 {
    let mut low = [0u8; 12];
    let n = lang.len().min(12);
    low[..n].copy_from_slice(&lang.as_bytes()[..n]);
    low.make_ascii_lowercase();
    match std::str::from_utf8(&low[..n]).unwrap_or("") {
        "rust" | "rs" | "js" | "javascript" | "ts" | "typescript" | "jsx" | "tsx" | "c" | "h" | "cpp" | "c++" | "java" | "go" | "kotlin" | "kt" | "swift" | "cs" | "csharp" | "php" | "dart" | "zig" | "scala" | "css" | "json" => 1,
        "python" | "py" | "sh" | "bash" | "zsh" | "shell" | "ruby" | "rb" | "yaml" | "yml" | "toml" | "r" | "perl" | "nim" | "make" | "dockerfile" | "julia" | "elixir" => 2,
        "sql" | "lua" | "haskell" | "hs" | "ada" | "elm" => 3,
        _ => 0,
    }
}

/// The words of command of each family of languages.
const CODE_WORDS: [&str; 4] = [
    "",
    "as async await break case catch class const continue default do else enum export extends false final finally fn for func function if impl import in interface let loop match mod mut new null nil package private pub public return self static struct super switch this throw trait true try type typeof use var void while yield",
    "and as assert async await begin break case class def do done elif else elsif end esac except export false fi finally for from function global if import in is lambda let local module nil none not or pass raise require return self then true try unless until while with yield",
    "and as begin by case create data delete do else elseif end false from function group if in insert into is join left let local module nil not null of on or order return select set table then true type update values where while",
];

/// A line of code in pieces: its words of command bold, what it says in so many
/// words and its numbers in a colour, its remarks faint. `rem` says whether the line
/// begins inside a remark of several lines, and is told whether it ends in one.
fn code_toks(t: &str, lo: usize, hi: usize, fam: u8, rem: &mut bool, toks: &mut Vec<Tok>) {
    if fam == 0 {
        toks.push(tok(lo, hi, MONO, 0));
        return;
    }
    let b = t.as_bytes();
    let (mut i, mut plain) = (lo, lo);
    let put = |toks: &mut Vec<Tok>, plain: &mut usize, s: usize, e: usize, style: u8| {
        if s > *plain {
            toks.push(tok(*plain, s, MONO, 0));
        }
        toks.push(tok(s, e, MONO | style, 0));
        *plain = e;
    };
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    while i < hi {
        let c = b[i];
        // remarks: of several lines, and to the end of the line
        let from = if *rem {
            Some(i)
        } else if fam == 1 && has(b, i, hi, b"/*") {
            Some(i + 2)
        } else {
            None
        };
        if let Some(from) = from {
            let e = find(b, from, hi, b"*/").map(|j| j + 2);
            *rem = e.is_none();
            put(toks, &mut plain, i, e.unwrap_or(hi), DIM | ITAL);
            i = e.unwrap_or(hi);
            continue;
        }
        let to_end = match fam {
            1 => has(b, i, hi, b"//"),
            2 => c == b'#',
            _ => has(b, i, hi, b"--"),
        };
        if to_end {
            put(toks, &mut plain, i, hi, DIM | ITAL);
            break;
        }
        if c == b'"' || c == b'\'' || (c == b'`' && fam == 1) {
            let mut j = i + 1;
            while j < hi && b[j] != c {
                j += if b[j] == b'\\' { 2 } else { 1 };
            }
            // (a single ' that closes nothing nearby is no letter in quotes: a lifetime, an apostrophe)
            let closed = j < hi;
            if c != b'\'' || (closed && (fam != 1 || j - i <= 4)) {
                let e = (j + 1).min(hi);
                put(toks, &mut plain, i, e, TINT);
                i = e;
                continue;
            }
        }
        let after_word = i > lo && word(b[i - 1]);
        if c.is_ascii_digit() && !after_word {
            let mut j = i + 1;
            while j < hi && (word(b[j]) || (b[j] == b'.' && b.get(j + 1).is_some_and(|d| d.is_ascii_digit()))) {
                j += 1;
            }
            put(toks, &mut plain, i, j, TINT);
            i = j;
            continue;
        }
        if (c.is_ascii_alphabetic() || c == b'_') && !after_word {
            let mut j = i + 1;
            while j < hi && word(b[j]) {
                j += 1;
            }
            let w = &t[i..j];
            if CODE_WORDS[fam as usize].split(' ').any(|k| if fam == 1 { k == w } else { k.eq_ignore_ascii_case(w) }) {
                put(toks, &mut plain, i, j, BOLD);
            }
            i = j;
            continue;
        }
        i += 1;
    }
    if hi > plain {
        toks.push(tok(plain, hi, MONO, 0));
    }
}

/// The signs of mathematics by the names TeX has for them.
const SIGNS: &str = "alpha α beta β gamma γ delta δ epsilon ε varepsilon ε zeta ζ eta η theta θ vartheta ϑ iota ι kappa κ lambda λ mu μ nu ν xi ξ pi π rho ρ sigma σ tau τ upsilon υ phi φ varphi φ chi χ psi ψ omega ω Gamma Γ Delta Δ Theta Θ Lambda Λ Xi Ξ Pi Π Sigma Σ Phi Φ Psi Ψ Omega Ω sum ∑ prod ∏ int ∫ oint ∮ infty ∞ partial ∂ nabla ∇ cdot · times × div ÷ pm ± mp ∓ le ≤ leq ≤ ge ≥ geq ≥ ne ≠ neq ≠ approx ≈ equiv ≡ sim ∼ propto ∝ to → rightarrow → leftarrow ← leftrightarrow ↔ Rightarrow ⇒ Leftarrow ⇐ Leftrightarrow ⇔ implies ⇒ iff ⇔ mapsto ↦ in ∈ notin ∉ subset ⊂ subseteq ⊆ supset ⊃ cup ∪ cap ∩ emptyset ∅ forall ∀ exists ∃ neg ¬ land ∧ lor ∨ oplus ⊕ otimes ⊗ perp ⊥ angle ∠ circ ∘ bullet • star ⋆ dots … ldots … cdots ⋯ ell ℓ hbar ℏ aleph ℵ langle ⟨ rangle ⟩ lfloor ⌊ rfloor ⌋ lceil ⌈ rceil ⌉ ll ≪ gg ≫ cong ≅ prime ′ deg ° triangle △ setminus ∖ mid ∣ parallel ∥ therefore ∴ because ∵ supseteq ⊇ subsetneq ⊊ supsetneq ⊋ nsubseteq ⊈ sqsubseteq ⊑ sqcup ⊔ sqcap ⊓ uplus ⊎ bigcup ⋃ bigcap ⋂ bigwedge ⋀ bigvee ⋁ bigoplus ⊕ bigotimes ⊗ coprod ∐ iint ∬ iiint ∭ wedge ∧ vee ∨ lnot ¬ top ⊤ bot ⊥ vdash ⊢ models ⊨ dashv ⊣ varnothing ∅ complement ∁ nmid ∤ nparallel ∦ simeq ≃ asymp ≍ doteq ≐ triangleq ≜ prec ≺ succ ≻ preceq ≼ succeq ≽ lhd ⊲ rhd ⊳ unlhd ⊴ unrhd ⊵ triangleleft ⊲ triangleright ⊳ trianglelefteq ⊴ trianglerighteq ⊵ rtimes ⋊ ltimes ⋉ wr ≀ ast ∗ diamond ⋄ odot ⊙ ominus ⊖ oslash ⊘ uparrow ↑ downarrow ↓ updownarrow ↕ longrightarrow → longleftarrow ← Longrightarrow ⇒ Longleftrightarrow ⇔ longmapsto ↦ hookrightarrow ↪ twoheadrightarrow ↠ nearrow ↗ searrow ↘ gets ← ni ∋ nexists ∄ nleq ≰ ngeq ≱ lesssim ≲ gtrsim ≳ ncong ≇ nequiv ≢ measuredangle ∡ Re ℜ Im ℑ wp ℘ vdots ⋮ ddots ⋱ lVert ‖ rVert ‖ Vert ‖ lvert | rvert | vert | backslash \\ square □ Box □ blacksquare ∎ qed ∎ dagger † ddagger ‡ varpi ϖ varrho ϱ varsigma ς Upsilon Υ lt < gt > colon : smallsetminus ∖ lbrace { rbrace } clubsuit ♣ diamondsuit ♢ heartsuit ♡ spadesuit ♠ checkmark ✓ beth ℶ";
/// Letters and figures set high and set low, each after the plain one.
const HIGH: &str = "0⁰1¹2²3³4⁴5⁵6⁶7⁷8⁸9⁹+⁺−⁻-⁻=⁼(⁽)⁾nⁿiⁱaᵃbᵇcᶜdᵈeᵉfᶠgᵍhʰjʲkᵏlˡmᵐoᵒpᵖrʳsˢtᵗuᵘvᵛwʷxˣyʸzᶻTᵀ";
const LOW: &str = "0₀1₁2₂3₃4₄5₅6₆7₇8₈9₉+₊−₋-₋=₌(₍)₎aₐeₑhₕiᵢjⱼkₖlₗmₘnₙoₒpₚrᵣsₛtₜuᵤvᵥxₓ";

/// A formula, laid out: its pieces, each placed from the formula's left end and its base line.
#[derive(Default)]
pub struct MBox {
    pub w: f64,
    /// How far it reaches above the base line, and below it.
    pub up: f64,
    pub down: f64,
    pub bits: Vec<MBit>,
}

pub struct MBit {
    pub x: f64,
    /// Of writing the base line, of a stroke its top (down is more).
    pub y: f64,
    pub w: f64,
    pub px: f64,
    pub text: String,
    pub ital: bool,
    /// 0: writing; 1: a stroke `h` thick; 2: the sign of a root, `h` high;
    /// 3: a bracket `h` high (`text` says which).
    pub what: u8,
    pub h: f64,
}

impl MBox {
    fn add(&mut self, mut o: MBox, dx: f64, dy: f64) {
        for b in &mut o.bits {
            b.x += dx;
            b.y += dy;
        }
        self.bits.append(&mut o.bits);
        self.up = self.up.max(o.up - dy);
        self.down = self.down.max(o.down + dy);
        self.w = self.w.max(dx + o.w);
    }
    fn stroke(&mut self, x: f64, top: f64, w: f64, h: f64, px: f64, what: u8) {
        self.bits.push(MBit { x, y: top, w, px, text: String::new(), ital: false, what, h });
    }
    fn gap(w: f64) -> MBox {
        MBox { w, ..MBox::default() }
    }
}

/// A formula written the way TeX has it, set as mathematics is set: what is raised
/// is raised, a fraction stands over its stroke, a root under its sign. On a line
/// of its own (`alone`) fractions are full size and sums carry their bounds above
/// and below. `wd` measures a piece of writing.
pub fn formula(src: &str, px: f64, alone: bool, wd: &mut dyn FnMut(u8, f64, &str) -> f64) -> MBox {
    let mut m = Maths { c: src.chars().collect(), i: 0, wd, cell: false, lead: false, fenced: 0 };
    let mut out = MBox::default();
    while m.i < m.c.len() {
        let b = m.run(false, px, alone);
        let x = out.w;
        out.add(b, x, 0.0);
        // (a brace that closes nothing)
        m.i += 1;
    }
    out
}

struct Maths<'a> {
    c: Vec<char>,
    i: usize,
    wd: &'a mut dyn FnMut(u8, f64, &str) -> f64,
    /// Inside a matrix or the like: `&` and `\\` end what is being set.
    cell: bool,
    /// What is set next follows something (the right side of an equation that is lined up).
    lead: bool,
    /// How many `\left` are open: what is being set ends at their `\right`.
    fenced: u32,
}

impl Maths<'_> {
    fn text(&mut self, s: &str, ital: bool, px: f64) -> MBox {
        let w = (self.wd)(if ital { ITAL } else { 0 }, px, s);
        MBox { w, up: px * 0.72, down: px * 0.22, bits: vec![MBit { x: 0.0, y: 0.0, w, px, text: s.to_string(), ital, what: 0, h: 0.0 }] }
    }

    /// One sign, and what it is: 0 a thing, 1 an operation or relation (it has
    /// room around it), 2 a sum or the like, 3 a comma.
    fn sign(&mut self, ch: char, px: f64, alone: bool) -> (MBox, u8) {
        let ch = if ch == '-' { '−' } else { ch };
        let kind = if "+−=<>≤≥≠≈≡∼∝→←↔⇒⇐⇔↦∈∉⊂⊆⊃∪∩×÷·±∓∧∨⊕⊗≪≫≅∖∣∥⊇⊊⊋⊈⊑⊔⊓⊎⊢⊨⊣≃≍≐≜≺≻≼≽⊲⊳⊴⊵⋊⋉≀∗⋄⊙⊖⊘↑↓↪↠∋≰≱≲≳≇≢∤∦".contains(ch) {
            1
        } else if "∑∏∫∮∬∭⋃⋂⋀⋁∐".contains(ch) {
            2
        } else if ch == ',' || ch == ';' || ch == ':' {
            3
        } else {
            0
        };
        let ital = ch.is_ascii_alphabetic() || ('α'..='ω').contains(&ch) || ch == 'ϑ';
        let mut b = self.text(ch.encode_utf8(&mut [0; 4]), ital, if kind == 2 && alone { px * 1.5 } else { px });
        if kind == 2 && alone {
            // (a large sign sits lower: its middle is where the middle of the line is)
            let drop = px * 0.14;
            b.bits[0].y += drop;
            b.up = px * 0.95;
            b.down = px * 0.5;
        }
        (b, kind)
    }

    /// What stands here as one thing: a group in braces, a command, or a sign.
    fn arg(&mut self, px: f64) -> MBox {
        while self.c.get(self.i) == Some(&' ') {
            self.i += 1;
        }
        match self.c.get(self.i).copied() {
            Some('{') => self.braces(px, false),
            Some('\\') => self.cmd(px, false).map(|a| a.0).unwrap_or_default(),
            Some(ch) => {
                self.i += 1;
                self.sign(ch, px, false).0
            }
            None => MBox::default(),
        }
    }

    /// What is raised and what is lowered after the thing last set, if anything is.
    fn scripts(&mut self, px: f64) -> (Option<MBox>, Option<MBox>) {
        let (mut sup, mut sub) = (None, None);
        loop {
            match self.c.get(self.i) {
                Some('^') => {
                    self.i += 1;
                    sup = Some(self.arg(px * 0.7));
                }
                Some('_') => {
                    self.i += 1;
                    sub = Some(self.arg(px * 0.7));
                }
                _ => return (sup, sub),
            }
        }
    }

    fn run(&mut self, group: bool, px: f64, alone: bool) -> MBox {
        let mut out = MBox::default();
        // the thing last set: how high and how deep it is
        let mut last = (px * 0.72, px * 0.22);
        // nothing stands before: a minus here is a sign, not an operation
        let mut fresh = !std::mem::take(&mut self.lead);
        while let Some(&ch) = self.c.get(self.i) {
            // (in a matrix, a cell ends at `&`, a row at `\\`, and all of it at `\end`)
            if self.fenced > 0 && !group && ch == '\\' && self.c[self.i + 1..].starts_with(&['r', 'i', 'g', 'h', 't']) && !self.c.get(self.i + 6).is_some_and(|x| x.is_ascii_alphabetic()) {
                break;
            }
            if self.cell && !group && (ch == '&' || ch == '\\' && (self.c.get(self.i + 1) == Some(&'\\') || self.c[self.i + 1..].starts_with(&['e', 'n', 'd', '{']))) {
                break;
            }
            let (b, kind) = match ch {
                '}' => {
                    if group {
                        self.i += 1;
                    }
                    break;
                }
                '{' => (self.braces(px, alone), 0),
                '^' | '_' => {
                    let (sup, sub) = self.scripts(px);
                    let both = sup.is_some() && sub.is_some();
                    let rise = (last.0 - px * 0.3).max(px * if both { 0.46 } else { 0.4 });
                    let drop = (last.1 - px * 0.02).max(px * if both { 0.26 } else { 0.2 });
                    let x = out.w;
                    if let Some(s) = sup {
                        out.add(s, x, -rise);
                    }
                    if let Some(s) = sub {
                        out.add(s, x, drop);
                    }
                    out.w += px * 0.04;
                    continue;
                }
                ' ' => {
                    self.i += 1;
                    continue;
                }
                '~' => {
                    self.i += 1;
                    (MBox::gap(px * 0.3), 0)
                }
                '\\' => match self.cmd(px, alone) {
                    Some(a) => a,
                    None => continue,
                },
                _ => {
                    self.i += 1;
                    self.sign(ch, px, alone)
                }
            };
            // a sum on a line of its own carries its bounds above and below
            let b = if kind == 2 && alone {
                let (sup, sub) = self.scripts(px);
                let w = b.w.max(sup.as_ref().map_or(0.0, |s| s.w)).max(sub.as_ref().map_or(0.0, |s| s.w));
                let (ou, od, ow) = (b.up, b.down, b.w);
                let mut all = MBox::default();
                all.add(b, (w - ow) / 2.0, 0.0);
                if let Some(s) = sup {
                    let (sw, sd) = (s.w, s.down);
                    all.add(s, (w - sw) / 2.0, -(ou + px * 0.06 + sd));
                }
                if let Some(s) = sub {
                    let (sw, su) = (s.w, s.up);
                    all.add(s, (w - sw) / 2.0, od + px * 0.04 + su);
                }
                all.w = w + px * 0.16;
                all
            } else {
                b
            };
            let pad = if kind == 1 && !fresh { px * 0.22 } else { 0.0 };
            last = (b.up, b.down);
            let x = out.w + pad;
            out.add(b, x, 0.0);
            // (a comma alone in braces is the comma of a number, `3{,}14`: nothing after it)
            let lone = group && x == 0.0 && self.c.get(self.i) == Some(&'}');
            out.w += pad + if kind == 3 && !lone { px * 0.16 } else { 0.0 };
            fresh = kind == 1 || ch == '(' || ch == '[';
        }
        out
    }

    /// What stands in braces (within them, `&` is a sign like any other).
    fn braces(&mut self, px: f64, alone: bool) -> MBox {
        self.i += 1;
        let (cell, lead) = (std::mem::take(&mut self.cell), std::mem::take(&mut self.lead));
        let b = self.run(true, px, alone);
        self.cell = cell;
        self.lead = lead;
        b
    }

    /// The word in braces that follows `\begin` and `\end`.
    fn word(&mut self) -> String {
        while self.c.get(self.i) == Some(&' ') {
            self.i += 1;
        }
        if self.c.get(self.i) != Some(&'{') {
            return String::new();
        }
        let to = self.c[self.i..].iter().position(|x| *x == '}').map(|p| self.i + p).unwrap_or(self.c.len());
        let w: String = self.c[self.i + 1..to].iter().collect();
        self.i = (to + 1).min(self.c.len());
        w
    }

    /// Rows and columns between `\begin{…}` and `\end{…}`: a matrix in its brackets,
    /// cases behind their brace, equations lined up at their signs.
    fn env(&mut self, name: &str, px: f64, alone: bool) -> MBox {
        let kind = name.trim_end_matches('*');
        let lined = matches!(kind, "aligned" | "align" | "split" | "alignat" | "eqnarray");
        let mut spec: Vec<char> = Vec::new();
        if kind == "array" {
            spec = self.word().chars().filter(|c| matches!(c, 'l' | 'c' | 'r')).collect();
        }
        let s = if alone || lined { px } else { px * 0.8 };
        let was = (std::mem::replace(&mut self.cell, true), std::mem::take(&mut self.lead));
        let mut rows: Vec<Vec<MBox>> = vec![Vec::new()];
        loop {
            self.cell = true;
            self.lead = lined && rows.last().is_some_and(|r| r.len() % 2 == 1);
            let b = self.run(false, s, false);
            self.lead = false;
            rows.last_mut().unwrap().push(b);
            match (self.c.get(self.i), self.c.get(self.i + 1)) {
                (Some('&'), _) => self.i += 1,
                (Some('\\'), Some('\\')) => {
                    self.i += 2;
                    // (how much room is to follow, in square brackets: there is always the same)
                    if self.c.get(self.i) == Some(&'[') {
                        self.i = self.c[self.i..].iter().position(|x| *x == ']').map(|p| self.i + p + 1).unwrap_or(self.c.len());
                    }
                    rows.push(Vec::new());
                }
                (Some('\\'), _) => {
                    self.i += 4;
                    self.word();
                    break;
                }
                _ => break,
            }
        }
        (self.cell, self.lead) = was;
        // (a last row that holds nothing is none)
        if rows.len() > 1 && rows.last().is_some_and(|r| r.iter().all(|b| b.bits.is_empty())) {
            rows.pop();
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
        let mut cw = vec![0.0f64; cols];
        for r in &rows {
            for (i, b) in r.iter().enumerate() {
                cw[i] = cw[i].max(b.w);
            }
        }
        // where each column begins
        let mut cx = vec![0.0f64; cols];
        let mut x = 0.0;
        for i in 0..cols {
            if i > 0 {
                x += if lined {
                    if i % 2 == 1 { s * 0.22 } else { s * 1.6 }
                } else {
                    s * 0.9
                };
            }
            cx[i] = x;
            x += cw[i];
        }
        let gap = s * if lined { 0.42 } else { 0.32 };
        let high: Vec<(f64, f64)> = rows.iter().map(|r| r.iter().fold((s * 0.72, s * 0.22), |a, b| (a.0.max(b.up), a.1.max(b.down)))).collect();
        let whole: f64 = high.iter().map(|h| h.0 + h.1).sum::<f64>() + gap * (rows.len().max(1) - 1) as f64;
        // the middle of it all lies where the middle of the line is
        let axis = px * 0.27;
        let top = -(axis + whole / 2.0);
        let mut inner = MBox::default();
        let mut y = top;
        for (r, h) in rows.into_iter().zip(&high) {
            for (i, b) in r.into_iter().enumerate() {
                let side = match (lined, kind, spec.get(i)) {
                    (true, _, _) => i % 2 == 0,
                    (_, _, Some('r')) => true,
                    (_, "cases", _) | (_, _, Some('l')) => false,
                    _ => {
                        let dx = cx[i] + (cw[i] - b.w) / 2.0;
                        inner.add(b, dx, y + h.0);
                        continue;
                    }
                };
                let dx = if side { cx[i] + cw[i] - b.w } else { cx[i] };
                inner.add(b, dx, y + h.0);
            }
            y += h.0 + h.1 + gap;
        }
        inner.w = x;
        inner.up = -top;
        inner.down = whole + top;
        let (open, close) = match kind {
            "pmatrix" => ("(", ")"),
            "bmatrix" => ("[", "]"),
            "Bmatrix" => ("{", "}"),
            "vmatrix" | "Vmatrix" => ("|", "|"),
            "cases" => ("{", ""),
            _ => ("", ""),
        };
        let mut b = MBox::default();
        let fence = |b: &mut MBox, which: &str, x: f64| -> f64 {
            if which.is_empty() {
                return 0.0;
            }
            let w = s * if which == "|" { 0.2 } else if which == "[" || which == "]" { 0.3 } else { 0.42 };
            b.bits.push(MBit { x, y: top - s * 0.1, w, px: s, text: which.to_string(), ital: false, what: 3, h: whole + s * 0.2 });
            w
        };
        let ow = fence(&mut b, open, 0.0);
        let pad = if open.is_empty() && close.is_empty() { 0.0 } else { s * 0.12 };
        b.add(inner, ow + pad, 0.0);
        let cw = fence(&mut b, close, ow + pad + x + pad);
        b.w = ow + pad + x + if close.is_empty() { 0.0 } else { pad } + cw;
        b.up += s * 0.1;
        b.down += s * 0.1;
        b
    }

    /// The bracket named after `\left` or `\right` (nothing for a dot).
    fn delim(&mut self) -> String {
        while self.c.get(self.i) == Some(&' ') {
            self.i += 1;
        }
        let Some(&ch) = self.c.get(self.i) else { return String::new() };
        self.i += 1;
        if ch != '\\' {
            return match ch {
                '.' => String::new(),
                '<' => "⟨".to_string(),
                '>' => "⟩".to_string(),
                x => x.to_string(),
            };
        }
        let from = self.i;
        while self.c.get(self.i).is_some_and(|x| x.is_ascii_alphabetic()) {
            self.i += 1;
        }
        if self.i == from {
            let ch = self.c.get(self.i).copied().unwrap_or(' ');
            self.i += 1;
            return if ch == '|' { "‖".to_string() } else { ch.to_string() };
        }
        let name: String = self.c[from..self.i].iter().collect();
        match name.as_str() {
            "langle" => "⟨",
            "rangle" => "⟩",
            "lfloor" => "⌊",
            "rfloor" => "⌋",
            "lceil" => "⌈",
            "rceil" => "⌉",
            "lbrace" => "{",
            "rbrace" => "}",
            "lVert" | "rVert" | "Vert" => "‖",
            _ => "|",
        }
        .to_string()
    }

    /// What stands between two brackets, and the brackets: written, if it is no higher
    /// than a line; drawn as high as it is, if it is.
    fn fence(&mut self, inner: MBox, open: &str, close: &str, px: f64) -> MBox {
        let mut b = MBox::default();
        if inner.up <= px * 0.86 && inner.down <= px * 0.34 {
            let mut x = 0.0;
            if !open.is_empty() {
                let o = self.text(open, false, px);
                x = o.w;
                b.add(o, 0.0, 0.0);
            }
            let w = inner.w;
            b.add(inner, x, 0.0);
            x += w;
            if !close.is_empty() {
                let c = self.text(close, false, px);
                let cw = c.w;
                b.add(c, x, 0.0);
                x += cw;
            }
            b.w = x;
            return b;
        }
        let (top, whole, iw) = (-inner.up, inner.up + inner.down, inner.w);
        let width = |which: &str| px * match which { "" => 0.0, "|" => 0.2, "[" | "]" | "⌊" | "⌋" | "⌈" | "⌉" => 0.3, "‖" | "⟨" | "⟩" => 0.34, _ => 0.42 };
        let pad = px * 0.1;
        let (ow, cw) = (width(open), width(close));
        if !open.is_empty() {
            b.bits.push(MBit { x: 0.0, y: top - px * 0.06, w: ow, px, text: open.to_string(), ital: false, what: 3, h: whole + px * 0.12 });
        }
        b.add(inner, ow + pad, 0.0);
        if !close.is_empty() {
            b.bits.push(MBit { x: ow + pad + iw + pad, y: top - px * 0.06, w: cw, px, text: close.to_string(), ital: false, what: 3, h: whole + px * 0.12 });
        }
        b.w = ow + pad + iw + pad + cw;
        b.up += px * 0.06;
        b.down += px * 0.06;
        b
    }

    fn cmd(&mut self, px: f64, alone: bool) -> Option<(MBox, u8)> {
        self.i += 1;
        let from = self.i;
        while self.c.get(self.i).is_some_and(|x| x.is_ascii_alphabetic()) {
            self.i += 1;
        }
        if self.i == from {
            // (a sign after the stroke: room of some width, or the sign itself)
            let ch = self.c.get(self.i).copied();
            self.i += 1;
            return match ch {
                Some(',') => Some((MBox::gap(px * 0.17), 0)),
                Some(':') => Some((MBox::gap(px * 0.22), 0)),
                Some(';') => Some((MBox::gap(px * 0.28), 0)),
                Some(' ' | '\\') => Some((MBox::gap(px * 0.3), 0)),
                Some('!') | None => None,
                Some('|') => Some((self.sign('‖', px, false).0, 0)),
                Some(x) => Some((self.sign(x, px, false).0, 0)),
            };
        }
        let name: String = self.c[from..self.i].iter().collect();
        let thin = (px * 0.055).max(0.5);
        let b = match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let s = if name == "dfrac" || (alone && name == "frac") { px } else { px * 0.74 };
                let (num, den) = (self.arg(s), self.arg(s));
                // the stroke lies where the middle of the line is
                let (axis, gap, side) = (px * 0.27, px * 0.1, px * 0.1);
                let w = num.w.max(den.w) + px * 0.24;
                let (nw, dw, nd, du) = (num.w, den.w, num.down, den.up);
                let mut b = MBox::default();
                b.add(num, side + (w - nw) / 2.0, -(axis + thin / 2.0 + gap + nd));
                b.add(den, side + (w - dw) / 2.0, -axis + thin / 2.0 + gap + du);
                b.stroke(side, -axis - thin / 2.0, w, thin, px, 1);
                b.w = w + 2.0 * side;
                b
            }
            "binom" | "dbinom" | "tbinom" => {
                // one over the other, in brackets and without a stroke
                let s = if alone { px } else { px * 0.74 };
                let (over, under) = (self.arg(s), self.arg(s));
                let (axis, gap) = (px * 0.27, px * 0.06);
                let w = over.w.max(under.w);
                let (ow, uw, od, uu) = (over.w, under.w, over.down, under.up);
                let mut inner = MBox::default();
                inner.add(over, (w - ow) / 2.0, -(axis + gap + od));
                inner.add(under, (w - uw) / 2.0, -axis + gap + uu);
                // (the brackets are as high as what they hold)
                let high = (inner.up + inner.down) / 0.94;
                let open = self.text("(", false, high);
                let close = self.text(")", false, high);
                let (bw, sink) = (open.w, inner.down - high * 0.22);
                let mut b = MBox::default();
                b.add(open, 0.0, sink);
                b.add(inner, bw, 0.0);
                let x = bw + w;
                b.add(close, x, sink);
                b
            }
            "lim" | "max" | "min" | "sup" | "inf" | "limsup" | "liminf" => {
                // (on a line of its own, what it runs over stands beneath it)
                let mut b = self.text(match name.as_str() { "limsup" => "lim sup", "liminf" => "lim inf", n => n }, false, px);
                if !matches!(self.c.get(self.i), Some('_' | '^')) {
                    b.w += px * 0.14;
                }
                return Some((b, 2));
            }
            "sqrt" => {
                let mut index = None;
                if self.c.get(self.i) == Some(&'[') {
                    let to = self.c[self.i..].iter().position(|x| *x == ']').map(|p| self.i + p).unwrap_or(self.c.len());
                    index = Some(self.c[self.i + 1..to].iter().collect::<String>());
                    self.i = (to + 1).min(self.c.len());
                }
                let body = self.arg(px);
                let (top, hook) = (body.up + px * 0.12, px * 0.5);
                let h = top + body.down;
                let mut b = MBox::default();
                let mut x = 0.0;
                if let Some(n) = index {
                    // (which root: small, in the crook of the sign)
                    let nb = self.text(&n, false, px * 0.55);
                    x = (nb.w - hook * 0.4).max(0.0);
                    b.add(nb, 0.0, -top + h * 0.46);
                }
                let bw = body.w;
                b.stroke(x, -top, hook + bw + px * 0.06, h, px, 2);
                b.add(body, x + hook, 0.0);
                b.up = b.up.max(top + thin);
                b.w = x + hook + bw + px * 0.12;
                b
            }
            "bmod" | "mod" | "pmod" => {
                // (the remainder: `a mod n`, or `(mod n)` after a congruence)
                let mut b = MBox::gap(px * 0.28);
                let word = self.text(if name == "pmod" { "(mod" } else { "mod" }, false, px);
                let (x, w) = (b.w, word.w);
                b.add(word, x, 0.0);
                b.w = x + w + px * 0.28;
                if name == "pmod" {
                    let n = self.arg(px);
                    let (x, w) = (b.w, n.w);
                    b.add(n, x, 0.0);
                    let close = self.text(")", false, px);
                    let cw = close.w;
                    b.add(close, x + w, 0.0);
                    b.w = x + w + cw;
                }
                b
            }
            "text" | "textrm" | "textbf" | "textit" | "mathrm" | "mathbf" | "mathit" | "mathcal" | "mathfrak" | "mathscr" | "mathsf" | "mathtt" | "operatorname" | "mathbb" => {
                // (what stands in the braces, as it stands)
                let mut s = String::new();
                while self.c.get(self.i) == Some(&' ') {
                    self.i += 1;
                }
                if self.c.get(self.i) == Some(&'{') {
                    self.i += 1;
                    let mut deep = 0;
                    while let Some(&ch) = self.c.get(self.i) {
                        self.i += 1;
                        if ch == '{' {
                            deep += 1;
                        } else if ch == '}' {
                            if deep == 0 {
                                break;
                            }
                            deep -= 1;
                        }
                        s.push(ch);
                    }
                } else if let Some(&ch) = self.c.get(self.i) {
                    self.i += 1;
                    s.push(ch);
                }
                if name == "mathbb" {
                    s = s.chars().map(|x| "RℝNℕZℤQℚCℂPℙHℍ".split_once(x).and_then(|p| p.1.chars().next()).filter(|_| x.is_ascii()).unwrap_or(x)).collect();
                }
                self.text(&s, name == "mathit" || name == "textit", px)
            }
            "vec" | "overrightarrow" | "hat" | "widehat" | "bar" | "overline" | "dot" | "ddot" | "tilde" | "widetilde" => {
                let mut b = self.arg(px);
                let mark = match name.as_str() {
                    "vec" | "overrightarrow" => '\u{20d7}',
                    "hat" | "widehat" => '\u{302}',
                    "dot" => '\u{307}',
                    "ddot" => '\u{308}',
                    "tilde" | "widetilde" => '\u{303}',
                    _ => ' ',
                };
                if mark != ' ' {
                    if let Some(bit) = b.bits.iter_mut().rfind(|bit| bit.what == 0) {
                        bit.text.push(mark);
                    }
                } else {
                    let (w, up) = (b.w, b.up);
                    b.stroke(0.0, -(up + px * 0.04), w, thin, px, 1);
                    b.up = up + px * 0.1;
                }
                b
            }
            "left" => {
                // brackets that grow with what they hold
                let open = self.delim();
                self.fenced += 1;
                let (cell, lead) = (std::mem::take(&mut self.cell), std::mem::take(&mut self.lead));
                let inner = self.run(false, px, alone);
                self.cell = cell;
                self.lead = lead;
                self.fenced -= 1;
                let close = if self.c[self.i.min(self.c.len())..].starts_with(&['\\', 'r', 'i', 'g', 'h', 't']) {
                    self.i += 6;
                    self.delim()
                } else {
                    String::new()
                };
                self.fence(inner, &open, &close, px)
            }
            "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "displaystyle" | "textstyle" | "limits" | "nolimits" | "boldsymbol" | "bm" => {
                if name == "right" && self.c.get(self.i) == Some(&'.') {
                    self.i += 1;
                }
                return None;
            }
            "quad" => MBox::gap(px),
            "qquad" => MBox::gap(px * 2.0),
            "begin" => {
                let which = self.word();
                self.env(&which, px, alone)
            }
            "end" => {
                self.word();
                return None;
            }
            _ => {
                let mut words = SIGNS.split(' ');
                while let (Some(k), Some(v)) = (words.next(), words.next()) {
                    if k == name {
                        return Some(self.sign(v.chars().next().unwrap_or(' '), px, alone));
                    }
                }
                // (sin, log, lim: names that are written as they are, upright)
                let mut b = self.text(&name, false, px);
                b.w += px * 0.14;
                b
            }
        };
        Some((b, 0))
    }
}

/// A formula as TeX has it, in the signs of plain writing: `x^2` is x², `\alpha` is α,
/// `\frac{a}{b}` is a/b. (It is set in one line: nothing is stacked.)
pub fn tex(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = String::new();
    while i < c.len() {
        out.push_str(&tex_run(&c, &mut i, false));
        // (a brace that closes nothing)
        i += 1;
    }
    out
}

fn tex_run(c: &[char], i: &mut usize, group: bool) -> String {
    let mut out = String::new();
    while let Some(&ch) = c.get(*i) {
        match ch {
            '}' => {
                if group {
                    *i += 1;
                }
                break;
            }
            '{' => {
                *i += 1;
                out.push_str(&tex_run(c, i, true));
            }
            '\\' => out.push_str(&tex_cmd(c, i)),
            '^' | '_' => {
                *i += 1;
                let a = tex_arg(c, i);
                let set = if ch == '^' { HIGH } else { LOW };
                let small: Option<String> = a.chars().map(|x| set.char_indices().find(|p| p.1 == x).and_then(|p| set[p.0 + x.len_utf8()..].chars().next())).collect();
                match small {
                    Some(s) if !a.is_empty() => out.push_str(&s),
                    _ if a.chars().count() == 1 => {
                        out.push(ch);
                        out.push_str(&a);
                    }
                    _ => {
                        out.push(ch);
                        out.push('(');
                        out.push_str(&a);
                        out.push(')');
                    }
                }
            }
            '~' => {
                *i += 1;
                out.push(' ');
            }
            '-' => {
                *i += 1;
                out.push('−');
            }
            _ => {
                *i += 1;
                out.push(ch);
            }
        }
    }
    out
}

/// What stands at `i`: a group in braces, a command, or one sign.
fn tex_arg(c: &[char], i: &mut usize) -> String {
    while c.get(*i) == Some(&' ') {
        *i += 1;
    }
    match c.get(*i) {
        Some('{') => {
            *i += 1;
            tex_run(c, i, true)
        }
        Some('\\') => tex_cmd(c, i),
        Some(&ch) => {
            *i += 1;
            ch.to_string()
        }
        None => String::new(),
    }
}

fn tex_cmd(c: &[char], i: &mut usize) -> String {
    *i += 1;
    let from = *i;
    while c.get(*i).is_some_and(|x| x.is_ascii_alphabetic()) {
        *i += 1;
    }
    if *i == from {
        // (a sign after the stroke: a space of some width, or the sign itself)
        let ch = c.get(*i).copied();
        *i += 1;
        return match ch {
            Some(',' | ';' | ':' | ' ' | '\\') => " ".to_string(),
            Some('!') | None => String::new(),
            Some('|') => "‖".to_string(),
            Some(x) => x.to_string(),
        };
    }
    let name: String = c[from..*i].iter().collect();
    // more than one thing is put in brackets, so that it stays together
    let whole = |s: String| if s.chars().count() > 1 && !s.chars().all(|x| x.is_ascii_alphanumeric() || !x.is_ascii()) { format!("({s})") } else { s };
    let over = |c: &[char], i: &mut usize, mark: char| {
        let mut a = tex_arg(c, i);
        a.push(mark);
        a
    };
    match name.as_str() {
        "frac" | "dfrac" | "tfrac" => {
            let a = whole(tex_arg(c, i));
            let b = whole(tex_arg(c, i));
            format!("{a}/{b}")
        }
        "sqrt" => {
            let mut out = String::new();
            if c.get(*i) == Some(&'[') {
                let to = c[*i..].iter().position(|x| *x == ']').map(|p| *i + p).unwrap_or(c.len());
                let n: String = c[*i + 1..to].iter().collect();
                out = tex(&format!("^{{{n}}}"));
                *i = (to + 1).min(c.len());
            }
            out.push('√');
            out.push_str(&whole(tex_arg(c, i)));
            out
        }
        "text" | "textrm" | "textbf" | "textit" | "mathrm" | "mathbf" | "mathit" | "mathcal" | "mathfrak" | "mathscr" | "mathsf" | "mathtt" | "operatorname" => tex_arg(c, i),
        "bmod" | "mod" => " mod ".to_string(),
        "pmod" => format!(" (mod {})", tex_arg(c, i)),
        "limsup" => "lim sup".to_string(),
        "liminf" => "lim inf".to_string(),
        "mathbb" => tex_arg(c, i).chars().map(|x| "RℝNℕZℤQℚCℂPℙHℍ".split_once(x).and_then(|p| p.1.chars().next()).filter(|_| x.is_ascii()).unwrap_or(x)).collect(),
        "vec" | "overrightarrow" => over(c, i, '\u{20d7}'),
        "hat" | "widehat" => over(c, i, '\u{302}'),
        "ddot" => over(c, i, '\u{308}'),
        "widetilde" => over(c, i, '\u{303}'),
        "bar" | "overline" => over(c, i, '\u{304}'),
        "dot" => over(c, i, '\u{307}'),
        "tilde" => over(c, i, '\u{303}'),
        "left" | "right" | "big" | "Big" | "bigg" | "Bigg" | "bigl" | "bigr" | "Bigl" | "Bigr" | "displaystyle" | "textstyle" | "limits" | "nolimits" | "boldsymbol" | "bm" => {
            if (name == "left" || name == "right") && c.get(*i) == Some(&'.') {
                *i += 1;
            }
            String::new()
        }
        "begin" | "end" => {
            // (in plain writing, the rows of a matrix stand one after the other)
            if c.get(*i) == Some(&'{') {
                *i = c[*i..].iter().position(|x| *x == '}').map(|p| *i + p + 1).unwrap_or(c.len());
            }
            String::new()
        }
        "quad" | "qquad" => "  ".to_string(),
        _ => {
            let mut words = SIGNS.split(' ');
            while let (Some(k), Some(v)) = (words.next(), words.next()) {
                if k == name {
                    return v.to_string();
                }
            }
            // (sin, log, lim: names that are written as they are)
            name
        }
    }
}

/// The cells of a row of a table - `| one | two |` - as byte ranges of the line, trimmed.
/// (A bar inside `[[a|b]]` or in code divides nothing.)
pub fn table_cells(line: &str) -> Option<Vec<(usize, usize)>> {
    let tr = line.trim();
    if !tr.starts_with('|') || tr.len() < 2 {
        return None;
    }
    let lead = line.len() - line.trim_start().len();
    let b = line.as_bytes();
    let end = lead + tr.len();
    let (mut cells, mut from, mut i) = (Vec::new(), lead + 1, lead + 1);
    let (mut deep, mut code) = (0, false);
    while i < end {
        match b[i] {
            b'`' => code = !code,
            b'\\' => i += 1,
            b'[' if !code && b.get(i + 1) == Some(&b'[') => deep += 1,
            b']' if !code && b.get(i + 1) == Some(&b']') && deep > 0 => deep -= 1,
            b'|' if !code && deep == 0 => {
                cells.push((from, i));
                from = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    if from < end {
        cells.push((from, end));
    }
    // (trimmed)
    for c in &mut cells {
        let t = &line[c.0..c.1];
        let a = t.len() - t.trim_start().len();
        *c = (c.0 + a, c.0 + a + t.trim().len());
    }
    Some(cells)
}

/// A table that begins at byte `ls` of a text: a row of heads, a row of dashes
/// (`|---|---|`), and rows. Returns the lines of the head and of the rows (as byte
/// ranges of the text), and where the text goes on after the table.
pub fn table_at(t: &str, ls: usize) -> Option<((usize, usize), Vec<(usize, usize)>, usize)> {
    let mut lines = Vec::new();
    let mut off = ls;
    for line in t.get(ls..)?.split('\n') {
        if !line.trim_start().starts_with('|') {
            break;
        }
        lines.push((off, off + line.len()));
        off += line.len() + 1;
    }
    if lines.len() < 2 {
        return None;
    }
    let rule = table_cells(&t[lines[1].0..lines[1].1])?;
    let dashes = |c: &(usize, usize)| {
        let s = t[lines[1].0 + c.0..lines[1].0 + c.1].trim_matches(':');
        !s.is_empty() && s.bytes().all(|x| x == b'-')
    };
    if rule.is_empty() || !rule.iter().all(dashes) {
        return None;
    }
    Some((lines[0], lines[2..].to_vec(), off.min(t.len() + 1)))
}

/// What a cell of a table works out, if it says so: `=sum`, `=avg`, `=count`, `=min`, `=max`.
pub fn cell_calc(cell: &str) -> Option<&'static str> {
    ["=sum", "=avg", "=count", "=min", "=max"].into_iter().find(|k| cell.trim().eq_ignore_ascii_case(k))
}

/// The rows of a table put in the order of one of its columns - upward, or downward
/// when they stand upward already. Numbers go by their value when the whole column
/// is numbers; rows that work something out stay at the foot. `at` is where the head
/// of the column is written. Returns the text with the rows in their new order.
pub fn sort_table(t: &str, at: usize) -> Option<String> {
    let ls = t[..at.min(t.len())].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let (head, rows, _) = table_at(t, ls)?;
    let col = table_cells(&t[head.0..head.1])?.iter().position(|c| head.0 + c.0 <= at && at <= head.0 + c.1)?;
    let cell = |r: &(usize, usize)| -> &str {
        let line = &t[r.0..r.1];
        table_cells(line).and_then(|c| c.get(col).map(|c| &line[c.0..c.1])).unwrap_or("")
    };
    let works = |r: &(usize, usize)| table_cells(&t[r.0..r.1]).is_some_and(|c| c.iter().any(|c| cell_calc(&t[r.0 + c.0..r.0 + c.1]).is_some()));
    let (foot, mut body): (Vec<_>, Vec<_>) = rows.iter().cloned().partition(works);
    if body.len() < 2 {
        return None;
    }
    let numbers = body.iter().all(|r| cell(r).is_empty() || crate::query::last_number(cell(r)).is_some());
    let cmp = |a: &(usize, usize), b: &(usize, usize)| {
        if numbers {
            let v = |r| crate::query::last_number(cell(r)).unwrap_or(f64::NEG_INFINITY);
            v(a).partial_cmp(&v(b)).unwrap_or(std::cmp::Ordering::Equal)
        } else {
            cell(a).to_lowercase().cmp(&cell(b).to_lowercase())
        }
    };
    let up = body.windows(2).all(|w| cmp(&w[0], &w[1]) != std::cmp::Ordering::Greater);
    body.sort_by(cmp);
    if up {
        body.reverse();
    }
    let (from, to) = (rows[0].0, rows[rows.len() - 1].1);
    let lines: Vec<&str> = body.iter().chain(foot.iter()).map(|r| &t[r.0..r.1]).collect();
    Some(format!("{}{}{}", &t[..from], lines.join("\n"), &t[to..]))
}

/// The first place a text names `name` in plain words - not in a link, not in code,
/// not as part of a longer word: where it begins and ends.
pub fn mention(text: &str, name: &str) -> Option<(usize, usize)> {
    let (low, name) = (text.to_lowercase(), name.trim().to_lowercase());
    if low.len() != text.len() || name.chars().count() < 3 {
        return None;
    }
    let links: Vec<(usize, usize)> = scan(text).links.iter().map(|l| (l.s as usize, l.e as usize)).collect();
    let (mut off, mut fence) = (0, false);
    for line in low.split('\n') {
        let here = off;
        off += line.len() + 1;
        let tr = line.trim_start();
        if tr.starts_with("```") {
            fence = !fence;
            continue;
        }
        if fence || brace_line(tr.trim_end()).is_some() {
            continue;
        }
        let mut i = 0;
        while let Some(a) = line[i..].find(&name) {
            let (s, e) = (here + i + a, here + i + a + name.len());
            i += a + name.len();
            let alone = !low[..s].chars().next_back().is_some_and(|c| c.is_alphanumeric()) && !low[e..].chars().next().is_some_and(|c| c.is_alphanumeric());
            let coded = line[..s - here].matches('`').count() % 2 == 1;
            if alone && !coded && !links.iter().any(|l| s < l.1 && e > l.0) {
                return Some((s, e));
            }
        }
    }
    None
}

/// A tag that says something about its note to the notebook itself - `#pin`,
/// `#conflict`, `#template/day` - and promises no note of that name.
pub fn marker_tag(name: &str) -> bool {
    let n = name.trim();
    n.eq_ignore_ascii_case("pin") || n.eq_ignore_ascii_case("conflict") || n.get(..9).is_some_and(|p| p.eq_ignore_ascii_case("template/"))
}

/// Can a name be written as a tag - `#name`?
pub fn tag_word(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty() && is_word(b[0]) && !b[0].is_ascii_digit() && b.iter().all(|&c| is_word(c) || matches!(c, b'-' | b'_' | b'/'))
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// A text in which every link to `old` leads to `new` instead - `[[old]]`, `[[old|words]]`,
/// `![[old]]`, `#old`, and the `[[old]]` of a list's filter - and how many were changed.
pub fn relink(text: &str, old: &str, new: &str) -> Option<(String, usize)> {
    // (from, to, what goes there)
    let mut cuts: Vec<(usize, usize, String)> = Vec::new();
    for l in scan(text).links {
        let (s, e) = (l.s as usize, (l.e as usize).min(text.len()));
        if matches!(l.kind, LinkKind::Url) || s >= e || !text.is_char_boundary(s) || !text.is_char_boundary(e) {
            continue;
        }
        let tok = &text[s..e];
        if let Some(tag) = tok.strip_prefix('#') {
            if same_name(tag, old) {
                cuts.push((s, e, if tag_word(new) { format!("#{new}") } else { format!("[[{new}]]") }));
            }
            continue;
        }
        let Some(open) = tok.find("[[") else { continue };
        let Some(close) = tok[open..].find("]]") else { continue };
        let inner = &tok[open + 2..open + close];
        let name = inner.split('|').next().unwrap_or("");
        if same_name(name, old) {
            cuts.push((s + open + 2, s + open + 2 + name.len(), new.to_string()));
        }
    }
    // the filters of lists are no links, but name notes all the same
    let mut off = 0;
    for line in text.split('\n') {
        if list_line(line.trim()).is_some() {
            let mut i = 0;
            while let Some(a) = line[i..].find("[[") {
                let from = i + a + 2;
                let Some(z) = line[from..].find("]]") else { break };
                if same_name(&line[from..from + z], old) {
                    cuts.push((off + from, off + from + z, new.to_string()));
                }
                i = from + z + 2;
            }
        }
        off += line.len() + 1;
    }
    if cuts.is_empty() {
        return None;
    }
    cuts.sort_by_key(|c| c.0);
    let mut out = String::with_capacity(text.len() + 16);
    let mut at = 0;
    let mut n = 0;
    for (s, e, with) in cuts {
        if s < at {
            continue;
        }
        out.push_str(&text[at..s]);
        out.push_str(&with);
        at = e;
        n += 1;
    }
    out.push_str(&text[at..]);
    Some((out, n))
}

/// A heading as a name: trimmed, without emphasis marks.
pub fn plain_title(s: &str) -> String {
    let mut t = s.replace("**", "").replace("==", "").replace("~~", "");
    t.retain(|c| c != '*' && c != '`');
    t.trim().to_string()
}

// ---------------------------------------------------------------- direction

/// Is this a letter of a script that is written from right to left?
pub fn is_rtl(c: char) -> bool {
    matches!(c as u32, 0x590..=0x8ff | 0xfb1d..=0xfdff | 0xfe70..=0xfeff | 0x10800..=0x10fff | 0x1e800..=0x1efff)
}

/// Does a text read from right to left? Its first letter decides; None when it has none.
pub fn reads_rtl(s: &str) -> Option<bool> {
    s.chars().find(|c| c.is_alphabetic()).map(is_rtl)
}

/// Turn a line that was set from the left into one that reads from the right:
/// everything changes sides, and runs of left-to-right words keep their own order.
fn mirror(items: &mut [Item], lo: f64, hi: f64) {
    // 0: right-to-left, 1: left-to-right words, 2: neither (spaces, signs, numbers)
    let class: Vec<u8> = items
        .iter()
        .map(|it| {
            if it.kind != Kind::Text {
                3
            } else if it.text.chars().any(is_rtl) {
                0
            } else if it.text.chars().any(|c| c.is_alphabetic()) {
                1
            } else {
                2
            }
        })
        .collect();
    for (it, c) in items.iter_mut().zip(&class) {
        it.x = lo + hi - it.x - it.w;
        it.rtl = *c != 1;
    }
    let mut i = 0;
    while i < items.len() {
        if class[i] != 1 {
            i += 1;
            continue;
        }
        let mut j = i;
        let mut k = i + 1;
        while k < items.len() && (class[k] == 1 || class[k] == 2) {
            if class[k] == 1 {
                j = k;
            }
            k += 1;
        }
        if j > i {
            let mut x = items[j].x;
            for it in &mut items[i..=j] {
                it.x = x;
                it.rtl = false;
                x += it.w;
            }
        }
        i = j + 1;
    }
}

// ---------------------------------------------------------------- layout

struct Row {
    x: f64,
    hang: f64,
    line_x: f64,
    i0: usize,
    s: usize,
    has_word: bool,
    /// The stretch the paragraph is set in, for mirroring lines that read from right to left.
    lo: f64,
    hi: f64,
    /// The room the line needs beyond that of a line of writing: above it, and below.
    up: f64,
    down: f64,
    /// The formulas on the line: their items, where each begins and how wide it is.
    boxes: Vec<(usize, usize, f64, f64)>,
}

struct Flow<'a> {
    o: &'a Opts,
    cx: &'a mut dyn Ctx,
    out: Layout,
    y: f64,
    trail: Vec<String>,
    /// Does the paragraph being set read from right to left?
    rtl: bool,
    /// Above nought while what a module has said is being set (see `asked`).
    guest: u32,
    /// What a style sheet gives the pieces of the note (see `Room`): its lines, by where
    /// they begin, and words in them.
    line_rooms: std::collections::HashMap<u32, Room>,
    span_rooms: Vec<Room>,
    /// How many times as large the line being set is written as the note.
    size: f64,
}

const HEAD_PX: [f64; 6] = [28.0, 23.0, 19.5, 17.0, 16.0, 16.0];
thread_local! {
    /// How far apart lines are, in heights of their writing - unless a style sheet says otherwise.
    static LEAD: std::cell::Cell<f64> = const { std::cell::Cell::new(1.42) };
}
thread_local! {
    /// Where a style sheet puts the lines: 0 where the writing begins, 1 left, 2 in the middle, 3 right.
    static ALIGN: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}
thread_local! {
    /// What is laid out is a card: nothing is written beneath a picture, a film or a sound.
    static BARE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// On a card, what a picture, a film or a sound is called is not written beneath it:
/// its name may be what is asked for. In force for what is laid out next, until set back.
pub fn set_bare(on: bool) {
    BARE.with(|b| b.set(on));
}
/// What a style sheet gives a piece of a note that takes room: a size for its writing,
/// and room around it - margin, padding, the width of a border. A note is laid out with
/// these (see `set_rooms`): the piece is as large as said, and what follows it moves over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    /// The source bytes the piece stands for: of a line of the note - a head, a paragraph,
    /// an entry of a list, a line of code, a row of a table - the whole line.
    pub s: u32,
    pub e: u32,
    /// A line of the note, or (false) words in one.
    pub line: bool,
    /// How many times as large its writing is as the note's own would be there.
    pub size: f64,
    /// The room above it, to its right, beneath it and to its left, in the note's measure.
    /// (Words in a line have room beside them only.)
    pub t: f64,
    pub r: f64,
    pub b: f64,
    pub l: f64,
}

thread_local! {
    /// The rooms that what is laid out next is laid out with.
    static ROOMS: std::cell::RefCell<Vec<Room>> = const { std::cell::RefCell::new(Vec::new()) };
}
/// What is laid out next is laid out with these rooms (and what comes after it without).
pub fn set_rooms(rooms: Vec<Room>) {
    ROOMS.with(|r| *r.borrow_mut() = rooms);
}

/// The rooms a style sheet gives the pieces of a note, from what the browser says of the
/// note written out for it (`as_dom` of `lay`; see `noteRooms` in boot.js). Of each
/// piece: which one it is (a piece may come in several rows), the first and the last of a
/// run of its items, what it is (1 a line of the note, 2 a picture or a film, 4 a cell of
/// a table), how large its writing is, the room above it, to its right, beneath it and to
/// its left - and the same four of what it lies in: a list, a quote, a table, a piece of
/// code. `k`: how many times as large the whole note is written (rooms are measured in
/// what is seen; a note is laid out in its own measure and made larger afterwards).
///
/// What another note, a list or a module has put into the note has no place of its own in
/// what is written, and is given no room.
pub fn rooms_of(text: &str, lay: &Layout, recs: &[[f64; 13]], k: f64) -> Vec<Room> {
    let k = if k.is_finite() && k > 0.0 { k } else { 1.0 };
    let len = |v: f64| if v.is_finite() { (v / k).clamp(-400.0, 400.0) } else { 0.0 };
    let line_of = |at: usize| {
        let at = at.min(text.len());
        let s = text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let e = text[at..].find('\n').map(|i| at + i).unwrap_or(text.len());
        (s, e)
    };
    // (the lines of code: the room of the piece of code they are in lies around its fences)
    let mut fences: Vec<(usize, usize)> = Vec::new();
    {
        let (mut off, mut open) = (0, None);
        for line in text.split('\n') {
            if classify(line, open.is_some()).kind == LineKind::Fence {
                match open.take() {
                    Some(from) => fences.push((from, off)),
                    None => open = Some(off),
                }
            }
            off += line.len() + 1;
        }
        if let Some(from) = open {
            fences.push((from, usize::MAX));
        }
    }
    let mut lines: std::collections::BTreeMap<u32, Room> = std::collections::BTreeMap::new();
    let mut spans: Vec<Room> = Vec::new();
    let line = |lines: &mut std::collections::BTreeMap<u32, Room>, at: usize| -> u32 {
        let (s, e) = line_of(at);
        lines.entry(s as u32).or_insert(Room { s: s as u32, e: e as u32, line: true, size: 1.0, t: 0.0, r: 0.0, b: 0.0, l: 0.0 });
        s as u32
    };
    // (what a picture has around it is added to what its line has: of several in a row, the most)
    let mut beside: std::collections::BTreeMap<u32, [f64; 4]> = std::collections::BTreeMap::new();
    let mut n = 0;
    while n < recs.len() {
        let el = recs[n][0];
        let mut m = n;
        let (mut s, mut e) = (u32::MAX, 0u32);
        while m < recs.len() && recs[m][0] == el {
            let (a, b) = (recs[m][1].max(0.0) as usize, recs[m][2].max(0.0) as usize);
            for it in lay.items.iter().take(b.saturating_add(1)).skip(a).filter(|it| it.depth == 0) {
                s = s.min(it.s);
                e = e.max(it.e);
            }
            m += 1;
        }
        let r = recs[n];
        n = m;
        if s == u32::MAX {
            continue;
        }
        let e = e.max(s);
        let what = r[3] as u32;
        let size = if r[4].is_finite() && r[4] > 0.0 { r[4].clamp(0.2, 12.0) } else { 1.0 };
        let (own, around) = ([len(r[5]), len(r[6]), len(r[7]), len(r[8])], [len(r[9]), len(r[10]), len(r[11]), len(r[12])]);
        if what & 2 != 0 {
            let at = line(&mut lines, s as usize);
            let had = beside.entry(at).or_insert([0.0; 4]);
            for i in 0..4 {
                had[i] = if had[i].abs() > own[i].abs() { had[i] } else { own[i] };
            }
        } else if what & 1 != 0 {
            let at = line(&mut lines, s as usize);
            let fence = fences.iter().find(|f| f.0 < at as usize && (at as usize) < f.1).copied();
            let rm = lines.get_mut(&at).unwrap();
            // (of the cells of a row, the first that says a size says that of the row)
            if rm.size == 1.0 {
                rm.size = size;
            }
            let far = |a: f64, b: f64| if a.abs() > b.abs() { a } else { b };
            match fence {
                Some((open, close)) => {
                    // a piece of code: what is around the whole of it lies around its fences
                    (rm.t, rm.b) = (far(rm.t, own[0]), far(rm.b, own[2]));
                    (rm.r, rm.l) = (far(rm.r, own[1] + around[1]), far(rm.l, own[3] + around[3]));
                    let o = line(&mut lines, open);
                    let f = lines.get_mut(&o).unwrap();
                    (f.t, f.r, f.l) = (far(f.t, around[0]), far(f.r, around[1]), far(f.l, around[3]));
                    if close != usize::MAX {
                        let c = line(&mut lines, close);
                        let f = lines.get_mut(&c).unwrap();
                        (f.b, f.r, f.l) = (far(f.b, around[2]), far(f.r, around[1]), far(f.l, around[3]));
                    }
                }
                None => {
                    // (a cell has no room of its own: a row is as high as its cells, a column as wide.
                    // But it has a size of its own, as words in a line have)
                    if what & 4 != 0 {
                        spans.push(Room { s, e, line: false, size, t: 0.0, r: 0.0, b: 0.0, l: 0.0 });
                    }
                    let own = if what & 4 != 0 { [0.0; 4] } else { own };
                    (rm.t, rm.r, rm.b, rm.l) = (far(rm.t, own[0] + around[0]), far(rm.r, own[1] + around[1]), far(rm.b, own[2] + around[2]), far(rm.l, own[3] + around[3]));
                }
            }
        } else {
            spans.push(Room { s, e, line: false, size, t: 0.0, r: own[1], b: 0.0, l: own[3] });
        }
    }
    for (at, add) in beside {
        if let Some(rm) = lines.get_mut(&at) {
            (rm.t, rm.r, rm.b, rm.l) = (rm.t + add[0], rm.r + add[1], rm.b + add[2], rm.l + add[3]);
        }
    }
    // words that a line broke in two are one piece: no room between its halves
    spans.sort_by(|a, b| a.s.cmp(&b.s).then(b.e.cmp(&a.e)));
    let mut out: Vec<Room> = Vec::new();
    for sp in spans {
        match out.last_mut() {
            Some(l) if !l.line && sp.s <= l.e && sp.s > l.s && sp.e > l.e && l.size == sp.size && l.l == sp.l && l.r == sp.r => l.e = sp.e,
            _ => out.push(sp),
        }
    }
    out.extend(lines.into_values().filter(|r| r.size != 1.0 || r.t != 0.0 || r.r != 0.0 || r.b != 0.0 || r.l != 0.0));
    out
}

/// A style sheet sets the lines of what is laid out next so far apart (0: as ever), and puts them there.
pub fn set_leading(v: f64, align: u8) {
    LEAD.with(|l| l.set(if v > 0.0 { v } else { 1.42 }));
    ALIGN.with(|a| a.set(align));
}
fn leading() -> f64 {
    LEAD.with(|l| l.get())
}

pub fn layout(text: &str, o: &Opts, cx: &mut dyn Ctx) -> Layout {
    let rooms = ROOMS.with(|r| std::mem::take(&mut *r.borrow_mut()));
    let mut f = Flow { o, cx, out: Layout::default(), y: 0.0, trail: Vec::new(), rtl: o.rtl, guest: 0, line_rooms: std::collections::HashMap::new(), span_rooms: Vec::new(), size: 1.0 };
    f.out.roomy = !rooms.is_empty();
    for r in rooms {
        if r.line {
            f.line_rooms.insert(r.s, r);
        } else {
            f.span_rooms.push(r);
        }
    }
    f.text(text, 0.0, o.width.max(40.0), 0, None, false);
    f.out.h = f.y;
    for it in &f.out.items {
        // (a blank that the room beside a piece has pushed past the end of its line is not writing)
        if f.out.roomy && it.kind == Kind::Text && it.text.trim().is_empty() {
            continue;
        }
        f.out.w = f.out.w.max(it.x + it.w);
    }
    if f.out.lines.iter().any(|l| l.rtl) {
        f.out.w = f.out.w.max(o.width.max(40.0));
    }
    f.out
}

impl<'a> Flow<'a> {
    #[allow(clippy::too_many_arguments)]
    /// Set a picture, a film, a sound or a page into the text, with what it is called beneath it.
    #[allow(clippy::too_many_arguments)]
    /// Several pictures on one line: side by side, as many as fit; the rest in a row beneath.
    #[allow(clippy::too_many_arguments)]
    fn media_row(&mut self, parts: &[(String, String, usize, usize)], ls: usize, le: usize, ind: usize, x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>) {
        let room = (right - x0).max(24.0);
        let gap = 8.0;
        let from_right = self.o.rtl;
        // (id, what, w, h, address, where it is written)
        let mut row: Vec<(u32, u8, f64, f64, String, u32, u32)> = Vec::new();
        let mut used = 0.0;
        self.out.live = true;
        for (k, (alt, src, ps, pe)) in parts.iter().enumerate() {
            let (id, what, w, h) = self.media_size(alt, src, room);
            let fits = row.is_empty() || used + gap + w <= room + 0.5;
            if !fits {
                self.flush_row(&mut row, ls, le, x0, right, gap, from_right, depth);
                used = 0.0;
            }
            used += if row.is_empty() { w } else { gap + w };
            let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or(((ind + ps) as u32, (ind + pe) as u32));
            row.push((id, what, w, h, src.clone(), s, e));
            if k + 1 == parts.len() {
                self.flush_row(&mut row, ls, le, x0, right, gap, from_right, depth);
            }
        }
    }

    #[allow(clippy::too_many_arguments, clippy::type_complexity)]
    fn flush_row(&mut self, row: &mut Vec<(u32, u8, f64, f64, String, u32, u32)>, ls: usize, le: usize, x0: f64, right: f64, gap: f64, from_right: bool, depth: u8) {
        if row.is_empty() {
            return;
        }
        let high = row.iter().map(|r| r.3).fold(0.0, f64::max);
        let i0 = self.out.items.len();
        let mut off = 0.0;
        for (id, what, w, h, src, s, e) in row.drain(..) {
            let x = if from_right { right - off - w } else { x0 + off };
            // (they stand on one line: the lower edges are level)
            self.out.items.push(Item { x, y: self.y + 4.0 + (high - h), w, px: EM, style: 0, kind: Kind::Media { id, what, h }, s, e, text: src, link: 0, depth, exact: false, rtl: false });
            off += w + gap;
        }
        self.out.lines.push(Line { top: self.y, h: high + 8.0, x: x0, s: ls as u32, e: le as u32, i0: i0 as u32, i1: self.out.items.len() as u32, rtl: false });
        self.y += high + 8.0;
    }

    /// How large a picture, film, sound or page is shown where there is `room`: the thing, its kind, width and height.
    fn media_size(&mut self, alt: &str, src: &str, room: f64) -> (u32, u8, f64, f64) {
        let src = &self.asked(src);
        let what = media_kind(src);
        let mb = self.cx.media(src, what);
        let known = mb.w > 0.0 && mb.h > 0.0;
        let (_, size) = sized(alt);
        let (w, h) = match what {
            _ if size.is_some() => {
                let (sw, sh) = size.unwrap_or((room, None));
                let w = sw.clamp(24.0, room);
                let h = match what {
                    IMAGE | VIDEO if known => w * mb.h / mb.w,
                    IMAGE => w * 0.62,
                    VIDEO => w * 0.5625,
                    AUDIO => 38.0,
                    _ => sh.map(|h| (h * w / sw).max(40.0)).unwrap_or(w * frame_shape(src)),
                };
                (w, h)
            }
            IMAGE if known => {
                let w = room.min(mb.w.max(24.0));
                (w, w * mb.h / mb.w)
            }
            IMAGE => (room.min(280.0), room.min(280.0) * 0.62),
            VIDEO => (room, room * if known { mb.h / mb.w } else { 0.5625 }),
            AUDIO => (room.min(440.0), 38.0),
            _ => (room, room * frame_shape(src)),
        };
        (mb.id, what, w, h)
    }

    /// A line that calls on modules of the notebook: `{{name: args}}` alone on its line is
    /// replaced by what the module says - lines of text, or a drawing; within a line, by
    /// its words. False: nothing here goes by a name any module has, and the line is text.
    #[allow(clippy::too_many_arguments)]
    fn modules(&mut self, t: &str, ls: usize, cs: usize, le: usize, ind: usize, x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>) -> bool {
        let line = &t[cs..le];
        let mut rows = None;
        // (what is shown out of another note cannot be changed from here: it is told no place)
        let at = if depth == 0 { ls } else { usize::MAX };
        if let Some((name, args)) = module_call(line.trim()) {
            match self.cx.module(name, args, at) {
                Called::None => return false,
                Called::Wait => rows = Some("…".to_string()),
                Called::Text(said) => rows = Some(said),
                Called::Widget(src) => {
                    self.out.live = true;
                    self.media("", &src, ls, le, ind, x0, right, depth, anchor);
                    return true;
                }
            }
        }
        let rows = match rows {
            Some(r) => r,
            None => {
                // within the line: every call gives way to the words it comes to
                let (mut said, mut rest, mut any) = (String::new(), line, false);
                while let Some(a) = rest.find("{{") {
                    // (what is written as code is shown as it is written)
                    if let Some(tick) = rest[..a].find('`') {
                        let end = rest[tick + 1..].find('`').map(|n| tick + 1 + n + 1).unwrap_or(rest.len());
                        said.push_str(&rest[..end]);
                        rest = &rest[end..];
                        continue;
                    }
                    let Some(z) = rest[a..].find("}}") else { break };
                    let call = &rest[a..a + z + 2];
                    let put = match module_call(call) {
                        Some((name, args)) => match self.cx.module(name, args, usize::MAX) {
                            Called::Text(s) => Some(s.replace('\n', " ")),
                            Called::Wait => Some("…".to_string()),
                            _ => None,
                        },
                        None => None,
                    };
                    said.push_str(&rest[..a]);
                    match put {
                        Some(p) => {
                            said.push_str(&p);
                            any = true;
                        }
                        None => said.push_str(call),
                    }
                    rest = &rest[a + z + 2..];
                }
                if !any {
                    return false;
                }
                said.push_str(rest);
                said
            }
        };
        self.out.live = true;
        let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ind as u32, le as u32));
        let from = self.out.lines.len();
        self.guest += 1;
        self.text(if rows.is_empty() { " " } else { &rows }, x0, right, depth + 1, Some((s, e, 0)), false);
        self.guest -= 1;
        for l in &mut self.out.lines[from..] {
            l.s = s;
            l.e = e;
        }
        true
    }

    /// The address a picture, a film or a page is asked for under. What a module has said
    /// may show what the notebook keeps and what modules draw, and nothing else: no picture
    /// and no page is fetched for it - else it could tell the world what it has read.
    fn asked(&self, src: &str) -> String {
        if self.guest > 0 && !src.starts_with("module:") && !src.starts_with("kept:") {
            format!("kept:{src}")
        } else {
            src.to_string()
        }
    }

    fn media(&mut self, alt: &str, src: &str, ls: usize, le: usize, ind: usize, x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>) {
        let src = &self.asked(src);
            let what = media_kind(src);
            let mb = self.cx.media(src, what);
            let room = (right - x0).max(24.0);
            let known = mb.w > 0.0 && mb.h > 0.0;
            let (alt, size) = sized(alt);
            let (w, h) = match what {
                // a size that was asked for (by hand, or by pulling at its corner)
                _ if size.is_some() => {
                    let (sw, sh) = size.unwrap_or((room, None));
                    let w = sw.clamp(24.0, room);
                    let h = match what {
                        IMAGE | VIDEO if known => w * mb.h / mb.w,
                        IMAGE => w * 0.62,
                        VIDEO => w * 0.5625,
                        AUDIO => 38.0,
                        _ => sh.map(|h| (h * w / sw).max(40.0)).unwrap_or(w * frame_shape(src)),
                    };
                    (w, h)
                }
                IMAGE if known => {
                    let w = room.min(mb.w.max(24.0));
                    (w, w * mb.h / mb.w)
                }
                IMAGE => (room.min(280.0), room.min(280.0) * 0.62),
                // what a module draws is as large as it says, or as the note has room for
                WIDGET if known => {
                    let w = room.min(mb.w);
                    (w, w * mb.h / mb.w)
                }
                WIDGET => (room.min(64.0), 20.0),
                VIDEO => (room, room * if known { mb.h / mb.w } else { 0.5625 }),
                AUDIO => (room.min(440.0), 38.0),
                _ => (room, room * frame_shape(src)),
            };
            let from_right = self.o.rtl;
            let x = if from_right { right - w } else { x0 };
            let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ind as u32, le as u32));
            self.out.live = true;
            self.out.items.push(Item {
                x,
                y: self.y + 4.0,
                w,
                px: EM,
                style: 0,
                kind: Kind::Media { id: mb.id, what, h },
                s,
                e,
                text: src.to_string(),
                link: 0,
                depth,
                exact: false,
                rtl: false,
            });
            self.out.lines.push(Line {
                top: self.y,
                h: h + 8.0,
                x,
                s: ls as u32,
                e: le as u32,
                i0: (self.out.items.len() - 1) as u32,
                i1: self.out.items.len() as u32,
                rtl: false,
            });
            self.y += h + 8.0;
            // beneath it, small: what it is. A picture needs that only when it has a caption.
            let mut says: String = if src.starts_with("html:") || what == WIDGET || BARE.with(|b| b.get()) {
                String::new()
            } else if alt.is_empty() && what != IMAGE {
                src.to_string()
            } else {
                alt.to_string()
            };
            if !says.is_empty() {
                // (as large as a style sheet has captions, if it says)
                let cpx = EM * 0.8 * if depth == 0 && anchor.is_none() && self.guest == 0 { self.span_room(ind).map(|r| r.size).unwrap_or(self.size) } else { self.size };
                let bits = ITAL;
                if says.len() > 300 {
                    says = says.chars().take(120).collect::<String>() + "…";
                }
                let mut cw = self.cx.width(bits, cpx, &says);
                while cw > room && says.chars().count() > 4 {
                    let keep = says.chars().count() * 4 / 5;
                    says = says.chars().take(keep.saturating_sub(1)).collect::<String>() + "…";
                    cw = self.cx.width(bits, cpx, &says);
                }
                let lh = cpx * leading();
                let reads_back = reads_rtl(&says).unwrap_or(from_right);
                let cx0 = if from_right { right - cw } else { x0 };
                self.out.items.push(Item {
                    x: cx0,
                    y: self.y + lh * 0.72,
                    w: cw,
                    px: cpx,
                    style: bits | DIM,
                    kind: Kind::Text,
                    s,
                    e,
                    text: says,
                    link: 0,
                    depth,
                    exact: false,
                    rtl: reads_back,
                });
                self.out.lines.push(Line {
                    top: self.y,
                    h: lh,
                    x: cx0,
                    s: ls as u32,
                    e: le as u32,
                    i0: (self.out.items.len() - 1) as u32,
                    i1: self.out.items.len() as u32,
                    rtl: from_right,
                });
                self.y += lh;
            }
    }

    fn text(&mut self, t: &str, x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>, code: bool) {
        let edit = self.o.edit;
        let mut fence = false;
        let mut off = 0;
        let mut first = true;
        let mut toks: Vec<Tok> = Vec::new();
        let mut code_from: Option<f64> = None;
        // (the language the code is in, and whether a remark runs on from the line before)
        let (mut code_fam, mut code_rem) = (0u8, false);
        let mut skip_to = 0;
        // (the table last set: a chart draws it)
        let mut tabled: Option<((usize, usize), Vec<(usize, usize)>)> = None;
        // (the line that a style sheet has given room, or a size: from which of the lines laid out)
        let mut roomed: Option<(usize, Room)> = None;
        let own = depth == 0 && anchor.is_none() && self.guest == 0 && !code && !self.line_rooms.is_empty();
        for line in t.split('\n') {
            let (ls, le) = (off, off + line.len());
            off = le + 1;
            if ls < skip_to {
                continue;
            }
            // what a style sheet gives this line: room above it and beside it (what it gives
            // beneath the line before is left there first), and a size for its writing
            self.room_done(&mut roomed);
            let rm = if own { self.line_rooms.get(&(ls as u32)).copied() } else { None };
            if let Some(r) = rm {
                self.y = (self.y + r.t).max(0.0);
                self.size = r.size;
                roomed = Some((self.out.lines.len(), r));
            }
            let (x0, right) = match rm {
                Some(r) => {
                    let l = (x0 + r.l).clamp(0.0, (right - 24.0).max(0.0));
                    (l, (right - r.r).max(l + 24.0))
                }
                None => (x0, right),
            };
            toks.clear();
            let l0 = self.out.links.len();
            if code {
                toks.push(tok(ls, le, MONO, 0));
                self.para(t, &toks, ls, le, x0, right, 13.0, depth, anchor);
                continue;
            }
            let cls = classify(line, fence);
            if !edit && cls.kind == LineKind::Para && line.trim_start().starts_with('|') {
                if let Some((head, rows, after)) = table_at(t, ls) {
                    self.table(t, head, &rows, x0, right, depth, anchor);
                    // (what is said of the room beneath a table is said of its last row)
                    if let (true, Some(last)) = (own, rows.last()) {
                        let b = self.line_rooms.get(&(last.0 as u32)).map(|r| r.b).unwrap_or(0.0);
                        match &mut roomed {
                            Some((_, r)) => r.b = if b.abs() > r.b.abs() { b } else { r.b },
                            None if b != 0.0 => roomed = Some((self.out.lines.len(), Room { s: ls as u32, e: le as u32, line: true, size: 1.0, t: 0.0, r: 0.0, b, l: 0.0 })),
                            None => {}
                        }
                    }
                    tabled = Some((head, rows));
                    skip_to = after;
                    first = false;
                    continue;
                }
            }
            let ind = ls + cls.ind;
            let cs = (ind + cls.mark).min(le);
            if cls.ind > 0 && cls.kind != LineKind::Code {
                toks.push(Tok { s: ls, e: ind, style: 0, link: 0, hidden: false, kind: TK::Indent });
            }
            let mut px = EM;
            let mut x = x0;
            match cls.kind {
                LineKind::Fence => {
                    let html_fence = {
                        let l = line.trim();
                        l.len() >= 7 && l.as_bytes()[..7].eq_ignore_ascii_case(b"```html") && (l.len() == 7 || l[7..].starts_with(' '))
                    };
                    if !fence && !edit && html_fence {
                        // a fenced block of HTML is not shown as code: it is shown alive
                        let rest = t.get(off.min(t.len())..).unwrap_or("");
                        let mut end = rest.len();
                        let mut after = rest.len();
                        let mut at = 0;
                        for l in rest.split('\n') {
                            if l.trim_start().starts_with("```") {
                                end = at;
                                after = at + l.len() + 1;
                                break;
                            }
                            at += l.len() + 1;
                        }
                        let html = rest[..end.min(rest.len())].trim_end_matches('\n');
                        let close = (off + after).min(t.len());
                        // (after the word html, the size it is to be shown at: ```html 420x260)
                        let size = line.trim()[7..].trim();
                        let alt = if size.is_empty() { String::new() } else { format!("|{size}") };
                        self.media(&alt, &format!("html:{html}"), ls, close.max(le), ind, x0, right, depth, anchor);
                        skip_to = off + after;
                        first = false;
                        continue;
                    }
                    // a block that a module of the notebook draws: named after the fence, like `chess`
                    let word = line.trim().trim_start_matches('`').split_whitespace().next().unwrap_or("").to_lowercase();
                    if !fence && !edit && !word.is_empty() && !matches!(word.as_str(), "html" | "css" | "module" | "plugin") {
                        let rest = t.get(off.min(t.len())..).unwrap_or("");
                        let (mut end, mut after, mut at, mut closed) = (rest.len(), rest.len(), 0, false);
                        for l in rest.split('\n') {
                            if l.trim_start().starts_with("```") {
                                (end, after, closed) = (at, at + l.len() + 1, true);
                                break;
                            }
                            at += l.len() + 1;
                        }
                        // (what is shown out of another note cannot be changed from here: it is told no place)
                        let place = if depth == 0 { ls } else { usize::MAX };
                        if closed {
                            if let Called::Widget(src) = self.cx.module(&format!("`{word}"), rest[..end.min(rest.len())].trim_end_matches('\n'), place) {
                                self.out.live = true;
                                let close = (off + after).min(t.len());
                                self.media("", &src, ls, close.max(le), ind, x0, right, depth, anchor);
                                skip_to = off + after;
                                first = false;
                                continue;
                            }
                        }
                    }
                    fence = !fence;
                    if fence {
                        code_from = Some(self.y);
                        code_fam = code_family(line.trim().trim_start_matches('`').split_whitespace().next().unwrap_or(""));
                        code_rem = false;
                    }
                    if edit {
                        toks.push(marker(ind, le, MONO));
                        self.para(t, &toks, ls, le, x0, right, EM * self.size, depth, anchor);
                    } else {
                        self.y += EM * 0.3;
                    }
                    if !fence {
                        if let Some(y0) = code_from.take() {
                            self.out.decos.push(Deco { x: x0, y: y0, w: right - x0, h: self.y - y0, kind: DecoKind::Code });
                        }
                    }
                    first = false;
                    continue;
                }
                LineKind::Code => code_toks(t, ls, le, code_fam, &mut code_rem, &mut toks),
                LineKind::Blank => {
                    self.out.lines.push(Line {
                        top: self.y,
                        h: EM * leading() * 0.6,
                        x: x0,
                        s: ls as u32,
                        e: le as u32,
                        i0: self.out.items.len() as u32,
                        i1: self.out.items.len() as u32,
                        rtl: false,
                    });
                    self.y += EM * leading() * 0.6;
                    first = false;
                    continue;
                }
                LineKind::Heading(n) => {
                    px = HEAD_PX[(n - 1) as usize];
                    if !first {
                        self.y += px * 0.3;
                    }
                    toks.push(marker(ind, cs, BOLD));
                    inline(t, cs, le, BOLD, 0, &mut toks, &mut self.out.links);
                }
                LineKind::Rule => {
                    if edit {
                        toks.push(marker(ind, le, 0));
                    } else {
                        let lh = EM * leading();
                        let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ls as u32, le as u32));
                        self.out.items.push(Item {
                            x: x0,
                            y: self.y + lh * 0.5,
                            w: right - x0,
                            px: EM,
                            style: 0,
                            kind: Kind::Rule,
                            s,
                            e,
                            text: String::new(),
                            link: 0,
                            depth,
                            exact: false,
                            rtl: false,
                        });
                        self.out.lines.push(Line {
                            top: self.y,
                            h: lh,
                            x: x0,
                            s: ls as u32,
                            e: le as u32,
                            i0: (self.out.items.len() - 1) as u32,
                            i1: self.out.items.len() as u32,
                            rtl: false,
                        });
                        self.y += lh;
                        first = false;
                        continue;
                    }
                }
                LineKind::Quote => {
                    toks.push(marker(ind, cs, ITAL));
                    inline(t, cs, le, ITAL, 0, &mut toks, &mut self.out.links);
                    if !edit {
                        x += 14.0;
                    }
                }
                // (in a point of a list, too, a module may stand for what is in double braces: the
                // line is set anew with the words it comes to. Not in a task: its box is to be ticked.)
                LineKind::Bullet | LineKind::Ordered if !edit && depth < 3 && t[cs..le].contains("{{") && self.modules(t, ls, ind, le, ind, x0, right, depth, anchor) => {
                    first = false;
                    continue;
                }
                LineKind::Bullet | LineKind::Task(_) => {
                    toks.push(Tok { s: ind, e: cs, style: 0, link: 0, hidden: false, kind: TK::Bullet });
                    let mut from = cs;
                    if let LineKind::Task(on) = cls.kind {
                        from = (cs + 4).min(le);
                        toks.push(Tok { s: cs, e: from, style: 0, link: 0, hidden: false, kind: TK::Check(on) });
                    }
                    let st = if cls.kind == LineKind::Task(true) { DIM } else { 0 };
                    inline(t, from, le, st, 0, &mut toks, &mut self.out.links);
                }
                LineKind::Ordered => {
                    toks.push(Tok { s: ind, e: cs, style: 0, link: 0, hidden: false, kind: TK::Text });
                    inline(t, cs, le, 0, 0, &mut toks, &mut self.out.links);
                }
                LineKind::Embed(ref name) => {
                    let key = name.to_lowercase();
                    let fits = !edit && depth < 3 && !self.trail.contains(&key);
                    let what = if fits { self.cx.embed(name) } else { Embed::None };
                    let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ind as u32, le as u32));
                    match what {
                        Embed::Text(_) | Embed::Code(_) => {
                            let (tx, is_code) = match what {
                                Embed::Text(tx) => (tx, false),
                                Embed::Code(tx) => (tx, true),
                                _ => unreachable!(),
                            };
                            self.out.links.push(LinkSpan { name: name.clone(), kind: LinkKind::Embed, s, e, depth });
                            let li = self.out.links.len() as u16;
                            self.out.live = true;
                            let y0 = self.y;
                            self.trail.push(key);
                            let from = self.out.lines.len();
                            let marks = (self.out.items.len(), from, self.out.decos.len());
                            self.text(&tx, x0 + 14.0, right, depth + 1, Some((s, e, li)), is_code);
                            self.trail.pop();
                            let bar = self.bar_side(marks, 14.0, x0, right, 1.6);
                            // lines of transcluded text stand for the place of the transclusion
                            for l in &mut self.out.lines[from..] {
                                l.s = s;
                                l.e = e;
                            }
                            self.out.decos.push(Deco { x: bar, y: y0, w: 1.6, h: self.y - y0, kind: DecoKind::Embed });
                            // (there are other notes of this name: the bar is a double one, as the line under such a link is)
                            if self.cx.several(name) {
                                self.out.decos.push(Deco { x: bar + 3.6, y: y0, w: 1.6, h: self.y - y0, kind: DecoKind::Embed });
                            }
                            first = false;
                            continue;
                        }
                        Embed::Sketch { g, x: bx, y: by, w: bw, h: bh } => {
                            self.out.links.push(LinkSpan { name: name.clone(), kind: LinkKind::Embed, s, e, depth });
                            let li = self.out.links.len() as u16;
                            self.out.live = true;
                            let k = (1.0 / self.o.unit)
                                .min((right - x0) / bw.max(1e-12))
                                .min(260.0 / bh.max(1e-12));
                            let (w, h) = (bw * k, bh * k);
                            self.out.items.push(Item {
                                x: x0,
                                y: self.y + 4.0,
                                w,
                                px: EM,
                                style: 0,
                                kind: Kind::Sketch { g, k, ox: bx, oy: by, h },
                                s,
                                e,
                                text: String::new(),
                                link: li,
                                depth,
                                exact: false,
                                rtl: false,
                            });
                            self.out.lines.push(Line {
                                top: self.y,
                                h: h + 8.0,
                                x: x0,
                                s: ls as u32,
                                e: le as u32,
                                i0: (self.out.items.len() - 1) as u32,
                                i1: self.out.items.len() as u32,
                                rtl: false,
                            });
                            self.y += h + 8.0;
                            first = false;
                            continue;
                        }
                        Embed::None => {
                            // while editing, or when the target is missing: plain link text
                            inline(t, ind, le, 0, 0, &mut toks, &mut self.out.links);
                        }
                    }
                }
                LineKind::Chart(ref how) => match &tabled {
                    Some((head, rows)) if !edit => {
                        self.chart(t, *head, rows, how, ls, le, x0, right, depth, anchor);
                        first = false;
                        continue;
                    }
                    _ => toks.push(tok(ind, le, MONO, 0)),
                },
                LineKind::List(ref filter) => {
                    if edit || depth >= 3 {
                        toks.push(tok(ind, le, MONO, 0));
                    } else {
                        // the lines of the list, each a link, set like the text they stand in
                        let rows = self.cx.list(filter);
                        self.out.live = true;
                        let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ind as u32, le as u32));
                        let from = self.out.lines.len();
                        self.text(&rows, x0, right, depth + 1, Some((s, e, 0)), false);
                        for l in &mut self.out.lines[from..] {
                            l.s = s;
                            l.e = e;
                        }
                        first = false;
                        continue;
                    }
                }
                LineKind::Media(ref alt, ref src) => {
                    if edit {
                        inline(t, ind, le, 0, 0, &mut toks, &mut self.out.links);
                    } else {
                        self.media(alt, src, ls, le, ind, x0, right, depth, anchor);
                        first = false;
                        continue;
                    }
                }
                LineKind::Row(ref parts) => {
                    if edit {
                        inline(t, ind, le, 0, 0, &mut toks, &mut self.out.links);
                    } else {
                        self.media_row(parts, ls, le, ind, x0, right, depth, anchor);
                        first = false;
                        continue;
                    }
                }
                LineKind::Para => {
                    // (a module of the notebook may stand for what is in double braces)
                    if !edit && depth < 3 && t[cs..le].contains("{{") && self.modules(t, ls, cs, le, ind, x0, right, depth, anchor) {
                        first = false;
                        continue;
                    }
                    inline(t, cs, le, 0, 0, &mut toks, &mut self.out.links);
                }
            }
            if let Some((s, e, _)) = anchor {
                // links found inside a transclusion belong to the place of the transclusion
                for l in &mut self.out.links[l0..] {
                    l.depth = depth;
                    l.s = s;
                    l.e = e;
                }
            }
            let y0 = self.y;
            let marks = (self.out.items.len(), self.out.lines.len(), self.out.decos.len());
            self.para(t, &toks, ls, le, x, right, px * self.size, depth, anchor);
            if cls.kind == LineKind::Quote && !edit {
                let bar = self.bar_side(marks, 14.0, x0, right, 2.2);
                self.out.decos.push(Deco { x: bar, y: y0, w: 2.2, h: self.y - y0, kind: DecoKind::Quote });
            }
            first = false;
        }
        self.room_done(&mut roomed);
        if let Some(y0) = code_from {
            self.out.decos.push(Deco { x: x0, y: y0, w: right - x0, h: self.y - y0, kind: DecoKind::Code });
        }
    }

    /// The line that a style sheet gave room (see `text`) is set: the room beneath it is
    /// left, and where its box lies in from the sides of the note is written down.
    fn room_done(&mut self, roomed: &mut Option<(usize, Room)>) {
        let Some((l0, r)) = roomed.take() else { return };
        let l1 = self.out.lines.len();
        if (r.l != 0.0 || r.r != 0.0) && l1 > l0 {
            let (i0, i1) = (self.out.lines[l0].i0 as usize, self.out.lines[l1 - 1].i1 as usize);
            let far = self.out.items[i0.min(i1)..i1].iter().fold(0.0f64, |m, it| m.max(it.x + it.w));
            // (the note is as wide as what is written in it - and the room to the right of that)
            self.out.w = self.out.w.max(far + r.r.max(0.0));
            self.out.insets.push((l0 as u32, l1 as u32, r.l, r.r));
        }
        self.y = (self.y + r.b).max(0.0);
        self.size = 1.0;
    }

    /// What a style sheet gives the words written from `s` on, if they are a piece of
    /// their own - bold, a link, a tag, a piece of code: of pieces within pieces, the innermost.
    fn span_room(&self, s: usize) -> Option<Room> {
        let s = s as u32;
        self.span_rooms.iter().filter(|r| r.s <= s && s < r.e.max(r.s + 1)).min_by_key(|r| r.e - r.s).copied()
    }

    /// Where the bar beside a quotation or a transclusion stands: before the
    /// text. For text that reads from the right that is on the right, and
    /// everything set since `marks` (items, lines, decorations) moves over to
    /// leave the indent on that side.
    fn bar_side(&mut self, marks: (usize, usize, usize), indent: f64, x0: f64, right: f64, w: f64) -> f64 {
        let from_right = self.out.lines.get(marks.1).map(|l| l.rtl).unwrap_or(false);
        if !from_right {
            return x0 + 3.0;
        }
        for it in &mut self.out.items[marks.0..] {
            it.x -= indent;
        }
        for l in &mut self.out.lines[marks.1..] {
            l.x -= indent;
        }
        for d in &mut self.out.decos[marks.2..] {
            d.x -= indent;
        }
        right - 3.0 - w
    }

    fn break_line(&mut self, row: &mut Row, at: usize, lh: f64) {
        let mut x = row.line_x;
        if self.rtl {
            // (a formula reads from the left wherever it stands: it changes sides
            // as one thing, and its pieces keep their order)
            let mut kinds = Vec::new();
            for &(a, b, ..) in &row.boxes {
                for it in &mut self.out.items[a..b] {
                    kinds.push(std::mem::replace(&mut it.kind, Kind::Rule));
                }
            }
            mirror(&mut self.out.items[row.i0..], row.lo, row.hi);
            let mut kinds = kinds.into_iter();
            for &(a, b, bx, bw) in &row.boxes {
                for it in &mut self.out.items[a..b] {
                    let was = row.lo + row.hi - it.x - it.w;
                    it.x = row.lo + row.hi - bx - bw + (was - bx);
                    it.rtl = false;
                    it.kind = kinds.next().unwrap_or(Kind::Text);
                }
            }
            x = row.lo + row.hi - x;
        }
        // (a style sheet may put the line elsewhere in its stretch: in the middle, or at the other side)
        let how = ALIGN.with(|a| a.get());
        if (how == 2 || how == 3 && !self.rtl || how == 1 && self.rtl) && self.out.items.len() > row.i0 && row.hi.is_finite() {
            let (mut a, mut b) = (f64::INFINITY, f64::NEG_INFINITY);
            for it in &self.out.items[row.i0..] {
                // (a blank at the end of the line takes no room)
                let w = if it.kind == Kind::Text && it.text.trim().is_empty() { 0.0 } else { it.w };
                a = a.min(if w > 0.0 || it.kind != Kind::Text { it.x } else { f64::INFINITY });
                b = b.max(if w > 0.0 || it.kind != Kind::Text { it.x + it.w } else { f64::NEG_INFINITY });
            }
            let by = match how {
                1 => row.lo - a,
                2 => (row.lo + row.hi - a - b) / 2.0,
                _ => row.hi - b,
            };
            if by.is_finite() && by.abs() > 0.01 {
                for it in &mut self.out.items[row.i0..] {
                    it.x += by;
                }
                x += by;
            }
        }
        if row.up > 0.0 {
            for it in &mut self.out.items[row.i0..] {
                it.y += row.up;
            }
        }
        let lh = lh + row.up + row.down;
        row.up = 0.0;
        row.down = 0.0;
        row.boxes.clear();
        self.out.lines.push(Line {
            top: self.y,
            h: lh,
            x,
            s: row.s as u32,
            e: at as u32,
            i0: row.i0 as u32,
            i1: self.out.items.len() as u32,
            rtl: self.rtl,
        });
        self.y += lh;
        row.x = row.hang;
        row.line_x = row.hang;
        row.i0 = self.out.items.len();
        row.s = at;
        row.has_word = false;
    }

    /// A piece `w` wide that begins with `first` does not fit on the line, and no blank stands
    /// between it and what is written before it: a line ends where a blank is, so it ends
    /// before the whole word - which may be written in several ways, bold after a bracket,
    /// a comma after a link. Not done (and the line ends where it is) if there is no blank
    /// on the line to end it at, or if the word is too long for a line of its own.
    fn break_before_word(&mut self, row: &mut Row, first: char, w: f64, right: f64, lh: f64) -> bool {
        let n = self.out.items.len();
        // (a formula is one thing and stays where it is)
        let floor = row.boxes.iter().map(|b| b.1).max().unwrap_or(row.i0).max(row.i0);
        if n <= floor {
            return false;
        }
        let Some(last) = self.out.items[n - 1].text.chars().last() else { return false };
        if last.is_whitespace() || (cjk(first) || cjk(last)) && !closes(first) && !opens(last) {
            return false;
        }
        // back to the last blank of the line: `k` is the first item that goes along whole,
        // `cut` where in the one before it the word begins
        let (mut k, mut cut) = (n, None);
        loop {
            if k <= floor {
                return false;
            }
            let it = &self.out.items[k - 1];
            if it.kind != Kind::Text || it.text.is_empty() {
                return false;
            }
            match it.text.char_indices().rev().find(|(_, c)| c.is_whitespace()) {
                Some((i, c)) => {
                    if i + c.len_utf8() < it.text.len() {
                        cut = Some(i + c.len_utf8());
                    }
                    break;
                }
                None => k -= 1,
            }
        }
        if k == n && cut.is_none() {
            return false;
        }
        let mut moved: Vec<Item> = self.out.items.drain(k..).collect();
        if let Some(c) = cut {
            let mut head = self.out.items[k - 1].clone();
            let tail = head.text.split_off(c);
            let (hw, tw) = (self.cx.width(head.style & 7, head.px, &head.text), self.cx.width(head.style & 7, head.px, &tail));
            let mut t = head.clone();
            (t.x, t.w) = (head.x + hw, tw);
            if head.exact {
                t.s = head.e - tail.len() as u32;
                head.e = t.s;
            }
            t.text = tail;
            head.w = hw;
            self.out.items[k - 1] = head;
            moved.insert(0, t);
        }
        // (a word longer than a line is cut where the line ends, as ever)
        let wide = moved.iter().map(|it| it.w).sum::<f64>();
        if row.hang + wide + w > right + 0.01 {
            let first = moved.remove(0);
            if cut.is_some() {
                let head = &mut self.out.items[k - 1];
                head.text.push_str(&first.text);
                head.w += first.w;
                head.e = first.e;
            } else {
                self.out.items.push(first);
            }
            self.out.items.append(&mut moved);
            return false;
        }
        let (x0, y0) = (moved[0].x, self.y);
        row.x = x0;
        self.break_line(row, moved[0].s as usize, lh);
        let (dx, dy) = (row.x - x0, self.y - y0);
        for mut it in moved {
            it.x += dx;
            it.y += dy;
            row.x = it.x + it.w;
            self.out.items.push(it);
        }
        row.has_word = true;
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, row: &mut Row, piece: &str, w: f64, fpx: f64, base: f64, style: u8, link: u16, s: u32, e: u32, exact: bool, depth: u8) {
        if self.out.items.len() > row.i0 {
            let last = self.out.items.last_mut().unwrap();
            let joins = if exact { last.exact && last.e == s } else { !last.exact && last.s == s && last.e == e };
            if joins && last.kind == Kind::Text && last.style == style && last.link == link && last.px == fpx && last.depth == depth {
                last.text.push_str(piece);
                last.w += w;
                last.e = e;
                row.x += w;
                return;
            }
        }
        self.out.items.push(Item {
            x: row.x,
            y: base,
            w,
            px: fpx,
            style,
            kind: Kind::Text,
            s,
            e,
            text: piece.to_string(),
            link,
            depth,
            exact,
            rtl: false,
        });
        row.x += w;
    }

    /// Draw a table as a chart: its first column names what stands along the foot, every
    /// further column that holds numbers is a row of bars - or, with `line`, a line.
    /// Columns named after the colon are the only ones drawn.
    #[allow(clippy::too_many_arguments)]
    fn chart(&mut self, t: &str, head: (usize, usize), rows: &[(usize, usize)], how: &str, ls: usize, le: usize, x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>) {
        let cells = |r: (usize, usize)| -> Vec<&str> { table_cells(&t[r.0..r.1]).unwrap_or_default().into_iter().map(|c| &t[r.0 + c.0..r.0 + c.1]).collect() };
        let heads = cells(head);
        // (a row that works something out - a sum - is not one of the things added up)
        let data: Vec<Vec<&str>> = rows.iter().map(|r| cells(*r)).filter(|r| !r.iter().any(|c| cell_calc(c).is_some())).collect();
        let (mut lines, mut wanted) = (false, Vec::new());
        for w in how.split([' ', ',']).filter(|w| !w.is_empty()) {
            match w.to_lowercase().as_str() {
                "line" | "lines" => lines = true,
                "bar" | "bars" => lines = false,
                other => wanted.push(other.to_string()),
            }
        }
        let n_cols = data.iter().map(|r| r.len()).max().unwrap_or(0);
        let column = |ci: usize| -> Vec<Option<f64>> { data.iter().map(|r| r.get(ci).and_then(|c| crate::query::last_number(c))).collect() };
        let mut series: Vec<(usize, Vec<Option<f64>>)> = Vec::new();
        for ci in 1..n_cols {
            let name = heads.get(ci).map(|h| plain(h).trim().to_lowercase()).unwrap_or_default();
            if !wanted.is_empty() && !wanted.iter().any(|w| *w == name || w.parse::<usize>().ok() == Some(ci + 1)) {
                continue;
            }
            let v = column(ci);
            if v.iter().any(|x| x.is_some()) {
                series.push((ci, v));
            }
        }
        // (a table of one column: its numbers, one after the other)
        let named = !series.is_empty();
        if !named && n_cols > 0 && column(0).iter().any(|x| x.is_some()) {
            series.push((0, column(0)));
        }
        let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((ls as u32, le as u32));
        let link = anchor.map(|a| a.2).unwrap_or(0);
        let i0 = self.out.items.len();
        let (y0, small) = (self.y, 10.5);
        if series.is_empty() {
            self.para("—", &[tok(0, "—".len(), DIM, 0)], ls, le, x0, right, EM, depth, Some((s, e, link)));
            return;
        }
        let flip = heads.iter().find_map(|c| reads_rtl(c)).unwrap_or(self.o.rtl);
        let words = |f: &mut Self, text: String, x: f64, base: f64, px: f64, style: u8, side: f64| {
            let w = f.cx.width(style & 7, px, &text);
            let rtl = reads_rtl(&text).unwrap_or(false);
            f.out.items.push(Item { x: x - w * side, y: base, w, px, style, kind: Kind::Text, s, e, text, link, depth, exact: false, rtl });
        };
        let mut y = y0 + 6.0;
        // which colour is which column
        if series.len() > 1 {
            let mut x = x0 + 2.0;
            for (k, (ci, _)) in series.iter().enumerate() {
                let name = heads.get(*ci).map(|h| plain(h).trim().to_string()).unwrap_or_default();
                self.out.items.push(Item { x, y: y + 2.0, w: 9.0, px: small, style: 0, kind: Kind::Block { h: 9.0, tone: k as u8 }, s, e, text: String::new(), link, depth, exact: false, rtl: false });
                let w = self.cx.width(0, 11.5, &name);
                words(self, name, x + 13.0, y + 10.5, 11.5, 0, 0.0);
                x += 13.0 + w + 14.0;
            }
            y += 20.0;
        }
        // from the least to the most (and nought is always in sight), in round numbers
        let round = |v: f64| -> f64 {
            if v <= 0.0 {
                return 0.0;
            }
            let unit = 10f64.powf(v.log10().floor());
            [1.0, 2.0, 2.5, 5.0, 10.0].iter().map(|k| k * unit).find(|k| *k >= v * 0.999).unwrap_or(v)
        };
        let all = || series.iter().flat_map(|x| x.1.iter().flatten().copied());
        let hi = round(all().fold(0.0, f64::max));
        let lo = -round(-all().fold(0.0, f64::min));
        let (hi, lo) = if hi - lo <= 0.0 { (1.0, 0.0) } else { (hi, lo) };
        // (the heights that are named: nought first, then the ends, then what lies half way - where there is room)
        let ph = 132.0;
        let mut marks: Vec<f64> = Vec::new();
        for v in [0.0, hi, lo, hi / 2.0, lo / 2.0] {
            if marks.iter().all(|m| ((m - v) / (hi - lo)).abs() * ph >= small * 1.3) {
                marks.push(v);
            }
        }
        let margin = marks.iter().map(|v| self.cx.width(0, small, &crate::query::show_number(*v))).fold(0.0, f64::max) + 7.0;
        let (px0, pw) = (x0 + margin, (right - x0 - margin - 2.0).max(30.0));
        let top = y + 4.0;
        let at = |v: f64| top + ph * (hi - v) / (hi - lo);
        for v in &marks {
            self.out.decos.push(Deco { x: px0, y: at(*v) - 0.4, w: pw, h: 0.8, kind: if *v == 0.0 { DecoKind::Rule } else { DecoKind::Grid } });
            words(self, crate::query::show_number(*v), px0 - 5.0, at(*v) + small * 0.33, small, DIM, 1.0);
        }
        let n = data.len().max(1);
        let slot = pw / n as f64;
        let k = series.len() as f64;
        for (si, (_, vals)) in series.iter().enumerate() {
            let mut before: Option<(f64, f64)> = None;
            for (i, v) in vals.iter().enumerate() {
                let Some(v) = *v else {
                    before = None;
                    continue;
                };
                let mid = px0 + slot * (i as f64 + 0.5);
                if lines {
                    let p = (mid, at(v));
                    let (dx, dy) = before.map(|b| (b.0 - p.0, b.1 - p.1)).unwrap_or((0.0, 0.0));
                    self.out.items.push(Item { x: p.0, y: p.1, w: 0.0, px: small, style: 0, kind: Kind::Seg { dx, dy, tone: si as u8 }, s, e, text: String::new(), link, depth, exact: false, rtl: false });
                    before = Some(p);
                } else {
                    let group = slot * 0.74;
                    let w = (group / k).max(0.8);
                    let x = mid - group / 2.0 + w * si as f64;
                    let (a, b) = (at(v.max(0.0)), at(v.min(0.0)));
                    self.out.items.push(Item { x: x + w * 0.06, y: a, w: w * 0.88, px: small, style: 0, kind: Kind::Block { h: (b - a).max(0.6), tone: si as u8 }, s, e, text: String::new(), link, depth, exact: false, rtl: false });
                }
                // (how much it is, where there is room to say so)
                let says = crate::query::show_number(v);
                let room = if lines { slot } else { slot * 0.74 / k };
                if self.cx.width(0, small, &says) <= room + 3.0 && n <= 24 {
                    let above = at(if lines { v } else { v.max(0.0) }) - if lines { 6.0 } else { 3.0 };
                    let x = if lines { mid } else { mid - slot * 0.37 + (slot * 0.74 / k) * (si as f64 + 0.5) };
                    words(self, says, x, above, small, DIM, 0.5);
                }
            }
        }
        // what stands along the foot: the first column (every so many, if they are many)
        if named {
            let every = ((28.0 / slot).ceil() as usize).max(1);
            for (i, r) in data.iter().enumerate().filter(|x| x.0 % every == 0) {
                let mut says = r.first().map(|c| plain(c).trim().to_string()).unwrap_or_default();
                let room = slot * every as f64 - 4.0;
                while self.cx.width(0, small, &says) > room && says.chars().count() > 2 {
                    let keep = says.chars().count() - 2;
                    says = says.chars().take(keep).collect::<String>() + "…";
                }
                words(self, says, px0 + slot * (i as f64 + 0.5), top + ph + small + 4.0, small, 0, 0.5);
            }
        }
        if flip {
            // (read from the right, the first of them stands on the right)
            for it in &mut self.out.items[i0..] {
                it.x = x0 + right - it.x - it.w;
                if let Kind::Seg { dx, .. } = &mut it.kind {
                    *dx = -*dx;
                }
            }
            for d in self.out.decos.iter_mut().rev().take(marks.len()) {
                d.x = x0 + right - d.x - d.w;
            }
        }
        let h = top + ph + small + 12.0 - y0;
        self.out.lines.push(Line { top: y0, h, x: x0, s: ls as u32, e: le as u32, i0: i0 as u32, i1: self.out.items.len() as u32, rtl: false });
        self.y = y0 + h;
    }

    /// Lay out a table: every row one line, every column as wide as its widest cell.
    /// A table too wide for its note is set smaller - down to a point.
    #[allow(clippy::too_many_arguments)]
    fn table(&mut self, t: &str, head: (usize, usize), rows: &[(usize, usize)], x0: f64, right: f64, depth: u8, anchor: Option<(u32, u32, u16)>) {
        let pad = 7.0;
        // the cells: where each is written, its tokens - or, for one that works something out, what it comes to
        let all: Vec<(usize, usize)> = std::iter::once(head).chain(rows.iter().cloned()).collect();
        let grid: Vec<Vec<(usize, usize)>> = all.iter().map(|r| table_cells(&t[r.0..r.1]).unwrap_or_default().into_iter().map(|c| (r.0 + c.0, r.0 + c.1)).collect()).collect();
        let n = grid.iter().map(|r| r.len()).max().unwrap_or(0);
        if n == 0 {
            return;
        }
        let column = |ci: usize| -> Vec<f64> {
            grid[1..].iter().filter_map(|r| r.get(ci)).map(|c| &t[c.0..c.1]).filter(|c| cell_calc(c).is_none()).filter_map(crate::query::last_number).collect()
        };
        let mut cells: Vec<Vec<(Vec<Tok>, Option<String>)>> = Vec::new();
        for (ri, row) in grid.iter().enumerate() {
            let mut out = Vec::new();
            for (ci, &(s, e)) in row.iter().enumerate() {
                let mut toks = Vec::new();
                let worked = cell_calc(&t[s..e]).filter(|_| ri > 0).map(|k| {
                    let v = column(ci);
                    match k {
                        // (how many cells of the column say something)
                        "=count" => grid[1..].iter().filter_map(|r| r.get(ci)).map(|c| &t[c.0..c.1]).filter(|c| !c.is_empty() && cell_calc(c).is_none()).count().to_string(),
                        _ if v.is_empty() => "—".to_string(),
                        "=sum" => crate::query::show_number(v.iter().sum()),
                        "=avg" => crate::query::show_number(v.iter().sum::<f64>() / v.len() as f64),
                        "=min" => crate::query::show_number(v.iter().cloned().fold(f64::INFINITY, f64::min)),
                        _ => crate::query::show_number(v.iter().cloned().fold(f64::NEG_INFINITY, f64::max)),
                    }
                });
                if worked.is_none() {
                    inline(t, s, e, if ri == 0 { BOLD } else { 0 }, 0, &mut toks, &mut self.out.links);
                }
                out.push((toks, worked));
            }
            cells.push(out);
        }
        // a cell set where it will stand: its line is the last one
        let set = |f: &mut Self, ri: usize, ci: usize, x: f64, right: f64, px: f64| {
            let (s, e) = grid[ri][ci];
            match &cells[ri][ci] {
                (_, Some(v)) => f.para(v, &[tok(0, v.len(), BOLD, 0)], s, e, x, right, px, depth, Some(anchor.unwrap_or((s as u32, e as u32, 0)))),
                (toks, None) => f.para(t, toks, s, e, x, right, px, depth, anchor),
            }
        };
        // (how large a style sheet has the writing of each row: see `Room`)
        let sizes: Vec<f64> = all.iter().map(|r| if depth == 0 && anchor.is_none() && self.guest == 0 { self.line_rooms.get(&(r.0 as u32)).map(|m| m.size).unwrap_or(1.0) } else { 1.0 }).collect();
        // how wide every column wants to be
        let (y0, i0, l0) = (self.y, self.out.items.len(), self.out.lines.len());
        let mut wide = vec![0.0f64; n];
        for ri in 0..grid.len() {
            self.size = sizes[ri];
            for ci in 0..grid[ri].len() {
                set(self, ri, ci, 0.0, 1e7, EM * sizes[ri]);
                let (lo, hi) = self.out.items[i0..].iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, it| (a.0.min(it.x), a.1.max(it.x + it.w)));
                if hi > lo {
                    wide[ci] = wide[ci].max(hi - lo);
                }
                self.out.items.truncate(i0);
                self.out.lines.truncate(l0);
                self.y = y0;
            }
        }
        let want: f64 = wide.iter().map(|w| w + 2.0 * pad).sum();
        let room = (right - x0).max(40.0);
        let small = (room / want).clamp(0.62, 1.0);
        let total: f64 = wide.iter().map(|w| w * small + 2.0 * pad).sum();
        self.y += 3.0;
        let top = self.y;
        // a table whose head reads from the right has its first column on the right
        let flip = grid[0].iter().find_map(|c| reads_rtl(&t[c.0..c.1])).unwrap_or(false);
        for ri in 0..grid.len() {
            self.size = sizes[ri];
            let px = EM * small * sizes[ri];
            let lh = px * leading();
            let (row_y, from) = (self.y, self.out.lines.len());
            let mut x = x0;
            let mut bottom = row_y + lh + 4.0;
            for ci in 0..n {
                let w = wide[ci] * small + 2.0 * pad;
                let cx = if flip { x0 + total - (x - x0) - w } else { x };
                if ci < grid[ri].len() {
                    self.y = row_y + 2.0;
                    set(self, ri, ci, cx + pad, cx + w - pad + 4.0, px);
                    // (a cell that holds a fraction is higher than a line)
                    bottom = bottom.max(self.y + 2.0);
                    // (the table of a list is not written anywhere: there is nothing to put in order)
                    if ri == 0 && depth == 0 {
                        self.out.heads.push((cx, row_y, w, lh + 4.0, grid[0][ci].0 as u32));
                    }
                }
                if ri == 0 && depth > 0 {
                    if let Some(a) = anchor {
                        self.out.cols.push((cx, row_y, w, row_y, a.0, ci as u16));
                    }
                }
                x += w;
            }
            // the cells of a row are one line: a click finds every one of them
            if self.out.lines.len() > from + 1 {
                let (i1, e) = (self.out.items.len() as u32, all[ri].1 as u32);
                self.out.lines.truncate(from + 1);
                let l = &mut self.out.lines[from];
                l.i1 = i1;
                l.e = anchor.map(|a| a.1).unwrap_or(e);
            }
            self.y = bottom;
            let (kind, y, h) = if ri == 0 { (DecoKind::Head, row_y, self.y - row_y) } else { (DecoKind::Rule, self.y - 0.4, 0.8) };
            self.out.decos.push(Deco { x: x0, y, w: total, h, kind });
        }
        self.out.decos.push(Deco { x: x0, y: top - 0.4, w: total, h: 0.8, kind: DecoKind::Rule });
        let bottom = self.y;
        for c in self.out.cols.iter_mut().filter(|c| c.1 >= top - 0.01 && c.3 <= c.1) {
            c.3 = bottom;
        }
        self.out.w = self.out.w.max(x0 + total);
        self.y += 6.0;
        self.size = sizes[0];
    }

    /// Lay out one line of source: wrap its tokens between `x0` and `right`.
    #[allow(clippy::too_many_arguments)]
    fn para(&mut self, t: &str, toks: &[Tok], ls: usize, le: usize, x0: f64, right: f64, px: f64, depth: u8, anchor: Option<(u32, u32, u16)>) {
        let lh = px * leading();
        let edit = self.o.edit;
        let mut row = Row { x: x0, hang: x0, line_x: x0, i0: self.out.items.len(), s: ls, has_word: false, lo: x0, hi: right, up: 0.0, down: 0.0, boxes: Vec::new() };
        // a paragraph reads the way its first letter does; code always from the left
        if toks.iter().all(|tk| tk.style & MONO != 0) && !toks.is_empty() {
            self.rtl = false;
        } else if let Some(d) = toks.iter().filter(|tk| !tk.hidden && tk.kind == TK::Text).find_map(|tk| reads_rtl(&t[tk.s..tk.e])) {
            self.rtl = d;
        }
        // (words that a style sheet gives a size of their own, or room beside them: see `Room`)
        let roomy = depth == 0 && anchor.is_none() && self.guest == 0 && !self.span_rooms.is_empty();
        // (`lead`: the room to the left of the piece being set - a line that breaks in it, or
        // before its first word, leaves that room at the beginning of the next, where the
        // box of the piece begins anew)
        let (mut span, mut owed, mut lead) = (None, 0.0, 0.0);
        let line_px = px;
        for tk in toks {
            if tk.hidden && !edit {
                continue;
            }
            let rm = if roomy { self.span_room(tk.s) } else { None };
            if rm.map(|r| (r.s, r.e)) != span {
                // (out of one piece, into the next: the room to the right of the one, to the left of the other)
                row.x += owed;
                owed = 0.0;
                lead = 0.0;
                if let Some(r) = rm {
                    row.x += r.l;
                    (owed, lead) = (r.r, r.l);
                }
                span = rm.map(|r| (r.s, r.e));
            }
            // (larger writing than the line's: the line makes room for it, above and beneath)
            let px = match rm {
                Some(r) => line_px * r.size / self.size.max(1e-6),
                None => line_px,
            };
            let (more_up, more_down) = if px > line_px { ((px - line_px) * 0.82, (px - line_px) * 0.3) } else { (0.0, 0.0) };
            let style = if tk.hidden { tk.style | DIM } else { tk.style };
            let link = if tk.link != 0 { tk.link } else { anchor.map(|a| a.2).unwrap_or(0) };
            let base = self.y + lh * 0.5 + line_px * 0.33;
            if matches!(tk.kind, TK::Indent | TK::Bullet | TK::Check(_)) {
                let (kind, w) = match tk.kind {
                    TK::Indent => (Kind::Indent, (tk.e - tk.s) as f64 * 8.0),
                    TK::Bullet => (Kind::Bullet, px),
                    TK::Check(on) => (Kind::Check(on), px * 1.3),
                    _ => unreachable!(),
                };
                let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((tk.s as u32, tk.e as u32));
                self.out.items.push(Item { x: row.x, y: base, w, px, style, kind, s, e, text: String::new(), link: 0, depth, exact: false, rtl: false });
                (row.up, row.down) = (row.up.max(more_up), row.down.max(more_down));
                row.x += w;
                row.hang = row.x;
                continue;
            }
            if tk.kind == TK::Math && !edit {
                // a formula is set as one thing: it is not broken, and the line makes room for it
                let alone = toks.iter().filter(|k| !k.hidden && k.kind != TK::Indent).count() == 1 && t[..tk.s].ends_with("$$");
                let b = {
                    let cx = &mut *self.cx;
                    formula(&t[tk.s..tk.e], px, alone, &mut |bits, px, s| cx.width(bits, px, s))
                };
                if row.has_word && row.x + b.w > right - owed + 0.01 {
                    self.break_line(&mut row, tk.s, lh);
                    row.x += lead;
                }
                // (on a line of its own it stands in the middle)
                if alone && b.w < right - row.x {
                    row.x += (right - row.x - b.w) / 2.0;
                }
                let base = self.y + lh * 0.5 + line_px * 0.33;
                let (s, e) = anchor.map(|a| (a.0, a.1)).unwrap_or((tk.s as u32, tk.e as u32));
                let i0 = self.out.items.len();
                for bit in b.bits {
                    let kind = match bit.what {
                        1 => Kind::Bar { h: bit.h },
                        2 => Kind::Surd { h: bit.h },
                        3 => Kind::Fence { h: bit.h },
                        _ => Kind::Text,
                    };
                    let style = (style & !(ITAL | BOLD)) | if bit.ital { ITAL } else { 0 };
                    self.out.items.push(Item { x: row.x + bit.x, y: base + bit.y, w: bit.w, px: bit.px, style, kind, s, e, text: bit.text, link, depth, exact: false, rtl: false });
                }
                row.boxes.push((i0, self.out.items.len(), row.x, b.w));
                row.up = row.up.max(b.up + px * 0.08 - (lh * 0.5 + line_px * 0.33));
                row.down = row.down.max(b.down + px * 0.08 - (lh * 0.5 - line_px * 0.33));
                row.x += b.w;
                row.has_word = true;
                continue;
            }
            let mut label: Option<String> = if tk.kind == TK::Ref && !edit {
                self.out.live = true;
                let name = self.out.links.get(tk.link as usize - 1).map(|l| l.name.clone()).unwrap_or_default();
                Some(self.cx.label(&name).unwrap_or_else(|| t[tk.s..tk.e].to_string()))
            } else {
                None
            };
            // (a link that leads into another notebook says so: with an arrow that points out of this one)
            if !edit && tk.link != 0 && self.out.links.get(tk.link as usize - 1).is_some_and(|l| l.kind == LinkKind::Wiki && book_link(&l.name).is_some()) {
                let last = self.out.links.iter().take(tk.link as usize).last().map(|l| l.e as usize).unwrap_or(0);
                if tk.e + 2 >= last {
                    label = Some(format!("{}\u{2009}↗", label.as_deref().unwrap_or(&t[tk.s..tk.e])));
                }
            }
            // a day is written the same in every notebook, and shown the way the language spoken writes it
            if !edit && !tk.hidden && style & MONO == 0 && (tk.kind == TK::Day || tk.link != 0 || label.is_some()) {
                if let Some(shown) = show_dates(label.as_deref().unwrap_or(&t[tk.s..tk.e])) {
                    label = Some(shown);
                }
            }
            let exact = anchor.is_none() && label.is_none();
            let src: &str = label.as_deref().unwrap_or(&t[tk.s..tk.e]);
            let fpx = if style & MONO != 0 { px * 0.88 } else { px };
            let bits = style & 7;
            let span = |a: usize, b: usize| -> (u32, u32) {
                match anchor {
                    Some((s, e, _)) => (s, e),
                    None if exact => ((tk.s + a) as u32, (tk.s + b) as u32),
                    None => (tk.s as u32, tk.e as u32),
                }
            };
            let at = |a: usize| if exact { tk.s + a } else { tk.s };
            let mut p = 0;
            while p < src.len() {
                let space = src[p..].chars().next().unwrap().is_whitespace();
                let mut q = src.len();
                let mut before = ' ';
                for (ci, ch) in src[p..].char_indices() {
                    // a word ends at a blank - and, in writing that has no blanks, a line
                    // may end after any sign (but not before one that closes, nor after one that opens)
                    if ch.is_whitespace() != space || ci > 0 && (cjk(ch) || cjk(before)) && !closes(ch) && !opens(before) {
                        q = p + ci;
                        break;
                    }
                    before = ch;
                }
                let piece = &src[p..q];
                let w = self.cx.width(bits, fpx, piece);
                // (a piece with room to its right keeps that room on the line)
                let right = right - owed;
                if !space && row.has_word && row.x + w > right + 0.01 {
                    // (what stands against the word before it without a blank - a comma after a
                    // link, a bold word after a bracket - is of one word with it: the line ends
                    // before all of that)
                    let glued = p == 0 && lead == 0.0 && owed == 0.0 && self.break_before_word(&mut row, piece.chars().next().unwrap_or(' '), w, right, lh);
                    if !glued {
                        self.break_line(&mut row, at(p), lh);
                        row.x += lead;
                    }
                }
                let base = self.y + lh * 0.5 + line_px * 0.33;
                if !space && row.x + w > right + 0.01 {
                    // one word, wider than the paper: cut it where it must be cut
                    let n = piece.chars().count().max(1);
                    let avg = w / n as f64;
                    let mut a = p;
                    while a < q {
                        let room = ((right - row.x) / avg).floor().max(1.0) as usize;
                        let mut b = q;
                        if let Some((ci, _)) = src[a..q].char_indices().nth(room) {
                            b = a + ci;
                        }
                        let part = &src[a..b];
                        let pw = self.cx.width(bits, fpx, part);
                        let base = self.y + lh * 0.5 + line_px * 0.33;
                        let (s, e) = span(a, b);
                        self.put(&mut row, part, pw, fpx, base, style, link, s, e, exact, depth);
                        (row.up, row.down) = (row.up.max(more_up), row.down.max(more_down));
                        row.has_word = true;
                        a = b;
                        if a < q {
                            self.break_line(&mut row, at(a), lh);
                            row.x += lead;
                        }
                    }
                } else {
                    let (s, e) = span(p, q);
                    self.put(&mut row, piece, w, fpx, base, style, link, s, e, exact, depth);
                    if !space {
                        (row.up, row.down) = (row.up.max(more_up), row.down.max(more_down));
                        row.has_word = true;
                    }
                }
                p = q;
            }
        }
        row.x += owed;
        self.break_line(&mut row, le, lh);
        // the last line of a source line ends where the source line ends; the next one starts after the newline
        if let Some(l) = self.out.lines.last_mut() {
            l.e = le as u32;
        }
    }
}

// ---------------------------------------------------------------- finding places

pub type Measure<'a> = &'a mut dyn FnMut(u8, f64, &str) -> f64;

/// The visual line a source offset belongs to (for layouts with visible markup).
pub fn line_of(lay: &Layout, o: u32) -> usize {
    let mut best = 0;
    for (i, l) in lay.lines.iter().enumerate() {
        if l.s <= o {
            best = i;
        } else {
            break;
        }
    }
    best
}

/// The visual line at height `y`, clamped to the block.
pub fn line_at(lay: &Layout, y: f64) -> usize {
    let n = lay.lines.partition_point(|l| l.top <= y);
    n.saturating_sub(1).min(lay.lines.len().saturating_sub(1))
}

/// Where on line `li` the caret stands for source offset `o`.
pub fn caret_x(lay: &Layout, li: usize, o: u32, m: Measure) -> f64 {
    let Some(line) = lay.lines.get(li) else { return 0.0 };
    let mut x = line.x;
    for it in &lay.items[line.i0 as usize..line.i1 as usize] {
        // where the item begins and ends, in reading order
        let (lead, trail, dir) = if it.rtl { (it.x + it.w, it.x, -1.0) } else { (it.x, it.x + it.w, 1.0) };
        if o <= it.s {
            return lead;
        }
        if o <= it.e {
            if it.kind == Kind::Text && it.exact {
                let n = ((o - it.s) as usize).min(it.text.len());
                if it.text.is_char_boundary(n) {
                    return lead + dir * m(it.style & 7, it.px, &it.text[..n]);
                }
            }
            return lead + dir * it.w * (o - it.s) as f64 / (it.e - it.s).max(1) as f64;
        }
        x = trail;
    }
    x
}

/// The source offset under a point, and the item that was hit (if any).
pub fn hit(lay: &Layout, x: f64, y: f64, m: Measure) -> (u32, Option<usize>) {
    if lay.lines.is_empty() {
        return (0, None);
    }
    let li = line_at(lay, y);
    let line = &lay.lines[li];
    let inside = y >= line.top && y <= line.top + line.h;
    let (i0, i1) = (line.i0 as usize, line.i1 as usize);
    for idx in i0..i1 {
        let it = &lay.items[idx];
        if x < it.x || x >= it.x + it.w {
            continue;
        }
        let on = if inside { Some(idx) } else { None };
        // how far into the item, in reading order
        let d = if it.rtl { it.x + it.w - x } else { x - it.x };
        if it.kind == Kind::Text && it.exact {
            let mut prev = 0.0;
            for (ci, ch) in it.text.char_indices() {
                let end = ci + ch.len_utf8();
                let w = m(it.style & 7, it.px, &it.text[..end]);
                if d < (prev + w) / 2.0 {
                    return (it.s + ci as u32, on);
                }
                prev = w;
            }
            return (it.e, on);
        }
        let late = d > it.w / 2.0;
        return (if late && it.kind != Kind::Text { it.e } else { it.s }, on);
    }
    // not on anything: before the line, in a gap, or beyond its end
    let past = |it: &Item| if line.rtl { x < it.x } else { x >= it.x + it.w };
    if let Some(it) = lay.items[i0..i1].iter().find(|it| !past(it)) {
        return (it.s, None);
    }
    let mut e = line.e;
    if li + 1 < lay.lines.len() && lay.lines[li + 1].s == line.e && i1 > i0 {
        // a soft wrap: stay on this line, before the space that wrapped
        let last = &lay.items[i1 - 1];
        if last.exact && last.text.ends_with(' ') && e > line.s {
            e -= 1;
        }
    }
    (e, None)
}

// ---------------------------------------------------------------- tests

// ---------------------------------------------------------------- as text

fn esc_html(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
}

/// A short name for what is shown at an address: the name of the file, without its way.
fn media_name(src: &str) -> String {
    if let Some(rest) = src.strip_prefix("module:") {
        return format!("⚙ {rest}");
    }
    if src.starts_with("html:") {
        return "HTML".into();
    }
    if src.starts_with("data:") {
        return src.split([';', ',']).next().unwrap_or("data").trim_start_matches("data:").to_string();
    }
    let src = src.strip_prefix("kept:").unwrap_or(src);
    let plain = src.split(['?', '#']).next().unwrap_or(src).trim_end_matches('/');
    plain.rsplit('/').next().unwrap_or(plain).chars().take(80).collect()
}

/// The words of a run of items, marked up as they are shown: bold, slanted, links.
/// `own` says whether the items are the note's own text (a box of its own can be ticked).
///
/// `at`: the note is written out for the style sheet (see `as_dom`), and these are the
/// places of the items among all the items of the layout - each element says which
/// items it is made of (`data-i`), and is the element a page would have there.
fn items_html(text: &str, lay: &Layout, items: &[Item], at: Option<&[u32]>, in_list: bool, out: &mut String) {
    items_html_of(text, lay, items, at, in_list, 0, out)
}

/// ... `given`: what the element around them gives its writing anyway - a head is bold,
/// a quote slanted - and so is not said of each item again (for the style sheet: there
/// `h1 { font-weight: normal }` is to make a head light).
fn items_html_of(text: &str, lay: &Layout, items: &[Item], at: Option<&[u32]>, in_list: bool, given: u8, out: &mut String) {
    let mut link = 0u16;
    // (where the link that is open says which items it is made of, and the first of them)
    let mut link_at = (0usize, 0u32, 0u32);
    let close = |link: &mut u16, link_at: &(usize, u32, u32), out: &mut String| {
        if *link != 0 {
            out.push_str("</a>");
            if link_at.0 != 0 {
                out.insert_str(link_at.0, &format!(" data-i=\"{}-{}\"", link_at.1, link_at.2));
            }
            *link = 0;
        }
    };
    let mut k = 0;
    while k < items.len() {
        let it = &items[k];
        let i = at.map(|a| a[k]);
        // (which items an element is made of, for the style sheet)
        let of = |i: Option<u32>| i.map(|i| format!(" data-i=\"{i}\"")).unwrap_or_default();
        k += 1;
        if it.link != link {
            close(&mut link, &link_at, out);
        }
        match it.kind {
            Kind::Text => {
                // a formula is many signs set in their places: here it is said as it was written
                let b = text.as_bytes();
                if it.depth == 0 && it.e > it.s && it.s > 0 && b.get(it.s as usize - 1) == Some(&b'$') && b.get(it.e as usize) == Some(&b'$') {
                    close(&mut link, &link_at, out);
                    let from = out.len();
                    out.push_str("<span role=\"math\">");
                    esc_html(text.get(it.s as usize..it.e as usize).unwrap_or("").trim(), out);
                    out.push_str("</span>");
                    while k < items.len() && items[k].s == it.s && items[k].e == it.e && items[k].depth == 0 {
                        k += 1;
                    }
                    if let (Some(i), Some(a)) = (i, at) {
                        out.insert_str(from + 5, &format!(" class=\"math\" data-i=\"{}-{}\"", i, a[k - 1]));
                    }
                    continue;
                }
                if it.text.is_empty() {
                    continue;
                }
                if it.link != 0 && link == 0 {
                    if let Some(l) = lay.links.get(it.link as usize - 1) {
                        out.push_str("<a");
                        link_at = (if i.is_some() { out.len() } else { 0 }, i.unwrap_or(0), i.unwrap_or(0));
                        if at.is_some() && l.kind == LinkKind::Url {
                            // (a link out of the notebook: its address is there to be asked for)
                            out.push_str(" href=\"");
                            esc_html(&l.name, out);
                        } else {
                            // (a tag is a link too: the style sheet knows it by its name)
                            if at.is_some() && it.text.starts_with('#') {
                                out.push_str(" class=\"tag\" data-name=\"");
                                esc_html(&l.name, out);
                                out.push('"');
                            }
                            out.push_str(" tabindex=\"-1\" href=\"#\" data-go=\"");
                            esc_html(&l.name, out);
                        }
                        out.push_str("\">");
                        link = it.link;
                    }
                }
                if link != 0 {
                    link_at.2 = i.unwrap_or(0);
                }
                // (what a picture is called, beneath it: its caption)
                if at.is_some() && !it.exact && it.style & DIM != 0 && items[..k - 1].iter().any(|m| matches!(m.kind, Kind::Media { .. }) && m.s == it.s && m.e == it.e) {
                    close(&mut link, &link_at, out);
                    out.push_str(&format!("<figcaption{}>", of(i)));
                    esc_html(&it.text, out);
                    out.push_str("</figcaption>");
                    continue;
                }
                let marks: [(u8, &str, &str); 5] = [(BOLD, "<b", "</b>"), (ITAL, "<i", "</i>"), (MONO, "<code", "</code>"), (STRIKE, "<s", "</s>"), (MARK, "<mark", "</mark>")];
                let shown = it.style & !given;
                for m in marks.iter().filter(|m| shown & m.0 != 0) {
                    out.push_str(m.1);
                    out.push_str(&of(i));
                    out.push('>');
                }
                esc_html(&it.text, out);
                for m in marks.iter().rev().filter(|m| shown & m.0 != 0) {
                    out.push_str(m.2);
                }
            }
            Kind::Bullet if !in_list => out.push_str("• "),
            Kind::Check(done) if at.is_some() => {
                out.push_str(&format!("<input type=\"checkbox\"{}{}> ", if done { " checked" } else { "" }, of(i)));
            }
            Kind::Rule if at.is_some() => out.push_str(&format!("<hr{}>", of(i))),
            Kind::Sketch { .. } if at.is_some() => out.push_str(&format!("<span class=\"sketch\"{}></span>", of(i))),
            Kind::Media { what, .. } if at.is_some() => {
                // a picture, a film, a sound: the element a page has for it - but with no `src`: it is
                // there to be asked, and is to fetch nothing. (A page in a frame is a box of class `frame`.)
                let said = if it.depth == 0 { text.get(it.s as usize..it.e as usize).and_then(|l| media_line(l.trim())).map(|m| m.0.split('|').next().unwrap_or("")).unwrap_or("") } else { "" };
                out.push_str(match what {
                    IMAGE => "<img",
                    VIDEO => "<video",
                    AUDIO => "<audio controls",
                    WIDGET => "<div class=\"widget\"",
                    _ => "<div class=\"frame\"",
                });
                out.push_str(" alt=\"");
                esc_html(said, out);
                out.push_str("\" data-src=\"");
                // (an address that is the thing itself says only what kind of thing it is)
                esc_html(if it.text.starts_with("data:") { it.text.split([';', ',']).next().unwrap_or("") } else { &it.text }, out);
                out.push_str(&format!("\"{}>{}", of(i), match what {
                    IMAGE => "",
                    VIDEO => "</video>",
                    AUDIO => "</audio>",
                    _ => "</div>",
                }));
            }
            Kind::Check(done) => {
                out.push_str("<span role=\"checkbox\" aria-checked=\"");
                out.push_str(if done { "true\"" } else { "false\"" });
                if it.depth == 0 {
                    out.push_str(&format!(" data-box=\"{}\"", it.s));
                }
                out.push_str(if done { ">☑</span> " } else { ">☐</span> " });
            }
            Kind::Rule => out.push_str("<hr>"),
            Kind::Sketch { .. } => out.push_str("<span role=\"img\" aria-label=\"✎\"></span>"),
            Kind::Media { .. } => {
                out.push_str("<span role=\"img\" aria-label=\"");
                esc_html(&media_name(&it.text), out);
                out.push_str("\"></span> ");
            }
            _ => {}
        }
    }
    close(&mut link, &link_at, out);
}

/// A note as the page it would be, for the notebook's style sheet: the same heads,
/// paragraphs, lists, tables, links and marks as `as_html` gives - a `#` is an `h1` here -,
/// each saying which items of the layout it is made of (`data-i`: one, or a run `a-b`,
/// or several of those). The browser is asked what its style sheet makes of each, and
/// the items are painted accordingly: so whatever a page's CSS can take hold of, a
/// notebook's can.
pub fn as_dom(text: &str, lay: &Layout) -> String {
    html_of(text, lay, true)
}

/// A note as the words it shows, for whoever reads the page and not the picture of
/// it: a screen reader, the browser's own search, its translation, its voice. The
/// lines are those of the layout - with all that lists, transclusions and modules
/// have put there - gathered into the paragraphs, heads, lists and tables the note
/// is written in.
pub fn as_html(text: &str, lay: &Layout) -> String {
    html_of(text, lay, false)
}

fn html_of(text: &str, lay: &Layout, dom: bool) -> String {
    // (for the style sheet: the items an element is made of, as it says them)
    let run = |a: u32, b: u32| if dom { format!(" data-i=\"{a}-{}\"", b.saturating_sub(1).max(a)) } else { String::new() };
    let places = |a: u32, b: u32| -> Option<Vec<u32>> { dom.then(|| (a..b).collect()) };
    // (a line that shows a picture, a film, a page is a figure, with its caption)
    let para = |its: &[Item]| if dom && its.iter().any(|i| matches!(i.kind, Kind::Media { .. })) { "figure" } else { "p" };
    // the lines of the note as written: where each begins and ends, and what it is
    let mut src: Vec<(usize, usize, LineKind)> = Vec::new();
    let (mut off, mut fence) = (0, false);
    for line in text.split('\n') {
        let cls = classify(line, fence);
        if cls.kind == LineKind::Fence {
            fence = !fence;
        }
        src.push((off, off + line.len(), cls.kind));
        off += line.len() + 1;
    }
    // (of tables: which lines are rows, which of them the head, and where their cells are)
    let mut rows: std::collections::BTreeMap<usize, (bool, Vec<(usize, usize)>)> = std::collections::BTreeMap::new();
    let mut li = 0;
    while li < src.len() {
        let (s, _, ref kind) = src[li];
        if *kind == LineKind::Para {
            if let Some((head, body, after)) = table_at(text, s) {
                for (n, (a, b)) in std::iter::once(head).chain(body).enumerate() {
                    if let Some(cells) = table_cells(&text[a..b]) {
                        rows.insert(a, (n == 0, cells.iter().map(|c| (a + c.0, a + c.1)).collect()));
                    }
                }
                while li < src.len() && src[li].0 < after {
                    li += 1;
                }
                continue;
            }
        }
        li += 1;
    }
    let line_of = |at: usize| src.partition_point(|l| l.0 <= at).saturating_sub(1);

    let mut out = String::new();
    // (what is open around the lines: a list, a table, a piece of code)
    let mut around = "";
    let shut = |around: &mut &str, out: &mut String| {
        if !around.is_empty() {
            out.push_str(&format!("</{around}>"));
            *around = "";
        }
    };
    let open = |want: &'static str, around: &mut &'static str, out: &mut String| {
        if *around != want {
            if !around.is_empty() {
                out.push_str(&format!("</{around}>"));
            }
            if !want.is_empty() {
                out.push_str(&format!("<{want}>"));
            }
            *around = want;
        }
    };
    let mut n = 0;
    while n < lay.lines.len() {
        let ln = &lay.lines[n];
        let items = &lay.items[ln.i0 as usize..ln.i1 as usize];
        if items.is_empty() {
            // (an empty line ends what was open - but not a piece of code - and is room left empty)
            // (for the style sheet nothing stands there: a paragraph after an empty line is the next one)
            if around != "pre" {
                shut(&mut around, &mut out);
                if !dom {
                    out.push_str("<div class=\"g\"></div>");
                }
            }
            n += 1;
            continue;
        }
        // what another note, a list or a module has put here: line by line
        if items.iter().all(|i| i.depth > 0) {
            open("", &mut around, &mut out);
            let p = para(items);
            out.push_str(&format!("<{p} dir=\"auto\"{}>", run(ln.i0, ln.i1)));
            items_html(text, lay, items, places(ln.i0, ln.i1).as_deref(), false, &mut out);
            out.push_str(&format!("</{p}>"));
            n += 1;
            continue;
        }
        // the lines the layout made of one line of the note belong together
        let li = line_of(ln.s as usize);
        let mut m = n + 1;
        while m < lay.lines.len() && lay.lines[m].i0 < lay.lines[m].i1 && line_of(lay.lines[m].s as usize) == li && !lay.items[lay.lines[m].i0 as usize..lay.lines[m].i1 as usize].iter().all(|i| i.depth > 0) {
            m += 1;
        }
        let all = &lay.items[ln.i0 as usize..lay.lines[m - 1].i1 as usize];
        let (i0, i1) = (ln.i0, lay.lines[m - 1].i1);
        let at = places(i0, i1);
        let (ls, _, ref kind) = src[li];
        if let Some((head, cells)) = rows.get(&ls) {
            open("table", &mut around, &mut out);
            out.push_str("<tr>");
            let cell = if *head { "th" } else { "td" };
            for (c, (a, _)) in cells.iter().enumerate() {
                let to = cells.get(c + 1).map(|x| x.0).unwrap_or(usize::MAX);
                let own = |i: &Item| (i.s as usize) >= *a && (i.s as usize) < to;
                let mine: Vec<Item> = all.iter().filter(|i| own(i)).cloned().collect();
                let theirs: Option<Vec<u32>> = dom.then(|| all.iter().enumerate().filter(|(_, i)| own(i)).map(|(k, _)| i0 + k as u32).collect());
                // (a cell says each of its items: they need not lie one after the other)
                let said = match &theirs {
                    Some(t) if !t.is_empty() => format!(" data-i=\"{}\"", t.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" ")),
                    _ => String::new(),
                };
                out.push_str(&format!("<{cell} dir=\"auto\"{said}>"));
                items_html_of(text, lay, &mine, theirs.as_deref(), false, if dom && *head { BOLD } else { 0 }, &mut out);
                out.push_str(&format!("</{cell}>"));
            }
            out.push_str("</tr>");
            n = m;
            continue;
        }
        match kind {
            LineKind::Heading(level) => {
                open("", &mut around, &mut out);
                // (among the words of a page a note's first head is a second one: the page has its own)
                let h = if dom { (*level).clamp(1, 6) } else { (*level + 1).clamp(2, 6) };
                out.push_str(&format!("<h{h} dir=\"auto\"{}>", run(i0, i1)));
                items_html_of(text, lay, all, at.as_deref(), false, if dom { BOLD } else { 0 }, &mut out);
                out.push_str(&format!("</h{h}>"));
            }
            LineKind::Bullet | LineKind::Task(_) => {
                open("ul", &mut around, &mut out);
                out.push_str(&format!("<li dir=\"auto\"{}>", run(i0, i1)));
                items_html(text, lay, all, at.as_deref(), true, &mut out);
                out.push_str("</li>");
            }
            LineKind::Code => {
                if around == "pre" {
                    out.push('\n');
                }
                open("pre", &mut around, &mut out);
                // (each line of code a piece of its own: together they are what the `pre` is made of)
                if dom {
                    out.push_str(&format!("<span{}>", run(i0, i1)));
                }
                for i in all.iter().filter(|i| matches!(i.kind, Kind::Text)) {
                    esc_html(&i.text, &mut out);
                }
                if dom {
                    out.push_str("</span>");
                }
            }
            LineKind::Quote => {
                open("blockquote", &mut around, &mut out);
                out.push_str(&format!("<p dir=\"auto\"{}>", run(i0, i1)));
                items_html_of(text, lay, all, at.as_deref(), false, if dom { ITAL } else { 0 }, &mut out);
                out.push_str("</p>");
            }
            _ => {
                open("", &mut around, &mut out);
                let p = para(all);
                out.push_str(&format!("<{p} dir=\"auto\"{}>", run(i0, i1)));
                items_html(text, lay, all, at.as_deref(), false, &mut out);
                out.push_str(&format!("</{p}>"));
            }
        }
        n = m;
    }
    shut(&mut around, &mut out);
    // (a note that shows nothing says nothing)
    if out.replace("<div class=\"g\"></div>", "").is_empty() {
        out.clear();
    }
    out
}

/// Does a style sheet speak of what notes are made of - `h1`, `li`, `a`, `.tag`, `img`,
/// `.note > *` - and not only of notes and sheets as wholes? (Only then is each note laid
/// before it piece by piece: see `App::note_els` in app.rs.)
///
/// A selector speaks of wholes only when each of its parts is nothing but `.note`,
/// `.sheet`, an `#id`, and what is asked of a note's or a sheet's own attributes and
/// states. Whatever else it says - a name, another class, another attribute, `*` -
/// may find a piece of a note: in doubt, it does.
pub fn reaches_inside(css: &str) -> bool {
    reaches(css, false)
}

/// ... and does it give any of them a size of its own, or room - `font-size`, `margin`,
/// `padding`, a border? (Only then are notes laid out twice: once to ask the style
/// sheet, and once with what it said - see `App::layout_for` in app.rs.)
pub fn rooms_inside(css: &str) -> bool {
    reaches(css, true)
}

/// (of `rooms_inside`: what is said between two braces)
fn says_room(block: &str) -> bool {
    block.split(';').any(|d| {
        let name = d.split(':').next().unwrap_or("");
        let name = name.rsplit(['{', '}']).next().unwrap_or("").trim().to_ascii_lowercase();
        name == "font"
            || name == "font-size"
            || name == "all"
            || name.starts_with("margin")
            || name.starts_with("padding")
            || name.starts_with("border") && !["radius", "color", "image", "collapse", "spacing"].iter().any(|w| name.contains(w))
    })
}

fn reaches(css: &str, rooms: bool) -> bool {
    // (without what is only said beside it)
    let mut text = String::with_capacity(css.len());
    let mut rest = css;
    while let Some(i) = rest.find("/*") {
        text.push_str(&rest[..i]);
        rest = rest[i + 2..].split_once("*/").map(|x| x.1).unwrap_or("");
    }
    text.push_str(rest);
    // what stands before each `{`: the selectors - but not the steps of an animation
    let (mut from, mut depth, mut steps) = (0usize, 0i32, i32::MAX);
    for (i, c) in text.char_indices() {
        match c {
            ';' => from = i + 1,
            '}' => {
                depth -= 1;
                if depth < steps {
                    steps = i32::MAX;
                }
                from = i + 1;
            }
            '{' => {
                let head = text[from..i].trim();
                depth += 1;
                from = i + 1;
                if depth > steps {
                    continue;
                }
                if let Some(rule) = head.strip_prefix('@') {
                    if rule.contains("keyframes") {
                        steps = depth;
                    }
                    continue;
                }
                if selectors_reach(head) {
                    let end = text[i + 1..].find('}').map(|k| i + 1 + k).unwrap_or(text.len());
                    if !rooms || says_room(&text[i + 1..end]) {
                        return true;
                    }
                }
            }
            _ => {}
        }
    }
    false
}

/// (of `reaches_inside`: a list of selectors, with commas between them)
fn selectors_reach(list: &str) -> bool {
    const OWN: [&str; 6] = ["data-tag", "data-tags", "data-title", "data-die", "data-face", "id"];
    let b = list.as_bytes();
    let name = |from: usize| -> usize { from + b[from..].iter().take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_') || **c >= 0x80).count() };
    // (where what was opened at `from` is shut)
    let shut = |from: usize, open: u8, close: u8| -> usize {
        let mut d = 0;
        for (k, c) in b[from..].iter().enumerate() {
            if *c == open {
                d += 1;
            } else if *c == close {
                d -= 1;
                if d == 0 {
                    return from + k;
                }
            }
        }
        b.len()
    };
    // one part after the other: what stands between blanks, `>`, `+`, `~` and commas
    let (mut i, mut any, mut anchored) = (0, false, false);
    loop {
        let c = b.get(i).copied().unwrap_or(b',');
        match c {
            b' ' | b'\t' | b'\n' | b'\r' | b'>' | b'+' | b'~' | b',' => {
                if any && !anchored {
                    return true;
                }
                (any, anchored) = (false, false);
                if i >= b.len() {
                    return false;
                }
                i += 1;
                continue;
            }
            b'.' => {
                let e = name(i + 1);
                if !matches!(&list[i + 1..e], "note" | "sheet") {
                    return true;
                }
                (anchored, i) = (true, e);
            }
            b'#' => (anchored, i) = (true, name(i + 1).max(i + 1)),
            b'[' => {
                let e = shut(i, b'[', b']');
                let inner = list[i + 1..e.min(list.len())].trim_start();
                let n = inner.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(inner.len());
                if !OWN.contains(&inner[..n].to_ascii_lowercase().as_str()) {
                    return true;
                }
                (anchored, i) = (true, e + 1);
            }
            b':' => {
                let s = if b.get(i + 1) == Some(&b':') { i + 2 } else { i + 1 };
                let e = name(s);
                let what = list[s..e].to_ascii_lowercase();
                i = e;
                if b.get(e) == Some(&b'(') {
                    let z = shut(e, b'(', b')');
                    let inner = &list[e + 1..z.min(list.len())];
                    match what.as_str() {
                        "has" => return true,
                        "not" | "is" | "where" | "matches" => {
                            // (what is asked there is asked of the same thing: it need not say again what it is)
                            if inner.split(',').any(|s| selectors_reach(&format!(".note{}", s.trim()))) {
                                return true;
                            }
                            anchored |= what != "not";
                        }
                        _ => {}
                    }
                    i = z + 1;
                }
            }
            _ => return true,
        }
        any = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_sheet_that_reaches_into_notes_is_known() {
        // of notes and sheets as wholes: nothing a note is made of is spoken of
        for css in ["[data-tag=\"urgent\"] { color: red; }", ".note:not([data-tag]) { opacity: .9; }", ".sheet[data-tag=\"night\"] { background: #223; }", "#n1f { color: red; }", "[data-title=\"Motto\"] { padding: 4px; }",
            "@keyframes sway { from { opacity: 1; } to { opacity: .5; } }\n.note { animation: sway 2s; }", ".note[data-tag=\"a\"], .sheet { color: red; }"]
        {
            assert!(!reaches_inside(css), "{css}");
        }
        // of what stands in them
        for css in ["h1 { color: red; }", "[data-tag=\"urgent\"] li { color: red; }", ".tag { color: red; }", ".note > * { opacity: .5; }", ".note img { border-radius: 4px; }", "a[href^=\"https:\"] { color: blue; }",
            ".note { color: red; }\ntd:last-child { font-weight: bold; }", "@media (min-width: 600px) { p + p { color: red; } }", ".math, .sketch { opacity: .5; }", "LI { color: red; }"]
        {
            assert!(reaches_inside(css), "{css}");
        }
    }

    #[test]
    fn a_line_ends_at_a_blank_and_not_where_the_writing_changes() {
        // (a letter is half as wide as it is high: 400 wide, 16 high - fifty letters a line)
        let words = |l: &Layout| -> Vec<String> {
            l.lines.iter().map(|ln| l.items[ln.i0 as usize..ln.i1 as usize].iter().map(|i| i.text.as_str()).collect::<String>().trim().to_string()).collect()
        };
        // the comma after a link stays with the link, the bold word with the bracket before it
        for (text, bad, whole) in [
            ("one two three four five six seven eight [[Linked]], and so on", ",", "one two three four five six seven eight Linked, and so on"),
            ("one two three four five six seven eight ni (**bold** words)", "bold", "one two three four five six seven eight ni (bold words)"),
        ] {
            let l = lay(text, false);
            let ws = words(&l);
            assert!(ws.len() == 2 && !ws[1].starts_with(bad) && !ws[0].ends_with('('), "{ws:?}");
            // (nothing is lost, and nothing is said twice)
            let all: String = l.items.iter().map(|i| i.text.as_str()).collect();
            assert_eq!(all.split_whitespace().collect::<Vec<_>>().join(" "), whole);
            // each line begins where its first word is written, and the lines follow each other
            for (a, b) in l.lines.iter().zip(l.lines.iter().skip(1)) {
                assert_eq!(a.e, b.s);
                assert!(l.items[b.i0 as usize].y > l.items[a.i0 as usize].y && l.items[b.i0 as usize].x < 1.0, "{:?}", l.items[b.i0 as usize]);
            }
        }
        // a word too long for any line is cut where the line ends, as ever
        let long = format!("short (**{}**", "x".repeat(70));
        assert!(words(&lay(&long, false)).len() >= 2);
    }

    #[test]
    fn a_style_sheet_that_gives_pieces_room_is_known() {
        // room, or a size, for what stands in notes
        for css in ["h2 { font-size: 30px; }", "li { margin-left: 2em }", ".note { color: red; }\nb { padding: 0 4px; }", "pre { border: 1px solid red; }", "td { font: 12px serif; }", ".note img { margin: 8px; }", "blockquote { border-left-width: 4px; }"] {
            assert!(rooms_inside(css), "{css}");
        }
        // what takes no room; and room for notes as wholes, which is theirs already
        for css in ["h2 { color: red; }", "li { border-radius: 4px; border-color: red; }", ".note { font-size: 20px; padding: 4px; margin: 3px; }", "[data-tag=\"x\"] { border: 1px solid; }", "@keyframes k { from { margin: 0; } to { margin: 4px; } }\nli { animation: k 1s; }"] {
            assert!(!rooms_inside(css), "{css}");
        }
    }

    #[test]
    fn a_note_is_laid_out_with_the_room_a_style_sheet_gives_its_pieces() {
        let t = "first\nsecond\na **bold** word\n- one\n- two";
        let plain = lay(t, false);
        let at = |l: &Layout, w: &str| l.items.iter().find(|i| i.text.trim() == w).cloned().unwrap();
        let top = |l: &Layout, w: &str| {
            let i = l.items.iter().position(|i| i.text.trim() == w).unwrap() as u32;
            l.lines.iter().find(|ln| ln.i0 <= i && i < ln.i1).map(|ln| (ln.top, ln.h)).unwrap()
        };
        // the second line twice as large, with room above it, beneath it and to its left; the bold word half as large again, with room beside it
        let line = Room { s: 6, e: 12, line: true, size: 2.0, t: 10.0, r: 0.0, b: 6.0, l: 20.0 };
        let b = t.find("bold").unwrap() as u32;
        let word = Room { s: b, e: b + 4, line: false, size: 1.5, t: 0.0, r: 7.0, b: 0.0, l: 5.0 };
        set_rooms(vec![line, word]);
        let l = lay(t, false);
        assert!(l.roomy && !plain.roomy);
        let (p2, r2) = (at(&plain, "second"), at(&l, "second"));
        assert_eq!((r2.px, r2.x), (p2.px * 2.0, p2.x + 20.0));
        let ((pt, ph), (rt, rh)) = (top(&plain, "second"), top(&l, "second"));
        assert!((rt - pt - 10.0).abs() < 1e-9 && (rh - ph * 2.0).abs() < 1e-9, "{pt} {ph} {rt} {rh}");
        // what follows has moved down by all of that: the room above and beneath, and the larger line
        assert!((top(&l, "bold").0 - top(&plain, "bold").0 - (10.0 + ph + 6.0)).abs() < 1e-9);
        assert_eq!(l.insets, vec![(1, 2, 20.0, 0.0)]);
        // the bold word: larger, on the line of the others, which makes room for it; room to its left and its right
        let (pb, rb) = (at(&plain, "bold"), at(&l, "bold"));
        assert_eq!((rb.px, rb.x), (pb.px * 1.5, pb.x + 5.0));
        let (pw, rw) = (at(&plain, "word"), at(&l, "word"));
        assert!(rw.x - (rb.x + rb.w) > pw.x - (pb.x + pb.w) + 6.9, "{rw:?} {rb:?}");
        assert!((rb.y - at(&l, "a").y).abs() < 1e-9 && top(&l, "bold").1 > top(&plain, "bold").1);
        // (the rooms were for that one layout)
        assert!(!lay(t, false).roomy);

        // what the browser says of a note written out for it becomes these rooms: a line by where it
        // begins, words by where they are written - and of a list, the room around the whole of it
        // lies above its first entry and beneath its last
        let i = |w: &str| plain.items.iter().position(|i| i.text.trim() == w).unwrap() as f64;
        let recs = [
            [1.0, i("second"), i("second"), 1.0, 2.0, 10.0, 0.0, 6.0, 20.0, 0.0, 0.0, 0.0, 0.0],
            [2.0, i("bold"), i("bold"), 0.0, 1.5, 0.0, 7.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0],
            [3.0, i("one") - 1.0, i("one"), 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 8.0, 0.0, 0.0, 30.0],
            [4.0, i("two") - 1.0, i("two"), 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 9.0, 30.0],
        ];
        let rooms = rooms_of(t, &plain, &recs, 1.0);
        assert!(rooms.contains(&line) && rooms.contains(&word), "{rooms:?}");
        let one = t.find("- one").unwrap() as u32;
        assert!(rooms.contains(&Room { s: one, e: one + 5, line: true, size: 1.0, t: 8.0, r: 0.0, b: 0.0, l: 30.0 }), "{rooms:?}");
        assert!(rooms.contains(&Room { s: one + 6, e: one + 11, line: true, size: 1.0, t: 0.0, r: 0.0, b: 9.0, l: 30.0 }), "{rooms:?}");
        // (a note written twice as large as others has its rooms in its own measure: half of what is seen)
        assert!(rooms_of(t, &plain, &recs, 2.0).iter().any(|r| r.line && r.s == 6 && r.t == 5.0 && r.l == 10.0 && r.size == 2.0));
        // around a piece of code, room lies around its fences
        let code = "```\nlet a\n```\nafter";
        let cl = lay(code, false);
        let ci = cl.items.iter().position(|i| i.text.contains("let")).unwrap() as f64;
        let rooms = rooms_of(code, &cl, &[[1.0, ci, ci, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 12.0, 3.0, 14.0, 5.0]], 1.0);
        assert!(rooms.contains(&Room { s: 0, e: 3, line: true, size: 1.0, t: 12.0, r: 3.0, b: 0.0, l: 5.0 }), "{rooms:?}");
        assert!(rooms.contains(&Room { s: 4, e: 9, line: true, size: 1.0, t: 0.0, r: 3.0, b: 0.0, l: 5.0 }), "{rooms:?}");
        assert!(rooms.contains(&Room { s: 10, e: 13, line: true, size: 1.0, t: 0.0, r: 3.0, b: 14.0, l: 5.0 }), "{rooms:?}");
        set_rooms(rooms);
        let roomy = lay(code, false);
        let (g0, g1) = (cl.decos.iter().find(|d| d.kind == DecoKind::Code).unwrap(), roomy.decos.iter().find(|d| d.kind == DecoKind::Code).unwrap());
        assert!((g1.y - g0.y - 12.0).abs() < 1e-9 && (g1.x - 5.0).abs() < 1e-9 && (g0.w - g1.w - 8.0).abs() < 1e-9 && (g1.h - g0.h).abs() < 1e-9, "{g0:?} {g1:?}");
        assert!((roomy.h - cl.h - 26.0).abs() < 1e-9);
    }

    #[test]
    fn tables_stand_in_columns_and_sort() {
        let t = "before\n| Thing | Price |\n|---|--:|\n| pear [[a|b]] | 3 |\n| apple | 12 |\n| fig | 2.5 |\n| all | =sum |\nafter";
        assert_eq!(table_cells("| a | [[x|y]] | `p|q` |").unwrap().len(), 3);
        let (head, rows, after) = table_at(t, 7).unwrap();
        assert_eq!((&t[head.0..head.1], rows.len(), &t[after..]), ("| Thing | Price |", 4, "after"));
        assert!(table_at(t, 0).is_none());
        let l = lay(t, false);
        let s = shown(&l);
        assert!(s.contains("17.5") && s.contains("apple") && !s.contains("---") && !s.contains("=sum"), "{s}");
        // one line for every row; the columns begin at the same place in each
        let xs: Vec<f64> = ["3", "12", "2.5", "17.5"].iter().map(|v| l.items.iter().find(|i| i.text == *v).unwrap().x).collect();
        assert!(xs.iter().all(|x| (x - xs[0]).abs() < 0.01), "{xs:?}");
        assert_eq!(l.lines.len(), 7);
        assert_eq!(l.heads.len(), 2);
        assert!(l.decos.iter().any(|d| d.kind == DecoKind::Head));
        // while it is written in, a table is its text
        assert!(shown(&lay(t, true)).contains("---"));
        // a click on a head: upward by that column, the sum stays at the foot; again: downward
        let at = t.find("Price").unwrap();
        let up = sort_table(t, at).unwrap();
        assert_eq!(up, "before\n| Thing | Price |\n|---|--:|\n| fig | 2.5 |\n| pear [[a|b]] | 3 |\n| apple | 12 |\n| all | =sum |\nafter");
        let down = sort_table(&up, at).unwrap();
        assert!(down.find("apple").unwrap() < down.find("pear").unwrap() && down.find("pear").unwrap() < down.find("fig").unwrap());
        let by_name = sort_table(t, t.find("Thing").unwrap()).unwrap();
        assert!(by_name.find("apple").unwrap() < by_name.find("fig").unwrap() && by_name.find("fig").unwrap() < by_name.find("pear").unwrap());
    }

    #[test]
    fn plain_mentions_are_found() {
        assert_eq!(mention("The die is cast, said [[The Die]].", "the die"), Some((0, 7)));
        assert_eq!(mention("see [[The Die]] and `the die` only", "The Die"), None);
        assert_eq!(mention("dies and soldier", "die"), None);
        assert_eq!(mention("```\nthe die\n```\nthen the die", "the die"), Some((21, 28)));
        assert_eq!(mention("{{list: the die}}", "the die"), None);
    }

    #[test]
    fn links_follow_a_new_name() {
        let t = "See [[Kubushka]], [[kubushka|the die]] and #Kubushka.\n![[Kubushka]]\n{{list: [[Kubushka]] & is:task}}\n`[[Kubushka]]` and [[Kubushkatoric]] stay, http://x.org/#Kubushka too";
        let (out, n) = relink(t, "Kubushka", "The Die").unwrap();
        assert_eq!(out, "See [[The Die]], [[The Die|the die]] and [[The Die]].\n![[The Die]]\n{{list: [[The Die]] & is:task}}\n`[[Kubushka]]` and [[Kubushkatoric]] stay, http://x.org/#Kubushka too");
        assert_eq!(n, 5);
        assert_eq!(relink("#old and [[old]]", "old", "new-name").unwrap().0, "#new-name and [[new-name]]");
        assert!(relink("nothing here", "old", "new").is_none());
    }

    struct T;
    impl Ctx for T {
        fn width(&mut self, bits: u8, px: f64, s: &str) -> f64 {
            s.chars().count() as f64 * px * if bits & MONO != 0 { 0.6 } else { 0.5 }
        }
        fn embed(&self, name: &str) -> Embed {
            match name {
                "Motto" => Embed::Text("# Motto\nkubushka *iacta* est [[Caesar]]".into()),
                "Loop" => Embed::Text("round\n![[Loop]]".into()),
                "src" => Embed::Code("fn main() {}\n    // **not bold**".into()),
                "pic" => Embed::Sketch { g: 7, x: 0.1, y: 0.2, w: 0.2, h: 0.1 },
                _ => Embed::None,
            }
        }
        fn media(&mut self, src: &str, _: u8) -> MediaBox {
            MediaBox { id: 3, w: if src.contains("big") { 1600.0 } else { 0.0 }, h: 900.0 }
        }
        fn label(&self, name: &str) -> Option<String> {
            (name == "^b12").then(|| "the twelfth block".to_string())
        }
        fn list(&self, filter: &str) -> String {
            format!("[[^b1|first {filter}]]\n[[^b2|second]]")
        }
        fn module(&mut self, name: &str, args: &str, at: usize) -> Called {
            match name {
                "stars" => Called::Text("★".repeat(args.parse().unwrap_or(0))),
                "pair" => Called::Text("one\n![](https://elsewhere.example/x.png)".into()),
                "where" => Called::Text(if at == usize::MAX { "nowhere".into() } else { format!("at {at}") }),
                "meter" => Called::Widget("module:0".into()),
                "`dots" => Called::Widget(format!("module:{}", args.len())),
                "slow" => Called::Wait,
                _ => Called::None,
            }
        }
    }

    #[test]
    fn a_note_is_also_the_words_it_shows() {
        let text = "# Head *one*\nA first para with **bold** words and a [[Caesar]] link that goes on and on until it wraps round the edge.\n- item <one>\n- [ ] task two @2026-12-05\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n{{list: x}}\n$a^2 + b$ so\n```\ncode here\n  & more\n```\n> quoted\n\n![cap](big.png)";
        let l = layout(text, &Opts { width: 300.0, edit: false, unit: 0.001, rtl: false }, &mut T);
        let h = as_html(text, &l);
        assert!(h.starts_with("<h2 dir=\"auto\"><b>Head </b><b><i>one</i></b></h2><p dir=\"auto\">A first para with <b>bold</b> words and a <a tabindex=\"-1\" href=\"#\" data-go=\"Caesar\">Caesar</a> link that goes on and on until it wraps round the edge.</p>"), "{h}");
        assert!(h.contains("<ul><li dir=\"auto\">item &lt;one&gt;</li><li dir=\"auto\"><span role=\"checkbox\" aria-checked=\"false\" data-box=\"") && h.contains(">☐</span> task two <i>"), "{h}");
        assert!(h.contains("</li></ul><div class=\"g\"></div><table><tr><th dir=\"auto\"><b>a</b></th><th dir=\"auto\"><b>b</b></th></tr><tr><td dir=\"auto\">1</td><td dir=\"auto\">2</td></tr></table>"), "{h}");
        // what a list finds is there line by line, each a link; a formula is said as it is written
        assert!(h.contains("<p dir=\"auto\"><a tabindex=\"-1\" href=\"#\" data-go=\"^b1\">first x</a></p><p dir=\"auto\"><a tabindex=\"-1\" href=\"#\" data-go=\"^b2\">second</a></p>"), "{h}");
        assert!(h.contains("<p dir=\"auto\"><span role=\"math\">a^2 + b</span> so</p>"), "{h}");
        assert!(h.contains("<pre>code here\n  &amp; more</pre><blockquote><p dir=\"auto\"><i>quoted</i></p></blockquote>"), "{h}");
        assert!(h.contains("<span role=\"img\" aria-label=\"big.png\"></span>"), "{h}");
        // for the style sheet the same, as the page it would be: a first head is an h1, a tag knows its
        // name, a picture is an img - and each says which items of the layout it is made of
        let d = as_dom("# Head\nA **bold** word, a #tag and [[Caesar]].\n- [x] done\n![a cat|80](cat.png)\n```\ncode\n```", &layout("# Head\nA **bold** word, a #tag and [[Caesar]].\n- [x] done\n![a cat|80](cat.png)\n```\ncode\n```", &Opts { width: 300.0, edit: false, unit: 0.001, rtl: false }, &mut T));
        assert!(d.starts_with("<h1 dir=\"auto\" data-i=\"0-0\">Head</h1><p dir=\"auto\" data-i=\""), "{d}");
        assert!(d.contains("<b data-i=\"2\">bold</b>") && d.contains("<a data-i=\"4-4\" class=\"tag\" data-name=\"tag\" tabindex=\"-1\" href=\"#\" data-go=\"tag\">#tag</a>"), "{d}");
        assert!(d.contains("<input type=\"checkbox\" checked data-i=\"") && d.contains("<figure dir=\"auto\" data-i=\"") && d.contains("<img alt=\"a cat\" data-src=\"cat.png\" data-i=\"") && d.contains("\">a cat</figcaption></figure>") && d.contains("<pre><span data-i=\""), "{d}");
        assert!(!h.contains("data-i"));
        // what a module says is among the words, and what it draws has a name
        let t2 = "{{stars: 3}}\n\n{{meter: 1/2}}";
        let h2 = as_html(t2, &layout(t2, &Opts { width: 300.0, edit: false, unit: 0.001, rtl: false }, &mut T));
        assert!(h2.contains("★★★") && h2.contains("aria-label=\"⚙ 0\""), "{h2}");
        assert_eq!(as_html("", &layout("", &Opts { width: 300.0, edit: false, unit: 0.001, rtl: false }, &mut T)), "");
    }

    #[test]
    fn modules_stand_for_what_they_say() {
        let said = |text: &str| {
            let l = layout(text, &Opts { width: 400.0, edit: false, unit: 0.001, rtl: false }, &mut T);
            let words: Vec<String> = l.items.iter().filter(|i| matches!(i.kind, Kind::Text)).map(|i| i.text.clone()).collect();
            (words.join(" "), l)
        };
        assert_eq!(module_call("{{stars: 3}}"), Some(("stars", "3")));
        assert_eq!(module_call("{{ days-to : 2030-01-05 }}"), Some(("days-to", "2030-01-05")));
        assert_eq!(module_call("{{modules}}"), Some(("modules", "")));
        assert_eq!(module_call("{{3d}}"), None);
        assert_eq!(module_call("{{a}} and {{b}}"), None);
        // in a point of a list, and a numbered one - but a task keeps its box, and its braces
        let (w, l) = said("- {{stars: 2}} of them\n1. {{stars: 1}} first\n- [ ] {{stars: 3}}");
        assert!(w.contains("★★") && w.contains("of them") && w.contains("first") && w.contains("{{stars:"), "{w}");
        assert!(l.items.iter().any(|i| matches!(i.kind, Kind::Bullet)) && l.items.iter().any(|i| matches!(i.kind, Kind::Check(false)) && i.depth == 0));
        // on a line of its own, and within one; what nobody answers to stays as it is written
        let (w, l) = said("{{stars: 3}}");
        assert!(w.contains("★★★") && !w.contains("{{") && l.live, "{w}");
        let (w, _) = said("so: {{stars: 2}} of five, `{{stars: 4}}` as code, {{title}} unknown");
        assert!(w.contains("★★") && !w.contains("★★★") && w.contains("{{stars: 4}}") && w.contains("{{title}}"), "{w}");
        let (w, _) = said("{{slow}}");
        assert!(w.contains('…'), "{w}");
        let (w, l) = said("{{unknown: x}}");
        assert!(w.contains("{{unknown: x}}") && !l.live, "{w}");
        // a line of its own knows where it stands - what stands within a line does not
        assert!(said("first\n{{where}}").0.contains("at 6"));
        assert!(said("it is {{where}}").0.contains("nowhere"));
        // a widget is set like a picture, without a caption; a picture a module asks for is asked for as kept
        let (_, l) = said("{{meter: 1/2}}");
        let pics: Vec<&Item> = l.items.iter().filter(|i| matches!(i.kind, Kind::Media { what: WIDGET, .. })).collect();
        assert!(pics.len() == 1 && pics[0].text == "module:0" && l.items.len() == 1, "{:?}", l.items.len());
        let (_, l) = said("{{pair}}");
        assert!(l.items.iter().any(|i| matches!(i.kind, Kind::Media { .. }) && i.text == "kept:https://elsewhere.example/x.png"));
        // a block named after what a module draws is drawn, not shown as code - unless it is being written in
        let fenced = "before\n```dots\n. . .\n```\nafter\n```rust\nlet a = 1;\n```";
        let (w, l) = said(fenced);
        assert!(l.items.iter().any(|i| matches!(i.kind, Kind::Media { what: WIDGET, .. }) && i.text == "module:5") && !w.contains(". . .") && w.contains("let") && w.contains("after"), "{w}");
        let l = layout(fenced, &Opts { width: 400.0, edit: true, unit: 0.001, rtl: false }, &mut T);
        assert!(l.items.iter().any(|i| i.text.contains(". . .")) && !l.items.iter().any(|i| matches!(i.kind, Kind::Media { .. })));
        // while a note is written in, the call is shown as it is written
        let l = layout("{{stars: 3}}", &Opts { width: 400.0, edit: true, unit: 0.001, rtl: false }, &mut T);
        assert!(l.items.iter().any(|i| i.text.contains("stars")));
    }

    fn lay(text: &str, edit: bool) -> Layout {
        layout(text, &Opts { width: 400.0, edit, unit: 0.001, rtl: false }, &mut T)
    }

    fn shown(l: &Layout) -> String {
        l.items.iter().map(|i| i.text.as_str()).collect::<Vec<_>>().join("|")
    }

    #[test]
    fn emphasis_and_markers() {
        let l = lay("a **bold** and *it* ~~no~~ ==hi== `co de`", false);
        assert_eq!(shown(&l), "a |bold| and |it| |no| |hi| |co de");
        assert_eq!(l.items[1].style, BOLD);
        assert_eq!(l.items[3].style, ITAL);
        assert_eq!(l.items[5].style, STRIKE);
        assert_eq!(l.items[7].style, MARK);
        assert_eq!(l.items[9].style, MONO);
        let e = lay("a **bold** x", true);
        assert_eq!(shown(&e), "a |**|bold|**| x");
        assert_eq!(e.items[1].style, BOLD | DIM);
    }

    #[test]
    fn stray_marks_stay_literal() {
        assert_eq!(shown(&lay("2 * 3 * 4 and snake_case_name and a*b", false)), "2 * 3 * 4 and snake_case_name and a*b");
        assert_eq!(shown(&lay("\\*not\\* it", false)), "*not|* it");
        assert_eq!(shown(&lay("*a **b** c*", false)), "a |b| c");
    }

    #[test]
    fn links_of_all_kinds() {
        let l = lay("see [[Note]] or [[Other note|that]] or [web](https://x.org/a) or https://y.org/b. #tag ((b12))", false);
        let names: Vec<_> = l.links.iter().map(|k| (k.name.as_str(), k.kind)).collect();
        assert_eq!(
            names,
            vec![
                ("Note", LinkKind::Wiki),
                ("Other note", LinkKind::Wiki),
                ("https://x.org/a", LinkKind::Url),
                ("https://y.org/b", LinkKind::Url),
                ("tag", LinkKind::Wiki),
                ("^b12", LinkKind::Wiki),
            ]
        );
        let s = shown(&l);
        assert!(s.contains("|Note|") && s.contains("|that|") && s.contains("|web|"), "{s}");
        assert!(s.contains("the twelfth block"), "{s}");
        assert!(l.live);
        // the source range of a link covers its brackets
        assert_eq!(&"see [[Note]] or"[l.links[0].s as usize..l.links[0].e as usize], "[[Note]]");
    }

    #[test]
    fn every_source_byte_has_a_place_when_editing() {
        let src = "# Head *x*\n\n- [ ] task **b**\n  - nested [[L|a]]\n> quote\n```\ncode  here\n```\n1. one\n---\n![[Motto]]\nlast";
        let l = lay(src, true);
        assert!(!l.live);
        // lines are ordered and cover the text without gaps (besides the newlines)
        let mut at = 0u32;
        for line in &l.lines {
            assert!(line.s == at || line.s == at + 1, "line starts at {} after {}", line.s, at);
            at = line.e;
            let mut p = line.s;
            for it in &l.items[line.i0 as usize..line.i1 as usize] {
                assert_eq!(it.s, p, "gap before {:?}", it.text);
                p = it.e;
                if it.exact {
                    assert_eq!(&src[it.s as usize..it.e as usize], it.text);
                }
            }
            assert_eq!(p, line.e);
        }
        assert_eq!(at as usize, src.len());
    }

    #[test]
    fn wrapping_and_carets() {
        let src = "aaaa bbbb cccc dddd eeee ffff gggg hhhh";
        let l = layout(src, &Opts { width: 100.0, edit: true, unit: 1.0, rtl: false }, &mut T);
        assert!(l.lines.len() >= 3);
        for line in &l.lines {
            for it in &l.items[line.i0 as usize..line.i1 as usize] {
                assert!(it.x + it.text.trim_end().len() as f64 * 8.0 <= 100.01);
            }
        }
        let mut m = |_: u8, px: f64, s: &str| s.chars().count() as f64 * px * 0.5;
        // caret round trip: every offset maps to a place that maps back to it
        for o in 0..=src.len() as u32 {
            let li = line_of(&l, o);
            let x = caret_x(&l, li, o, &mut m);
            let y = l.lines[li].top + 1.0;
            let (back, _) = hit(&l, x + 0.01, y, &mut m);
            assert_eq!(back, o, "offset {o} on line {li} at x {x}");
        }
        // a very long word is cut, not lost
        let w = layout("supercalifragilisticexpialidocious", &Opts { width: 80.0, edit: false, unit: 1.0, rtl: false }, &mut T);
        assert!(w.lines.len() > 2);
        assert_eq!(w.items.iter().map(|i| i.text.as_str()).collect::<String>(), "supercalifragilisticexpialidocious");
    }

    #[test]
    fn transclusion() {
        let l = lay("before\n![[Motto]]\nafter", false);
        assert!(l.live);
        let s = shown(&l);
        assert!(s.contains("Motto") && s.contains("iacta") && s.contains("Caesar"), "{s}");
        // transcluded items point back at the place of the transclusion
        let it = l.items.iter().find(|i| i.text == "iacta").unwrap();
        assert_eq!((it.depth, it.exact), (1, false));
        assert_eq!(&"before\n![[Motto]]\nafter"[it.s as usize..it.e as usize], "![[Motto]]");
        assert!(l.decos.iter().any(|d| d.kind == DecoKind::Embed));
        // links inside are kept, and can be told apart from the block's own
        let c = l.links.iter().find(|k| k.name == "Caesar").unwrap();
        assert_eq!(c.depth, 1);
        // while editing, the source is shown instead
        assert!(shown(&lay("![[Motto]]", true)).contains("Motto"));
        assert!(!shown(&lay("![[Motto]]", true)).contains("iacta"));
    }

    #[test]
    fn transclusion_cycles_end() {
        let l = lay("![[Loop]]", false);
        assert_eq!(l.items.iter().filter(|i| i.text.starts_with("round")).count(), 1);
    }

    #[test]
    fn code_and_sketch_embeds() {
        let l = lay("![[src]]", false);
        assert!(l.items.iter().all(|i| i.style & MONO != 0));
        assert!(shown(&l).contains("**not bold**"));
        let p = lay("![[pic]]", false);
        match p.items[0].kind {
            Kind::Sketch { g, k, .. } => {
                assert_eq!(g, 7);
                assert!((k - 1000.0).abs() < 1e-6); // true size: 0.2 paper units = 200 layout units
            }
            _ => panic!(),
        }
    }

    #[test]
    fn scan_finds_heads_and_links() {
        let s = scan("# Title *one*\ntext [[A]] #b\n```\n[[not a link]]\n# not a head\n```\n## Sub\n![[E]]");
        assert_eq!(s.heads.iter().map(|h| (h.0, h.1.as_str())).collect::<Vec<_>>(), vec![(1, "Title one"), (2, "Sub")]);
        assert_eq!(s.links.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), vec!["A", "b", "E"]);
        assert_eq!(s.links[2].kind, LinkKind::Embed);
    }

    #[test]
    fn formulas_and_code() {
        assert_eq!(tex("a^2 + b^2 = c^2"), "a² + b² = c²");
        assert_eq!(tex("\\sum_{i=0}^{n} x_i"), "∑ᵢ₌₀ⁿ xᵢ");
        assert_eq!(tex("\\frac{a+b}{2} \\le \\sqrt{x}"), "(a+b)/2 ≤ √x");
        assert_eq!(tex("e^{i\\pi} - 1 \\in \\mathbb{R}"), "e^(iπ) − 1 ∈ ℝ");
        assert_eq!(tex("\\sqrt[3]{x+1}"), "³√(x+1)");
        assert_eq!(tex("x}y"), "xy");
        // the signs of sets, of logic and of algebra, the remainder, a norm, marks above a letter
        assert_eq!(tex("A \\supseteq B \\vdash \\bigcup_{i} A_i"), "A ⊇ B ⊢ ⋃ᵢ Aᵢ");
        assert_eq!(tex("a \\equiv b \\pmod{n}"), "a ≡ b  (mod n)");
        assert_eq!(tex("\\|x\\| \\le \\ddot{y} + \\mathfrak{g} \\bmod 2"), "‖x‖ ≤ y\u{308} + g  mod  2");
        let mut wd = |_: u8, px: f64, s: &str| s.chars().count() as f64 * px * 0.5;
        let f = formula("a \\equiv b \\pmod{n}", 16.0, false, &mut wd);
        let xs: Vec<(String, f64)> = f.bits.iter().map(|b| (b.text.clone(), b.x)).collect();
        let x_of = |t: &str| xs.iter().find(|b| b.0 == t).map(|b| b.1).unwrap();
        assert!(x_of("(mod") > x_of("b") && x_of("n") > x_of("(mod") && x_of(")") > x_of("n"), "{xs:?}");
        let f = formula("\\bigcup_{i=1}^{n} A_i", 16.0, true, &mut wd);
        assert!(f.bits.iter().any(|b| b.text == "⋃" && b.px > 16.0), "a union over many is written large");
        // brackets after \\left grow with what they hold; around a letter they are written as they are
        let f = formula("\\left( \\frac{a}{b} \\right)^2 + \\left( x \\right)", 16.0, true, &mut wd);
        let tall: Vec<(&str, f64)> = f.bits.iter().filter(|b| b.what == 3).map(|b| (b.text.as_str(), b.h)).collect();
        assert!(tall.len() == 2 && tall[0].0 == "(" && tall[1].0 == ")" && tall[0].1 > 24.0, "{tall:?}");
        assert!(f.bits.iter().filter(|b| b.what == 0 && (b.text == "(" || b.text == ")")).count() == 2);
        let f = formula("\\left\\{ \\frac{1}{n} \\right. x", 16.0, true, &mut wd);
        assert_eq!(f.bits.iter().filter(|b| b.what == 3).map(|b| b.text.as_str()).collect::<Vec<_>>(), vec!["{"]);
        assert!(f.bits.iter().any(|b| b.text == "x"));
        assert_eq!(tex("\\left. f \\right|_0").replace(' ', ""), "f|₀");
        // the comma of a number, as German and French write it: in braces, and nothing after it
        let (one, two) = (formula("3{,}14", 16.0, false, &mut wd).w, formula("3,14", 16.0, false, &mut wd).w);
        assert!(two - one > 2.0, "{one} {two}");
        assert_eq!(tex("3{,}14"), "3,14");
        // set as mathematics: a fraction stands over its stroke, what is raised is raised
        let mut wd = |_: u8, px: f64, s: &str| s.chars().count() as f64 * px * 0.5;
        let f = formula("\\frac{a}{b}", 16.0, false, &mut wd);
        let at = |f: &MBox, s: &str| f.bits.iter().find(|b| b.text == s).map(|b| (b.x, b.y, b.px)).unwrap();
        assert!(at(&f, "a").1 < -6.0 && at(&f, "b").1 > 4.0 && f.bits.iter().any(|b| b.what == 1), "a over b");
        assert!(f.up > 16.0 * 0.72 && f.down > 16.0 * 0.22);
        let f = formula("x_i^2 + \\sqrt{y}", 16.0, false, &mut wd);
        assert!(at(&f, "2").1 < 0.0 && at(&f, "i").1 > 0.0 && at(&f, "2").0 == at(&f, "i").0 && at(&f, "2").2 < 16.0);
        assert!(f.bits.iter().any(|b| b.what == 2) && at(&f, "y").0 > at(&f, "+").0);
        // a matrix stands in rows and columns between its brackets
        let f = formula("\\begin{pmatrix} a & b \\\\ c & d \\end{pmatrix} x", 16.0, true, &mut wd);
        assert!(at(&f, "a").1 < at(&f, "c").1 && at(&f, "a").0 < at(&f, "b").0 && at(&f, "a").0 == at(&f, "c").0, "rows and columns");
        assert_eq!(f.bits.iter().filter(|b| b.what == 3).map(|b| b.text.as_str()).collect::<Vec<_>>(), vec!["(", ")"]);
        assert!(at(&f, "x").0 > at(&f, "d").0 && at(&f, "x").1 == 0.0 && f.up > 16.0 && f.down > 10.0);
        // cases stand behind one brace, each with its condition
        let f = formula("f(x) = \\begin{cases} 1 & y > 0 \\\\ 0 & \\text{else} \\end{cases}", 16.0, true, &mut wd);
        assert_eq!(f.bits.iter().filter(|b| b.what == 3).count(), 1);
        assert!(at(&f, "1").1 < 0.0 && at(&f, "else").1 > 0.0 && at(&f, "else").0 > at(&f, "1").0 + 8.0 && at(&f, "else").0 == at(&f, "y").0);
        // equations are lined up at their signs
        let f = formula("\\begin{aligned} a + b &= c \\\\ d &= e + f \\end{aligned}", 16.0, true, &mut wd);
        let eq: Vec<f64> = f.bits.iter().filter(|b| b.text == "=").map(|b| b.x).collect();
        assert!(eq.len() == 2 && (eq[0] - eq[1]).abs() < 1e-9 && at(&f, "d").0 > at(&f, "a").0 && at(&f, "c").0 > eq[0] + 8.0, "{eq:?}");
        assert_eq!(tex("\\begin{pmatrix} a & b \\end{pmatrix}").trim(), "a & b");
        // a sum on a line of its own has its bounds above and below
        let f = formula("\\sum_{i=1}^{n} i", 16.0, true, &mut wd);
        assert!(at(&f, "n").1 < -12.0 && at(&f, "1").1 > 8.0 && at(&f, "∑").2 > 16.0);
        // the line makes room: a fraction in a line of writing does not run into its neighbours
        let l = lay("one\na $\\frac{1}{2}$ b\nthree", false);
        assert!(l.lines[1].h > l.lines[0].h && l.lines[2].top >= l.lines[1].top + l.lines[1].h - 0.01);
        let one = l.items.iter().find(|i| i.text == "1").unwrap();
        let two = l.items.iter().find(|i| i.text == "2").unwrap();
        assert!(one.y - one.px * 0.72 > l.lines[1].top - 0.5 && two.y < l.lines[2].top + 0.5 && one.y < two.y, "{} {} in {} {}", one.y, two.y, l.lines[1].top, l.lines[2].top);
        // between dollar signs a formula; a price is none
        let mut toks = Vec::new();
        let mut links = Vec::new();
        let t = "so $x^2$ costs $5 and $10";
        inline(t, 0, t.len(), 0, 0, &mut toks, &mut links);
        let maths: Vec<&str> = toks.iter().filter(|k| k.kind == TK::Math).map(|k| &t[k.s..k.e]).collect();
        assert_eq!(maths, vec!["x^2"]);
        // code: words of command, what is in quotes, numbers, remarks
        let line = "let s = \"a // b\"; // say 'so' 42";
        let (mut toks, mut rem) = (Vec::new(), false);
        code_toks(line, 0, line.len(), 1, &mut rem, &mut toks);
        let got: Vec<(&str, u8)> = toks.iter().filter(|k| k.style != MONO).map(|k| (&line[k.s..k.e], k.style & !MONO)).collect();
        assert_eq!(got, vec![("let", BOLD), ("\"a // b\"", TINT), ("// say 'so' 42", DIM | ITAL)]);
        assert_eq!(toks.iter().map(|k| k.e - k.s).sum::<usize>(), line.len());
        // a remark of several lines; a lifetime is no letter in quotes
        let (mut toks, mut rem) = (Vec::new(), false);
        let l2 = "x = 1.5 /* on";
        code_toks(l2, 0, l2.len(), 1, &mut rem, &mut toks);
        assert!(rem);
        let l3 = "and on */ fn f<'a>(x: &'a str)";
        let mut t3 = Vec::new();
        code_toks(l3, 0, l3.len(), 1, &mut rem, &mut t3);
        assert!(!rem);
        let got: Vec<(&str, u8)> = t3.iter().filter(|k| k.style != MONO).map(|k| (&l3[k.s..k.e], k.style & !MONO)).collect();
        assert_eq!(got, vec![("and on */", DIM | ITAL), ("fn", BOLD)]);
        assert_eq!(code_family("Python"), 2);
    }

    #[test]
    fn a_chart_draws_the_table_above_it() {
        let l = lay("| Month | Rent | Food |\n|---|---|---|\n| Jan | 800 | 310 |\n| Feb | 800 | 290 |\n| all | =sum | =sum |\n\n{{chart}}", false);
        let bars: Vec<(f64, f64, f64, u8)> = l.items.iter().filter_map(|i| if let Kind::Block { h, tone } = i.kind { Some((i.x, i.y, h, tone)) } else { None }).collect();
        // (two squares say which colour is which column; then two bars for each month - the sum is none)
        assert_eq!(bars.len(), 2 + 4, "{bars:?}");
        let (rent, food) = (bars[2], bars[4]);
        assert!(rent.2 > food.2 * 2.0 && (rent.1 + rent.2 - food.1 - food.2).abs() < 1e-6, "both stand on the same line: {rent:?} {food:?}");
        let said = |w: &str| l.items.iter().any(|i| i.text == w && i.px == 10.5);
        assert!(said("Jan") && said("Feb") && said("1,000") && said("310") && !said("all"));
        assert!(l.decos.iter().any(|d| d.kind == DecoKind::Grid));
        // one column only, as a line
        let l = lay("| Month | Rent | Food |\n|---|---|---|\n| Jan | 800 | 310 |\n| Feb | 800 | 290 |\n\n{{chart: line food}}", false);
        let segs: Vec<(f64, f64)> = l.items.iter().filter_map(|i| if let Kind::Seg { dx, dy, .. } = i.kind { Some((dx, dy)) } else { None }).collect();
        assert_eq!(segs.len(), 2);
        assert!(segs[0] == (0.0, 0.0) && segs[1].0 < 0.0 && segs[1].1 < 0.0, "290 lies lower than 310: {segs:?}");
        // with no table above it, and while it is written, it is what it says
        assert!(shown(&lay("{{chart}}", false)).contains("{{chart}}"));
        assert!(shown(&lay("| a | b |\n|---|---|\n| x | 1 |\n{{chart}}", true)).contains("{{chart}}"));
        assert_eq!(classify("{{chart: line}}", false).kind, LineKind::Chart("line".into()));
    }

    #[test]
    fn classify_lines() {
        assert_eq!(classify("## Hi", false).kind, LineKind::Heading(2));
        assert_eq!(classify("#tag", false).kind, LineKind::Para);
        assert_eq!(classify("  - [x] done", false).kind, LineKind::Task(true));
        assert_eq!(classify("12. twelve", false).kind, LineKind::Ordered);
        assert_eq!(classify("---", false).kind, LineKind::Rule);
        assert_eq!(classify("![[A|b]]", false).kind, LineKind::Embed("A".into()));
        assert_eq!(classify("# x", true).kind, LineKind::Code);
    }

    #[test]
    fn right_to_left_lines_are_mirrored() {
        // (the test measure makes every character equally wide)
        let src = "שלום עולם\nhello";
        let l = layout(src, &Opts { width: 200.0, edit: true, unit: 1.0, rtl: false }, &mut T);
        assert!(l.lines[0].rtl && !l.lines[1].rtl);
        let it = &l.items[l.lines[0].i0 as usize];
        assert!(it.rtl);
        assert!((it.x + it.w - 200.0).abs() < 1e-6, "the line ends at the right edge");
        // the caret starts at the right and moves left
        let mut m = |_: u8, px: f64, s: &str| T.width(0, px, s);
        let c0 = caret_x(&l, 0, 0, &mut m);
        let c1 = caret_x(&l, 0, "שלום".len() as u32, &mut m);
        assert!((c0 - 200.0).abs() < 1e-6 && c1 < c0);
        // and a click finds the same place again
        assert_eq!(hit(&l, c1, 5.0, &mut m).0 as usize, "שלום".len());
        assert_eq!(hit(&l, 199.9, 5.0, &mut m).0, 0);
        assert_eq!(hit(&l, 1.0, 5.0, &mut m).0 as usize, "שלום עולם".len());
        // an empty notebook in a right-to-left language starts on the right
        let l = layout("- ", &Opts { width: 200.0, edit: true, unit: 1.0, rtl: true }, &mut T);
        assert!(l.lines[0].rtl && l.items[0].x > 150.0);
        // left-to-right words inside keep their order
        let l = layout("שלום **big** *red* עולם", &Opts { width: 400.0, edit: false, unit: 1.0, rtl: false }, &mut T);
        let big = l.items.iter().find(|i| i.text.starts_with("big")).unwrap();
        let red = l.items.iter().find(|i| i.text.starts_with("red")).unwrap();
        assert!(big.x < red.x && !big.rtl && !red.rtl);
        assert_eq!(reads_rtl("123 … "), None);
        assert_eq!(reads_rtl("[1] مرحبا"), Some(true));
    }

    #[test]
    fn lists_and_sizes() {
        assert_eq!(list_line("{{list: #a b}}"), Some("#a b"));
        assert_eq!(list_line("{{ List }}"), Some(""));
        assert_eq!(list_line("{{listing}}"), None);
        assert_eq!(list_line("{{list: x}} and more"), None);
        assert_eq!(classify("{{list: is:todo}}", false).kind, LineKind::List("is:todo".into()));
        assert_eq!(sized("a cat|300"), ("a cat", Some((300.0, None))));
        assert_eq!(sized("|320x200"), ("", Some((320.0, Some(200.0)))));
        assert_eq!(sized("a|b"), ("a|b", None));
        assert_eq!(sized("plain"), ("plain", None));
        // the lines of a list are links, one below the other
        let lay = layout("before\n{{list: x}}\nafter", &Opts { width: 400.0, edit: false, unit: 1.0, rtl: false }, &mut T);
        let rows: Vec<&Item> = lay.items.iter().filter(|i| i.depth == 1).collect();
        assert!(rows.iter().any(|i| i.text.starts_with("first")), "{:?}", rows.iter().map(|i| &i.text).collect::<Vec<_>>());
        assert!(rows.iter().any(|i| i.text == "second"));
        let (a, b) = (rows.iter().find(|i| i.text.starts_with("first")).unwrap(), rows.iter().find(|i| i.text == "second").unwrap());
        assert!(b.y > a.y + 10.0);
        assert!(a.link != 0 && lay.links[a.link as usize - 1].name == "^b1");
        // while it is being written, a list is what was typed
        let lay = layout("{{list: x}}", &Opts { width: 400.0, edit: true, unit: 1.0, rtl: false }, &mut T);
        assert!(lay.items.iter().any(|i| i.text.contains("{{list:")));
    }

    #[test]
    fn media_lines_take_a_size() {
        assert_eq!(resize_media("a\n![cat](c.png)\nb", 3, 120, None).unwrap(), "a\n![cat|120](c.png)\nb");
        assert_eq!(resize_media("![cat|300](c.png)", 0, 120, None).unwrap(), "![cat|120](c.png)");
        assert_eq!(resize_media("![](doc.pdf)", 0, 200, Some(150)).unwrap(), "![|200x150](doc.pdf)");
        assert_eq!(resize_media("```html\n<b>x</b>\n```", 2, 200, Some(90)).unwrap(), "```html 200x90\n<b>x</b>\n```");
        assert_eq!(resize_media("```html 10x10\n<b>x</b>\n```", 2, 200, Some(90)).unwrap(), "```html 200x90\n<b>x</b>\n```");
        assert_eq!(
            resize_media("<iframe width=\"560\" height=315 src=\"https://e.org/x\"></iframe>", 0, 300, Some(200)).unwrap(),
            "<iframe width=\"300\" height=\"200\" src=\"https://e.org/x\"></iframe>"
        );
        assert_eq!(resize_media("plain words", 0, 300, None), None);
        // several on a line: side by side, and each is sized by itself
        let two = "![|52](a.png) ![b|63](b.jpg)";
        assert_eq!(classify(two, false).kind, LineKind::Row(vec![("|52".into(), "a.png".into(), 0, 13), ("b|63".into(), "b.jpg".into(), 14, 28)]));
        assert_eq!(resize_media(two, 14, 80, None).unwrap(), "![|52](a.png) ![b|80](b.jpg)");
        assert_eq!(resize_media(two, 0, 40, None).unwrap(), "![|40](a.png) ![b|63](b.jpg)");
        let lay = lay(two, false);
        let pics: Vec<&Item> = lay.items.iter().filter(|it| matches!(it.kind, Kind::Media { .. })).collect();
        assert_eq!(pics.len(), 2);
        assert!(pics[1].x >= pics[0].x + pics[0].w && lay.lines.len() == 1, "{:?} {:?}", (pics[0].x, pics[0].w), pics[1].x);
        assert_eq!((pics[0].s, pics[1].s), (0, 14));
        // and what was written is read again
        assert_eq!(classify("![cat|120](c.png)", false).kind, LineKind::Media("cat|120".into(), "c.png".into()));
        assert_eq!(classify("<iframe width=\"300\" height=\"200\" src=\"https://e.org/x\"></iframe>", false).kind, LineKind::Media("|300x200".into(), "https://e.org/x".into()));
    }

    #[test]
    fn writing_without_blanks_breaks_anywhere() {
        let lay = layout("骰子的每一面都是一张纸，随处点击即可书写。", &Opts { width: 60.0, edit: false, unit: 1.0, rtl: false }, &mut T);
        assert!(lay.lines.len() >= 3, "{}", lay.lines.len());
        for it in &lay.items {
            assert!(it.x + it.w <= 60.5);
        }
        // no line begins with a sign that closes
        for l in &lay.lines {
            let first = &lay.items[l.i0 as usize];
            assert!(!first.text.starts_with(['，', '。']));
        }
    }
}
