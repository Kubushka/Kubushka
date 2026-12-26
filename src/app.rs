//! The state of the running notebook, the camera, and the way dice nest.
//!
//! The camera is a similarity transform that places one die - the "base" - in
//! the view. Every other die is found from there by walking the tree. When
//! the base becomes very large or very small on screen, the neighbouring die
//! becomes the base instead, so the numbers never grow: zooming is endless.

use crate::geom::*;
use crate::host;
use crate::i18n::{self, Lang, Ui, LANGS};
use crate::mark::{self, Ctx, Embed, Layout, Opts, EM};
use crate::model::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// More screen pixels per die than this are not needed to read anything.
pub const MAX_K: f64 = 2.0e7;
/// How long a pen has to be held still at the end of a line for the line to be made straight.
pub const SNAP_MS: f64 = 480.0;
/// How long a finger rests on a note before it has taken hold of it.
pub const REST_MS: f64 = 380.0;
/// A window whose shorter side is less than this many pixels is a narrow one: a phone
/// (see `App::narrow`).
pub const NARROW: f64 = 560.0;
/// On a narrow window a tap brings small print close (see `App::comes_close`), if it
/// comes at least so many times closer by it ...
pub const CLOSER: f64 = 1.6;
/// ... as close as type is read at - or at least this large, where a note is to fit the window.
pub const READ_PX: f64 = 17.0;
pub const READ_LEAST: f64 = 11.0;
/// How large a note is written where nothing is written yet that could be a measure:
/// in paper units.
pub const USUAL: f64 = 0.017;

// ---------------------------------------------------------------- measuring text

#[derive(Default)]
pub struct Meas {
    cache: HashMap<(u32, u8, u32), HashMap<String, f64>>,
    n: usize,
    /// The face that is in force (see `App::type_on`): words are as wide as it makes them.
    pub face: u32,
}

/// The type a style sheet gives a note's writing: the number of its face (0: the notebook's
/// own), how many times larger it is, how far apart its lines are (0: as ever), and whether
/// there is anything to it at all - shadows and lines change no width.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Face {
    pub id: u32,
    pub k: f64,
    pub leading: f64,
    /// Where its lines stand: 0 where the writing begins, 1 left, 2 in the middle, 3 right.
    pub align: u8,
    pub any: bool,
}

impl Meas {
    pub fn clear(&mut self) {
        self.cache.clear();
        self.n = 0;
    }
    /// Measured large and scaled down, so that rounding to pixels cannot creep in.
    pub fn raw(&mut self, bits: u8, px: f64, s: &str) -> f64 {
        if s.is_empty() {
            0.0
        } else {
            host::measure(bits, px * 8.0, s) / 8.0
        }
    }
    pub fn width(&mut self, bits: u8, px: f64, s: &str) -> f64 {
        let key = (self.face, bits, (px * 64.0) as u32);
        if let Some(w) = self.cache.get(&key).and_then(|m| m.get(s)) {
            return *w;
        }
        let w = self.raw(bits, px, s);
        if self.n > 80_000 {
            self.cache.clear();
            self.n = 0;
        }
        self.n += 1;
        self.cache.entry(key).or_default().insert(s.to_string(), w);
        w
    }
}

/// Another notebook of the folder, as the launcher or the app tells of it.
#[derive(Clone, Debug, Default)]
pub struct Book {
    /// Its name for links ("" while it has none), what it is called, and its file.
    pub id: String,
    pub title: String,
    pub file: String,
}

/// A note of another notebook that links into this one.
#[derive(Clone, Debug, Default)]
pub struct Incoming {
    /// The notebook it lies in, and what that is called.
    pub book: String,
    pub title: String,
    /// The note, by its number, and how it begins.
    pub from: u32,
    pub head: String,
    /// What in this notebook it links to: a name, `^b12` - or nothing: the notebook itself.
    pub to: String,
}

/// The other notebooks of the folder, as far as the launcher or the app has told of them.
/// (Opened in a browser alone, nobody tells of any.)
#[derive(Default)]
pub struct Library {
    /// Has anybody told of them?
    pub here: bool,
    /// This notebook's own name for links, as the host knows it.
    pub me: String,
    pub books: Vec<Book>,
    /// What the notes of a notebook are called - its notes by number and name -, and of which notebooks that was asked.
    pub names: HashMap<String, Vec<(u32, String)>>,
    pub asked: std::collections::HashSet<String>,
    pub incoming: Vec<Incoming>,
    /// A notebook without a name for links was chosen while a link was written: it is being given one, and
    /// then the link is written - into this note, at this place, if what stands there is still what was typed.
    pub naming: Option<(String, u32, usize, String)>,
}

impl Library {
    pub fn title_of(&self, id: &str) -> Option<&str> {
        self.books.iter().find(|b| b.id == id).map(|b| b.title.as_str())
    }

    /// The notes of other notebooks that link into this one and that a filter lets through (`is:elsewhere`,
    /// `[[Name]]` for what they link to, words for what they say), as the lines of a list.
    pub fn list(&self, filter: &str, index: &Index, store: &Store) -> String {
        // (a link to the notebook itself is one to the note that gives it its title: see `App::incoming_to`)
        let title = store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).find(|b| b.text.starts_with('#')).map(|b| b.id);
        let mut names: Vec<String> = Vec::new();
        let mut words: Vec<String> = Vec::new();
        let mut limit = usize::MAX;
        let mut rest = filter;
        while let Some(i) = rest.find("[[") {
            words.extend(rest[..i].split_whitespace().map(|w| w.to_lowercase()));
            let Some(j) = rest[i..].find("]]") else { break };
            names.push(rest[i + 2..i + j].split('|').next().unwrap_or("").trim().to_string());
            rest = &rest[i + j + 2..];
        }
        words.extend(rest.split_whitespace().map(|w| w.to_lowercase()));
        words.retain(|w| {
            if let Some(n) = w.strip_prefix("limit:") {
                limit = n.parse().unwrap_or(limit);
                return false;
            }
            !w.contains(':') && w != "|"
        });
        let same = |to: &str, name: &str| -> bool {
            let to = to.trim();
            if to.is_empty() {
                return matches!(index.resolve(name), Some(Target::Block { id, .. }) if Some(id) == title);
            }
            if to.eq_ignore_ascii_case(name.trim()) {
                return true;
            }
            match (index.resolve(to), index.resolve(name)) {
                (Some(a), Some(b)) => match (a, b) {
                    (Target::Block { id: x, .. }, Target::Block { id: y, .. }) => x == y,
                    (a, b) => a.same(&b),
                },
                _ => false,
            }
        };
        let mut rows: Vec<(String, String, String)> = Vec::new();
        for i in &self.incoming {
            if !names.iter().all(|n| same(&i.to, n)) {
                continue;
            }
            let all = format!("{} {}", i.title, i.head).to_lowercase();
            if !words.iter().all(|w| all.contains(w.as_str())) {
                continue;
            }
            let shown = format!("{} › {}", i.title, i.head).replace(['[', ']', '|'], " ");
            rows.push((i.title.to_lowercase(), i.head.to_lowercase(), format!("[[@{}/^b{}|{}]]", i.book, i.from, shown.trim())));
        }
        rows.sort();
        rows.dedup_by(|a, b| a.2 == b.2);
        rows.truncate(limit);
        if rows.is_empty() {
            return "—".to_string();
        }
        rows.into_iter().map(|r| r.2).collect::<Vec<_>>().join("\n")
    }
}

/// Does a filter ask for what links here from other notebooks?
pub fn asks_elsewhere(filter: &str) -> bool {
    filter.split_whitespace().any(|w| w.eq_ignore_ascii_case("is:elsewhere"))
}

struct Cx<'a> {
    meas: &'a mut Meas,
    store: &'a Store,
    index: &'a Index,
    facts: &'a RefCell<crate::query::Facts>,
    /// The other notebooks of the folder.
    library: &'a Library,
    /// Where the note being laid out stands: die, sheet, and which note it is.
    here: (usize, usize, u32),
    /// Program of the notebook waits for leave: what a note shows in the place of a call
    /// that nothing answers yet - the way to let it run.
    waits: Option<String>,
}

impl<'a> Ctx for Cx<'a> {
    fn list(&self, filter: &str) -> String {
        if asks_elsewhere(filter) {
            return self.library.list(filter, self.index, self.store);
        }
        crate::query::list(self.store, filter, self.here, self.facts)
    }
    fn module(&mut self, name: &str, args: &str, at: usize) -> mark::Called {
        let (state, said) = host::module(name, args, self.here.2, at.min(u32::MAX as usize) as u32, self.store.epoch);
        match state {
            1 => mark::Called::Wait,
            2 => mark::Called::Text(said),
            3 => mark::Called::Widget(said),
            // (nothing by that name - but a block that waits may be what answers it: the note
            // says how it is let run, where it would otherwise show the call as it is written)
            _ => match &self.waits {
                Some(way) => mark::Called::Text(way.clone()),
                None => mark::Called::None,
            },
        }
    }
    fn width(&mut self, bits: u8, px: f64, s: &str) -> f64 {
        self.meas.width(bits, px, s)
    }
    fn embed(&self, name: &str) -> Embed {
        match self.index.resolve(name) {
            Some(Target::Block { die, face, id, off }) => match self.store.block(die, face, id) {
                Some(b) => Embed::Text(section(&b.text, off).to_string()),
                None => Embed::None,
            },
            Some(Target::Sketch { die, face, g }) => match self.store.sketch_bbox(die, face, g) {
                Some(bb) => Embed::Sketch { g, x: bb.0, y: bb.1, w: bb.2 - bb.0, h: bb.3 - bb.1 },
                None => Embed::None,
            },
            Some(Target::Source(i)) => Embed::Code(lines_of(&self.store.sources[i].1, split_range(name).1)),
            Some(Target::Face { .. }) | None => Embed::None,
        }
    }
    fn several(&self, name: &str) -> bool {
        !self.index.shared_by(name).is_empty()
    }
    fn media(&mut self, src: &str, what: u8) -> mark::MediaBox {
        let id = host::media(src, what);
        let info = host::media_info(id);
        mark::MediaBox { id, w: info.w, h: info.h }
    }
    fn label(&self, name: &str) -> Option<String> {
        // (into another notebook: what that is called, or what the note meant there is called)
        if let Some((id, to)) = mark::book_link(name) {
            if to.is_empty() {
                return Some(self.library.title_of(id).map(|t| t.to_string()).unwrap_or_else(|| format!("@{id}")));
            }
            let n: Option<u32> = to.strip_prefix("^b").and_then(|n| n.split('.').next()).and_then(|n| n.parse().ok());
            return Some(n.and_then(|n| self.library.names.get(id)?.iter().find(|x| x.0 == n).map(|x| x.1.clone())).unwrap_or_else(|| to.to_string()));
        }
        match self.index.resolve(name)? {
            Target::Block { die, face, id, .. } => Some(first_line(&self.store.block(die, face, id)?.text, 64)),
            Target::Sketch { g, .. } => {
                let n = self.store.sketches.get(&g).map(|s| s.name.trim().to_string()).unwrap_or_default();
                Some(if n.is_empty() { "a sketch".to_string() } else { n })
            }
            Target::Source(i) => Some(self.store.sources[i].0.clone()),
            Target::Face { .. } => None,
        }
    }
}

struct Cached {
    /// (... and, where a style sheet gives pieces of notes room: what it goes by)
    key: (u32, u64, u32, u64),
    epoch: u32,
    lay: Rc<Layout>,
    /// The frame it was last asked for in.
    used: u32,
}

/// A sheet as a picture: painted once, and from then on laid onto the canvas -
/// turned, moved, enlarged - for as long as it would not look different.
#[derive(Clone, Copy)]
pub struct Layer {
    pub id: u32,
    /// From paper to the picture's pixels.
    pub la: Aff,
    pub w: u32,
    pub h: u32,
    /// What was painted, added up (see `host::dry_on`).
    pub sum: u64,
    /// The frame it was last shown in.
    pub used: u32,
}

// ---------------------------------------------------------------- state

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tool {
    Write,
    Draw,
    Lasso,
}

/// Of the notes that bear one name so many are named among others, where it is not that very
/// name that is asked for.
pub const SAME_NAME: usize = 3;

/// The names offered while a link or a transclusion is being written: what there is
/// to link to that goes with what stands after the `[[` so far.
#[derive(Clone, Debug)]
pub struct Suggest {
    /// The note that is written in, and where in its text the name begins.
    pub id: u32,
    pub start: usize,
    pub prefix: String,
    /// What is written, and what it is offered as: the two differ where several notes
    /// bear a name, and the one that is meant is written by its number.
    pub items: Vec<(String, String)>,
    /// The one the arrows have gone to: Enter or Tab writes it out.
    pub pick: usize,
}

/// A link was followed whose name several notes bear: they are laid out to choose from.
#[derive(Clone, Debug)]
pub struct Several {
    pub name: String,
    /// Where on the screen the link was.
    pub at: (f64, f64),
    /// The one Enter goes to: the arrows move it.
    pub pick: usize,
}

/// The block that has the caret.
#[derive(Clone, Debug)]
pub struct Edit {
    pub die: usize,
    pub face: usize,
    pub id: u32,
    pub s: usize,
    pub e: usize,
    /// The selection was made backwards: the caret is at `s`.
    pub back: bool,
    /// Column to keep while moving up and down.
    pub goal_x: Option<f64>,
    /// The headings the note had when the caret went into it: a heading that reads
    /// differently when it leaves has been renamed, and the links to it follow.
    pub names: Vec<String>,
}

/// Under fingers the note that is being written in is the page's own text field, laid over
/// the note - so that the device's own ways with words work there: its handles, its
/// magnifier, its menu with cut, copy and paste. Where the field lies in the frame drawn,
/// on the screen: the left and the top of the note's writing, its width, the size of its
/// letters and of its lines, its ink, the way it reads, the type a style sheet gives it,
/// and the band of it that shows (a long note shows a part of itself).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldAt {
    pub die: usize,
    pub face: usize,
    pub id: u32,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    /// Screen pixels to a unit of the note's layout.
    pub px: f64,
    /// How large its letters are written, and how far apart its lines are: in pixels.
    pub font: f64,
    pub lh: f64,
    pub ink: u32,
    pub rtl: bool,
    pub face_id: u32,
    /// The type of the style sheet makes the writing so much larger (see `layout_for`).
    pub k: f64,
    /// What shows of the field: from so far down it, to so far.
    pub top: f64,
    pub bot: f64,
}

/// … and what the page has measured of the field: how high its writing is, where its caret
/// is (across, the top and the foot of its line), and the top of the line the selection
/// begins on and the foot of the one it ends on. In letters of the field (em): so many
/// times as large as the letters it is written in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldShape {
    pub id: u32,
    pub h: f64,
    pub cx: f64,
    pub ct: f64,
    pub cb: f64,
    pub st: f64,
    pub sb: f64,
}

/// The smallest letters - in pixels on the screen - the field is laid over a note for:
/// below that the notebook writes the note itself, as small as it is.
pub const FIELD_LEAST: f64 = 7.0;

impl Edit {
    pub fn head(&self) -> usize {
        if self.back {
            self.s
        } else {
            self.e
        }
    }
    pub fn anchor(&self) -> usize {
        if self.back {
            self.e
        } else {
            self.s
        }
    }
}

/// What is selected by lasso or by a click: things on one sheet of paper.
#[derive(Clone, Debug, Default)]
pub struct Sel {
    pub die: usize,
    pub face: usize,
    pub strokes: Vec<u32>,
    pub blocks: Vec<u32>,
    /// Parts of blocks: (block, from byte, to byte).
    pub ranges: Vec<(u32, u32, u32)>,
}

impl Sel {
    pub fn is_empty(&self) -> bool {
        self.strokes.is_empty() && self.blocks.is_empty() && self.ranges.is_empty()
    }
}

/// What a point on screen lands on.
#[derive(Clone, Debug)]
pub struct Pick {
    /// The nearest die that exists in the store ...
    pub real: usize,
    /// ... and the pips to descend from there to reach dice nobody has touched yet.
    pub virt: Vec<usize>,
    pub fr: Sim,
    /// Face and paper coordinates, or None for the dark around a die.
    pub face: Option<(usize, f64, f64)>,
    pub in_pip: bool,
}

#[derive(Clone, Debug)]
pub enum Drag {
    None,
    /// Turning a die by hand: how it lay when the hand took hold (or last turned a
    /// corner), where that was, and about which axis it turns - 0: not yet known,
    /// 1: the upright one (the hand moves sideways), 2: the level one.
    Rotate { die: usize, m0: M3, x: f64, y: f64, axis: u8, lx: f64, ly: f64 },
    Pan { x: f64, y: f64 },
    /// A press on the pen beside a note: let go where it was pressed, the note is written in.
    Pen { die: usize, face: usize, id: u32, x: f64, y: f64 },
    /// Winding a long note by the handle of its bar: where the hand took hold (on paper), and how far it was wound then.
    Wind { die: usize, face: usize, id: u32, b0: f64, at0: f64 },
    Ink { die: usize, face: usize, pts: Vec<(f64, f64, f64)>, w: f64, sx: f64, sy: f64, t: f64, m: f64, pen: bool },
    /// The rubber is being drawn across a sheet: `cut` once it has taken something away.
    Rub { die: usize, face: usize, cut: bool },
    Lasso { pts: Vec<(f64, f64)> },
    /// Pressed on text: a click places the caret or follows a link, a drag selects.
    Text { die: usize, face: usize, id: u32, anchor: u32, x: f64, y: f64, moved: bool, link: Option<String>, check: Option<u32>, media: Option<crate::act::MediaHit> },
    /// Pressed on empty paper or on the dark: a click writes, a drag draws a lasso.
    Paper { x: f64, y: f64, pick: Pick },
    MoveSel { a: f64, b: f64, moved: bool },
    MoveBlock { die: usize, face: usize, id: u32, a: f64, b: f64, moved: bool },
    SizeBlock { die: usize, face: usize, id: u32, moved: bool },
    /// Pulling at the corner of a picture, a film or a page: the line of the note
    /// that sets it (`at`), where it stands in the note, and its shape.
    SizeMedia { die: usize, face: usize, id: u32, at: u32, x: f64, y: f64, w0: f64, h0: f64, what: u8, from_right: bool, moved: bool },
    Press(usize),
    /// A finger on the overview that lies flat: which one it is, where it was last heard of and when, how
    /// fast it goes, what it went down on - and whether it has set off: then it slides the overview,
    /// and presses nothing.
    Map { id: i32, y: f64, t: f64, v: f64, on: Option<BtnId>, moved: bool },
    Thread { i: usize, x: f64, y: f64 },
    /// A die or a sheet is carried elsewhere, in the tree or in the room: what, by which pointer,
    /// from where, and the button it was taken hold of by (pressed, if it is not carried anywhere).
    Carry { of: crate::tree::Item, id: i32, x: f64, y: f64, by: BtnId, moved: bool },
    /// A card of a board is carried to another column: the note the board stands in,
    /// the line it is written in, what the card is of, and the column it comes from.
    Card { die: usize, face: usize, id: u32, at: u32, name: String, from: String },
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Bold,
    Ital,
    Strike,
    Mark,
    Code,
    Link,
    Connect,
    Extract,
    Bigger,
    Smaller,
    Name,
    CopyRef,
    /// Tag a note `#pin` (or take the tag away): pinned notes are offered first when finding.
    Pin,
    Delete,
    /// Take the notes or words chosen along, to be put down elsewhere: as they are, or leaving here.
    Copy,
    Cut,
    /// The notes and the ink chosen go to another sheet: which one is asked for.
    Send,
}

/// Where what is chosen can be sent.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Dest {
    Sheet(usize, usize),
    /// Into the die under the middle of the sheet it lies on, which is not there yet.
    Inside,
}

/// What was last copied or cut here: the words as they went to the clipboard of the
/// device - by which it is known again when it is put down - and, if whole notes were
/// taken, each of them as it lay: its number, where it lay from the corner of them all,
/// how wide, how large, what it says.
pub struct Clip {
    pub text: String,
    pub cut: bool,
    pub notes: Vec<(u32, f64, f64, f64, f64, String)>,
    /// How wide and how high all of them together are.
    pub span: (f64, f64),
}

/// An earlier version is being looked at: the notebook as it is now, put aside meanwhile.
pub struct Looking {
    pub now: String,
    pub rev: u32,
    pub saved_rev: u32,
    pub touched: bool,
    pub stamp: String,
    pub label: String,
    pub undo: Vec<Snap>,
    pub redo: Vec<Snap>,
}

/// The earlier versions as a film: all of them, the earliest first (what each is called
/// by the page, and when it was saved), the one that is shown, whether they are being
/// played one after another - and when the next is due, once the one asked for is here.
pub struct Film {
    pub list: Vec<(String, String)>,
    pub at: usize,
    pub playing: bool,
    pub next: f64,
    pub asked: bool,
}

/// Cards being gone through: which, where it has got to, and whether the answer shows.
pub struct Review {
    pub cards: Vec<crate::query::CardAt>,
    pub at: usize,
    pub shown: bool,
}

/// One step of a talk: a whole sheet, or a note or drawing on one.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Slide {
    Sheet(usize, usize),
    At(Target),
}

