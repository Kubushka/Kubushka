//! Kubushka - a notebook on a die.
//!
//! A die floats in ink. Its six faces are sheets of paper to write and draw
//! on; in the middle of each is a well that holds a smaller die, and it lies in
//! such a well of a bigger one itself. Notes link to each other, show each other, and know who
//! links to them.
//!
//! This crate is the whole program. It compiles to WebAssembly and paints on
//! a canvas through the handful of functions in `host`; `web/boot.js` is the
//! thin shim on the other side. `src/bin/weave.rs` binds the compiled program,
//! every one of its source files and the notes into a single HTML file that
//! can write itself out again: a quine with a notebook inside.

pub mod act;
pub mod app;
pub mod geom;
pub mod help;
pub mod host;
pub mod i18n;
pub mod json;
pub mod mark;
pub mod menus;
pub mod model;
pub mod query;
pub mod seed;
pub mod space;
pub mod tree;
pub mod view;

use app::App;
use std::cell::RefCell;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn with<R: Default>(now: f64, f: impl FnOnce(&mut App) -> R) -> R {
    APP.with(|a| match a.try_borrow_mut() {
        Ok(mut g) => match g.as_mut() {
            Some(app) => {
                if now > 0.0 {
                    app.now = now;
                }
                f(app)
            }
            None => R::default(),
        },
        Err(_) => R::default(),
    })
}

/// Take ownership of a string that the host has written into memory from `alloc`.
unsafe fn take(p: *mut u8, n: usize) -> String {
    if n == 0 || p.is_null() {
        return String::new();
    }
    String::from_utf8_lossy(&Vec::from_raw_parts(p, n, n)).into_owned()
}

#[no_mangle]
pub extern "C" fn alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

#[no_mangle]
pub extern "C" fn init(w: f64, h: f64) {
    std::panic::set_hook(Box::new(|info| host::log(&format!("kubushka: {info}"))));
    APP.with(|a| {
        let mut app = App::new(w, h);
        app.reshape();
        *a.borrow_mut() = Some(app);
    });
}

/// Hand over one of the program's own source files.
/// # Safety
/// Both strings must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn add_source(pp: *mut u8, pn: usize, tp: *mut u8, tn: usize) {
    let (path, text) = (take(pp, pn), take(tp, tn));
    with(0.0, |app| app.store.sources.push((path, text)));
}

/// Load the notebook. Anything that is not a notebook starts a fresh one.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn load(p: *mut u8, n: usize) {
    let text = take(p, n);
    with(0.0, |app| app.load(&text));
    host::frame();
}

#[no_mangle]
pub extern "C" fn resize(w: f64, h: f64) {
    with(0.0, |app| {
        // (a window that changes its shape changes nothing in the notebook: it is not
        // unsaved because of that)
        let touched = app.touched;
        // (a view that is on its way arrives first - where it was going, and not where the window happens to
        // find it: the keyboard of a phone that goes, a tab that comes to the front, change the shape of the
        // window in the middle of a way, and the way was asked for)
        if app.anim.is_some() {
            app.land();
        }
        let old = app.min_side();
        app.w = w;
        app.h = h;
        // (what is written needs as much room as ever: in a narrower window, more of the sheet)
        app.reshape();
        app.rescale(old);
        app.normalize();
        // the sheet in front takes the new shape of the window
        app.arrive_now();
        // (a talk stays at its slide)
        app.talk_show();
        app.touched = touched;
    });
    host::frame();
}

/// What the hand is: a finger (1) wants larger buttons than a pointer does, and has no keys beside it.
/// On Android (2, with the finger) the device's own text field is written in, and a tap writes only in a
/// note that is chosen.
#[no_mangle]
pub extern "C" fn hands(fingers: u32, now: f64) {
    with(now, |app| {
        app.fingers = fingers & 1 != 0;
        app.android = fingers & 2 != 0;
    });
    host::frame();
}

/// Whether the page can have the whole screen (1), has it (2), or cannot (0).
#[no_mangle]
pub extern "C" fn whole(state: u32, now: f64) {
    with(now, |app| {
        app.whole = state.min(2) as u8;
    });
    host::frame();
}

