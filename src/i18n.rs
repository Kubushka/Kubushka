//! Languages. Everything the notebook says, and the notes a fresh one starts
//! with, in each language it speaks.
//!
//! A language is one file in `src/lang/` that fills in the three structs below.
//! Because they are structs, a language that lacks a text does not compile:
//! there is no fallback, and nothing can be left untranslated by accident.
//! To teach the notebook another language, copy `lang/en.rs`, translate it,
//! and add it to `LANGS` (and to the list of sources in `src/bin/weave.rs`).

#[path = "lang/ar.rs"]
pub mod ar;
#[path = "lang/de.rs"]
pub mod de;
#[path = "lang/en.rs"]
pub mod en;
#[path = "lang/es.rs"]
pub mod es;
#[path = "lang/fr.rs"]
pub mod fr;
#[path = "lang/he.rs"]
pub mod he;
#[path = "lang/fa.rs"]
pub mod fa;
#[path = "lang/hi.rs"]
pub mod hi;
#[path = "lang/it.rs"]
pub mod it;
#[path = "lang/ja.rs"]
pub mod ja;
#[path = "lang/ko.rs"]
pub mod ko;
#[path = "lang/pt.rs"]
pub mod pt;
#[path = "lang/ru.rs"]
pub mod ru;
#[path = "lang/zh.rs"]
pub mod zh;