/// A talk: the notebook shown slide after slide.
pub struct Talk {
    pub slides: Vec<Slide>,
    pub at: usize,
    /// When a hand was last on the pointer or the keys: the steps show for a while after.
    pub stir: f64,
    /// The page had the whole screen before the talk began: then it keeps it after.
    pub had_whole: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum BtnId {
    /// The threads between the notes: out of sight, or back.
    Threads,
    Whole,
    /// Begin a talk, or end it.
    Talk,
    /// A slide on, or back.
    Step(i32),
    /// Make a link of what a note says about the note in hand.
    Mention(u32),
    /// One of the names offered while a link is being written: it is written out.
    Suggest(usize),
    /// One of the notes that bear the name a followed link says; and more of them than
    /// there is room for at once.
    Several(usize),
    SeveralMore(usize),
    /// One of the sheets what is chosen can be sent to.
    SendTo(Dest),
    /// Go through the cards that are due; and what a card was like (0: show its answer).
    Review,
    Grade(u8),
    /// On a card: a film, a sound, a page or what a module has drawn (the host's handle
    /// for it, and what it is) - a press there does what it does in a note.
    CardMedia(u32, u8),
    /// The colour of the pen; and whether it is a pen, a marker or a rubber.
    Ink(u8),
    Nib(u8),
    /// Record what is said, or end the recording.
    Record,
    /// The things done less often; the earlier versions, one of them, and what to do with it.
    More,
    /// Of what is under the three dots, one of the groups - or all of them again.
    Group(Option<crate::menus::Group>),
    /// The tools to write with, in a window that has no room for them in words.
    Tools,
    History,
    Version(usize),
    Restore,
    LookEnd,
    Merge,
    ExportDie,
    Print,
    /// Lock the notebook with a password; take in Markdown and hand it out; a copy for readers.
    Lock,
    /// Dark paper for light, or light for dark.
    Paper,
    /// Hand the notebook to another app.
    Share,
    /// What a plugin of the notebook has put among the buttons; and the leave to run what waits.
    Module(usize),
    RunModules,
    /// Put down here what was copied or cut.
    Paste,
    /// Land on a note, whichever the die says.
    Roll,
    /// Put how the notebook works out of sight, or bring it back.
    Workings,
    /// The name of whoever writes here: asked for.
    Me,
    /// While an earlier version is looked at: a version on or back, one of them all, and
    /// all of them one after another, as a film.
    Film(i32),
    FilmAt(usize),
    FilmPlay,
    /// Of the blocks that wait: go and look at one, let one run, let them all.
    SeeModule(usize),
    RunModule(usize),
    RunAll,
    ImportMd,
    ExportMd,
    ReaderCopy,
    Tool(Tool),
    /// A step back, and the step again: for hands that have no keys.
    Undo,
    Redo,
    Back,
    Find,
    Today,
    Home,
    Save,
    Help,
    /// Of the card that tells how a notebook works, one of its parts; and the notes that tell more.
    HelpPage(usize),
    HelpNotes,
    /// Into the die under the sheet in view, and out of the die it is a sheet of.
    Into,
    Out,
    Attach,
    /// Open or close the overview of all dice.
    Map,
    /// Go to a sheet of a die.
    Face(usize, usize),
    /// The level of the die in view, on its sheet: it opens the list of the sheets of this
    /// die, and of the levels there are on the way through this one. One of them, gone to.
    Level,
    LevelGo(usize, usize),
    /// Open or close the list of languages.
    Lang,
    SetLang(usize),
    Op(Op),
    Go(Target),
    Make,
    /// The overview in space: into it and out of it; the whole of it in the window; onto the sheet in hand;
    /// along a thread (to where it leads, or back to where it is written); to a die.
    Space,
    SpaceHome,
    SpaceShown,
    /// Down the column of dice, and up.
    Beneath,
    Above,
    /// To a die of the column in view.
    ColumnGo(usize),
    SpaceOpen,
    SpaceGo(usize, bool),
    SpaceDie(usize),
    /// The overview as a tree of names, or as pictures; a die of it folded or not; the picture of a sheet in it.
    Tree,
    TreeFold(usize),
    TreePicture(usize, usize),
    /// A row of the tree - gone to -, and the handle it is carried by.
    TreeGo(crate::tree::Item),
    Grip(crate::tree::Item),
    /// The menu of a die or a sheet (in the room: the circle over a die), and what is chosen in it.
    Menu(crate::tree::Item),
    MenuDo(crate::tree::Act),
    MenuPaper,
    /// From a sheet right into the overview in space.
    Room,
    /// The other field of the two a sheet has: its title (true), or its tags.
    SheetField(bool),
    /// One of the notes of other notebooks that link here (by its place among them).
    GoBook(usize),
}

#[derive(Clone, Debug)]
pub struct Btn {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub id: BtnId,
    /// What it says (for whoever cannot see it), and whether it is the one that is on.
    pub label: String,
    pub on: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PromptKind {
    Find,
    /// The sheet what is chosen is sent to.
    Send,
    Name(u32),
    /// The tags of a sheet: die and sheet.
    SheetTags(usize, usize),
    /// The title of a sheet: die and sheet. (The two fields stand one above the other.)
    SheetName(usize, usize),
    /// The name of a die, asked for in the room of the overview.
    DieName(usize),
    /// The name of a die that is to come to be, and where.
    NewDie(Lay),
    /// The name of whoever writes here.
    Me,
}

/// Where `needle` (lower case, letter by letter) stands in `hay`, whatever the
/// case there: ranges of bytes.
pub fn find_all(hay: &str, needle: &[char]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    if needle.is_empty() {
        return out;
    }
    let low = |c: char| c.to_lowercase().next().unwrap_or(c);
    let chars: Vec<(usize, char)> = hay.char_indices().map(|(i, c)| (i, low(c))).collect();
    let mut i = 0;
    while i + needle.len() <= chars.len() {
        if (0..needle.len()).all(|j| chars[i + j].1 == needle[j]) {
            let end = chars.get(i + needle.len()).map(|c| c.0).unwrap_or(hay.len());
            out.push((chars[i].0 as u32, end as u32));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// The tags of a sheet as they are shown: each with its #.
pub fn tag_label(tags: &str) -> String {
    tags.split_whitespace().map(|t| format!("#{t}")).collect::<Vec<_>>().join(" ")
}

/// What was typed as the title of a sheet or the name of a die: one line, and not an endless one.
pub fn clean_name(typed: &str) -> String {
    typed.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect::<String>().trim_end().to_string()
}

/// What was typed as the tags of a sheet, put in order: words without #, each once.
pub fn clean_tags(typed: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    for t in typed.split(|c: char| c.is_whitespace() || c == ',' || c == ';') {
        let t = t.trim_start_matches('#').trim_matches(|c: char| c == '"' || c == '[' || c == ']');
        if !t.is_empty() && !out.iter().any(|o| o.eq_ignore_ascii_case(t)) {
            out.push(t);
        }
    }
    out.join(" ")
}

#[derive(Clone, Debug)]
pub struct Prompt {
    pub kind: PromptKind,
    pub text: String,
    pub s: usize,
    pub e: usize,
    /// Of what the search offers, the one the arrows have gone to.
    pub pick: Option<usize>,
}

/// A selection waiting for the click that tells it what to link to.
#[derive(Clone, Debug)]
pub struct Connect {
    pub die: usize,
    pub face: usize,
    pub ranges: Vec<(u32, u32, u32)>,
    pub blocks: Vec<u32>,
    pub strokes: Vec<u32>,
}

/// A connection as it was last drawn, kept so that it can be clicked.
pub struct Thread {
    pub pts: Vec<(f64, f64)>,
    /// Per segment: 0 over the dark, 1 over paper, 2 hidden behind a die.
    pub st: Vec<u8>,
    pub link: usize,
    /// The mark at a note's far corner: something links to it from out of sight.
    pub back: bool,
}

pub struct Anim {
    pub die: usize,
    pub q0: Quat,
    pub q1: Quat,
    pub k0: f64,
    pub k1: f64,
    pub p: V3,
    pub x0: V3,
    pub x1: V3,
    pub t0: f64,
    pub dur: f64,
    /// The dice around this one, from the nearest outwards, and how each is turned
    /// (as seen on the screen) at the start and at the end. Every die turns inside
    /// its own well, so that each well on the way in faces us and hides nothing.
    pub chain: Vec<(usize, Quat, Quat)>,
}

/// A long note is wound through its window by a bar at its far side: the room that takes, in the note's own measure.
pub const BAR: f64 = 12.0;

/// What shows of a note. One that would run past the foot of its sheet - a list
/// easily does - shows through a window that ends above the buttons, and is
/// wound through it: `at` is the height in its layout where the window begins,
/// `h` how much of it shows.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub at: f64,
    pub h: f64,
    pub long: bool,
}

impl Seen {
    /// A height in the note's layout, as a height below the top of what shows (and never outside it).
    pub fn y(&self, ly: f64) -> f64 {
        (ly - self.at).clamp(0.0, self.h)
    }
    /// The handle of the bar: how far down the window it begins, and how long it is.
    pub fn thumb(&self, whole: f64) -> (f64, f64) {
        let th = (self.h * self.h / whole.max(1e-9)).clamp(14.0_f64.min(self.h), self.h);
        let run = (whole - self.h).max(1e-9);
        ((self.h - th) * (self.at / run).clamp(0.0, 1.0), th)
    }
}

/// Two fingers that bring the die in the middle of a sheet this close (1: it fills the window) go into it.
pub const INTO: f64 = 0.5;
/// How long the dice in the middle of the sheets take to come into sight, and to go: milliseconds.
pub const DIVE_MS: f64 = 170.0;

pub struct Gesture {
    pub die: usize,
    /// 0: undecided, 1: a pinch (zooming), 2: two fingers moving together (turning).
    pub mode: u8,
    pub m0: M3,
    pub x0: f64,
    pub y0: f64,
    pub dist0: f64,
    pub axis: u8,
    pub cx: f64,
    pub cy: f64,
    pub dist: f64,
    pub ang: f64,
    pub n: usize,
}

pub struct App {
    pub w: f64,
    pub h: f64,
    pub now: f64,
    pub store: Store,
    pub index: Index,
    /// What the notes say they link to, kept while their text stays as it is.
    pub scans: Scans,
    /// What the lists want to know of the notes, kept likewise.
    pub facts: RefCell<crate::query::Facts>,
    pub base: usize,
    pub cam: Sim,
    pub meas: Meas,
    /// The sheets that are kept as pictures (see `sheet_layer`), by die and sheet - and
    /// by what for: 0 the sheet on its die, 1 its miniature in the overview.
    pub layers: HashMap<(usize, usize, u8), Layer>,
    pub next_layer: u32,
    /// Off: every sheet is painted anew for every frame, as it used to be.
    pub layers_on: bool,
    pub talk: Option<Talk>,
    /// When the day was last asked for (lists that go by days need to know it).
    pub today_t: f64,
    /// The state of the notebook (see `Store::epoch`) the arrows were last drawn for.
    pub arrows_at: u32,
    pub review: Option<Review>,
    /// The card that is shown just now, as words (see `mirror`).
    /// What the style sheet makes of each tag: by its name, the sheet it is on and the
    /// note it is written in (0: it is one of the sheet's own). And whether the style
    /// sheet speaks of tags at all.
    pub tag_styles: HashMap<(String, usize, usize, u32), u32>,
    pub tags_styled: bool,
    /// Does the style sheet speak of what notes are made of - heads, paragraphs, links,
    /// tags, pictures? Then each note is asked about: by its key (which says its tags and
    /// its sheet's), the number of its text and its layout, what the style sheet makes of
    /// its pieces (see `host::note_dom`).
    pub els_styled: bool,
    /// ... and gives some of them a size of their own, or room (see `mark::rooms_inside`);
    /// and how many style sheets there have been.
    pub els_room: bool,
    pub css_rev: u64,
    /// The rooms it gives the pieces of each note, as last asked: by the note and whether it
    /// is being written in - for which state of the note, of the style sheet and of what the
    /// note is, and for a note written how large. (They go by what is written, not by how it
    /// is laid out: a note that is made wider, or whose picture has come, is not asked of again.)
    pub rooms_cache: HashMap<(u32, bool), (u32, u64, u64, Rc<Vec<mark::Room>>)>,
    pub note_keys: HashMap<(usize, usize, u32), String>,
    pub dom_cache: HashMap<(usize, usize, u32, bool), (Rc<Layout>, String, Rc<Vec<[u32; 4]>>)>,
    /// What the style sheet makes of the pieces of the note that is being painted.
    pub paint_els: Rc<Vec<[u32; 4]>>,
    pub card_said: String,
    /// The films, sounds and pages on the card that is shown: they are quiet, and shut, when the card goes.
    pub card_media: Vec<u32>,
    /// What on the card is not writing, as it was drawn: handle, kind, and its box on the
    /// screen; and the box of the card itself.
    pub card_seen: Vec<(u32, u8, f64, f64, f64, f64)>,
    pub card_box: (f64, f64, f64, f64),
    /// What is painted is on a card: a picture there has no corner to pull at.
    pub on_card: bool,
    /// The pen: its colour (see `Stroke::c`), and what it is - 0 a pen, 1 a marker, 2 a rubber.
    /// The microphone is being recorded.
    pub recording: bool,
    /// The notebook is under lock: what is saved is saved in cipher.
    pub locked: bool,
    /// What the last merge came to, as it was said.
    pub last_merge: String,
    /// A copy for readers, as it was opened (see `keep_read_only`).
    ro_snap: Option<Snap>,
    ro_rev: u32,
    pub more: bool,
    /// The earlier versions on offer: the name of each and what it is called.
    pub versions: Option<Vec<(String, String)>>,
    pub looking: Option<Looking>,
    pub look_label: String,
    pub film: Option<Film>,
    /// The name whoever writes here has given themself: it is written on the sheets they change.
    pub me: String,
    /// The notebook, and the state of it, whose sheets were last looked at for changes.
    pub meta_at: (u32, u32),
    /// Slides are being printed: no tools are drawn. (And where the talk stood, if one was on.)
    pub bare: bool,
    pub print_was: Option<usize>,
    pub pen_c: u8,
    pub nib: u8,
    /// The link the pointer rests on, and since when: after a moment, what it leads to is shown.
    pub hover_link: Option<(String, f64)>,
    /// The link whose note is shown beside the pointer just now.
    pub previewed: Option<String>,
    /// The notes that mention the note in hand: for (which note, which state of the notebook).
    pub mentioned: ((u32, u32), Vec<Target>),
    /// How often a sheet's picture had to be painted (for the tests).
    pub layer_paints: u32,
    /// While a sheet is painted into its picture: from the picture to the screen.
    pub lift: Option<Aff>,
    /// The view is on the move (flying, being turned, zoomed or slid).
    pub moving: bool,
    pub last_view: Option<(usize, Sim, f64, f64, bool)>,
    pub view_t: f64,
    /// A picture was shown that is not as sharp as it could be: paint again once things are still.
    pub soft: bool,
    pub dpr: f64,
    /// Counts the changes of the notebook's style sheet.
    pub css_gen: u32,
    /// How often of those only because a style that moves had moved on.
    pub css_moved: u32,
    /// The style whose type is in force (0: none; see `type_on`).
    pub typed: u32,
    cache: HashMap<(u32, bool), Cached>,
    /// How many layouts are kept before those that are no longer looked at are let go.
    cache_room: usize,
    /// Counts the frames that were drawn.
    pub frame_no: u32,
    pub tool: Tool,
    pub edit: Option<Edit>,
    pub sel: Sel,
    pub drag: Drag,
    pub ptrs: Vec<(i32, f64, f64)>,
    pub gesture: Option<Gesture>,
    pub anim: Option<Anim>,
    pub history: Vec<(usize, Sim, Quat, usize)>,
    /// The die a flight is to land on, where that is not the one that flies (see `back`).
    pub goal: Option<usize>,
    pub undo: Vec<Snap>,
    pub redo: Vec<Snap>,
    cp_key: u64,
    cp_time: f64,
    pub ui: Vec<Btn>,
    pub threads: Vec<Thread>,
    /// The dice drawn in the last frame and where.
    pub frames: Vec<(usize, Sim)>,
    pub prompt: Option<Prompt>,
    pub connect: Option<Connect>,
    pub toast: Option<(String, f64)>,
    pub flash: Option<(Target, f64)>,
    pub hover: (f64, f64),
    pub clip: Option<Clip>,
    /// The button a press began on. (Between press and lift the buttons are drawn anew,
    /// and one that comes and goes with the pointer moves the others in their list.)
    pub pressed: Option<BtnId>,
    /// A step down a column of dice, or up, that is still to be seen: the die that was
    /// left, where it stood in the window, when, and whether the step went down.
    pub stepping: Option<(usize, Sim, f64, bool)>,
    /// Of the columns of dice the view has been in, by their topmost die: the die it was
    /// on last. (Out of a column and in again is in again where it was.)
    pub stood: HashMap<usize, usize>,
    /// The list of levels is open.
    pub levels: bool,
    /// The overview as a tree; and the menu of a die or a sheet, while it is open (see `tree.rs`).
    pub tree: crate::tree::Tree,
    pub menu: Option<crate::tree::Menu>,
    /// The link whose thread the pointer is on.
    pub hot: Option<usize>,
    /// The pen beside a note that the pointer is on: die, side, note.
    pub pen_hot: Option<(usize, usize, u32)>,
    /// The last click into the words of a note: the note, where, when, and the how-manieth
    /// in a row it was - a second one takes the word, a third the whole note.
    pub clicks: (u32, f64, f64, f64, u8),
    /// What is offered for the link that is being written; the link it is offered for
    /// since something was typed there (a caret that only passes through a link is
    /// offered nothing); and the one for which Esc has said: no.
    pub suggest: Option<Suggest>,
    pub suggest_live: Option<(u32, usize)>,
    pub suggest_off: Option<(u32, usize)>,
    /// The language spoken: an index into `i18n::LANGS`.
    pub lang: usize,
    /// Is the list of languages open? And that of the tools to write with, in a window that has no room for
    /// the tools in words (`compact`)? And of the groups under the three dots the one that is.
    pub lang_menu: bool,
    pub tools: bool,
    pub compact: bool,
    pub more_in: Option<crate::menus::Group>,
    /// The card that tells how a notebook works; and the button the pointer rests on, since when.
    pub helping: Option<crate::help::Helping>,
    pub rest_on: Option<(BtnId, f64)>,
    /// What that button is said to do, as long as it is shown.
    pub telling: &'static str,
    /// The name that stands beside a sign just now, while a finger rests on it or the pointer is over it.
    pub named: String,
    /// While painting: may live frames (pages, PDFs) be laid onto the paper, and
    /// is a film or a sound running, so that the next picture is wanted soon?
    pub frames_ok: bool,
    pub playing: bool,
    /// The style sheet written in the notebook's own notes (their fenced `css`
    /// blocks), the state of the notebook it was read from, and what it makes of
    /// each note: a handle of the host's, 0 for a note it leaves alone.
    /// The die the view rests on. The die that lies in the middle of each of its
    /// sheets is shut while the view rests: it is not drawn, a click there meets the
    /// sheet, and looking closer - however close - stays on the sheet. What is
    /// written and drawn there is the sheet's own.
    pub here: usize,
    /// On the way from one die to another - with Ctrl and the wheel, with two fingers,
    /// in a flight: the dice in the middle of the sheets are open, they show under what
    /// is written over them, and which die the view is on is a matter of size again
    /// (see `die_in_view`). It ends when the view has come to rest (see `dive_check`).
    pub diving: bool,
    /// ... on a die that a flight has landed on: `here` is that one already.
    pub landed: bool,
    /// How much of the dice in the middle shows, 0 to 1 - they come and go softly -
    /// and when that was last reckoned.
    pub dive: f64,
    pub dive_at: f64,
    pub css: String,
    pub css_epoch: u32,
    pub styles: std::collections::HashMap<(usize, usize, u32), u32>,
    /// The type of each style that has one (see `face_of`); asked anew when styles change.
    pub faces: std::collections::HashMap<u32, Face>,
    /// Is the overview of all dice open, and how far is it scrolled?
    pub map: bool,
    pub map_scroll: f64,
    /// It slides on by itself when a finger lets go of it on the way: how fast (px a ms), and since when.
    pub map_glide: Option<(f64, f64)>,
    /// The overview in space (see `space.rs`), while it is open.
    pub space: Option<Box<crate::space::Space>>,
    /// A sheet of the room was clicked a second time: it is opened once the room is put back.
    pub pending_enter: Option<(usize, usize)>,
    /// How far long notes are wound on (die, sheet, note: a height in the note's layout).
    pub scrolls: HashMap<(usize, usize, u32), f64>,
    /// While a long note is painted: the heights of its layout that show.
    pub clip_y: (f64, f64),
    /// The note whose backlinks are laid out to choose from (its mark was clicked).
    pub backs: Option<Target>,
    /// The notes of one name, laid out to choose from (a link to that name was followed).
    pub several: Option<Several>,
    /// When the view last zoomed: a moment later it settles on its sheet.
    pub settle: f64,
    /// The hand is a finger: the buttons are larger, and none of them names a key.
    pub fingers: bool,
    /// … on Android: there a tap writes only in a note that is chosen (or from its pen), a finger held on
    /// free paper begins a note, and the note being written in is the device's own text field, laid over
    /// the note (see `FieldAt`).
    pub android: bool,
    /// The caret is to be brought into view once the view has come to rest (see `caret_into_view`).
    pub caret_owed: bool,
    /// The whole screen: 0 the page cannot have it, 1 it can, 2 it has it.
    pub whole: u8,
    /// How much of the foot of the window lies under a keyboard on the screen, and how
    /// far the view has been raised so that the line being written shows above it.
    pub cover: f64,
    pub raise: f64,
    /// How large notes are written in this notebook as a rule (see `usual_size`), as it was
    /// when the sheets last took their shape.
    pub usual: f64,
    /// Where the caret was painted, in the frame being drawn.
    pub caret_y: Option<f64>,
    /// Where the page's text field lies over the note being written in (see `FieldAt`): in the
    /// frame being drawn once that has come to the note, until then in the one before; and
    /// whether this frame has laid it yet.
    pub field_now: Option<FieldAt>,
    pub field_laid: bool,
    /// What the page measured of that field (see `FieldShape`).
    pub field_shape: Option<FieldShape>,
    /// The layout of the note being written in, as high as the field's writing (see `layout_for`):
    /// the layout it was made from, and how high.
    pub field_lay: Option<(Rc<Layout>, f64, Rc<Layout>)>,
    /// When the pointer went down.
    pub down_at: f64,
    /// When the hand did what is being dealt with, if that was said (see `pointer` in lib.rs);
    /// when it did what was dealt with last; and when and where it went down.
    pub felt: Option<f64>,
    pub hand_t: f64,
    pub down_t: f64,
    pub down_xy: (f64, f64),
    /// How high the buttons at the foot of the window stand.
    pub bar_h: f64,
    /// Where the list of what links to the thing in hand was drawn, and where that thing is: both as boxes on the screen.
    pub back_at: Option<[f64; 8]>,
    /// Where the field that is being typed in was drawn: its box, where its words begin and end, and whether they read from the right.
    pub prompt_at: Option<([f64; 4], f64, f64, bool)>,
    /// The other notebooks of the folder, as the launcher or the app has told of them.
    pub library: Library,
    /// Can the browser hand a file to another app? Then there is a button for it.
    pub can_share: bool,
    /// The blocks of program the notebook carries, as the page was last told (see `sync_code`).
    code: String,
    code_epoch: u32,
    /// What its plugins have put among the buttons, and how many blocks wait for leave to run.
    pub commands: Vec<String>,
    pub modules_waiting: u32,
    /// The blocks that wait for leave - the note of each, and whether it is a module or a
    /// plugin - and whether the list of them is open.
    pub waiting: Vec<(u32, String)>,
    pub leave_list: bool,
    /// The die that is rolled for a note: how it lies, and where it has landed of late.
    pub rng: u64,
    pub rolled: Vec<String>,
    /// Is Ctrl held down? As long as it is, nothing settles: the hand is still at work.
    pub ctrl_held: bool,
    /// A die that was turned by hand and has yet to come to rest.
    pub loose: Option<usize>,
    /// Something was changed or looked at differently since loading.
    pub touched: bool,
    pub saved_rev: u32,
    pub stamp: String,
    pub caret_t: f64,
}

impl App {
    pub fn new(w: f64, h: f64) -> App {
        App {
            w,
            h,
            now: 0.0,
            store: Store::new(),
            index: Index::default(),
            base: 0,
            cam: Sim::I,
            meas: Meas::default(),
            layers: HashMap::new(),
            next_layer: 0,
            layers_on: true,
            talk: None,
            today_t: -1e12,
            arrows_at: 0,
            review: None,
            recording: false,
            locked: false,
            last_merge: String::new(),
            ro_snap: None,
            ro_rev: 0,
            more: false,
            versions: None,
            looking: None,
            look_label: String::new(),
            film: None,
            me: String::new(),
            meta_at: (0, 0),
            bare: false,
            print_was: None,
            pen_c: 0,
            nib: 0,
            hover_link: None,
            previewed: None,
            mentioned: ((0, 0), Vec::new()),
            layer_paints: 0,
            lift: None,
            moving: false,
            last_view: None,
            view_t: 0.0,
            soft: false,
            dpr: 1.0,
            css_gen: 0,
            css_moved: 0,
            typed: 0,
            cache: HashMap::new(),
            cache_room: 4000,
            frame_no: 0,
            tool: Tool::Write,
            edit: None,
            sel: Sel::default(),
            drag: Drag::None,
            ptrs: Vec::new(),
            gesture: None,
            anim: None,
            history: Vec::new(),
            goal: None,
            undo: Vec::new(),
            scans: Scans::new(),
            facts: RefCell::new(Default::default()),
            redo: Vec::new(),
            cp_key: 0,
            cp_time: 0.0,
            ui: Vec::new(),
            tag_styles: HashMap::new(),
            tags_styled: false,
            els_styled: false,
            els_room: false,
            css_rev: 0,
            rooms_cache: HashMap::new(),
            note_keys: HashMap::new(),
            dom_cache: HashMap::new(),
            paint_els: Rc::new(Vec::new()),
            card_said: String::new(),
            card_media: Vec::new(),
            card_seen: Vec::new(),
            card_box: (0.0, 0.0, 0.0, 0.0),
            on_card: false,
            threads: Vec::new(),
            frames: Vec::new(),
            prompt: None,
            connect: None,
            toast: None,
            flash: None,
            hover: (-1.0, -1.0),
            clip: None,
            pressed: None,
            stepping: None,
            stood: HashMap::new(),
            levels: false,
            tree: Default::default(),
            menu: None,
            hot: None,
            pen_hot: None,
            clicks: (0, 0.0, 0.0, 0.0, 0),
            suggest: None,
            suggest_live: None,
            suggest_off: None,
            lang: 0,
            lang_menu: false,
            tools: false,
            compact: false,
            more_in: None,
            helping: None,
            rest_on: None,
            telling: "",
            named: String::new(),
            frames_ok: false,
            here: 0,
            diving: false,
            landed: false,
            dive: 0.0,
            dive_at: 0.0,
            css: String::new(),
            css_epoch: u32::MAX,
            styles: std::collections::HashMap::new(),
            faces: std::collections::HashMap::new(),
            playing: false,
            map: false,
            map_scroll: 0.0,
            map_glide: None,
            space: None,
            pending_enter: None,
            scrolls: HashMap::new(),
            clip_y: (f64::NEG_INFINITY, f64::INFINITY),
            backs: None,
            several: None,
            settle: 0.0,
            fingers: false,
            android: false,
            caret_owed: false,
            whole: 0,
            can_share: false,
            code: String::new(),
            code_epoch: u32::MAX,
            commands: Vec::new(),
            modules_waiting: 0,
            waiting: Vec::new(),
            leave_list: false,
            rng: 0,
            rolled: Vec::new(),
            cover: 0.0,
            raise: 0.0,
            usual: USUAL,
            caret_y: None,
            field_now: None,
            field_laid: false,
            field_shape: None,
            field_lay: None,
            down_at: 0.0,
            felt: None,
            hand_t: 0.0,
            down_t: 0.0,
            down_xy: (0.0, 0.0),
            bar_h: 0.0,
            back_at: None,
            prompt_at: None,
            library: Library::default(),
            ctrl_held: false,
            loose: None,
            touched: false,
            saved_rev: 0,
            stamp: String::new(),
            caret_t: 0.0,
        }
    }

    /// What the interface says, in the language spoken.
    pub fn t(&self) -> &'static Ui {
        &LANGS[self.lang].ui
    }
    pub fn language(&self) -> &'static Lang {
        LANGS[self.lang]
    }
    /// Does the interface read from right to left?
    pub fn rtl(&self) -> bool {
        LANGS[self.lang].rtl
    }

    /// Which language to speak: an explicit wish in the address of the page counts
    /// most, then what the notebook was told, then what the browser prefers.
    fn choose_lang(&mut self) {
        let wishes = host::lang();
        let (explicit, browser) = wishes.split_once('\n').unwrap_or(("", &wishes));
        let all = format!("{},{},{}", explicit, self.store.lang, browser);
        self.lang = i18n::pick(&all);
        self.tell_locale();
    }

    fn tell_locale(&self) {
        let l = self.language();
        host::locale(l.code, l.rtl, l.ui.aria, l.ui.file_kind);
        // (the page speaks the language now: how it writes numbers is how they are written and read)
        crate::query::set_numbers(crate::query::numbers_from(&host::numbers()));
        crate::query::set_words(l.ui.created, l.ui.modified);
    }

    /// Speak another language from now on. A notebook that still holds nothing but
    /// its first notes gets them anew in that language; one that has been written
    /// in keeps its notes and only remembers the choice.
    pub fn set_lang(&mut self, i: usize) {
        // (first notes that are out of sight are still the first notes: they too are told anew)
        let plain = self.store.plain;
        let rev = self.store.rev;
        if plain {
            self.store.show();
        }
        self.set_lang_shown(i);
        if plain {
            self.hide_now();
            if self.store.rev == rev {
                self.cache.clear();
                self.index = Index::build_with(&self.store, &mut self.scans);
            }
        }
        // (first notes told anew in another language are nobody's change)
        self.store.settle();
    }

    /// What is known of a sheet, in words: a line for when it was begun, one for when
    /// it was last changed - each with the name of who did it, if that was said.
    pub fn meta_lines(&self, d: usize, f: usize) -> Vec<String> {
        let (u, m) = (self.t(), &self.store.dice[d].faces[f].meta);
        let mut out = Vec::new();
        for (word, at, who) in [(u.created, m.created, &m.creator), (u.modified, m.modified, &m.modifier)] {
            if at > 0.0 {
                let when = host::when(at);
                let when = if when.is_empty() { crate::query::day_name(host::local_day(at)) } else { when };
                out.push(if who.is_empty() { format!("{word} {when}") } else { format!("{word} {when} · {who}") });
            }
        }
        out
    }

    /// Write on the sheets that have changed who changed them, and when (see
    /// `Store::stamp`): asked once for every picture drawn.
    pub fn meta_check(&mut self) {
        let at = (self.store.born, self.store.epoch);
        if at == self.meta_at {
            return;
        }
        if at.0 != self.meta_at.0 || self.looking.is_some() || self.store.ro {
            // (a notebook just opened, an earlier one looked at, a copy for reading: nobody has changed a thing)
            self.store.settle();
        } else {
            self.store.stamp(host::now(), &self.me);
        }
        self.meta_at = (self.store.born, self.store.epoch);
    }

    /// The numbers of the notes, and of the lines of ink, that a notebook begins with -
    /// in whatever language: what is the notebook's own account of itself.
    pub fn first_keys(&self) -> (std::collections::HashSet<u64>, std::collections::HashSet<u64>) {
        let (mut notes, mut ink) = (crate::seed::EARLIER.iter().copied().collect::<std::collections::HashSet<u64>>(), std::collections::HashSet::new());
        for l in LANGS.iter() {
            let mut s = Store::new();
            s.sources = self.store.sources.clone();
            crate::seed::plant(&mut s, l);
            for f in s.dice.iter().flat_map(|d| d.faces.iter()) {
                notes.extend(f.blocks.iter().map(|b| text_key(&b.text)));
                ink.extend(f.strokes.iter().filter(|st| st.a == 0).map(|st| st.key()));
            }
        }
        // (and its source, in the lines an earlier version showed it in)
        notes.extend(self.store.all_blocks().filter(|b| crate::seed::shows_source(&b.text, &self.store.sources)).map(|b| text_key(&b.text)));
        (notes, ink)
    }

    /// Put how the notebook works out of sight (see `Store::hide`). How many notes went.
    pub fn hide_now(&mut self) -> usize {
        let (notes, ink) = self.first_keys();
        self.store.hide(&notes, &ink)
    }

    fn set_lang_shown(&mut self, i: usize) {
        self.lang_menu = false;
        if i >= LANGS.len() {
            return;
        }
        // (first notes in one language under an interface in another - a draft opened
        // with another language asked for - are put right by choosing again)
        let first = self.first_notes_in();
        if i == self.lang && first.is_none_or(|l| l == i) {
            return;
        }
        self.lang = i;
        self.touched = true;
        if first.is_some() {
            let rev = self.store.rev + 1;
            let epoch = fresh();
            let sources = std::mem::take(&mut self.store.sources);
            let book = std::mem::take(&mut self.store.book);
            let beside = std::mem::take(&mut self.store.beside);
            self.store = Store::new();
            self.store.sources = sources;
            self.store.book = book;
            self.store.beside = beside;
            crate::seed::plant(&mut self.store, &LANGS[i]);
            self.store.rev = rev;
            self.store.epoch = epoch;
            self.undo.clear();
            self.redo.clear();
            self.history.clear();
            self.edit = None;
            self.sel = Sel::default();
            self.anim = None;
            self.default_cam();
        } else {
            self.store.touch();
        }
        self.store.lang = LANGS[i].code.to_string();
        self.cache.clear();
        self.index = Index::build_with(&self.store, &mut self.scans);
        self.tell_locale();
        self.normalize();
        host::frame();
    }

    /// Does the notebook hold nothing but its first notes - in whatever language they
    /// were planted? Also true of one that came back from a draft or a saved file,
    /// or whose changes were all taken back.
    /// If so: the language they are in.
    fn first_notes_in(&self) -> Option<usize> {
        // (a copy for readers keeps its notes whatever language its reader speaks)
        if self.store.ro {
            return None;
        }
        // (the language it speaks is the likeliest; then the others)
        let likely = LANGS.iter().position(|l| l.code == self.store.lang).unwrap_or(self.lang);
        let rest = (0..LANGS.len()).filter(|&i| i != likely);
        std::iter::once(likely).chain(rest).find(|&i| {
            let mut s = Store::new();
            s.sources = self.store.sources.clone();
            crate::seed::plant(&mut s, &LANGS[i]);
            s.same_notes(&self.store)
        })
    }

    /// One unit of paper, in pixels, when a sheet fills the window: the shorter side of
    /// the window - or less, where the sheet has to be larger to hold what is written.
    pub fn min_side(&self) -> f64 {
        let (a, b) = shape();
        (self.w.max(50.0) / a).min(self.h.max(50.0) / b)
    }

    /// A narrow window: a phone, upright or on its side - or a window made as small.
    /// A whole sheet is small print there, and is read through the magnifying glass.
    pub fn narrow(&self) -> bool {
        self.w.min(self.h) < NARROW
    }

    /// How far from the middle of a sheet anything is written, to the side and up or
    /// down: every note from where it begins to where its writing ends (and a line of
    /// it at least), every line of ink.
    fn reach(&mut self) -> (f64, f64) {
        let (mut ax, mut by) = (0.0f64, 0.0f64);
        let rtl = self.rtl();
        for d in 0..self.store.dice.len() {
            for f in 0..6 {
                for bi in 0..self.store.dice[d].faces[f].blocks.len() {
                    let lay = self.layout_for(d, f, bi, false);
                    let bl = &self.store.dice[d].faces[f].blocks[bi];
                    let wide = lay.w.max(EM) * bl.size / EM;
                    let wide = if rtl { wide.max(bl.w) } else { wide };
                    ax = ax.max(0.5 - bl.x).max(bl.x + wide - 0.5);
                    by = by.max(0.5 - bl.y).max(bl.y + bl.size * 0.75 - 0.5);
                }
                for st in &self.store.dice[d].faces[f].strokes {
                    let bb = st.bbox();
                    ax = ax.max(0.5 - bb.0).max(bb.2 - 0.5);
                    by = by.max(0.5 - bb.1).max(bb.3 - 0.5);
                }
            }
        }
        (ax, by)
    }

    /// The shape sheets have in this window, in paper units: how wide and how tall.
    ///
    /// A sheet has the shape of the window, its shorter side one unit - and is as many
    /// times larger as it takes for everything written to lie on it (a notebook written
    /// in this window, or one of its shape, needs no more).
    ///
    /// A narrow window is no measure for a sheet: the paper it would add - above and
    /// below, on a phone held upright - would be paper that a desk has not got, and
    /// what was written on it would make everything smaller there. Its sheet is the
    /// unit square, and beyond it only as far as something is written.
    pub fn shape_needed(&mut self) -> (f64, f64) {
        let (ax, by) = self.reach();
        // (a hair over the edge is no reason to make everything smaller)
        let more = |n: f64| if n.is_finite() && n > 1.03 { n.min(12.0) } else { 1.0 };
        let (nx, ny) = (2.0 * ax + 0.012, 2.0 * by + 0.012);
        if self.narrow() {
            return (more(nx), more(ny));
        }
        let (w, h) = (self.w.max(50.0), self.h.max(50.0));
        let m = w.min(h);
        let room = more((nx * m / w).max(ny * m / h));
        (w / m * room, h / m * room)
    }

    /// Sheets get the shape `to`. (The die in the middle of a sheet stays as large on
    /// the paper as it was: see `geom::child_k`.)
    fn shape_to(&self, to: (f64, f64)) {
        set_shape(to.0, to.1);
        set_room(to.0.min(to.1));
    }

    /// Give the sheets the room they need. The view keeps what it shows.
    /// (`more_only`: in the middle of work, sheets grow but do not shrink.)
    pub fn make_room(&mut self, more_only: bool) -> bool {
        self.usual = self.usual_size().unwrap_or(USUAL);
        let mut need = self.shape_needed();
        let was = shape();
        if more_only {
            need = (need.0.max(was.0), need.1.max(was.1));
        }
        if (need.0 - was.0).abs() < 1e-6 && (need.1 - was.1).abs() < 1e-6 {
            return false;
        }
        let old = self.min_side();
        self.shape_to(need);
        self.rescale(old);
        true
    }

    /// The sheets have got another size in the window (a whole one was `old` pixels to a
    /// unit of paper): the view goes along with them. Not where a narrow window shows a
    /// part of a sheet to be read - there the paper stays as large as it is.
    pub fn rescale(&mut self, old: f64) {
        if self.narrow() && self.cam.k > old * 1.0005 {
            return;
        }
        let k = self.min_side() / old;
        self.cam.k *= k;
        self.cam.t = self.cam.t * k;
    }

    /// The window has (or has got) a size: sheets take the shape they have in it.
    pub fn reshape(&mut self) {
        let need = self.shape_needed();
        self.shape_to(need);
        self.usual = self.usual_size().unwrap_or(USUAL);
    }

    /// The opening view: the first sheet of the first die, fitting the window.
    pub fn default_cam(&mut self) {
        self.base = self.store.dice.iter().position(|d| d.parent.is_none()).unwrap_or(0);
        self.cam = self.rest(self.fit_frame(0, 0).m);
        (self.here, self.diving, self.landed) = (self.base, false, false);
    }

    // ------------------------------------------------------------ sheets that fit the window

    /// How large a die is drawn when one of its sheets fills the window.
    pub fn fit_k(&self) -> f64 {
        self.min_side()
    }

    /// How large a die is drawn when one of its sheets just covers the window: none of
    /// the window is left bare. (In a window that is not narrow a sheet has the shape of
    /// the window, and that is when it is seen whole.)
    pub fn cover_k(&self) -> f64 {
        let (a, b) = shape();
        (self.w.max(50.0) / a).max(self.h.max(50.0) / b)
    }

    /// How large a die is drawn when it has come to rest to be read. At a desk that is
    /// the whole sheet. A narrow window would show a sheet from a desk as small print
    /// that way: there the sheet fills the window, with letters as large as they are
    /// read at, and the window shows a part of it - the rest is slid to.
    pub fn rest_k(&self) -> f64 {
        if !self.narrow() {
            return self.fit_k();
        }
        self.cover_k().max(READ_PX / self.usual.max(1e-6)).min(MAX_K)
    }

    /// The size a die is nearest to when it is the one we are on: in a narrow window
    /// between the whole sheet and the sheet as it is read.
    fn home_k(&self) -> f64 {
        (self.fit_k() * self.rest_k()).sqrt()
    }

    /// The view a die comes to rest in to be read, turned as `m` says: the whole sheet -
    /// or, in a narrow window, the corner of it where reading begins.
    pub fn rest(&self, m: M3) -> Sim {
        if !self.narrow() {
            return Sim { m, k: self.fit_k(), t: v3(0.0, 0.0, 0.0) };
        }
        let k = self.rest_k();
        let (rx, ry, _) = self.slack(k);
        Sim { m, k, t: v3(if self.rtl() { -rx } else { rx }, -ry, 0.0) }
    }

    /// Where a die that is seen as `fr` says settles when the sheets have changed their
    /// shape: on the whole sheet - or, in a narrow window, where it is, if it is closer
    /// than that already (kept on the sheet, which fills the window); `fresh`, a notebook
    /// that has just been opened is shown where reading begins.
    fn settled(&self, fr: &Sim, fresh: bool) -> Sim {
        let m = square(&fr.m);
        let whole = Sim { m, k: self.fit_k(), t: v3(0.0, 0.0, 0.0) };
        if !self.narrow() {
            return whole;
        }
        let turned = Quat::from_m3(&fr.m).angle_to(&Quat::from_m3(&m)) > 1e-4;
        if !turned && fr.k > whole.k * 1.0005 {
            let k = fr.k.max(self.cover_k());
            let (rx, ry, up) = self.slack(k);
            let t = fr.t * (k / fr.k);
            return Sim { m, k, t: v3(t.x.clamp(-rx, rx), t.y.clamp(-ry, up), 0.0) };
        }
        if fresh || turned {
            self.rest(m)
        } else {
            whole
        }
    }

    /// A die is shown stretched, so that its sheets have their shape: how much wider
    /// and how much taller than the cube it is. (In a window that is not narrow that
    /// is the shape of the window, and a sheet seen whole fills it.)
    pub fn stretch(&self) -> (f64, f64) {
        shape()
    }

    /// The view in which sheet `f` of a die fills the window, upright. (`turns`
    /// quarter turns away from upright is only ever a station on the way.)
    pub fn fit_frame(&self, f: usize, turns: i32) -> Sim {
        let m = M3::rot(v3(0.0, 0.0, 1.0), turns as f64 * std::f64::consts::FRAC_PI_2).mul(&face_basis(f).t());
        Sim { m, k: self.fit_k(), t: v3(0.0, 0.0, 0.0) }
    }

    /// The view in which sheet `f` of die `d` fills the window: the die as it lies
    /// now, turned by one square turn. (In a narrow window: as it is read, see `rest`.)
    pub fn show(&self, d: usize, f: usize) -> Sim {
        self.rest(toward(&self.frame_of(d).m, f))
    }

    /// The sheet of a die that faces us most, how many quarter turns it is from
    /// upright, and how far (as an angle) the die is from lying square.
    pub fn facing(m: &M3) -> (usize, i32, f64) {
        let mut f = 0;
        for i in 1..6 {
            if m.mul_v(FN[i]).z > m.mul_v(FN[f]).z {
                f = i;
            }
        }
        let q = Quat::from_m3(m);
        let mut best = (0, f64::INFINITY);
        for turns in 0..4 {
            let sq = M3::rot(v3(0.0, 0.0, 1.0), turns as f64 * std::f64::consts::FRAC_PI_2).mul(&face_basis(f).t());
            let a = q.angle_to(&Quat::from_m3(&sq));
            if a < best.1 {
                best = (turns, a);
            }
        }
        (f, best.0, best.1)
    }

    /// The die we are on: of the dice under the middle of the window, the one whose
    /// sheets are nearest to the size of the window. A die that nobody has touched
    /// yet comes into being when it is the one.
    ///
    /// That is how it is told on the way from one die to another. A view that rests
    /// is on the die it came to rest on (`here`), however close it looks at a sheet.
    pub fn die_in_view(&mut self) -> usize {
        if !self.diving && self.here < self.store.dice.len() {
            return self.here;
        }
        self.die_by_size()
    }

    fn die_by_size(&mut self) -> usize {
        let fit = self.home_k();
        let off = |k: f64| (k / fit).ln().abs();
        let p = self.pick(self.w / 2.0, self.h / 2.0);
        let mut best = (self.base, off(self.cam.k));
        let mut d = p.real;
        for _ in 0..64 {
            let o = off(self.frame_of(d).k);
            if o < best.1 {
                best = (d, o);
            }
            match self.store.dice[d].parent {
                Some((q, _)) => d = q,
                None => break,
            }
        }
        // further in: dice that exist only as a promise
        let mut fr = p.fr;
        let mut steps = 0;
        for i in (0..p.virt.len()).rev() {
            // (p.fr is the frame of the innermost one; walk outwards from it)
            let o = off(fr.k);
            if o < best.1 - 1e-9 {
                best = (usize::MAX, o);
                steps = i + 1;
            }
            fr.k /= child_k();
        }
        if best.0 == usize::MAX {
            let mut d = p.real;
            for &slot in &p.virt[..steps] {
                d = self.store.ensure_child(d, slot);
            }
            return d;
        }
        best.0
    }

    /// Is `c` the die the view rests on, or one that it lies in?
    pub fn leads_here(&self, c: usize) -> bool {
        self.leads(self.here, c)
    }

    /// Does the way out of the die `d` lead through the die `c` (or is it that one)?
    pub fn leads(&self, d: usize, c: usize) -> bool {
        let mut d = d;
        for _ in 0..=64 {
            if d == c {
                return true;
            }
            match self.store.dice.get(d).and_then(|x| x.parent) {
                Some((p, _)) => d = p,
                None => return false,
            }
        }
        false
    }

    /// Is there a way into the die in the middle of a sheet just now - into `kid`, or
    /// (None) into one that nobody has touched yet? There is on the way from one die to
    /// another, and into the dice the view lies in.
    pub fn way_in(&self, kid: Option<usize>) -> bool {
        self.diving || kid.is_some_and(|c| self.leads_here(c))
    }

    /// The way from one die to another begins: the dice in the middle of the sheets open.
    pub fn dive_on(&mut self) {
        self.diving = true;
        self.landed = false;
        host::frame();
    }

    /// Which die the view is on, told by its size: for a view that was set, not flown to.
    pub fn find_here(&mut self) {
        self.diving = true;
        self.normalize();
        self.here = self.die_by_size();
        (self.diving, self.landed) = (false, false);
        self.hang_here();
    }

    /// The view hangs on the die it rests on (see where a flight lands, in `step_anim`).
    fn hang_here(&mut self) {
        let h = self.here;
        if h < self.store.dice.len() && h != self.base {
            let fr = self.frame_of(h);
            (self.base, self.cam) = (h, fr);
            self.cam.t.z = 0.0;
        }
    }

    /// The view has come to rest - the hand has let go, nothing flies: the die it is on
    /// is the one it stays on, and the dice in the middle of its sheets shut.
    pub fn dive_check(&mut self) {
        if !self.diving || self.anim.is_some() || self.gesture.is_some() || self.ctrl_held || self.settle != 0.0 || !matches!(self.drag, Drag::None) {
            return;
        }
        if !self.landed {
            self.here = self.die_by_size();
        }
        (self.diving, self.landed) = (false, false);
        self.hang_here();
        host::frame();
    }

    /// How large the die is that lies in the middle of the sheet in front, on the die
    /// the view rests on: 1 when it would fill the window. 0 while the middle of the
    /// sheet is not in the window, or the die is one that is kept out of sight.
    pub fn child_size(&mut self) -> f64 {
        let d = self.die_in_view();
        let fr = self.frame_of(d);
        let f = Self::facing(&fr.m).0;
        if self.store.kid(d, slot_of(f, 0)).is_some_and(|c| self.store.closed(c)) {
            return 0.0;
        }
        // (the middle of the sheet, where the die lies, is in the window: fingers do not find the very middle
        // of a window, and need not - the die they have brought close is the one they see)
        let (mx, my) = self.face_aff(&fr, f).apply(0.5, 0.5);
        if mx < 0.0 || mx > self.w || my < 0.0 || my > self.h {
            return 0.0;
        }
        child_k() * fr.k / self.fit_k().max(1e-9)
    }

    /// The dice in the middle of the sheets come into sight and go out of it softly:
    /// how much of them shows now. On the way from one die to another, all of them;
    /// under two fingers that bring the middle of a sheet very close, the one there -
    /// it can be gone into (see `up`); and nothing of them while the view rests.
    pub fn dive_step(&mut self) {
        let want = if self.diving {
            1.0
        } else if self.gesture.as_ref().is_some_and(|g| g.mode == 1) {
            // (it is all there when it is large enough to be gone into: what the fingers see is what they get)
            smooth(self.child_size(), 0.26, INTO)
        } else {
            0.0
        };
        let dt = (self.now - self.dive_at).clamp(0.0, 34.0);
        self.dive_at = self.now;
        if (want - self.dive).abs() <= dt / DIVE_MS {
            self.dive = want;
        } else {
            self.dive += (want - self.dive).signum() * dt / DIVE_MS;
            host::frame();
        }
    }

    /// Let a die settle: the sheet that faces us most turns square to the window.
    /// If the die is about as large as the window (within `band`, as factors of
    /// the fitting size), the sheet also moves to fit the window exactly. Deeper
    /// in or further out, only the turn is taken.
    pub fn snap(&mut self, die: usize, band: (f64, f64)) {
        if die >= self.store.dice.len() {
            return;
        }
        let fr = self.frame_of(die);
        // a die comes to rest squarely (its sheets see to it themselves that they are upright)
        let fit = Sim { m: square(&fr.m), k: self.fit_k(), t: v3(0.0, 0.0, 0.0) };
        let f = Self::facing(&fit.m).0;
        let off = Quat::from_m3(&fr.m).angle_to(&Quat::from_m3(&fit.m));
        let r = fr.k / fit.k;
        // (a narrow window shows a part of a sheet, as close as it is read: a die that is
        // closer than its whole sheet stays as close as it is, and only turns square)
        let narrow = self.narrow();
        // (... and when it arrives on another die - gone into, or come out to - it shows
        // that one's sheet as it is read, whatever size the way there left it at)
        if narrow && die != self.here && band.1.is_infinite() {
            let to = self.rest(fit.m);
            self.fly(die, to, v3(0.0, 0.0, 0.0), None);
            return;
        }
        let band = if narrow { (band.0, band.1.min(1.0005)) } else { band };
        if r >= band.0 && r <= band.1 {
            if off > 1e-4 || (r - 1.0).abs() > 1e-4 || (fr.t - fit.t).len() > 0.3 {
                self.fly(die, fit, v3(0.0, 0.0, 0.0), None);
            }
            return;
        }
        if off <= 1e-4 {
            return;
        }
        if r > band.1 {
            // far in: what is in the middle of the window stays there
            let l = fr.inv().apply(v3(0.0, 0.0, 0.0));
            let p = l + FN[f] * (0.5 - l.dot(FN[f]));
            let at = fr.apply(p);
            let mut to = Sim { m: fit.m, k: fr.k, t: v3(at.x, at.y, 0.0) - fit.m.mul_v(p) * fr.k };
            if narrow {
                let (rx, ry, up) = self.slack(to.k);
                to.t = v3(to.t.x.clamp(-rx, rx), to.t.y.clamp(-ry, up), 0.0);
            }
            self.fly(die, to, p, None);
        } else {
            // a small die turns in its well, around its middle
            self.fly(die, Sim { m: fit.m, k: fr.k, t: fr.t }, v3(0.0, 0.0, 0.0), None);
        }
    }

    /// A moment after zooming has stopped, the die we are on settles too.
    pub fn settle_check(&mut self) {
        if self.settle == 0.0 || self.now < self.settle {
            return;
        }
        if !matches!(self.drag, Drag::None) || self.gesture.is_some() || self.ctrl_held {
            self.settle = self.now + 300.0;
            host::wake(320.0);
            return;
        }
        self.settle = 0.0;
        if self.anim.is_none() {
            self.arrive();
        }
    }

    /// The hand has let go (Ctrl released, fingers lifted): whatever was turned or
    /// zoomed comes to rest. A small die that was spun where it lies settles there;
    /// otherwise the die we are on fills the window.
    pub fn let_go(&mut self) {
        self.settle = 0.0;
        if !matches!(self.drag, Drag::None) || self.gesture.is_some() || self.anim.is_some() {
            return;
        }
        match self.loose.take() {
            Some(d) if d < self.store.dice.len() && self.frame_of(d).k < 0.29 * self.fit_k() => self.snap(d, (0.29, 3.5)),
            _ => self.arrive(),
        }
        host::frame();
    }

    /// Come to rest on the die that is nearest in size: one of its sheets fills the window.
    pub fn arrive(&mut self) {
        let d = self.die_in_view();
        self.snap(d, (0.0, f64::INFINITY));
    }

    /// The same without a flight: for a window that has changed its shape.
    pub fn arrive_now(&mut self) {
        self.arrive_at_once(false);
    }

    /// ... and for a notebook that has just been opened.
    pub fn arrive_fresh(&mut self) {
        self.arrive_at_once(true);
    }

    fn arrive_at_once(&mut self, fresh: bool) {
        self.anim = None;
        let d = self.die_in_view();
        let fit = self.settled(&self.frame_of(d), fresh);
        self.fly(d, fit, v3(0.0, 0.0, 0.0), None);
        if let Some(a) = &mut self.anim {
            a.dur = 1.0;
            a.t0 = self.now - 2.0;
        }
        self.step_anim();
    }

    /// The flight that is under way is over at once: the view is where it was going.
    pub fn land(&mut self) {
        if let Some(a) = &mut self.anim {
            a.dur = 1.0;
            a.t0 = self.now - 2.0;
        }
        self.step_anim();
    }

    /// Take a notebook from JSON. An empty or broken one becomes a fresh, seeded notebook.
    pub fn load(&mut self, text: &str) {
        self.me = host::me();
        crate::query::set_me(&self.me);
        let sources = std::mem::take(&mut self.store.sources);
        let parsed = crate::json::parse(text);
        let loaded = parsed.as_ref().and_then(Store::from_json);
        match loaded {
            Some((store, cam)) => {
                self.store = store;
                self.store.sources = sources;
                // (made by a program, and told to keep how it works out of sight: now it does)
                if self.store.plain && self.store.aside_count() == 0 {
                    self.hide_now();
                }
                self.cache.clear();
                self.make_room(false);
                self.stamp = parsed.as_ref().map(|j| j.get("stamp").str().to_string()).unwrap_or_default();
                match cam {
                    Some(c) => {
                        let m = self.min_side();
                        self.base = c.base;
                        self.cam = Sim { m: c.q.m3(), k: c.k * m, t: v3(c.tx * m, c.ty * m, 0.0) };
                        // (which die that is: the one it was saved on, while that is seen close -
                        // a magnifying glass on the middle of a sheet is not a way into the die
                        // there - and else the one its size tells)
                        if c.base < self.store.dice.len() && self.cam.k >= self.home_k() * 0.999 {
                            (self.here, self.diving, self.landed) = (self.base, false, false);
                        } else {
                            self.find_here();
                        }
                    }
                    None => self.default_cam(),
                }
                self.normalize();
                self.arrive_fresh();
            }
            None => {
                self.store = Store::new();
                self.store.sources = sources;
                self.choose_lang();
                crate::seed::plant(&mut self.store, &LANGS[self.lang]);
                // (a notebook that was made to begin without its account of itself)
                if parsed.as_ref().is_some_and(|j| j.get("plain").num() != 0.0) {
                    self.hide_now();
                }
                self.store.rev = 0;
                self.stamp = String::new();
                self.cache.clear();
                self.make_room(false);
                self.default_cam();
            }
        }
        if self.store.book.is_empty() {
            if let Some(j) = parsed.as_ref() {
                self.store.book = book_of(j);
            }
        }
        if self.store.beside.is_empty() {
            if let Some(j) = parsed.as_ref() {
                self.store.beside = beside_of(j);
            }
        }
        self.choose_lang();
        self.saved_rev = self.store.rev;
        self.touched = false;
        self.ro_snap = None;
        self.cache.clear();
        self.undo.clear();
        self.redo.clear();
        self.edit = None;
        self.sel = Sel::default();
        self.history.clear();
        self.anim = None;
        self.store.epoch = fresh();
        self.sync_index();
        self.normalize();
    }

    pub fn cam_state(&self) -> CamState {
        let m = self.min_side();
        CamState { base: self.base, q: Quat::from_m3(&self.cam.m), k: self.cam.k / m, tx: self.cam.t.x / m, ty: self.cam.t.y / m }
    }

    /// The notebook as JSON, for the file and for the draft kept by the browser.
    pub fn export(&mut self, stamp: &str) -> String {
        self.store.to_json(&self.cam_state(), stamp)
    }

    /// A copy for readers stays as it was opened: whatever has changed it all the
    /// same is taken back at once.
    pub fn keep_read_only(&mut self) {
        if !self.store.ro {
            self.ro_snap = None;
            return;
        }
        if self.ro_snap.is_none() {
            self.ro_snap = Some(self.store.snapshot(None));
            self.ro_rev = self.store.rev;
        }
        if self.store.rev != self.ro_rev {
            if let Some(snap) = self.ro_snap.take() {
                self.store.restore(&snap);
                self.ro_snap = Some(snap);
            }
            self.after_restore();
            self.undo.clear();
            self.redo.clear();
            self.ro_rev = self.store.rev;
            self.saved_rev = self.store.rev;
            self.touched = false;
            self.toast(self.t().read_only);
        }
    }

    /// What the host needs to say when it asks for a password: the word for it, for
    /// saying it once more, for a wrong one - and what the button says.
    pub fn lock_words(&mut self) -> String {
        if self.store.dice.iter().all(|d| d.bare()) {
            self.choose_lang();
        }
        let u = self.t();
        [u.password, u.password_again, u.wrong_password, u.lock].join("\n")
    }

    /// Arrows hold on to the notes they join: when a note has moved or grown, its
    /// arrows are drawn anew; when one of the two is gone, so is the arrow.
    pub fn hold_arrows(&mut self) {
        if self.arrows_at == self.store.epoch {
            return;
        }
        self.arrows_at = self.store.epoch;
        for d in 0..self.store.dice.len() {
            for f in 0..6 {
                if !self.store.dice[d].faces[f].strokes.iter().any(|s| s.a != 0) {
                    continue;
                }
                let mut gone: Vec<u32> = Vec::new();
                for si in 0..self.store.dice[d].faces[f].strokes.len() {
                    let (id, a, b, w) = {
                        let s = &self.store.dice[d].faces[f].strokes[si];
                        (s.id, s.a, s.b, s.w)
                    };
                    if a == 0 {
                        continue;
                    }
                    let (Some(ai), Some(bi)) = (self.store.block_at(d, f, a), self.store.block_at(d, f, b)) else {
                        gone.push(id);
                        continue;
                    };
                    let (from, to) = (self.block_box(d, f, ai), self.block_box(d, f, bi));
                    let now = Stroke::from_points(id, &arrow_points(from, to, w), w);
                    let s = &mut self.store.dice[d].faces[f].strokes[si];
                    if s.pts != now.pts || (s.ox - now.ox).abs() > 1e-9 || (s.oy - now.oy).abs() > 1e-9 {
                        (s.ox, s.oy, s.q, s.pts) = (now.ox, now.oy, now.q, now.pts);
                    }
                }
                if !gone.is_empty() {
                    self.store.dice[d].faces[f].strokes.retain(|s| !gone.contains(&s.id));
                }
            }
        }
    }

    /// A line the pen has drawn and rested on, if it is to be an arrow: it leads, more
    /// or less straight, from one note to another. The two notes, and the arrow's line.
    pub fn arrow_of(&mut self, d: usize, f: usize, pts: &[(f64, f64, f64)], w: f64) -> Option<(u32, u32, Vec<(f64, f64, f64)>)> {
        let (p, q) = (*pts.first()?, *pts.last()?);
        let direct = (q.0 - p.0).hypot(q.1 - p.1);
        let along: f64 = pts.windows(2).map(|x| (x[1].0 - x[0].0).hypot(x[1].1 - x[0].1)).sum();
        if direct < w * 6.0 || along > direct * 1.5 {
            return None;
        }
        let n = self.store.dice[d].faces[f].blocks.len();
        let mut at = |x: f64, y: f64| -> Option<usize> {
            (0..n).rev().find(|&bi| {
                let (bx, by, bw, bh) = self.block_box(d, f, bi);
                let m = w * 2.0;
                x >= bx - m && x <= bx + bw + m && y >= by - m && y <= by + bh + m
            })
        };
        let (a, b) = (at(p.0, p.1)?, at(q.0, q.1)?);
        if a == b {
            return None;
        }
        let line = arrow_points(self.block_box(d, f, a), self.block_box(d, f, b), w);
        let face = &self.store.dice[d].faces[f];
        (!line.is_empty()).then(|| (face.blocks[a].id, face.blocks[b].id, line))
    }

    pub fn sync_index(&mut self) {
        if self.index.epoch != self.store.epoch {
            self.index = Index::build_with(&self.store, &mut self.scans);
        }
    }

    /// The foot of a sheet, where the buttons are when the sheet fills the window: in paper units.
    pub fn foot(&self) -> f64 {
        // (a sheet that is not as tall as the window ends above the buttons, or reaches less far under them)
        let (_, sy) = self.stretch();
        let below = ((self.h.max(50.0) - self.fit_k() * sy) / 2.0).max(0.0);
        ((self.bar_h + 14.0).max(60.0) - below).max(0.0) / self.fit_k().max(1.0)
    }

    /// A keyboard has come up on the screen, or gone: `px` of the foot of the window lie under it.
    pub fn set_cover(&mut self, px: f64) {
        self.cover = px.clamp(0.0, (self.h - 120.0).max(0.0));
        if self.cover == 0.0 {
            self.lower();
        }
    }

    /// The page has measured the text field over the note being written in (see `FieldShape`).
    /// Where its caret has gone, the note follows it - wound on, or the view slid.
    pub fn field_shaped(&mut self, h: f64, cx: f64, ct: f64, cb: f64, st: f64, sb: f64) {
        let Some(id) = self.edit.as_ref().map(|e| e.id) else { return };
        let now = FieldShape { id, h, cx, ct, cb, st, sb };
        let was = self.field_shape.replace(now);
        if was.is_some_and(|w| w.id == id && (w.cx, w.ct, w.cb) == (cx, ct, cb)) {
            return;
        }
        self.caret_into_view();
    }

    /// The view comes down again from where it was raised to clear the keyboard.
    pub fn lower(&mut self) {
        if self.raise != 0.0 {
            let (_, sy) = self.stretch();
            self.cam.t.y -= self.raise / sy;
            self.raise = 0.0;
            if self.frame_of(self.rests_on()).k >= self.fit_k() {
                self.keep_on_sheet();
            }
            host::frame();
        }
    }

    /// With a keyboard on the screen, the line being written stays above it - and above the buttons.
    pub fn clear_caret(&mut self, top: f64) {
        let Some(y) = self.caret_y.take() else { return };
        if self.cover <= 0.0 || self.edit.is_none() || self.anim.is_some() || !matches!(self.drag, Drag::None) || self.gesture.is_some() {
            return;
        }
        let low = top - 12.0;
        let high = (low - 30.0).min(90.0);
        let d = if y > low {
            y - low
        } else if y < high {
            -(high - y).min(self.raise.max(0.0))
        } else {
            0.0
        };
        if d.abs() > 0.5 {
            let (_, sy) = self.stretch();
            self.cam.t.y += d / sy;
            self.raise += d;
            host::frame();
        }
    }

    /// What shows of a note whose layout is `whole` high.
    pub fn seen(&mut self, d: usize, f: usize, bi: usize, whole: f64) -> Seen {
        let (id, bx, by, bw, size) = {
            let b = &self.store.dice[d].faces[f].blocks[bi];
            (b.id, b.x, b.y, b.w, b.size)
        };
        let unit = size / EM;
        // down to the foot of the sheet - or to the next note below it, if that comes first
        let mut end = sheet().3 - self.foot();
        // (the next note below it: one whose writing its own would run into. The paper
        // a note may yet be written on is wider than what is written on it, and that
        // empty paper is in the way of nothing - so it is the lines that would pass the
        // other note's head that count, and the other note as far as it is written.)
        if whole * unit > 3.0 * size {
            let writing = self.edit.as_ref().map(|e| e.id);
            let mut below: Vec<(usize, f64)> = self.store.dice[d].faces[f].blocks.iter().enumerate()
                .filter(|(_, o)| o.id != id && o.y > by + 3.0 * size && o.y < end && o.x < bx + bw && o.x + o.w > bx)
                // (a note with nothing in it is in the way only while it is being written in)
                .filter(|(_, o)| !o.text.trim().is_empty() || writing == Some(o.id))
                .map(|(oi, o)| (oi, o.y))
                .collect();
            if !below.is_empty() {
                below.sort_by(|a, b| a.1.total_cmp(&b.1));
                let mine = self.layout_for(d, f, bi, self.is_editing(id));
                // (a little air between two notes that stand side by side)
                let air = 0.5 * size;
                for (oi, oy) in below {
                    let cut = oy - 1.4 * size;
                    let Some((l, r)) = mine.sides_below((cut - by) / unit) else { break };
                    let (oid, ox, ounit) = {
                        let o = &self.store.dice[d].faces[f].blocks[oi];
                        (o.id, o.x, o.size / EM)
                    };
                    let theirs = self.layout_for(d, f, oi, self.is_editing(oid));
                    // (a note with nothing in it yet is the place of its caret)
                    let (ol, or) = theirs.sides_below(f64::NEG_INFINITY).unwrap_or((0.0, EM));
                    if bx + l * unit < ox + or * ounit + air && bx + r * unit + air > ox + ol * ounit {
                        end = cut;
                        break;
                    }
                }
            }
        }
        // (a note that begins at the very foot still shows a few lines)
        let room = ((end - by) / unit).max(4.5 * EM);
        if whole <= room + 0.5 {
            return Seen { at: 0.0, h: whole, long: false };
        }
        let at = self.scrolls.get(&(d, f, id)).copied().unwrap_or(0.0).clamp(0.0, whole - room);
        Seen { at, h: room, long: true }
    }

    /// Wind a long note so that the part of it from `top`, `h` high, shows.
    pub fn show_part(&mut self, d: usize, f: usize, bi: usize, whole: f64, top: f64, h: f64) {
        let sn = self.seen(d, f, bi, whole);
        if !sn.long {
            return;
        }
        let id = self.store.dice[d].faces[f].blocks[bi].id;
        let mut at = sn.at;
        if top + h > at + sn.h {
            at = top + h - sn.h;
        }
        if top < at {
            at = top;
        }
        self.scrolls.insert((d, f, id), at.clamp(0.0, whole - sn.h));
    }

    /// Where the bar of a long note stands, and the sides of its frame: in the note's own measure, from its left.
    pub fn bar_sides(&self, wl: f64, long: bool) -> (f64, f64, f64) {
        let bar = if long { BAR } else { 0.0 };
        if self.rtl() {
            (-7.0 - bar, wl + 7.0, -2.0 - bar)
        } else {
            (-7.0, wl + 7.0 + bar, wl + 2.0 + bar)
        }
    }

    /// Where a note's writing is on its sheet: left, top, width, height.
    /// Is there a pen beside the notes just now? There is while a click would write:
    /// not in a copy for readers, not with the drawing pen or the lasso in hand, not in
    /// a talk, and not while something else is being asked for.
    pub fn pens(&self) -> bool {
        !self.store.ro && self.tool == Tool::Write && self.talk.is_none() && self.connect.is_none() && self.looking.is_none() && !self.map
    }

    /// The boxes of all notes of a sheet, as they show: left, top, width, height.
    pub fn note_boxes(&mut self, d: usize, f: usize) -> Vec<(f64, f64, f64, f64)> {
        (0..self.store.dice[d].faces[f].blocks.len()).map(|bi| self.block_box(d, f, bi)).collect()
    }

    /// The pen beside a note: a click on it puts the caret into the note - wherever in
    /// the note itself a click would follow a link, tick a box or start a film. It stands
    /// at a corner that is free: below, on the far side, where the last line ends; if
    /// another note or the edge of the sheet is in the way there,
    /// at the next corner that is not taken. `boxes` are the notes of the sheet
    /// (`note_boxes`), `k` the pixels of the screen to a unit of the paper. Left, top and
    /// size, on the paper; none for the note that is being written in, and none where
    /// the note is shown too small to be read.
    pub fn pen_spot(&mut self, d: usize, f: usize, bi: usize, boxes: &[(f64, f64, f64, f64)], k: f64) -> Option<(f64, f64, f64)> {
        let (id, size, bw, empty) = {
            let b = &self.store.dice[d].faces[f].blocks[bi];
            (b.id, b.size, b.w, b.text.trim().is_empty())
        };
        if empty || self.is_editing(id) || size * k < Self::PEN_MIN {
            return None;
        }
        let &(x, y, w, h) = boxes.get(bi)?;
        // (a note too long for its sheet has a frame, and on its far side a bar)
        let (x0, x1) = {
            let lay = self.layout_for(d, f, bi, false);
            if self.seen(d, f, bi, lay.h).long {
                let unit = size / crate::mark::EM;
                let (fl, fr, _) = self.bar_sides((bw / unit).max(lay.w), true);
                (x + fl * unit, x + fr * unit)
            } else {
                (x, x + w)
            }
        };
        // (on a small screen, where a whole sheet is small, the pen stays large enough to be seen)
        let (s, gap) = (Self::pen_size(size).max(Self::PEN_LEAST / k), 0.42 * size);
        let (far, near) = if self.rtl() { (x0 - gap - s, x1 + gap) } else { (x1 + gap, x0 - gap - s) };
        let (low, high) = ((y + h - s - 0.1 * size).max(y), y + 0.14 * size);
        let sh = sheet();
        // (nor under the buttons at the foot of the window: a pen there could not be pressed)
        let clear = self.clear_of_buttons(d, f);
        let free = |px: f64, py: f64| {
            let m = 0.12 * size;
            let (l, t, r, b) = (px - m, py - m, px + s + m, py + s + m);
            l >= sh.0 && r <= sh.2 && t >= sh.1 && b <= sh.3 && b <= clear
                && !boxes.iter().enumerate().any(|(j, o)| j != bi && l < o.0 + o.2 && r > o.0 && t < o.1 + o.3 && b > o.1)
        };
        let spots = [(far, low), (near, low), (far, high), (near, high)];
        let (px, py) = spots.iter().copied().find(|p| free(p.0, p.1)).unwrap_or(spots[0]);
        Some((px, py, s))
    }

    /// How far down a sheet that is seen squarely and upright is clear of the buttons
    /// at the foot of the window, as the view is now: on the paper. (Seen any other
    /// way, all of it.)
    pub fn clear_of_buttons(&self, d: usize, f: usize) -> f64 {
        if self.bar_h <= 0.0 || d >= self.store.dice.len() {
            return f64::INFINITY;
        }
        let aff = self.face_aff(&self.frame_of(d), f);
        if !(aff.d > 1e-9 && aff.a.abs() > 1e-9 && aff.b.abs() < 1e-6 * aff.d && aff.c.abs() < 1e-6 * aff.d) {
            return f64::INFINITY;
        }
        aff.inv().apply(self.w / 2.0, self.h - self.bar_h - 8.0).1
    }

    /// How large the letters of a note must be on the screen for the note to have its
    /// pen; and the smallest a pen is drawn.
    pub const PEN_MIN: f64 = 6.0;
    pub const PEN_LEAST: f64 = 11.0;

    /// How large the pen beside a note of this size of type is, on the paper: about a
    /// letter high - but beside small print not smaller than beside a usual note, and
    /// beside a headline not as large as that.
    pub fn pen_size(size: f64) -> f64 {
        (0.9 * size).clamp(0.019, 0.032)
    }

    /// The note whose pen is at this point of a sheet. `k`: screen pixels to a unit of the paper.
    pub fn pen_at(&mut self, d: usize, f: usize, a: f64, b: f64, k: f64) -> Option<u32> {
        if !self.pens() {
            return None;
        }
        // (a finger is broader than a pointer)
        let tol = if self.fingers { 13.0 } else { 3.5 } / k;
        let boxes = self.note_boxes(d, f);
        for bi in (0..boxes.len()).rev() {
            let (id, size) = {
                let bl = &self.store.dice[d].faces[f].blocks[bi];
                (bl.id, bl.size)
            };
            let (x, y, w, h) = boxes[bi];
            let reach = 0.5 * size + Self::pen_size(size).max(Self::PEN_LEAST / k) + tol;
            if a < x - reach || a > x + w + reach || b < y - reach || b > y + h + reach {
                continue;
            }
            if let Some((px, py, s)) = self.pen_spot(d, f, bi, &boxes, k) {
                if a >= px - tol && a <= px + s + tol && b >= py - tol && b <= py + s + tol {
                    return Some(id);
                }
            }
        }
        None
    }

    pub fn block_box(&mut self, d: usize, f: usize, bi: usize) -> (f64, f64, f64, f64) {
        let editing = self.is_editing(self.store.dice[d].faces[f].blocks[bi].id);
        let lay = self.layout_for(d, f, bi, editing);
        let bl = &self.store.dice[d].faces[f].blocks[bi];
        let unit = bl.size / crate::mark::EM;
        (bl.x, bl.y, lay.w.max(crate::mark::EM) * unit, self.seen(d, f, bi, lay.h).h * unit)
    }

    /// Read the notebook's style sheet again if the notebook has changed.
    /// The pieces of program the notebook carries - its fenced blocks named `module`
    /// and `plugin` - are told to the page whenever they change: each with a name of
    /// its own (its note and which block of the note), whether it is one the notebook
    /// was planted with, and whether it is being written here and now.
    pub fn sync_code(&mut self) {
        if self.code_epoch == self.store.epoch {
            return;
        }
        self.code_epoch = self.store.epoch;
        let typing = self.edit.as_ref().map(|e| e.id);
        let mut json = String::from("[");
        // (what is out of sight goes on running)
        for b in self.store.all_blocks() {
            if !b.text.contains("```") {
                continue;
            }
            let (mut kind, mut n, mut src) = (None, 0, String::new());
            for line in b.text.split('\n') {
                let t = line.trim();
                match kind {
                    Some(k) if t.starts_with("```") => {
                        if json.len() > 1 {
                            json.push(',');
                        }
                        json.push_str(&format!("{{\"id\":\"{}.{}\",\"kind\":\"{}\",\"own\":{},\"typed\":{},\"src\":", b.id, n, k, crate::seed::own_code(&src), typing == Some(b.id)));
                        crate::json::esc(&src, &mut json);
                        json.push('}');
                        n += 1;
                        kind = None;
                        src.clear();
                    }
                    Some(_) => {
                        src.push_str(line);
                        src.push('\n');
                    }
                    None => {
                        let word = t.strip_prefix("```").map(|w| w.trim().to_ascii_lowercase());
                        kind = match word.as_deref() {
                            Some("module") => Some("module"),
                            Some("plugin") => Some("plugin"),
                            _ => None,
                        };
                    }
                }
            }
        }
        json.push(']');
        if json != self.code {
            host::code(&json);
            self.code = json;
        }
    }

    /// What a plugin asks to be changed, as JSON: `[{"op":"set","id":7,"text":"…"}, …]`.
    /// `set` gives a note another text; `splice` puts `text` in place of what stands from
    /// `s` to `e` - if that is still `expect`; `add` writes a new note, under the note
    /// `near` or on the sheet in view. All of it is one step, to be taken back as one.
    /// Says how many of the changes were made.
    pub fn module_edit(&mut self, json: &str) -> u32 {
        if self.store.ro {
            self.toast(self.t().read_only);
            return 0;
        }
        let Some(ops) = crate::json::parse(json) else { return 0 };
        let place = |s: &Store, id: u32| -> Option<(usize, usize)> {
            s.dice.iter().enumerate().find_map(|(d, die)| die.faces.iter().position(|f| f.blocks.iter().any(|b| b.id == id)).map(|f| (d, f)))
        };
        let mut done = 0;
        for op in ops.arr() {
            let (what, id, text) = (op.get("op").str(), op.get("id").int(), op.get("text").str());
            let near = if what == "add" { op.get("near").int() } else { id };
            let at = place(&self.store, near);
            // (a note that is being written in is left first: what is typed and what is changed must not cross)
            if self.edit.as_ref().is_some_and(|e| e.id == near) {
                self.blur();
            }
            let new = match (what, at) {
                ("set", Some((d, f))) => Some((d, f, text.to_string())),
                // what stands after the colon of `{{name: …}}`, in the line that begins at `at`
                ("args", Some((d, f))) => self.store.block(d, f, id).and_then(|b| {
                    let s = op.get("at").int() as usize;
                    let line = b.text.get(s..)?.split('\n').next()?;
                    let (name, old) = mark::module_call(line.trim())?;
                    let fits = (s == 0 || b.text.as_bytes()[s - 1] == b'\n') && name == op.get("name").str() && old == op.get("old").str();
                    let lead = &line[..line.len() - line.trim_start().len()];
                    fits.then(|| (d, f, format!("{}{}{{{{{}: {}}}}}{}", &b.text[..s], lead, name, text.replace(['\n', '{', '}'], " ").trim(), &b.text[s + line.len()..])))
                }),
                // what stands between the fences of the block that begins at `at`
                ("fence", Some((d, f))) => self.store.block(d, f, id).and_then(|b| {
                    let (s, t) = (op.get("at").int() as usize, &b.text);
                    let open = t.get(s..)?.split('\n').next()?;
                    if !(s == 0 || t.as_bytes()[s - 1] == b'\n') || !open.trim_start().starts_with("```") {
                        return None;
                    }
                    let from = (s + open.len() + 1).min(t.len());
                    let (mut at, mut end) = (from, None);
                    for l in t[from..].split('\n') {
                        if l.trim_start().starts_with("```") {
                            end = Some(at);
                            break;
                        }
                        at += l.len() + 1;
                    }
                    let end = end?;
                    (t[from..end].trim_end_matches('\n') == op.get("old").str()).then(|| (d, f, format!("{}{}\n{}", &t[..from], text.replace("```", "` ` `").trim_end_matches('\n'), &t[end..])))
                }),
                _ => None,
            };
            if done == 0 && (new.is_some() || what == "add") {
                self.checkpoint(0);
            }
            if let Some((d, f, text)) = new {
                if self.store.block(d, f, id).is_some_and(|b| b.text != text) {
                    self.store.set_text(d, f, id, &text);
                    done += 1;
                }
            } else if what == "add" && !text.trim().is_empty() {
                let (d, f, size) = match at {
                    Some((d, f)) => (d, f, self.store.block(d, f, near).map(|b| b.size).unwrap_or(0.0185)),
                    None => {
                        let d = self.die_in_view();
                        let fr = self.frame_of(d);
                        (d, Self::facing(&fr.m).0, (16.0 / fr.k).clamp(1e-10, 0.05))
                    }
                };
                // under the note it belongs to, or wherever the sheet is free
                let below = at.and_then(|(d, f)| self.store.block_at(d, f, near)).map(|bi| self.block_box(d, f, bi)).map(|(x, y, _, h)| (x, y + h + size));
                let (a, b) = self.free_spot(d, f, 18.0 * size, 6.0 * size, below.unwrap_or((0.08, 0.08)));
                let w = (18.0 * size).min(0.97 - a).max(6.0 * size);
                self.store.add_block(d, f, a.min(0.97 - w).max(0.0), b, w, size, text);
                done += 1;
            }
        }
        if done > 0 {
            self.forget_layouts();
            self.sync_index();
            host::frame();
        }
        done
    }

    /// A note for a plugin that asks, as `{"id":7,"text":"…"}` or `null`: the one by that
    /// number, or (0) the note in hand - being written in, or the one that is chosen.
    pub fn module_here(&self, which: u32) -> String {
        let hand = self.edit.as_ref().map(|e| e.id).or(if self.sel.blocks.len() == 1 { self.sel.blocks.first().copied() } else { None });
        let id = if which != 0 { Some(which) } else { hand };
        let found = id.and_then(|id| self.store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).find(|b| b.id == id));
        match found {
            Some(b) => {
                let mut o = format!("{{\"id\":{},\"text\":", b.id);
                crate::json::esc(&b.text, &mut o);
                o.push('}');
                o
            }
            None => "null".to_string(),
        }
    }

