# Kubushka: the manual

Everything a notebook does, at length — and how the launcher, the build and the
program itself are made. The short version is the [README](../README.md).

A notebook is one self-contained HTML file. Open `kubushka.html` in a browser and
you are looking at a sheet of paper: one of the six sides of a die. Write anywhere
on it, draw on it, link notes to each other. Under the middle of every sheet lies
a smaller die with six sheets of its own, and the die you are on lies under the
middle of a sheet of a larger one: it goes on in both directions without end.

The file contains the program (Rust, compiled to WebAssembly), the complete
source of that program, and your notes. **Save** writes the file out again,
itself included. An untouched copy saves itself byte for byte.

## Using it

| | |
|---|---|
| Click on paper | write a note there (Markdown) |
| Click into a note, or on the small pen beside it | write in that note |
| On Android: a finger held still on free paper; a tap on a chosen note, or on the pen beside a note | write a new note there; write in that note — in the phone's own text field, laid over the note (see [On a phone or a tablet](#on-a-phone-or-a-tablet)) |
| Drag a note, a picture, a drawing | move it |
| Drag inside the note you are writing in | select words |
| A second click at the same place, in the note you are writing in | selects the word there; a third click, all that the note says |
| Drag on empty paper, or the **lasso** tool | throw a lasso around notes and ink |
| The right mouse button on a note, or a finger resting on it | chooses the note, and shows the row of what can be done with it — **send to** moves it to another sheet |
| **Ctrl + C**, **Ctrl + X**, with notes or words chosen | copy them, or cut them out of their sheet |
| **Ctrl + V**, while no note is written in | puts them down where the pointer is — on this sheet or another |
| Words marked on another page, dragged onto the paper | a note of them, where they are let go |
| **Ctrl + drag**, or two fingers moving together | turn the die: always squarely, about one axis |
| **Ctrl + arrow keys** | turn to the neighbouring sheet |
| **Ctrl + wheel** | zoom straight into the die under the middle of the sheet, or out to the one this die lies under. On the way the die shows, under what is written over it |
| **I**, **O** (under fingers: **⋯ → go to → into the die under this sheet**, **out of this die**) | the same at one press: into the die under this sheet, and out of it again |
| **PageDown**, **PageUp** (or **Ctrl + Shift + ↓ ↑**; under fingers: **⋯ → go to → the die beneath**, **the die above**) | down the column of dice: to the die *beneath* this one - as large as it, with six sheets of its own; it comes to be when it is gone to - and up again. See [Dice beneath dice](#dice-beneath-dice) |
| The number in a small frame beside the pips, in the corner of a sheet | the *level* of the die: a click or a tap lists the six sheets of this die by their pips and their names, **2D** and **3D** - the overview, lying flat or in space -, and under them the levels on the way through this sheet, where there are others. One press goes there. See [Levels](#levels) |
| **Alt + wheel** | a magnifying glass for small print: it looks at the sheet, however close, and never ends up on the die under it |
| A pinch | closer than the whole sheet it is the magnifying glass: what lies between the fingers stays between them, and the view stays close when they lift. When it has brought the middle of the sheet so close that the die there — it comes into sight under the fingers, wherever in the window that middle is — is half as large as the window and all there, lifting the fingers goes into that die (one after the other will do); pinched together on a whole sheet, out to the die this one lies under |
| One finger on glass | slides the view under the magnifying glass — also upwards, until the foot of the sheet is clear of the buttons. It slides wherever it sets off: over paper, over a note, over a note that is chosen or being written in. Rest the finger first, and it does what the pointer does: takes hold of the note it rests on, carries what is chosen, chooses words in the note being written in, or throws a lasso. (On Android the note being written in lies in the phone's own text field: the words there are the phone's to choose, and a finger that sets off on the field slides the view.) Of two fingers that have brought a sheet closer, the one that stays goes on sliding |
| **home**, in a narrow window | the whole sheet, small — a narrow window shows a sheet as large as it is read, a part at a time. A tap on the whole sheet brings that place close again and does no more; **home** once more goes to where reading begins |
| Let go of Ctrl / lift the fingers | the die comes to rest: a sheet fills the window |
| **draw** tool | ink; a pen draws as heavily as you press |
| Pull at the small corner of a picture, film or page | size it |
| Click the pips in the corner of a sheet | give the sheet a title - and, in the field beneath, tags (`#` goes there at once; **Tab** goes from one field to the other) |
| **overview** | every die that carries something, and of it the sheets that do; click to go there. The wheel - or one finger, wherever it goes down - slides it |
| The button with lines set in under each other, beside **3D** in the overview | the overview as a tree of names, and pictures again: see [The overview as a tree](#the-overview-as-a-tree) |
| **⋮** behind the name of a die, in the overview | what can be done with the die: name it, make a new one near it, move it - both chosen from pictures -, delete it. See [The menu of a die](#the-menu-of-a-die) |
| **3D**, in the corner of the overview | the same in space, with the threads between the notes: see [The overview in space](#the-overview-in-space) |
| **Ctrl + F** (or `/`) | the search panel: it lists what it finds - notes, and sheets by their tags (`#song`, `death song`) -, and marks it on the sheet in front. **↑ ↓** go through the list — the notes found, and the new note offered after them —, round and round; the one in full ink is where **Enter** goes: before the arrows are used, the note of exactly that name, or else the first |
| **today** | opens the daily note |
| **?** (under fingers: **⋯ → help**) | a card that says how the notebook works; see [Asking the notebook](#asking-the-notebook) |
| The pointer resting on a button, a finger held on it | says what the button does |
| **Ctrl + Z** / **Ctrl + Shift + Z** | undo, redo (under fingers: the two arrows among the buttons) |
| **Ctrl + S** | save the notebook (the whole file), over itself where the browser allows |

A sheet always fills the window, is never upside down and does not scroll. A
note too long for its sheet — a list easily is — shows in a thin frame that
ends above the buttons, with a bar at its side: turn the wheel over it, or pull
the bar's handle. While you write in it, it follows the caret. A note whose
lines would run into the writing of a note further down ends above that one in
the same way. Only writing does that: the bare paper beside a note's lines is
in the way of nothing.

**Taking notes along.** Choose a note — the right mouse button on it, a
finger resting on it, or a lasso around several — and **Ctrl + C** copies it,
**Ctrl + X** cuts it out of its sheet; **copy** and **cut** stand in the row of
things to do with what is chosen. Turn to another sheet, go into another die,
and **Ctrl + V** puts it down where the pointer is: as wide and as large as it
was, several notes lying to each other as they lay. **paste**, under **⋯ → add**,
does the same for hands that have no keys, on a free place of the sheet in
view. A note that was cut is the same note where it is put down: what refers
to it — `((b12))` — still does. A note that was copied is put down as a new
one, as often as wanted. What goes to the clipboard of the device is the
words, so they can be pasted into anything else as well (on Android the words
of the note being written in are cut, copied and pasted with the phone's own
handles and menu, as in any field of the phone); and words that come
from anything else — copied there and pasted here, or marked on a web page
and dragged onto the paper — are a note of their own where they are put. Put
down over a note, they lie below it and not across it. Words chosen out of a
note are taken along as words. Ink is not taken along: it stays where it is.

**Sending notes to another sheet.** **send to**, in the same row, asks for a
sheet and moves there what is chosen, while the view stays where it is. Before
anything is typed it offers the sheet a level in and the one a level out, the
other sheets of this die, and those one has been on of late. Typed words find a
sheet by its title, its tags, the name of its die, the names of the notes on
it, its number and its level — `songs`, `#trip`, `sheet 3`, `level 1`, and
several of them together: `level 1 songs`. A number alone is a sheet or a level
of that number. **↑ ↓** and **Enter**, a click or a tap choose the sheet. What
was sent lies there at the same place, or at the nearest that is free, as wide
and as large as it was; it is the same note, and every link to it still leads
to it. Ink that is chosen goes along, and so does an arrow between two notes
that go; an arrow to a note that stays behind is gone. **Ctrl + Z** brings
everything back.

In a narrow window the things to do with what is chosen stand in as many rows
as it takes.

**Esc** does what is nearest, and no more: it sends away the names offered for
a link, or leaves the note that is being written in, or closes a list or the
map. Only an Esc with nothing of that to do takes back the choice of notes and
puts away the pages laid open on the paper — so a film goes on playing while
the note beside it is left.

**The pen beside a note.** A click into a note does not always write: on a link
it follows the link, on a box it ticks the box, on a film it plays. So every
note has a small pen, faint until the pointer is on it, at a corner that is
free: below, where the last line ends (in languages written from the right: on
the left) — or, if another note, the edge of the sheet
or the buttons at the foot of the window are in the way there, at the next
corner that is not taken. A click or a tap on
it puts the caret at the end of the note (on Android, in the phone's own text
field, and the view comes to the note as when a chosen note is tapped). The pens are there while a click
would write: not with the drawing pen or the lasso in hand, not in a talk, not
in a copy for readers, and not beside the note that is being written in or
beside notes shown too small to read.

### Asking the notebook

**?** — on a phone **⋯ → help** — lays a card over the sheet that says how a
notebook works, in three parts: the idea (a sheet, a die, the die under a
sheet, the die beneath a die, the number in the corner), getting about, and
writing. It speaks of the mouse and the keys where there are some, of fingers
where the hand is a finger, and on Android of what Android does. A line on a
tinted ground can be pressed: it does what it speaks of. A wide window shows
the three parts side by side, a phone one at a time. **?** again, **×**, **Esc**
or a press beside the card puts it away. The card belongs to the program, so
every notebook has it, whatever is written in it; where the notebook holds the
notes it began with, **more, in the first notes** leads to them, also when they
have been put out of sight. A copy for readers says nothing of writing, for it
is not written in.

And every button whose name does not say it all tells what it does: rest the
pointer on it, or hold a finger on it. The finger does nothing when it is
lifted then; a tap does.

### Levels

A notebook goes inward and outward without end, so its dice are counted. The
die a notebook begins with is **level 0**. The dice under the middle of its
sheets are level 1, the dice under theirs level 2, and so on in; the die the
first one lies in is level −1, the one around that −2, and so on out. Dice of
one column are on one level: they are as large as each other.

The level of a die stands on each of its sheets, in a small frame beside the
pips in the corner (and in the overview before the name of each die). On the
sheet in front the frame is a button. A click or a tap on it lists the six
sheets of this die - each by its pips, and by its title or by what it begins
with - and the two overviews, **2D** and **3D**; and under these, where there
is more than one, the levels on the way through this sheet: outwards the dice
this one lies in, inwards the die under this sheet, the die under the sheet of
that one that faces you, and so on - each with its number and with the name of
its die, or with what its sheet begins with. A click on one goes there. Dice
with nothing on them at either end of the way are not listed: a level begins to
count when something is written on it. The list leads somewhere, and changes
nothing.

A die is moved to another level in the overview, flat or in space, by
[its menu](#the-menu-of-a-die): **move**, and there the picture with the next
level in, or the one with the next level out. It goes there with everything
that lies in it:

- *a level out*, it leaves the die it lay in and comes to lie beneath that
  die, as large as it;
- *a level in*, it goes into the die it lies beneath, under the first sheet of
  that die that is free. Where it lies beneath none, an empty die comes to be in
  its place and it goes into that one.

Where a die already lies at the place it would take, it comes to lie beneath
that one - so nothing is lost by a move, and **Ctrl + Z** takes it back. The
other dice stay on their levels; what lies in the moved die goes with it.

A notebook from before there were levels counts from its first die.

### Dice beneath dice

Under the middle of every sheet lies a smaller die: that is how a notebook
goes inward. It also goes *down*. Beneath any die that carries something lies
another die, as large as it, with six sheets of its own - and beneath that one
another: a column of dice, for more sheets on the same level.

**PageDown** (or **Ctrl + Shift + ↓**) goes to the die beneath the one in
view; the first time, that die comes to be. **PageUp** (**Ctrl + Shift + ↑**)
goes up again. Under fingers both stand under **⋯ → go to**: **the die beneath**, **the
die above**. Beneath a die that has nothing on it there is nothing yet, so a
column ends with at most one empty die - which is not kept when the notebook
is saved.

While a die of a column is in view, the column shows at the edge of the
window: a small square for each of its dice, the one in view in full ink. A
click or a tap on a square goes to that die.

A column goes straight down under the paper: each of its dice lies exactly
beneath the one above. So a column takes no room on the sheet it lies under,
however long it is - in the middle of that sheet there is one die to be seen,
as under every sheet, and going down or up the one die slides out of the
window and the other in. Zoom out of any die of a column (**Ctrl + wheel**)
and you are on that sheet; zoom in again and you are on the die you came out
of - in a notebook that has just been opened, on the topmost. Each die of a
column is turned by itself, and each has its own smaller dice under its
sheets - which may have columns of their own.

A column may be as long as it likes. Of a long one the edge of the window
shows the fifteen squares around the die in view, and the overview in space
steps back until the whole column is in the window.

Everything that goes through the notebook goes down its columns: the overview
names the dice of a column one after the other, the overview in space hangs
them beneath each other on a dotted line, a talk shows their sheets in turn,
and a die that is exported takes the columns in its wells along. A notebook
with columns that is merged by a Kubushka from before there were columns
loses their order: merge with the newer one.

### The overview as a tree

The button with lines set in under each other, beside **3D** in the corner of
the overview, makes a list of names of it, as a file manager shows folders:
each die in bold, with its level; under it its sheets, by their titles or by
what they begin with; and under a sheet the dice that lie there. The dice of a
column stand one after the other. The button brings the pictures back.

| | |
|---|---|
| Click or tap on a row | go to that sheet; to a die: to its first sheet with something on it |
| The small triangle before a die | folds away what is in it, and unfolds it |
| The small picture at the end of the row of a sheet | shows that sheet beneath its name, or no longer |
| **⋮** | the menu of the die or the sheet: see below |
| **≡**, dragged - with a mouse, the whole row | carries the die or the sheet elsewhere |

**Carrying.** A line or a frame shows where what is carried would go; where
nothing shows it cannot go, and stays where it was. A *die* let go of on a sheet
lies under that sheet - at the foot of the column, if dice lie there already.
On another die it goes above that one (the upper edge of the row), beneath it
(the lower edge), or into it (the middle: under its first sheet with no die).
What lies in a die goes with it, and a die does not go into itself. A *sheet*
let go of on another changes places with it, titles, tags and the dice
under them included; on a die, it goes to the first empty sheet of that die. At the head and the foot of
the window the list winds on under the hand. **Esc** puts back what is
carried, and **Ctrl + Z** takes back what was done.

### The menu of a die

**⋮** stands behind every die of the overview, among the pictures as in the
tree; in the overview in space it is the small circle over the die. It has:

- **rename**: a name for the die, in a field;
- **new die**: opens the places where one can come to be, in pictures - the new
  die dark, the others light. *Above* and *beneath* this die, in its column; and
  the sheets as the sides of a die, by their pips: first the six of this die -
  the new one lies in it, as a folder in a folder -, and under them the six of
  the die this one lies in, where the frame marks the sheet it lies on: there
  the new one lies beside it. A small die on a sheet says that one lies there
  already; a new one comes to lie beneath that. It is asked for its name
  first, for that is all there is of it at the beginning: without one, none comes to be;
- **move**: the places this die can go to, in pictures: *above* or *beneath* its
  neighbour in the column; a level in, into a die, or a level out, out of the one
  it lies in (see [Levels](#levels)); or to another sheet of the die it lies in;
- **delete**: the die, with all that is in it. If there is something, the row
  asks once more and says how many notes and lines go. The last die with something on it cannot
  be deleted.

The arrow at the head of the pictures leads back to the menu. A finger that
rests on a sheet there is told which it is, and does nothing when it is lifted.
Links go on leading to the notes they led to,
and **Ctrl + Z** takes back every step. A sheet has a menu in the tree as well:
its title and tags, and a new die under it. A copy for readers offers neither menus nor handles.

### The overview in space

**3D**, in the corner of the overview, hangs the notebook in a room. Every die
that carries something is there with its six sheets around it, like the sides
of a box taken apart, each sheet a picture of itself; the die that lies on a
sheet hangs beyond that sheet, smaller, on a dotted line. Of a die only its
sheets are drawn, and a die with nothing on it is not there at all - no empty
cubes stand in the room. Where such a die holds a single die that carries
something, that one stands in its place, as large as it would be: the dice of
nothing that come to be around a notebook when it is left outward make the
room no larger and what is in it no smaller. Where it holds several, the
dotted lines simply meet. What connects the
notes is drawn through the room from note to note: a link as a thread with an
arrow where it arrives, a transclusion as a dashed one. The tags of a sheet
are written on it, after its pips: as large as reads well from where the
camera is, and not at all on a sheet that is too far away or seen from its
edge. The title of a sheet stands before them.

**A name for a die, and another place.** Over every die of the room is a small
circle. A click on it - or a tap - opens [the menu of the die](#the-menu-of-a-die).
Dragged, it carries the die: let go of on a sheet, the die lies under that
sheet; on the circle or the name of another die, it lies beneath that one.
**rename** in the menu opens a field for the name; **Enter**, or a press
beside the field, keeps what was typed, and **Esc** does not. The circle of a
die that was given a name is filled. Without one a die is called, as ever,
after the first note on it with a heading; with nothing in the field it is
called so again. The name stands over the die in the room, at its head in the
overview that lies flat, and the search panel finds the die by it (⬡).

A die on a sheet is three tenths the size of the die of that sheet, so one
that lies five dice deep is a speck when the whole room is in the window. The
wheel upon the speck comes close to it, however small it is.

| | |
|---|---|
| Drag, or one finger | turns the room - all the way round, as often as you like, and up as far as straight above. It turns about a die, and that die stays where it is in the window: the die that was chosen, or else the one the drag begins on |
| Wheel, or a pinch | closer and further away; what the pointer is on stays under it - a sheet, or a die that is still too small to show its sheets |
| **Shift + drag**, the middle button, or two fingers | moves the room |
| Click on a sheet | the camera flies there: the sheet stands in the window, square and upright, and is *in hand* |
| Click on it again, **Enter**, or its name | opens it in the notebook |
| Click on a thread | flies along it to the sheet it leads to - and, from there, back to where it is written |
| Click on the name of a die | the whole die, in the middle of the window; it is the die that is chosen |
| Click on the circle over a die | the menu of the die: its name, a new die beside it, another place, away with it |
| Drag the circle over a die | carries the die onto a sheet, or beneath another die |
| **C**, or the button with the die | the same for the die that is shown: the one the pointer is on, or the one of the sheet in hand, or the one nearest the middle of the window |
| **Tab**, **Shift + Tab** | from sheet to sheet |
| Arrow keys, **+**, **-** | turn - about the die that is chosen -, closer, further |
| **Home**, or the button with the four corners | the whole room; no die is chosen any more |
| **Esc**, or **2D** | back to the overview that lies flat |

**What the room turns about.** A die is *chosen* when a sheet of it is taken
in hand, when its name is clicked, or with **C** or the button with the die.
While its middle is in the window the room turns about it, wherever the drag
begins, and a small point marks that middle while it turns: so a die deep
inside another can be looked at from all sides without swinging out of the
window. With no die chosen - in the whole room, or after a click on nothing -
a drag turns the room about the die it begins on, and one that begins beside
every die turns it about what the camera looks at.

The sheet in hand has a heavy edge. Its threads stand out: dark where they
leave it, rust-red where they arrive - those are its backlinks -, and the rest
fade. Beside it stand, by name, the notes it links to (`[[Name]]`), the ones
it shows (`![[Name]]`), and after *linked from* the notes that link to it;
each of these flies there. A thread that passes behind a sheet is drawn faint.
The square with a thread on it, beside **2D**, takes the threads out of sight
here as on the sheets, and brings them back (on a phone: **⋯ → view**).
Nothing is written in the room: it is for seeing where things are, and for
going there.

### On a phone or a tablet

The same file opens in the browser of a phone (Android: Chrome, or another
browser built on it; put the file on the phone and open it from the file
manager, or open it from a web server). Where the hand is a finger — the
browser says so — the page changes its manners:

- The tools stand in one row, and are signs: the pencil - behind it **write**,
  **draw** and **lasso** -, back, find, home (the ring with the cross), the
  overview (the die), undo and redo, save - with a point while there is
  something to save -, and **⋯**. A finger that rests on a sign is told its
  name and what it does, and does nothing when it is lifted; so with the rows
  of the lists. A window with room for all of them
  in words - a tablet on its side - has them in words.
- Everything else is under **⋯**, in groups that open one from another: **go
  to**, **add**, **view**, **file**, **plugins** (where the notebook has any), the languages;
  **present**, **review** and **help** stand there by themselves. The head of a group leads back, a
  tap beside the list puts it away and does no more. The threads and the full screen
  are under **⋯ → view** there, so that nothing lies over the paper.
- A sheet fills the screen, with letters as large as they are read, and the
  screen shows a part of it: the corner where reading begins, when a notebook
  is opened or a sheet is gone to; the note itself, when a link or the search
  leads to one. One finger slides to the rest. A pinch brings it closer or
  takes it further away, and the view stays where the fingers leave it; two
  fingers moving together turn the die, three slide as well.
- **overview**: one finger slides it, and it glides on a little when it is let go
  of on the way. Only a tap on a sheet opens that sheet; a tap beside the sheets
  does nothing. **overview** once more leads back to the sheet you came from.
- **home** shows the whole sheet, small: an overview. A tap there — on a
  note, on its pen or on free paper — brings that place close again and does
  nothing else; **home** once more goes back to where reading begins.
- A tap writes, as a click does: into the note it meets, or a new note on
  free paper, which ends where the screen does and has the letters of the
  notebook. A note is moved by resting a finger on it
  until it is taken hold of (it is then chosen, with all that can be done to a
  chosen note — also **delete**), or by the grip at its side while it is
  written in. On Android it goes otherwise; see the next point.
- On Android — in the app, or in a browser on an Android phone or tablet — a
  note is written in in the phone's own text field, laid over the note in its
  place: as wide as the note, in its letters, at its size. There the phone's
  own handles choose words, its magnifier shows where they are, its menu cuts,
  copies, pastes and chooses all, and its keyboard does what it does in any
  field of the phone. The price: while the note is written in, its words stand
  there plainly — a heading is not larger, the signs of Markdown are not
  faint, a picture or a formula is its source; the note looks as it should
  again once it is left. A tap writes nothing: a finger held still on free
  paper and lifted where it rested begins a new note there; a finger resting
  on a note chooses it, as anywhere, and a tap on the chosen note — or on the
  pen beside a note — writes in it, with the caret where the finger was (at
  the end, from the pen). A tap on a note that is not chosen does what it does
  otherwise — follows a link, ticks a box, plays a film — and writes nothing;
  a finger that rests and then moves carries the note. As the field opens, the
  view glides to the note: close enough for its letters to be read (as large
  as notes are read, a little more), with the whole width of the note in the
  screen where that leaves them readable, and the line under the finger above
  where the keyboard comes up. A note that can be read where it is stays
  where it is; one that is wider than the screen begins at its edge, and a
  finger slides to the rest. A finger that sets off on the field slides the
  view, two pinch; a tap beside the field leaves the note, the keyboard goes
  down, and the view stays where it is. Where a sheet is not seen face on, or
  a note is so small that its letters would be under seven points, the note
  is written in as on any other phone. Other phones and tablets, an iPhone
  among them, keep the notebook's own way.
- The keyboard on the screen covers the foot of the window and leaves the
  window as large as it was — a sheet has the shape of the window, and is not to
  change it with every word. The tools are put away for as long as the keyboard
  is there: they would take most of what it leaves. The view is raised just far
  enough for the line being written to show above the keyboard, and comes down
  again, with the tools, when the keyboard goes - the way back of the phone
  puts it away, or the keyboard's own key for that.
- The notes that link to the one in hand (*linked from*, *mentioned in*) are
  listed beside it where there is room - and where a narrow screen, or a wide
  note, leaves none, below it or above it, wherever more paper is free, and only
  as many as fit there. Never upon it: what is being written is to be seen.
- A browser on a phone lets no page write a file where it lies: **save** hands
  the notebook over as a download, a new file each time (`kubushka.html`,
  `kubushka (1).html`, …) — the newest is the notebook. Opened from a server that
  takes it back (WebDAV), it is saved in place as anywhere. In between, the
  draft keeps what was written.
- **share**, under **⋯ → file**, is there wherever the browser can hand a file to
  another app, which on a phone it mostly can: the notebook goes, whole and as
  it is now, to the file manager, a folder in the cloud, a letter — where it
  is to lie is chosen there, and no download is left behind. That counts as
  saved, as a download does; called off in the other app's list, nothing is
  saved.
- A notebook written in the wide window of a desk is not cut off at the edge
  of a narrow screen: see *A sheet in another window*.

### A sheet in another window

A sheet has the shape of the window, and its paper keeps its measure: a wide
window shows more of it to the left and right, a tall one above and below. So
what is written at the edge of a wide window would lie beyond the edge of a
narrow one. It does not: where a notebook holds anything the window's own
sheet would not — a note, from where it begins to where its writing ends, or
a line of ink — every sheet is as much larger as it takes, and is shown
whole. The writing is smaller for it, by as much as the window is too narrow
(a pinch, or **Alt + wheel**, brings it close, and one finger or the wheel
slides it). Turn a phone on its side and a notebook from a desk is as it was
written.

**The die under the middle of a sheet.** Every sheet has one, and it is not in
the way of anything: it does not show while the view rests on a sheet, notes
and ink lie across the middle as they lie anywhere, a click there writes on
the sheet, and the magnifying glass — **Alt + wheel**, or two fingers — looks
at the sheet however close it comes. The die shows on the way into it and out
of it: with **Ctrl + wheel**, under two fingers that bring the middle very
close, and in a flight from one die to another (a link, the map, the way
back). It lies *under* the sheet then: what is written across the middle
stays on top of it, and gives way only as the die comes to fill the window.
Once the view has come to rest on a die, the dice under its sheets are out
of sight again, and of the die around it there is only its paper. The map
(**M**) is where every die that carries something is seen at once.

**A narrow window adds no paper of its own.** The square in the middle of a
sheet — as tall as the sheet of a wide window, as wide as that of a tall one
— is paper in every window. A window whose shorter side is under 560 points
(a phone, upright or on its side) has a sheet of this square and no more,
made wider or taller only by what is written beyond it. It does not show that
sheet whole — that would be small print, with the rest of the window bare —
but as large as it is read, so that it fills the window: the rest of the
sheet is slid to, and **home** shows all of it (around it the window then has
room left over, and a tap there writes nothing). So what a phone writes lies
on paper that every desk has: no desk's sheets grow for it, and no writing
there gets smaller because a phone wrote a note at the foot of a tall window.

**How large a note is written.** A new note is as large as it looks: with
letters of seventeen points where it is written, so that closer in it is
smaller on the paper. On a whole sheet that would depend on how large the
window happens to be, which is no measure for writing. So where the notes of
a notebook are clearly larger or smaller than that — by more than a third,
up to twice — a new note on a whole sheet is as large as they usually are
(the middle one of all their sizes); a notebook carried from one desk to
another, or to a tablet, goes on in the letters it has. On a phone, where a
sheet is shown as it is read, a new note has the letters of the notebook. A
note that came out
larger or smaller than was meant: choose it — the lasso, or a finger resting
on it — and **bigger** or **smaller** sets it right.

How much room is needed is worked out when the notebook is opened, when the
window changes its size, and when notes come in from elsewhere (a merge, a
step back): sheets do not change their size in the middle of writing. Nothing
of this is stored — the notes lie where they were put, and a wider window
shows them as before.

### Saving

A browser does not tell a page where its file lies, and lets no page write to
disk unasked. So the notebook saves itself over itself in the ways open to it:

- **Chrome, Edge and other Chromium browsers**: the first save asks which file
  this is — pick the notebook itself. From then on every save writes over it
  without a question. The browser remembers the file for the next sitting too,
  and asks once whether the page may still write to it.
- **Served by something that takes `PUT`** (WebDAV, and many small file
  servers): the notebook is sent back to the address it came from — in any
  browser, without a question.
- **Firefox and Safari, opened from disk**: there is no way for a page to write
  a file in place. Saving hands the file to the browser as a download under its
  own name; let it replace the old one.

Nothing is written over what somebody else has saved there meanwhile — from
another computer that shares the folder, from another window. What lies there
is read first (a server is asked with `If-Match`). If it is this notebook in
another state, it is merged in, note by note, the way **merge a copy** does it,
and the two together are what is written; the notice says how many notes came
in. If it is something else altogether, the notebook says so and asks where to
save.

**While it lies open**, the notebook does not wait for a save to find that
out. It looks at its file by itself — every few seconds where the file is close
by, four times a minute on a server far away, and at once when the launcher or
the app says the file was written — and what somebody else has saved there is
taken in the same way, unasked; the notice says *saved elsewhere*, and how many
notes came of it. What that leaves depends on what was unsaved here:

- *Nothing was:* the notebook then is what the file is, and nothing is to be
  saved. What was deleted there is gone here, what was changed there is
  changed; nothing is kept twice.
- *Something was:* both are kept, as at saving — a note changed in both
  places twice, one of them marked `#conflict` — and it stays to be saved. The
  draft is written anew, as one of the file as it now is.

Nothing changes under the hands: while a note is being written, a line drawn,
an earlier version looked at or a talk given, what came in waits until that is
done. A file that is half there — it is being written, or carried over — is
waited for, and one that is no notebook is left alone, as at saving. A file
that comes under another lock or with another program, with nothing unsaved
here, is opened anew, as the file it now is. One step of **Ctrl + Z** takes
back what was taken in.

It does not matter what carries the file: a program that keeps two folders
alike, a drive, a server, a copy by hand. Whatever puts a later notebook where
the earlier one lay will do, written over the file or beside it and renamed.
Two things it cannot do. It cannot see what has not arrived: how soon a saving
on one computer is a file on the other is the carrier's business. And only
what is saved travels: the other computer sees a change once it is saved here
— when you say so, or by itself (below).
(A page opened from disk can look at its file only where the browser lets it
hold on to one — Chromium, after the first save of a sitting; in Firefox and
Safari, opened from disk, it is found out at saving, as before.)

**Saved by itself.** A page cannot write its file unasked, but the launcher
and the app can, and both can be set to (**⋯ → saving: by itself**; it is off
until you turn it on). A notebook that lies open in them is then saved

- two seconds after the writing stops — the note need not be left for that;
- now and then while the writing goes on and on without a pause;
- and when the notebook is put aside: another tab, another app, the overview.

Nothing is asked and nothing is said; the dot on the tab goes out. Closing a
notebook asks nothing either — it is saved. It is never written over what
somebody else saved meanwhile: that is taken in first, as above, and then all
of it is saved (while a note is being written, both wait until the note is
left). Not in the middle of a stroke, an earlier version or a talk. What
cannot be written is said once, and tried again, less and less often. With
this set on two devices that share a folder, what is written on one is on the
other as soon as the carrier has brought it.

Only what was written, drawn or taken away is saved this way; a sheet that was
merely turned to waits for the next save. And only where the notebook can be
written without a question — whoever holds it says so (`__kubushkaAuto`, the
quiet to wait for, in thousandths of a second): never as a download, never
with a window that asks where to.

What is not saved yet is not lost with the window: a draft is kept in the
browser's storage, with the files put in since the last save, and the notebook
opens from it the next time. If the file was saved elsewhere before that next
time, the draft is not dropped: the file is opened as it is now, and the draft
is taken in, note by note. The draft carries the state it was written on for
that, so it does not matter how often the file was saved since. (A draft
written by an earlier Kubushka does not: it is taken in as long as the file
still keeps that state among its earlier versions.)

### Earlier versions, copies, parts

The button **⋯** holds what is done less often, in groups: **go to**, **add**,
**view**, **file**, and **plugins**, where the notebook has any. A wide window
shows them all at once, side by side; a narrow one lists the groups, and each
opens its own list, whose head leads back.

- **history** (**Y**): every save keeps what the file held until then, packed
  small, inside the file. The versions are listed by the time they were saved;
  a click shows one. It is only looked at — nothing is saved meanwhile — until
  **restore** makes it the notebook again, or **×** returns to the present.
  Restoring loses nothing: it is a change like any other, **Ctrl + Z** takes
  it back, and what was not saved yet comes back with it. A notebook that was
  saved before it kept versions lists its first state as "as it first was".
  Twenty-four versions are kept at most; of the older ones, those go first
  that share a day with a later one. A notebook that is saved by itself (see
  *Saving*) is saved every few moments, and does not keep a version of each:
  of states less than five minutes apart only the latest stays, and the one
  such a run began with.
  While a version is looked at, the others are at hand as a **film**: **‹** and
  **›** go one version back and on, **▶** shows them one after another, and
  under the buttons stands a mark for each — a click or a tap on one shows it,
  and so does a pointer or a finger drawn along them. The view stays where it
  is, so that a sheet is seen as it was then, and then; **restore** takes back
  the one that shows.
- **roll the die** (**X**) lands on some note, wherever in the notebook it
  lies — not on one it has just been to. `{{roll: filter}}` on a line of its
  own is a button for one of the things a filter finds, and `sort:random` in a
  list puts it in another order every day.
- **hide how it works** puts the notebook's account of itself out of sight:
  the notes a fresh notebook begins with (as long as they are word for word
  what they were, in this version or the one before), the sheets of its
  source, also as an earlier version laid them, every note tagged `#workings` and
  everything on a sheet tagged `workings`. Nothing is taken out of the file:
  it is kept, sheet by sheet, where it belongs, and what it holds of program
  and of styles goes on working. A die that holds nothing else - the dice of
  the source, a die whose sheets are all tagged `workings`, and every die
  within such a one - goes out of sight with it: its well is closed. Nothing
  is drawn in it, there is no way in, and what is
  taken in from elsewhere is not laid there; whoever stands in such a die when
  it goes is brought out to the sheet it lies in. The paper over it is paper
  like the rest of the sheet: what is written there lies on the sheet, and
  stays on it when the die under it comes back. (A die you have written on yourself
  is yours, and stays open with whatever holds it. The sheets of the first die
  stay as well: they are the notebook.) **show how it works** brings it back; so does
  **more, in the first notes** on the card of **?**; and either is a change that
  **Ctrl + Z** takes back. `./build.sh --plain` builds a notebook that begins
  this way: an empty one, with the explanations a button away.
- **merge a copy**: choose another copy of this notebook — the one from the
  other computer — and it is taken in note by note. The latest version both
  copies have kept tells what was changed where: a note changed in one copy
  only is taken as it was changed, a note deleted in one copy only goes, new
  notes are added. A note changed in both is kept twice, the other copy's
  beside this one's and tagged `#conflict` (`{{list: #conflict}}` finds them).
  The notice says how many notes were added (+), changed (~), taken away (−)
  and kept twice (⚠); **Ctrl + Z** takes the whole merge back. Two copies
  that share no version are merged too, but then nothing is deleted and
  whatever differs is kept twice.
- **lock**: asks for a password, twice. From then on the file is written in
  cipher: the notes, their earlier versions and the files they carry are one
  sealed piece (AES-GCM, under a key made from the password with PBKDF2 and
  SHA-256, 600,000 rounds), and the page asks for the password before it shows
  anything. The draft in the browser is sealed too, a die exported from a
  locked notebook is locked like it, and a locked copy can be merged — it is
  opened with the password in use, or one that is asked for. An empty
  password, twice, takes the lock off; the next save writes in the clear
  again. The program and its source are not sealed: they are no secret.
- **take in Markdown**: choose files of Markdown (`.md`, `.markdown`, `.txt`),
  the pictures and other files they show, or a folder of all that packed as a
  `.zip`. Each file becomes a note named after it, twelve to a die, on a new
  die in the nearest free well — and **Ctrl + Z** takes them out again. What
  other notebooks write differently is read as it is meant: `![[picture.png]]`
  shows the file that came along, a link to another of the files
  (`[the list](Packing%20list.md)`) becomes a link to its note, and what stands
  between `---` at the top of a file becomes tags (its `tags:`) and a block of
  `yaml` at the foot.
- **export as Markdown**: the notes of the die in view and of the dice inside
  it, a file each, named after their headings, packed into one `.zip` with the
  files they show. Drawings stay behind.
- **copy for readers**: like *export this die*, but the notebook that is
  written can only be read: turned, zoomed, searched, presented, printed —
  not written in, drawn on or saved.
- **export this die**: the die in view and everything inside it, as a notebook
  of its own — a file named after the sheet in front, without the history.
- **print the talk** (**Ctrl + P**): see *Talks*.
- **dark paper** / **light paper**: see *Dark paper*.
- **record**: see *Pictures, films, files*.

### Keys

While no note is being written in (**Esc** leaves one), every button of the
tool bar has a key, shown beside its name:

    W write    D draw     L lasso    (also 1 2 3)
    B back     F find     T today    H straighten the sheet
    M overview A attach   G language ? how a notebook works
      (in it: 3D, see above)
    P present  R review   Y history  ⋯ what is done less often
    I into the die under the sheet    O out of it again
    #  the tags of the sheet in front

**Alt + W / D / L** change the tool even in the middle of writing. On keyboards
that write other letters (Arabic, Persian, Hebrew, Russian, …) the same keys
work: the key counts, not the letter.

### What a note understands

    # Heading            **bold** *italic* ~~struck~~ ==marked== `code`
    - list, - [ ] task   > quotation      ``` fenced code ```
    [[Name]]             a link to the note with that heading (followed, it is created)
    [[Name|other words]] the same, reading differently
    #tag                 short for [[tag]]
    ((b7))               a link to one block
    [[@k3f9m2q8xw4t/Name]]   a link into another notebook of the folder (see below)
    ![[Name]]            transclusion: the note itself, live
    ![caption](address)  a picture, a film, a sound, a PDF or a web page
    ![caption|300](address)   … shown so wide; `|300x200` so wide and so high
    <iframe src="…">     the embed code film sites hand out works as it is
    ```html … ```        a block of HTML, shown alive in a frame of its own
    {{list: filter}}     a list of everything the filter lets through
    | a | b |            a row of a table (see *Tables*)
    question :: answer   a card to learn by heart (see *Cards*)
    @2027-03-01          the day something is due (see *Dates*)
    $a^2 + b^2 = c^2$    a formula

What is written `==so==` is marked as a marker marks: in yellow that the paper
shows through, laid under the words, thinner on dark paper.

Every link is also a thread, drawn from the word to its note. If the note is on
another sheet, a short thread sets off the way it lies — no more than a tail
under the word where it would run across the lines of the note, until the
pointer is on it. Click a thread, anywhere along it, to go where the link
leads; **back** returns. A note that is linked to from another sheet carries a
small mark at its far top corner: click it to go to the note that links here —
if several do, they are laid out to choose from. Put the caret into a note to
see what links to it.

**The threads out of sight.** The small square with a thread on it, in the

**The whole screen.** On a phone or a tablet the browser's own bars take room the sheet needs. Where a finger works the page and the browser lets a page have the screen, a square with four corners stands beside the square of the threads: a tap gives the notebook the whole screen, and the square — its corners turned inward now — gives it back; so does the gesture or key the device has for that. A talk that begins while the notebook has the screen leaves it the screen when it ends. On a desktop the browser's own key (F11) does this, and there is no square; an iPhone gives no page the screen, and shows none either. The app for Android has it too: there it puts away the bars of the system. In a window that has no room for the tools in words, a phone's, it is no square but a row under **⋯ → view**.
corner above the tools, takes all threads out of sight — on the sheets, with
the marks of the notes that are linked to, and in the room of the overview —
and brings them back; it is struck out while they are gone (on a phone:
**⋯ → view → hide the threads**). The links stay
what they are: a word that is a link still leads where it leads. The notebook
keeps it the way it is left: a notebook of thousands of links can be given to
its readers with its threads out of sight. (A notebook without a link has no
such square.)

**Names are offered while a link is written.** Type `[[` — or `![[` for a
transclusion — and under the caret stand the names there are to link to: the
notes last gone to first, then those of the sheet in front, then the others.
Go on typing and the list narrows: names that begin with what is written, then
names in which a word begins with it, then names that hold it anywhere (up to
eight). **↑ ↓** go through them, **Enter** or **Tab** writes the chosen one out
and closes the brackets, a click or a tap on a name does the same; **Esc** sends
the list away without leaving the note. A name picked in the middle of a link
that is already there takes the place of the whole name and leaves what comes
after a `|`. The files of the program are offered to a name that begins with
`$`: `![[$:/act` finds `$:/src/act.rs`. Nothing is offered inside code, nor to
a caret that only passes through a link.

**Links into other notebooks.** Every notebook has a name for links: twelve
letters and digits that it keeps in its notes, given to it the first time it is
saved, or by the launcher or the app when they make it. A link into another
notebook is written with that name after an `@`: `[[@k3f9m2q8xw4t]]` leads to
the notebook, `[[@k3f9m2q8xw4t/Some note]]` to the note of that name in it,
`[[@k3f9m2q8xw4t/^b12]]` to its note number 12 (which it stays, whatever the
note is called later). The name is not to be typed: write `[[@` and the
notebooks of the folder are offered by what they are called; write what one is
called and a stroke - `[[@Travels/` - and the notes in it that begin with a
heading are offered. A notebook that has no name for links yet is given one
when it is chosen - its file is, and the notebook takes it over even while it
lies open, and is saved with it from then on. Without the `@`, where there is room after the notes of this
notebook, the other notebooks are offered too, and then the notes of other
notebooks whose names go with what is written, each with its notebook's name.
Such a link reads as the name of the notebook or the note it leads to, with a
small ↗ after it, and draws no thread: what it leads to is not on this die.
Followed, the launcher or the app opens the other notebook - or goes to its tab
- at the note, the sheet or the die it points to; a link pressed in the moment
a notebook opens waits for them to answer. They are also what knows of
the other notebooks, and what offers their names. A notebook opened in a
browser by itself still follows such a link: when it is saved it keeps, with
its notes, what the files of the notebooks it links into were called, and it
opens the file of that name that lies beside its own, in a tab of its own, at
the place the link points to. Where it knows of no file - the link was written
by hand and never saved in the launcher or the app - it says that such links
lead there in the launcher and in the app.

The other way round: the notes of other notebooks that link to a note stand
beside the note's own links, under **linked from other notebooks**, with the
caret in it; a link to the notebook itself counts for its title, the first note
that begins with a heading. `{{list: is:elsewhere}}` lists all of them, as
links back; `{{list: is:elsewhere [[Name]]}}` those that link to one note,
words narrow the list, `limit:` shortens it.

An address can say where to go in a notebook: `notes.html#go=^b12` opens it at
note 12, `#go=Some note` at the note of that name, `#go=§^b12` shows the sheet
that note lies on, `#go=§3.2` sheet 2 of die 3, `#go=⬡3` die 3. Nothing is made
of what is not there. The launcher and the app open notebooks this way, from a
link or from what their search has found.

Drawings are notes too: throw a lasso around some ink, choose **name**, and it
can be linked to and transcluded like any note.

**A note that is renamed takes its links along.** Change a heading, leave the
note, and every `[[link]]`, `![[transclusion]]` and `#tag` that led to the old
name is rewritten to the new one — unless another note already bears that
name. One **Ctrl + Z** takes both back. The same holds for a drawing that is
given another name.

**Several notes may bear one name.** A link to it then means all of them: it
has a double line under it, and whoever follows it is shown the notes of that
name, each with where it lies and how it begins, and chooses one — with a click
or a tap, or with **↑ ↓** and **Enter**; **Esc** sends the list away. A thread
runs to each of them, and each of them is *linked from* where the link stands.
A transclusion shows the first of them, with a double bar at its side. The
search lists them one by one, and so do the names that are offered while a link
is written: the one chosen there is meant and no other, and is written by its
number, `[[^b12|Name]]` — such a link leads to that note whatever it is called
later. Upper and lower case make no difference, and the title a note begins with
comes before a heading further down in another note: the link leads to the title.
If one of two notes of a name is given another name, the links that said the old
one stay, and lead to the note that still bears it.

**Where a link leads** shows when the pointer rests on it, or on its thread:
the heading and the first lines of the note.

**Mentions.** With a note in hand, the panel of what links to it also lists the
notes that say its name without linking to it; the button **[[ ]]** beside
one makes the mention a link.

**Pins.** The chip **★** tags the selected notes `#pin` (or takes the tag
away). Tags that mark something — `#pin`, `#template/…`, `#conflict` — need no
note of their own: they are not shown as links that lead nowhere, and a click
on one finds what bears it. **find**, before anything is typed, offers the pinned notes (★) and
then the notes last gone to (↺).

**Formulas** stand between dollar signs and are written the way TeX has it:
`$\sum_{i=1}^{n} i = \frac{n(n+1)}{2}$`. Greek letters, the common signs
(`\le \in \to \infty` …), `^` and `_`, fractions (`\frac`, `\binom`), roots
(`\sqrt{x}`, `\sqrt[3]{x}`) and marks above a letter (`\vec \hat \bar
\overline`) are understood, and set as they are written by hand: the numerator
over the denominator, the root sign over what it holds, the line making room
for them. The signs of sets, of logic and of algebra (`\supseteq \bigcup
\vdash \rtimes` …), a norm (`\|x\|`) and the remainder (`a \bmod n`,
`\pmod{n}`) are there too. Brackets after `\left` and `\right` grow with what stands between them, and a comma alone in braces is the comma of a number, with nothing after it (`3{,}14`). `$$…$$` on a line of its own sets a formula in the middle of the
note, larger, with the bounds of a sum above and below its sign. What is not
understood is written as its name. Prices are left alone: "$5 and $10" is no
formula.

What TeX writes between `\begin{…}` and `\end{…}` is set too, with `&` between
the columns and `\\` between the rows: `matrix` and its kin in brackets
(`pmatrix` round, `bmatrix` square, `Bmatrix` curly, `vmatrix` and `Vmatrix`
between bars), `cases` behind one curly bracket, `array{lcr}` with its columns
to the left, the middle or the right, and `aligned` (`align`, `split`) for
lines that stand under each other, lined up where the `&` stands:

    $$\begin{pmatrix} a & b \\ c & d \end{pmatrix}$$
    $$|x| = \begin{cases} x & x \ge 0 \\ -x & x < 0 \end{cases}$$
    $$\begin{aligned} (a+b)^2 &= (a+b)(a+b) \\ &= a^2 + 2ab + b^2 \end{aligned}$$

**Code** in a fenced block is coloured when the fence names its language
(```` ```rust ````, `python`, `js`, `sql`, `sh`, and many more): words of
command bold, what stands in quotes and numbers in a colour, remarks faint.

### Tables

Lines that begin with `|` are the rows of a table; the first is its head.

    | Thing | Price |
    |-------|-------|
    | pear  | 3     |
    | apple | 12    |
    | all   | =sum  |

A click on a cell of the head sorts the rows by that column, a second click
the other way round — by number where the whole column is numbers. A cell that
says `=sum`, `=avg`, `=count`, `=min` or `=max` shows that of its column, and
its row stays at the foot. To write in a table, click anywhere else in it.

`{{chart}}` on a line of its own under a table draws it. The first column
names what stands along the foot; every other column that holds numbers is a
row of bars, in a colour of its own (rows that work something out, like
`=sum`, are left out).

    {{chart}}             bars, a row for every column of numbers
    {{chart: line}}       lines instead
    {{chart: Price}}      this column only (by its name, or its number: 2)

### Dates

`@2027-03-01` in a task or a note says when it is due.

A day is written year, month, day: that is how it is kept, the same in every
language, so that a notebook reads alike wherever it is opened. It is *shown*
the way the notebook's language writes it — `01.03.2027` in German,
`03/01/2027` in American and `01/03/2027` in British English (the browser
says which), `2027/03/01` in Japanese — wherever it stands outside code: after
an `@`, in a heading (the note of a day is named by its day), in a link, in a
list. Click into the note and it stands there as it is kept. After an `@` it
may be typed the local way too — `@1.3.2027`, `@3/1/2027`, `@2027/3/1`,
`@2027年3月1日` — and is rewritten as it is kept when the note is left. With
dots the day comes first; between strokes with the year last, the language
says whether day or month does. The days are those of the Gregorian calendar,
in the digits 0 to 9, in every language.

    due:any  due:none          has a day, has none
    due:today  due:tomorrow    is due then
    due:<today  due:overdue    was due before today
    due:week                   is due within seven days
    due:<=+14  due:>2027-01-01 before or after a day, counted from today or named
    sort:due                   the earliest first

    {{list: is:todo due:<today}}     what is late
    {{agenda}}                       every open task that has a day, day by day
    {{agenda: #work}}                … of those tagged work

A day comes round again when a rhythm follows it, without a blank:
`@2027-03-01+1w` every week, `+3d` every third day, `+2w`, `+1m` (the 31st
falls on the last day of a shorter month), `+1y`. Tick a task that has one and
it is not done for good: its day moves on to the next time after today, and
the box stays open. Anything else that carries such a day — the note of a
birthday, `@1815-12-10+1y` — is due the next time its day comes.

`{{calendar}}` shows a month: the days of its weeks in a table (the week
begins as it does where the notebook's language is spoken), the days on which
something is due marked, today bold, and under it what is due, day by day.
What comes round again is marked every time, and listed the first.

    {{calendar}}              this month: the open tasks that have a day
    {{calendar: +1}}          next month (-1: the last)
    {{calendar: 2027-03}}     a month by its name
    {{calendar: #work}}       narrowed by a filter
    {{calendar: is:note}}     the notes that carry a day

A list holds the tasks and cards of the note it stands in, though not that
note itself; the tasks and cards of a template are in no list.

### Numbers

In place of `list`, the words `count`, `sum`, `avg`, `min` and `max` give one
number instead of lines: how many things the filter lets through, or that of
the last number each of them carries.

    {{count: is:todo}}               how many tasks are open
    {{sum: is:todo #shopping}}       what they come to

What the notebook works out — these numbers, the `=sum` of a table, the marks
along a chart — it writes the way its language writes numbers: `1,234.5` in
English, `1.234,5` in German, `1 234,5` in French, `12,34,567` in Hindi; where
the browser speaks the same language, as that language is written where the
browser is at home (`1.234,5` in Spain, `1,234.5` in Mexico). A whole number
stays whole, anything else has two decimals at most.

What you write is read as it is written, and stays as you wrote it. `1,250.50`
and `1.250,50` are the same number whoever reads them, `3,5` is three and a
half in every language, and what sets thousands apart may also be a space
that does not break, or an apostrophe (`1’250.50`); a plain space counts only
where the language uses one (`2 500` in French and Russian). The one case that
takes the language to settle is a single mark followed by exactly three digits:
`1.234` is a thousand and more in German and little more than one in English.
The figures may be those of any script — `١٢٣`, `۱۲۳`, `१२३`, `１２３` — but what is
worked out is written in the digits 0 to 9, like the days. A day (`1.3.2027`,
`3/1/2027`), a time (`14:30`) and a part (`3/4`) are not numbers.

### Templates

A note tagged `#template/day` is what the note of a day begins with: **today**
(**T**) writes it into the new note, without the tag and the template's own
heading; `{{title}}` and `{{date}}` are filled in. `#template/meeting` is taken
for every new note whose name begins with "meeting", and so on for any word.

### Cards

A line `question :: answer` is a card. **review** (**R**) asks the cards that
are due, one after the other: **Enter** shows the answer, **1** to **4** say
how it went — again, hard, good, easy — and the card comes back after a time
that grows with each good answer (twenty new cards at most in one sitting).
The schedule is saved with the notebook. `{{list: is:card}}` lists the cards,
`{{count: is:card}}` counts them.

A card may run over several lines. A line that ends in `::` is answered by the
lines under it, down to the next empty line; and around a line that is nothing
but `::`, the lines above it (back to the last empty line) ask and the lines
below it answer:

```
Which bird is this?
![](robin.jpg)
::
A **robin**.
It sings at night, too.

the first three prime numbers ::
2
3
5
```

Both sides of a card are shown the way a note is: with their pictures, films,
sounds and pages, their formulas, and the notes they show in place
(`question :: ![[A note]]` answers with that whole note). A film or a sound on
a card is started, stopped and wound by a press on it, as in a note, and is
quiet when the card goes. What a picture is called — the words between `![` and
`]` — is not written under it on a card, so that it may be what is asked for.
A card too tall for the window is shown smaller.

### The pen

With **draw**, a tray above the tool bar holds six colours and three nibs: the
pen, a broad marker the paper shows through, and a rubber that takes away the
lines it touches (the other end of a pen with two ends rubs out too).
Hold the pen still for half a second at the end of a line, and a rough line
becomes straight, a rough circle round, a rough box or triangle gets straight
sides. A line that leads from one note to another becomes an arrow when it is
rested on, and the arrow holds on to both: move either note and it comes
along, from edge to edge; take one of the notes away and the arrow goes with
it (undo brings both back).

### Lists

`{{list: filter}}` on a line of its own shows everything in the notebook that
the filter lets through — one line for each, every line a link to what it
names. The list is alive: it changes as the notebook does.

`{{board: todo doing done}}` sets things in columns, one for each tag named
(eight at most; whatever else is written is a filter: `{{board: mon tue wed
is:note #recipe}}`). It shows tasks unless the filter says otherwise. **«** and
**»** on a card move it to the column next door; picked up — dragged by the
pointer, or carried by a finger that has rested on it — it goes to any column.
Moving a card rewrites its tag where it is written: in the line of the task,
or in the note.

    #tag               carries the tag (a note: written in it; a sheet: given to it)
    [[Name]]           links to the note or drawing of that name
    word  "two words"  contains the text
    sheet:here         lies on the sheet the list is on      die:here   on its die
    sheet:#tag         lies on a sheet that carries the tag
    is:note  is:task  is:todo  is:done  is:sheet  is:drawing  is:card
                       what kind of thing it is (without one: notes - and
                       sheets, see below)
    is:elsewhere       the notes of other notebooks of the folder that link here
                       (with [[Name]]: to that note; see *Links into other notebooks*)
    a b                a and b
    a | b              a or b
    -a                 not a
    ( … )              to say what goes with what
    created:week  modified:today
                       lies on a sheet begun, or last changed, then (see
                       "Sheets, their titles and their tags"; what follows the colon is what
                       follows due: — but a week is the one just gone by)
    creator:ada  modifier:me
                       … begun, or last changed, by somebody of that name
    sort:modified  sort:created
                       the sheet changed (or begun) last comes first
    limit:20           no more lines than that
    as:embed           not a line for each, but the thing itself: every note
                       found is shown in full, as ![[…]] shows it; of a sheet,
                       all its notes (::transclude says the same; 24 at most,
                       unless limit: says more)

    {{list: #urgent -#done}}              notes tagged urgent but not done
    {{list: is:todo sheet:here}}          the open tasks on this sheet
    {{list: #song}}                       the notes that say #song, and the sheets tagged song
    {{list: is:sheet #project}}           only the sheets tagged project
    {{list: creator:ada}}                 the sheets Ada began
    {{list: is:note modifier:me}}         the notes on the sheets I changed last
    {{list: [[Kubushka]] | "the die"}}        what links to Kubushka, or says "the die"
    {{list: is:drawing}}                  every named drawing

**With no `is:` a list holds notes - and sheets, each for what is its own.** A
sheet is found where the filter asks for something a sheet carries itself -
the tags given to it, when it was begun or changed, and by whom - and that is
true of it: `#song` finds the notes that say `#song` and the sheets tagged
`song` (a sheet stands before its notes, marked ▢); `creator:ada` and
`modified:week` find sheets. A note is not found merely for the sheet it lies
on - Ada's sheets, not every note on them -, but it is as soon as the filter
asks for something of the note as well (`modified:week #idea`), or for notes
by name (`is:note creator:ada`). Words, links and places (`sheet:here`,
`sheet:#tag`) speak of notes alone and find no sheet by themselves.

### Talks

**P** — or the button **present** — shows the notebook as a talk: the tools and
the threads step aside, the page takes the whole screen where the browser lets
it, and one slide follows the other.

    →  ↓  Space  PageDown  Enter     the next slide
    ←  ↑  PageUp  Backspace          the one before (Shift + Space too)
    Home  End                        the first, the last
    Esc                              ends the talk

The same steps stand at the bottom of the window while a hand is on the pointer
or the keys, and leave the slide alone after. What the slides are depends on
what is in hand when the talk begins:

- **A note** (the caret is in it, or it is selected): its links are the slides,
  in the order they are written. A link to the heading of a sheet — its first
  heading — shows the whole sheet; any other link shows the note or the drawing
  it leads to, as large as the window allows. A `{{list: …}}` gives a slide for
  each of its lines, so `{{list: is:sheet #talk}}` is a talk of every sheet
  tagged `talk`. Tags and web addresses are passed over. While the caret is in
  a note, **P** writes a p: use the button.
- **Nothing**: the sheets of the die in view follow each other, 1 to 6, and
  after each sheet those of the die that lies on it, and so on down — the die
  read like a book with chapters. Empty sheets are left out. The talk begins
  with the sheet in front; **Home** goes to the first. A talk longer than six
  sheets simply goes on inside: after sheet 6, on the die that lies on it.

So a talk is a note like any other — a numbered list of links is enough — and a
notebook can hold as many as it likes:

    # My talk
    1. [[The World]]
    2. [[Asia]]
    3. [[Germany]]

Everything still works during a talk: zoom, turn, follow a link, play a film;
the next step flies on to the next slide from wherever that led. **back**,
after the talk, returns to where it began.

**Ctrl + P** — or **print the talk** under **⋯ → file** — prints the talk that is on,
or the one that would begin here: every slide is drawn without the tools and
printed on a page of its own, in the shape of the window. Where the printer is
"Save as PDF", that is a PDF of the talk.

### Sheets, their titles and their tags

A sheet can be given a title. Click the pips in its corner and type it; it is
written beside the pips, under the sheet in the overview, on the sheet in the
room in space, and the search panel finds the sheet by it. **Enter**, or a
press beside the field, keeps what was typed; **Esc** does not. A press into
the field itself - with the mouse or a finger - puts the caret where it falls,
and the field stays open; the same holds for the field of the tags.

A sheet carries tags of its own, too. They have the field beneath the title:
click on it, or press **Tab** - or `#`, with no note being written in, which
goes there at once, as a click on the tags themselves does. They are written
after the title. The search panel finds sheets by their tags, lists do (`is:sheet #tag`, `sheet:#tag`), and so do style sheets.

In the search panel a sheet that is found stands marked ▢, with its tags and
what it begins with, and **Enter** or a click shows that sheet whole. Type a
tag or the beginning of one, with or without its `#`; type several - `death
song`, `#death #song` - and the sheets that carry all of them are found, in
whatever order they were given. Asked for with a `#`, the sheets stand first
in the list; asked for in plain words, the notes of that name stand before
them. A sheet with tags and nothing written on it is found, too.

A sheet also knows four things of itself: when it was **created** — first
written on —, when it was last **modified**, and by whom each time. They stand
under the field for its tags, and the text mirror says them with the sheet's
name. `{{sheet}}` on a line of its own says them in a note, of the sheet the
note lies on.

- *Who* is the name you give under **your name**, in the same place. This
  browser keeps it (not the notebook); it is written on the sheets you change
  from then on. Without a name, sheets know when and not who.
- Writing, moving, drawing, ticking a box, naming tags: each is a change, and
  undo takes back what was known with it. A click that writes nothing is none,
  and neither is opening a notebook, looking at an earlier version, switching
  the language, or putting how it works out of sight. A sheet wiped clean and
  written on again is a new sheet.
- Of sheets that were there before any of this, and of a notebook's first
  notes, nothing is known until somebody changes them — and then only when
  they were changed, not when they were begun.
- When two copies are merged, a sheet is as old as the older copy says and as
  lately changed as the later one says.

Lists ask for all of it:

    created:any  created:none    it is known when the sheet was begun, or not
    modified:today  modified:yesterday
    modified:week  :month  :year  within the last 7, 31, 366 days
    created:<2027-01-01          before a day — written as it is kept, or the
                                 way it is written where you are: 24.12.2026
    modified:>=-3                counted from today: in the last three days
    creator:ada  modifier:ada    by somebody whose name holds "ada"
    creator:me   modifier:me     by the name this browser keeps
    creator:none                 by nobody who said a name
    sort:modified  sort:created  the latest first; what is not known, last

    {{list: modified:week sort:modified}}            the sheets worked on lately
    {{list: creator:ada}}                            the sheets Ada began
    {{list: is:todo modifier:me}}                    open tasks on sheets I changed last
    {{count: created:month}}                         how many sheets are new

The times and names are the sheet's, not each note's: asked for by themselves
they find sheets. Whatever lies on a sheet — a note, a task, a card, a
drawing — is found by what is known of its sheet as soon as the filter names
its kind (`is:note creator:ada`) or asks for something of its own as well
(`#idea modified:week`).

### Styles

A fenced block of CSS in any note is a style sheet for the whole notebook:

    ```css
    [data-tag="urgent"] { color: #7a2318; background: #f3dfbd; border-left: 4px solid #b5472f; padding: 6px 10px; }
    [data-title="Motto"] { box-shadow: 0 2px 8px rgba(0,0,0,.3); border-radius: 6px; }
    .note:not([data-tag]) { opacity: .9; }
    ```

Every note stands before the style sheet as an element
`<div class="note" data-tag="…" data-tags="all its tags" data-title="its heading" data-die="…" data-face="1…6" id="n…">`,
and a note with several tags is matched once for each of them. Selectors,
cascade, custom properties, `:is()`, `:not()`, media queries — all of CSS
works, because the browser itself does the matching. `data-tag` is each of
the tags in turn, so `[data-tag="idea"]` finds whatever is tagged idea, among
other things or not; what carries two tags at once is found by `data-tags`,
which holds them all: `[data-tags~="idea"][data-tags~="urgent"]`.

**Everything a note is made of can be styled by itself, as on a web page.** To
the style sheet a note is the page it would be, and what stands in it are the
elements that page would have:

| Written in the note | To the style sheet |
|---|---|
| `# Head`, `## Head`, … | `<h1>`, `<h2>`, … `<h6>` |
| a line of text | `<p>` |
| `- entry` | `<li>` in a `<ul>` |
| `- [ ] task`, `- [x] done` | `<li>` holding `<input type="checkbox">` (`:checked` when done) |
| `> quote` | `<p>` in a `<blockquote>` |
| a fenced block | `<pre>` |
| a table | `<table>`, its rows `<tr>`, its cells `<th>` and `<td>` |
| `**bold**`, `*slanted*`, `` `code` ``, `~~struck~~`, `==marked==` | `<b>`, `<i>`, `<code>`, `<s>`, `<mark>` |
| `[[Link]]` | `<a data-go="Link">` |
| `[words](address)` | `<a href="address">` |
| `#tag` | `<a class="tag" data-name="tag">` |
| `$formula$` | `<span class="math">` |
| `---` | `<hr>` |
| `![caption](address)` | `<figure>` holding `<img alt="caption" data-src="address">` and `<figcaption>` — a film is `<video>`, a sound `<audio>`, a page in a frame `<div class="frame">`, a widget `<div class="widget">` |
| a sketch | `<span class="sketch">` |

They lie inside their note's `<div class="note" …>`, and that inside its
sheet's `<div class="sheet" …>`. So every selector says what it would say of a
page — names, classes, attributes, `>`, `+`, `~`, `:first-child`,
`:nth-child()`, `:not()`, `:has()`, `:checked`:

    h1 { color: #b5472f; border-bottom: 2px solid; }
    li:nth-child(odd) { background: rgba(60, 120, 200, .14); }
    li:has(input:checked) { opacity: .5; }
    td:last-child { font-weight: bold; }
    a[href^="https:"] { color: #315f9b; }
    [data-tag="recipe"] img { border-radius: 12px; box-shadow: 0 2px 8px rgba(0,0,0,.3); }
    img[alt="portrait"] { filter: grayscale(1); }
    .tag { color: #315f9b; }
    .tag[data-name="urgent"] { color: #fff; background: #b5472f; border-radius: 9px; padding: 1px 6px; text-decoration: none; }

(An empty line is nothing to the style sheet: the paragraph after it is the
next paragraph, and `p + p` finds it. An address that is the thing itself — a
picture kept inside the notebook — says only its kind: `data-src="data:image/png"`.)

Of what CSS says about such a piece, this holds:

- its ink (`color`), and whether it is written bold or slanted — or no longer
  (`font-weight`, `font-style`);
- a line under it or through it, or none (`text-decoration`);
- a box: `background` (a colour, gradients), `border`, `border-radius`,
  `padding`, `box-shadow`;
- `opacity`, `filter`, `mix-blend-mode`;
- `display: none` and `visibility: hidden` leave it unpainted (its place stays);
- **the size of its writing** (`font-size`);
- **the room around it**: `margin`, `padding`, and the width of a `border`.

**The note is laid out with the last two.** They are not only painted: a piece
whose writing is larger is higher and wider, and what follows it moves over.

    h2 { font-size: 30px; margin: 24px 0 8px; }
    li { margin-left: 2em; }
    li:nth-child(odd) { background: rgba(60, 120, 200, .14); padding: 4px 10px; margin-bottom: 6px; }
    code { font-size: 12px; background: #223; color: #9f9; padding: 0 6px; border-radius: 3px; }
    blockquote { margin: 1em 3em; font-size: 1.2em; }
    pre { margin: 1em 0; padding: 8px; border: 1px dashed; }
    table { margin-left: 40px; font-size: 14px; }
    img { margin: 12px 0 12px 40px; }

- **A size is the size.** A note is written sixteen to its measure — a `#`
  head 28, `##` 23, `###` 19.5, code a little smaller than the words around
  it — and `px` are of that measure: `h2 { font-size: 30px }` is thirty where
  the words of the note are sixteen, however large the note itself is written.
  `em` and `%` are of what the piece would have had. The line of a piece with
  larger writing is higher; larger words in a line of smaller ones stand on
  the same line, and the line makes room for them.
- **Room is room added** to what the notebook gives by itself — the air above
  a head, the bar beside a quote, the dot before an entry. Above and beneath a
  head, a paragraph, an entry, a ruled line or a picture it moves what follows
  down; at its sides it makes its lines shorter, and its box — if it has one —
  lies inside that room: padding and border within, margin without. A negative
  margin brings things closer.
- **Words in a line** — bold, slanted, a link, a tag, a piece of code, a
  formula — have room beside them only, as on a page; a line that breaks
  inside such a piece begins the box anew.
- **A list, a quote, a table, a fenced block** take room as a whole: what is
  said of `ul`, `blockquote`, `table` or `pre` lies above the first of its
  lines, beneath the last, and beside all of them. The cells of a table have
  the size of their own writing (`td:first-child { font-size: 12px }`), and
  the columns are as wide as that takes; the padding of a cell is painted
  outward, and is no room.
- **A picture** is moved by its `margin`, with what is written beneath it;
  its border and its padding take from the room the picture has, and it is
  cut to its round corners.

The box of a head, a paragraph, a quote or a list lies around its lines, as
wide as the note (an entry of a list from where it begins, a cell of a table
as wide as its column, lines of code as wide as their ground). Bold words are
wider, and are written a little smaller for it. What another note, a list or a
module puts into a note is painted as the rest is, but has no place of its own
in what is written: it is given no size and no room. And some things stay
unsaid for a piece: `width`, `height`, `font-family`, `line-height`,
`text-align`, `float`, `position`. For a note as a whole the properties of its
writing do all hold — see below.

The tags a sheet carries beside its pips are styled too: each is
`<span class="tag" data-name="its name">` inside its sheet, so `.tag` and
`.tag[data-name="x"]` reach them as they reach the tags written in notes, and
`.sheet[data-tag="night"] .tag` the tags of one sheet. (The name of a tag is
in `data-name`, not in `data-tag`: a bare `[data-tag="urgent"]`, which is how
notes are reached, would otherwise colour the word as well as the note. A tag
written in a note is a link, and what is said of `a` is said of it.)

**Whatever CSS says about a box is painted** - the box of a note, or of a
sheet. Colour and gradients, borders and corners, shadows, opacity, filters
and blending the notebook paints itself, as shapes: their edges stay sharp
however close you come. That is

- `color`, `background-color`, `padding`, `opacity`, `filter`,
  `mix-blend-mode`, `box-shadow`;
- `border` (solid, dashed, dotted) and `border-radius`;
- `background-image` in as many layers as you like: `linear-gradient`,
  `radial-gradient`, `conic-gradient` and the `repeating-` kind of each, laid
  out by `background-size`, `background-position` and `background-repeat`,
  and blended by `background-blend-mode`;
- `border-image`, where the image is a gradient: cut by `border-image-slice`,
  as wide as `border-image-width` says, stretched or said again
  (`border-image-repeat`), reaching out (`border-image-outset`).

Everything else the browser paints, which knows all of CSS: it is asked for a
picture of the box, and the picture is laid on the paper. So there are borders
that are `double`, `groove` or `ridge`, an `outline`, a shadow that is
`inset`, corners each of its own roundness, `clip-path` and `mask`, pictures
(`url(…)`), and what a note or a sheet says `::before` and `::after` itself.
Such a picture is a drawing too, and as sharp. It arrives a moment after it is
asked for.

    ```css
    .sheet[data-tag="squared"] {
      background:
        linear-gradient(rgba(60, 90, 160, .25) 1px, transparent 1px),
        linear-gradient(90deg, rgba(60, 90, 160, .25) 1px, transparent 1px), #fdfbf3;
      background-size: 1.5em 1.5em;
    }
    .sheet[data-tag="mail"] {
      border-image-source: repeating-linear-gradient(142deg, #d22f47 0 30px, transparent 30px 50px, #315f9b 50px 80px, transparent 80px 100px);
      border-image-slice: 40;
      border-image-width: 2.4rem;
    }
    .sheet[data-tag="secret"]::after {
      content: "CONFIDENTIAL"; position: absolute; right: 60px; top: 46px;
      font: bold 22px sans-serif; color: #b5472f; border: 3px solid; padding: 4px 10px; transform: rotate(8deg);
    }
    ```

An `animation` runs: with `@keyframes`, a sheet or a note changes whatever of
the above its style changes, for as long as it is in sight.

    ```css
    .sheet[data-tag="dusk"] { animation: dusk 60s infinite alternate; }
    @keyframes dusk { from { background-color: #fdf3c4; } to { background-color: #c9d6f2; } }
    ```

A sheet that moves is painted anew many times a second, as long as it is in
view - which a sheet that stands still is not, and which a battery notices.
In the overview in space a style that moves stands still: a sheet there is
shown as it was when its picture was made, and keeps that picture.

**The writing takes its type from the style sheet too.** `font-family`,
`font-style`, `font-weight`, `font-stretch`, `font-variant-caps`,
`font-kerning`, `font-size`, `line-height`, `letter-spacing`, `word-spacing`,
`text-transform` and `text-align` (left, center, right) decide how a note is
laid out: its words are measured in that type, its lines broken for it, and
the caret stands where the letters are. `text-shadow`, `text-decoration`
(under, over and through; solid, double, dotted, dashed, wavy) and
`-webkit-text-stroke` are painted over that. What is written as code keeps
its own type.

    ```css
    .note[data-tag="poster"] {
      font: italic 700 28px/1.2 "Helvetica Neue", Arial, sans-serif;
      letter-spacing: .04em; text-transform: uppercase; text-align: center;
      text-shadow: 2px 2px 0 gold;
    }
    ```

A font of your own comes with `@font-face`; its file is one the notebook keeps
(drop it on the paper, then `src: url("its name.woff2")`), one on the web, or
written out as `url("data:…")`. `@import` fetches a style sheet from the web,
wherever in the notebook it is written. A picture is addressed the same way:
`background: url("its name.png")` for a file the notebook keeps. One on the
web is fetched if its keeper lets it be read from elsewhere - the paper must
stay readable, for saving and for the small pictures of sheets - and is not
shown otherwise.

`backdrop-filter` works on what lies behind the note on its sheet.

What a style sheet does not decide:

- **where a note lies and how large it is** - `width`, `margin`, `position`,
  `display`, `transform` on a note or a sheet: the notebook lays notes out,
  moves and zooms them, and has to know where a click falls. (What a note says
  `::before` and `::after` may be placed and turned as you like.)
- **what happens under a pointer** - `:hover`, `:focus`, `transition`,
  `cursor`: nothing here changes its state, so there is nothing to pass from
  and to.
- of the writing: `text-align: justify`, `text-indent`, `hyphens`,
  `white-space`, `writing-mode`, columns and `font-feature-settings`.
- what `::before` and `::after` write is set in the fonts the device has, or
  in one whose file the style sheet names; a font fetched with `@import` does
  not reach there.

Lengths are in the note's own measure (16px is the height of its writing,
unless the style sheet makes it another), so a styled note looks the same at
every zoom. The style sheet cannot reach outside the notes and sheets: not the
page, not the tools. Where a browser will not hand out pictures of boxes, the
notebook paints what it can itself.

A sheet stands before the style sheet too, as
`<div class="sheet" data-tag="…" data-tags="all its tags" data-die="…" data-face="1…6">`,
and its notes are its children:

    ```css
    .sheet[data-tag="night"] { background: #1b2238; color: #f1e6cd; }
    .sheet[data-tag="night"] .note { border-bottom: 1px dotted #f1e6cd; }
    .sheet[data-face="6"] { border: 8px solid #b5472f; }
    ```

The colour of a sheet is the ink of everything on it — writing, drawings, the
pips — unless a note says otherwise. For a sheet, 1px is 1/800 of its width.

### Dark paper

Where the device is set to dark, the paper is dark and the ink light: the
writing, the drawings, the pips, and the buttons and panels over the paper.
The colours of the pen are the same, a little lighter, and nothing is stored
differently — a drawing made on dark paper is the same drawing on light.
When the device changes its mind, at dusk say, the paper follows.

**dark paper** and **light paper**, under **⋯ → view**, turn it by hand. The browser
remembers that for as long as it differs from what the device says; choose
what the device says anyway and the paper follows the device again. An
address can ask too: `kubushka.html?paper=dark`, `?paper=light`.

A style sheet in a note goes on working. A note or a sheet that it gives a
light ground and no ink of its own was written for dark ink, and keeps dark
ink on dark paper as well; a style that names a dark ink and no ground is
taken at its word. `@media (prefers-color-scheme: dark)` in a style sheet
goes by the device, not by the button. A talk is printed on light paper
whatever the screen shows, and what a note says in HTML keeps its light
ground.

### Pictures, films, files

`![](address)` on a line of its own embeds, according to what the address ends in,
a picture, a film, a sound, or a page in a frame (PDFs included). YouTube and
Vimeo addresses are turned into their embeddable form. Local files are dropped
onto the paper, pasted, or chosen with **attach**; they are kept inside the
notebook file itself and travel with it. A picture dragged over from a web
page is shown from its address; words dragged over are a note.

**record**, under **⋯ → add**, records what is said into the microphone; a sign at
the top of the window shows that it is on, and a click on it ends the
recording. What was said is then a sound like any other: a note that plays
it, the file kept inside the notebook.

Several on one line, with blanks between them — `![|52](a.png) ![|63](b.jpg)` —
lie side by side, as many as the note is wide; each on a line of its own, they
lie one beneath the other.

Whatever is set into a note has a small corner at its far end: pull at it to
size it. Pictures and films keep their shape; pages, PDFs and HTML take the
width and height given. The size is written into the line (`![caption|300](…)`,
`<iframe width="…" height="…" …>`, ```` ```html 420x260 ````), in the measure of
the note: 16 is the height of a line of its writing.

HTML written in a note is shown, not run: its scripts stay off until its head
is clicked, and are off again when the notebook is opened the next time. Even
then the frame has no origin of its own — it cannot read the notebook, its
notes or its files.

### Modules and plugins

A notebook can carry program of its own, written in the notebook: JavaScript in
a fenced block named `module` or `plugin`. The language is the one every
browser already runs, so the file still needs nothing but itself.

- A **module** makes things a note can call on: macros, widgets, filters,
  sorters, sums — and functions for other blocks.
- A **plugin** can do all that and may also act on the notebook: commands
  among the buttons, moments it is told of, ways out of the notebook and into it.

Each block is handed one thing, `kubushka`, and says with it what it makes. A fresh
notebook has an example of every kind, each with something to try: on the die
beside the note on templates (**find**: *Modules and plugins*).

````
```module
kubushka.macro('stars', (n) => '★'.repeat(n) + '☆'.repeat(5 - n));
```
{{stars: 4}}
````

What a module can make:

| | written | used |
|---|---|---|
| macro | `kubushka.macro(name, (args, ctx) => markdown)` | `{{name: args}}` on a line of its own, or within a paragraph |
| widget | `kubushka.widget(name, (args, g, ctx) => { … }, (args, at, ctx) => newArgs)` | `{{name: args}}` on a line of its own |
| filter | `kubushka.filter(name, (thing, arg) => true or false)` | `name:arg` in any list |
| sorter | `kubushka.sorter(name, (thing) => number or word)` | `sort:name` in any list |
| sum | `kubushka.calc(name, (numbers, things) => number or text)` | `{{name: filter}}` |
| interface | `kubushka.provide(name, { … })` | `kubushka.use(name)` in any other block, whatever their order |

- A **macro** returns Markdown — lines of it, links, tasks, even other calls.
  Pictures in it are shown if the notebook keeps them; nothing is fetched
  from elsewhere for what a module says.
  Where its name is written as code (`` `{{stars: 4}}` ``) it is left alone.
- A **widget** draws with `g`: `g.size(w, h)`, then `g.rect(x, y, w, h, how)`,
  `g.line(x1, y1, x2, y2, how)`, `g.circle(x, y, r, how)`, `g.arc(x, y, r, from, to, how)`,
  `g.path([[x, y], …], how)` and `g.text(words, x, y, how)`. `how` may say
  `fill`, `stroke`, `width`, `round`, `alpha`, and for text `size`, `align`,
  `bold`, `italic`, `mono`. A colour is `'ink'` (the ink of the place — light on
  dark paper), `'faint'`, or any colour CSS knows. A widget is as wide as it
  says, or as the note has room for. Its second function answers a click or a
  tap (`at.x`, `at.y` in the widget's own measure, `at.w`, `at.h` its size);
  what it returns is written into the note in place of the old args — the
  state of a widget is text in the note, saved with it, and undone like
  anything typed.
- A **filter** and a **sorter** are handed a thing with its `kind` (`note`,
  `task`, `done`, `card`, `sheet`, `drawing`), its `text` in small letters,
  its `tags` and its `due` day. A sorter's numbers are ordered by size, its
  words by their letters.
- A **sum** is handed the last number of everything its filter finds, read the
  way the notebook reads numbers, and the things themselves; a number it
  returns is written the way the language writes numbers.
- `ctx.again(seconds)` in a macro or a widget asks to be called again after a
  while (a clock, a countdown); `ctx.block` is the note the call stands in.

What only a plugin may do:

| | written | what it does |
|---|---|---|
| command | `kubushka.command(label, (ctx) => { … })` | a button under **⋯ → plugins** (marked ▸); `ctx.note` is the note in hand: `{ id, text }` |
| moment | `kubushka.on('open' or 'leave' or 'save', (note) => { … })` | told when the notebook is opened, a note is left after writing, the notebook is saved; what `leave` returns becomes the text of the note |
| way out | `kubushka.exporter(label, { ext, mime, filter }, (things) => text)` | a button under **⋯ → plugins** that saves what the function returns as a file |
| way in | `kubushka.importer(label, { accept }, (text, file) => note or [notes])` | a button under **⋯ → plugins** that asks for a file and writes a note for every text returned |

A plugin changes notes with `kubushka.change(id, text)`, writes new ones with
`kubushka.add(text, { near: id })`, saves a file with `kubushka.save(name, text, mime)`
and runs a command with `kubushka.run(label, note)` — in a command, in a moment,
in the click on one of its widgets, not while something is merely shown. Every
change is a step that **undo** takes back.

What any block can ask: `kubushka.notes(filter, near)` and `kubushka.tasks(filter, near)`
give what a filter finds (`await` them) — each thing with `id`, `kind`, `text`,
`tags`, `due`, `n` (its last number), `die` and `face`; `near` is the note
from which `sheet:here` and `die:here` are meant. `kubushka.note(id)` gives one
note, or the note in hand. `kubushka.today()`, `kubushka.lang`, `kubushka.night` say how
things stand; `kubushka.number(n)` and `kubushka.date(day)` write the way the language
does; `kubushka.say(words)` shows a notice.

- A **drawn block**: `kubushka.block(name, (text, g) => { … }, (text, at) => newText)`
  gives a fenced block of that name a face. What stands between the fences is
  handed to the first function, which draws as a widget does; what the second
  returns on a click is written between the fences instead. While the note is
  being written in, the block is its text.
- A call may stand in a point of a list (`- {{q: 200 g}} flour`), not only in a
  paragraph. In a task it is left as it is written: its box is for ticking.

**Where it runs.** Not in the page: in a worker inside a frame that has no
origin and is allowed no address at all. A block cannot reach the network, the
page, the notebook file, the browser's storage or the device; it gets what it
asks `kubushka` for, and nothing else. A function that does not come back within
four seconds is stopped, and not called again until its block is changed.

**Who lets it run.** Program that comes with a notebook from elsewhere does
not run until the reader says so: a notice counts the blocks that wait, and
**run the modules** under **⋯** lets them. Until then a note shows *⋯ → run the
modules* wherever it calls on something no block answers yet — `{{name: …}}`
is not left standing as it is written. The leave is for that program, word
for word, and is remembered by the browser; a block that is changed elsewhere
waits again. What is written in this browser — typed or pasted into a note
that is being written in — runs at once, and so do the examples the notebook
is planted with; a note that is pasted whole, merged or taken in waits. `{{modules}}` lists every block — what
it has made, and whether it runs (✓), waits (◌) or has failed (⚠ and why).
**run the modules** lists the blocks that wait, each by name: its kind, what
its note is called — where the note begins with words and not with the block
itself — and what the block makes (its macros, widgets, drawn blocks, filters,
commands). A click on one goes to it, **run** beside it gives leave to
that block alone, the last row to all of them.

**Carrying a module elsewhere.** A module is a note. Choose it (the lasso, or a
finger that rests on it) and **export as Markdown** writes that note alone, as
one `.md` file; **take in Markdown** in another notebook lays a single note on
the sheet in view — where its program waits for leave like any that comes
from elsewhere.

### Words for every reader

Notes are painted on a canvas, which says nothing to a program that reads a
page. So the sheet in view is there a second time, as plain HTML under the
picture, word over painted word: notes in their reading order with headings,
lists, tables, links and boxes to tick, the buttons with their names, notices
as they appear. A screen reader reads it, the browser's own search finds what
is written on the sheet, and its translation puts the sheet into another
language (the translated words then show, over the painted ones). A link, a
box or a button that is pressed there does what the painted one does.

## The launcher

A notebook needs nothing but a browser. For a desk where notebooks are opened
every day there is, beside that, a program of their own: `launcher/` - a window
without an address bar, without menus, with nothing of a browser's about it. Its
first page is an overview of the notebooks; every notebook that is opened gets a
tab.

    launcher/kubushka                 # start it
    launcher/kubushka some.html       # … and open this notebook, wherever it lies
    launcher/install.sh           # put it among the programs of the desktop (Linux; --remove undoes it)
    npx electron launcher         # the same on Windows, where the first two lines are no programs
    node launcher/test.mjs        # its tests (on a display nobody sees: needs Xvfb)

It runs on [Electron](https://www.electronjs.org): one that is installed
(`electron`, `electron43` …) is found by itself, `ELECTRON=/path/to/it` names
another, and `cd launcher && npm install electron` fetches one. Nothing else is
needed, and nothing is built.

**The notebooks** are the files of one folder - `Kubushka` in the documents folder,
unless another is chosen under **⋯**. They stay what they are: single files that
any browser opens, that can be copied, mailed, synchronised. A notebook put into
the folder by hand appears in the overview; one taken out of it is gone from
there. The folder may hold other pages as well: a file ending in `.html` that
is no Kubushka notebook - it carries no notes of the kind and no program for
them - is not shown, not opened, and never renamed, copied, thrown away or
written by the launcher, whoever asks; **take in a file** refuses it, and so
does the launcher when it is started with it. For each the overview shows a picture of how it was left, when it was
last written, and how many sheets, notes and open to-dos it has - counted as
far as they are shown: of a notebook that keeps how it works out of sight, the
sheets that explain it are not its contents, and one that holds nothing else is
one in which nothing is written yet. A notebook under lock shows none of this:
no picture of it is ever taken.

- **+ new notebook** asks for a name, a colour and what should be in it: the
  first notes (the notebook explains itself), nothing (how it works stays out of
  sight) - or a copy of one of your **templates**. The notebook new ones begin
  as is the one built beside this folder (`./build.sh` makes `kubushka.html`) -
  or a file of that name in `launcher/templates/`, for a launcher that is
  carried elsewhere; an installed launcher brings it along.
- **Templates** are notebooks of the folder that you have marked: **⋯ → use as
  a template** (and **no longer a template** to take the mark off). A template
  wears a small label in the overview and stands, by its name, among the choices
  of **+ new notebook**; the new notebook is a copy of the file as it is at that
  moment - notes, drawings, files kept in it, its own program if it has one - and
  is a notebook like any other, no template itself. A template stays a notebook
  too: open it and change it, and the copies made afterwards begin from what it
  has become. The marks are kept with the launcher's settings, not in the files.
- **Finding inside the notebooks.** The field at the top finds notebooks by
  their names. Pressed, **inside the notebooks** beside it makes it find what is
  in them: sheets by their titles and tags (▢), dice by their names (⬡), and
  single notes by what they say (¶) - every word that is typed must stand there,
  in whatever case. What is found is listed notebook by notebook, with the
  title of the sheet a note lies on; a click opens the notebook there (**Enter**
  the first that was found), a click on a notebook's name opens it as it was
  left. A notebook under lock is not searched. Each file is read once for each
  time it is written, and what was found is found again when the folder changes.
  A notebook that carries an earlier Kubushka is gone into as well: it is led
  to the note that was found, or to the first note of the sheet or the die -
  **update** on its card gives it the launcher's program, which shows the sheet
  itself, and follows and offers links into other notebooks.
- **Links between notebooks** (see *Links into other notebooks*) are the
  launcher's to follow: a notebook of the folder asks it, at its own address,
  which notebooks lie there, what their notes are called and which of their
  notes link here, and has it open another one where a link leads. A notebook
  that lies elsewhere is in no folder and is told of none. Every notebook the
  launcher makes - new, a duplicate, a copy of a template - has a name for links
  of its own; one taken in keeps the one it has, unless another notebook of the
  folder has it already. Where a program that keeps folders alike has left two
  copies with one name, the one that is no such copy is meant, or else the later.
- **⋯** on a notebook: open, rename, duplicate, use as a template, a colour for
  its ribbon and its tab, show in the folder, delete - which asks, and then
  moves the file to the trash of the computer, from where it can be taken back.
- **update** stands on the card of every notebook that carries an earlier
  Kubushka than the launcher's own - a notebook keeps the program it was made
  with, so after the launcher has become a later one, all of them do. One press
  puts the launcher's program around what is yours in the notebook: its notes,
  what a lock has sealed (it stays sealed; nobody is asked for a password), the
  files kept in it, the earlier versions it keeps of itself, its styles and
  modules. That is what `./build.sh --notes` does, byte for byte, and it needs
  no network: the program comes from the launcher. What the file was before is
  kept - one copy for each notebook, in `before-update` in the launcher's own
  folder. A notebook that is open and not saved is left alone until it is
  saved; one that is open and saved is read anew in its tab. With several such
  notebooks, **update all** beside **+ new notebook** does them one after the
  other. What counts is the number alone (the one in its `Cargo.toml`): only
  where the launcher's is the higher one is anything offered - not for a
  notebook that is later than the launcher, nor for one of the same number.
- **⋯** at the top: your name (told once here, every notebook opened afterwards
  knows who writes - see *Sheets, their titles and
  their tags*), paper as the device has it,
  light or dark, the language of the launcher (the same fourteen; notebooks that
  are new are opened in it), the folder, **take in a file…** for notebooks
  that lie elsewhere and should be copied here, and **saving**: when you say
  so, or by itself.

**A later launcher.** Once a day the launcher asks the place its releases are
published at - `github.com/Kubushka/Kubushka` - for the latest of them, and
compares its number with its own. That is one question, on a way of its own
that shares nothing with the notebooks and keeps no cookies; it carries the
name `Kubushka-launcher` and the program's number, and nothing about you, your
computer or your notebooks. A later release is told of in a line over the
notebooks, with **what is new** (its page, in your browser), **later** (nothing
more is said of this release; the next one is told of again) and **update**:

| the launcher is | **update** |
|---|---|
| an AppImage | fetches the new AppImage and puts it in the place of the file that runs, under the same name. The next start is the new one; **restart now** makes it the next thing that happens |
| installed on Windows | fetches the new installer. **restart now** runs it without a question and starts the new program; left alone, it is run when the launcher is quit |
| on a Mac | fetches the new program into your downloads and shows it there - it is not signed and cannot take its own place (see *Installers*) |
| started from this folder, or packed otherwise | has no **update**: **what is new** leads to the release |

Nothing that was fetched is used unless its SHA-256 is the one the release
names for it, and nothing is fetched from anywhere but the release itself.
**⋯ → new versions** shows which Kubushka this is, **look now**, and **do not
look**, after which nobody is asked anything. `KUBUSHKA_UPDATES=off` says the
same from outside; with an address instead of `off` it names another place to
ask (one that answers as GitHub's `releases/latest` does - the tests use that).

**Saving** is what it is behind a web server that takes files: **save**, or
Ctrl+S, writes the notebook into its file, in place - no dialog, no download.
A tab shows a dot while its notebook is not saved; closing it then asks: save,
close anyway, or stay. What is closed without saving is kept as a draft, as in
a browser, and is there when the notebook is opened again. With **⋯ → saving:
by itself** the notebooks are saved a moment after the writing stops, and
nothing is asked when one is closed (see *Saving*).

**A notebook in a window of its own.** The sign of two windows on a tab takes
its notebook out of the strip - or the tab is pulled down out of it, or
Ctrl+Shift+D is pressed; on the overview, **⋯ → in a window of its own** opens a
notebook that way at once. The launcher then shows the next notebook beneath, so
that two, or as many as you like, are seen at the same time: one over the other,
side by side, on two screens. It is the same page as before, nothing is loaded
anew, and what is being written stays as it is. The window has a strip with the
notebook's name, the dot while it is not saved, and the arrow that puts it back
among the tabs; closing the window closes the notebook, and asks first if it is
not saved. Quitting the launcher closes these windows too. (On a desktop that
lays its windows out as tiles the new window gets a tile. On a phone there is
one notebook at a time, and no such sign.)

**A file that somebody else writes** while its notebook is open - a program
that keeps the folder alike on two computers, another launcher on a shared
drive - is taken in at once (see *Saving*): the launcher watches the folder of
every open notebook, wherever it lies, and tells the notebook, which reads its
file and merges it in. In a folder where nothing tells of changes - one that
lies on another machine - the notebook finds out within a few seconds by
looking itself.

| | |
|---|---|
| Ctrl+T | the overview |
| Ctrl+N | a new notebook |
| Ctrl+W | close the tab, or the window of its own |
| Ctrl+Shift+D | the notebook into a window of its own, or back among the tabs |
| Ctrl+Tab, Ctrl+Shift+Tab (or Ctrl+PageDown, Ctrl+PageUp) | the next tab, the one before |
| Ctrl+1 … Ctrl+9 | the overview, the first tab, the second … |
| F11 | the whole screen |
| Ctrl+Q | quit - asks for every notebook that is not saved |
| in the overview: arrows, Enter | from notebook to notebook, open |
| in the overview: `/` or Ctrl+F, F2, Delete, Esc | find, rename, delete, leave |

All other keys belong to the notebook, as ever.

How it is made: the launcher starts no server and listens on no port. Every
notebook is given an address of its own - `http://<id>.kubushka.localhost/<name>.html`
- that the program answers itself, from the file, and only for the tab the
notebook is open in. To the notebook this is a server that takes files, so the
notebook is exactly the one a browser would open: nothing is added to it and
nothing in it knows of the launcher. And because every notebook has its own
address, each has its own drafts and its own memory, and the modules of one
cannot read or write another - nor any other file. Links that lead out open in
the browser of the computer. Settings and the pictures of the overview lie in
the program's own folder (`~/.config/Kubushka` on Linux), never in the notebooks.

`KUBUSHKA_LIBRARY` names the folder of the notebooks and `KUBUSHKA_LANG` the language
for as long as none has been chosen; `KUBUSHKA_USER_DATA` another place for the
settings, `KUBUSHKA_TEMPLATES` another for the notebook new ones begin as, and
`KUBUSHKA_TIMING=1` says how long the overview took to appear.

### Installers

For a computer on which nothing is to be set up by hand, the launcher is packed
with its own Electron and with the notebook new ones begin as:

    cd launcher
    npm install                   # once: fetches electron-builder
    node dist.mjs                 # → dist/: whatever this computer can make
    node dist.mjs win mac linux   # … or what is named

| made on | | |
|---|---|---|
| Windows | `Kubushka-…-windows-x64-setup.exe`, `…-arm64-setup.exe`, and one `…-windows-setup.exe` for both | an installer: a double click, no questions; it installs for the one who runs it |
| a Mac | `Kubushka-…-mac-x64.dmg`, `…-arm64.dmg` (and the same as `.zip`) | a disk image: drag Kubushka to Applications |
| Linux | the installers for Windows (needs `wine`), `Kubushka-…-mac-….zip`, `Kubushka-…-linux-x86_64.AppImage` | a disk image for a Mac can only be made on a Mac; the zip holds the same program |

The AppImage is made with the runtime that carries what it needs to mount
itself (`toolsets.appimage` in `launcher/package.json`): it starts on a Linux
that has FUSE 3 and no `libfuse2` - where an AppImage of the older make says
"AppImages require FUSE to run". (One of those, such as Kubushka 0.1.0 to
0.1.2, starts there with `--appimage-extract-and-run` after its name, or once
the system's FUSE 2 package is installed.)

Nothing of this is signed, and both systems say so. Windows shows "Windows
protected your PC" - **More info**, then **Run anyway**. A Mac refuses a
program from the net that nobody vouches for: a disk image made on your own Mac
opens after a right click and **Open**; a zip made on Linux has to be told
`xattr -cr Kubushka.app && codesign --force --deep -s - Kubushka.app` first. To
spare readers that, sign: with a certificate for Windows, and with an Apple
developer identity (and notarisation) on a Mac - electron-builder takes both
from the environment (`CSC_LINK`, `CSC_KEY_PASSWORD`; `APPLE_ID`,
`APPLE_APP_SPECIFIC_PASSWORD`, `APPLE_TEAM_ID`) when `node dist.mjs` runs.

**A release** is a number, and the files under it. Give the notebook and the
launcher the same new number (`version` in `Cargo.toml` and in
`launcher/package.json`), commit, and push a tag of that number:

    git tag v0.2.0 && git push origin v0.2.0

GitHub then does the rest (`.github/workflows/release.yml`): it runs the unit
tests, builds `kubushka.html`, packs the launcher on Linux, on Windows and on
a Mac - with that notebook as the one new ones begin as -, and publishes all of
it as the release of that tag, together with `SHA256SUMS`. A tag that is not
the number in both files is refused. By hand it is the same: build
(`./build.sh`), make the installers, and publish them under the tag `v` + the
number with `dist/SHA256SUMS`, which `node dist.mjs` writes beside them. Keep the names of
the files as they are: a launcher that looks for a later one finds its own kind
by them (`…-linux-x86_64.AppImage`, `…-windows-x64-setup.exe`,
`…-windows-arm64-setup.exe`, `…-mac-x64.zip`, `…-mac-arm64.zip`). Drafts and
pre-releases are not offered to anybody.

`KUBUSHKA_APP=dist/linux-unpacked/kubushka node test.mjs` runs the launcher's
tests against the packed program instead of this folder.

### On Android

The same overview and the same tabs, on a phone or a tablet: `android/` is the
launcher said again for Android (10 or later). It is small - one file to
install, a megabyte and a half - because it brings nothing along but the
notebook new ones begin as: what shows the pages is the phone's own browser
(the *Android System WebView*), and the overview is the very page the launcher
shows on a desk, with buttons made for fingers.

    ./build.sh                        # the notebook the app brings along
    ./android/build.sh                # → android/out/kubushka-debug.apk
    adb install -r android/out/kubushka-debug.apk
    node android/test/core.mjs        # it reads a notebook's file as the launcher does
    node android/test.mjs             # the app itself, on an emulator that is running
    node android/test/keys.mjs        # the keyboard after the whole screen was given back - on Android 10, too

It is built with the tools of the Android SDK alone - `aapt2`, `javac`, `d8`,
`apksigner` - without Gradle and without a single library. Needed are a JDK,
`zip`, and an SDK with `build-tools` and a `platform`, found in `$ANDROID_HOME`,
`$ANDROID_SDK_ROOT` or `~/Android/Sdk`.

**The folder.** A phone gives a program no folder by itself. Started for the
first time, the app asks for one, with the chooser of the phone - a folder made
for the purpose, `Documents/Kubushka` for one - and from then on it reads and
writes in that folder, and nowhere else. Another is chosen under **⋯**. The
notebooks stay what they are: single files, to be reached with the files app of
the phone, to be copied, sent, and synchronised by whatever synchronises that
folder.

**Inside the notebooks, and between them.** The overview finds what is inside
the notebooks of the folder, as the launcher's does - **inside the notebooks**
beside the field at the top -, and a tap on what was found opens the notebook
there. Links into other notebooks of the folder are followed the same way, and
a notebook learns from the app which notebooks lie in the folder and which of
their notes link to it (see *Links into other notebooks*). A notebook that lies
elsewhere, opened file by file, is in no folder: its links into others say where
they lead.

**Drives that are kept the same on other devices** - Google Drive, OneDrive,
Dropbox, Nextcloud and their like - come to a phone in two ways, and the app
takes both:

- *As a folder.* Where a folder of the phone itself is kept in step with
  another device - Syncthing does that, between a phone and a computer, without
  a drive in between - or where the keeper of a drive lets a program have a
  folder of it, choose that folder as the folder of the notebooks. Everything
  is then as above, and it is the way that serves best for writing on two
  devices: on the computer the launcher is given the same folder, a saving
  travels to the other device by itself, and the notebook that lies open there
  takes it in at once - the app is told by the folder, as the launcher is - or,
  if something is unsaved there, merges it with that, note by note (see
  *Saving*). With **⋯ → saving: by itself** set in the app and in the launcher
  nothing has to be saved by hand for that. Should two savings pass each other before either device has heard
  of the other, what keeps the folders alike keeps both files - Syncthing lays
  the second beside the first, with `sync-conflict` in its name - and
  **⋯ → file → merge a copy** makes one of them again.
- *File by file.* Google Drive and OneDrive hand a program single files, not
  folders - the chooser of the phone does not offer them when a folder is asked
  for. So a notebook there is opened by itself: **⋯ → open from elsewhere…**
  leads to the chooser, and the notebook chosen is opened where it lies, saved
  there by its own **save**, and stands on the overview from then on, marked
  with whose it is ("Drive"). **+ new notebook → elsewhere…** makes a new one in
  such a place: the chooser says where, and under what name. On its card,
  **⋯** opens it, gives it a colour - or shows it **no longer**: the file stays
  where it is, and the app gives back its leave for it. To rename such a
  notebook, to copy it or to throw it away is its keeper's business - done in
  the app of the drive, or in the files app. An open notebook looks at such a
  file too - every few seconds on the phone itself, every ten where a keeper
  far away has to be asked - and takes in what was written there meanwhile. The app needs no folder at all for
  this: the first question can be answered with a notebook from elsewhere.

What reaches the other devices, and when, is the drive's doing: the app writes
the whole notebook into the file and the drive carries it on - at once or
later, with a network or when there is one again. Two things follow. A keeper
that only lets a file be *read* (some do, for files shared by others) gets no
saving: **save** then hands the notebook to the downloads, as a browser on a
phone does. And a notebook written on two devices before the drive has carried
one writing to the other is the drive's to sort out - it keeps two files, or
the later one; opened in both again, **⋯ → file → merge a copy** puts them together.

**Saving** is the notebook's own **save**, and goes into the file, in place. As
in the launcher, every notebook has an address of its own that leads to no
network - and to no port of the phone either: what a notebook asks of that
address the app answers from the file, and what the notebook sends back is
written there. A writing that was cut short - the app stopped, the battery
empty - is made whole when the app starts again; what was written and not saved
is kept as a draft, as in a browser; and what was open when the phone put the
app away is open again when it is come back to.

What a phone makes differ:

- **delete** moves a notebook into a folder `.trash` within the folder of the
  notebooks - a phone has no trash for the files of a program. It can be taken
  back from there with the files app.
- **show in folder** opens the folder in the files app.
- **Sharing with Kubushka.** The app is among those the phone offers when
  something is shared - a page out of a browser, words that are marked, a
  picture, a recording, any file, or several at once. The overview then asks
  *into which notebook?*: press one, or make a new one for it (**cancel**, or
  the way back, and nothing is laid anywhere). The notebook opens, and what was
  shared lies on a die of its own that held nothing until then - the free one
  nearest to where the notebook was left - never among what is being written on
  a sheet. Words become a note; a link that came with a title is written as a
  link under that title; a file travels inside the notebook, with a note that
  shows it (a picture, a sound or a film as such, anything else as a file to
  open); words that come with one file are one note with it; a file of plain
  words or of Markdown is taken as its words. A notebook that had nothing
  unsaved is saved with it at once - what was sent to it from elsewhere is not
  to be lost with the app; one that was being written in is left as it is,
  unsaved, and saved by whoever writes there. A notebook that carries an earlier
  Kubushka takes what is shared as it takes a file that is attached: on the
  sheet in front. A file larger than a notebook takes (64 MB) is not taken.
- A notebook that lies elsewhere can be opened *with* Kubushka, from the files
  app. If the phone lets the app write the file, it is opened where it lies and
  saved there; if it may only be read - what is opened out of a mail, mostly -
  a copy is taken into the folder, once, and that is opened. A page that is no
  Kubushka notebook is turned away, as on a desk.
- A file a notebook hands out - an export, a file it carries, a copy for
  readers - is laid into the downloads of the phone, and **print** is the
  phone's own printing (a PDF among it). A file the notebook carries is shown
  over the notebook; the way back closes it.
- The way back of the phone leads from a notebook to the overview - the
  notebook stays open in its tab - and from there out of the app.
- The keyboard of the phone lies over the foot of a notebook, as it does in a
  browser: the app tells the notebook how much of it, and the notebook puts its
  tools away for as long and keeps the line being written above the keyboard.
  The note being written in lies in the phone's own text field there, with the
  phone's own selection, copy and paste (see *On a phone or a tablet*).
  (A notebook that carries a Kubushka from before it could be told is made
  smaller instead, to end where the keyboard begins. **update** on its card
  gives it the program of the app.)
- A later version is told of on the overview, with the way to its page: an app
  on a phone does not put another in its own place.

**To hand it out**, the app has to be signed with a key of your own:

    keytool -genkeypair -keystore kubushka.jks -alias kubushka -keyalg RSA -keysize 4096 -validity 20000
    KUBUSHKA_KEYSTORE=kubushka.jks KUBUSHKA_KEYSTORE_PASS=… ./android/build.sh --release
                                      # → android/out/Kubushka-<number>-android.apk

Keep that file, and keep it to yourself: a phone takes a later version of an app
only from whoever signed the one it has. (A build to try out is signed with a
key made on the spot, which is worth nothing.) A release made by GitHub has the
app in it when the repository holds the key as secrets - `ANDROID_KEYSTORE`, the
file in base64, and `ANDROID_KEYSTORE_PASSWORD`; `ANDROID_KEY_ALIAS` if the key
is not called `kubushka` - and is made without it when it does not. A phone
installs an app that comes from no store only once it was allowed to ("install
unknown apps", asked for the program the file is opened with).

## Building it

    ./build.sh                    # → kubushka.html, a fresh notebook
    ./build.sh --notes old.html   # the new program around the notes (files, earlier versions) of an old notebook
    ./build.sh --plain            # a notebook that keeps how it works out of sight until asked
    cargo test --lib              # the unit tests
    node tests/browser.mjs        # the browser tests (needs chromium; CHROME=/path/to/it otherwise)

Needed: Rust with the `wasm32-unknown-unknown` target (`rustup target add
wasm32-unknown-unknown`). There are no dependencies, neither crates nor
JavaScript libraries.

    cargo run --release --bin weave -- --unweave kubushka.html dir

takes any notebook apart again: the source tree, the compiled program, the
notes, and the files kept in it.

## How it is made

- `src/` — the program. `model.rs` the notebook, `mark.rs` Markdown and layout,
  `geom.rs` dice and sheets, `app.rs` the view, `act.rs` what hands do,
  `view.rs` drawing, `query.rs` the filters of lists, `seed.rs` and `lang/` the
  first notebook in fourteen languages (English, German, French, Spanish,
  Portuguese, Italian, Russian, Arabic, Persian, Hebrew, Hindi, Chinese,
  Japanese, Korean — Arabic, Persian and Hebrew mirrored). A language is one
  file: copy `lang/en.rs`, translate it, check it with
  `python3 tests/check_lang.py xx`, and add it to `LANGS` in `i18n.rs` and to
  the sources in `bin/weave.rs`.
- `web/boot.js` — the thin layer between the program and the browser: a canvas,
  a hidden text field for typing and input methods, frames for embedded pages.
- The program a notebook carries (`module` and `plugin` blocks) is found by the
  core (`App::sync_code`) and run by `web/boot.js` in a closed frame; the core
  asks what came of it through a handful of hooks — `host::module` for a call
  in a note, `module_test` and `module_key` for lists, `widget_draw`,
  `module_command`, `module_event` — and offers `module_query`, `module_edit`
  and `module_here` in return.
- `web/shell.html` — the page around it. `src/bin/weave.rs` binds everything
  into one file.

Everything is drawn on one canvas. Each part of the file is a script element:
the notes as JSON, every source file as text, kept files and the program as
base64. Saving writes those parts out again around the new notes.

### Keeping it quick

The canvas is drawn by the graphics card, as far as the browser lets it. What
costs time on a large screen is painting a sheet stroke by stroke — every
letter, every shadow — for every frame. So a sheet is painted once, into a
picture of its own that stays on the graphics card, and from then on that
picture is laid onto the canvas: turned with the die, scaled while flying to
another, moved. It is painted again only when it would look different. That is
not guessed at: for every frame the sheet is painted *dry* — every stroke is
added up instead of drawn, which costs little — and the sums are compared.
While the view is still, the picture is exactly what the sheet would be, pixel
for pixel; while it moves, the picture at hand is used, and a sharp one follows
as soon as things rest. A sheet with something alive on it (a page in a frame,
a film that runs) is painted the long way, as is one the view is deep inside.
The miniatures of the overview are kept the same way.

The sheets of the overview in space are such pictures too, kept in a few sizes:
a sheet far away gets a small one, the one the camera flies to a large one,
made when the camera rests. A canvas can turn, stretch and shear a picture, but
a sheet seen at an angle is none of these - its far side is shorter. So its
picture is laid down in pieces, each sheared as well as it can be, and cut into
four wherever it would still be off by more than half a pixel. Whether a thread
passes behind a sheet is worked out for each of its steps (`src/space.rs`).

What grows with the notebook is kept from one change to the next rather than
worked out again: what each note links to and is called, what the lists want to
know of it, how it is laid out. Threads are looked for only among the dice that
are in sight. Undo remembers what was changed, not the whole notebook.

## Limits worth knowing

- The launcher is for desks. It is tested on Linux; its installers for Windows
  and macOS are made and are meant to work, but it has not been started on
  either yet, so the frame of its window there is a guess. The same holds for
  the way it fetches a later one of itself: that is tested against a release
  made up for the test - asking, fetching, checking the sum, taking the place
  of the file that runs, starting anew - but what Windows' installer does when
  it is run without a question, and what a Mac says to the zip, has not been
  seen on either. In the launcher every notebook has an address of its own, so what a
  browser remembers per site - drafts above all - is remembered per notebook,
  and by the name of its file: rename a notebook with the launcher (which
  refuses while it is not saved) rather than in the folder, or a draft that was
  not saved stays behind under the old name.
- The app for Android has run on an emulator - Android 16, with the system's
  browser as it comes with that - and through its tests there: the chooser of
  the phone, saving in place, the files app. It has not been on a phone in the
  hand yet, nor on an earlier Android (it is made for 10 and later; before 12,
  paper chosen light or dark turns only when no notebook is open, or with the
  next start). What a folder that is not on the phone itself - a card, a drive
  in a cloud - makes of being written in place is that folder's keeper's to
  decide; the app writes whole notebooks and checks nothing but that it could.
  Notebooks that lie elsewhere have been tried with the files of the phone
  itself, through the same chooser and the same leave a drive is reached by -
  not with an account at Google's or Microsoft's: what their apps make of a file
  being written whole, time after time, is theirs to decide, and has yet to be
  seen on a phone in the hand.
  On an iPhone a notebook is opened in the browser, as before.
- Sites decide whether they may be shown in a frame; many refuse. YouTube plays
  only for a page that has an origin (it answers "error 153" otherwise), and a
  notebook opened directly from disk (`file://`) has none: there a YouTube film
  opens in a tab of its own. Serve the notebook from any web server
  (`python3 -m http.server`, then http://localhost:8000/kubushka.html) and it
  plays in place.
- Of a style sheet, layout properties (`font-size`, `margin`, `display`, …) have
  no effect: notes are painted on a canvas, not laid out by the browser.
- Unsaved changes are kept as a draft in the browser's storage and restored,
  with the files attached since the last save. A browser that keeps nothing
  for a page (a private window, storage that is full) keeps no draft either:
  then the page warns before it is closed with such files unsaved.
- On a phone, all of this has been tried in a desktop Chromium that plays the
  phone — narrow window, fingers, no keys, a keyboard that covers the foot of
  the window — and not yet on a device in the hand. What a real keyboard on a
  screen does with words it is still composing, and what a browser keeps for a
  page opened from the phone's files (the draft), is the browser's to decide.
- The words under the picture have been tried with Chromium's own tree of what
  it tells a screen reader, with its search, and with text changed the way a
  translation changes it — not with a screen reader in use, not with a
  browser's real translation, and not with exploring by touch on a phone.
  Only the sheet in view is there as words: search finds what is on it, not
  what lies on other sheets (**find** does that).
- What is out of sight is not gone, and not secret: it is in the file, and
  links that lead to it lead nowhere until it is shown again. Notes that are
  the notebook's own are known by their words: one that has been changed stays
  in sight, and so does ink drawn beside them. A notebook made by a program
  (`--store`) has no first notes; there the tag `workings` says what goes.
- What a sheet knows of itself is as true as the clock of the device and the
  name somebody typed: nothing checks either, and anyone who can edit the file
  can edit them. The names travel with the file — into copies for readers,
  exported dice and merged copies too. Times are kept to the second and shown
  in the reader's own time zone, so "today" may differ between two readers.
- A board moves a card by rewriting a tag, so a thing that carries two of the
  board's tags stands in two columns. `sort:random` and the die use the
  browser's clock and chance: two copies of a notebook do not agree on them.
- A lock is as good as its password, and nobody else keeps it: a forgotten
  password means the notes are lost. While a locked notebook is open, its
  notes are in the clear in the browser's memory. `weave --notes` carries a
  locked notebook over to a new program as it is, sealed; `weave --unweave`
  writes the sealed piece out as `vault.bin`, not the notes.
- A copy for readers is a courtesy, not a protection: the file says of itself
  that it is not to be changed, and whoever opens it in an editor can take
  that out.
- Markdown that is taken in keeps what Kubushka reads as Markdown. What other
  programs add on their own — queries, callouts, embedded notes of theirs —
  comes in as the text it is. Going out, drawings and the places of the notes
  on their sheets are left behind.
- A printed talk shows what is painted on the paper — a film as the picture it
  stands at — and HTML written in a note as a picture of it. A page from
  elsewhere (a web site, a PDF) is printed as a frame with its address: a
  browser lets no page take a picture of another.
- A recording needs the browser's leave to use the microphone, and browsers
  give it only to pages from disk, from `localhost` or served over https.
- The history makes the file larger with every save, up to its twenty-four
  versions (and eight megabytes); a version is the notes, not the attached
  files.
- In a talk, **Esc** first gives the screen back — the browser sees to that —
  and with the screen the talk ends, even if Esc was meant to leave a note.
- Choosing a language (**G**) changes the interface — and the first notes too,
  there and back, as long as the notebook holds nothing but them. Once something
  has been written, moved or drawn, the notes stay as they are.
- Modules and plugins: a call stands on a line of its own, in a plain
  paragraph or in a point of a list — not in a heading, a task or a table. What
  a module says is asked for when a note is laid out and arrives a moment
  later; a list that uses a module's filter fills in the same way. Leave can be
  given block by block, or to all that wait at once: read them first
  (`{{modules}}`, or the list under **run the modules**, leads to each).
  A plugin that has leave can read every note and change any of them: the
  closed room keeps it from sending anything away by itself, and for what a
  module says no picture and no page is fetched (it may show the files the
  notebook keeps); but what a plugin writes into a note — a picture from the
  web, say — is then shown like anything else in a note, and a link is a
  link. Where a browser will not start a worker inside the
  frame, the frame runs the blocks itself, and a function that never comes
  back can then hold up the page. All of it was tried in Chromium only.
- A sheet has the shape of the window, and a sheet that has to hold what was
  written in a wider one is shown whole and therefore small — at a desk; a
  phone shows it as large as it is read, a part at a time. The notes are not
  set anew for the narrow window, one under another: a note wider than the
  screen is slid along, line by line. Notes that an upright phone wrote
  large, or at the foot of its tall sheet, before narrow windows kept to the
  square, stay as they are until they are made **smaller** or moved.
- The die under the middle of a sheet shows only on the way into it, so
  nothing on a sheet says whether the die under it carries anything: the map
  does. Notes that an earlier version moved aside from the middle stay where
  that left them.
- A note pushed over the edge of its sheet makes every sheet a little larger
  the next time the notebook is opened, so that it lies on the paper again;
  less than a thirtieth over the edge is let be.
- **share** is the browser's to offer: it needs a browser that hands files to
  other apps (Chrome on Android does, a desktop Chromium on Linux does not),
  and on a phone it was tried, like everything else there, only with a share
  sheet that was played.
- Dark paper turns what the notebook paints. A style that names a dark ink and
  no ground stays dark on dark paper, and a page shown in a frame keeps its
  own colours.
- The digits of what is worked out are 0 to 9 in every language, as in the
  days; other figures are read but not written.