/// What the interface says. `{}` marks where a name is put in.
pub struct Ui {
    // the tools at the bottom
    pub write: &'static str,
    pub draw: &'static str,
    pub lasso: &'static str,
    pub back: &'static str,
    pub find: &'static str,
    pub today: &'static str,
    pub overview: &'static str,
    pub home: &'static str,
    pub save: &'static str,
    pub attach: &'static str,
    pub present: &'static str,
    pub help: &'static str,
    // what can be done with a selection
    pub bold: &'static str,
    pub italic: &'static str,
    pub strike: &'static str,
    pub mark: &'static str,
    pub code: &'static str,
    pub extract: &'static str,
    pub connect: &'static str,
    pub bigger: &'static str,
    pub smaller: &'static str,
    pub name: &'static str,
    pub reference: &'static str,
    pub delete: &'static str,
    pub copy: &'static str,
    pub cut: &'static str,
    /// Notes go to another sheet; and where they went ({}).
    pub send_to: &'static str,
    pub sent_to: &'static str,
    pub paste: &'static str,
    // labels
    pub linked_from: &'static str,
    pub find_prompt: &'static str,
    pub name_prompt: &'static str,
    pub new_note: &'static str,
    pub a_sketch: &'static str,
    pub sketch_named: &'static str,
    pub language: &'static str,
    // what an embedded picture, film or page says about itself
    pub loading: &'static str,
    pub unloadable: &'static str,
    pub open_here: &'static str,
    pub open_tab: &'static str,
    pub scripts_off: &'static str,
    pub scripts_on: &'static str,
    pub sheet_tags_prompt: &'static str,
    pub sheet_name_prompt: &'static str,
    pub die_name_prompt: &'static str,
    // notices
    pub connect_hint: &'static str,
    pub not_on_sheet: &'static str,
    pub no_such_name: &'static str,
    pub copied: &'static str,
    pub copied_ref: &'static str,
    pub nowhere_back: &'static str,
    pub nothing_undo: &'static str,
    pub nothing_redo: &'static str,
    pub note_exists: &'static str,
    pub nothing_to_link: &'static str,
    pub connected: &'static str,
    pub self_link: &'static str,
    pub saved: &'static str,
    pub not_saved: &'static str,
    pub changed_elsewhere: &'static str,
    pub saved_elsewhere: &'static str,
    pub draft: &'static str,
    pub attached: &'static str,
    pub too_big: &'static str,
    pub relinked: &'static str,
    pub mentioned_in: &'static str,
    pub in_other_books: &'static str,
    pub book_elsewhere: &'static str,
    pub no_such_book: &'static str,
    pub review: &'static str,
    pub show_answer: &'static str,
    pub again: &'static str,
    pub hard: &'static str,
    pub good: &'static str,
    pub easy: &'static str,
    pub nothing_due: &'static str,
    pub record: &'static str,
    pub no_mic: &'static str,
    pub history: &'static str,
    pub restore: &'static str,
    pub no_versions: &'static str,
    pub looking_back: &'static str,
    pub merge: &'static str,
    pub merged: &'static str,
    pub not_a_notebook: &'static str,
    pub export_die: &'static str,
    /// The button of the room that brings the die that is shown into the middle.
    pub the_die: &'static str,
    /// Under the three dots: down the column of dice, and up.
    pub die_beneath: &'static str,
    pub die_above: &'static str,
    /// A level of dice, by its number; and the die in view, moved to another.
    pub level_n: &'static str,
    pub die_to_level: &'static str,
    /// Under the three dots: the groups of what is done less often; and the first notes, asked for by a word.
    pub go: &'static str,
    pub add: &'static str,
    pub view: &'static str,
    pub file: &'static str,
    pub plugins: &'static str,
    pub help_me: &'static str,
    /// Into the die under the sheet in view, and out of the die it is a sheet of.
    pub die_into: &'static str,
    pub die_out: &'static str,
    /// The menu of a die: what leads to the pictures of where it can go, and what stands under two of them.
    pub new_die: &'static str,
    pub move_to: &'static str,
    pub above: &'static str,
    pub beneath: &'static str,
    /// The overview as a list of names set in under each other; and the menu of a die there and in the room.
    pub tree: &'static str,
    pub rename: &'static str,
    pub new_above: &'static str,
    pub new_beneath: &'static str,
    pub new_on_sheet: &'static str,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub move_to_sheet: &'static str,
    /// Asked once more, with how many notes and lines go.
    pub delete_sure: &'static str,
    pub print: &'static str,
    pub original: &'static str,
    pub lock: &'static str,
    pub password: &'static str,
    pub password_again: &'static str,
    pub wrong_password: &'static str,
    pub locked: &'static str,
    pub unlocked: &'static str,
    pub no_lock: &'static str,
    pub import_md: &'static str,
    pub export_md: &'static str,
    pub imported: &'static str,
    pub reader_copy: &'static str,
    pub read_only: &'static str,
    pub dark_paper: &'static str,
    pub light_paper: &'static str,
    pub share: &'static str,
    pub run_modules: &'static str,
    pub modules_wait: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub sheet_n: &'static str,
    pub run_all: &'static str,
    pub run_one: &'static str,
    pub roll: &'static str,
    pub nothing_to_roll: &'static str,
    pub earlier: &'static str,
    pub later: &'static str,
    pub play: &'static str,
    pub pause: &'static str,
    pub hide_workings: &'static str,
    pub hide_threads: &'static str,
    pub show_threads: &'static str,
    pub whole_screen: &'static str,
    pub whole_screen_off: &'static str,
    pub show_workings: &'static str,
    pub created: &'static str,
    pub modified: &'static str,
    pub your_name: &'static str,
    // for the page around the canvas
    pub aria: &'static str,
    pub file_kind: &'static str,
}