    /// Program of the notebook waits for leave: the way to let it run, as a note shows it
    /// in the place of a call that nothing answers yet.
    fn waits(&self) -> Option<String> {
        (self.modules_waiting > 0).then(|| format!("*⋯ {} {}*", if self.language().rtl { '←' } else { '→' }, self.t().run_modules))
    }

    /// The page says what the modules of the notebook have made: how many blocks wait for
    /// leave (first line), the names of the filters and of the sorters (a line each,
    /// blanks between), and what the plugins put among the buttons (a line each).
    pub fn modules_are(&mut self, said: &str) {
        let mut lines = said.split('\n');
        // (first how many wait, then each of them: the note it stands in, a dot, which block of the note, a colon, its kind)
        let mut first = lines.next().unwrap_or("").split_whitespace();
        let waiting = first.next().and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
        self.waiting = first.filter_map(|w| w.split_once(':')).filter_map(|(id, kind)| Some((id.split('.').next()?.parse().ok()?, kind.to_string()))).collect();
        if self.waiting.is_empty() {
            self.leave_list = false;
        }
        let names = |l: Option<&str>| -> Vec<String> { l.unwrap_or("").split_whitespace().map(|s| s.to_lowercase()).collect() };
        let (filters, sorters) = (names(lines.next()), names(lines.next()));
        crate::query::set_modules(filters, sorters);
        // (marked, so that what a plugin has put among the buttons is known from the program's own)
        self.commands = lines.filter(|l| !l.trim().is_empty()).map(|l| format!("▸ {}", l.trim())).collect();
        if waiting > self.modules_waiting {
            let said = i18n::fill(self.t().modules_wait, &waiting.to_string());
            self.toast(&said);
        }
        self.modules_waiting = waiting;
        // (what the lists find, and what stands for the double braces, may be another thing now)
        self.forget_layouts();
        host::frame();
    }