/// What the modules of the notebook have made (see `App::modules_are`).
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn modules(p: *mut u8, n: usize, now: f64) {
    let said = take(p, n);
    with(now, |app| app.modules_are(&said));
}

/// What a filter finds, as JSON at `out_ptr()`: for the plugins of the notebook.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn module_query(p: *mut u8, n: usize, near: u32) -> usize {
    let filter = take(p, n);
    let json = with(0.0, |app| {
        app.sync_index();
        // (`sheet:here` and `die:here` are meant from the note that asks)
        let at = app.store.dice.iter().enumerate().find_map(|(d, die)| die.faces.iter().position(|f| f.blocks.iter().any(|b| b.id == near)).map(|f| (d, f)));
        let here = at.filter(|_| near != 0).map(|(d, f)| (d, f, near)).unwrap_or((usize::MAX, usize::MAX, 0));
        crate::query::things(&app.store, &filter, here, &app.facts)
    });
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

/// A plugin changes notes (see `App::module_edit`): how many changes were made.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn module_edit(p: *mut u8, n: usize, now: f64) -> u32 {
    let json = take(p, n);
    with(now, |app| app.module_edit(&json))
}

/// A note by its number - or (0) the note in hand - as JSON at `out_ptr()` (or `null`).
#[no_mangle]
pub extern "C" fn module_here(which: u32) -> usize {
    let json = with(0.0, |app| app.module_here(which));
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

/// A plugin has something to say: it is shown as a notice.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn say(p: *mut u8, n: usize, now: f64) {
    let said = take(p, n);
    with(now, |app| app.toast(&said));
    host::frame();
}

/// What the launcher or the app says of the other notebooks of the folder (see `App::library_says`).
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn library(p: *mut u8, n: usize, now: f64) {
    let said = take(p, n);
    with(now, |app| app.library_says(&said));
}

/// Go where an address says (`#go=…`, see `App::go_deep`).
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn go_deep(p: *mut u8, n: usize, now: f64) {
    let what = take(p, n);
    with(now, |app| app.go_deep(&what));
}

/// The notebook is about to be written into its file: its name for links, if it has none yet - and what that is.
#[no_mangle]
pub extern "C" fn name_for_links() -> usize {
    let id = with(0.0, |app| {
        app.ensure_book();
        app.store.book.clone()
    });
    OUT.with(|o| {
        *o.borrow_mut() = id.into_bytes();
        o.borrow().len()
    })
}

/// Can the browser hand a file to another app (1)?
#[no_mangle]
pub extern "C" fn sharing(on: u32, now: f64) {
    with(now, |app| app.can_share = on != 0);
    host::frame();
}

/// Is the paper dark and the ink light (1), or the other way round? The ink that no style names
/// changes with it: the page asks its style sheets anew, and so every style is asked for anew.
#[no_mangle]
pub extern "C" fn night(on: u32, now: f64) {
    view::set_night(on != 0);
    with(now, |app| renew_styles(app, true));
    host::frame();
}

/// How much of the foot of the window lies under a keyboard on the screen.
#[no_mangle]
pub extern "C" fn cover(px: f64, now: f64) {
    with(now, |app| app.set_cover(px));
    host::frame();
}

/// Something a style sheet waited for has arrived - a font, or (`all`) a style sheet it fetches:
/// words are measured anew, notes laid out anew, and (`all`) every style asked for anew.
#[no_mangle]
pub extern "C" fn styles_changed(all: u32, now: f64) {
    with(now, |app| renew_styles(app, all != 0));
    host::frame();
}

/// (`all`: the page has forgotten every style it was asked for, and with them their numbers)
fn renew_styles(app: &mut App, all: bool) {
    app.css_gen = app.css_gen.wrapping_add(1);
    app.faces.clear();
    app.meas.clear();
    app.clear_layouts();
    if all {
        app.styles.clear();
        app.tag_styles.clear();
        app.note_keys.clear();
        app.dom_cache.clear();
    }
}