/// The notes a fresh notebook starts with. They link to each other by their
/// headings, so every translation must be consistent in itself; a test follows
/// every link of every language.
pub struct Seed {
    /// The heading of the first note, where "?" leads.
    pub home: &'static str,
    /// The heading of the motto, which the drawing links to.
    pub motto: &'static str,
    /// The name of the drawing.
    pub spiral: &'static str,
    /// Some languages need more room for the same thing: a factor for the size of the letters.
    pub scale: f64,
    pub kubushka: &'static str,
    pub turning: &'static str,
    pub wells: &'static str,
    pub where_to: &'static str,
    pub writing: &'static str,
    pub selecting: &'static str,
    pub media_hint: &'static str,
    pub media: &'static str,
    /// A style sheet in a note, and a note it styles (tagged with the motto's name).
    pub styles: &'static str,
    pub styled: &'static str,
    /// The keys of the tools, and finding.
    pub keys: &'static str,
    /// Lists: `{{list: filter}}`.
    pub lists: &'static str,
    /// A sheet with a tag of its own (`sheet_tag`), and a style sheet that paints it.
    pub sheets: &'static str,
    pub sheet_tag: &'static str,
    /// How a style sheet addresses a sheet; the ways themselves are written out after it.
    pub sheet_ways: &'static str,
    /// What a sheet knows of itself: when it was begun and changed, by whom - and how lists ask for it.
    pub meta_note: &'static str,
    /// Leave given block by block, and a module carried to another notebook.
    pub mod_leave: &'static str,
    /// A module that draws a fenced block.
    pub mod_block: &'static str,
    /// Going through the earlier versions.
    pub film_note: &'static str,
    /// A board of columns by tag.
    pub board_note: &'static str,
    /// Rolling the die for a note.
    pub chance_note: &'static str,
    /// Putting how the notebook works out of sight.
    pub plain_note: &'static str,
    /// The sheet in view as words: for a screen reader, the browser's search and its translation.
    pub mirror_note: &'static str,
    /// Modules and plugins: what they are.
    pub mod_intro: &'static str,
    /// Where they run, and who lets them.
    pub mod_room: &'static str,
    /// A note for each kind: macros,
    pub mod_macro: &'static str,
    /// widgets,
    pub mod_widget: &'static str,
    /// filters and sorters,
    pub mod_filter: &'static str,
    /// sums,
    pub mod_calc: &'static str,
    /// commands,
    pub mod_command: &'static str,
    /// moments,
    pub mod_hook: &'static str,
    /// ways out,
    pub mod_export: &'static str,
    /// ways in,
    pub mod_import: &'static str,
    /// what blocks have for one another,
    pub mod_iface: &'static str,
    /// and what a block can ask.
    pub mod_api: &'static str,
    /// What the buttons of the examples say (no apostrophes: they stand in program text).
    pub mod_sort: &'static str,
    pub mod_ics: &'static str,
    pub mod_csv: &'static str,
    /// How a day is written, and how it is shown.
    pub day_form: &'static str,
    /// Saving where somebody else has saved; what the draft keeps.
    pub together: &'static str,
    /// A copy that can be read but not changed.
    pub readers: &'static str,
    /// Notes in from files of Markdown, and out again.
    pub markdown: &'static str,
    /// The lock: a notebook saved in cipher.
    pub lock_note: &'static str,
    /// Arrows that hold on to two notes.
    pub arrows: &'static str,
    /// Matrices, cases, equations lined up (the examples are added when the notebook is planted).
    pub matrices: &'static str,
    /// A chart drawn from the table above it.
    pub charts: &'static str,
    /// The month, with what is due in it.
    pub month: &'static str,
    /// Days that come round again.
    pub again_note: &'static str,
    /// History, merging, exporting, printing, recording.
    pub keeping: &'static str,
    /// The colours and nibs of the pen.
    pub pen: &'static str,
    /// Pins, the notes last gone to, previews, mentions, renaming.
    pub finding: &'static str,
    /// Formulas and coloured code (the examples are added when the notebook is planted).
    pub formulas: &'static str,
    /// Cards to learn by, with two to try.
    pub cards: &'static str,
    /// What the note of a day begins with.
    pub templates: &'static str,
    /// Days on which tasks are due, and the agenda.
    pub days: &'static str,
    /// Tables that sort and add up, with one to try.
    pub tables: &'static str,
    /// Talks: the notebook shown slide after slide. A list of links follows it, written by the program.
    pub talks: &'static str,
    pub links: &'static str,
    pub backlinks: &'static str,
    pub transclusion: &'static str,
    pub motto_note: &'static str,
    pub drawing: &'static str,
    pub sketches: &'static str,
    pub inklink: &'static str,
    pub dice: &'static str,
    pub zoom_in: &'static str,
    pub spin: &'static str,
    pub zoom_out: &'static str,
    /// What the levels of dice are, where the level of a die stands, and what a press there does.
    pub levels: &'static str,
    pub inside: &'static str,
    pub colophon: &'static str,
    pub made: &'static str,
}