    pub fn sync_css(&mut self) {
        if self.css_epoch == self.store.epoch {
            return;
        }
        self.css_epoch = self.store.epoch;
        self.styles.clear();
        self.tag_styles.clear();
        self.note_keys.clear();
        self.faces.clear();
        let mut css = String::new();
        for b in self.store.all_blocks() {
            if !b.text.contains("```") {
                continue;
            }
            let mut inside = false;
            for line in b.text.split('\n') {
                let t = line.trim();
                if inside {
                    if t.starts_with("```") {
                        inside = false;
                    } else {
                        css.push_str(line);
                        css.push('\n');
                    }
                } else if t.eq_ignore_ascii_case("```css") {
                    inside = true;
                }
            }
        }
        if css != self.css {
            host::css(&css);
            self.tags_styled = css.contains(".tag");
            self.els_styled = mark::reaches_inside(&css);
            self.els_room = self.els_styled && mark::rooms_inside(&css);
            self.css_rev += 1;
            self.rooms_cache.clear();
            self.dom_cache.clear();
            self.css = css;
            self.css_gen = self.css_gen.wrapping_add(1);
        }
    }

    /// What the style sheet makes of a note: 0 if it leaves it alone.
    pub fn note_style(&mut self, d: usize, f: usize, bi: usize) -> u32 {
        if self.css.is_empty() {
            return 0;
        }
        let id = self.store.dice[d].faces[f].blocks[bi].id;
        if let Some(&h) = self.styles.get(&(d, f, id)) {
            return h;
        }
        self.sync_index();
        let b = &self.store.dice[d].faces[f].blocks[bi];
        // its tags: the links that are written with a #
        let mut tags: Vec<&str> = Vec::new();
        for l in self.index.links.iter().filter(|l| l.die == d && l.face == f) {
            if let Origin::Block { id: lid, s, .. } = l.from {
                if lid == id && b.text.as_bytes().get(s as usize) == Some(&b'#') && !tags.contains(&l.name.as_str()) {
                    tags.push(&l.name);
                }
            }
        }
        let first = b.text.lines().next().unwrap_or("");
        let head = first.trim_start_matches('#');
        let title = if first.starts_with('#') && head.starts_with(' ') { crate::mark::plain_title(head.trim()) } else { String::new() };
        let clean = |s: &str| s.replace(['\u{1}', '\n'], " ");
        let key = format!("{}\u{1}{}\u{1}{}\u{1}{}\u{1}{:x}\u{1}{}", clean(&tags.join(" ")), clean(&title), d, f + 1, id, clean(&self.store.dice[d].faces[f].tags));
        let h = host::style(&key);
        self.styles.insert((d, f, id), h);
        self.note_keys.insert((d, f, id), key);
        h
    }