/// A style says something else than it did: what was painted with it is painted anew.
/// (`moving`: because it is one that moves, and time has gone by - not because
/// something it waited for has arrived.)
#[no_mangle]
pub extern "C" fn restyle(moving: u32, now: f64) {
    with(now, |app| {
        app.css_gen = app.css_gen.wrapping_add(1);
        if moving != 0 {
            app.css_moved = app.css_moved.wrapping_add(1);
        }
        app.faces.clear();
    });
    host::frame();
}

#[no_mangle]
pub extern "C" fn frame(now: f64) {
    with(now, |app| {
        app.settle_check();
        app.rest_check();
        app.dive_check();
        app.dive_step();
        app.film_check();
        app.meta_check();
        let flying = app.step_anim();
        app.draw();
        if flying {
            host::frame();
        }
    });
}

#[no_mangle]
#[allow(clippy::too_many_arguments)]
pub extern "C" fn pointer(kind: u32, id: i32, x: f64, y: f64, pressure: f64, ptype: u32, button: i32, mods: u32, now: f64, at: f64) {
    with(now, |app| {
        // (`at`: when the hand did it. The page may get to it late - it was busy, or the
        // browser hands fingers on only with its frames - and a finger that set off at
        // once must not seem to have rested for that)
        app.felt = Some(if at.is_finite() && at > 0.0 { at.min(now) } else { now });
        app.pointer(kind, id, x, y, pressure, ptype, button, mods)
    });
}

#[no_mangle]
pub extern "C" fn wheel(x: f64, y: f64, dx: f64, dy: f64, mods: u32, now: f64) {
    with(now, |app| app.wheel(x, y, dx, dy, mods));
}

/// A key went down. Returns 1 when the notebook has dealt with it.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn key(p: *mut u8, n: usize, mods: u32, now: f64) -> u32 {
    let k = take(p, n);
    with(now, |app| app.key(&k, mods)) as u32
}

/// A key came up (the notebook only cares about Ctrl: letting go of it lets a
/// die that was being turned or zoomed come to rest).
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn key_up(p: *mut u8, n: usize, now: f64) {
    let k = take(p, n);
    with(now, |app| app.key_up(&k));
}

/// The text in the host's text field changed.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn editor_input(p: *mut u8, n: usize, s: u32, e: u32, back: u32, now: f64) {
    let text = take(p, n);
    with(now, |app| app.editor_input(&text, s as usize, e as usize, back != 0));
}

#[no_mangle]
pub extern "C" fn editor_sel(s: u32, e: u32, back: u32, now: f64) {
    with(now, |app| app.editor_sel(s as usize, e as usize, back != 0));
}

/// The host has measured the text field that lies over the note being written in (see `FieldShape`):
/// how high its writing is, where its caret is, and where its selection begins and ends - in letters of the field.
#[no_mangle]
pub extern "C" fn field_shape(h: f64, cx: f64, ct: f64, cb: f64, st: f64, sb: f64, now: f64) {
    with(now, |app| app.field_shaped(h, cx, ct, cb, st, sb));
    host::frame();
}

/// Write the notebook as JSON; returns its length. The bytes are at `out_ptr()`.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn export(p: *mut u8, n: usize) -> usize {
    let stamp = take(p, n);
    let json = with(0.0, |app| app.export(&stamp));
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

/// The state of the notebook in a few numbers, as JSON at `out_ptr()` (for scripts and tests).
#[no_mangle]
pub extern "C" fn probe() -> usize {
    let json = with(0.0, |app| app.probe());
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

/// The sheet in view as words, and the buttons as what they say (see `App::mirror`):
/// JSON at `out_ptr()`.
#[no_mangle]
pub extern "C" fn mirror() -> usize {
    let json = with(0.0, |app| app.mirror());
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

/// A link among those words was followed: the note it stands in, and its name.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn mirror_go(p: *mut u8, n: usize, id: u32, now: f64) {
    let name = take(p, n);
    with(now, |app| app.mirror_go(id, &name));
    host::frame();
}

/// A box among them was ticked: the note, and where in it the box is written.
#[no_mangle]
pub extern "C" fn mirror_box(id: u32, at: u32, now: f64) {
    with(now, |app| app.mirror_box(id, at as usize));
    host::frame();
}

/// Where a named note or sketch is on the screen, as JSON at `out_ptr()` (for scripts and tests).
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn locate(p: *mut u8, n: usize) -> usize {
    let name = take(p, n);
    let json = with(0.0, |app| app.locate(&name));
    OUT.with(|o| {
        *o.borrow_mut() = json.into_bytes();
        o.borrow().len()
    })
}

#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// A piece of media has loaded, or moved on: lay out and paint again.
#[no_mangle]
pub extern "C" fn media_changed(relayout: u32) {
    with(0.0, |app| {
        if relayout != 0 {
            app.clear_layouts();
        }
    });
    host::frame();
}

/// A file has been put into the notebook under `name`; `x`, `y` say where it
/// was dropped (negative: nowhere in particular). `ok` 0: it was too big to keep.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn attached(p: *mut u8, n: usize, x: f64, y: f64, ok: u32, now: f64) {
    let name = take(p, n);
    with(now, |app| {
        if ok == 0 {
            app.too_big(&name);
        } else {
            app.attached(&name, if x >= 0.0 && y >= 0.0 { Some((x, y)) } else { None });
        }
    });
}

