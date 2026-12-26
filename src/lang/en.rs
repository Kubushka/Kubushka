//! English.

use crate::i18n::{Help, Lang, Seed, Ui};

pub static LANG: Lang = Lang {
    code: "en",
    name: "English",
    rtl: false,
    ui: Ui {
        write: "write",
        draw: "draw",
        lasso: "lasso",
        back: "back",
        find: "find",
        today: "today",
        overview: "map",
        home: "home",
        save: "save",
        attach: "attach",
        present: "present",
        help: "?",
        bold: "B",
        italic: "I",
        strike: "S",
        mark: "H",
        code: "code",
        extract: "extract",
        connect: "connect",
        bigger: "bigger",
        smaller: "smaller",
        name: "name",
        reference: "ref",
        delete: "delete",
        copy: "copy",
        cut: "cut",
        send_to: "send to",
        sent_to: "sent to {}",
        paste: "paste",
        linked_from: "linked from",
        in_other_books: "linked from other notebooks",
        book_elsewhere: "links into other notebooks lead there in the launcher and in the app",
        no_such_book: "that notebook is not in the folder",
        find_prompt: "find",
        name_prompt: "name",
        new_note: "new note “{}”",
        a_sketch: "a sketch",
        sketch_named: "sketch “{}”",
        language: "language",
        loading: "loading…",
        unloadable: "cannot be shown",
        open_here: "click to open it here",
        open_tab: "click to open it in a new tab",
        scripts_off: "scripts are off: click to run them",
        scripts_on: "scripts are running: click to stop them",
        sheet_tags_prompt: "tags of this sheet",
        sheet_name_prompt: "title of this sheet",
        die_name_prompt: "name of this die",
        connect_hint: "click what this should link to — Esc cancels",
        not_on_sheet: "that is not on any sheet yet",
        no_such_name: "nothing by that name",
        copied: "copied",
        copied_ref: "copied {} — paste it into any note",
        nowhere_back: "nowhere to go back to",
        nothing_undo: "nothing to undo",
        nothing_redo: "nothing to redo",
        note_exists: "there is a note of that name already",
        nothing_to_link: "nothing there to link to",
        connected: "connected",
        self_link: "a thing cannot link to itself",
        saved: "saved — the file now contains itself, and this",
        not_saved: "not saved",
        changed_elsewhere: "the file has changed since it was opened — choose where to save this",
        saved_elsewhere: "saved elsewhere — {}",
        draft: "picked up where you left off — not yet saved to the file",
        attached: "{} travels inside the notebook now",
        too_big: "{} is too large to carry inside the notebook",
        relinked: "links that follow the new name: {}",
        mentioned_in: "mentioned in",
        review: "review",
        show_answer: "show",
        again: "again",
        hard: "hard",
        good: "good",
        easy: "easy",
        nothing_due: "no cards are due",
        record: "record",
        no_mic: "no microphone to record from",
        history: "history",
        restore: "restore",
        no_versions: "no earlier versions yet: each save keeps one",
        looking_back: "this is an earlier version: restore it or leave it first",
        merge: "merge a copy",
        merged: "merged: {}",
        not_a_notebook: "that file is no notebook",
        export_die: "export this die",
        the_die: "the die",
        die_beneath: "the die beneath",
        die_above: "the die above",
        level_n: "level {}",
        die_to_level: "move the die to level {}",
        go: "go to",
        add: "add",
        view: "view",
        file: "file",
        plugins: "plugins",
        help_me: "help",
        die_into: "into the die under this sheet",
        die_out: "out of this die",
        new_die: "new die",
        move_to: "move",
        above: "above",
        beneath: "beneath",
        tree: "as a tree",
        rename: "rename",
        new_above: "new die above",
        new_beneath: "new die beneath",
        new_on_sheet: "new die on sheet {}",
        move_up: "move up",
        move_down: "move down",
        move_to_sheet: "move to sheet {}",
        delete_sure: "really delete, with all that is in it ({})",
        print: "print the talk",
        original: "as it first was",
        lock: "lock",
        password: "password",
        password_again: "once more",
        wrong_password: "wrong password",
        locked: "locked — from now on it is saved in cipher",
        unlocked: "the lock is off",
        no_lock: "no cipher here: open the notebook from disk, from localhost or over https",
        import_md: "take in Markdown",
        export_md: "export as Markdown",
        imported: "{} notes taken in",
        reader_copy: "copy for readers",
        read_only: "a copy for readers: it stays as it is",
        dark_paper: "dark paper",
        light_paper: "light paper",
        share: "share",
        run_modules: "run the modules",
        modules_wait: "{} pieces of program wait for your leave: ⋯",
        undo: "undo",
        redo: "redo",
        sheet_n: "sheet {}",
        run_all: "all of them",
        run_one: "run",
        roll: "roll the die",
        nothing_to_roll: "nothing there to roll for",
        earlier: "earlier",
        later: "later",
        play: "play",
        pause: "pause",
        hide_workings: "hide how it works",
        hide_threads: "hide the threads",
        show_threads: "show the threads",
        whole_screen: "full screen",
        whole_screen_off: "leave full screen",
        show_workings: "show how it works",
        created: "created",
        modified: "modified",
        your_name: "your name",
        aria: "Kubushka: a notebook on a die",
        file_kind: "Kubushka notebook",
    },
    help: Help {
        title: "How a notebook works",
        idea: "The idea",
        about: "Getting about",
        writing: "Writing",
        sheet: "A sheet",
        sheet_is: "is a page. Write and draw on it wherever you like.",
        die: "A die",
        die_is: "holds six sheets, as a folder holds pages.",
        under: "A die under a sheet",
        under_is: "lies under the middle of each: a folder in the folder. So there is always more room.",
        beneath: "A die beneath a die",
        beneath_is: "is as large as it, and holds six more sheets.",
        level: "The number in the corner",
        level_is: "is the level: how many dice deep you are.",
        six: "another sheet of this die",
        six_how: "press the number in the corner of the sheet",
        next: "the sheet next door",
        next_m: "Ctrl + arrow, or Ctrl + drag",
        next_t: "move two fingers together across the glass",
        wheel_in: "Ctrl + wheel, forward",
        into_t: "spread two fingers in the middle of the sheet, until the die fills the window",
        wheel_out: "Ctrl + wheel, back",
        out_t: "pinch two fingers together on a whole sheet",
        small: "small print",
        small_m: "Alt + wheel brings it close, the wheel alone slides",
        small_t: "spread two fingers; one finger slides",
        new_note: "a new note",
        new_m: "click on free paper and write",
        new_t: "tap on free paper and write",
        new_a: "hold a finger still on free paper",
        change: "change a note",
        change_m: "click into it, or on the small pen beside it",
        change_t: "tap on it, or on the small pen beside it",
        change_a: "tap on the small pen beside it",
        shape: "heading, list, box to tick, bold",
        link: "a link to another note",
        link_how: "write [[ and choose a name",
        menu: "what can be done with a note",
        menu_m: "the right mouse button on it",
        menu_t: "hold a finger on it",
        moving: "move a note, a picture, ink",
        moving_m: "drag it",
        moving_t: "hold a finger on it, then move",
        several: "choose several",
        several_m: "drag around them on free paper",
        several_t: "take the lasso and draw around them",
        undo_m: "Ctrl + Z, as often as you like",
        undo_t: "as often as you like",
        rest_m: "Rest the pointer on a button, and it tells what it does.",
        rest_t: "Hold a finger on a button, and it tells what it does.",
        more: "more, in the first notes",
        t_write: "click on free paper, and write there",
        t_draw: "the pointer is a pen",
        t_lasso: "draw around notes and ink to choose them together",
        t_back: "to where you were before",
        t_find: "notes and sheets, by the words in them",
        t_today: "the note of this day; it begins if there is none",
        t_home: "sets the sheet straight and shows all of it",
        t_map: "all dice and their sheets at a glance",
        t_present: "a talk: one sheet after the other, without the tools",
        t_review: "asks the cards that are due - lines like question :: answer",
        t_attach: "puts a picture, a sound, a film or a file into the notebook",
        t_save: "writes everything into the notebook's own file",
        t_help: "how a notebook works",
        t_level: "the six sheets of this die, and the way to the others",
        t_threads: "the lines that lead from link to note",
        t_into: "the smaller die under the middle of this sheet, with six sheets of its own",
        t_out: "back to the sheet this die lies under",
        t_beneath: "a die as large as this one, with six more sheets",
        t_above: "back up to the die above this one",
        t_roll: "goes to some note, as chance has it",
        t_room: "the overview in space: turn it, and fly to a sheet",
        t_tree: "the overview as a list of names, like folders",
        t_record: "keeps what is said into the microphone, as a note",
        t_import_md: "makes a note of each Markdown file",
        t_workings: "puts the first notes and the program out of sight; nothing is lost",
        t_share: "hands the notebook to another app",
        t_history: "every save is kept: look at an earlier one, or take it back",
        t_merge: "takes in what was changed in another copy of this notebook",
        t_lock: "writes the file in cipher, and asks for a password",
        t_export_md: "the notes of this die as Markdown files",
        t_reader_copy: "a notebook that can be read, but not changed",
        t_export_die: "this die as a notebook of its own",
        t_print: "one slide to a page",
        t_run_modules: "lets the small programs of this notebook run",
        t_extract: "moves the words into a note of their own",
        t_connect: "then click what this should lead to",
        t_name: "a name for this drawing, so that links find it",
        t_reference: "copies a pointer to this very place",
        t_send_to: "moves it to another sheet",
        t_plugins: "what the small programs of this notebook offer",
        t_die_menu: "name it, move it, delete it, or make a new one near it",
    },
    seed: Seed {
        home: "Kubushka",
        motto: "Motto",
        spiral: "spiral",
        scale: 1.0,
        kubushka: "# Kubushka
*a notebook on a die*

This is a sheet of paper. **Click on a free place and write** — on Android, hold a finger there. With **draw** the pointer is a pen, and **save** keeps it all in this one file.

**?** shows how everything is done, with a mouse or with fingers. On a phone it stands under **⋯**.",
        turning: "## Getting about
- **Another sheet**: press the number in the corner, and choose. Or **Ctrl + arrow**; or move two fingers together.
- **Into the die under a sheet**: **Ctrl + wheel**, or **I**; or spread two fingers in the middle of the sheet.
- **Out again**: the other way, or **O**; or pinch two fingers together.
- **A die beneath this one**, with six more sheets: **PageDown**, and **PageUp** back.
- **Small print** comes close with **Alt + wheel**, or with two fingers. The wheel alone, or one finger, slides the view.

Lost? **map** shows all there is, **back** leads to where you were, **home** sets the sheet straight.",
        wells: "## How it is built
- A **sheet** is a page, like this one.
- A **die** holds six sheets, as a folder holds pages.
- Under the middle of every sheet lies another die: a folder in the folder. So there is always more room.
- The number in the corner is the **level**: how many dice deep you are. This die is level 0.",
        where_to: "## What to look at next
- [[Writing]]: notes, lists, choosing and moving
- [[Links]]: from note to note — and tables, cards, charts
- [[Drawing]]: the pen
- [[Dice within dice]]: more room, and the levels
- [[Colophon]]: how all this is made; the file holds its own source",
        writing: "# Writing
Click on empty paper and write. Click into a note to change it: while the caret is in it the markup shows, when you leave it turns into type. The small pen beside a note does the same — also where a click on the note itself would follow a link or tick a box.

- `# Heading` gives a note its name
- `**bold**` `*italic*` `~~struck~~` `==marked==`
- [ ] a task: click the box
- [x] done
  - **Tab** moves a line in, and an outline grows

Letters are as large as they looked when you began the note. Zoom in and you write small — in the margin of a word, if you like.",
        selecting: "## Choosing and moving
- **Words**: drag across them. A second click takes the word, a third the whole note.
- **A note**: the right mouse button, or a finger resting on it.
- **Several**: drag around them on empty paper, or take the **lasso**.
- **Moving**: drag a note, a picture, a drawing. While you write in a note, the two handles at its sides move it and set its width.
- **Taking along**: **Ctrl + C** copies, **Ctrl + X** cuts out, **Ctrl + V** puts down, on another sheet too. Words marked on a web page can be dragged onto the paper.
- **Taking back**: **Ctrl + Z**.

What is chosen has a row of tools: **[[ ]]** makes the words a link, **connect** asks what they should lead to, **extract** moves them into a note of their own, **send to** moves a note to another sheet.

On Android, hold a finger on empty paper and a note begins there. A tap on a chosen note, or on its pen, writes in it — in the phone's own text field, with the phone's own menu. A tap beside it leaves the note.",
        media_hint: "Pictures, sound and film can be put on paper too — see [[Pictures, sound, film]], on the die under this sheet.",
        styles: "## Styles
A block fenced with three backticks and `css` is a style sheet for the whole notebook. It reaches notes by their tags (`data-tag`), their headings (`data-title`), or all of them (`.note`):

```css
[data-tag=\"Motto\"] {
  color: rgb(122, 35, 24);
  background: #f3dfbd;
  border-left: 4px solid #b5472f;
  border-radius: 4px;
  padding: 6px 10px;
}
```

Whatever CSS says about a box is painted: gradients in layers, borders that are images, outlines, `::before` and `::after` — and an `animation` runs. The writing follows as well: its font, its size, the room between letters and lines, shadows, where the lines stand.

Everything a note is made of is, to the style sheet, the element a web page would have there: a head is `h1`, `h2`, a paragraph `p`, an entry of a list `li`, a quote `blockquote`, a cell of a table `th` or `td`, bold and slanted words `b` and `i`, a link `a`, a picture `img` with its caption in `alt`. So `h2 { color: red }` colours the heads written with `##`, `li:nth-child(odd)` is every other entry, and `[data-tag=\"x\"] img { border-radius: 12px }` rounds the pictures in notes tagged *x*. Painted are ink, ground, border, room inside, shadow, opacity and filters, bold and slanted, lines under and through the words. And a piece is as large as said, with the room said around it: `font-size`, `margin`, `padding` and the width of a border are part of how the note is laid out, and what follows moves over — `h2 { font-size: 30px; margin-top: 24px }`.

A tag itself — a word written with `#`, or a sheet's tag beside its pips — is `.tag`, and the tag *x* is `.tag[data-name=\"x\"]`. Its ink, a ground, a border, room inside and a shadow are painted, and it is written bold or slanted:

```css
.tag[data-name=\"Motto\"] {
  color: #b5472f;
  font-weight: bold;
}
```",
        styled: "This note carries the tag #Motto — and the style sheet beside it paints it.",
        media: "## Pictures, sound, film
`![a caption](address)` on a line of its own shows what is at the address: a picture, a film, a sound, a PDF, a web page. Addresses on the web work, and so do files next to this one. Or drop a file on the paper — **attach** does the same — and it travels inside the notebook.

A film on YouTube or Vimeo: its address in `![](…)`, or the `<iframe …>` the site hands out for embedding. And a block fenced with three backticks and `html` is shown as a living page.

Scripts in such a page stay off until you click its head. Pull at the small corner of a picture, a film or a page to size it; the size is written into its line: `![a caption|300](address)`.
![Kubushka](kubushka.svg)",
        keys: "## Keys
When no note is being written in — **Esc** leaves one — every tool has its key: **W** write, **D** draw, **L** lasso, **B** back, **F** find, **T** today, **H** home, **M** map, **P** present, **A** attach, **G** language, **#** the tags of the sheet. **Alt + W**, **D** or **L** changes the tool even in the middle of writing.

**Ctrl + F** finds: it lists what it finds, and marks it on the sheet.",
        lists: "## Lists
`{{list: filter}}` on a line of its own lists everything the filter lets through — a line for each, every line a link. Here are the open tasks of this notebook:

{{list: is:todo}}

A filter is made of `#tag`, `[[Name]]` (links there), a word or `\"some words\"` (contains them), `sheet:here`, `die:here`, `sheet:#tag`, and `is:note`, `is:task`, `is:todo`, `is:done`, `is:sheet`, `is:drawing`. A blank means *and*, `|` means *or*, `-` means *not*, brackets group, `limit:5` cuts the list short. Without `is:` a list holds notes — and the sheets that carry the tag asked for, or were begun or changed when, or by whom, it asks.",
        sheets: "## Sheets
A sheet has a title and tags of its own: click the pips in its corner, or press **#** for the tags. **Ctrl + F** finds a sheet by its title and by its tags: `#night`, or several at once. This one is tagged *night*, and the style sheet below reaches it as `.sheet`:

```css
.sheet[data-tag=\"night\"] {
  background: #1b2238;
  color: #f1e6cd;
}
```

The notes on it are `.sheet[data-tag=\"night\"] .note`. Lists find such sheets with `is:sheet #night`, and what lies on them with `sheet:#night`.",
        sheet_ways: "## Addressing sheets
A style sheet finds a sheet by its tags, by its number — the pips, 1 to 6 — and by its die, and the notes that lie on it:",
        talks: "# Talks
**P** — or *present* — turns the notebook into a talk: tools and threads step aside, and one slide follows the other. **→** or **Space** goes on, **←** goes back, **Esc** ends it.

With a note in hand, its links are the slides, in the order they are written: the heading of a sheet shows the whole sheet, any other link the note it leads to, and a list gives a slide for each of its lines. With no note in hand, the sheets of the die follow each other, and after each sheet those of the die that lies on it.

Click into this note, then on *present*:",
        tables: "## Tables
Lines that begin with `|` are the rows of a table, the first its head. Click a cell of the head and the rows are sorted by that column. A cell that says `=sum`, `=avg`, `=count`, `=min` or `=max` shows that of its column. Numbers are read as they are written, `3.20` or `3,20`; what is worked out is written the way this language writes numbers.

| Thing | Price |
|---|---|
| bread | 3.20 |
| cheese | 7.50 |
| wine | 12 |
| together | =sum |",
        days: "## Days
`@2030-01-05` in a task says when it is due. `{{agenda}}` lists the open tasks that have a day, day by day; `{{sum: …}}` adds up the last number of each.

- [ ] pay the rent 950 @2030-01-05
- [ ] ring the plumber @2030-01-03

{{agenda}}

{{sum: is:todo sheet:here}}",
        templates: "## Templates
A note tagged `#template/day` is what the note of a day begins with: **today** (**T**) writes it into the new note, with `{{title}}` and `{{date}}` filled in. Written like this — outside a block of code:

```
# Day plan #template/day
- [ ] 
## Notes for {{title}}
```",
        cards: "## Cards
A line `question :: answer` is a card. **review** (**R**) asks the cards that are due: **Enter** shows the answer, **1** to **4** say how it went — again, hard, good, easy — and the card comes back after a time that grows with every good answer.

A card may run over several lines and hold all a note holds — a picture, a film, a sound, a formula. A line that ends in `::` is answered by the lines under it, down to the next empty line; and around a line that is nothing but `::`, the lines above ask and the lines below answer.

- kubushka :: a die
- quine :: a program that writes itself out

the first three prime numbers ::
2
3
5",
        formulas: "## Formulas and code
Between dollar signs stands a formula, written the way TeX has it: `$a^2 + b^2 = c^2$` within a line, `$$…$$` on a line of its own. A block of code that names its language is coloured.",
        finding: "## Finding again
**find** (**F**), before anything is typed, offers the pinned notes (★) and those last gone to (↺); the chip **★** pins the notes in hand. **↑ ↓** go through what it finds, **Enter** opens the one that is marked. Rest the pointer on a link, and the note it leads to shows beside it. Where the name of the note in hand is said without a link, **[[ ]]** makes it one. Change a heading, and the links to it change along.",
        pen: "## The pen
With **draw**, a tray holds six colours and three nibs: the pen, a broad marker the paper shows through, and a rubber that takes away the lines it touches. Hold the pen still for a moment at the end of a line, and a rough line becomes straight, a rough circle round, a rough box square.",
        keeping: "## Keeping
The button **⋯** holds what is done less often. **history** (**Y**) lists what the file held at every save; a click shows a version, **restore** takes it back — and **Ctrl + Z** undoes that. **merge a copy** takes in a copy of this notebook that was changed elsewhere, note by note. **export this die** writes the die in view as a notebook of its own. **print the talk** (**Ctrl + P**) prints a slide to a page, and **record** keeps what is said into the microphone. **dark paper** turns the paper dark and the ink light, and **light paper** turns it back; left alone, the paper follows the device. Where the browser can hand a file to another app — on a phone, mostly — **share** passes the notebook on, saved as it is.",
        again_note: "## Again and again
A day followed by `+1w` comes round again, week after week; `+3d`, `+2w`, `+1m` and `+1y` count in days, weeks, months and years. Tick such a task and it is not gone: its day moves on to the next time, and the box is open again.

- [ ] water the plants @2026-01-05+1w
- [ ] read the meter @2026-01-01+1m",
        month: "## The month
`{{calendar}}` shows this month: a day on which something is due is marked, today stands bold, and below is listed what is due, day by day. `{{calendar: +1}}` is next month, `{{calendar: 2030-01}}` a month by its name. A filter narrows it as in any list, and `is:note` lets in the notes that carry a day — a birthday `@1815-12-10+1y` comes round every year.

{{calendar}}",
        charts: "## Charts
`{{chart}}` under a table draws it: the first column names the bars, and every column of numbers is a row of them. `{{chart: line}}` draws lines instead, and the name of a column — `{{chart: Rain}}` — draws that column alone.

| Month | Rain | Sun |
|---|---|---|
| March | 41 | 120 |
| April | 38 | 170 |
| May | 55 | 210 |
| June | 62 | 230 |

{{chart}}",
        matrices: "## Matrices and cases
What TeX writes between `begin` and `end` works too: `pmatrix`, `bmatrix` and `vmatrix` set their entries in rows and columns, `cases` tells cases apart, and `aligned` sets lines under each other, lined up where the `&` stands. Click into this note to see how it is written.",
        arrows: "## Arrows that hold on
Draw a line from one note to another and hold the pen still at its end: it becomes an arrow that holds on to both. Move either note, and the arrow comes along; take one of them away, and the arrow goes with it. The one on this sheet comes from the note on the pen.",
        lock_note: "## The lock
**⋯ → file → lock** asks for a password, twice. From then on the file is written in cipher — the notes, their earlier versions, the files they carry — and asks for the password when it is opened; the draft the browser keeps is sealed too. An empty password, twice, takes the lock off again. Nobody else keeps the password: if it is forgotten, the notes are lost. The program and its source stay readable — they are no secret.",
        markdown: "## Markdown, in and out
**⋯ → add → take in Markdown** takes files of Markdown — or a whole folder of them, packed as a zip — and makes a note of each, on a die of their own. The pictures chosen with them travel along, and links from file to file become links from note to note. **export as Markdown** writes the notes of the die in view as such files again, packed into one, with the files they show. Drawings stay behind.",
        readers: "## A copy for readers
**⋯ → file → copy for readers** writes the die in view as a notebook that can be read, turned, searched and presented, but not changed. That is a courtesy, not a lock: whoever opens the file in an editor can still change it.",
        together: "## Two computers
A notebook kept in a shared folder or on a server may be saved elsewhere while it lies open here. It looks at its file now and then and takes in what the other one saved, note by note — once the note that is being written is left. If nothing was unsaved here, the notebook is then what the file is; if something was, **save** writes the two together. Kubushka's own program, on a computer or a phone, can be told to save by itself a moment after the writing stops: then each of two devices follows the other closely. And what has not been saved is not lost with the window: the browser keeps a draft, the files put in since included.",
        day_form: "A day is written year first — `@2030-01-05` — in every language alike; once the note is left it is shown the way this language writes it, and it may be typed that way too.",
        mod_intro: "## Modules and plugins
A notebook can carry program of its own: JavaScript, written in a block of code named `module` or `plugin`. A module makes things a note can call on — macros, widgets, filters, sorters, sums. A plugin can act as well: buttons under **⋯**, moments it is told of, ways out of the notebook and into it.",
        mod_room: "## A closed room
These blocks run shut away from the page: without network, without files, with nothing but what they are handed. What comes in a notebook from elsewhere does not run until you allow it — **⋯**, **run the modules**; what you write here yourself runs at once. `{{modules}}` lists every block: ✓ it runs, ◌ it waits, ⚠ it has failed.",
        mod_macro: "## Macros
`kubushka.macro(name, fn)`: where `{{name: …}}` stands, there is shown what the function returns — Markdown, on a line of its own or in the middle of one.",
        mod_widget: "## Widgets
`kubushka.widget(name, draw, click)` draws. `draw(args, g)` sets a size and paints with `g.rect`, `g.line`, `g.circle`, `g.path` and `g.text`, in the ink of the sheet. What `click(args, at)` returns is written into the note in place of the old args — so a widget keeps what it shows, and **Ctrl+Z** takes it back. Click the meter.",
        mod_filter: "## Filters and sorters
`kubushka.filter(name, fn)` makes a word for lists: `name:…` lets through what the function says yes to. `kubushka.sorter(name, fn)` makes an order: `sort:name` lists by what the function returns. Both are handed a thing with its `text`, `tags`, `kind` and `due`.",
        mod_calc: "## Sums of your own
`kubushka.calc(name, fn)` makes one number out of what a list finds: the function is handed the last number of each, and `{{name: …}}` shows what it returns, written the way this language writes numbers.",
        mod_command: "## Commands
`kubushka.command(label, fn)` puts a button under **⋯** — only a block named `plugin` may do that. The function is handed the note in hand and may change it with `kubushka.change`, write another with `kubushka.add`, or say something with `kubushka.say`; **Ctrl+Z** takes it back. A widget can be a button too: this one sorts the list below it.",
        mod_hook: "## Moments
`kubushka.on(moment, fn)` lets a plugin be told what happens: `open` when the notebook is opened; `leave` when a note is left after writing — what the function returns is then the text of the note —; `save` when the notebook has been saved. With this one: write `@today` or `@tomorrow` in a task and leave the note.",
        mod_export: "## Ways out
`kubushka.exporter(label, how, fn)` puts a way out under **⋯**: the function is handed what the filter in `how` finds, and what it returns is saved as a file. This one writes the open tasks that have a day as a calendar file; taken into a calendar, they come with a reminder.",
        mod_import: "## Ways in
`kubushka.importer(label, how, fn)` puts a way in under **⋯**: a file is chosen, the function is handed its text, and every text it returns becomes a note. This one makes a table of a file of comma-separated values.",
        mod_iface: "## Interfaces
What one block makes, another can use: `kubushka.provide(name, what)` offers functions under a name, `kubushka.use(name)` takes them, in whatever order the blocks stand. So one module can be the tool of others.",
        mod_api: "## What a block can ask
`kubushka.notes(filter)` and `kubushka.tasks(filter)` give what a filter finds, each with `id`, `kind`, `text`, `tags`, `due` and `n`, its last number. `kubushka.today()`, `kubushka.lang` and `kubushka.night` say how things stand; `kubushka.number(n)` and `kubushka.date(day)` write the way this language does. A plugin may also `kubushka.change(id, text)`, `kubushka.add(text)`, `kubushka.save(file, text)` and `kubushka.run(label)`. A function that does not come back is stopped.",
        mod_sort: "Sort the list",
        mod_ics: "Tasks as a calendar",
        mod_csv: "Table from a file",
        mirror_note: "## Words for every reader
The sheet in view is also there as plain words, under the picture: a screen reader reads the notes in their order, with headings, lists, links and boxes to tick; the browser's own search finds what is written, and its translation puts the sheet into another language.",
        plain_note: "## Out of sight
**⋯ → view → hide how it works** puts away how the notebook works: these first notes, its source, every note tagged `#workings` and all that lies on a sheet tagged `workings`. Nothing is lost: it stays in the file, and what it holds of program goes on running. A die that held nothing else is closed meanwhile: no way in, nothing to write over. **⋯ → view → show how it works** brings it back, and so does **?**.",
        chance_note: "## Chance
**⋯ → go to → roll the die** (X) lands on some note, wherever it lies. `{{roll: #tag}}` is a button for one of the things a filter finds, and `sort:random` puts a list in another order every day.

{{roll}}",
        board_note: "## A board
`{{board: todo doing done}}` sets what carries these tags in columns. « and » move a thing next door; carried — by the pointer, or by a finger that has rested on it — it goes to any column. Its tag is rewritten where it stands.

- [ ] sow #todo
- [ ] water #doing
- [x] reap #done

{{board: todo doing done sheet:here}}",
        film_note: "## Versions as a film
While an earlier version is looked at (**⋯ → file → history**), ‹ and › go one version back and on, ▶ shows them one after another, and under them stands a mark for each: tap one, or draw along them. The sheet stays where it is, so a note is seen as it was then, and then. **restore** takes back the one that shows.",
        mod_block: "## Blocks that are drawn
`kubushka.block(name, draw, click)` gives a fenced block a face: what stands between the fences is handed to `draw`, and what `click` returns is written there instead. This one draws rows of `#` and `.` as squares; a click turns one over.",
        mod_leave: "## Leave, block by block
Program that came from elsewhere waits. As long as it waits, a note shows *⋯ → run the modules* wherever it calls on such a block. **⋯ → run the modules** lists what waits: a tap on a block shows it, **run** lets that one run, **all of them** lets all. To carry a module to another notebook, choose its note and **⋯ → file → export as Markdown**; there, **⋯ → add → take in Markdown** lays it on the sheet in view, where it waits for leave.",
        meta_note: "## What a sheet knows of itself\nEvery sheet keeps when it was **created** and when it was last **modified** — and by whom, once you have said who you are. Click the pips in the corner of a sheet, or press **#**: under its tags stands what is known of it, and there **your name** is asked for. The name stays in this browser; it goes onto the sheets you change and nowhere else.\n\nA list can ask for all of it: `modified:today`, `modified:week`, `created:<2027-01-01`, `created:>=-30`, `creator:me`, `modifier:ada` — and `sort:modified` puts what was changed last first. `{{sheet}}` in a note says it of the sheet the note lies on (a dash for as long as nothing is known):\n\n{{sheet}}\n\nChanged this week:\n{{list: is:sheet modified:week sort:modified limit:5}}",
        sheet_tag: "night",
        links: "# Links
`[[Name]]` leads to the note whose heading is *Name*. If there is none yet, following the link begins it. `[[Name|other words]]` shows other words, `#tag` is short for `[[tag]]`, and `((b7))` points at one single block — **ref** copies such a pointer. While you write a link the names it could lead to are offered under the caret: **↑ ↓** choose, **Enter** or **Tab** writes one out, and so does a click or a tap; **Esc** sends them away.

Every link is also a **thread**, drawn from the word to its note — or setting off towards it, when the note is out of sight. Click a thread to travel along it; **back** returns. The square with a thread, in the corner, hides all threads, and shows them again; on a phone it stands under **⋯ → view**.",
        backlinks: "## Backlinks
Put the caret into a note: the notes that link *to* it are listed at its top right corner, each with the line its link stands on. [[Kubushka]] is linked from nearly everywhere.",
        transclusion: "## Transclusion
`![[Name]]` shows the note itself, alive:
![[Motto]]",
        motto_note: "# Motto
*Alea iacta est* — the die is cast.",
        drawing: "# Drawing
Pick **draw**: the pointer is a pen. With a mouse, slow strokes are broad and quick ones fine; a stylus draws as hard as you press.",
        sketches: "Throw a lasso around some ink and **name** it. Now it is a note like any other: [[spiral]] leads to it, and `![[spiral]]` shows it —
![[spiral]]",
        inklink: "Drawings link too: select one, **connect**, click a note. The spiral leads to the [[Motto]].",
        dice: "# Dice within dice
Every sheet has a die under its middle. It shows on the way into it.",
        zoom_in: "Zoom in — **Ctrl + wheel**, or a pinch — and you go straight into it. It carries a note: [[Inside]].",
        spin: "**Ctrl + drag** turns whichever die is under the pointer: the one you are on, or the little one in the middle while it shows. Its sides always come to rest upright.",
        zoom_out: "Zoom *out*, and this die lies under a sheet too.",
        levels: "## Levels
The die a notebook begins with is **level 0**: every step in counts one up, every step out one down. The number stands in a small frame in the corner of each sheet. Press it for the six sheets of this die, for the overview in **2D** and **3D**, and for the levels on the way through that sheet. A die is moved in the overview: its menu — **⋮**, or in 3D the circle over it — shows in pictures where it can go, above another, beneath it, under a sheet, a level in or out.

**3D**: drag to turn, click a sheet or a thread to fly there. The tags of a sheet are written on it there. **C** brings the die the pointer is on into the middle, and the room then turns about it. The circle over a die opens its menu: rename it, move it, delete it.",
        inside: "# Inside
You are on a die that lies under a sheet of the die you came from. Under its own six sheets lie dice too.

[[Dice within dice|Back out]] — or keep going.",
        colophon: "# Colophon
Kubushka is a **quine**. The file you opened holds a Rust program compiled to WebAssembly, the whole source of that program, and your notes. **save** writes all three out again; a copy nobody touched saves as itself, byte for byte.

The source is not hidden away. It is written in small print on the dice under this sheet: six dice under one, one file to a sheet. **Ctrl + wheel** goes in, **Alt + wheel** is the magnifying glass. Or follow:
",
        made: "## How it is made
`./build.sh` compiles the crate to wasm and runs **weave**, a small Rust program that binds wasm, source and notes into one page. No crates, no frameworks: `std`, a canvas, and ink.",
    },
};