    /// What the style sheet makes of the pieces of a note, laid out as `lay`: for each
    /// piece it speaks of, the items it is made of, its style, and how its writing is to
    /// be. Empty where the style sheet does not reach into notes.
    pub fn note_els(&mut self, d: usize, f: usize, bi: usize, edit: bool, lay: &Rc<Layout>) -> Rc<Vec<[u32; 4]>> {
        if !self.els_styled {
            return Rc::new(Vec::new());
        }
        let id = self.store.dice[d].faces[f].blocks[bi].id;
        // (its key is made with its style: who asks for the one has asked for the other)
        self.note_style(d, f, bi);
        let Some(key) = self.note_keys.get(&(d, f, id)) else { return Rc::new(Vec::new()) };
        // (asked once for a layout and for what the note is - its tags, its title, its sheet's tags)
        if let Some(c) = self.dom_cache.get(&(d, f, id, edit)) {
            if Rc::ptr_eq(&c.0, lay) && c.1 == *key {
                return c.2.clone();
            }
        }
        let key = key.clone();
        let html = mark::as_dom(&self.store.dice[d].faces[f].blocks[bi].text, lay);
        let els = Rc::new(host::note_dom(&key, &html));
        if self.dom_cache.len() > 2000 {
            self.dom_cache.clear();
        }
        self.dom_cache.insert((d, f, id, edit), (lay.clone(), key, els.clone()));
        els
    }

    /// What the style sheet makes of a tag a sheet carries beside its pips - `.tag`,
    /// `.tag[data-name="x"]` -: 0 if it leaves it alone. (A tag written in a note is one
    /// of the pieces of that note: see `note_els`.)
    pub fn tag_style(&mut self, name: &str, d: usize, f: usize, id: u32) -> u32 {
        if !self.tags_styled {
            return 0;
        }
        let at = (name.to_string(), d, f, id);
        if let Some(&h) = self.tag_styles.get(&at) {
            return h;
        }
        let clean = |s: &str| s.replace(['\u{1}', '\n'], " ");
        let on = d < self.store.dice.len() && f < 6;
        // (its name, no address, no note around it; the die, the sheet and the sheet's tags; and what it is)
        let key = format!(
            "{}\u{1}\u{1}\u{1}{}\u{1}{}\u{1}\u{1}{}\u{1}tag",
            clean(name),
            if on { d.to_string() } else { String::new() },
            if on { (f + 1).to_string() } else { String::new() },
            if on { clean(&self.store.dice[d].faces[f].tags) } else { String::new() },
        );
        let h = host::style(&key);
        self.tag_styles.insert(at, h);
        h
    }

    /// What the style sheet makes of a sheet itself: 0 if it leaves it alone.
    pub fn sheet_style(&mut self, d: usize, f: usize) -> u32 {
        if self.css.is_empty() {
            return 0;
        }
        if let Some(&h) = self.styles.get(&(d, f, u32::MAX)) {
            return h;
        }
        let tags = self.store.dice[d].faces[f].tags.replace(['\u{1}', '\n'], " ");
        let h = host::style(&format!("\u{1}\u{1}{}\u{1}{}\u{1}\u{1}{}\u{1}sheet", d, f + 1, tags));
        self.styles.insert((d, f, u32::MAX), h);
        h
    }

    /// What a sheet is called: its number - and its title, if it was given one.
    pub fn sheet_said(&self, d: usize, f: usize) -> String {
        let name = self.t().sheet_n.replace("{}", &(f + 1).to_string());
        let title = &self.store.dice[d].faces[f].title;
        if title.is_empty() { name } else { format!("{name} · {title}") }
    }

    /// What is being looked for (the search panel is open): lower case, letter by letter.
    pub fn sought(&self) -> Vec<char> {
        match &self.prompt {
            Some(p) if p.kind == PromptKind::Find => p.text.trim().chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect(),
            _ => Vec::new(),
        }
    }

    pub fn toast(&mut self, s: &str) {
        self.toast = Some((s.to_string(), self.now));
        host::wake(2600.0);
    }

    // ------------------------------------------------------------ frames

    /// Screen pixels to view space (origin in the middle, y up, z towards the eye).
    pub fn view(&self, x: f64, y: f64) -> V3 {
        let (sx, sy) = self.stretch();
        v3((x - self.w / 2.0) / sx, (self.h / 2.0 - y) / sy, 0.0)
    }
    pub fn screen(&self, p: V3) -> (f64, f64) {
        let (sx, sy) = self.stretch();
        (self.w / 2.0 + p.x * sx, self.h / 2.0 - p.y * sy)
    }
    /// Where die `d` is in the view.
    pub fn frame_of(&self, d: usize) -> Sim {
        if d == self.base {
            self.cam
        } else {
            self.cam.mul(&self.store.rel(d, self.base))
        }
    }
    /// Move the camera so that die `d` is seen at `fr`.
    pub fn set_frame(&mut self, d: usize, fr: Sim) {
        self.cam = if d == self.base { fr } else { fr.mul(&self.store.rel(self.base, d)) };
    }
    /// The affine map from the paper of a sheet to the screen.
    pub fn face_aff(&self, fr: &Sim, f: usize) -> Aff {
        let (sx, sy) = self.stretch();
        let (pa, pb) = shape();
        let (au, av) = sheet_axes(&fr.m, f);
        let o = fr.apply(sheet_point(&fr.m, f, 0.0, 0.0));
        let u = fr.m.mul_v(au) * (fr.k / pa);
        let v = fr.m.mul_v(av) * (fr.k / pb);
        Aff { a: u.x * sx, b: -u.y * sy, c: v.x * sx, d: -v.y * sy, e: self.w / 2.0 + o.x * sx, f: self.h / 2.0 - o.y * sy }
    }
    /// Paper coordinates of a screen point on a given face.
    pub fn paper_pos(&self, die: usize, face: usize, x: f64, y: f64) -> (f64, f64) {
        self.face_aff(&self.frame_of(die), face).inv().apply(x, y)
    }
    fn corners(&self) -> [(f64, f64); 4] {
        [(0.0, 0.0), (self.w, 0.0), (self.w, self.h), (0.0, self.h)]
    }

    /// Does a sheet of the die at `fr` cover the whole window? Otherwise the die
    /// it lies on shows around it and must be drawn.
    fn covers(&self, fr: &Sim) -> bool {
        let (x0, y0, x1, y1) = sheet();
        let e = 1e-6;
        (0..6).any(|f| {
            if fr.m.mul_v(FN[f]).z <= 0.02 {
                return false;
            }
            let inv = self.face_aff(fr, f).inv();
            self.corners().iter().all(|&(x, y)| {
                let (a, b) = inv.apply(x, y);
                a >= x0 - e && a <= x1 + e && b >= y0 - e && b <= y1 + e
            })
        })
    }

    /// Is there a way into the die under the sheet in view, and one out of the die it is a sheet of? (The dice go on
    /// without end - but not in a copy for readers: there it goes as far as there is something to read.)
    pub fn can_into(&mut self) -> bool {
        let d = self.die_in_view();
        if !self.map_off() || d >= self.store.dice.len() || self.store.closed(d) {
            return false;
        }
        match self.store.kid(d, slot_of(Self::facing(&self.frame_of(d).m).0, 0)) {
            Some(k) => !self.store.closed(k) && !(self.store.ro && self.store.hollow(k)),
            None => !self.store.ro,
        }
    }
    pub fn can_out(&mut self) -> bool {
        let d = self.die_in_view();
        if !self.map_off() || d >= self.store.dice.len() {
            return false;
        }
        let mut up = self.store.dice[d].parent;
        while let Some((p, _)) = up.filter(|_| self.store.ro) {
            if !self.store.dice[p].bare() {
                return true;
            }
            up = self.store.dice[p].parent;
        }
        !self.store.ro
    }

    /// Into the die under the sheet in view: onto the sheet of it that is to be seen on the way there.
    pub fn go_into(&mut self) -> bool {
        if self.anim.is_some() || !self.can_into() {
            return false;
        }
        self.blur();
        let d = self.die_in_view();
        let slot = slot_of(Self::facing(&self.frame_of(d).m).0, 0);
        let k = self.store.ensure_child(d, slot);
        let k = self.shown(k);
        let f = Self::facing(&self.frame_of(k).m).0;
        self.go_face(k, f);
        true
    }

    /// Out of the die in view: onto the sheet it lies under.
    pub fn go_out(&mut self) -> bool {
        if self.anim.is_some() || !self.can_out() {
            return false;
        }
        self.blur();
        let d = self.die_in_view();
        let turned = Quat::from_m3(&self.frame_of(d).m);
        self.store.ensure_parent(d, turned);
        match self.store.dice[d].parent {
            Some((p, slot)) => self.go_face(p, slot_face(slot).0),
            None => return false,
        }
        true
    }

    /// Down the column of the die in view, or up: to the die that lies beneath it - which
    /// comes to be if there is none, unless this one is empty itself - or to the one it
    /// lies beneath. False: there is no such way.
    pub fn go_column(&mut self, down: bool) -> bool {
        if self.anim.is_some() {
            return false;
        }
        self.blur();
        let d = self.die_in_view();
        if d >= self.store.dice.len() || self.store.closed(d) {
            return false;
        }
        let to = if down {
            if self.store.below(d).is_none() && (self.store.dice[d].bare() || self.store.ro) {
                return false;
            }
            self.store.ensure_below(d)
        } else {
            match self.store.above(d) {
                Some(a) => a,
                None => return false,
            }
        };
        self.step_to(d, to);
        true
    }

    /// A side of a card, laid out as a note is - with its pictures, films, sounds, pages,
    /// formulas, and the notes it shows in place - `width` layout units wide. `at` is the
    /// note the card is written in (what it lists and links is told from there). What a
    /// card asks stands in bold.
    pub fn card_layout(&mut self, src: &str, asks: bool, at: (usize, usize, u32), width: f64) -> Layout {
        let mut text = crate::query::card_side(src);
        if asks {
            let plain = |l: &str| {
                let t = l.trim_start();
                !(t.is_empty() || l.contains("**") || l.contains('`') || l.contains('$') || t.starts_with("![") || t.starts_with('<') || t.starts_with("{{") || t.starts_with('|') || t.starts_with('#') || t.starts_with("- ") || t.starts_with('>'))
            };
            text = text.lines().map(|l| if plain(l) { format!("**{}**", l.trim()) } else { l.to_string() }).collect::<Vec<_>>().join("\n");
        }
        let rtl = self.rtl();
        let waits = self.waits();
        let mut cx = Cx { meas: &mut self.meas, store: &self.store, index: &self.index, facts: &self.facts, library: &self.library, here: at, waits };
        mark::set_bare(true);
        let lay = mark::layout(&text, &Opts { width, edit: false, unit: 0.62 / width.max(1.0), rtl }, &mut cx);
        mark::set_bare(false);
        lay
    }

    /// The films and sounds of the card that was shown stop: the card is gone.
    pub fn card_quiet(&mut self) {
        for id in std::mem::take(&mut self.card_media) {
            let info = host::media_info(id);
            if info.playing {
                host::media_cmd(id, host::PLAY, 0.0);
            }
            // (a page that was opened in place is shut again; one that opens in a tab of its own is not asked for)
            if info.open && !info.outside {
                host::media_cmd(id, host::OPEN, 0.0);
            }
        }
    }

    /// The level of a die as it is written: with a true minus.
    pub fn level_said(&self, d: usize) -> String {
        Self::level_text(self.store.level(d))
    }
    pub fn level_text(n: i32) -> String {
        if n < 0 {
            format!("\u{2212}{}", -(n as i64))
        } else {
            n.to_string()
        }
    }