/// Words were dropped on the paper.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn dropped(p: *mut u8, n: usize, x: f64, y: f64, now: f64) {
    let text = take(p, n);
    with(now, |app| app.dropped_text(&text, Some((x, y))));
}

/// Words were pasted while no note was being written in.
/// # Safety
/// The string must come from `alloc` and be fully written.
#[no_mangle]
pub unsafe extern "C" fn pasted(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    // (where the pointer is - if it has been anywhere)
    with(now, |app| {
        let at = Some(app.hover).filter(|h| h.0 >= 0.0 && h.1 >= 0.0);
        app.pasted(&text, at);
    });
}

/// Counts changes of content, so the host can keep a draft.
#[no_mangle]
pub extern "C" fn rev() -> u32 {
    // (an earlier version that is only looked at is no change)
    with(0.0, |app| app.looking.as_ref().map(|l| l.rev).unwrap_or(app.store.rev))
}

/// The earlier versions the page carries: a line each, its name and what to call it.
#[no_mangle]
pub unsafe extern "C" fn versions(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    with(now, |app| app.versions_are(&text));
    host::frame();
}

/// An earlier version, to be looked at.
#[no_mangle]
pub unsafe extern "C" fn look_back(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    with(now, |app| app.look_back(&text));
    host::frame();
}

/// Another copy of the notebook, to be taken in: the state both come from (or
/// nothing), and on the next line the copy.
#[no_mangle]
pub unsafe extern "C" fn merge(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    with(now, |app| app.merge_with(&text));
    host::frame();
}

/// What was saved elsewhere while the notebook lay open here, to be taken in: as
/// for `merge`. `how`: whether the notebook is then what the file is (see `App::taken`).
#[no_mangle]
pub unsafe extern "C" fn taken(p: *mut u8, n: usize, how: u32, now: f64) {
    let text = take(p, n);
    with(now, |app| app.taken(&text, how));
    host::frame();
}

/// Would one state of the notes bring anything to another (see `App::brings`)?
#[no_mangle]
pub unsafe extern "C" fn brings(p: *mut u8, n: usize) -> u32 {
    let text = take(p, n);
    crate::app::App::brings(&text) as u32
}

/// Is the reader in the middle of something that must not change under their hands?
/// (1: a note is being written; 2: something else - a stroke, a look back, a talk.)
#[no_mangle]
pub extern "C" fn busy() -> u32 {
    with(0.0, |app| app.edit.is_some() as u32 | (app.busy_else() as u32) << 1)
}

/// Files of Markdown, to be taken in as notes: of each its name, a sign that
/// parts them (U+001F), its text, and a sign that ends it (U+001E).
#[no_mangle]
pub unsafe extern "C" fn import_notes(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    with(now, |app| app.import_notes(&text));
    host::frame();
}

/// What another program hands the notebook, as notes (as for `import_notes`): they
/// get a die of their own that holds nothing yet.
#[no_mangle]
pub unsafe extern "C" fn shared(p: *mut u8, n: usize, now: f64) {
    let text = take(p, n);
    with(now, |app| app.shared(&text));
    host::frame();
}