/// How a notebook works, and what its buttons do: a line for each, as short as it can be.
pub struct Help {
    // What the card that tells how a notebook works is called, and its parts
    pub title: &'static str,
    pub idea: &'static str,
    pub about: &'static str,
    pub writing: &'static str,
    // What a sheet is, a die, a die under a sheet, one beneath another, and the number in the corner
    pub sheet: &'static str,
    pub sheet_is: &'static str,
    pub die: &'static str,
    pub die_is: &'static str,
    pub under: &'static str,
    pub under_is: &'static str,
    pub beneath: &'static str,
    pub beneath_is: &'static str,
    pub level: &'static str,
    pub level_is: &'static str,
    // How to get about: with a mouse and keys (`_m`), with fingers (`_t`)
    pub six: &'static str,
    pub six_how: &'static str,
    pub next: &'static str,
    pub next_m: &'static str,
    pub next_t: &'static str,
    pub wheel_in: &'static str,
    pub into_t: &'static str,
    pub wheel_out: &'static str,
    pub out_t: &'static str,
    pub small: &'static str,
    pub small_m: &'static str,
    pub small_t: &'static str,
    // How to write; on Android (`_a`) a finger that rests begins a note
    pub new_note: &'static str,
    pub new_m: &'static str,
    pub new_t: &'static str,
    pub new_a: &'static str,
    pub change: &'static str,
    pub change_m: &'static str,
    pub change_t: &'static str,
    pub change_a: &'static str,
    pub shape: &'static str,
    pub link: &'static str,
    pub link_how: &'static str,
    pub menu: &'static str,
    pub menu_m: &'static str,
    pub menu_t: &'static str,
    pub moving: &'static str,
    pub moving_m: &'static str,
    pub moving_t: &'static str,
    pub several: &'static str,
    pub several_m: &'static str,
    pub several_t: &'static str,
    pub undo_m: &'static str,
    pub undo_t: &'static str,
    // That a button tells what it does, and where there is more to read
    pub rest_m: &'static str,
    pub rest_t: &'static str,
    pub more: &'static str,
    // What each button does, told to the hand that rests on it: the tools
    pub t_write: &'static str,
    pub t_draw: &'static str,
    pub t_lasso: &'static str,
    pub t_back: &'static str,
    pub t_find: &'static str,
    pub t_today: &'static str,
    pub t_home: &'static str,
    pub t_map: &'static str,
    pub t_present: &'static str,
    pub t_review: &'static str,
    pub t_attach: &'static str,
    pub t_save: &'static str,
    pub t_help: &'static str,
    // - the places
    pub t_level: &'static str,
    pub t_threads: &'static str,
    pub t_into: &'static str,
    pub t_out: &'static str,
    pub t_beneath: &'static str,
    pub t_above: &'static str,
    pub t_roll: &'static str,
    pub t_room: &'static str,
    pub t_tree: &'static str,
    // - what is under the three dots
    pub t_record: &'static str,
    pub t_import_md: &'static str,
    pub t_workings: &'static str,
    pub t_share: &'static str,
    pub t_history: &'static str,
    pub t_merge: &'static str,
    pub t_lock: &'static str,
    pub t_export_md: &'static str,
    pub t_reader_copy: &'static str,
    pub t_export_die: &'static str,
    pub t_print: &'static str,
    pub t_run_modules: &'static str,
    // - what can be done with what is chosen
    pub t_extract: &'static str,
    pub t_connect: &'static str,
    pub t_name: &'static str,
    pub t_reference: &'static str,
    pub t_send_to: &'static str,
    pub t_plugins: &'static str,
    pub t_die_menu: &'static str,
}

pub struct Lang {
    /// The language tag, as browsers give it ("de" matches "de-AT" too).
    pub code: &'static str,
    /// What the language calls itself.
    pub name: &'static str,
    /// Written from right to left: the interface changes sides.
    pub rtl: bool,
    pub ui: Ui,
    pub help: Help,
    pub seed: Seed,
}

pub static LANGS: [&Lang; 14] = [
    &en::LANG,
    &de::LANG,
    &fr::LANG,
    &es::LANG,
    &pt::LANG,
    &it::LANG,
    &ru::LANG,
    &ar::LANG,
    &fa::LANG,
    &he::LANG,
    &hi::LANG,
    &zh::LANG,
    &ja::LANG,
    &ko::LANG,
];