    /// The levels there are on the way through a sheet of a die: outwards the dice this one
    /// lies in, each with the sheet it lies under; inwards the die under this sheet, the
    /// die under the sheet of that one that faces us, and so on. From the outermost in:
    /// die, sheet, level. (Dice with nothing on them at either end are no levels yet.)
    pub fn level_line(&mut self, d: usize, f: usize) -> Vec<(usize, usize, i32)> {
        let level = self.store.level(d);
        let mut out = Vec::new();
        let (mut c, mut n) = (d, level);
        for _ in 0..64 {
            match self.store.dice[c].parent {
                Some((p, slot)) => {
                    n -= 1;
                    out.push((p, slot_face(slot).0, n));
                    c = p;
                }
                None => break,
            }
        }
        while out.last().is_some_and(|x| self.store.dice[x.0].bare()) {
            out.pop();
        }
        out.reverse();
        out.push((d, f, level));
        let here = out.len();
        let (mut c, mut cf, mut n) = (d, f, level);
        for _ in 0..64 {
            let Some(k) = self.store.kid(c, slot_of(cf, 0)).map(|k| self.shown(k)) else { break };
            if self.store.closed(k) {
                break;
            }
            n += 1;
            let kf = Self::facing(&self.frame_of(k).m).0;
            out.push((k, kf, n));
            (c, cf) = (k, kf);
        }
        while out.len() > here && out.last().is_some_and(|x| self.store.dice[x.0].bare()) {
            out.pop();
        }
        out
    }

    /// From a die to another of its column. The view hangs on that die now: it lies where
    /// this one does, exactly beneath it (or above) - so there is no way between them to
    /// be flown, and for a moment the one slides out of the window and the other in.
    pub fn step_to(&mut self, d: usize, to: usize) {
        let down = self.store.rank(to) > self.store.rank(d);
        let was = self.frame_of(d);
        self.history.push((self.base, self.cam, self.store.dice[self.base].rot, self.here));
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        self.cam = self.frame_of(to);
        self.cam.t.z = 0.0;
        self.base = to;
        (self.here, self.diving) = (to, false);
        self.stand(to);
        self.stepping = Some((d, was, self.now, down));
        // (the sheet of it that faces us, as this one's does: upright, and filling the window)
        let f = Self::facing(&self.cam.m).0;
        let fit = self.show(to, f);
        self.fly(to, fit, v3(0.0, 0.0, 0.0), None);
    }

    /// Of the dice of a column one is to be seen, for they lie exactly beneath each
    /// other: the one a flight is on its way to, or the one the view lies in - or else
    /// the topmost, which is `k`.
    pub fn shown(&self, k: usize) -> usize {
        if self.store.below(k).is_none() {
            return k;
        }
        let col = self.store.column(k);
        let ends = [self.goal, self.anim.as_ref().map(|a| a.die), Some(self.here)];
        for e in ends.into_iter().flatten() {
            if let Some(c) = col.iter().find(|c| self.leads(e, **c)) {
                return *c;
            }
        }
        // (nor in it, nor on the way there: the one the view was on last)
        self.stood.get(&k).copied().filter(|c| col.contains(c)).unwrap_or(k)
    }

    /// The view has come to rest in the die `d`: of the columns on the way out of it,
    /// these are the dice it was on last.
    pub fn stand(&mut self, d: usize) {
        let mut d = d;
        for _ in 0..=64 {
            let Some(die) = self.store.dice.get(d) else { return };
            if die.above != NONE || die.below != NONE {
                self.stood.insert(self.store.top(d), d);
            }
            match die.parent {
                Some((p, _)) => d = p,
                None => return,
            }
        }
    }

    /// The outermost die that has to be drawn. Creates it if the world ends too early.
    pub fn top_die(&mut self) -> (usize, Sim) {
        let (mut d, mut fr) = (self.base, self.cam);
        for _ in 0..3 {
            if self.covers(&fr) {
                break;
            }
            let p = self.store.ensure_parent(d, Quat::from_m3(&fr.m));
            fr = fr.mul(&self.store.up(d).inv());
            d = p;
        }
        (d, fr)
    }

    /// The sheet of the base die whose inner die fills the whole window, if any.
    fn enclosing_pip(&self) -> Option<usize> {
        let (x0, y0, x1, y1) = lair();
        let e = 1e-6;
        for f in 0..6 {
            if self.cam.m.mul_v(FN[f]).z <= 0.02 {
                continue;
            }
            let inv = self.face_aff(&self.cam, f).inv();
            // (where a sheet does not fill the window - a narrow one - the part of it that a sheet can fill)
            let (sx, sy) = self.stretch();
            let (hw, hh) = (self.fit_k() * sx / 2.0, self.fit_k() * sy / 2.0);
            let (cx, cy) = (self.w / 2.0, self.h / 2.0);
            let inner = [(cx - hw, cy - hh), (cx + hw, cy - hh), (cx + hw, cy + hh), (cx - hw, cy + hh)];
            let corners = if self.narrow() { inner.to_vec() } else { self.corners().to_vec() };
            if corners.iter().all(|&(x, y)| {
                let (a, b) = inv.apply(x, y);
                a >= x0 - e && a <= x1 + e && b >= y0 - e && b <= y1 + e
            }) {
                return Some(slot_of(f, 0));
            }
        }
        None
    }

    /// Keep the base die at a sensible size by stepping in or out of pips.
    pub fn normalize(&mut self) {
        let m = self.min_side();
        for _ in 0..12 {
            if self.cam.k < 0.2 * m {
                let p = self.store.ensure_parent(self.base, Quat::from_m3(&self.cam.m));
                self.cam = self.cam.mul(&self.store.up(self.base).inv());
                self.base = p;
                continue;
            }
            if let Some(slot) = self.enclosing_pip() {
                // (into a closed well there is no way: the paper of its lid is all there is to see)
                // (of a column of dice it is the one the view lies in, or else the topmost)
                let kid = self.store.kid(self.base, slot).map(|k| self.shown(k));
                if kid.is_some_and(|c| self.store.closed(c)) {
                    break;
                }
                // (nor into one that is shut: a view that rests on a sheet looks at the sheet, however close)
                if !self.way_in(kid) {
                    break;
                }
                let c = kid.unwrap_or_else(|| self.store.ensure_child(self.base, slot));
                self.cam = self.cam.mul(&self.store.up(c));
                self.base = c;
                continue;
            }
            break;
        }
        if self.cam.k > MAX_K {
            self.cam.k = MAX_K;
        }
        self.cam.tidy();
    }

    // ------------------------------------------------------------ moving the camera

    pub fn zoom_at(&mut self, x: f64, y: f64, f: f64) {
        self.anim = None;
        let k = (self.cam.k * f).min(MAX_K);
        let f = k / self.cam.k;
        let q = self.view(x, y);
        self.cam.k = k;
        self.cam.t = q + (self.cam.t - q) * f;
        self.cam.t.z = 0.0;
        self.touched = true;
        self.normalize();
    }

    /// Slide the view. A sheet that fills the window does not scroll: there is
    /// somewhere to slide to only under the magnifying glass, and then only as
    /// far as the edge of the sheet.
    pub fn pan(&mut self, dx: f64, dy: f64) {
        self.pan_by(dx, dy, false);
    }

    /// ... `loose`: while two fingers hold the sheet (see `keep`).
    pub fn pan_by(&mut self, dx: f64, dy: f64, loose: bool) {
        // (in a narrow window the foot of a whole sheet may lie under the buttons: it slides out from under them)
        if self.frame_of(self.rests_on()).k <= self.fit_k() * 1.0005 && !self.narrow() {
            return;
        }
        self.anim = None;
        let (sx, sy) = self.stretch();
        self.cam.t = self.cam.t + v3(dx / sx, -dy / sy, 0.0);
        // (a narrow window shows a part of a sheet, and to read is to slide: that leaves nothing unsaved)
        if !self.narrow() {
            self.touched = true;
        }
        self.keep(loose);
        self.normalize();
    }

    /// Under the magnifying glass: the window never looks past the edge of the sheet.
    pub fn keep_on_sheet(&mut self) {
        self.keep(false);
    }

    /// ... `loose`: while two fingers bring a sheet closer that did not fill the window,
    /// what lies between them stays between them - the sheet goes no further than that
    /// takes, and lies as it should when they lift (see `rest_on_sheet`).
    pub fn keep(&mut self, loose: bool) {
        // The sheet is that of the die the view rests on - which need not be the one it hangs
        // on (`base`): come out of a die onto a sheet that is seen from close, the view may
        // still hang on the die it left. Kept by that small die's measure, the sheet around
        // it was pinned to the middle of the window and could not be slid at all.
        let fr = self.frame_of(self.rests_on());
        // (a sheet that is not as wide as the window, or not as tall, stays in the middle that way)
        let (mut rx, mut ry, mut up) = self.slack(fr.k);
        if loose {
            let far = ((fr.k - self.fit_k()) / 2.0).max(0.0);
            (rx, ry, up) = (rx.max(far), ry.max(far), up.max(far));
        }
        // (the view slides as a whole: every die in it by as much)
        self.cam.t.x += fr.t.x.clamp(-rx, rx) - fr.t.x;
        self.cam.t.y += fr.t.y.clamp(-ry, up) - fr.t.y;
    }

    /// The die whose sheet the view is kept on: the one it rests on - on the way from one
    /// die to another, the one it hangs on.
    pub fn rests_on(&self) -> usize {
        if !self.diving && self.here < self.store.dice.len() {
            self.here
        } else {
            self.base
        }
    }

    /// The fingers have let go of a sheet they brought closer: where that left a part of
    /// the window bare that the sheet could fill, the sheet glides there.
    pub fn rest_on_sheet(&mut self) {
        let d = self.die_in_view();
        let fr = self.frame_of(d);
        if Quat::from_m3(&fr.m).angle_to(&Quat::from_m3(&square(&fr.m))) > 1e-4 {
            return;
        }
        let (rx, ry, up) = self.slack(fr.k);
        let t = v3(fr.t.x.clamp(-rx, rx), fr.t.y.clamp(-ry, up), 0.0);
        if (t - fr.t).len() > 0.5 {
            let touched = self.touched;
            self.fly(d, Sim { m: fr.m, k: fr.k, t }, v3(0.0, 0.0, 0.0), None);
            self.touched = touched;
        }
    }

    /// How far a sheet that is seen squarely, `k` pixels to a unit of paper, can slide
    /// from the middle of the window before the window looks past its edge: to either
    /// side, down, and up. (It slides up until its foot is clear of the buttons: what
    /// stands there could not be reached otherwise. A sheet that is not as wide as the
    /// window, or not as tall - in a narrow window, seen whole or nearly - lies in the
    /// middle that way.)
    pub fn slack(&self, k: f64) -> (f64, f64, f64) {
        let (sx, sy) = self.stretch();
        let (w, h) = (self.w.max(50.0), self.h.max(50.0));
        let (rx, ry) = (((k - w / sx) / 2.0).max(0.0), ((k - h / sy) / 2.0).max(0.0));
        // (... or of a keyboard, while one is there: the line being written is raised above it)
        let under = (self.bar_h + 14.0).max(if self.cover > 0.0 { self.cover + 40.0 } else { 0.0 });
        let up = ry.max((k - (h - 2.0 * under) / sy) / 2.0);
        (rx, ry, up)
    }

    /// Turn die `d` by `dr` (a rotation in view space) around `pivot` (a point in view
    /// space; None: its centre). The die turns in its pip; everything inside turns with it.
    pub fn rotate_die(&mut self, d: usize, dr: &M3, pivot: Option<V3>) {
        self.anim = None;
        let fd = self.frame_of(d);
        let c = fd.t;
        let q = pivot.unwrap_or(c);
        let shift = q - (c + dr.mul_v(q - c));
        if self.store.dice[d].parent.is_some() {
            let local = fd.m.t().mul(dr).mul(&fd.m);
            let r = self.store.dice[d].rot.m3().mul(&local);
            self.store.dice[d].rot = Quat::from_m3(&r);
        }
        if d == self.base || self.store.is_ancestor(d, self.base) {
            self.cam.m = dr.mul(&self.cam.m);
            self.cam.t = c + dr.mul_v(self.cam.t - c) + shift;
        } else {
            self.cam.t = self.cam.t + shift;
        }
        self.cam.t.z = 0.0;
        self.touched = true;
        self.normalize();
    }

    // ------------------------------------------------------------ picking

    fn pick_in(&self, real: usize, virt: &mut Vec<usize>, fr: &Sim, x: f64, y: f64) -> Option<Pick> {
        let (x0, y0, x1, y1) = sheet();
        let lair = lair();
        let on: Option<(usize, f64, f64)> = None;
        for f in 0..6 {
            if fr.m.mul_v(FN[f]).z <= 0.004 {
                continue;
            }
            let (a, b) = self.face_aff(fr, f).inv().apply(x, y);
            let inside = a >= x0 && a <= x1 && b >= y0 && b <= y1;
            if !inside {
                continue;
            }
            // the die let into this sheet - where there is a way into it: under a view that
            // rests, the middle of a sheet is paper like the rest of it
            let slot = slot_of(f, 0);
            let kid = if virt.is_empty() { self.store.kid(real, slot) } else { None };
            // (of a column of dice it is the one the view lies in, or else the topmost)
            let kid = kid.map(|k| self.shown(k));
            if a >= lair.0 && a <= lair.2 && b >= lair.1 && b <= lair.3 && self.way_in(kid) {
                if child_k() * fr.k < 14.0 {
                    return Some(Pick { real, virt: virt.clone(), fr: *fr, face: Some((f, a, b)), in_pip: true });
                }
                // (a closed well: nobody goes in, and nothing is written on its lid)
                if kid.is_some_and(|c| self.store.closed(c)) {
                    return Some(Pick { real, virt: virt.clone(), fr: *fr, face: Some((f, a, b)), in_pip: true });
                }
                let rot = kid.map(|c| self.store.dice[c].rot).unwrap_or_else(|| default_rot(slot));
                let cfr = fr.mul(&column_sim(slot, &rot, kid.map(|c| self.store.rank(c)).unwrap_or(0)));
                let (creal, depth) = match kid {
                    Some(c) => (c, virt.len()),
                    None => {
                        virt.push(slot);
                        (real, virt.len() - 1)
                    }
                };
                let hit = self.pick_in(creal, virt, &cfr, x, y);
                let out = hit.unwrap_or_else(|| Pick { real: creal, virt: virt.clone(), fr: cfr, face: None, in_pip: false });
                virt.truncate(depth);
                return Some(out);
            }
            return Some(Pick { real, virt: virt.clone(), fr: *fr, face: Some((f, a, b)), in_pip: false });
        }
        on.map(|(f, a, b)| Pick { real, virt: virt.clone(), fr: *fr, face: Some((f, a, b)), in_pip: false })
    }

    pub fn pick(&mut self, x: f64, y: f64) -> Pick {
        let (top, tf) = self.top_die();
        let mut virt = Vec::new();
        self.pick_in(top, &mut virt, &tf, x, y)
            .unwrap_or(Pick { real: top, virt: Vec::new(), fr: tf, face: None, in_pip: false })
    }

    /// Make the die that was picked exist in the store.
    pub fn realize(&mut self, p: &Pick) -> usize {
        let mut d = p.real;
        for &s in &p.virt {
            d = self.store.ensure_child(d, s);
        }
        d
    }

    // ------------------------------------------------------------ layouts

    /// Every note is laid out anew (the day has changed, say).
    pub fn forget_layouts(&mut self) {
        self.cache.clear();
    }

    /// The notes of other notebooks that link to this note: to it by its number, by one of its names - or, where
    /// it is the notebook's title (the first note that begins with a heading), to the notebook itself.
    pub fn incoming_to(&self, id: u32) -> Vec<usize> {
        if self.library.incoming.is_empty() {
            return Vec::new();
        }
        let title = self.store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()).find(|b| b.text.starts_with('#')).map(|b| b.id);
        (0..self.library.incoming.len())
            .filter(|&i| {
                let to = self.library.incoming[i].to.trim();
                if to.is_empty() {
                    return title == Some(id);
                }
                matches!(self.index.resolve(to), Some(Target::Block { id: b, .. }) if b == id)
            })
            .collect()
    }

