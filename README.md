# Kubushka

**A notebook on a die — and a quine.**

![A sheet of a Kubushka notebook: notes, and links drawn as threads](docs/screenshots/notebook.png)

[Website and live notebook](https://kubushka.github.io/Kubushka/) · [Downloads](https://github.com/Kubushka/Kubushka/releases/latest) · [The manual](docs/MANUAL.md)

## About

Kubushka — a cube, *kub*, that holds cubes the way a matryoshka holds dolls — is
a notebook in **one self-contained HTML file**. Open it in a browser and you are
looking at a sheet of paper: one of the six sides of a die. Click anywhere and
write, draw on it, link notes to each other. Under the middle of every sheet lies
a smaller die with six sheets of its own — out of sight and out of the way until
you zoom into it — and the die you are on lies under a sheet of a larger one. It
goes on in both directions without end.

The file holds three things: the program (Rust, compiled to WebAssembly), the
complete source of that program, and your notes. **Save** writes the file out
again, itself included; an untouched copy saves itself byte for byte. There is
no server, no account, no installation and no dependency — neither a crate nor
a JavaScript library. A notebook can be copied, mailed, synchronised, and opened
by anything that is a browser.

- **Notes where you click**, in Markdown: headings, lists, tasks, tables, code,
  formulas, dates, and numbers that are worked out.
- **Wiki links, backlinks, transclusion** — and every link is also a thread,
  drawn from the word to its note.
- **Ink**: a pen, a marker and a rubber, as heavy as you press; a drawing can be
  named and linked to like a note.
- **Lists that keep themselves**: `{{list: is:todo #urgent}}` shows what the
  filter lets through, always up to date; boards to move cards on, sums and
  counts, cards to review — of one line or many, with pictures, films and
  sound on them —, talks made of notes.
- **Its own history**, a lock with a password, copies for readers, Markdown in
  and out; pictures, films and files kept inside the file.
- **Fourteen languages**, three of them written from the right; light and dark
  paper; a desk with a keyboard or a phone with fingers.
- **Notebooks can carry their own program**: modules and plugins, written in
  the notebook, run in a closed room.

## Screenshots

| | |
|---|---|
| ![The die, turning from one sheet to the next](docs/screenshots/turning.png) | ![Names offered while a link is written](docs/screenshots/suggest.png) |
| *Ctrl + drag turns the die: six sheets, and a smaller die under each* | *Type `[[` and the notes there are to link to are offered* |
| ![Dark paper, in Arabic, written from the right](docs/screenshots/dark.png) | ![The overview of all dice of a notebook](docs/screenshots/map.png) |
| *Dark paper; Arabic, Persian and Hebrew are mirrored* | *The overview: every die that carries something* |
| ![The overview in space: dice, their sheets, and the threads between the notes](docs/screenshots/space.png) | ![A sheet of the overview in space, flown to](docs/screenshots/space-sheet.png) |
| *3D: the whole notebook in a room to turn, links drawn as threads* | *A click flies to a sheet; its links and backlinks stand out* |
| ![The launcher: an overview of notebooks](docs/screenshots/launcher.png) | ![A notebook on a phone](docs/screenshots/phone.png) |
| *The launcher: a library of notebooks, each opened in a tab* | *The same file on a phone, worked by touch* |

## Quick start

You need [Rust](https://rustup.rs) with the WebAssembly target. Nothing else.

    rustup target add wasm32-unknown-unknown
    git clone https://github.com/Kubushka/Kubushka.git
    cd Kubushka
    ./build.sh                    # → kubushka.html

Open `kubushka.html` in a browser. It explains itself, sheet by sheet; `?` opens a
card that says how everything is done — with the mouse, or with fingers —, and a
button the pointer rests on, or a finger is held on, says what it does.

![The card that says how a notebook works](docs/screenshots/help.png)

    ./build.sh --plain            # a notebook that keeps the explanations out of sight
    ./build.sh --notes old.html   # the new program around the notes of an older notebook
    ./build.sh --out my.html      # write somewhere else

Or try it without building anything: the [website](https://kubushka.github.io/Kubushka/)
runs a notebook in the page and lets you download it.

## Mechanics

### Sheets, dice, dice within dice

A sheet always fills the window, is never upside down and does not scroll. Six
sheets make a die; the pips in the corner say which one you are on.

| | |
|---|---|
| **Ctrl + drag**, or two fingers | turn the die, squarely, to a neighbouring sheet |
| **Ctrl + arrow keys** | the same, by keys |
| **Ctrl + wheel**, or a deep pinch on the middle | into the die under the middle of the sheet — it shows on the way, under what is written there — or out, to the die this one lies under |
| The number in a frame beside a sheet's pips | the level of the die: 0 where the notebook began, counting up on the way in and down on the way out. Press it for the six sheets of the die by name, for the overview in 2D and 3D, or to jump to another level on the way through this sheet |
| **I**, **O** (touch: **⋯ → go to → into the die under this sheet / out of this die**) | the same at one press |
| **PageDown**, **PageUp** (touch: **⋯ → go to → the die beneath / above**) | down a column of dice and up: beneath a die lies another, as large as it, with six sheets more — and so on down |
| **Alt + wheel**, or a pinch | a magnifying glass for small print; a phone shows a sheet as large as it is read, and one finger slides to the rest |
| **overview** (`M`) | every die that carries something; click to go there. The button beside **3D** makes a tree of names of it, where dice and sheets are dragged to another place |
| **⋮** behind a die in the overview, or the circle over it in 3D | rename the die, make a new one above it, beneath it or beside it, move it, delete it |
| **3D**, in the corner of the overview | the whole notebook in space: drag to turn it - about the die that was chosen (a sheet of it in hand, or **C**), or the one the drag begins on -, wheel to come closer, click a sheet or a thread to fly there; the tags of a sheet are written on it |

### Notes

Click on empty paper and write. A note is Markdown; while the caret is in it
the markup shows, when you leave it turns into type. Click into a note to change
it — or on the **small pen** beside it, which also works where a click on the
note itself would follow a link or tick a box. Drag a note to move it; throw a
lasso around notes and ink to move, link or extract them together. Notes that
are chosen are copied or cut with **Ctrl + C** and **Ctrl + X**, and put down
with **Ctrl + V** — on another sheet, too; words dragged over from a web page
become a note.

### Links, threads, backlinks, transclusion

    [[Name]]             a link to the note with that heading (followed, it is created)
    [[Name|other words]] the same, saying something else
    #tag                 short for [[tag]]
    ![[Name]]            transclusion: the note itself, live, inside this one
    {{list: #tag}}       every note that carries the tag, as a list that keeps itself

While a link is written, the names it could lead to are **offered under the
caret**: `↑ ↓` choose, `Enter` or `Tab` writes one out. Every link is drawn as a
**thread** from the word to its note; click a thread to travel along it,
**back** returns. Put the caret into a note and the notes that link *to* it are
listed at its corner — below or above it where a narrow screen leaves no room
beside it. Rename a heading and the links to it follow.

**find** (`Ctrl + F`) lists what it finds and marks it on the sheet; `↑ ↓` go
through the results, `Enter` opens the one that is marked. It finds sheets by
their tags, too: `#song`, or several at once, `death song`.

### Ink

Pick **draw** and the pointer is a pen, with the same ink the notes are written
in. Throw a lasso around a drawing and **name** it: now it is a note like any
other, to be linked to and transcluded.

### One file that carries itself

**Save** (`Ctrl + S`) writes the whole notebook: program, source, notes, the
files kept in it and its earlier versions. Chromium browsers write over the file
in place after asking once which file it is; Firefox and Safari hand it over as
a download. What is not saved yet is kept as a draft in the browser. A notebook
that is saved elsewhere while it lies open - on another computer, carried over
by whatever keeps the two folders alike - takes that in by itself, note by note.
The launcher and the Android app can be set to save by themselves, a moment
after the writing stops: then two devices follow each other closely.

    cargo run --release --bin weave -- --unweave kubushka.html dir

takes any notebook apart again: the source tree it was built from, the compiled
program, the notes, and the files kept in it. That is the quine: every notebook
carries what it takes to build the next.

### How it is made

- `src/` is the program: the notebook (`model.rs`), Markdown and layout
  (`mark.rs`), dice and sheets (`geom.rs`), the view, what hands do, and drawing
  (`app.rs`, `act.rs`, `view.rs`), the overview in space (`space.rs`), the
  overview as a tree and what the menu of a die does (`tree.rs`), the lists that
  open one from another, and their signs (`menus.rs`), the card that says how a
  notebook works (`help.rs`), the filters of lists (`query.rs`), and the first
  notebook in fourteen languages (`seed.rs`, `lang/`).
- Everything is painted on one canvas; `web/boot.js` is the thin layer between
  the program and the browser.
- `src/bin/weave.rs` weaves program, source and notes into one page, and takes
  a page apart again.

The [manual](docs/MANUAL.md) has all of it at length: tables, dates, numbers,
templates, cards, lists, talks, tags, styles, pictures and files, modules and
plugins, and every key.

## The launcher

A notebook needs nothing but a browser. For a desk where notebooks are opened
every day there is, beside that, a program of their own in `launcher/`
([Electron](https://www.electronjs.org)): a window without an address bar,
whose first page is an overview of your notebooks. Each notebook opens in a tab
and saves into its file, in place.

    ./build.sh                    # new notebooks begin as kubushka.html
    launcher/kubushka             # start it (finds an installed Electron by itself)
    launcher/install.sh           # Linux: put it among the programs of the desktop
    npx electron launcher         # Windows and macOS, without installing

- **+ new notebook**: with the first notes, empty — or a copy of one of your
  templates.
- **Templates**: mark any notebook with **··· → use as a template**. It then
  stands among the choices of **+ new notebook**, and a new notebook made from
  it is a copy of it as it is at that moment.
- **···** on a notebook: open, rename, duplicate, template, colour, show in the
  folder, delete (to the trash of the computer).
- **Only notebooks**: an `.html` file that is no Kubushka notebook is not shown,
  not opened and never changed by the launcher, though it lie in the folder.
- **update** on a notebook's card: it carries an earlier Kubushka than the
  launcher does. One press puts the launcher's program around its notes — from
  the launcher itself, not from the net — and keeps what the file was before.
  **update all** does it for every such notebook.
- **A later launcher** is told of in a line over the notebooks, once it is
  published: **update** fetches it, checks it, and puts it in the place of the
  one that runs (AppImage, Windows installer; on a Mac it is put into your
  downloads). The launcher asks for this once a day and tells nothing about you
  or your notebooks; **··· → new versions → do not look** turns it off.

![The launcher telling of a later version, with "update" on the notebooks that carry an earlier Kubushka](docs/screenshots/launcher-update.png)

![A new notebook in the launcher, about to be made as a copy of the template "Recipes"](docs/screenshots/launcher-new.png)

Installers — Windows (`.exe`), macOS (`.dmg` or `.zip`), Linux (`.AppImage`) —
are with every [release](https://github.com/Kubushka/Kubushka/releases/latest),
beside `kubushka.html` and the sums to check them by. The AppImage needs no
`libfuse2`: make it executable (`chmod +x`) and start it. To make them yourself:

    cd launcher && npm install && node dist.mjs      # → launcher/dist/

Pushing a tag — `git tag v0.1.0 && git push origin v0.1.0` — lets GitHub build
them all and publish them as a release.

They are not signed, so Windows and macOS warn before they start the program;
the [manual](docs/MANUAL.md#installers) says what that means and how to sign.

### On Android

The same overview and tabs on a phone or a tablet, in `android/`: a small app
(1.5 MB, Android 10 or later) that shows the notebooks with the phone's own
browser and brings nothing else along. At its first start it asks for a folder,
with the chooser of the phone; it reads and writes there and nowhere else, and
a notebook's **save** goes into its file, in place. A notebook in a drive that
is kept the same on other devices (Google Drive, OneDrive …) is opened — or
made — where it lies, through the same chooser, and saved there. What another app
shares — a link, words, pictures, files — can be laid into a notebook: the
overview asks into which, and it lands on a free die of its own.

    ./build.sh && ./android/build.sh                   # → android/out/kubushka-debug.apk
    adb install -r android/out/kubushka-debug.apk

It is built with the tools of the Android SDK alone — no Gradle, no libraries.
The [manual](docs/MANUAL.md#on-android) says what a phone makes differ (a trash
inside the folder, opening a notebook from the files app, downloads, printing)
and how to sign the app to hand it out.

## Languages

English, German, French, Spanish, Portuguese, Italian, Russian, Arabic, Persian,
Hebrew, Hindi, Chinese, Japanese and Korean — the interface, the first notes,
and dates and numbers the way each language writes them. A language is one
file: copy `src/lang/en.rs`, translate it, check it with
`python3 tests/check_lang.py xx`, and add it to `LANGS` in `src/i18n.rs` and to
the sources in `src/bin/weave.rs`.

## Building and testing

    ./build.sh                    # → kubushka.html
    cargo test                    # the unit tests
    node tests/browser.mjs        # the browser suite (needs chromium; CHROME=/path/to/it otherwise)
    python3 tests/check_lang.py de   # one language, looked at in the browser
    node launcher/test.mjs        # the launcher (needs Electron and Xvfb)
    node android/test/core.mjs    # the Android app reads a file as the launcher does (needs a JDK)
    node android/test.mjs         # the Android app (needs the SDK and a running emulator)

The browser suite drives a headless Chromium through some two hundred checks —
writing, links, ink, saving, phones, languages, locks — and takes five to ten
minutes.

| | |
|---|---|
| `src/`, `web/` | the notebook's program and the page it lives in |
| `build.sh`, `src/bin/weave.rs` | the build: compile, then weave |
| `tests/` | the browser suite, the language check, and a notebook with a program of its own to test against |
| `launcher/` | the desktop program, its tests and its installers |
| `android/` | the app for Android, its build and its tests |
| `docs/` | the manual and the screenshots |
| `.github/workflows/release.yml` | a pushed tag like `v0.1.0` builds the notebook and the installers and publishes them as a release |
| branch `gh-pages` | the website |

## Troubleshooting

**The build fails with "can't find crate for `core`" or "`std`".**
The WebAssembly target is missing: `rustup target add wasm32-unknown-unknown`.

**Every save downloads a new file instead of writing over the old one.**
That is Firefox or Safari with a notebook opened from disk: no page may write a
file in place there. Let the download replace the old file — or use a Chromium
browser (the first save asks which file this is, then never again), the
launcher, or a server that takes `PUT`.

**A notebook made with an older build lacks something described here.**
A notebook carries the program it was built with. Put the new program around
its notes: **update** on its card in the launcher, or
`./build.sh --notes old.html --out new.html`.

**The notebook says that modules are waiting.**
It carries a program of its own, and that program came from somewhere else. It
runs only once you give leave: **⋯ → run the modules** — read them first.

**A YouTube film does not play in place ("error 153").**
YouTube plays only for a page that has an origin, and a notebook opened from
disk has none. Serve it — `python3 -m http.server`, then
`http://localhost:8000/kubushka.html` — and it plays in place.

**A draft is gone, or was never kept.**
Drafts live in the browser's storage, per address. A private window keeps
none; a notebook that was moved or renamed is at another address. Save before
moving a notebook, and rename it in the launcher rather than in the folder.

**The password of a locked notebook is forgotten.**
Then the notes are lost. Nobody else keeps the password, and there is no way
round it.

**In the launcher, "+ new notebook" is greyed out.**
It has no notebook to begin from: run `./build.sh` in the folder above
`launcher/`, or name a folder that holds a `kubushka.html` in
`KUBUSHKA_TEMPLATES`. (An installed launcher brings its own.)

**The launcher says "no Electron found".**
Install one — your system's package, or `cd launcher && npm install electron` —
or name it: `ELECTRON=/path/to/electron launcher/kubushka`.

**Windows or macOS refuses to start the installed launcher.**
The installers are not signed. On Windows: **More info → Run anyway**. On a
Mac: right click, **Open** — and for a zip made on Linux first
`xattr -cr Kubushka.app && codesign --force --deep -s - Kubushka.app`.

**The tests do not start.**
The browser suite needs a Chromium (`CHROME=/path/to/chromium node
tests/browser.mjs`); the launcher's tests need Electron and `Xvfb`.

## Licence

Kubushka is under the [MIT licence](LICENSE). A notebook has no dependencies,
but what is built contains the work of others - the Rust standard library in
every notebook, Electron in the launcher's installers:
[THIRD-PARTY-LICENSES.md](THIRD-PARTY-LICENSES.md) says what, and under which
terms. Both files travel in every notebook, with the rest of its source.

What has only been tried in emulation so far — phones, screen readers, Windows
and macOS — and what does not work at all is listed under
[Limits worth knowing](docs/MANUAL.md#limits-worth-knowing).