/// The words the host asks for a password with, a line each, at `out_ptr()`.
#[no_mangle]
pub extern "C" fn lock_words() -> usize {
    let words = with(0.0, |app| app.lock_words());
    OUT.with(|o| {
        *o.borrow_mut() = words.into_bytes();
        o.borrow().len()
    })
}

/// The lock: 1 the notebook has just been locked, 0 the lock is off again, 2 there
/// is no cipher to be had here, 3 it was opened with its password.
#[no_mangle]
pub extern "C" fn lock_state(state: u32, now: f64) {
    with(now, |app| {
        match state {
            1 => {
                app.locked = true;
                app.touched = true;
                app.toast(app.t().locked);
            }
            0 => {
                app.locked = false;
                app.touched = true;
                app.toast(app.t().unlocked);
            }
            3 => app.locked = true,
            _ => app.toast(app.t().no_lock),
        }
        host::frame();
    });
}

/// Show a slide as it is to be printed (-1: printing is over).
#[no_mangle]
pub extern "C" fn print_page(i: i32, now: f64) {
    with(now, |app| app.print_page(i));
}

/// The microphone: 1 it is being recorded, 0 no longer, 2 it could not be had.
#[no_mangle]
pub extern "C" fn recording(state: u32, now: f64) {
    with(now, |app| {
        app.recording = state == 1;
        if state == 2 {
            app.toast(app.t().no_mic);
        }
        host::frame();
    });
}

/// Begin a talk (1) or end it (0).
#[no_mangle]
pub extern "C" fn talk(on: u32, now: f64) {
    with(now, |app| {
        if on != 0 {
            app.talk_start();
        } else {
            app.talk_end();
        }
        host::frame();
    });
}

/// Keep sheets as pictures (1), or paint every sheet anew for every frame (0).
#[no_mangle]
pub extern "C" fn layers(on: u32) {
    with(0.0, |app| {
        app.layers_on = on != 0;
        for (_, l) in app.layers.drain() {
            host::layer_drop(l.id);
        }
        host::frame();
    });
}

/// Has anything been changed, or looked at from elsewhere, since loading?
#[no_mangle]
pub extern "C" fn touched() -> u32 {
    with(0.0, |app| match &app.looking {
        Some(l) => (l.touched || l.rev != l.saved_rev) as u32,
        None => (app.touched || app.store.rev != app.saved_rev) as u32,
    })
}

/// Has anything been written, drawn or taken away since loading or saving? (Not: looked
/// at from elsewhere - a view that moved is saved with the rest, and no loss without it.)
#[no_mangle]
pub extern "C" fn changed() -> u32 {
    with(0.0, |app| match &app.looking {
        Some(l) => (l.rev != l.saved_rev) as u32,
        None => (app.store.rev != app.saved_rev) as u32,
    })
}

/// The notes that were loaded are a draft, newer than the file.
#[no_mangle]
pub extern "C" fn unsaved() {
    with(0.0, |app| {
        app.saved_rev = u32::MAX;
        app.toast(app.t().draft);
    });
}

/// The host has written the file - the notes as they stood at `rev`: what was written
/// while the file was on its way is not saved yet. (4: it was saved unasked, and
/// nothing is said of it.)
#[no_mangle]
pub extern "C" fn saved(ok: u32, rev: u32) {
    with(0.0, |app| {
        // (an earlier version that is looked at is not what was written: then as it ever was)
        let rev = if app.looking.is_none() && rev <= app.store.rev { rev } else { app.store.rev };
        if ok == 2 {
            // (the file is no longer the one that was opened: the host asks where to save)
            app.toast(app.t().changed_elsewhere);
        } else if ok == 3 {
            // (what somebody else had saved meanwhile was taken in, and all of it saved)
            app.saved_rev = rev;
            app.touched = false;
            let said = format!("{} · {}", app.last_merge, app.t().saved);
            app.toast(&said);
        } else if ok == 4 {
            app.saved_rev = rev;
            app.touched = false;
        } else if ok != 0 {
            app.saved_rev = rev;
            app.touched = false;
            app.toast(app.t().saved);
        } else {
            app.toast(app.t().not_saved);
        }
    });
    host::frame();
}