    /// The names for links of the notebooks this one links into.
    pub fn linked_books(&self) -> std::collections::BTreeSet<String> {
        let mut out = std::collections::BTreeSet::new();
        for b in self.store.dice.iter().flat_map(|d| d.faces.iter()).flat_map(|f| f.blocks.iter()) {
            let mut rest = b.text.as_str();
            while let Some(i) = rest.find("[[@") {
                rest = &rest[i + 3..];
                let id: String = rest.chars().take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit()).collect();
                if mark::valid_book(&id) {
                    out.insert(id);
                }
            }
        }
        out
    }

    /// What the files of the notebooks linked into are called is kept with the notes, as far as it is known:
    /// a link is then followed in a browser alone too (see `Store::beside`). Of notebooks no longer linked
    /// into, nothing is kept.
    pub fn note_beside(&mut self) {
        let linked = self.linked_books();
        let mut beside: std::collections::BTreeMap<String, String> = self.store.beside.iter().filter(|(id, _)| linked.contains(*id)).map(|(a, b)| (a.clone(), b.clone())).collect();
        for b in &self.library.books {
            if linked.contains(&b.id) && file_beside(&b.file) {
                beside.insert(b.id.clone(), b.file.clone());
            }
        }
        self.store.beside = beside;
    }

    /// The notebook is about to be written into its file: if it has no name for links yet, it is given one now.
    pub fn ensure_book(&mut self) {
        // (the launcher or the app may have given its file one meanwhile, for a link from another notebook: that one)
        if self.store.book.is_empty() && !self.store.ro && self.library.here && mark::valid_book(&self.library.me) {
            self.store.book = self.library.me.clone();
        }
        if self.store.book.is_empty() && !self.store.ro {
            const SIGNS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
            self.store.book = (0..12).map(|_| SIGNS[((host::rand() * SIGNS.len() as f64) as usize).min(SIGNS.len() - 1)] as char).collect();
        }
        self.note_beside();
    }

    /// What the launcher or the app says of the other notebooks of the folder, as JSON: the notebooks
    /// (`books`), the notes of one of them (`names`, with `of`), what links here (`in`).
    pub fn library_says(&mut self, json: &str) {
        let Some(j) = crate::json::parse(json) else { return };
        // (said by the page itself, not by a folder: a link into another notebook was followed and leads nowhere)
        if !j.get("nowhere").is_null() {
            self.toast(self.t().book_elsewhere);
            host::frame();
            return;
        }
        self.library.here = true;
        let text = |v: &crate::json::J, k: &str| v.get(k).str().to_string();
        if !j.get("books").is_null() {
            self.library.books = j.get("books").arr().iter().map(|b| Book { id: text(b, "id"), title: text(b, "title"), file: text(b, "file") }).collect();
            if !j.get("me").is_null() {
                self.library.me = text(&j, "me");
            }
            // (what the notes of a notebook are called may have changed since it was asked)
            self.library.asked.clear();
        }
        if !j.get("names").is_null() {
            let of = text(&j, "of");
            let names = j.get("names").arr().iter().map(|n| (n.at(0).int() as u32, n.at(1).str().to_string())).collect();
            self.library.names.insert(of, names);
        }
        if !j.get("in").is_null() {
            self.library.incoming = j
                .get("in")
                .arr()
                .iter()
                .map(|i| Incoming { book: text(i, "book"), title: text(i, "title"), from: i.get("from").int() as u32, head: text(i, "head"), to: text(i, "to") })
                .collect();
        }
        // a notebook was given a name for links so that a link to it could be written: now it is written
        if !j.get("named").is_null() {
            let (file, id) = (text(&j, "file"), text(&j, "named"));
            if let Some(b) = self.library.books.iter_mut().find(|b| b.file == file) {
                b.id = id.clone();
            }
            if let Some((f, note, start, said)) = self.library.naming.take() {
                if f == file && mark::valid_book(&id) {
                    self.write_link_to_book(note, start, &said, &id);
                }
            }
        }
        if !j.get("refused").is_null() {
            self.library.naming = None;
            self.toast(self.t().no_such_book);
        }
        // (the words of links into other notebooks, and the lists of what links here, are laid out anew)
        self.forget_layouts();
        self.store.epoch = fresh();
        self.suggest_live_again();
        host::frame();
    }


    pub fn is_editing(&self, id: u32) -> bool {
        self.edit.as_ref().map(|e| e.id == id).unwrap_or(false)
    }

    /// The type the style sheet gives the writing of whatever has this style.
    pub fn face_of(&mut self, style: u32) -> Face {
        if style == 0 {
            return Face::default();
        }
        if let Some(fc) = self.faces.get(&style) {
            return *fc;
        }
        let id = host::face(style);
        let any = host::face_num(2) > 0.0;
        let fc = if any { Face { id, k: host::face_num(0).clamp(0.05, 40.0), leading: host::face_num(1), align: host::face_num(3) as u8, any } } else { Face::default() };
        host::face(0);
        self.faces.insert(style, fc);
        fc
    }

    fn face_of_known(&self, style: u32) -> u32 {
        self.faces.get(&style).map(|f| f.id).unwrap_or(0)
    }

    /// From here to `type_off`, words are measured and painted in the type of this style.
    pub fn type_on(&mut self, style: u32) -> Face {
        let fc = self.face_of(style);
        if fc.any {
            host::face(style);
            self.meas.face = fc.id;
            self.typed = style;
        }
        fc
    }

    /// … and in the type of this note.
    pub fn type_of(&mut self, d: usize, f: usize, bi: usize) -> Face {
        let style = self.note_style(d, f, bi);
        self.type_on(style)
    }

    pub fn type_off(&mut self) {
        if self.typed != 0 {
            host::face(0);
            self.meas.face = 0;
            self.typed = 0;
        }
    }

    /// How a note is laid out: as it is written - or, while the caret is in it (`edit`), with its
    /// markup. While the page's text field shows the note being written in (see `FieldAt`), the
    /// note is as high as the field's writing: the field wraps its lines a little otherwise than
    /// the notebook would, and it is the field that is seen.
    pub fn layout_for(&mut self, d: usize, f: usize, bi: usize, edit: bool) -> Rc<Layout> {
        let lay = self.layout_base(d, f, bi, edit);
        if !edit {
            return lay;
        }
        let id = self.store.dice[d].faces[f].blocks[bi].id;
        let Some((h, ..)) = self.field_lu().filter(|_| self.field_of(id).is_some()) else { return lay };
        if (lay.h - h).abs() < 1e-6 {
            return lay;
        }
        if let Some((from, was, made)) = &self.field_lay {
            if Rc::ptr_eq(from, &lay) && *was == h {
                return made.clone();
            }
        }
        let mut tall = (*lay).clone();
        tall.h = h;
        let made = Rc::new(tall);
        self.field_lay = Some((lay, h, made.clone()));
        made
    }

    /// The field that lies over the note being written in, in the frame being drawn (or the one before) - if this is that note.
    pub fn field_of(&self, id: u32) -> Option<FieldAt> {
        self.field_now.filter(|at| at.id == id && self.own_field() && self.is_editing(id))
    }

    /// Is the note being written in the device's own text field here? Under fingers, on Android.
    pub fn own_field(&self) -> bool {
        self.fingers && self.android
    }

    /// What the page measured of the field over the note being written in, in units of the note's
    /// layout: how high its writing is, where the caret is (across, the top and the foot of its
    /// line), and where the selection begins and ends (the top of its first line, the foot of its last).
    pub fn field_lu(&self) -> Option<(f64, f64, f64, f64, f64, f64)> {
        let ed = self.edit.as_ref()?;
        let at = self.field_of(ed.id)?;
        let sh = self.field_shape.filter(|s| s.id == ed.id)?;
        let u = EM * at.k;
        Some((sh.h * u, sh.cx * u, sh.ct * u, sh.cb * u, sh.st * u, sh.sb * u))
    }

    fn layout_base(&mut self, d: usize, f: usize, bi: usize, edit: bool) -> Rc<Layout> {
        // (the type a style sheet gives the note decides how wide its words are, and how large)
        let style = self.note_style(d, f, bi);
        let fc = self.face_of(style);
        let k = if fc.any { fc.k } else { 1.0 };
        let b = &self.store.dice[d].faces[f].blocks[bi];
        let wlp = b.w / b.size * EM;
        // (where the style sheet gives pieces of notes room, a note is laid out by what it says
        // of this one: that goes by the sheet, and by what the note is - see `note_style`)
        let said = match self.note_keys.get(&(d, f, b.id)) {
            Some(k) if self.els_room => k.bytes().fold(0xcbf2_9ce4_8422_2325u64 ^ self.css_rev, |h, c| (h ^ c as u64).wrapping_mul(0x0100_0000_01b3)) | 1,
            _ => 0,
        };
        let key = (b.rev, wlp.to_bits(), fc.id ^ ((fc.any as u32) << 31), said);
        let rtl = self.rtl();
        let frame_no = self.frame_no;
        if let Some(c) = self.cache.get_mut(&(b.id, edit)) {
            if c.key == key && (!c.lay.live || c.epoch == self.store.epoch) {
                c.used = frame_no;
                return c.lay.clone();
            }
        }
        // (laid out in its own type, whatever is in force just now)
        let was = self.typed;
        if was != 0 || fc.id != 0 {
            host::face(if fc.id != 0 { style } else { 0 });
            self.meas.face = fc.id;
        }
        mark::set_leading(fc.leading, fc.align);
        let b = &self.store.dice[d].faces[f].blocks[bi];
        let waits = self.waits();
        let mut cx = Cx { meas: &mut self.meas, store: &self.store, index: &self.index, facts: &self.facts, library: &self.library, here: (d, f, b.id), waits };
        let opts = Opts { width: wlp / k, edit, unit: b.size / EM * k, rtl };
        // A style sheet that gives pieces of notes a size of their own, or room around them, is
        // asked what it makes of this note - laid out as ever, and written out for it - and the
        // note is laid out with that: its words as large as said, and what follows moved over.
        let known = match self.rooms_cache.get(&(b.id, edit)) {
            Some(c) if said != 0 && (c.0, c.1, c.2) == (b.rev, said, k.to_bits()) => Some(c.3.clone()),
            _ => None,
        };
        if let Some(rooms) = &known {
            mark::set_rooms(rooms.to_vec());
        }
        let mut lay = mark::layout(&b.text, &opts, &mut cx);
        if said != 0 && known.is_none() {
            let recs = match self.note_keys.get(&(d, f, b.id)) {
                Some(key) if !lay.items.is_empty() => host::note_rooms(key, &mark::as_dom(&b.text, &lay)),
                _ => Vec::new(),
            };
            let rooms = Rc::new(if recs.is_empty() { Vec::new() } else { mark::rooms_of(&b.text, &lay, &recs, k) });
            if !rooms.is_empty() {
                mark::set_rooms(rooms.to_vec());
                let waits = self.waits();
                let mut cx = Cx { meas: &mut self.meas, store: &self.store, index: &self.index, facts: &self.facts, library: &self.library, here: (d, f, b.id), waits };
                lay = mark::layout(&b.text, &opts, &mut cx);
            }
            if self.rooms_cache.len() > 4000 {
                self.rooms_cache.clear();
            }
            self.rooms_cache.insert((b.id, edit), (b.rev, said, k.to_bits(), rooms));
        }
        if k != 1.0 {
            lay.scale(k);
        }
        mark::set_leading(0.0, 0);
        if was != 0 || fc.id != 0 {
            // (what was in force before - nothing, as a rule - is in force again)
            host::face(was);
            self.meas.face = if was != 0 { self.face_of_known(was) } else { 0 };
        }
        let lay = Rc::new(lay);
        if self.cache.len() > self.cache_room {
            // what was not looked at in this frame or the one before goes; what is in
            // sight stays, however much that is
            self.cache.retain(|_, c| c.used + 1 >= frame_no);
            self.cache_room = (self.cache.len() * 2).max(4000);
        }
        self.cache.insert((b.id, edit), Cached { key, epoch: self.store.epoch, lay: lay.clone(), used: frame_no });
        lay
    }

    pub fn clear_layouts(&mut self) {
        self.cache.clear();
    }

    /// The reader has let a file fall that is too big to keep.
    pub fn too_big(&mut self, name: &str) {
        self.toast(&i18n::fill(self.t().too_big, name));
        host::frame();
    }

    // ------------------------------------------------------------ going places

    /// Where to look to see a target: die, face, point on paper, and zoom.
    pub fn spot(&mut self, t: &Target) -> Option<(usize, usize, f64, f64, f64)> {
        self.sync_index();
        match *t {
            Target::Block { die, face, id, off } => {
                let bi = self.store.block_at(die, face, id)?;
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let sn = self.seen(die, face, bi, lay.h);
                let b = &self.store.dice[die].faces[face].blocks[bi];
                let unit = b.size / EM;
                let wv = (lay.w * unit).max(b.size * 6.0);
                let mut k = (17.0 / b.size).min(0.84 * self.w / wv).min(MAX_K);
                // (a narrow window does not show a wide note whole and small, but as it is read,
                // from where its lines begin: the rest is slid to)
                let part = self.narrow() && self.talk.is_none() && k < self.cover_k();
                if part {
                    k = self.cover_k().min(MAX_K);
                }
                let top = if off > 0 {
                    lay.lines.iter().find(|l| l.s <= off && off <= l.e).map(|l| l.top).unwrap_or(0.0)
                } else {
                    0.0
                };
                let top = sn.y(top);
                let hv = ((sn.h - top) * unit).min(0.62 * self.h / k);
                let mid = if !part || wv * k <= 0.84 * self.w {
                    b.x + wv / 2.0
                } else if self.rtl() {
                    b.x + wv - 0.42 * self.w / k
                } else {
                    b.x + 0.42 * self.w / k
                };
                Some((die, face, mid, b.y + top * unit + hv / 2.0, k))
            }
            Target::Sketch { die, face, g } => {
                let bb = self.store.sketch_bbox(die, face, g)?;
                let ext = (bb.2 - bb.0).max(bb.3 - bb.1).max(1e-9);
                Some((die, face, (bb.0 + bb.2) / 2.0, (bb.1 + bb.3) / 2.0, (0.45 * self.min_side() / ext).min(MAX_K)))
            }
            Target::Source(i) => {
                let l = self.index.links.iter().find(|l| l.embed && l.to == Some(Target::Source(i)))?.clone();
                match l.from {
                    Origin::Block { id, .. } => self.spot(&Target::Block { die: l.die, face: l.face, id, off: 0 }),
                    _ => None,
                }
            }
            // (a sheet as a whole is not a spot on a sheet: it is gone to as a sheet)
            Target::Face { .. } => None,
        }
    }

    pub fn go_to(&mut self, t: &Target) -> bool {
        self.backs = None;
        self.several = None;
        // (a sheet as a whole: it is shown whole)
        if let Target::Face { die, face } = *t {
            if die >= self.store.dice.len() || face >= 6 {
                return false;
            }
            self.go_face(die, face);
            return true;
        }
        // (a line far down a long note: the note is wound on to it)
        if let Target::Block { die, face, id, off } = *t {
            if let Some(bi) = self.store.block_at(die, face, id) {
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let line = if off > 0 { lay.lines.iter().find(|l| l.s <= off && off <= l.e).map(|l| (l.top, l.h)) } else { Some((0.0, 0.0)) };
                if let Some((top, h)) = line {
                    self.show_part(die, face, bi, lay.h, (top - 2.0 * h).max(0.0), 5.0 * h);
                }
            }
        }
        let Some((d, f, a, b, k)) = self.spot(t) else { return false };
        // (where one has been lately is offered when finding)
        if let Target::Block { id, .. } = *t {
            self.store.recent.retain(|x| *x != id);
            self.store.recent.insert(0, id);
            self.store.recent.truncate(12);
        }
        self.history.push((self.base, self.cam, self.store.dice[self.base].rot, self.here));
        if self.history.len() > 60 {
            self.history.remove(0);
        }
        // a note that can be read with its whole sheet in the window is shown that way;
        // only small print is flown up to
        // (a narrow window shows no whole sheet to be read: there it is always flown up to)
        if k <= self.fit_k() * 1.5 && !self.narrow() {
            let to = self.show(d, f);
            self.fly(d, to, v3(0.0, 0.0, 0.0), None);
        } else {
            self.look_at(d, f, a, b, k);
        }
        self.flash = Some((*t, self.now));
        true
    }

    /// Go to a sheet of a die: square, upright, fitting the window.
    /// Whoever stands in a die that is out of sight - it went there under their feet, or a
    /// way back led into it - is brought out: to the sheet its closed well lies in.
    pub fn leave_closed(&mut self) -> bool {
        if !self.store.plain || self.anim.is_some() {
            return false;
        }
        let Some((d, f)) = self.store.closed_around(self.base) else { return false };
        let to = self.show(d, f);
        self.fly(d, to, v3(0.0, 0.0, 0.0), None);
        true
    }

    pub fn go_face(&mut self, d: usize, f: usize) {
        if d >= self.store.dice.len() || f >= 6 {
            return;
        }
        self.history.push((self.base, self.cam, self.store.dice[self.base].rot, self.here));
        let to = self.show(d, f);
        self.fly(d, to, v3(0.0, 0.0, 0.0), None);
    }

    /// Go to a sheet of a die and show all of it, whatever the window: a slide of a talk.
    pub fn go_whole(&mut self, d: usize, f: usize) {
        if d >= self.store.dice.len() || f >= 6 {
            return;
        }
        self.history.push((self.base, self.cam, self.store.dice[self.base].rot, self.here));
        let to = Sim { m: toward(&self.frame_of(d).m, f), k: self.fit_k(), t: v3(0.0, 0.0, 0.0) };
        self.fly(d, to, v3(0.0, 0.0, 0.0), None);
    }

    /// Fly to a point on a sheet, seen square and upright.
    pub fn look_at(&mut self, d: usize, f: usize, a: f64, b: f64, k: f64) {
        let m = toward(&self.frame_of(d).m, f);
        let p = sheet_point(&m, f, a, b);
        let mut to = Sim { m, k, t: -(m.mul_v(p) * k) };
        // (in a narrow window the sheet fills the window, wherever on it one looks)
        if self.narrow() && self.talk.is_none() {
            to.k = k.max(self.cover_k()).min(MAX_K);
            to.t = -(m.mul_v(p) * to.k);
            let (rx, ry, up) = self.slack(to.k);
            to.t = v3(to.t.x.clamp(-rx, rx), to.t.y.clamp(-ry, up), 0.0);
        }
        self.start_anim(d, to, p);
    }

    /// Turn the sheet that faces us most to face us fully, upright, and fit it in the window.
    pub fn fit(&mut self) {
        let d = self.die_in_view();
        let fr = self.frame_of(d);
        let mut to = Sim { m: square(&fr.m), k: self.fit_k(), t: v3(0.0, 0.0, 0.0) };
        // (in a narrow window the whole sheet is an overview: asked for again, the sheet is as it is read again)
        if self.narrow() && (fr.k / to.k - 1.0).abs() < 1e-3 && Quat::from_m3(&fr.m).angle_to(&Quat::from_m3(&to.m)) <= 1e-4 {
            to = self.rest(to.m);
        }
        self.fly(d, to, v3(0.0, 0.0, 0.0), None);
    }

    /// Fly so that die `die` is seen at `to`. `pivot` is the point of the die that travels
    /// in a straight line. The die turns in its well, and the well turns to face us.
    pub fn start_anim(&mut self, die: usize, to: Sim, pivot: V3) {
        self.fly(die, to, pivot, None);
    }

    /// Before a flight to the die `die`: where the way there leaves the column the view
    /// lies in - for another die of it, or for what lies in one - the view hangs on that
    /// die of the column from the start. The dice of a column lie exactly beneath each
    /// other: between them there is no way to be flown, and a flight that tried would
    /// arrive without anything having moved (see `step_to`).
    fn hop(&mut self, die: usize) {
        // the dice the view lies in, innermost first
        let mut way = Vec::new();
        let mut b = self.base;
        for _ in 0..=64 {
            let Some(x) = self.store.dice.get(b) else { return };
            way.push(b);
            match x.parent {
                Some((p, _)) => b = p,
                None => break,
            }
        }
        let mut a = die;
        for _ in 0..=64 {
            let Some(x) = self.store.dice.get(a) else { return };
            if x.above != NONE || x.below != NONE {
                let top = self.store.top(a);
                if let Some(b) = way.iter().copied().find(|b| *b != a && self.store.top(*b) == top) {
                    let was = self.frame_of(b);
                    let down = self.store.rank(a) > self.store.rank(b);
                    // (the die gone to lies where the one that is left lay)
                    (self.base, self.cam) = (a, was);
                    self.cam.t.z = 0.0;
                    (self.here, self.diving) = (a, false);
                    self.stand(a);
                    self.stepping = Some((b, was, self.now, down));
                    return;
                }
            }
            match x.parent {
                Some((p, _)) => a = p,
                None => return,
            }
        }
    }

    fn fly(&mut self, die: usize, to: Sim, pivot: V3, rot: Option<Quat>) {
        self.hop(die);
        // (a flight says anew where the view is: what was raised for a keyboard is forgotten)
        self.raise = 0.0;
        // (to another die: the dice in the middle of the sheets open for the way there)
        if die != self.here && !self.diving {
            self.dive_on();
        }
        (self.landed, self.goal) = (false, None);
        let from = self.frame_of(die);
        let (q0, q1) = (Quat::from_m3(&from.m), Quat::from_m3(&to.m));
        let (x0, x1) = (from.apply(pivot), to.apply(pivot));
        // a die is never seen turning askew: a turn that is not a square one is not shown at all
        let q0 = if square_turn(&from.m, &to.m) { q0 } else { q1 };
        let front = |m0: M3, pf: usize| -> M3 { toward(&m0, pf) };
        let mut chain: Vec<(usize, Quat, Quat)> = Vec::new();
        let mut inner = die;
        while let Some((p, slot)) = self.store.dice[inner].parent {
            if chain.len() > 64 {
                break;
            }
            let pf = slot_face(slot).0;
            let m0 = self.frame_of(p).m;
            let m1 = match rot {
                // back to exactly how it lay
                Some(r) if inner == die => to.m.mul(&face_basis(pf).mul(&r.m3()).t()),
                _ => front(m0, pf),
            };
            let start = if square_turn(&m0, &m1) { m0 } else { m1 };
            chain.push((p, Quat::from_m3(&start), Quat::from_m3(&m1)));
            inner = p;
        }
        let lz = (to.k / from.k).ln().abs();
        let far = ((x1 - x0).len() / self.min_side()).min(2.0);
        let turn = chain.iter().map(|c| c.1.angle_to(&c.2)).fold(q0.angle_to(&q1), f64::max);
        let dur = (320.0 + 170.0 * lz + 260.0 * turn + 140.0 * far).min(2600.0);
        self.anim = Some(Anim { die, q0, q1, k0: from.k, k1: to.k, p: pivot, x0, x1, t0: self.now, dur, chain });
        self.touched = true;
        host::frame();
    }

    /// Advance a running flight. Returns true while it is still going.
    pub fn step_anim(&mut self) -> bool {
        let Some(a) = &self.anim else { return false };
        let u = ((self.now - a.t0) / a.dur).clamp(0.0, 1.0);
        let e = u * u * u * (u * (u * 6.0 - 15.0) + 10.0);
        let m = a.q0.slerp(&a.q1, e).m3();
        let k = a.k0 * (a.k1 / a.k0).powf(e);
        let x = a.x0 + (a.x1 - a.x0) * e;
        let fr = Sim { m, k, t: x - m.mul_v(a.p) * k };
        let die = a.die;
        let turned: Vec<(usize, M3)> = a.chain.iter().map(|(d, p0, p1)| (*d, p0.slerp(p1, e).m3())).collect();
        let n = self.store.dice.len();
        if die >= n || turned.iter().any(|t| t.0 >= n) {
            self.anim = None;
            return false;
        }
        // from the inside out: each die lies in its well the way its own turn and
        // the turn of the die around it demand
        let (mut inner, mut im) = (die, m);
        for (outer, om) in turned {
            if let Some((p, slot)) = self.store.dice[inner].parent {
                if p == outer {
                    let pf = slot_face(slot).0;
                    self.store.dice[inner].rot = Quat::from_m3(&om.mul(&face_basis(pf)).t().mul(&im));
                }
            }
            inner = outer;
            im = om;
        }
        self.set_frame(die, fr);
        self.cam.t.z = 0.0;
        self.normalize();
        if u >= 1.0 {
            self.anim = None;
            // landed: on this die the view rests now - unless it is a small one that
            // was only turned where it lies
            let goal = self.goal.take().filter(|g| *g < self.store.dice.len());
            if goal.is_some() || self.frame_of(die).k >= 0.29 * self.fit_k() {
                (self.here, self.landed) = (goal.unwrap_or(die), true);
                self.stand(self.here);
                // the view hangs on the die it rests on. Not on one it has left sideways, for
                // another well or another column: from there nothing that is reckoned outwards
                // would find the die in view. Nor on one that lies in it, which it has come
                // out of: what is asked of the die in view - where a new note goes, how large
                // its sheet is drawn - is asked of the one the view hangs on.
                let h = self.here;
                if h != self.base {
                    let fr = self.frame_of(h);
                    (self.base, self.cam) = (h, fr);
                    self.cam.t.z = 0.0;
                    self.normalize();
                }
            }
            self.dive_check();
            if std::mem::take(&mut self.caret_owed) {
                self.caret_into_view();
            }
            return false;
        }
        true
    }

    pub fn back(&mut self) {
        let Some((base, cam, rot, here)) = self.history.pop() else {
            self.toast(self.t().nowhere_back);
            return;
        };
        if base >= self.store.dice.len() {
            return;
        }
        let p = cam.inv().apply(v3(0.0, 0.0, 0.0));
        self.fly(base, cam, p, Some(rot));
        // (the die the view rested on then is the one it rests on again)
        if here < self.store.dice.len() {
            if here != self.here && !self.diving {
                self.dive_on();
            }
            self.goal = Some(here);
        }
    }

    // ------------------------------------------------------------ for scripts and tests

    /// The state of the notebook in a few numbers, as JSON.
    pub fn probe(&mut self) -> String {
        self.sync_index();
        let blocks: usize = self.store.dice.iter().map(|d| d.faces.iter().map(|f| f.blocks.len()).sum::<usize>()).sum();
        let strokes: usize = self.store.dice.iter().map(|d| d.faces.iter().map(|f| f.strokes.len()).sum::<usize>()).sum();
        let mut o = format!(
            "{{\"base\":{},\"dice\":{},\"k\":{},\"blocks\":{},\"strokes\":{},\"sketches\":{},\"links\":{},\"dangling\":{},\"tool\":{},\"flying\":{},\"threads\":{},\"buttons\":{},\"history\":{}",
            self.base,
            self.store.dice.len(),
            self.cam.k,
            blocks,
            strokes,
            self.store.sketches.len(),
            self.index.links.iter().filter(|l| !l.again).count(),
            self.index.links.iter().filter(|l| l.to.is_none() && !mark::marker_tag(&l.name)).count(),
            self.tool as u32,
            self.anim.is_some() || self.stepping.is_some(),
            self.threads.len(),
            self.ui.len(),
            self.history.len(),
        );
        if let Some(e) = &self.edit {
            o.push_str(&format!(",\"edit\":{{\"die\":{},\"face\":{},\"id\":{},\"s\":{},\"e\":{},\"text\":", e.die, e.face, e.id, e.s, e.e));
            crate::json::esc(self.store.block(e.die, e.face, e.id).map(|b| b.text.as_str()).unwrap_or(""), &mut o);
            o.push('}');
        }
        o.push_str(&format!(
            ",\"sel\":{{\"die\":{},\"face\":{},\"blocks\":{},\"strokes\":{},\"ranges\":{}}}",
            self.sel.die,
            self.sel.face,
            self.sel.blocks.len(),
            self.sel.strokes.len(),
            self.sel.ranges.len()
        ));
        if let Some(t) = &self.talk {
            o.push_str(&format!(",\"talk\":{{\"at\":{},\"slides\":{}}}", t.at, t.slides.len()));
        }
        // (the languages that can be chosen just now: where to click for each)
        let langs: Vec<String> = self.ui.iter().filter_map(|b| if let BtnId::SetLang(i) = b.id { Some(format!("\"{}\":[{},{}]", LANGS[i].code, b.x + b.w / 2.0, b.y + b.h / 2.0)) } else { None }).collect();
        if !langs.is_empty() {
            o.push_str(&format!(",\"langs\":{{{}}}", langs.join(",")));
        }
        // (where the button is that begins a talk, or - in one - ends it)
        if let Some(b) = self.ui.iter().find(|b| b.id == BtnId::Talk) {
            o.push_str(&format!(",\"talk_btn\":[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0));
        }
        if let Some(f) = &self.film {
            o.push_str(&format!(",\"film\":{{\"at\":{},\"n\":{},\"playing\":{},\"here\":{}}}", f.at, f.list.len(), f.playing, !f.asked));
        }
        o.push_str(&format!(",\"plain\":{},\"aside\":{},\"unthreaded\":{},\"whole\":{}", self.store.plain, self.store.aside_count(), self.store.unthreaded, self.whole));
        // what is offered for the link that is being written: the names, the one picked, and where they stand
        if let Some(sg) = &self.suggest {
            o.push_str(&format!(",\"suggest\":{{\"pick\":{},\"items\":[", sg.pick));
            for (i, it) in sg.items.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                crate::json::esc(&it.1, &mut o);
            }
            o.push_str("],\"at\":[");
            let mut first = true;
            for i in 0..sg.items.len() {
                if let Some(b) = self.ui.iter().find(|b| b.id == BtnId::Suggest(i)) {
                    o.push_str(&format!("{}[{},{}]", if first { "" } else { "," }, b.x + b.w / 2.0, b.y + b.h / 2.0));
                    first = false;
                }
            }
            o.push_str("]}");
        }
        // the sheets that are offered to send to, the one Enter sends to, and where they stand
        if self.prompt.as_ref().is_some_and(|p| p.kind == PromptKind::Send) {
            let rows: Vec<&Btn> = self.ui.iter().filter(|b| matches!(b.id, BtnId::SendTo(_))).collect();
            o.push_str(",\"sends\":{\"items\":[");
            for (i, b) in rows.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                crate::json::esc(&b.label, &mut o);
            }
            let at: Vec<String> = rows.iter().map(|b| format!("[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0)).collect();
            o.push_str(&format!("],\"pick\":{},\"at\":[{}]}}", rows.iter().position(|b| b.on).map_or(-1, |i| i as i32), at.join(",")));
        }
        // the notes of one name that are laid out to choose from, the one picked, and where they stand
        if let Some(sv) = &self.several {
            o.push_str(&format!(",\"several\":{{\"pick\":{},\"n\":{},\"items\":[", sv.pick, self.index.shared_by(&sv.name).len()));
            let mut at = String::new();
            for (i, b) in self.ui.iter().filter(|b| matches!(b.id, BtnId::Several(_))).enumerate() {
                if i > 0 {
                    o.push(',');
                    at.push(',');
                }
                crate::json::esc(&b.label, &mut o);
                at.push_str(&format!("[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0));
            }
            o.push_str(&format!("],\"at\":[{at}]}}"));
        }
        // (where one has been of late, the latest first; and how many blocks of program wait)
        o.push_str(&format!(",\"recent\":[{}],\"waiting\":{}", self.store.recent.iter().take(4).map(|n| n.to_string()).collect::<Vec<_>>().join(","), self.waiting.len()));
        // (the groups under the three dots, where they are opened one by one; and the head that leads back to them)
        let groups: Vec<String> = self.ui.iter().filter(|b| matches!(b.id, BtnId::Group(Some(_)))).map(|b| format!("[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0)).collect();
        o.push_str(&format!(",\"compact\":{},\"more\":{},\"named\":\"{}\",\"groups\":[{}]", self.compact, self.more, self.named, groups.join(",")));
        // (and the buttons of what is done less often, by what they do)
        o.push_str(",\"telling\":");
        crate::json::esc(self.telling, &mut o);
        if let Some(h) = self.helping {
            let tabs: Vec<String> = self.ui.iter().filter(|b| matches!(b.id, BtnId::HelpPage(_))).map(|b| format!("[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0)).collect();
            o.push_str(&format!(",\"helping\":{},\"help_pages\":[{}]", h.page, tabs.join(",")));
        }
        let mut at = |name: &str, id: BtnId| {
            if let Some(b) = self.ui.iter().find(|b| b.id == id) {
                o.push_str(&format!(",\"{name}\":[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0));
            }
        };
        at("more_btn", BtnId::More);
        at("groups_btn", BtnId::Group(None));
        at("history_btn", BtnId::History);
        at("export_btn", BtnId::ExportDie);
        at("beneath_btn", BtnId::Beneath);
        at("level_btn", BtnId::Level);
        at("tools_btn", BtnId::Tools);
        at("home_btn", BtnId::Home);
        at("map_btn", BtnId::Map);
        at("today_btn", BtnId::Today);
        at("attach_btn", BtnId::Attach);
        at("lang_btn", BtnId::Lang);
        at("help_btn", BtnId::Help);
        at("notes_btn", BtnId::HelpNotes);
        at("into_btn", BtnId::Into);
        at("out_btn", BtnId::Out);
        at("above_btn", BtnId::Above);
        at("version_btn", BtnId::Version(0));
        at("restore_btn", BtnId::Restore);
        at("look_end_btn", BtnId::LookEnd);
        at("film_back_btn", BtnId::Film(-1));
        at("film_on_btn", BtnId::Film(1));
        at("film_play_btn", BtnId::FilmPlay);
        at("film_first_btn", BtnId::FilmAt(0));
        at("review_btn", BtnId::Review);
        at("pin_btn", BtnId::Op(Op::Pin));
        at("red_btn", BtnId::Ink(1));
        at("pen_btn", BtnId::Nib(0));
        at("marker_btn", BtnId::Nib(1));
        at("rubber_btn", BtnId::Nib(2));
        at("record_btn", BtnId::Record);
        at("lock_btn", BtnId::Lock);
        at("paper_btn", BtnId::Paper);
        at("share_btn", BtnId::Share);
        at("run_modules_btn", BtnId::RunModules);
        at("module_btn", BtnId::Module(0));
        at("roll_btn", BtnId::Roll);
        at("workings_btn", BtnId::Workings);
        at("threads_btn", BtnId::Threads);
        at("whole_btn", BtnId::Whole);
        at("me_btn", BtnId::Me);
        at("run_all_btn", BtnId::RunAll);
        at("run_one_btn", BtnId::RunModule(0));
        at("see_module_btn", BtnId::SeeModule(0));
        at("import_btn", BtnId::ImportMd);
        at("export_md_btn", BtnId::ExportMd);
        at("reader_btn", BtnId::ReaderCopy);
        at("write_btn", BtnId::Tool(Tool::Write));
        at("save_btn", BtnId::Save);
        at("undo_btn", BtnId::Undo);
        at("redo_btn", BtnId::Redo);
        at("find_btn", BtnId::Find);
        at("lasso_btn", BtnId::Tool(Tool::Lasso));
        at("delete_btn", BtnId::Op(Op::Delete));
        at("copy_btn", BtnId::Op(Op::Copy));
        at("cut_btn", BtnId::Op(Op::Cut));
        at("send_btn", BtnId::Op(Op::Send));
        at("paste_btn", BtnId::Paste);
        o.push_str(&format!(",\"fingers\":{},\"cover\":{},\"raise\":{},\"bar_h\":{},\"night\":{},\"room\":{},\"sheet\":[{},{}],\"fit\":{}", self.fingers, self.cover, self.raise, self.bar_h, crate::view::night(), room(), shape().0, shape().1, self.fit_k()));
        if let Some(b) = self.back_at {
            o.push_str(&format!(",\"back_at\":[{}]", b.iter().map(|v| format!("{v:.1}")).collect::<Vec<_>>().join(",")));
        }
        // (where the page's text field lies over the note being written in: left, top, width, how high its writing is, how large)
        if let Some(at) = self.field_now {
            let high = self.field_shape.filter(|s| s.id == at.id).map(|s| s.h * at.font).unwrap_or(0.0);
            o.push_str(&format!(",\"field\":[{:.1},{:.1},{:.1},{:.1},{:.2}]", at.x, at.y, at.w, high, at.font));
        }
        o.push_str(&format!(",\"space\":{}", self.space_probe()));
        {
            let d = self.die_in_view();
            let f = Self::facing(&self.frame_of(d).m).0;
            o.push_str(&format!(",\"front\":[{d},{f}]"));
            // (where the die in front is in its column, and how many dice the column has)
            o.push_str(&format!(",\"column\":[{},{}]", self.store.rank(d), self.store.column(d).len()));
            // (its level - and, while the list of levels is open, the levels listed: level, die, where to press)
            o.push_str(&format!(",\"level\":{}", self.store.level(d)));
            let rows: Vec<String> = self.ui.iter().filter_map(|b| if let BtnId::LevelGo(die, _) = b.id { Some(format!("[{},{},{},{}]", self.store.level(die), die, b.x + b.w / 2.0, b.y + b.h / 2.0)) } else { None }).collect();
            o.push_str(&format!(",\"levels\":[{}]", rows.join(",")));
            o.push(',');
            o.push_str(&self.tree_probe());
        }
        if let Some(b) = self.ui.iter().find(|b| matches!(b.id, BtnId::Mention(_))) {
            o.push_str(&format!(",\"mention_btn\":[{},{}]", b.x + b.w / 2.0, b.y + b.h / 2.0));
        }
        if self.recording {
            o.push_str(",\"recording\":true");
        }
        if let Some(name) = &self.previewed {
            o.push_str(",\"preview\":");
            crate::json::esc(name, &mut o);
        }
        if self.looking.is_some() {
            o.push_str(",\"looking\":true");
        }
        if let Some(v) = &self.versions {
            o.push_str(&format!(",\"versions\":{}", v.len()));
        }
        if let Some(r) = &self.review {
            // (and of the card that is shown: what on it is not writing - its handle, what it is, and where it is on the screen)
            let media: Vec<String> = self.card_seen.iter().map(|m| format!("[{},{},{},{},{},{}]", m.0, m.1, m.2, m.3, m.4, m.5)).collect();
            o.push_str(&format!(",\"review\":{{\"at\":{},\"cards\":{},\"shown\":{},\"media\":[{}],\"box\":[{},{},{},{}]}}", r.at, r.cards.len(), r.shown, media.join(","), self.card_box.0, self.card_box.1, self.card_box.2, self.card_box.3));
        }
        // (how many notes the search has to offer for what was typed)
        if let Some(text) = self.prompt.as_ref().filter(|p| matches!(p.kind, PromptKind::Find)).map(|p| p.text.clone()) {
            o.push_str(&format!(",\"offered\":{}", self.find_results(&text).len()));
            // (what they are called, whether a new note is offered after them, and which one Enter goes to)
            let (res, make, pick) = self.find_offer();
            o.push_str(",\"finds\":[");
            for (i, r) in res.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                crate::json::esc(&r.0, &mut o);
            }
            o.push_str(&format!("],\"find_new\":{make}"));
            if let Some(i) = pick {
                o.push_str(&format!(",\"picked\":{i}"));
            }
        }
        if let Some(p) = &self.prompt {
            o.push_str(",\"prompt\":");
            crate::json::esc(&p.text, &mut o);
            let asks = match p.kind {
                PromptKind::Find => "find",
                PromptKind::Send => "send",
                PromptKind::Name(_) => "drawing",
                PromptKind::SheetTags(..) => "tags",
                PromptKind::SheetName(..) => "title",
                PromptKind::DieName(_) => "die",
                PromptKind::NewDie(_) => "new die",
                PromptKind::Me => "me",
            };
            o.push_str(&format!(",\"asks\":\"{asks}\""));
        }
        if let Some(t) = &self.toast {
            o.push_str(",\"toast\":");
            crate::json::esc(&t.0, &mut o);
        }
        // the die the view rests on, and how much of the dice in the middle of the sheets shows
        o.push_str(&format!(",\"here\":{},\"diving\":{},\"dive\":{}", self.here, self.diving, self.dive));
        // the sheet in front: its tags, where its corner mark is, what the search panel
        // has marked on it, and the corners of what is set into its notes
        let d = self.die_in_view();
        let fr = self.frame_of(d);
        let f = Self::facing(&fr.m).0;
        let aff = self.face_aff(&fr, f);
        // (how large that die is drawn, and where its middle lies from the middle of the window)
        o.push_str(&format!(",\"view\":[{},{},{}]", fr.k, fr.t.x, fr.t.y));
        o.push_str(",\"tags\":");
        crate::json::esc(&self.store.dice[d].faces[f].tags, &mut o);
        o.push_str(",\"title\":");
        crate::json::esc(&self.store.dice[d].faces[f].title, &mut o);
        o.push_str(",\"die_name\":");
        crate::json::esc(&self.store.dice[d].name, &mut o);
        // what is known of it: begun, changed, by whom and by whom - and who writes here
        let m = &self.store.dice[d].faces[f].meta;
        o.push_str(&format!(",\"meta\":[{},{},", m.created.floor(), m.modified.floor()));
        crate::json::esc(&m.creator, &mut o);
        o.push(',');
        crate::json::esc(&m.modifier, &mut o);
        o.push_str("],\"me\":");
        crate::json::esc(&self.me, &mut o);
        // (the pips of the mark: beside them stands the level, which is pressed for something else)
        let mb = self.mark_box(d, f);
        let (mx, my) = aff.apply(if self.rtl() { mb.2 - MARK_AT.2 * 0.7 } else { mb.0 + MARK_AT.2 * 0.7 }, (mb.1 + mb.3) / 2.0);
        let (map, sheet_style) = (self.map, self.sheet_style(d, f));
        o.push_str(&format!(",\"mark\":[{mx},{my}],\"map\":{map},\"map_scroll\":{:.1},\"sheet_style\":{sheet_style}", self.map_scroll));
        let sought = self.sought();
        let found: usize = self.store.dice[d].faces[f].blocks.iter().map(|b| find_all(&b.text, &sought).len()).sum();
        // the pens beside its notes: the note, and where on the screen its pen is
        o.push_str(",\"pens\":[");
        if self.pens() {
            let boxes = self.note_boxes(d, f);
            let mut first = true;
            for bi in 0..boxes.len() {
                let id = self.store.dice[d].faces[f].blocks[bi].id;
                if let Some((px, py, s)) = self.pen_spot(d, f, bi, &boxes, fr.k) {
                    let (sx, sy) = aff.apply(px + s / 2.0, py + s / 2.0);
                    o.push_str(&format!("{}[{id},{sx},{sy}]", if first { "" } else { "," }));
                    first = false;
                }
            }
        }
        o.push(']');
        // (and where the first words of each are on the screen: what a finger held there chooses, on Android)
        o.push_str(",\"words\":[");
        let mut first = true;
        for bi in 0..self.store.dice[d].faces[f].blocks.len() {
            let (id, bx, by, size) = {
                let b = &self.store.dice[d].faces[f].blocks[bi];
                (b.id, b.x, b.y, b.size)
            };
            let lay = self.layout_for(d, f, bi, self.is_editing(id));
            let unit = size / EM;
            let Some(it) = lay.items.iter().find(|it| it.depth == 0 && it.kind == mark::Kind::Text && !it.text.trim().is_empty()) else { continue };
            let (lx, ly) = (it.x + it.w.min(2.0 * EM) / 2.0, it.y - it.px * 0.35);
            let (sx, sy) = aff.apply(bx + lx * unit, by + self.seen(d, f, bi, lay.h).y(ly) * unit);
            o.push_str(&format!("{}[{id},{sx:.1},{sy:.1}]", if first { "" } else { "," }));
            first = false;
        }
        o.push(']');
        o.push_str(&format!(",\"found\":{found},\"grips\":["));
        let from_right = self.rtl();
        let mut first = true;
        for bi in 0..self.store.dice[d].faces[f].blocks.len() {
            let (id, bx, by, size) = {
                let b = &self.store.dice[d].faces[f].blocks[bi];
                (b.id, b.x, b.y, b.size)
            };
            let lay = self.layout_for(d, f, bi, self.is_editing(id));
            let unit = size / EM;
            for it in lay.items.iter().filter(|it| it.depth == 0) {
                if let mark::Kind::Media { h, .. } = it.kind {
                    let (gx, gy) = aff.apply(bx + (if from_right { it.x } else { it.x + it.w }) * unit, by + self.seen(d, f, bi, lay.h).y(it.y + h) * unit);
                    o.push_str(&format!("{}[{gx},{gy},{},{}]", if first { "" } else { "," }, it.w, h));
                    first = false;
                }
            }
        }
        o.push(']');
        // long notes on the sheet in front, each with the place of its bar's handle on the screen, and how far it is wound on
        o.push_str(",\"long\":[");
        let mut first = true;
        for bi in 0..self.store.dice[d].faces[f].blocks.len() {
            let (id, bx, by, bw, size) = {
                let b = &self.store.dice[d].faces[f].blocks[bi];
                (b.id, b.x, b.y, b.w, b.size)
            };
            let editing = self.is_editing(id);
            let lay = self.layout_for(d, f, bi, editing);
            let sn = self.seen(d, f, bi, lay.h);
            if !sn.long {
                continue;
            }
            let unit = size / EM;
            let (_, _, bar) = self.bar_sides(if editing { bw / unit } else { (bw / unit).max(lay.w) }, true);
            let (ty, th) = sn.thumb(lay.h);
            let (hx, hy) = aff.apply(bx + bar * unit, by + (ty + th / 2.0) * unit);
            let (_, foot) = aff.apply(bx, by + sn.h * unit);
            o.push_str(&format!("{}[{hx},{hy},{},{foot}]", if first { "" } else { "," }, sn.at));
            first = false;
        }
        o.push(']');
        // the marks of links that come from out of sight, and whether their notes are laid out to choose from
        let marks: Vec<String> = self.threads.iter().filter(|t| t.back && t.pts.len() > 1).map(|t| format!("[{},{}]", t.pts[t.pts.len() / 2].0, t.pts[t.pts.len() / 2].1)).collect();
        o.push_str(&format!(",\"back_marks\":[{}],\"backs\":{}", marks.join(","), self.backs.is_some()));
        o.push_str(&format!(",\"layers\":{},\"layer_paints\":{}", self.layers.len(), self.layer_paints));
        // the lines of links: a point near the far end of each, and the link it belongs to
        let lines: Vec<String> = self.threads.iter().filter(|t| !t.back && t.pts.len() > 2).map(|t| format!("[{},{},{}]", t.pts[t.pts.len() - 2].0, t.pts[t.pts.len() - 2].1, t.link)).collect();
        o.push_str(&format!(",\"lines\":[{}]", lines.join(",")));
        o.push_str(&format!(",\"locked\":{},\"read_only\":{}", self.locked, self.store.ro));
        o.push_str(&format!(",\"connecting\":{}}}", self.connect.is_some()));
        o
    }

    /// Where a named thing is on the screen right now: "x y w h die face front", or nothing.
    /// The sheet in view as the words it shows, and the buttons as what they say: for
    /// the page to keep beside the picture, where a screen reader, the browser's search
    /// and its translation can read them. JSON: every note with where it lies on the
    /// screen (as the six numbers of a matrix, from the measure of its own lines).
    pub fn mirror(&mut self) -> String {
        let mut o = format!("{{\"lang\":\"{}\",\"rtl\":{},\"toast\":", self.language().code, self.rtl());
        crate::json::esc(self.toast.as_ref().map(|t| t.0.as_str()).unwrap_or(""), &mut o);
        o.push_str(",\"card\":");
        crate::json::esc(&self.card_said, &mut o);
        o.push_str(",\"buttons\":[");
        for (i, b) in self.ui.iter().enumerate() {
            if i > 0 {
                o.push(',');
            }
            o.push_str(&format!("{{\"x\":{:.1},\"y\":{:.1},\"w\":{:.1},\"h\":{:.1},\"on\":{},\"label\":", b.x, b.y, b.w, b.h, b.on));
            crate::json::esc(&b.label, &mut o);
            if let Some(tell) = self.told(b.id) {
                o.push_str(",\"tell\":");
                crate::json::esc(tell, &mut o);
            }
            o.push('}');
        }
        o.push_str("],\"notes\":[");
        if !self.map && !self.bare && self.review.is_none() {
            // (in a narrow window a sheet does not fill the window: the die it lies on shows around it, and is not the one meant)
            let (d, fr) = if self.narrow() {
                let d = self.die_in_view();
                (d, self.frame_of(d))
            } else {
                self.top_die()
            };
            let f = App::facing(&fr.m).0;
            let aff = self.face_aff(&fr, f);
            o.insert_str(1, &format!("\"die\":{d},\"face\":{f},\"sheet\":{},", {
                let mut s = String::new();
                let name = self.sheet_said(d, f);
                let tags = self.store.dice[d].faces[f].tags.trim();
                let mut name = if tags.is_empty() { name } else { format!("{name}: {tags}") };
                // (and what is known of it: when it was begun and changed, and by whom)
                for line in self.meta_lines(d, f) {
                    name = format!("{name} · {line}");
                }
                crate::json::esc(&name, &mut s);
                s
            }));
            // (in the order they are read in: from the top, and from the side writing begins at)
            let rtl = self.rtl();
            let mut order: Vec<usize> = (0..self.store.dice[d].faces[f].blocks.len()).collect();
            order.sort_by(|&a, &b| {
                let (a, b) = (&self.store.dice[d].faces[f].blocks[a], &self.store.dice[d].faces[f].blocks[b]);
                let side = |x: f64| if rtl { -x } else { x };
                a.y.partial_cmp(&b.y).unwrap_or(std::cmp::Ordering::Equal).then(side(a.x).partial_cmp(&side(b.x)).unwrap_or(std::cmp::Ordering::Equal))
            });
            let mut first = true;
            for bi in order {
                let (id, bx, by, bw, size) = {
                    let b = &self.store.dice[d].faces[f].blocks[bi];
                    (b.id, b.x, b.y, b.w, b.size)
                };
                let unit = size / EM;
                let editing = self.is_editing(id);
                let top = {
                    let shown = self.layout_for(d, f, bi, editing);
                    self.seen(d, f, bi, shown.h).at
                };
                let lay = self.layout_for(d, f, bi, false);
                let html = mark::as_html(&self.store.dice[d].faces[f].blocks[bi].text, &lay);
                if html.is_empty() {
                    continue;
                }
                let m = aff.at(bx, by - top * unit, unit);
                if !first {
                    o.push(',');
                }
                first = false;
                o.push_str(&format!("{{\"id\":{id},\"edit\":{editing},\"w\":{:.2},\"m\":[{:.5},{:.5},{:.5},{:.5},{:.2},{:.2}],\"html\":", bw / unit, m.a, m.b, m.c, m.d, m.e, m.f));
                crate::json::esc(&html, &mut o);
                o.push('}');
            }
        }
        o.push_str("]}");
        o
    }

    /// What was done to the words kept beside the picture: a link among them followed,
    /// a box ticked.
    pub fn mirror_go(&mut self, id: u32, name: &str) {
        let from = self.store.find_block(id).map(|(d, f)| (d, f, id));
        self.follow(name, from);
    }

    pub fn locate(&mut self, name: &str) -> String {
        self.sync_index();
        let (die, face, bb) = match self.index.resolve(name) {
            Some(Target::Block { die, face, id, .. }) => {
                let Some(bi) = self.store.block_at(die, face, id) else { return String::new() };
                let lay = self.layout_for(die, face, bi, self.is_editing(id));
                let b = &self.store.dice[die].faces[face].blocks[bi];
                let unit = b.size / EM;
                (die, face, (b.x, b.y, b.x + lay.w.max(EM) * unit, b.y + self.seen(die, face, bi, lay.h).h * unit))
            }
            Some(Target::Sketch { die, face, g }) => match self.store.sketch_bbox(die, face, g) {
                Some(bb) => (die, face, bb),
                None => return String::new(),
            },
            _ => return String::new(),
        };
        let fr = self.frame_of(die);
        let aff = self.face_aff(&fr, face);
        let (x0, y0) = aff.apply(bb.0, bb.1);
        let (x1, y1) = aff.apply(bb.2, bb.3);
        // (... and how wide and how high it is on its sheet, in the measure of the sheet: what lays notes out from outside asks for it)
        format!("[{},{},{},{},{},{},{},{},{}]", x0, y0, x1 - x0, y1 - y0, die, face, fr.m.mul_v(FN[face]).z, bb.2 - bb.0, bb.3 - bb.1)
    }

    // ------------------------------------------------------------ undo

    /// Remember the notebook as it is, before changing it. Changes with the same
    /// non-zero `key` made in quick succession (typing) share one memory.
    pub fn checkpoint(&mut self, key: u64) {
        self.touched = true;
        if key != 0 && key == self.cp_key && self.now - self.cp_time < 1500.0 {
            self.cp_time = self.now;
            return;
        }
        let snap = self.store.snapshot(self.undo.last());
        self.undo.push(snap);
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.cp_key = key;
        self.cp_time = self.now;
    }

    pub fn forget_typing(&mut self) {
        self.cp_key = 0;
    }

    /// What undo or redo has brought back is settled in. Says whether a note went that
    /// had come back empty, with nobody writing in it.
    fn after_restore(&mut self) -> bool {
        // (a note that comes back as it was before its first letter is no note)
        let gone = self.store.drop_empty(self.edit.as_ref().map(|e| e.id)) > 0;
        // (what undo brings back is as it was then, with what was known of it then)
        self.store.settle();
        self.cache.clear();
        self.sel = Sel::default();
        self.cp_key = 0;
        self.sync_index();
        // (what has come back may lie beyond the sheets as they are)
        if self.make_room(true) {
            self.normalize();
            self.arrive_now();
        }
        if let Some(ed) = self.edit.clone() {
            match self.store.block(ed.die, ed.face, ed.id) {
                Some(b) => {
                    let n = b.text.len();
                    host::edit(&b.text, n, n);
                    if let Some(e) = &mut self.edit {
                        e.s = n;
                        e.e = n;
                    }
                }
                None => {
                    self.edit = None;
                    host::blur();
                }
            }
        }
        gone
    }

    pub fn undo(&mut self) {
        match self.undo.pop() {
            Some(s) => {
                self.redo.push(self.store.snapshot(Some(&s)));
                self.store.restore(&s);
                // (without the empty note the notebook may be as it was a step earlier,
                // before the note was begun: that step is taken with this one)
                if self.after_restore() && self.undo.last().is_some_and(|prev| self.store.is_as(prev)) {
                    self.undo.pop();
                }
            }
            None => self.toast(self.t().nothing_undo),
        }
    }

    pub fn redo(&mut self) {
        match self.redo.pop() {
            Some(s) => {
                self.undo.push(self.store.snapshot(Some(&s)));
                self.store.restore(&s);
                self.after_restore();
            }
            None => self.toast(self.t().nothing_redo),
        }
    }
}