/// Choose a language from a list of wishes like "de-CH,de,en". The first wish that
/// can be met wins; English is the last resort.
pub fn pick(wishes: &str) -> usize {
    for wish in wishes.split([',', ';', ' ', '\n']) {
        let primary = wish.trim().split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
        // browsers still say "iw" for Hebrew now and then
        let primary = if primary == "iw" { "he".to_string() } else { primary };
        if let Some(i) = LANGS.iter().position(|l| l.code == primary) {
            return i;
        }
    }
    0
}

/// Put a name into a text at its `{}`.
pub fn fill(text: &str, name: &str) -> String {
    text.replacen("{}", name, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking() {
        assert_eq!(LANGS[pick("de-AT,en")].code, "de");
        assert_eq!(LANGS[pick("xx, ar-EG")].code, "ar");
        assert_eq!(LANGS[pick("iw")].code, "he");
        assert_eq!(LANGS[pick("fa-IR")].code, "fa");
        assert_eq!(LANGS[pick("zh-Hans-CN, en")].code, "zh");
        assert_eq!(LANGS[pick("pt-BR")].code, "pt");
        assert_eq!(LANGS[pick("")].code, "en");
        assert_eq!(LANGS[pick("tlh")].code, "en");
        assert_eq!(fill("new note “{}”", "x"), "new note “x”");
    }

    #[test]
    fn every_language_is_complete() {
        for l in LANGS {
            let u = &l.ui;
            let all = [
                u.write, u.draw, u.lasso, u.back, u.find, u.today, u.home, u.save, u.help, u.bold, u.italic, u.strike, u.mark, u.code, u.extract, u.connect,
                u.bigger, u.smaller, u.name, u.reference, u.delete, u.copy, u.cut, u.send_to, u.sent_to, u.paste, u.linked_from, u.find_prompt, u.name_prompt, u.new_note, u.a_sketch, u.sketch_named,
                u.language, u.connect_hint, u.not_on_sheet, u.no_such_name, u.copied, u.copied_ref, u.nowhere_back, u.nothing_undo, u.nothing_redo,
                u.note_exists, u.nothing_to_link, u.connected, u.self_link, u.saved, u.not_saved, u.changed_elsewhere, u.draft, u.aria, u.file_kind, u.attach, u.loading,
                u.hide_threads, u.show_threads, u.whole_screen, u.whole_screen_off, u.saved_elsewhere, u.unloadable, u.open_here, u.open_tab, u.scripts_off, u.scripts_on, u.sheet_tags_prompt, u.sheet_name_prompt, u.die_name_prompt, u.attached, u.too_big, u.overview, u.present, u.your_name, u.modified, u.created, u.show_workings, u.hide_workings, u.pause, u.play, u.later, u.earlier, u.nothing_to_roll, u.roll, u.run_one, u.run_all, u.sheet_n, u.redo, u.undo, u.modules_wait, u.run_modules, u.share, u.light_paper, u.dark_paper, u.read_only, u.reader_copy, u.imported, u.export_md, u.import_md, u.no_lock, u.unlocked, u.locked, u.wrong_password, u.password_again, u.password, u.lock, u.original, u.print, u.export_die, u.the_die, u.die_beneath, u.die_above, u.level_n, u.die_to_level, u.tree, u.rename, u.new_above, u.new_beneath, u.new_on_sheet, u.move_up, u.move_down, u.move_to_sheet, u.delete_sure, u.not_a_notebook, u.merged, u.merge, u.looking_back, u.no_versions, u.restore, u.history, u.no_mic, u.record, u.nothing_due, u.easy, u.good, u.hard, u.again, u.show_answer, u.review, u.mentioned_in, u.relinked, u.in_other_books, u.book_elsewhere, u.no_such_book, u.die_into, u.die_out,
            ];
            let h = &l.help;
            let told = [
                h.title, h.idea, h.about, h.writing,
                h.sheet, h.sheet_is, h.die, h.die_is, h.under, h.under_is, h.beneath, h.beneath_is, h.level, h.level_is,
                h.six, h.six_how, h.next, h.next_m, h.next_t, h.wheel_in, h.into_t, h.wheel_out, h.out_t, h.small, h.small_m, h.small_t,
                h.new_note, h.new_m, h.new_t, h.new_a, h.change, h.change_m, h.change_t, h.change_a, h.shape, h.link, h.link_how, h.menu, h.menu_m, h.menu_t, h.moving, h.moving_m, h.moving_t, h.several, h.several_m, h.several_t, h.undo_m, h.undo_t, h.rest_m, h.rest_t, h.more,
                h.t_write, h.t_draw, h.t_lasso, h.t_back, h.t_find, h.t_today, h.t_home, h.t_map, h.t_present, h.t_review, h.t_attach, h.t_save, h.t_help,
                h.t_level, h.t_threads, h.t_into, h.t_out, h.t_beneath, h.t_above, h.t_roll, h.t_room, h.t_tree,
                h.t_record, h.t_import_md, h.t_workings, h.t_share, h.t_history, h.t_merge, h.t_lock, h.t_export_md, h.t_reader_copy, h.t_export_die, h.t_print, h.t_run_modules,
                h.t_extract, h.t_connect, h.t_name, h.t_reference, h.t_send_to, h.t_plugins, h.t_die_menu,
            ];
            assert!(told.iter().all(|t| !t.trim().is_empty() && !t.contains('\n')), "{}: an empty line on the card, or a broken one", l.code);
            // (what a button does is said in a bubble, not in a paragraph)
            assert!(told.iter().all(|t| t.chars().count() <= 130), "{}: {:?} is long", l.code, told.iter().max_by_key(|t| t.chars().count()));
            let s = &l.seed;
            assert!([s.mirror_note, s.plain_note, s.chance_note, s.board_note, s.film_note, s.mod_block, s.mod_leave, s.meta_note, s.mod_intro, s.mod_room, s.mod_macro, s.mod_widget, s.mod_filter, s.mod_calc, s.mod_command, s.mod_hook, s.mod_export, s.mod_import, s.mod_iface, s.mod_api, s.mod_sort, s.mod_ics, s.mod_csv, s.tables, s.keys, s.lists, s.sheets, s.sheet_tag, s.sheet_ways, s.talks, s.days, s.templates, s.cards, s.formulas, s.finding, s.pen, s.keeping, s.again_note, s.month, s.charts, s.matrices, s.arrows, s.lock_note, s.markdown, s.readers, s.together, s.day_form].iter().all(|t| !t.trim().is_empty()), "{}: an empty note", l.code);
            assert!(s.sheets.contains(&format!("data-tag=\"{}\"", s.sheet_tag)), "{}: the sheet's style does not name its tag", l.code);
            assert!(s.lists.lines().any(|line| crate::mark::list_line(line.trim()).is_some()), "{}: no list in the note on lists", l.code);
            assert!(all.iter().all(|t| !t.trim().is_empty()), "{}: an empty text", l.code);
            for t in [u.sheet_n, u.level_n, u.die_to_level, u.new_on_sheet, u.move_to_sheet, u.delete_sure, u.sent_to, u.modules_wait, u.imported, u.merged, u.saved_elsewhere, u.relinked, u.new_note, u.sketch_named, u.copied_ref, u.attached, u.too_big] {
                assert_eq!(t.matches("{}").count(), 1, "{}: {t:?} needs exactly one {{}}", l.code);
            }
            // a language written from right to left says so, and the others do not
            let letters = |t: &str| t.chars().filter(|c| c.is_alphabetic()).count();
            let rtl = |t: &str| t.chars().filter(|c| crate::mark::is_rtl(*c)).count();
            let (n, r) = (all.iter().map(|t| letters(t)).sum::<usize>(), all.iter().map(|t| rtl(t)).sum::<usize>());
            assert_eq!(l.rtl, r * 2 > n, "{}", l.code);
            assert!(!l.name.is_empty() && l.code.len() == 2);
        }
    }
}
