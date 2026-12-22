//! The only door to the outside world. In the browser these are imports
//! implemented by `web/boot.js`; natively (tests, the weave tool) they are stubs.

use crate::geom::Aff;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

#[cfg(target_arch = "wasm32")]
mod sys {
    #[link(wasm_import_module = "env")]
    extern "C" {
        pub fn c_clear(rgba: u32);
        pub fn c_save();
        pub fn c_restore();
        pub fn c_xf(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
        pub fn c_begin();
        pub fn c_move(x: f64, y: f64);
        pub fn c_line(x: f64, y: f64);
        pub fn c_quad(cx: f64, cy: f64, x: f64, y: f64);
        pub fn c_cubic(ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64);
        pub fn c_close();
        pub fn c_circle(x: f64, y: f64, r: f64);
        pub fn c_rect(x: f64, y: f64, w: f64, h: f64);
        pub fn c_fill(rgba: u32);
        pub fn c_stroke(rgba: u32, width: f64);
        pub fn c_clip();
        pub fn c_alpha(a: f64);
        pub fn c_dash(a: f64, b: f64);
        pub fn c_font(bits: u32, px: f64);
        pub fn c_text(p: *const u8, n: usize, x: f64, y: f64, rgba: u32);
        pub fn c_measure(bits: u32, px: f64, p: *const u8, n: usize) -> f64;
        pub fn h_log(p: *const u8, n: usize);
        pub fn h_frame();
        pub fn h_wake(ms: f64);
        pub fn h_pending() -> u32;
        pub fn h_edit(p: *const u8, n: usize, s: u32, e: u32);
        pub fn h_edit_sel(s: u32, e: u32, back: u32);
        pub fn h_edit_at(x: f64, y: f64);
        #[allow(clippy::too_many_arguments)]
        pub fn h_field(on: u32, x: f64, y: f64, w: f64, font: f64, lh: f64, ink: u32, rtl: u32, face: u32, top: f64, bot: f64, p: *const u8, n: usize);
        pub fn h_blur();
        pub fn h_open(p: *const u8, n: usize);
        pub fn h_library(kind: u32, p: *const u8, n: usize);
        pub fn h_save();
        pub fn h_copy(p: *const u8, n: usize);
        pub fn h_cursor(i: u32);
        pub fn h_rand() -> f64;
        pub fn h_today(out: *mut u8) -> usize;
        pub fn h_now() -> f64;
        pub fn h_local_day(secs: f64) -> i32;
        pub fn h_when(secs: f64, out: *mut u8, cap: usize) -> usize;
        pub fn h_me(out: *mut u8, cap: usize) -> usize;
        pub fn h_set_me(p: *const u8, n: usize);
        pub fn h_lang(out: *mut u8, cap: usize) -> usize;
        pub fn h_numbers(out: *mut u8, cap: usize) -> usize;
        pub fn h_weekdays(out: *mut u8, cap: usize) -> usize;
        pub fn h_month(y: i32, m: i32, out: *mut u8, cap: usize) -> usize;
        pub fn h_date(y: i32, m: i32, d: i32, out: *mut u8, cap: usize) -> usize;
        pub fn h_locale(code: *const u8, n: usize, rtl: u32, aria: *const u8, an: usize, kind: *const u8, kn: usize);
        pub fn h_attach();
        pub fn h_fullscreen(on: u32);
        pub fn h_record(on: u32);
        pub fn h_versions();
        pub fn h_version(p: *const u8, n: usize);
        pub fn h_merge();
        pub fn h_lock();
        pub fn h_paper();
        pub fn h_share();
        pub fn h_code(p: *const u8, n: usize);
        pub fn h_module(np: *const u8, nn: usize, ap: *const u8, an: usize, block: u32, at: u32, epoch: u32, out: *mut u8, cap: usize) -> u32;
        pub fn h_module_test(np: *const u8, nn: usize, ap: *const u8, an: usize, kind: u32, due: i32, tp: *const u8, tn: usize, lp: *const u8, ln: usize) -> i32;
        pub fn h_module_key(np: *const u8, nn: usize, kind: u32, due: i32, tp: *const u8, tn: usize, lp: *const u8, ln: usize, out: *mut u8, cap: usize) -> u32;
        pub fn h_module_command(i: u32);
        pub fn h_module_event(kind: u32, id: u32);
        pub fn h_widget_draw(id: u32, x: f64, y: f64, w: f64, h: f64, ink: u32);
        pub fn h_import();
        pub fn h_export_md(p: *const u8, n: usize);
        pub fn h_export(p: *const u8, n: usize);
        pub fn h_print(n: u32);
        pub fn h_media(p: *const u8, n: usize, what: u32) -> u32;
        pub fn h_media_info(id: u32, out: *mut f64);
        pub fn h_media_draw(id: u32, x: f64, y: f64, w: f64, h: f64);
        pub fn h_media_cmd(id: u32, cmd: u32, v: f64);
        pub fn h_frame_place(id: u32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, w: f64, h: f64, top: f64, bottom: f64);
        pub fn h_frames_sweep();
        pub fn h_css(p: *const u8, n: usize);
        pub fn h_style(p: *const u8, n: usize) -> u32;
        pub fn h_style_color(h: u32) -> u32;
        pub fn h_style_tag(h: u32) -> u32;
        pub fn h_style_num(h: u32, which: u32) -> f64;
        pub fn h_note_dom(kp: *const u8, kn: usize, hp: *const u8, hn: usize, out: *mut u32, cap: usize) -> usize;
        pub fn h_note_rooms(kp: *const u8, kn: usize, hp: *const u8, hn: usize, out: *mut f64, cap: usize) -> usize;
        pub fn h_style_box(h: u32, x: f64, y: f64, w: f64, hh: f64);
        pub fn h_style_sheet(h: u32, x: f64, y: f64, w: f64, hh: f64);
        pub fn h_style_on(h: u32);
        pub fn h_face(h: u32) -> u32;
        pub fn h_face_num(which: u32) -> f64;
        pub fn h_style_off();
        pub fn h_dpr() -> f64;
        pub fn h_layer_begin(id: u32, w: u32, h: u32);
        pub fn h_layer_end();
        pub fn h_layer_draw(id: u32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64);
        pub fn h_layer_drop(id: u32);
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::missing_safety_doc, unused_variables)]
mod sys {
    pub unsafe fn c_clear(rgba: u32) {}
    pub unsafe fn c_save() {}
    pub unsafe fn c_restore() {}
    pub unsafe fn c_xf(a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {}
    pub unsafe fn c_begin() {}
    pub unsafe fn c_move(x: f64, y: f64) {}
    pub unsafe fn c_line(x: f64, y: f64) {}
    pub unsafe fn c_quad(cx: f64, cy: f64, x: f64, y: f64) {}
    pub unsafe fn c_cubic(ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64) {}
    pub unsafe fn c_close() {}
    pub unsafe fn c_circle(x: f64, y: f64, r: f64) {}
    pub unsafe fn c_rect(x: f64, y: f64, w: f64, h: f64) {}
    pub unsafe fn c_fill(rgba: u32) {}
    pub unsafe fn c_stroke(rgba: u32, width: f64) {}
    pub unsafe fn c_clip() {}
    pub unsafe fn c_alpha(a: f64) {}
    pub unsafe fn c_dash(a: f64, b: f64) {}
    pub unsafe fn c_font(bits: u32, px: f64) {}
    pub unsafe fn c_text(p: *const u8, n: usize, x: f64, y: f64, rgba: u32) {}
    /// A stand-in typewriter: every character is 0.5 em wide (0.6 in monospace).
    pub unsafe fn c_measure(bits: u32, px: f64, p: *const u8, n: usize) -> f64 {
        let s = std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, n));
        s.chars().count() as f64 * px * if bits & 4 != 0 { 0.6 } else { 0.5 }
    }
    pub unsafe fn h_log(p: *const u8, n: usize) {
        eprintln!("{}", std::str::from_utf8_unchecked(std::slice::from_raw_parts(p, n)));
    }
    pub unsafe fn h_frame() {}
    pub unsafe fn h_wake(ms: f64) {}
    pub unsafe fn h_pending() -> u32 {
        0
    }
    pub unsafe fn h_edit(p: *const u8, n: usize, s: u32, e: u32) {}
    pub unsafe fn h_edit_sel(s: u32, e: u32, back: u32) {}
    pub unsafe fn h_edit_at(x: f64, y: f64) {}
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn h_field(on: u32, x: f64, y: f64, w: f64, font: f64, lh: f64, ink: u32, rtl: u32, face: u32, top: f64, bot: f64, p: *const u8, n: usize) {}
    pub unsafe fn h_blur() {}
    pub unsafe fn h_open(p: *const u8, n: usize) {}
    pub unsafe fn h_library(kind: u32, p: *const u8, n: usize) {}
    pub unsafe fn h_save() {}
    pub unsafe fn h_copy(p: *const u8, n: usize) {}
    pub unsafe fn h_cursor(i: u32) {}
    pub unsafe fn h_rand() -> f64 {
        0.5
    }
    pub unsafe fn h_today(out: *mut u8) -> usize {
        let s = b"2026-12-02";
        std::ptr::copy_nonoverlapping(s.as_ptr(), out, s.len());
        s.len()
    }
    pub unsafe fn h_numbers(out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_now() -> f64 {
        // (noon of the day `h_today` says it is)
        20789.5 * 86400.0
    }
    pub unsafe fn h_local_day(secs: f64) -> i32 {
        (secs / 86400.0).floor() as i32
    }
    pub unsafe fn h_when(secs: f64, out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_me(out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_set_me(p: *const u8, n: usize) {}
    pub unsafe fn h_lang(out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_weekdays(out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_date(_y: i32, _m: i32, _d: i32, _out: *mut u8, _cap: usize) -> usize {
        0
    }
    pub unsafe fn h_month(y: i32, m: i32, out: *mut u8, cap: usize) -> usize {
        0
    }
    pub unsafe fn h_locale(code: *const u8, n: usize, rtl: u32, aria: *const u8, an: usize, kind: *const u8, kn: usize) {}
    pub unsafe fn h_attach() {}
    pub unsafe fn h_fullscreen(on: u32) {}
    pub unsafe fn h_record(on: u32) {}
    pub unsafe fn h_versions() {}
    pub unsafe fn h_version(p: *const u8, n: usize) {}
    pub unsafe fn h_merge() {}
    pub unsafe fn h_lock() {}
    pub unsafe fn h_paper() {}
    pub unsafe fn h_share() {}
    pub unsafe fn h_code(p: *const u8, n: usize) {}
    pub unsafe fn h_module(np: *const u8, nn: usize, ap: *const u8, an: usize, block: u32, at: u32, epoch: u32, out: *mut u8, cap: usize) -> u32 {
        0
    }
    pub unsafe fn h_module_test(np: *const u8, nn: usize, ap: *const u8, an: usize, kind: u32, due: i32, tp: *const u8, tn: usize, lp: *const u8, ln: usize) -> i32 {
        0
    }
    pub unsafe fn h_module_key(np: *const u8, nn: usize, kind: u32, due: i32, tp: *const u8, tn: usize, lp: *const u8, ln: usize, out: *mut u8, cap: usize) -> u32 {
        0
    }
    pub unsafe fn h_module_command(i: u32) {}
    pub unsafe fn h_module_event(kind: u32, id: u32) {}
    pub unsafe fn h_widget_draw(id: u32, x: f64, y: f64, w: f64, h: f64, ink: u32) {}
    pub unsafe fn h_import() {}
    pub unsafe fn h_export_md(p: *const u8, n: usize) {}
    pub unsafe fn h_export(p: *const u8, n: usize) {}
    pub unsafe fn h_print(n: u32) {}
    pub unsafe fn h_media(p: *const u8, n: usize, what: u32) -> u32 {
        0
    }
    pub unsafe fn h_media_info(id: u32, out: *mut f64) {}
    pub unsafe fn h_media_draw(id: u32, x: f64, y: f64, w: f64, h: f64) {}
    pub unsafe fn h_media_cmd(id: u32, cmd: u32, v: f64) {}
    pub unsafe fn h_frame_place(id: u32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64, w: f64, h: f64, top: f64, bottom: f64) {}
    pub unsafe fn h_frames_sweep() {}
    pub unsafe fn h_css(p: *const u8, n: usize) {}
    pub unsafe fn h_style(p: *const u8, n: usize) -> u32 {
        0
    }
    pub unsafe fn h_style_color(h: u32) -> u32 {
        0
    }
    pub unsafe fn h_style_tag(h: u32) -> u32 {
        let _ = h;
        0
    }
    pub unsafe fn h_style_num(h: u32, which: u32) -> f64 {
        let _ = (h, which);
        0.0
    }
    pub unsafe fn h_note_dom(kp: *const u8, kn: usize, hp: *const u8, hn: usize, out: *mut u32, cap: usize) -> usize {
        let _ = (kp, kn, hp, hn, out, cap);
        0
    }
    pub unsafe fn h_note_rooms(kp: *const u8, kn: usize, hp: *const u8, hn: usize, out: *mut f64, cap: usize) -> usize {
        let _ = (kp, kn, hp, hn, out, cap);
        0
    }
    pub unsafe fn h_style_box(h: u32, x: f64, y: f64, w: f64, hh: f64) {}
    pub unsafe fn h_style_sheet(h: u32, x: f64, y: f64, w: f64, hh: f64) {}
    pub unsafe fn h_style_on(h: u32) {}
    pub unsafe fn h_face(h: u32) -> u32 {
        0
    }
    pub unsafe fn h_face_num(which: u32) -> f64 {
        0.0
    }
    pub unsafe fn h_style_off() {}
    pub unsafe fn h_dpr() -> f64 {
        1.0
    }
    pub unsafe fn h_layer_begin(id: u32, w: u32, h: u32) {}
    pub unsafe fn h_layer_end() {}
    pub unsafe fn h_layer_draw(id: u32, a: f64, b: f64, c: f64, d: f64, e: f64, f: f64) {}
    pub unsafe fn h_layer_drop(id: u32) {}
}

// ---------------------------------------------------------------- dry runs
//
// A sheet that is kept as a picture (see `view.rs`) has to be painted again when
// it would look different - and what a sheet looks like depends on a great many
// things. So it is not guessed at: the sheet is painted *dry*. Nothing reaches
// the canvas; every stroke of the brush is added up instead, and the sum is the
// same exactly when the picture would be.

static DRY: AtomicBool = AtomicBool::new(false);
static LIVE: AtomicBool = AtomicBool::new(false);
static SUM: AtomicU64 = AtomicU64::new(0);

fn stir(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)
}

/// In a dry run: note the stroke, and say that it is not to be made.
fn dry(op: u64, v: &[f64]) -> bool {
    if !DRY.load(Ordering::Relaxed) {
        return false;
    }
    let mut h = stir(SUM.load(Ordering::Relaxed), op);
    for x in v {
        h = stir(h, x.to_bits());
    }
    SUM.store(h, Ordering::Relaxed);
    true
}

fn dry_bytes(b: &[u8]) {
    let mut h = SUM.load(Ordering::Relaxed);
    for chunk in b.chunks(8) {
        let mut v = 0u64;
        for (i, c) in chunk.iter().enumerate() {
            v |= (*c as u64) << (8 * i);
        }
        h = stir(h, v);
    }
    SUM.store(h, Ordering::Relaxed);
}

pub fn dry_on() {
    SUM.store(0x243F_6A88_85A3_08D3, Ordering::Relaxed);
    LIVE.store(false, Ordering::Relaxed);
    DRY.store(true, Ordering::Relaxed);
}

/// The sum of what would have been painted, and whether a live page was among it.
pub fn dry_off() -> (u64, bool) {
    DRY.store(false, Ordering::Relaxed);
    (SUM.load(Ordering::Relaxed), LIVE.load(Ordering::Relaxed))
}

/// Something the picture depends on that no stroke shows (whether a photograph has arrived yet).
pub fn mark(v: &[f64]) {
    dry(1, v);
}

pub fn is_dry() -> bool {
    DRY.load(Ordering::Relaxed)
}

// ---------------------------------------------------------------- layers

/// How many canvas pixels there are to one of ours.
pub fn dpr() -> f64 {
    unsafe { sys::h_dpr() }
}
/// From here on everything is painted into picture `id`, `w` by `h` canvas pixels, which is wiped first.
pub fn layer_begin(id: u32, w: u32, h: u32) {
    unsafe { sys::h_layer_begin(id, w, h) }
}
pub fn layer_end() {
    unsafe { sys::h_layer_end() }
}
/// Lay a picture onto the canvas: `m` takes its own pixels (ours, not the canvas's) to the screen.
pub fn layer_draw(id: u32, m: &Aff) {
    unsafe { sys::h_layer_draw(id, m.a, m.b, m.c, m.d, m.e, m.f) }
}
pub fn layer_drop(id: u32) {
    unsafe { sys::h_layer_drop(id) }
}

pub fn clear(rgba: u32) {
    unsafe { sys::c_clear(rgba) }
}
pub fn save() {
    if dry(2, &[]) {
        return;
    }
    unsafe { sys::c_save() }
}
pub fn restore() {
    if dry(3, &[]) {
        return;
    }
    unsafe { sys::c_restore() }
}
pub fn xf(t: &Aff) {
    if dry(4, &[t.a, t.b, t.c, t.d, t.e, t.f]) {
        return;
    }
    unsafe { sys::c_xf(t.a, t.b, t.c, t.d, t.e, t.f) }
}
pub fn xf_id() {
    if dry(4, &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0]) {
        return;
    }
    unsafe { sys::c_xf(1.0, 0.0, 0.0, 1.0, 0.0, 0.0) }
}
pub fn begin() {
    if dry(5, &[]) {
        return;
    }
    unsafe { sys::c_begin() }
}
pub fn move_to(x: f64, y: f64) {
    if dry(6, &[x, y]) {
        return;
    }
    unsafe { sys::c_move(x, y) }
}
pub fn line_to(x: f64, y: f64) {
    if dry(7, &[x, y]) {
        return;
    }
    unsafe { sys::c_line(x, y) }
}
pub fn quad_to(cx: f64, cy: f64, x: f64, y: f64) {
    if dry(8, &[cx, cy, x, y]) {
        return;
    }
    unsafe { sys::c_quad(cx, cy, x, y) }
}
pub fn cubic_to(ax: f64, ay: f64, bx: f64, by: f64, x: f64, y: f64) {
    if dry(9, &[ax, ay, bx, by, x, y]) {
        return;
    }
    unsafe { sys::c_cubic(ax, ay, bx, by, x, y) }
}
pub fn close() {
    if dry(10, &[]) {
        return;
    }
    unsafe { sys::c_close() }
}
/// Adds a full circle to the current path.
pub fn circle(x: f64, y: f64, r: f64) {
    if dry(11, &[x, y, r]) {
        return;
    }
    unsafe { sys::c_circle(x, y, r) }
}
pub fn rect(x: f64, y: f64, w: f64, h: f64) {
    if dry(12, &[x, y, w, h]) {
        return;
    }
    unsafe { sys::c_rect(x, y, w, h) }
}
pub fn fill(rgba: u32) {
    if dry(13, &[rgba as f64]) {
        return;
    }
    unsafe { sys::c_fill(rgba) }
}
pub fn stroke(rgba: u32, width: f64) {
    if dry(14, &[rgba as f64, width]) {
        return;
    }
    unsafe { sys::c_stroke(rgba, width) }
}
pub fn clip() {
    if dry(15, &[]) {
        return;
    }
    unsafe { sys::c_clip() }
}
/// How much of what is painted from here on shows, 0 to 1 - until the next `restore`.
pub fn alpha(a: f64) {
    if dry(26, &[a]) {
        return;
    }
    unsafe { sys::c_alpha(a.clamp(0.0, 1.0)) }
}
/// Dash pattern in local units; (0, 0) means a solid line.
pub fn dash(a: f64, b: f64) {
    if dry(16, &[a, b]) {
        return;
    }
    unsafe { sys::c_dash(a, b) }
}
/// Font: bit 1 bold, bit 2 italic, bit 4 monospace.
pub fn font(bits: u8, px: f64) {
    if dry(17, &[bits as f64, px]) {
        return;
    }
    unsafe { sys::c_font(bits as u32, px) }
}
pub fn text(s: &str, x: f64, y: f64, rgba: u32) {
    if dry(18, &[x, y, rgba as f64, s.len() as f64]) {
        dry_bytes(s.as_bytes());
        return;
    }
    unsafe { sys::c_text(s.as_ptr(), s.len(), x, y, rgba) }
}
/// Width of `s` in the given font.
pub fn measure(bits: u8, px: f64, s: &str) -> f64 {
    unsafe { sys::c_measure(bits as u32, px, s.as_ptr(), s.len()) }
}
pub fn log(s: &str) {
    unsafe { sys::h_log(s.as_ptr(), s.len()) }
}
/// Ask for a repaint on the next animation frame.
pub fn frame() {
    unsafe { sys::h_frame() }
}
/// Ask for a repaint after `ms` milliseconds (caret blink, fading notices).
pub fn wake(ms: f64) {
    unsafe { sys::h_wake(ms) }
}
/// Has the hand done something that the page has yet to be told of?
pub fn input_pending() -> bool {
    unsafe { sys::h_pending() != 0 }
}
/// Hand a text to the hidden text field and focus it. Offsets are UTF-8 bytes.
pub fn edit(s: &str, a: usize, b: usize) {
    unsafe { sys::h_edit(s.as_ptr(), s.len(), a as u32, b as u32) }
}
pub fn edit_sel(a: usize, b: usize, back: bool) {
    unsafe { sys::h_edit_sel(a as u32, b as u32, back as u32) }
}
/// Tell the host where the caret is, for input method windows and soft keyboards.
pub fn edit_at(x: f64, y: f64) {
    unsafe { sys::h_edit_at(x, y) }
}
/// Under fingers, the text field lies over the note being written in, where `at` says, and shows
/// it - except where the program's buttons lie over it (`cuts`: "x,y,w,h;" on the screen, for each).
/// None: it is hidden again, and only takes the typing.
pub fn field(at: Option<&crate::app::FieldAt>, cuts: &str) {
    match at {
        Some(a) => unsafe { sys::h_field(1, a.x, a.y, a.w, a.font, a.lh, a.ink, a.rtl as u32, a.face_id, a.top, a.bot, cuts.as_ptr(), cuts.len()) },
        None => unsafe { sys::h_field(0, 0.0, 0.0, 0.0, 0.0, 0.0, 0, 0, 0, 0.0, 0.0, cuts.as_ptr(), 0) },
    }
}
pub fn blur() {
    unsafe { sys::h_blur() }
}
pub fn open(url: &str) {
    unsafe { sys::h_open(url.as_ptr(), url.len()) }
}
/// Ask the launcher or the app about the other notebooks of the folder: 1 open one (`name<TAB>what in it`),
/// 2 what the notes of one are called (its name for links), 3 give one a name for links (its file).
/// What they answer comes back through `library`. And 4, where there is no launcher and no app: open the file
/// that lies beside this notebook's (`file<TAB>what in it<TAB>the notebook's name for links`; no file: none is known).
pub fn library(kind: u32, what: &str) {
    unsafe { sys::h_library(kind, what.as_ptr(), what.len()) }
}
/// Ask the host to write the whole notebook, program included, to a file.
pub fn save_file() {
    unsafe { sys::h_save() }
}
pub fn copy(s: &str) {
    unsafe { sys::h_copy(s.as_ptr(), s.len()) }
}
/// 0 default, 1 text, 2 crosshair, 3 pointer, 4 grab, 5 move, 6 resize
pub fn cursor(i: u32) {
    unsafe { sys::h_cursor(i) }
}
pub fn rand() -> f64 {
    unsafe { sys::h_rand() }
}
/// Now, in seconds since 1970.
pub fn now() -> f64 {
    unsafe { sys::h_now() }
}
/// The day a moment (seconds since 1970) falls on where the reader is, as a number of days since 1970-01-01.
pub fn local_day(secs: f64) -> i32 {
    unsafe { sys::h_local_day(secs) }
}
/// A moment as the language spoken writes it: the day and the time of day.
pub fn when(secs: f64) -> String {
    let mut buf = [0u8; 128];
    let n = unsafe { sys::h_when(secs, buf.as_mut_ptr(), buf.len()) }.min(128);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// The name whoever writes here has given themself: this browser keeps it, not the notebook.
pub fn me() -> String {
    let mut buf = [0u8; 256];
    let n = unsafe { sys::h_me(buf.as_mut_ptr(), buf.len()) }.min(256);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
pub fn set_me(name: &str) {
    unsafe { sys::h_set_me(name.as_ptr(), name.len()) }
}
/// Today's date as the host sees it, e.g. "2026-12-02".
pub fn today() -> String {
    let mut buf = [0u8; 32];
    let n = unsafe { sys::h_today(buf.as_mut_ptr()) }.min(32);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// The names of the days of the week, short, in the language spoken - Monday's
/// first - and the day a week begins with there (0 Monday … 6 Sunday).
pub fn weekdays() -> (usize, Vec<String>) {
    let mut buf = [0u8; 512];
    let n = unsafe { sys::h_weekdays(buf.as_mut_ptr(), buf.len()) }.min(512);
    let said = String::from_utf8_lossy(&buf[..n]).into_owned();
    let mut parts = said.split('\n');
    let starts = parts.next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0) % 7;
    let names: Vec<String> = parts.map(|s| s.to_string()).filter(|s| !s.is_empty()).collect();
    if names.len() == 7 {
        (starts, names)
    } else {
        (0, ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"].iter().map(|s| s.to_string()).collect())
    }
}
/// A day - written 2027-03-01, as it is in every notebook - the way the language
/// spoken writes it: 01.03.2027, 03/01/2027, 2027/03/01. (Where nobody can be asked,
/// it stays as it is written.)
pub fn date(iso: &str) -> String {
    let part = |a: usize, b: usize| iso.get(a..b).and_then(|x| x.parse::<i32>().ok());
    let (Some(y), Some(m), Some(d)) = (part(0, 4), part(5, 7), part(8, 10)) else { return iso.to_string() };
    let mut buf = [0u8; 96];
    let n = unsafe { sys::h_date(y, m, d, buf.as_mut_ptr(), buf.len()) }.min(96);
    if n == 0 {
        return iso.to_string();
    }
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// In which order the language spoken writes a day: `b"dmy"`, `b"mdy"` or `b"ymd"`.
pub fn date_order() -> [u8; 3] {
    let said = date("2003-02-01");
    let mut at: Vec<(usize, u8)> = [("2003", b'y'), ("02", b'm'), ("01", b'd')].iter().filter_map(|(s, c)| said.find(s).map(|i| (i, *c))).collect();
    at.sort();
    match at[..] {
        [a, b, c] => [a.1, b.1, c.1],
        _ => *b"ymd",
    }
}
/// Two numbers the way the language spoken writes them - 1234567.5 and 1234, a line
/// each, in the digits 0 to 9: from them the program learns how numbers are written
/// (see `query::numbers_from`).
pub fn numbers() -> String {
    let mut buf = [0u8; 96];
    let n = unsafe { sys::h_numbers(buf.as_mut_ptr(), buf.len()) }.min(96);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// A month as the language spoken names it: "March 2027".
pub fn month_title(y: i32, m: i32) -> String {
    let mut buf = [0u8; 128];
    let n = unsafe { sys::h_month(y, m, buf.as_mut_ptr(), buf.len()) }.min(128);
    if n == 0 {
        return format!("{y:04}-{m:02}");
    }
    String::from_utf8_lossy(&buf[..n]).into_owned()
}

/// The languages the reader wishes for: first line an explicit wish (from the
/// address of the page), second line what the browser prefers, best first.
pub fn lang() -> String {
    let mut buf = [0u8; 256];
    let n = unsafe { sys::h_lang(buf.as_mut_ptr(), buf.len()) }.min(256);
    String::from_utf8_lossy(&buf[..n]).into_owned()
}
/// Tell the page around the canvas which language is spoken and which way it reads.
pub fn locale(code: &str, rtl: bool, aria: &str, file_kind: &str) {
    unsafe { sys::h_locale(code.as_ptr(), code.len(), rtl as u32, aria.as_ptr(), aria.len(), file_kind.as_ptr(), file_kind.len()) }
}
/// Let the reader choose files to put into the notebook.
pub fn attach() {
    unsafe { sys::h_attach() }
}
/// Begin to record what is said into the microphone, or end it: what was said is
/// then attached like a file that was chosen.
pub fn record(on: bool) {
    unsafe { sys::h_record(on as u32) }
}
/// Ask which earlier versions the page carries: the host answers with `versions`.
pub fn versions() {
    unsafe { sys::h_versions() }
}
/// Ask for an earlier version: the host answers with `look_back`.
pub fn version(id: &str) {
    unsafe { sys::h_version(id.as_ptr(), id.len()) }
}
/// Ask for another copy of the notebook, to take it in: the host answers with `merge`.
pub fn merge() {
    unsafe { sys::h_merge() }
}
/// Dark paper where it is light, light where it is dark: the page answers with `night`,
/// and remembers it for this browser as long as it is not what the device says anyway.
pub fn paper() {
    unsafe { sys::h_paper() }
}
// ---------------------------------------------------------------- modules and plugins
//
// A notebook may carry pieces of program of its own: fenced blocks named
// `module` and `plugin`, written in JavaScript. The page runs them, shut away
// from the page, the network and the disk; the program only asks what came of
// it. What it asks may not be known yet - then it is told so, shows as much,
// and is told to lay its notes out again when the answer is there.

/// The blocks of program the notebook carries, as JSON (see `App::sync_code`).
pub fn code(json: &str) {
    unsafe { sys::h_code(json.as_ptr(), json.len()) }
}
/// What `{{name: args}}` comes to, in the note `block`, in the line that begins at `at`:
/// 0 nothing by that name, 1 not known yet, 2 text to set in its place, 3 a drawing
/// (the text is then the address it is kept under, see `mark::WIDGET`). `epoch` says
/// how the notes stand: what was made of other notes is made again when they change.
pub fn module(name: &str, args: &str, block: u32, at: u32, epoch: u32) -> (u32, String) {
    let mut buf = vec![0u8; 1 << 16];
    let r = unsafe { sys::h_module(name.as_ptr(), name.len(), args.as_ptr(), args.len(), block, at, epoch, buf.as_mut_ptr(), buf.len()) };
    let n = ((r >> 2) as usize).min(buf.len());
    (r & 3, String::from_utf8_lossy(&buf[..n]).into_owned())
}
/// Does the filter a module has made let this through? 1 yes, 0 no, -1 not known yet.
pub fn module_test(name: &str, arg: &str, kind: u32, due: i32, tags: &str, low: &str) -> i32 {
    unsafe { sys::h_module_test(name.as_ptr(), name.len(), arg.as_ptr(), arg.len(), kind, due, tags.as_ptr(), tags.len(), low.as_ptr(), low.len()) }
}
/// What a module's sorter puts this thing in order by: a number or a word (empty: not known yet).
pub fn module_key(name: &str, kind: u32, due: i32, tags: &str, low: &str) -> String {
    let mut buf = [0u8; 256];
    let n = unsafe { sys::h_module_key(name.as_ptr(), name.len(), kind, due, tags.as_ptr(), tags.len(), low.as_ptr(), low.len(), buf.as_mut_ptr(), buf.len()) } as usize;
    String::from_utf8_lossy(&buf[..n.min(256)]).into_owned()
}
/// A button a plugin has made was clicked (`u32::MAX`: the reader lets the waiting modules run).
pub fn module_command(i: u32) {
    unsafe { sys::h_module_command(i) }
}
/// Something a plugin may want to know of: 1 a note was left (which one).
pub fn module_event(kind: u32, id: u32) {
    unsafe { sys::h_module_event(kind, id) }
}
/// Paint what a module has drawn into a rectangle, in the ink of the place.
pub fn widget_draw(id: u32, x: f64, y: f64, w: f64, h: f64, ink: u32) {
    if dry(25, &[id as f64, x, y, w, h, ink as f64]) {
        return;
    }
    unsafe { sys::h_widget_draw(id, x, y, w, h, ink) }
}
/// Hand the notebook, saved as it is, to another app: the page answers with `saved`.
pub fn share() {
    unsafe { sys::h_share() }
}
/// Ask for the password the notebook is to be locked with (none: the lock comes off).
pub fn lock() {
    unsafe { sys::h_lock() }
}
/// Ask for files of Markdown to take in: the host answers with `import_notes`.
pub fn import_md() {
    unsafe { sys::h_import() }
}
/// Hand out notes as files of Markdown: a name for all of them, and then of each
/// note its name and its text.
pub fn export_md(s: &str) {
    unsafe { sys::h_export_md(s.as_ptr(), s.len()) }
}
/// Hand out a notebook of its own: a name, and on the lines after it the notes.
pub fn export_page(s: &str) {
    unsafe { sys::h_export(s.as_ptr(), s.len()) }
}
/// Print so many slides: the host asks for each with `print_page`.
pub fn print(n: usize) {
    unsafe { sys::h_print(n as u32) }
}
/// Take the whole screen for the paper (a talk), or give it back.
pub fn fullscreen(on: bool) {
    unsafe { sys::h_fullscreen(on as u32) }
}

/// What the host can tell about a piece of media.
#[derive(Clone, Copy, Default, Debug)]
pub struct MediaInfo {
    /// 0: still loading, 1: there, 2: could not be had.
    pub state: u8,
    /// Its own size in pixels.
    pub w: f64,
    pub h: f64,
    /// Films and sounds: length and position in seconds, and whether it is running.
    pub duration: f64,
    pub time: f64,
    pub playing: bool,
    /// Pages: is the live frame open?
    pub open: bool,
    /// Pages that cannot be shown in place here, only in a tab of their own.
    pub outside: bool,
    /// HTML written in a note: 0 it runs nothing, 1 its scripts are off, 2 they were turned on.
    pub scripts: u8,
}
pub const PLAY: u32 = 1;
pub const SEEK: u32 = 2;
pub const OPEN: u32 = 3;
pub const CLOSE_ALL: u32 = 4;
/// A click on what a module has drawn: where, as `floor(x * 10000) + y`, both from 0 to 1.
pub const CLICK: u32 = 5;

/// The host's handle for the media at an address (0: none). Asking starts the loading.
pub fn media(src: &str, what: u8) -> u32 {
    unsafe { sys::h_media(src.as_ptr(), src.len(), what as u32) }
}
pub fn media_info(id: u32) -> MediaInfo {
    let mut v = [0f64; 8];
    unsafe { sys::h_media_info(id, v.as_mut_ptr()) }
    MediaInfo { state: v[0] as u8, w: v[1], h: v[2], duration: v[3], time: v[4], playing: v[5] != 0.0, open: v[6] == 1.0, outside: v[6] == 2.0, scripts: v[7] as u8 }
}
/// Paint a picture, or the current frame of a film, into a rectangle.
pub fn media_draw(id: u32, x: f64, y: f64, w: f64, h: f64) {
    if dry(19, &[id as f64, x, y, w, h]) {
        return;
    }
    unsafe { sys::h_media_draw(id, x, y, w, h) }
}
/// The style sheet the notebook wrote for itself: all its fenced `css` blocks.
pub fn css(text: &str) {
    unsafe { sys::h_css(text.as_ptr(), text.len()) }
}
/// What the style sheet makes of a note (described by `key`: its tags, its
/// title, where it is). 0: nothing; otherwise a handle for the calls below.
pub fn style(key: &str) -> u32 {
    unsafe { sys::h_style(key.as_ptr(), key.len()) }
}
/// The colour of a styled note's ink, as `rgba` packs it.
pub fn style_color(h: u32) -> u32 {
    unsafe { sys::h_style_color(h) }
}
/// How the style of a tag has it written: 1 bold, 2 slanted, 4 in an ink of its own
/// (`style_color`), 8 without the line under it, 16 in a box (`style_box`). Above these
/// bits (`>> 8`): the room its box takes beside the word, left and right together, in
/// tenths of the units a note is laid out in.
pub fn style_tag(h: u32) -> u32 {
    unsafe { sys::h_style_tag(h) }
}
/// Of the style of what lies in a note - a tag, a picture -: 0 to 3 the room its box takes
/// at the top, the right, the bottom and the left (border and padding), 4 how round its corners are.
pub fn style_num(h: u32, which: u32) -> f64 {
    unsafe { sys::h_style_num(h, which) }
}
/// What the style sheet makes of the pieces of a note - its heads, paragraphs, links,
/// marks, pictures. `html` is the note as the page it would be (`mark::as_dom`), `key`
/// what the note is (as for `style`). For each piece the style sheet speaks of: the
/// first and the last of the items of the layout it is made of, its style, and how its
/// writing is to be (the bits are told in `noteDom`, in boot.js).
pub fn note_dom(key: &str, html: &str) -> Vec<[u32; 4]> {
    let mut buf = vec![0u32; 4 * 256];
    let mut n = unsafe { sys::h_note_dom(key.as_ptr(), key.len(), html.as_ptr(), html.len(), buf.as_mut_ptr(), buf.len()) };
    if n > buf.len() && n <= 4 * 200_000 {
        // (a long note of which much is said: once more, with room for all of it)
        buf = vec![0u32; n];
        n = unsafe { sys::h_note_dom(key.as_ptr(), key.len(), html.as_ptr(), html.len(), buf.as_mut_ptr(), buf.len()) };
    }
    let n = n.min(buf.len());
    buf[..n - n % 4].chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect()
}
/// What the style sheet makes of the pieces of a note as far as they take room - a size
/// of their own, margin, padding, a border: thirteen numbers for each piece it gives
/// any (they are told in `noteRooms`, in boot.js, and read by `mark::rooms_of`).
pub fn note_rooms(key: &str, html: &str) -> Vec<[f64; 13]> {
    let mut buf = vec![0f64; 13 * 64];
    let mut n = unsafe { sys::h_note_rooms(key.as_ptr(), key.len(), html.as_ptr(), html.len(), buf.as_mut_ptr(), buf.len()) };
    if n > buf.len() && n <= 13 * 100_000 {
        buf = vec![0f64; n];
        n = unsafe { sys::h_note_rooms(key.as_ptr(), key.len(), html.as_ptr(), html.len(), buf.as_mut_ptr(), buf.len()) };
    }
    let n = n.min(buf.len());
    buf[..n - n % 13].chunks_exact(13).map(|c| std::array::from_fn(|i| c[i])).collect()
}
/// Paint what lies behind and around a styled note: background, border, shadow.
pub fn style_box(h: u32, x: f64, y: f64, w: f64, hh: f64) {
    if dry(20, &[h as f64, x, y, w, hh]) {
        return;
    }
    unsafe { sys::h_style_box(h, x, y, w, hh) }
}
/// The same for a whole sheet: the box given is the sheet, border and all.
pub fn style_sheet(h: u32, x: f64, y: f64, w: f64, hh: f64) {
    if dry(21, &[h as f64, x, y, w, hh]) {
        return;
    }
    unsafe { sys::h_style_sheet(h, x, y, w, hh) }
}
/// The type a style sheet gives a note's writing is in force - for measuring and for painting -
/// until this is called with 0. Returns the number of its face (0: the notebook's own).
pub fn face(h: u32) -> u32 {
    unsafe { sys::h_face(h) }
}
/// Of the type in force: 0 how many times larger its writing is, 1 how far apart its lines
/// are (0: as ever), 2 whether there is anything to it at all.
pub fn face_num(which: u32) -> f64 {
    unsafe { sys::h_face_num(which) }
}
/// Everything painted between these two takes the note's opacity, filter and blending.
pub fn style_on(h: u32) {
    if dry(22, &[h as f64]) {
        return;
    }
    unsafe { sys::h_style_on(h) }
}
pub fn style_off() {
    if dry(23, &[]) {
        return;
    }
    unsafe { sys::h_style_off() }
}
pub fn media_cmd(id: u32, cmd: u32, v: f64) {
    unsafe { sys::h_media_cmd(id, cmd, v) }
}
/// Lay the live frame of a page onto the paper: `m` takes the frame's own
/// pixels (w by h of them) to the screen. `top` and `bottom`: how much of it
/// is out of sight at either end (in a long note that is wound on).
pub fn frame_place(id: u32, m: &Aff, w: f64, h: f64, top: f64, bottom: f64) {
    if dry(24, &[]) {
        // a page that lies live on the paper is not part of any picture of the sheet
        LIVE.store(true, Ordering::Relaxed);
        return;
    }
    unsafe { sys::h_frame_place(id, m.a, m.b, m.c, m.d, m.e, m.f, w, h, top, bottom) }
}
/// After painting: frames that were not laid onto paper this time are put away.
pub fn frames_sweep() {
    unsafe { sys::h_frames_sweep() }
}

pub fn rgba(r: u8, g: u8, b: u8, a: f64) -> u32 {
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a.clamp(0.0, 1.0) * 255.0).round() as u32
}
